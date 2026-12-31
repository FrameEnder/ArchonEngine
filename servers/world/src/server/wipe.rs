//! A party wipe in a duty: every player down. Retail (the Bowl of Embers with Duty Support, Bob's Chronofoil capture
//! b8432613 of 2026-10-27, visit 0.16: the player fell, the Duty Support members still standing) then:
//!
//! * 1.0 s after the player fell, the director's PartyWipe (0x40000005);
//! * 4.1 s after, 0x80000029 and 0x40000013, the time left (0x4000000F), each player sent back to the start alive
//!   (PrepareZoning to the same territory with warp type 25, `Event`, the character hidden; ActorSetPos there, the
//!   same warp type; their mode back to normal), 0x40000011, the party's NPCs and the duty's own (Ifrit) spawned again
//!   where they began, the entrance circle shown again;
//! * 11.3 s after, DutyRecommence (0x40000006, the time left, 0, 2) and the entrance circle hidden: the fight can begin
//!   again.
//!
//! The director's script resets its own part (`onPartyWipe(director)`, as everyone is sent back: the Bowl of Embers'
//! Ifrit taken away and brought back) and can begin again (`onDutyRecommence(director)`).

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use kawari::{
    common::{
        ContentDirectorEvent, DirectorEvent, EventState, HandlerType, InstanceContentDirectorEvent,
        ObjectId, WarpType,
    },
    ipc::zone::DutyFinderSetting,
    ipc::zone::{
        ActorControlCategory, ActorControlSelf, PlayerVisibility, PrepareZoning, PrepareZoningFlag,
        ServerZoneIpcData, ServerZoneIpcSegment,
    },
};
use parking_lot::Mutex;

use crate::{
    ClientId, FromServer, GameData,
    server::{
        actor::{NetworkedActor, set_character_mode},
        duty_finder,
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
        party_bot,
        task::QueuedTaskData,
    },
};
use kawari::common::CharacterMode;

/// Retail's timing, from the player falling (see the module.)
const PARTY_WIPE_AFTER: Duration = Duration::from_millis(1000);
const RETURN_AFTER: Duration = Duration::from_millis(4100);
const RECOMMENCE_AFTER: Duration = Duration::from_millis(11300);
/// The party's NPCs get up beside the one they follow as that player is sent back to the start (retail spawned them
/// there 0.4 s after the player's ActorSetPos): the player's position is the start's from then on (`do_change_zone`
/// keeps it). Any that fell again get up once the player's position is more than this far from where they lay, or at
/// the recommencement at the latest. At a fixed 6.1 s they got up where the player had fallen, in the arena, before
/// the player's client had reported its arrival (Bob's bundle of 2026-10-28); until 2026-11-09 the server kept the
/// fallen player's spot until their client moved, so they got up in the arena all the same (bundle 20261109-195426.)
const ARRIVED_DISTANCE: f32 = 1.0;

/// The director events retail sent as everyone went back, with no name in Kawari yet.
const WIPE_EVENT_29: u32 = 0x80000029;
const WIPE_EVENT_13: u32 = 0x40000013;
const WIPE_EVENT_TIME_LEFT: u32 = 0x4000000F;
const WIPE_EVENT_11: u32 = 0x40000011;
/// DutyRecommence's third value (retail's 2.)
const RECOMMENCE_ARG3: u32 = 2;

/// A wipe under way: when the last player fell, and how far it has got.
#[derive(Debug, Clone, Copy)]
pub struct PartyWipe {
    pub fell: Instant,
    pub stage: u8,
    /// The first player's position as they were sent back (where they lay.)
    pub lay_at: Option<glam::Vec3A>,
}

fn players(instance: &Instance) -> Vec<(ObjectId, u32)> {
    instance
        .actors
        .iter()
        .filter_map(|(id, actor)| match actor {
            NetworkedActor::Player { spawn, .. } => Some((*id, spawn.common.health_points)),
            _ => None,
        })
        .collect()
}

fn first_player_position(instance: &Instance) -> Option<glam::Vec3A> {
    instance.actors.values().find_map(|actor| match actor {
        NetworkedActor::Player { spawn, .. } => Some(spawn.common.position.0),
        _ => None,
    })
}

fn send_director_event(
    network: &mut NetworkState,
    instance: &Instance,
    event: DirectorEvent,
) -> Option<()> {
    let handler_id = instance.content_handler_id()?;
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
        category: ActorControlCategory::DirectorEvent { handler_id, event },
    }));
    for (player, _) in players(instance) {
        network.send_to_by_actor_id(
            player,
            FromServer::PacketSegment(ipc.clone(), player),
            DestinationNetwork::ZoneClients,
        );
    }
    Some(())
}

fn unnamed(id: u32, arg1: u32, arg2: u32, arg3: u32) -> DirectorEvent {
    DirectorEvent::Unknown {
        id,
        arg1,
        arg2,
        arg3,
        arg4: 0,
    }
}

fn time_left(instance: &Instance) -> u32 {
    match (instance.duty_clock, instance.duration) {
        (Some((started, _)), Some(duration)) => duration
            .saturating_sub(Instant::now().duration_since(started))
            .as_secs() as u32,
        _ => 0,
    }
}

/// Shows (or hides) the duty's entrance circle, as retail did around a wipe.
fn entrance_circle(network: &mut NetworkState, instance: &mut Instance, shown: bool) {
    let Some(circle) = instance.find_entrance_circle() else {
        return;
    };
    let state = if shown {
        EventState::empty()
    } else {
        EventState::OFF | EventState::UNK2 | EventState::UNK3
    };
    let mut layout_id = 0;
    if let Some(NetworkedActor::Object { object, .. }) = instance.find_actor_mut(circle) {
        object.event_state = state;
        layout_id = object.layout_id;
    }
    // Its barrier with it: shown, it holds everyone in again, Player NPCs too, until the duty goes on (Bob's mark of
    // 2026-11-20: after a wipe in Castrum Meridianum they walked out through it.)
    if shown {
        instance.seal_gimmick(layout_id);
    } else {
        instance.set_gimmick_gone(layout_id, true);
    }
    network.send_ac_in_range_instance(
        instance,
        circle,
        ActorControlCategory::SetEventState { state },
    );
}

/// Whatever the party put on the enemies sent back goes with the attempt: a damage over time ticked on after the reset,
/// and its tick's enmity pulled the boss again with the party at the entrance. Bob's mark of 2026-12-23 in Snowcloak
/// ("fenrir fight still continuing despite wipe", server capture zone-1798042059): put back whole at 4.98 s after he fell,
/// Fenrir was after his White Mage and a Bard again 1.0 s later, by their Aero II and Venomous Bite. What they had on
/// themselves is their script's to take off (`onPartyWipe`.)
fn forget_the_party_s_statuses(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    enemies: &[ObjectId],
) {
    for id in enemies {
        let Some(statuses) = instance
            .find_actor(*id)
            .and_then(|actor| actor.status_effects())
        else {
            continue;
        };
        let theirs: Vec<u16> = statuses
            .data()
            .iter()
            .filter(|status| status.effect_id != 0 && !enemies.contains(&status.source_actor_id))
            .filter(|status| {
                instance.party_bots.contains_key(&status.source_actor_id)
                    || instance.find_actor(status.source_actor_id).is_some_and(
                        |source| match source {
                            NetworkedActor::Player { .. } => true,
                            // (A pet's: its owner's.)
                            NetworkedActor::Npc { spawn, .. } => spawn.common.owner_id.is_valid(),
                            _ => false,
                        },
                    )
            })
            .map(|status| status.effect_id)
            .collect();
        for effect_id in theirs {
            crate::server::effect::lose_effect_instance(network.clone(), instance, *id, effect_id);
        }
    }
    instance
        .periodic_effects
        .retain(|effect| !enemies.contains(&effect.target));
}

/// Watches a running InstanceContent for every player down and plays the wipe out (see the module.) Called every
/// tick.
pub fn wipe_tick(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    game_data: Arc<Mutex<GameData>>,
) {
    let is_instance_content = instance
        .content_handler_id()
        .is_some_and(|id| id.handler_type() == HandlerType::InstanceContent);
    // Only while the duty runs: from its commencement until it's complete (the clock stops.)
    if !is_instance_content || instance.duty_clock.is_none() {
        instance.party_wipe = None;
        return;
    }

    let now = Instant::now();
    // When the fight began (an enemy hating one of the party), for The Echo's three minutes.
    if instance.fight_started.is_none() && instance.party_wipe.is_none() {
        let fighting = instance.actors.values().any(|actor| match actor {
            NetworkedActor::Npc { enmity, .. } => enmity.keys().any(|id| {
                instance.party_bots.contains_key(id)
                    || matches!(
                        instance.find_actor(*id),
                        Some(NetworkedActor::Player { .. })
                    )
            }),
            _ => false,
        });
        if fighting {
            instance.fight_started = Some(now);
        }
    }
    let Some(mut wipe) = instance.party_wipe else {
        let players = players(instance);
        if !instance.wipe_held && !players.is_empty() && players.iter().all(|(_, hp)| *hp == 0) {
            tracing::info!("Party wipe: every player is down");
            crate::server::second_wind::wiped(&network, instance);
            instance.party_wipe = Some(PartyWipe {
                fell: now,
                stage: 0,
                lay_at: None,
            });
        }
        return;
    };
    let since = now.duration_since(wipe.fell);

    if wipe.stage == 0 && since >= PARTY_WIPE_AFTER {
        wipe.stage = 1;
        send_director_event(
            &mut network.lock(),
            instance,
            DirectorEvent::ContentDirector(ContentDirectorEvent::InstanceContent(
                InstanceContentDirectorEvent::PartyWipe {
                    arg1: 0,
                    arg2: 0,
                    arg3: 0,
                    arg4: 0,
                },
            )),
        );
    }

    if wipe.stage == 1 && since >= RETURN_AFTER {
        wipe.stage = 2;
        wipe.lay_at = first_player_position(instance);
        let left = time_left(instance);
        {
            let mut network = network.lock();
            for event in [
                unnamed(WIPE_EVENT_29, 0, 0, 0),
                unnamed(WIPE_EVENT_13, 0, 0, 0),
                unnamed(WIPE_EVENT_TIME_LEFT, left, 0, 0),
            ] {
                send_director_event(&mut network, instance, event);
            }
        }

        // Everyone back to the start, alive.
        let territory = instance.zone.id;
        let clients: Vec<(ClientId, ObjectId)> = {
            let network = network.lock();
            players(instance)
                .into_iter()
                .filter_map(|(actor_id, _)| {
                    network
                        .clients
                        .iter()
                        .find(|(_, (handle, _))| handle.actor_id == actor_id)
                        .map(|(client, _)| (*client, actor_id))
                })
                .collect()
        };
        // (Only those with a client: the warp is sent through it.)
        for (_, actor_id) in &clients {
            crate::server::return_to_start(
                &network,
                &game_data,
                instance,
                *actor_id,
                PrepareZoning {
                    territory_type_id: territory,
                    warp_type: WarpType::Event,
                    player_visibility: PlayerVisibility::Hide,
                    fade_out_length: 0,
                    flags: PrepareZoningFlag::UNK2,
                    ..Default::default()
                },
            );
            set_character_mode(
                instance,
                &mut network.lock(),
                *actor_id,
                CharacterMode::Normal,
                0,
                true,
            );
            // Their conditions as they get up: retail sent them with the PrepareZoning, without Casting or InCombat
            // (BoundByDuty and 28 alone, captures 1aac5be2 and 84cdbfb1.) InCombat goes with the haters' list.
            crate::server::action::set_casting(&mut network.lock(), *actor_id, false);
        }

        {
            let mut network = network.lock();
            send_director_event(&mut network, instance, unnamed(WIPE_EVENT_11, 0, 0, 0));
            entrance_circle(&mut network, instance, true);
        }

        // The party's NPCs come back with them, out of the fight: those still standing had fought on, and the reset
        // boss, finding one beside it, took it up again at once (Bob's bundle 20261108-145830: "boss did not reset").
        // Duty Support members are spawned again, Player NPCs moved (`party_bot::back_to_the_start`.)
        let bots: Vec<(ObjectId, ObjectId)> = instance
            .party_bots
            .iter()
            .map(|(id, bot)| (*id, bot.leader))
            .collect();
        for (bot, leader) in bots {
            party_bot::back_to_the_start(&network, instance, bot, leader);
            if let Some(bot) = instance.party_bots.get_mut(&bot) {
                bot.pulled.clear();
                bot.answers.clear();
                bot.dodge = None;
                bot.raising = None;
                // Its rotation and gauge start again, as a player's do after a wipe.
                bot.gauge = Default::default();
            }
        }

        // The duty's enemies that were fighting go back where they began, whole (`npc_behavior::reset_after_wipe`),
        // and its sealed boss rooms open again, their pending seals dropped (`reopen_rooms_after_wipe`).
        // (The game data's lock let go before the network's is taken.)
        let players_enemies = game_data
            .lock()
            .get_battalion_enemies(crate::server::action::PLAYER_BATTALION);
        let reset = crate::server::npc_behavior::reset_after_wipe(
            &mut network.lock(),
            &players_enemies,
            instance,
        );
        if !reset.is_empty() {
            tracing::info!("Party wipe: {} enemies back where they began", reset.len());
        }
        forget_the_party_s_statuses(&network, instance, &reset);
        // Their actions under way, and the party's NPCs', are called off: one landing after the reset put the party's
        // NPCs back on an enemy's list, and two of the Stone Vigil's 1672s came after them at the entrance at once
        // (Bob's bundle 20261110-134029: "party NPCs didn't reset when I died").
        let party_npcs: Vec<ObjectId> = instance.party_bots.keys().copied().collect();
        instance.retain_tasks(|task| {
            !(matches!(task.data, QueuedTaskData::CastAction { .. })
                && (reset.contains(&task.from_actor_id)
                    || party_npcs.contains(&task.from_actor_id)))
        });
        let reopened = instance
            .directors
            .first_mut()
            .is_some_and(|director| director.reopen_rooms_after_wipe());
        if reopened {
            instance
                .queued_tasks
                .retain(|task| !matches!(task.data, QueuedTaskData::SealBossWall { .. }));
        }

        // The script's own reset (its boss taken away and brought back); what it had queued for later was the
        // attempt's.
        instance.later_director_tasks.clear();
        instance.sweeps.clear();
        instance.party_cue = None;
        instance.member_cues.clear();
        instance.hazards.clear();
        // Nor is what the director had the damage dealers go for (`Instance::party_focus`): with it, they went back
        // after a Death Claw left standing (Bob's mark of 2026-11-26, "resetting was a complete failure".)
        instance.party_focus.clear();
        instance.fixed_targets.clear();
        instance.standing_till_hit.clear();
        // Nor what an action cost its user (`Instance::action_tolls`); what a hit ends (`hit_ends`) is the duty's,
        // told once at its setup.
        instance.action_tolls.clear();
        instance.tolls_paid_at_cast.clear();
        if let Some(director) = instance.directors.first_mut() {
            director.call_hook("onPartyWipe");
        }

        // The Echo grows in an older trial when the fight had lasted three minutes, unless silenced; everyone has the
        // duty's Echo again as they get up (`server/duty_finder.rs`.)
        let fought = instance
            .fight_started
            .map(|started| wipe.fell.duration_since(started))
            .unwrap_or_default();
        instance.fight_started = None;
        let silenced = instance
            .content_settings()
            .contains(DutyFinderSetting::SILENCE_ECHO);
        let kind = game_data
            .lock()
            .content_echo_kind(instance.content_finder_condition_id);
        if !silenced
            && fought >= duty_finder::ECHO_AFTER
            && let Some((step, most)) = kind.and_then(duty_finder::echo_on_wipe)
        {
            instance.echo = (instance.echo + step).min(most);
            tracing::info!(
                "Party wipe after {:.0} s of fighting: The Echo is now {} %",
                fought.as_secs_f32(),
                instance.echo
            );
        }
        if instance.echo > 0 || instance.epic_echo > 0 {
            duty_finder::refresh_echo(&network, instance);
        }
    }

    let arrived = match (wipe.lay_at, first_player_position(instance)) {
        (Some(lay), Some(now_at)) => lay.distance(now_at) > ARRIVED_DISTANCE,
        _ => true,
    };
    if wipe.stage == 2 && (arrived || since >= RECOMMENCE_AFTER) {
        wipe.stage = 3;
        // The party's NPCs that fell since, back beside the one they follow. Those got up as everyone went back
        // (above) are there already: getting them up again took them away and brought them back a second time
        // (Bob's bundle 20261109-195426.)
        let bots: Vec<(ObjectId, ObjectId)> = instance
            .party_bots
            .iter()
            .filter(|(id, _)| {
                instance
                    .find_actor(**id)
                    .is_none_or(|actor| actor.get_common_spawn().health_points == 0)
            })
            .map(|(id, bot)| (*id, bot.leader))
            .collect();
        for (bot, leader) in bots {
            party_bot::back_to_the_start(&network, instance, bot, leader);
        }
    }

    if wipe.stage == 3 && since >= RECOMMENCE_AFTER {
        let left = time_left(instance);
        {
            let mut network = network.lock();
            send_director_event(
                &mut network,
                instance,
                DirectorEvent::ContentDirector(ContentDirectorEvent::InstanceContent(
                    InstanceContentDirectorEvent::DutyRecommence {
                        arg1: left,
                        arg2: 0,
                        arg3: RECOMMENCE_ARG3,
                        arg4: 0,
                    },
                )),
            );
            entrance_circle(&mut network, instance, false);
        }
        if let Some(director) = instance.directors.first_mut() {
            director.call_hook("onDutyRecommence");
        }
        instance.party_wipe = None;
        return;
    }

    instance.party_wipe = Some(wipe);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::test_world::TestWorld;
    use kawari::ipc::zone::SpawnObject;

    /// Bob's mark of 2026-11-20 in Castrum Meridianum: after a wipe the Player NPCs walked out through the entrance
    /// circle, shown again but not holding anyone. Shown, its barrier is one the director put up (`seal_gimmick`:
    /// no way past for bots, as there's none for players); hidden as the duty goes on, it's gone.
    #[test]
    fn the_circle_holds_everyone_in_while_it_shows() {
        let mut world = TestWorld::new();
        world.instance.zone.id = 1043;
        world.instance.insert_object(
            ObjectId(77),
            SpawnObject {
                base_id: 2000562,
                layout_id: 9088360,
                ..Default::default()
            },
            String::default(),
        );
        let network = world.network.clone();
        entrance_circle(&mut network.lock(), &mut world.instance, true);
        assert!(world.instance.gimmicks_sealed.contains(&9088360));
        entrance_circle(&mut network.lock(), &mut world.instance, false);
        assert!(!world.instance.gimmicks_sealed.contains(&9088360));
        assert!(world.instance.gimmicks_gone.contains(&9088360));
    }

    /// Bob's mark of 2026-12-23 ("fenrir fight still continuing despite wipe"): a damage over time of the party's left on a
    /// boss sent back after a wipe pulled it again at its next tick.
    #[test]
    fn a_boss_sent_back_isn_t_pulled_by_what_was_left_on_it() {
        use crate::{
            lua::PeriodicKind,
            server::periodic::{PeriodicEffect, periodic_tick},
        };
        const AERO_II: u16 = 144;
        let mut world = TestWorld::new();
        let player = world.player(1, [121.0, -12.0, 112.0]);
        let boss = world.enemy(0x4000_0100, [5.0, 40.0, 66.0], 194175);
        let network = world.network.clone();
        if let Some(NetworkedActor::Npc {
            status_effects,
            enmity,
            ..
        }) = world.instance.find_actor_mut(boss)
        {
            status_effects.add(AERO_II, 0, 30.0, player);
            enmity.insert(player, 100);
        }
        world.instance.periodic_effects.push(PeriodicEffect {
            target: boss,
            source: player,
            effect_id: AERO_II,
            kind: PeriodicKind::Damage,
            amount: 700,
            next_tick: Instant::now(),
        });
        let reset = crate::server::npc_behavior::reset_after_wipe(
            &mut network.lock(),
            &[true; 16],
            &mut world.instance,
        );
        assert_eq!(reset, vec![boss]);
        forget_the_party_s_statuses(&network, &mut world.instance, &reset);
        periodic_tick(network.clone(), &mut world.instance);
        let Some(NetworkedActor::Npc {
            enmity,
            spawn,
            status_effects,
            ..
        }) = world.instance.find_actor(boss)
        else {
            panic!("the boss is gone");
        };
        assert!(enmity.is_empty(), "pulled again: {enmity:?}");
        assert_eq!(spawn.common.health_points, spawn.common.max_health_points);
        assert!(status_effects.get(AERO_II).is_none());
    }
}
