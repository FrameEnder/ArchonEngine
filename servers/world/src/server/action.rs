//! Executing actions and other related functions.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use glam::{Vec2, Vec3A};
use mlua::Function;
use parking_lot::Mutex;

use crate::{
    ActionInfo, ClientId, FromServer, GameData, PlayerData, StatusEffects, ToServer,
    gamedata::AreaShape,
    lua::{
        EFFECT_ON_SOURCE, EffectsBuilder, KawariLua, KawariLuaState, LuaPlayer, LuaZone,
        PeriodicKind, PeriodicSpec,
    },
    server::{
        WorldServer,
        actor::{
            NetworkedActor, NpcCast, bnpc_base_hp, update_actor_hp_mp, update_actor_hp_mp_after_hit,
        },
        channel, companion,
        effect::{self, gain_effect_instance, gain_effect_of_strength, process_effects_list},
        familiar, first_attack,
        instance::{EventActionInterruption, Instance},
        landings::{self, Arriving, Landing},
        modifiers,
        network::{DestinationNetwork, NetworkState},
        party::get_party_id_from_actor_id,
        periodic::add_periodic_effect,
        pet,
        resistance::Taken,
        task::QueuedTaskData,
    },
    zone_connection::BaseParameters,
};
use kawari::{
    common::{
        ANIMATION_LOCK_TIME, ActionCategory, COMBO_TIMEOUT, CharacterMode, ObjectId, ObjectTypeId,
        ObjectTypeKind, Position, STRIKING_DUMMY_NAME_ID,
    },
    config::get_config,
    ipc::zone::{
        ActionEffect, ActionRequest, ActionType, ActorControlCategory, ActorControlSelf, AoeEffect,
        BattleNpcSubKind, CharacterDataFlag, CommonSpawn, Condition, DamageKind, DamageType,
        EffectEntry, EffectResult, ObjectKind, ServerZoneIpcData, ServerZoneIpcSegment,
        TargetEffect, TargetEffectKind,
    },
};

/// Status effect: Swiftcast. The next spell is cast immediately.
const EFFECT_SWIFTCAST: u16 = 167;

/// Statuses that make spells instant (for the actions listed, or any spell), as the job guide (7.x) has them: the Red
/// Mage's Dualcast (the next spell after one with a cast) and Acceleration (Verthunder, Veraero and their IIIs,
/// Scatter, Impact), the Reaper's Enhanced Harpe, the Pictomancer's Rainbow Bright (Rainbow Drip), the Astrologian's
/// Lightspeed (2.5 s off its spells, so all of them). The action scripts use them up (`rdmDualcast`...); Swiftcast is
/// below.
const INSTANT_CASTS: &[(u16, &[u32])] = &[
    (1249, &[]),
    (1238, &[7505, 7507, 7509, 16526, 25855, 25856]),
    (2845, &[24386]),
    (3679, &[34688]),
    (841, &[]),
];

/// Whether someone with these statuses casts `action` at once (`INSTANT_CASTS`.)
pub(crate) fn casts_at_once(statuses: &StatusEffects, action: u32) -> bool {
    INSTANT_CASTS.iter().any(|(status, actions)| {
        statuses.get(*status).is_some() && (actions.is_empty() || actions.contains(&action))
    })
}

/// Status effect: Thin Air. The next action costs no MP.
const EFFECT_THIN_AIR: u16 = 1217;

/// How many targets an area action's results can show (AoeEffect8); those beyond get flying text of their own.
const MAX_AOE_PACKET_TARGETS: usize = 8;

/// Extra leniency (in yalms) given to area-of-effect checks, to roughly account for target hitboxes.
const AOE_HITBOX_LENIENCY: f32 = 1.0;

/// How far past the edge of an NPC's area attack a player still counts as caught: the player's own hitbox, half a yalm.
/// It was `AOE_HITBOX_LENIENCY` (a whole yalm), and with the server seeing positions a fraction of a second late, players
/// who had left a 6-yalm Terror Eye were hit at 6.6 and 6.7 yalms (2026-10-17 bundle).
pub const PLAYER_HITBOX_RADIUS: f32 = 0.5;

/// How much of their damage NPCs deal to players, in percent, for NPCs whose retail damage isn't recorded in their
/// timeline (see `Timeline::damage_to_players`.)
///
/// NPC damage is worked out like a player's (strength or intelligence times potency), which comes out far too high
/// against players: in Chasing Shadows a level 5 Frenzied Bulb's auto-attack did ~65 damage on Kawari, where retail
/// footage shows ~8. Retail's enemy damage formula isn't known, so this scales it down to match. It only applies to
/// players, so NPCs fighting each other (such as quest battle allies) are unaffected.
const NPC_DAMAGE_TO_PLAYERS_PERCENT: u32 = 12;

/// How often an NPC's hit on a player is critical, in percent, and how much harder it hits. From Kawari Bestiary's
/// recording of the Central Shroud on retail: 3 of 60 recorded hits were critical, each about 1.5 times the usual.
const NPC_CRITICAL_PERCENT: u8 = 5;
const NPC_CRITICAL_MULTIPLIER: f32 = 1.5;

/// How much NPC damage to players varies from hit to hit (plus or minus), as a fraction. Retail auto-attacks from one
/// monster landed within about 5% of each other.
const NPC_DAMAGE_VARIANCE: f32 = 0.05;

/// How often an NPC's attack on a player is parried, in percent, and how much of a parried hit gets through: 5-6 % of
/// hits on Bob, a parried one 0.83 times a normal one (Bob's Chronofoil captures, 2,438 hits.)
const NPC_PARRY_PERCENT: u8 = 5;
const NPC_PARRY_MULTIPLIER: f32 = 0.83;

/// How often an NPC's attack on a player misses, in percent, by how many levels the player is above it (Bob's
/// Chronofoil captures: 0-3 % at the same level or below the enemy, 12-14 % 1-2 above, 21-30 % 3-10 above, 32-53 %
/// further.)
///
/// In a duty with a level sync, each side counts at the duty's level (`levels_for_a_miss`.)
pub(crate) fn npc_miss_percent(player_level: u8, enemy_level: u8) -> u8 {
    match player_level.saturating_sub(enemy_level) {
        0 => 2,
        1..=2 => 12,
        3..=10 => 25,
        _ => 40,
    }
}

/// The levels a miss goes by (`npc_miss_percent`, player's then the NPC's): in a duty with a level sync, the player's
/// no higher than it and the NPC's no lower. A boss's helpers are level 1 (retail's as Kawari's), which put a level 50
/// player 49 above them and missed 40 % of their mechanics: Castrum Meridianum's Thermobaric Strike missed 7 of 12 in
/// Bob's run of 2026-11-23 ("thermobaric strike is doing no damage when it should"). Retail's helpers hit as an enemy
/// of the duty's level does: Thermobaric Strike 8 of 8 (capture 281f92fb), and helpers' attacks on players 79 levels
/// above them 888 of 924 (96 %, every Chronofoil capture at hand.)
pub(crate) fn levels_for_a_miss(instance: &Instance, player_level: u8, npc_level: u8) -> (u8, u8) {
    match instance.synced_level {
        Some(synced) if synced > 0 => (player_level.min(synced), npc_level.max(synced)),
        _ => (player_level, npc_level),
    }
}

/// Whether `from`'s attacks on `target` are only shown, each a miss (`director:show_attacks`.)
pub(crate) fn only_shown(instance: &Instance, from: ObjectId, target: ObjectId) -> bool {
    instance.shown_attacks.contains(&(from, target))
}

/// What to multiply an NPC's damage against players by: its recorded retail auto-attack damage over what its stats
/// give for one, or `NPC_DAMAGE_TO_PLAYERS_PERCENT` if it has no recording.
fn npc_damage_scale(actor: &NetworkedActor, level: u8) -> f32 {
    if let NetworkedActor::Npc {
        timeline,
        parameters,
        ..
    } = actor
        && parameters.physical_damage > 0
        && let Some(damage) = timeline.auto_attack_damage(level, bnpc_base_hp)
    {
        return damage / parameters.physical_damage as f32;
    }
    NPC_DAMAGE_TO_PLAYERS_PERCENT as f32 / 100.0
}

/// Process action-related messages.
pub fn handle_action_messages(
    data: Arc<Mutex<WorldServer>>,
    game_data: Arc<Mutex<GameData>>,
    network: Arc<Mutex<NetworkState>>,
    msg: &ToServer,
) -> bool {
    if let ToServer::EventItemOnGround(from_id, from_actor_id, request, position) = msg {
        start_event_item_on_ground(
            data,
            game_data,
            network,
            *from_id,
            *from_actor_id,
            request,
            *position,
        );
        return true;
    }

    if let ToServer::ActionOnGround(from_id, from_actor_id, request, position) = msg {
        if let Some(instance) = data.lock().find_actor_instance_mut(*from_actor_id) {
            instance
                .ground_aims
                .insert((*from_actor_id, request.action_id), position.0);
        }
        return handle_action_messages(
            data,
            game_data,
            network,
            &ToServer::ActionRequest(*from_id, *from_actor_id, request.clone()),
        );
    }

    if let ToServer::ActionRequest(from_id, from_actor_id, request) = msg {
        if request.action_type == ActionType::EventItem {
            start_event_item(data, game_data, network, *from_id, *from_actor_id, request);
            return true;
        }

        let (category, cast_time);
        let recast;
        let can_target_dead;
        let cast_action;
        {
            let mut game_data = game_data.lock();
            // An item is used through its ItemAction's own action (its type: an Action row), whose cast it has and
            // whose ID the cast bar shows: retail's Vesper Bay Aetheryte Ticket (item 30362) cast action 9994 for 5 s
            // (Bob's Chronofoil capture b8432613); the item's ID read as an Action row gave some unrelated action's.
            cast_action = if request.action_type == ActionType::Mount {
                // Every mount casts the Mount action (4, a 1.0 s bar): retail's ActorCast named it with the mount's ID
                // as the action (Bob's Chronofoil captures 5fe95296, 63fcdf06, a5ae031a, cc26e0ea: 1.0 s every time.)
                // The mount's ID read as an Action row gave whatever that action casts (none for mount 1, 2.5 s for
                // 412: Bob's bundle 20261029-152644.)
                MOUNT_ACTION
            } else if request.action_type == ActionType::Item {
                game_data
                    .lookup_item_action_data(item_and_hq(request.action_id).0, false)
                    .map(|(action, _, _)| action as u32)
                    .filter(|action| *action != 0)
                    .unwrap_or(request.action_id)
            } else {
                request.action_id
            };
            // (An item's by its own action too: Phoenix Down's, not whatever action 4570 is.)
            can_target_dead = game_data.action_can_target_dead(cast_action);
            // Not an action the Action sheet has (an ActionRequest the server doesn't handle yet): ignored, rather
            // than taking the server down.
            let Some(cast) = game_data.get_casttime(cast_action) else {
                tracing::warn!(
                    "No Action row for {:?} {}, ignoring the request",
                    request.action_type,
                    request.action_id
                );
                return true;
            };
            // An item casts for its own CastTimeSeconds when it has them: retail's Level 18 Weapon Coffer (item
            // 31329, ItemAction action 4647) cast for 2.0 s and gave its pieces 1.1 s after the bar (Bob's Chronofoil
            // capture c99fe374), where Kawari, going by action 4647 alone, had none and gave them at once (Bob's
            // bundle 20261110-091329: "coffer gave item before progress bar completed".)
            let item_cast_ms = if request.action_type == ActionType::Item {
                game_data.item_cast_time_ms(item_and_hq(request.action_id).0)
            } else {
                0
            };
            (category, cast_time) = (
                cast.0,
                if item_cast_ms > 0 {
                    item_cast_ms
                } else {
                    cast.1
                },
            );
            recast = game_data.get_action_recast(request.action_id);
        }

        let mut data = data.lock();
        let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
            return true;
        };

        // Any action ends Jog, Sprint's too (retail's LoseEffect came with each; `effect::jog_ends`.)
        crate::server::effect::jog_ends(network.clone(), instance, *from_actor_id);

        let Some(actor) = instance.find_actor(*from_actor_id) else {
            return true;
        };

        if request.action_type == ActionType::Action
            && let NetworkedActor::Player { .. } = actor
            && let Some(log_message) =
                rejection(instance, *from_actor_id, actor, request, can_target_dead)
        {
            let ipc =
                ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                    category: ActorControlCategory::ActionRejected {
                        log_message,
                        action_type: 1,
                        action_id: request.action_id,
                        elapsed: 0,
                    },
                }));
            network.lock().send_to_by_actor_id(
                *from_actor_id,
                FromServer::PacketSegment(ipc, *from_actor_id),
                DestinationNetwork::ZoneClients,
            );
            return true;
        }

        let parameters = match actor {
            NetworkedActor::Player { parameters, .. } => parameters,
            NetworkedActor::Npc { parameters, .. } => parameters,
            _ => unreachable!(),
        };
        let common = actor.get_common_spawn();
        let mut adjusted_cast_time = (request.action_type == ActionType::Action)
            .then(|| {
                crate::client_rules::fixed_cast_ms(
                    request.action_id,
                    common.classjob_id,
                    common.level,
                )
            })
            .flatten()
            .unwrap_or_else(|| parameters.get_adjusted_cast_time(category, cast_time));

        // Swiftcast makes the next spell instant (and the jobs' own, `INSTANT_CASTS`). (Presence of Mind's fifth off is in
        // their haste, `modifiers::haste`.)
        if adjusted_cast_time > 0
            && let Some(effects) = actor.status_effects()
        {
            let instant = casts_at_once(effects, request.action_id);
            if effects.get(EFFECT_SWIFTCAST).is_some() || instant {
                adjusted_cast_time = 0;
            }
        }

        if adjusted_cast_time > 0 {
            let actor_cast = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorCast {
                spell_id: cast_action as u16,
                action_id: request.action_id,
                action_type: request.action_type,
                omen_delay: 0,
                cast_time: adjusted_cast_time as f32 / 1000.0,
                target: request.target.object_id,
                rotation: request.rotation1,
                interruptible: false,
                ballista_entity_id: ObjectId::default(),
                position: actor.position(),
            });
            let mut network = network.lock();
            network.send_in_range_inclusive_instance(
                *from_actor_id,
                instance,
                FromServer::PacketSegment(actor_cast, *from_actor_id),
                DestinationNetwork::ZoneClients,
            );
            if let NetworkedActor::Player { .. } = actor {
                set_casting(&mut network, *from_actor_id, true);
            }
        }

        // Retail tells the player each action's recast as they use it (ActorControlSelf 17, with the cast bar or the
        // action's effect; Bob's Chronofoil captures, exact for 5,394 of 6,043 GCDs): the GCD's 2.5 s (or whatever)
        // sped up by Spell or Skill Speed and haste, like a cast time; others their Recast100ms, times their charges.
        if request.action_type == ActionType::Action
            && let NetworkedActor::Player { .. } = actor
            && let Some((cooldown_group, recast_100ms, max_charges)) = recast
            && cooldown_group > 0
            // A weaponskill or spell with no recast of its own still gets the shortest GCD: the Praetorium's armour's
            // Photon Stream (1129, Recast100ms 0, group 58) was [57, 1129, 150] every use (Bob's capture 35e30205).
            && (recast_100ms > 0 || crate::client_rules::recast_uses_speed(category, 1))
        {
            // As the client works it out (`client_rules`, ActionManager.GetAdjustedRecastTime and GetMaxCharges): the
            // row's recast plus its learnt traits' (Enhanced Swiftcast's -20 s...), sped up by speed and haste for a
            // weaponskill or spell with one charge at the player's level (never under 1.5 s); otherwise times its
            // charges at the highest level (RecastDetail.Total is the whole gauge, which the client's
            // GetRecastTimeForGroup cuts down while the extra charges aren't learnt): retail sent 60 s for Divine
            // Benison and 120 s for Tetragrammaton to a white mage synced to 80, below their level 88 and 98 charge
            // traits (Chronofoil capture 0.1). Every trait in the client's tables has no quest.
            let common = actor.get_common_spawn();
            let (class_job, level) = (common.classjob_id, common.level);
            let (charges, gauge_charges, trait_ms) = {
                let mut game_data = game_data.lock();
                let no_quest = |_: u32| true;
                (
                    crate::client_rules::max_charges(
                        &mut game_data,
                        request.action_id,
                        max_charges,
                        class_job,
                        level,
                        &no_quest,
                    ),
                    crate::client_rules::max_charges(
                        &mut game_data,
                        request.action_id,
                        max_charges,
                        class_job,
                        u8::MAX,
                        &no_quest,
                    ),
                    crate::client_rules::recast_trait_ms(
                        &mut game_data,
                        request.action_id,
                        class_job,
                        level,
                        &no_quest,
                    ),
                )
            };
            let recast = (recast_100ms as i32 * 100 + trait_ms).max(0) as u32;
            let recast_ms = if crate::client_rules::recast_uses_speed(category, charges) {
                parameters.get_adjusted_recast_time(category, recast).max(0) as u32
            } else {
                recast * gauge_charges.max(1) as u32
            };
            let ipc =
                ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                    category: ActorControlCategory::SetCooldownTimerMax {
                        cooldown_group: cooldown_group as u32 - 1,
                        action_id: request.action_id,
                        milliseconds: recast_ms / 10,
                    },
                }));
            let mut network = network.lock();
            network.send_to_by_actor_id(
                *from_actor_id,
                FromServer::PacketSegment(ipc, *from_actor_id),
                DestinationNetwork::ZoneClients,
            );
        }

        // An item's recast, as retail told it: its ItemAction's own action (an Action row, whose group it is) and the
        // Item row's Cooldowns.
        if request.action_type == ActionType::Item
            && let NetworkedActor::Player { .. } = actor
        {
            let (item, high_quality) = item_and_hq(request.action_id);
            let recast = game_data.lock().item_recast(item, high_quality);
            if let Some((cooldown_group, action_id, centiseconds)) = recast {
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(
                    ActorControlSelf {
                        category: ActorControlCategory::SetCooldownTimerMax {
                            cooldown_group,
                            action_id,
                            milliseconds: centiseconds,
                        },
                    },
                ));
                network.lock().send_to_by_actor_id(
                    *from_actor_id,
                    FromServer::PacketSegment(ipc, *from_actor_id),
                    DestinationNetwork::ZoneClients,
                );
            }
        }

        // A cast lands as its bar ends. Retail sends a player's ActionEffect half a second before that (Bob's Chronofoil
        // captures: 0.50-0.54 s early for 4,165 of 4,805 casts of 1.1 to 7.7 s), but the target's side (its health,
        // aggro, death) only comes with the result, 1.07 s after that effect; Kawari applies an action's effects when
        // it sends them, so landing early took the target's health off before the bar had ended (Bob's 2026-10-21
        // bundle). Moving in the last half second doesn't interrupt it (slidecasting, `server/mod.rs`.) Moving never
        // interrupts summoning a mount: 266 of the 439 mount summons in Connor's Chronofoil captures (2026-11-03 to 09)
        // were made on the run, 2 to 5.6 yalms covered during the bar from its start, and none of the 439 was
        // cancelled.
        let lands_after = adjusted_cast_time;

        toll_as_an_action_begins(
            &network,
            instance,
            *from_actor_id,
            request.action_id,
            adjusted_cast_time > 0,
        );

        instance.insert_task(
            *from_id,
            *from_actor_id,
            Duration::from_millis(lands_after as u64),
            QueuedTaskData::CastAction {
                request: request.clone(),
                interruptible: adjusted_cast_time > 0 && request.action_type != ActionType::Mount,
            },
        );

        return true;
    }

    false
}

/// A key item used on something (ActionRequest of type EventItem), as retail does it (Bob's Chronofoil capture of
/// 2026-10-18, Out of House and Home): its cast bar (ActorCast with the EventItem's Action as the spell, the item as
/// the action and its CastTime), then, when the bar ends (`use_event_item`), the use itself.
fn start_event_item(
    data: Arc<Mutex<WorldServer>>,
    game_data: Arc<Mutex<GameData>>,
    network: Arc<Mutex<NetworkState>>,
    from_id: ClientId,
    from_actor_id: ObjectId,
    request: &ActionRequest,
) {
    let Some(info) = game_data.lock().get_event_item(request.action_id) else {
        tracing::warn!(
            "{} isn't an event item, ignoring its use",
            request.action_id
        );
        return;
    };

    let mut data = data.lock();
    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
        return;
    };
    let Some(actor) = instance.find_actor(from_actor_id) else {
        return;
    };
    if info.cast_time_ms > 0 {
        let actor_cast = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorCast {
            spell_id: info.action,
            action_id: request.action_id,
            action_type: request.action_type,
            omen_delay: 0,
            cast_time: info.cast_time_ms as f32 / 1000.0,
            target: request.target.object_id,
            rotation: request.rotation1,
            interruptible: false,
            ballista_entity_id: ObjectId::default(),
            position: actor.position(),
        });
        let mut network = network.lock();
        network.send_in_range_inclusive_instance(
            from_actor_id,
            instance,
            FromServer::PacketSegment(actor_cast, from_actor_id),
            DestinationNetwork::ZoneClients,
        );
        if let NetworkedActor::Player { .. } = actor {
            set_casting(&mut network, from_actor_id, true);
        }
    }
    // Moving cancels it like any cast (`CastAction`, which `execute_queued_task` sends to `use_event_item`.)
    instance.insert_task(
        from_id,
        from_actor_id,
        Duration::from_millis(info.cast_time_ms as u64),
        QueuedTaskData::CastAction {
            request: request.clone(),
            interruptible: info.cast_time_ms > 0,
        },
    );
}

/// The key item's cast bar ended: retail's ActionEffect (the EventItem's Action as the animation, no effects, a 0.1 s
/// lock), then the quest's event, started by the zone connection (`FromServer::EventItemUsed`.) Used on a battle NPC,
/// the item can do something to it (`event_item_effects`: Factual Folklore's ITEM0 on its giant, statuses and its
/// health down to a fifth): retail's ActionEffect then lists the statuses and an EffectResult follows with its new
/// health and them; and the quest's event gets the NPC's BNpcBase as `BASE_ID` (its ENEMY.)
pub fn use_event_item(
    network: Arc<Mutex<NetworkState>>,
    data: Arc<Mutex<WorldServer>>,
    game_data: Arc<Mutex<GameData>>,
    from_id: ClientId,
    from_actor_id: ObjectId,
    request: &ActionRequest,
) {
    let spell_id = game_data
        .lock()
        .get_event_item(request.action_id)
        .map(|info| info.action)
        .unwrap_or_default();
    let mut data = data.lock();
    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
        return;
    };
    let Some(actor) = instance.find_actor(from_actor_id) else {
        return;
    };
    let rotation = actor.rotation();
    let target_id = request.target.object_id;
    let (bnpc_base, weakening) = match instance.find_actor(target_id) {
        Some(NetworkedActor::Npc { spawn, .. }) => (
            Some(spawn.common.base_id),
            crate::event_item_effects::effects(request.action_id),
        ),
        _ => (None, None),
    };
    // One that needs its target weakened first does nothing to a healthier one, and the quest's script says so.
    let worked = match (instance.find_actor(target_id), weakening) {
        (Some(NetworkedActor::Npc { spawn, .. }), Some(weakening)) => {
            crate::event_item_effects::works(
                weakening,
                spawn.common.health_points,
                spawn.common.max_health_points,
            )
        }
        _ => true,
    };
    let weakening = weakening.filter(|_| worked);
    let mut effects = [TargetEffect::default(); 8];
    if let Some(weakening) = weakening {
        for (slot, status) in effects.iter_mut().zip(&weakening.statuses) {
            *slot = TargetEffect(TargetEffectKind::GainEffect {
                unk1: status.unk1,
                unk2: 0,
                param: 0,
                unk3: 0,
                effect_id: status.id,
                duration: status.duration,
            });
        }
    }
    let effect_sequence = {
        let mut network = network.lock();
        let effect_sequence = network.global_action_sequence;
        let ipc = ActionEffect {
            animation_target_id: request.target,
            targets: vec![request.target],
            action_id: request.action_id,
            animation_lock: weakening
                .and_then(|weakening| weakening.animation_lock)
                .unwrap_or(EVENT_ITEM_ANIMATION_LOCK),
            rotation,
            spell_id,
            source_sequence: request.sequence,
            action_type: ActionType::EventItem,
            global_sequence: effect_sequence,
            effects,
            ..Default::default()
        }
        .package()
        .unwrap();
        network.global_action_sequence += 1;
        network.send_in_range_inclusive_instance(
            from_actor_id,
            instance,
            FromServer::PacketSegment(ipc, from_actor_id),
            DestinationNetwork::ZoneClients,
        );
        effect_sequence
    };

    if let Some(weakening) = weakening {
        let mut entries = [EffectEntry::default(); 4];
        for (index, status) in weakening.statuses.iter().enumerate() {
            gain_effect_instance(
                network.clone(),
                from_id,
                instance,
                target_id,
                status.id,
                0,
                status.duration,
                from_actor_id,
                false,
            );
            if let Some(entry) = entries.get_mut(index) {
                *entry = EffectEntry {
                    index: index as u8,
                    id: status.id,
                    duration: status.duration,
                    source_actor_id: from_actor_id,
                    ..Default::default()
                };
            }
        }
        if let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor_mut(target_id) {
            let (health, max_health) = crate::event_item_effects::weakened(
                weakening,
                spawn.common.health_points,
                spawn.common.max_health_points,
            );
            spawn.common.health_points = health;
            spawn.common.max_health_points = max_health;
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::EffectResult(EffectResult {
                count: 1,
                global_sequence: effect_sequence,
                target_id,
                health_points: health,
                max_health_points: max_health,
                resource_points: spawn.common.resource_points,
                classjob_id: spawn.common.classjob_id,
                entry_count: weakening.statuses.len().min(4) as u8,
                statuses: entries,
                ..Default::default()
            }));
            network.lock().send_in_range_inclusive_instance(
                target_id,
                instance,
                FromServer::PacketSegment(ipc, target_id),
                DestinationNetwork::ZoneClients,
            );
        }
        process_effects_list(network.clone(), instance, target_id);
    }

    // The item takes the NPC: it fades as the quest's event starts and goes 0.63 s later.
    if weakening.is_some_and(|weakening| weakening.captures) && bnpc_base.is_some() {
        network.lock().send_ac_in_range_instance(
            instance,
            target_id,
            ActorControlCategory::FadeOut {
                actor: target_id,
                kind: CAPTURE_FADE.0,
                unk: CAPTURE_FADE.1,
                time: CAPTURE_FADE.2,
            },
        );
        instance.insert_task(
            ClientId::default(),
            ObjectId::default(),
            CAPTURED_AFTER,
            QueuedTaskData::Captured {
                actor_id: target_id,
                quietly: weakening.is_some_and(|weakening| weakening.quiet),
            },
        );
    }

    network.lock().send_to(
        from_id,
        FromServer::EventItemUsed(request.action_id, request.target, bnpc_base, worked),
        DestinationNetwork::ZoneClients,
    );
}

/// Retail's ActorControl 607 from a battle NPC a key item took (`[itself, 2, 197, 100]`) and how long after it the
/// NPC went (Don't Let the Cat out of the Bag, Bob's Chronofoil capture 651981e7, 2026-11-16.)
const CAPTURE_FADE: (u32, u32, u32) = (2, 197, 100);
const CAPTURED_AFTER: Duration = Duration::from_millis(630);

/// What retail's ActionEffect for a key item's use locks (0.1 s, Bob's 2026-10-18 capture.)
const EVENT_ITEM_ANIMATION_LOCK: f32 = 0.1;

/// How long after a ground-targeted key item lands its quest event starts (retail: 1.23-1.28 s after the AoeEffect8,
/// three throws that landed on Rock of Rancor's destination, Bob's Chronofoil captures of 2026-11-01.)
const EVENT_ITEM_ON_GROUND_EVENT_DELAY: Duration = Duration::from_millis(1250);

/// How far from where a ground-targeted key item lands its object can be, when the Action sheet gives its Action no
/// EffectRange: a guess, between retail's throws that landed on Rock of Rancor's destination (within 0.4 yalms of each
/// other) and those that didn't (3.3 and 4.0 yalms from them.)
const EVENT_ITEM_ON_GROUND_FALLBACK_RADIUS: f32 = 2.0;

/// A key item thrown or placed on the ground (ActionRequestGroundTargeted of type EventItem: Rock of Rancor's firesand,
/// HOWTO_GT), as retail does it (Bob's Chronofoil captures 412ba91d, b166797f and 7d85c539 of 2026-11-01, five throws):
/// the recast of the EventItem's Action (ActorControlSelf 17: group 63, 1276, 500), its cast bar on no one with the
/// spot it's aimed at (ActorCast: target 0xE0000000, rotation 0, the spot packed), then, when the bar ends,
/// `event_item_on_ground_landed`. Kawari used to take it as a use on the player: the throw landed at their feet and the
/// event started on them, which no quest listens for (Bob's bundle 20261101-213135.)
fn start_event_item_on_ground(
    data: Arc<Mutex<WorldServer>>,
    game_data: Arc<Mutex<GameData>>,
    network: Arc<Mutex<NetworkState>>,
    from_id: ClientId,
    from_actor_id: ObjectId,
    request: &ActionRequest,
    position: Position,
) {
    let (info, recast) = {
        let mut game_data = game_data.lock();
        let Some(info) = game_data.get_event_item(request.action_id) else {
            tracing::warn!(
                "{} isn't an event item, ignoring its use",
                request.action_id
            );
            return;
        };
        let recast = game_data.get_action_recast(info.action as u32);
        (info, recast)
    };

    let mut data = data.lock();
    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
        return;
    };
    {
        let mut network = network.lock();
        if let Some((cooldown_group, recast_100ms, _)) = recast
            && cooldown_group > 0
            && recast_100ms > 0
        {
            let ipc =
                ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                    category: ActorControlCategory::SetCooldownTimerMax {
                        cooldown_group: cooldown_group as u32 - 1,
                        action_id: info.action as u32,
                        milliseconds: recast_100ms as u32 * 10,
                    },
                }));
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::PacketSegment(ipc, from_actor_id),
                DestinationNetwork::ZoneClients,
            );
        }
        let actor_cast = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorCast {
            spell_id: info.action,
            action_id: request.action_id,
            action_type: request.action_type,
            omen_delay: 0,
            cast_time: info.cast_time_ms as f32 / 1000.0,
            target: ObjectId::default(),
            // 0 in the packet, as retail's.
            rotation: -std::f32::consts::PI,
            interruptible: false,
            ballista_entity_id: ObjectId::default(),
            position,
        });
        network.send_in_range_inclusive_instance(
            from_actor_id,
            instance,
            FromServer::PacketSegment(actor_cast, from_actor_id),
            DestinationNetwork::ZoneClients,
        );
        // Casting through the bar, as any event item's cast (retail's Condition 4 with the ActorCast, off with the
        // effect: Bob's Chronofoil captures da3b6285 and 10108225); the task's landing takes it off (`server/mod.rs`.)
        set_casting(&mut network, from_actor_id, true);
    }
    instance.insert_task(
        from_id,
        from_actor_id,
        Duration::from_millis(info.cast_time_ms as u64),
        QueuedTaskData::EventItemOnGround {
            request: request.clone(),
            position,
            landed_on: None,
        },
    );
}

/// A ground-targeted key item's cast bar ended (`landed_on` None): retail's AoeEffect8 at the spot, on no one, listing
/// the event object it landed on with no effects (the nearest within the EffectRange of the EventItem's Action, the
/// zone's layout ones included: retail listed Rock of Rancor's destination, the client's own object, by its layout ID);
/// two of retail's five throws landed on nothing (3.3 and 4.0 yalms from where the others did) and that was all. One
/// that landed on something starts the quest's event on it a little later (the task again, with `landed_on`: then
/// `FromServer::EventItemUsed`, as for a key item used on something.)
pub fn event_item_on_ground_landed(
    network: Arc<Mutex<NetworkState>>,
    data: Arc<Mutex<WorldServer>>,
    game_data: Arc<Mutex<GameData>>,
    from_id: ClientId,
    from_actor_id: ObjectId,
    request: &ActionRequest,
    position: Position,
    landed_on: Option<ObjectTypeId>,
) {
    if let Some(target) = landed_on {
        network.lock().send_to(
            from_id,
            FromServer::EventItemUsed(request.action_id, target, None, true),
            DestinationNetwork::ZoneClients,
        );
        return;
    }

    let (spell_id, radius) = {
        let mut game_data = game_data.lock();
        let spell_id = game_data
            .get_event_item(request.action_id)
            .map(|info| info.action)
            .unwrap_or_default();
        let radius = game_data
            .get_action_info(spell_id as u32)
            .map(|info| info.effect_range as f32)
            .filter(|range| *range > 0.0)
            .unwrap_or(EVENT_ITEM_ON_GROUND_FALLBACK_RADIUS);
        (spell_id, radius)
    };

    let mut data = data.lock();
    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
        return;
    };
    let hit = instance
        .zone
        .event_object_near(position.0, radius)
        .map(|object| ObjectTypeId {
            object_id: ObjectId(object.layout_id),
            object_type: ObjectTypeKind::EObjOrNpc,
        });
    tracing::info!(
        "Key item {} landed at {:?} (within {radius} yalms: {hit:?})",
        request.action_id,
        position.0
    );
    {
        let mut network = network.lock();
        let targets: Vec<ObjectTypeId> = hit.into_iter().collect();
        let ipc = AoeEffect {
            animation_target_id: ObjectTypeId::default(),
            action_id: request.action_id,
            global_sequence: network.global_action_sequence,
            animation_lock: EVENT_ITEM_ANIMATION_LOCK,
            source_sequence: request.sequence,
            rotation: request.rotation1,
            spell_id,
            action_type: ActionType::EventItem,
            effects: vec![[TargetEffect::default(); 8]; targets.len()],
            targets,
            position,
            ..Default::default()
        }
        .package()
        .unwrap();
        network.global_action_sequence += 1;
        network.send_in_range_inclusive_instance(
            from_actor_id,
            instance,
            FromServer::PacketSegment(ipc, from_actor_id),
            DestinationNetwork::ZoneClients,
        );
    }
    if hit.is_some() {
        instance.insert_task(
            from_id,
            from_actor_id,
            EVENT_ITEM_ON_GROUND_EVENT_DELAY,
            QueuedTaskData::EventItemOnGround {
                request: request.clone(),
                position,
                landed_on: hit,
            },
        );
    }
}

/// Whether an action is aimed at something the server doesn't have as an actor: an event NPC or object the client
/// places itself (the wounded Wood Wailer Trial by Water has you heal.)
pub fn targets_event_object(
    instance: &Instance,
    from_actor_id: ObjectId,
    request: &ActionRequest,
) -> bool {
    let target = request.target.object_id;
    request.action_type == ActionType::Action
        && target.is_valid()
        && target != from_actor_id
        && instance.find_actor(target).is_none()
}

/// An action's cast on an event NPC or object ended. As retail (Bob's Chronofoil capture b23b91ef, Cure on Trial by
/// Water's wounded Wood Wailer): the ActionEffect on it (retail's carried a heal Kawari doesn't show), then, as the action
/// lands, the quest's event of type ActionResult with the action as its argument, which the zone connection starts if a
/// quest listens for it (`event_npcs_hear_of`.)
pub fn use_action_on_event_object(
    network: Arc<Mutex<NetworkState>>,
    data: Arc<Mutex<WorldServer>>,
    game_data: Arc<Mutex<GameData>>,
    from_id: ClientId,
    from_actor_id: ObjectId,
    request: &ActionRequest,
) {
    let has_cast_time = game_data
        .lock()
        .get_casttime(request.action_id)
        .is_some_and(|(_, cast_time)| cast_time > 0);
    let mut data = data.lock();
    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
        return;
    };
    let Some(actor) = instance.find_actor(from_actor_id) else {
        return;
    };
    {
        let mut network = network.lock();
        let ipc = ActionEffect {
            animation_target_id: request.target,
            targets: vec![request.target],
            action_id: request.action_id,
            animation_lock: animation_lock(ActionType::Action, request.action_id, has_cast_time),
            rotation: actor.rotation(),
            spell_id: request.action_id as u16,
            source_sequence: request.sequence,
            action_type: ActionType::Action,
            global_sequence: network.global_action_sequence,
            ..Default::default()
        }
        .package()
        .unwrap();
        network.global_action_sequence += 1;
        network.send_in_range_inclusive_instance(
            from_actor_id,
            instance,
            FromServer::PacketSegment(ipc, from_actor_id),
            DestinationNetwork::ZoneClients,
        );
    }
    event_npcs_hear_of(
        instance,
        from_id,
        from_actor_id,
        request.action_id,
        vec![request.target],
    );
}

/// The quest's event for an action on event NPCs or objects comes as the action lands (`landings::after`): retail's
/// EventStart of type ActionResult came each action's own time after its effect, the same as its EffectResult on anyone
/// else: 0.49 s after 31, 0.62 after 11385, 1.02 after 120, 1.07 after 53, 1.42 after 97 and 48515 (42 in Bob's and
/// Connor's Chronofoil captures.) Kawari's came with the effect until 2026-12-29.
fn event_npcs_hear_of(
    instance: &mut Instance,
    from_id: ClientId,
    from_actor_id: ObjectId,
    action: u32,
    targets: Vec<ObjectTypeId>,
) {
    instance.insert_task(
        from_id,
        from_actor_id,
        landings::after(ActionType::Action, action, false),
        QueuedTaskData::ActionOnEventObjects { action, targets },
    );
}

/// The most an area action's effect names (AoeEffect8.)
const MOST_EVENT_NPCS: usize = 8;

/// A player's action of the Event category with an area round its user (Sleigh Bells Ring's bell, 48515, 8 yalms: the
/// sleigh's own action, no target asked for) lands on the event NPCs and event objects of the layout inside it, which the
/// client places itself. True if this was one.
///
/// Retail's nine (Bob's Chronofoil captures 0b3334f2 and 1e72789c, 2026-12-29): AoeEffect8 with up to eight of them by
/// layout ID, or ActionEffect1 when there's one; effects 61 and 27 (the action's ID) on an NPC and none on an object; and a
/// quest's event as it lands on one the quest listens for, nothing otherwise. They were picked from the layout, not from
/// what the client shows: NPCs of the Starlight of 2021 and an object of 2017's were among them, though neither festival
/// was on. (Two NPCs of the zone within reach weren't, 1146392 and 2217679, once; why isn't known.)
pub fn use_action_among_event_npcs(
    network: Arc<Mutex<NetworkState>>,
    data: Arc<Mutex<WorldServer>>,
    game_data: Arc<Mutex<GameData>>,
    from_id: ClientId,
    from_actor_id: ObjectId,
    request: &ActionRequest,
) -> bool {
    let is_player = || {
        data.lock()
            .find_actor_instance(from_actor_id)
            .and_then(|instance| instance.find_actor(from_actor_id))
            .is_some_and(|actor| matches!(actor, NetworkedActor::Player { .. }))
    };
    if request.action_type != ActionType::Action || !is_player() {
        return false;
    }
    let radius = {
        let mut game_data = game_data.lock();
        let is_event = game_data
            .get_casttime(request.action_id)
            .is_some_and(|(category, _)| category == ActionCategory::Event);
        game_data
            .get_action_info(request.action_id)
            .filter(|info| is_event && info.is_area_of_effect() && info.range == 0)
            .map(|info| info.effect_range as f32 + PLAYER_HITBOX_RADIUS)
    };
    let Some(radius) = radius else {
        return false;
    };
    let mut data = data.lock();
    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
        return true;
    };
    let Some(actor) = instance.find_actor(from_actor_id) else {
        return true;
    };
    let (position, rotation) = (actor.position(), actor.rotation());
    let mut near = instance.zone.event_npcs_near(position.0, radius);
    near.truncate(MOST_EVENT_NPCS);
    let targets: Vec<ObjectTypeId> = near
        .iter()
        .map(|(id, _)| ObjectTypeId {
            object_id: ObjectId(*id),
            object_type: ObjectTypeKind::EObjOrNpc,
        })
        .collect();
    let effects: Vec<[TargetEffect; 8]> = near
        .iter()
        .map(|(_, is_object)| event_npc_effects(request.action_id, *is_object))
        .collect();
    {
        let mut network = network.lock();
        let animation_lock = animation_lock(ActionType::Action, request.action_id, false);
        let ipc = if let [target] = targets[..] {
            ActionEffect {
                animation_target_id: ObjectTypeId::default(),
                targets: vec![target],
                action_id: request.action_id,
                animation_lock,
                rotation,
                spell_id: request.action_id as u16,
                source_sequence: request.sequence,
                action_type: ActionType::Action,
                global_sequence: network.global_action_sequence,
                effects: effects[0],
                ..Default::default()
            }
            .package()
        } else {
            AoeEffect {
                animation_target_id: ObjectTypeId::default(),
                action_id: request.action_id,
                global_sequence: network.global_action_sequence,
                animation_lock,
                source_sequence: request.sequence,
                rotation,
                spell_id: request.action_id as u16,
                action_type: ActionType::Action,
                effects,
                targets: targets.clone(),
                ..Default::default()
            }
            .package()
        }
        .unwrap();
        network.global_action_sequence += 1;
        network.send_in_range_inclusive_instance(
            from_actor_id,
            instance,
            FromServer::PacketSegment(ipc, from_actor_id),
            DestinationNetwork::ZoneClients,
        );
    }
    if !targets.is_empty() {
        event_npcs_hear_of(instance, from_id, from_actor_id, request.action_id, targets);
    }
    true
}

/// What a quest's area action shows on an event NPC (`3D 00 00 00 00 00 00 00`, `1B 00 00 00 00 80`, the action), and on an
/// event object (nothing), every time of retail's nine (`use_action_among_event_npcs`.)
pub(crate) fn event_npc_effects(action: u32, is_object: bool) -> [TargetEffect; 8] {
    let mut effects = [TargetEffect::default(); 8];
    if !is_object {
        effects[0] = TargetEffect(TargetEffectKind::SummonCompanion {
            param0: 0,
            param1: 0,
            param2: 0,
            param3: 0,
            param4: 0,
            value: 0,
        });
        effects[1] = TargetEffect(TargetEffectKind::ExecuteCombo {
            sequence: 0,
            unk2: 0,
            unk3: 0,
            unk4: 0,
            unk5: 0x80,
            action_id: action as u16,
        });
    }
    effects
}

/// Executes an action, and returns a list of Tasks that must be executed by the client.
pub fn execute_action(
    network: Arc<Mutex<NetworkState>>,
    data: Arc<Mutex<WorldServer>>,
    game_data: Arc<Mutex<GameData>>,
    lua: Arc<Mutex<KawariLua>>,
    from_id: ClientId,
    from_actor_id: ObjectId,
    request: ActionRequest,
) {
    // A word typed in Keybound Brawler is the game's (`keybound.rs`), not a fight's.
    if request.action_type == ActionType::Action
        && crate::server::keybound::is_word(request.action_id)
    {
        let mut data = data.lock();
        if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
            && crate::server::keybound::player_action(&network, instance, from_actor_id, &request)
        {
            return;
        }
    }

    // Who's at war with the players' side (`area_side`.)
    let players_enemies = game_data.lock().get_battalion_enemies(PLAYER_BATTALION);
    let mut lua_player = LuaPlayer {
        player_data: PlayerData::default(),
        status_effects: StatusEffects::default(),
        queued_tasks: Vec::new(),
        zone_data: LuaZone::default(),
        base_parameters: BaseParameters::default(),
        current_level: 0,
        scene_error_code: 0,
        ..Default::default()
    };
    // TODO: maybe move these misc effects to their own dedicated functions or something? I had some trouble remembering where this was
    // We need to set the player's mount id in their common spawn so both pillion works and also letting players see this existing actor's mount when they spawn.
    if request.action_type == ActionType::Mount {
        let mut data = data.lock();
        let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
            return;
        };

        let Some(actor) = instance.find_actor_mut(from_actor_id) else {
            return;
        };

        let common = actor.get_common_spawn_mut();

        common.current_mount = request.action_id as u16;
        common.mode = CharacterMode::Mounted;

        {
            let mut network = network.lock();
            let msg = FromServer::SetCurrentMount(common.current_mount);
            network.send_to_by_actor_id(from_actor_id, msg, DestinationNetwork::ZoneClients);
        }

        // The mount appears a moment after the effect, as retail's (`MOUNT_ARRIVES_AFTER`.)
        let barding = (request.action_id == companion::COMPANION_MOUNT as u32)
            .then(|| companion::mount_bytes(&data, from_actor_id))
            .flatten();
        if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
            instance.insert_task(
                from_id,
                from_actor_id,
                MOUNT_ARRIVES_AFTER,
                QueuedTaskData::MountArrives {
                    segment: mount_segment(request.action_id, barding),
                },
            );
        }

        // Riding one's own chocobo: others see its barding, and the companion, if it's out, goes in.
        if request.action_id == companion::COMPANION_MOUNT as u32 {
            if let Some((barding, color)) = companion::barding(&data, from_actor_id)
                && let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                && let Some(actor) = instance.find_actor_mut(from_actor_id)
            {
                let common = actor.get_common_spawn_mut();
                common.mount_head = barding[0];
                common.mount_body = barding[1];
                common.mount_feet = barding[2];
                common.mount_color = color;
            }
            companion::mounted(&mut data, &mut network.lock(), from_actor_id);
        }
    }

    // An NPC on retail's auto-attack clock: this action puts its next one off (`AutoAttackClock::after`.)
    if request.action_type == ActionType::Action {
        let mut data = data.lock();
        if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
            crate::server::npc_behavior::auto_attack_after_action(
                instance,
                from_actor_id,
                request.action_id,
                Instant::now(),
            );
        }
    }

    // The accessory comes out a moment after the effect (`ORNAMENT_ARRIVES_AFTER`.)
    if request.action_type == ActionType::Ornament
        && let Some(instance) = data.lock().find_actor_instance_mut(from_actor_id)
    {
        instance.insert_task(
            from_id,
            from_actor_id,
            ORNAMENT_ARRIVES_AFTER,
            QueuedTaskData::OrnamentArrives {
                id: request.action_id,
            },
        );
    }

    // Targeting/cost info, only relevant to normal actions.
    let action_info;
    let has_cast_time;
    let action_category;
    {
        let mut game_data = game_data.lock();
        if request.action_type == ActionType::Action {
            action_info = game_data.get_action_info(request.action_id);
            let cast = game_data.get_casttime(request.action_id);
            has_cast_time = cast.is_some_and(|(_, cast_time)| cast_time > 0);
            action_category = cast.map(|(category, _)| category);
        } else {
            action_info = None;
            has_cast_time = false;
            action_category = None;
        }
    }

    // Party members are needed to figure out who area-of-effect heals and buffs hit.
    let party_members: Vec<ObjectId> = if action_info.is_some_and(|info| info.is_area_of_effect()) {
        // (A familiar's are its master and their party.)
        let master = data
            .lock()
            .find_actor_instance(from_actor_id)
            .and_then(|instance| familiar::master_of(instance, from_actor_id));
        let network = network.lock();
        let party: Vec<ObjectId> = party_of(&network, master.unwrap_or(from_actor_id));
        master.into_iter().chain(party).collect()
    } else {
        Vec::new()
    };

    let in_combo;
    let preserves_combo;
    let combo_action_id;
    let takes_part_in_combos;
    {
        let mut game_data = game_data.lock();
        // An item's ID isn't an action's (`GameData::get_combo_action`.)
        combo_action_id = if request.action_type == ActionType::Action {
            game_data.get_combo_action(request.action_id)
        } else {
            0
        };
        takes_part_in_combos = request.action_type == ActionType::Action
            && game_data.takes_part_in_combos(request.action_id);
        preserves_combo = request.action_type == ActionType::Action
            && game_data.preserves_combo(request.action_id);

        let data = data.lock();
        let Some(instance) = data.find_actor_instance(from_actor_id) else {
            return;
        };

        let Some(actor) = instance.find_actor(from_actor_id) else {
            return;
        };

        // A party bot's combo steps count as a player's: they never did, so its Riot Blade, Rage of Halone and
        // Disembowel always hit for their potency out of combo (135, 79 and 126 where Fast Blade did 119 and True
        // Thrust 153, Bob's bundle 20261110-134659), and the bots dealt 31-45 a second where retail's Duty Support
        // members dealt 45-75 (Chronofoil capture 1cefedf4).
        in_combo = match actor {
            NetworkedActor::Player {
                last_combo_action, ..
            } => combo_action_id == *last_combo_action,
            NetworkedActor::Npc { rotation_state, .. }
                if instance.party_bots.contains_key(&from_actor_id) =>
            {
                rotation_state.continues_combo(
                    request.action_id,
                    combo_action_id as u32,
                    Instant::now(),
                )
            }
            _ => false,
        };
    }

    let mut effects_builder;
    let common_spawn;
    // An NPC's own animation lock and swing (see `Timeline::animation_locks`.)
    let npc_animation_lock: Option<f32>;
    let npc_auto_attack: bool;
    let from_npc: bool;
    // Which way an NPC faced as it began casting this: its hit goes out that way (it turned back to its target in the
    // tick the cast ended, and Kottos' Catapult swung the tank's way, Bob's bundle of 2026-10-26.)
    let npc_cast_rotation: Option<f32>;
    // Which way to the action's target, if it's another actor here: a single-target action goes out facing it, as
    // every retail one does (Bob, 2026-11-21: "enemies and allies don't always follow the policy of facing the target
    // of their attack unless their doing AOE's".)
    let facing_target: Option<f32>;
    // Other players caught in an enemy's area attack, with what it does to each of them.
    let mut area_bystanders: Vec<(ObjectId, Vec<TargetEffect>)> = Vec::new();
    // Who evaded it with a status (`EffectsBuilder::evaded_with`), and whether the director hears of its landing
    // whoever cast it (`EffectsBuilder::heard`.)
    let mut evaded_by: Vec<ObjectId> = Vec::new();
    // Who blocked it (`modifiers::blocks`.)
    let mut blocked: Vec<ObjectId> = Vec::new();
    let mut heard = false;
    {
        let data = data.lock();

        let Some(instance) = data.find_actor_instance(from_actor_id) else {
            return;
        };

        let Some(actor) = instance.find_actor(from_actor_id) else {
            return;
        };

        // Fill in the actor id: this is needed for things like teleporting to housing estates to work!
        lua_player.player_data.character.actor_id = from_actor_id; // TODO: If this messes up NPCs in some fashion, it's okay to move it into the match below

        match actor {
            NetworkedActor::Player {
                teleport_query,
                parameters,
                spawn,
                homepoint,
                conditions,
                ..
            } => {
                lua_player.in_combat = conditions.has_condition(Condition::InCombat);
                lua_player.player_data.teleport_query = teleport_query.clone();
                lua_player.base_parameters = parameters.clone();
                lua_player.player_data.character.content_id = spawn.content_id as i64;
                lua_player.player_data.aetheryte.homepoint = *homepoint;
            }
            NetworkedActor::Npc { parameters, .. } => {
                lua_player.base_parameters = parameters.clone()
            }
            _ => {}
        }
        // Its job gauge (a player's, or a party bot's own), for scripts (`player:gauge`.)
        lua_player.gauge = match actor {
            NetworkedActor::Player { job_gauge, .. } => job_gauge.named(),
            // A familiar's: its master's.
            _ if familiar::is_familiar(instance, from_actor_id) => {
                match instance.find_actor(common_owner(actor)) {
                    Some(NetworkedActor::Player { job_gauge, .. }) => job_gauge.named(),
                    _ => Vec::new(),
                }
            }
            _ => instance
                .party_bots
                .get(&from_actor_id)
                .map(|bot| bot.gauge.named())
                .unwrap_or_default(),
        };
        // Let scripts check the caster's buffs (e.g. Freecure, Sacred Sight.)
        // (A familiar's script sees its master's: Aetheric Burst under Lingering Vantage.)
        let looked_at = familiar::master_of(instance, from_actor_id)
            .and_then(|master| instance.find_actor(master))
            .unwrap_or(actor);
        if let Some(status_effects) = looked_at.status_effects() {
            lua_player.status_effects = status_effects.clone();
        }

        common_spawn = actor.get_common_spawn().clone();
        // (Not one that never turns, `Timeline::fixed`: retail's Leviathan struck his tank 26 yalms off to his side
        // facing where he was put, 107 times of 107 in Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2.)
        facing_target = (request.target.object_id != from_actor_id
            && !crate::server::npc_behavior::stays_put(actor))
        .then(|| instance.find_actor(request.target.object_id))
        .flatten()
        .and_then(|target| facing_towards(common_spawn.position.0, target.position().0));
        // Its own cast record, or the request's facing (an NPC's request carries the way it faced as the cast began)
        // when another action's record took its place as the cast ended: Heavy Swing, due the tick Rive went off,
        // sent Rive towards 1771 though its omen pointed at the player (The Lominsan Way, Bob's bundle 20261104-190047.)
        npc_cast_rotation = match actor {
            NetworkedActor::Npc { cast, .. } => Some(crate::gamedata::attack_rotation(
                request.action_id,
                own_cast(cast, request.action_id).map_or(request.rotation1, |cast| cast.rotation),
            )),
            _ => None,
        };
        // Retail's NPC auto-attacks lock for 0.1 s and swing one of three ways, like a player's (Bob's Copperbell Mines
        // captures of 2026-10-25: 870 and 872, 0.1 every time, 0/1/2 a third each over 547); their other actions carry
        // a lock of their own, the same every use (the timeline's `animation_locks`). Kawari sent 0.6 and swing 0.
        from_npc = matches!(actor, NetworkedActor::Npc { .. });
        (npc_animation_lock, npc_auto_attack) = match actor {
            NetworkedActor::Npc { timeline, .. } => {
                let auto = timeline.is_autoattack(request.action_id)
                    && request.action_type == ActionType::Action;
                // (Leviathan's auto-attack locked for 2.1: `Timeline::animation_locks`.)
                let lock = match timeline.animation_locks.get(&request.action_id) {
                    Some(lock) => Some(*lock),
                    None if auto => Some(ANIMATION_LOCK_AFTER_CAST),
                    None => None,
                };
                (lock, auto)
            }
            _ => (None, false),
        };
        lua_player.current_level = common_spawn.level;
        lua_player.classjob = common_spawn.classjob_id;
        // Party bots play their jobs as players do (the scripts' player branch: Thunderhead, procs, combos, their
        // potencies); Duty Support members keep their own kit (`party_npc.rs`.)
        lua_player.is_player = plays_as_player(instance, from_actor_id);
        lua_player.hp = common_spawn.health_points;
        lua_player.max_hp = common_spawn.max_health_points;
        lua_player.mp = common_spawn.resource_points;
        lua_player.max_mp = common_spawn.max_resource_points;
        lua_player.target_side = instance
            .find_actor(request.target.object_id)
            .filter(|_| request.target.object_id != from_actor_id)
            .map(|target| {
                let base_id = target.get_common_spawn().base_id;
                if matches!(target, NetworkedActor::Npc { .. })
                    && game_data.lock().has_no_sides(base_id)
                {
                    TargetSide::Any
                } else {
                    side_of(
                        target.position().0,
                        target.rotation(),
                        common_spawn.position.0,
                    )
                }
            });
        lua_player.target_level = instance
            .find_actor(request.target.object_id)
            .map_or(0, |target| target.get_common_spawn().level);
        if let Some(target) = instance.find_actor(request.target.object_id) {
            let common = target.get_common_spawn();
            lua_player.target_statuses = status_ids(target);
            lua_player.target_health =
                common.health_points as f32 / common.max_health_points.max(1) as f32;
            lua_player.target_casting = instance.queued_tasks.iter().any(|task| {
                task.from_actor_id == request.target.object_id
                    && matches!(
                        task.data,
                        QueuedTaskData::CastAction {
                            interruptible: true,
                            ..
                        }
                    )
            });
        }

        effects_builder = match &request.action_type {
            ActionType::None => None,
            ActionType::Action => {
                execute_normal_action(lua.clone(), &request, &mut lua_player, in_combo)
            }
            ActionType::Item => {
                execute_item_action(game_data.clone(), lua.clone(), &request, &mut lua_player)
            }
            ActionType::Mount => {
                execute_mount_action(network.clone(), from_actor_id, &request, actor, instance)
            }
            ActionType::Ornament => {
                execute_ornament_action(network.clone(), from_actor_id, &request, actor, instance)
            }
            _ => unimplemented!(),
        };

        // An item that goes with its effect, before it, as retail's (`items/Items.lua`, `use_up`.)
        if request.action_type == ActionType::Item && lua_player.uses_up_item {
            let (item, high_quality) = item_and_hq(request.action_id);
            let (page, slot) = item_place(request.arg);
            network.lock().send_to_by_actor_id(
                from_actor_id,
                FromServer::ItemUsedUp {
                    item,
                    high_quality,
                    page,
                    slot,
                },
                DestinationNetwork::ZoneClients,
            );
        }

        // A status the script spares those bearing another isn't among the target's effects
        // (`EffectsBuilder::spare_bearers`.)
        if let Some(effects_builder) = &mut effects_builder
            && !effects_builder.spared.is_empty()
        {
            let borne = instance
                .find_actor(request.target.object_id)
                .map(status_ids)
                .unwrap_or_default();
            let spared = effects_builder.spared.clone();
            effects_builder.effects.retain(|effect| {
                !matches!(effect.0, TargetEffectKind::GainEffect { effect_id, .. }
                    if spared.iter().any(|(given, has)| *given == effect_id && borne.contains(has)))
            });
        }

        // A script's `execute_combo` names the action it's for: the action used (retail's ExecuteCombo shows it.)
        if let Some(effects_builder) = &mut effects_builder {
            for effect in &mut effects_builder.effects {
                if let TargetEffectKind::ExecuteCombo { action_id, .. } = &mut effect.0
                    && *action_id == 0
                {
                    *action_id = request.action_id as u16;
                }
            }
        }

        // Bring NPC damage against players to what retail does, see npc_damage_scale. Hits vary a little, and are
        // sometimes critical.
        // Party bots and party NPCs are hit as players are (`hit_like_a_player`): an enemy's hit on them was worked out
        // unscaled, like one NPC on another, about eight times what it does to a player, so Sastasha's Duty Support
        // members died to two enemies (Bob, 2026-10-23).
        let enemy_attacking = matches!(actor, NetworkedActor::Npc { .. })
            && !instance.party_bots.contains_key(&from_actor_id);
        // Chocobo companions too: they have about half their owner's HP (server/companion.rs.)
        let hit_like_a_player = |id: ObjectId| {
            matches!(instance.find_actor(id), Some(NetworkedActor::Player { .. }))
                || (enemy_attacking
                    && (instance.party_bots.contains_key(&id)
                        || companion::is_companion(instance, id)
                        || familiar::is_familiar(instance, id)))
        };
        let npc_hitting_player = matches!(actor, NetworkedActor::Npc { .. })
            && hit_like_a_player(request.target.object_id);
        // What an enemy's action did to a party NPC on retail, when its timeline has it: its `npcs` amount, recorded on
        // the Duty Support members (Sastasha's bosses), taken as it is. Otherwise a party NPC takes its share of a
        // player's (`PartyBot::damage_taken`.)
        // (One that takes both sides has its `npcs` for its own: `EffectsBuilder::on_both_sides`.)
        let on_both_sides = effects_builder
            .as_ref()
            .is_some_and(|effects_builder| effects_builder.on_both_sides);
        let is_party_npc = |id: ObjectId| {
            enemy_attacking
                && !on_both_sides
                && instance
                    .party_bots
                    .get(&id)
                    .is_some_and(|bot| bot.party_npc.is_some())
        };
        let member_recorded = |id: ObjectId| match actor {
            NetworkedActor::Npc { timeline, .. } if is_party_npc(id) => {
                timeline.recorded_amount(request.action_id, false)
            }
            _ => None,
        };
        // An attack weaker further out (`RecordedAmount::by_distance`: the Navel's Geocrush) by how far from the caster
        // it lands.
        let recorded_for = |id: ObjectId| match actor {
            NetworkedActor::Npc { timeline, .. } => member_recorded(id)
                .or_else(|| {
                    timeline.recorded_amount_at(
                        request.action_id,
                        hit_like_a_player(id),
                        common_spawn.level,
                    )
                })
                .map(|amount| {
                    let distance = instance
                        .find_actor(id)
                        .map(|target| {
                            let offset = target.position().0 - actor.position().0;
                            Vec3A::new(offset.x, 0.0, offset.z).length()
                        })
                        .unwrap_or(0.0);
                    amount * timeline.distance_factor(request.action_id, distance)
                }),
            _ => None,
        };
        // Area attacks land on everyone of the target's side inside them when the cast finishes (aimed where the
        // target was, and facing the way the enemy was, when it started casting), not just on its target: the
        // players, and in content the NPCs fighting beside them (retail's Terror Eye in Duty, Honor, Country hit the
        // player and the allies by them, Bob's Recorder capture of 2026-10-18). An area heal aimed at one of the
        // caster's own side heals everyone of that side inside it the same way (History Repeating's quest battle,
        // 86: one 1070 healed three of its side, Bob's Chronofoil capture 195176f8 of 2026-11-08.)
        //
        // A charge at its target is the lane to them (`ActionInfo::lane_to`), and hits those in its way: X'rhun's 7877 in
        // The Crimson Duelist (quest battle 161), 4 yalms wide by the sheet, hit another 1.6 yalms along it and 1.7 off
        // one of nine times and no one outside it (Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
        let charge = action_info.and_then(|info| {
            let target = instance.find_actor(request.target.object_id)?;
            let (from, to) = (actor.position().0, target.position().0);
            Some((info.lane_to(from, to)?, facing_towards(from, to)?))
        });
        if let Some(effects_builder) = &mut effects_builder
            && let Some(shape) = action_info
                .and_then(|info| info.area_shape())
                .or(charge.map(|(shape, _)| shape))
            && let NetworkedActor::Npc { cast, timeline, .. } = actor
            && !plays_as_player(instance, from_actor_id)
            && request.target.object_id != from_actor_id
            && let Some(target) = instance.find_actor(request.target.object_id)
            && effects_builder.effects.iter().any(|effect| {
                let other_side =
                    area_side(target, &players_enemies) != area_side(actor, &players_enemies);
                is_hostile_effect(effect, other_side) || (!other_side && is_heal_on_target(effect))
            })
        {
            // A circle round whom it names follows them till it goes off (`npc_behavior::area_centre`.)
            let (rotation, aimed_at) = match own_cast(cast, request.action_id) {
                Some(cast) => (
                    cast.rotation,
                    crate::server::npc_behavior::area_centre(
                        cast,
                        from_actor_id,
                        shape,
                        action_info.map(|info| info.cast_type),
                        |id| instance.find_actor(id).map(|actor| actor.position().0),
                    ),
                ),
                None => (request.rotation1, target.position().0),
            };
            let rotation = charge.map_or(rotation, |(_, facing)| facing);
            let rotation = crate::gamedata::attack_rotation(request.action_id, rotation);
            let caught = |position: Vec3A| {
                in_area(
                    shape,
                    actor.position().0,
                    rotation,
                    aimed_at,
                    position,
                    action_info.map_or(0.0, |info| info.area_hitbox(timeline.hitbox_radius)),
                )
            };

            // Everyone else gets their own roll of the same attack (but drains only heal from the target.)
            let mut unscaled = effects_builder.effects.clone();
            unscaled.retain(|effect| {
                !matches!(effect.0, TargetEffectKind::Heal { unk1, .. } if unk1[4] & EFFECT_ON_SOURCE != 0)
            });
            let side = area_side(target, &players_enemies);
            // An attack lands on everyone inside it the caster's battalion is at war with, whichever side they're on,
            // as an NPC's area attack on itself does (below); a heal on the target's side. Retail's quest battle 60
            // wyvern (battalion 5, at war with both sides) caught the boss and its adds as well as the player and the
            // allies with its 1136 (14-24 of its hits, three runs: 1308-2642 off the boss); Kawari's caught only
            // the target's side, the player's (Bob's bundle 20261110-102239.)
            let caster_enemies = (side != area_side(actor, &players_enemies)).then(|| {
                game_data
                    .lock()
                    .get_battalion_enemies(common_spawn.battalion as u32)
            });
            // NPCs only where the recording says what the attack does to them: without it an NPC's hit on another
            // isn't scaled, which for an area attack nobody aimed at them would be far too much.
            let hits_npcs = timeline.recorded_amount(request.action_id, false).is_some();
            for (id, other) in &instance.actors {
                let other_side = area_side(other, &players_enemies);
                let caught_side = takes_this_side(
                    effects_builder.on_both_sides,
                    caster_enemies.as_deref(),
                    side,
                    other_side,
                    other.get_common_spawn().battalion,
                );
                if *id != request.target.object_id
                    && *id != from_actor_id
                    && caught_side
                    && (hits_npcs || hit_like_a_player(*id))
                    && other.get_common_spawn().health_points > 0
                    && caught(other.position().0)
                {
                    area_bystanders.push((*id, unscaled.clone()));
                }
            }

            if !caught(target.position().0) {
                // The target dodged it.
                effects_builder.effects.clear();
            }
        }

        // An NPC's action on the whole party (`EffectsBuilder::on_party`): each member gets the effects, wherever they
        // are, the players first and then the party's NPCs as they came (retail's order, Bob's 9ba7d981), and the NPC
        // itself nothing.
        if let Some(effects_builder) = &mut effects_builder
            && effects_builder.on_party
            && matches!(actor, NetworkedActor::Npc { .. })
        {
            area_bystanders.extend(
                whole_party(instance)
                    .into_iter()
                    .filter(|id| *id != from_actor_id)
                    .map(|id| (id, effects_builder.effects.clone())),
            );
            effects_builder.effects.clear();
        }

        // An area attack an NPC casts on itself (retail's invisible helpers marking the ground, as the Copperbell Mines'
        // Kottos' three did with 28544, Bob's captures of 2026-10-25): it lands on everyone inside it its battalion is
        // at war with, and not on itself. (Aimed at someone, the area above takes that one's side instead.)
        // A lane to a point (CastType 8 with no EffectRange: a charge's path, XAxisModifier wide, as long as the way
        // to where it's aimed): the Action sheet gives it no length, so its area is from the caster to where its
        // director aimed it (`director:aim_action`), facing that way. The Path Infernal's duty's 35038 and 35060
        // (20 wide, across the arena; Bob's Chronofoil capture d9454551.)
        let lane = action_info.and_then(|info| {
            let aim = *instance
                .action_aims
                .get(&(from_actor_id, request.action_id))?;
            let from = actor.position().0;
            Some((info.lane_to(from, aim)?, facing_towards(from, aim)))
        });
        if let Some(effects_builder) = &mut effects_builder
            && let Some(shape) = action_info
                .and_then(|info| info.area_shape())
                .or(lane.map(|(shape, _)| shape))
            && let NetworkedActor::Npc { cast, timeline, .. } = actor
            && !plays_as_player(instance, from_actor_id)
            && request.target.object_id == from_actor_id
            && effects_builder
                .effects
                .iter()
                .any(|effect| is_for_those_around(effect, crate::gamedata::is_harmful_status))
        {
            let (rotation, aimed_at) = match own_cast(cast, request.action_id) {
                Some(cast) => (cast.rotation, cast.target_position),
                None => (request.rotation1, actor.position().0),
            };
            let rotation = crate::gamedata::attack_rotation(request.action_id, rotation);
            let rotation = lane.and_then(|(_, facing)| facing).unwrap_or(rotation);
            let enemies = game_data
                .lock()
                .get_battalion_enemies(common_spawn.battalion as u32);
            let hits_npcs = timeline.recorded_amount(request.action_id, false).is_some();
            // Whoever already has the status it spares leaves it unhurt (`action_spared_while`), and whoever hides
            // behind what shelters from it (`action_sheltered_by`.)
            let spared = crate::gamedata::action_spared_while(request.action_id);
            let shelter = crate::gamedata::action_sheltered_by(request.action_id);
            let shelters = shelters_of(instance, shelter);
            for (id, other) in &instance.actors {
                // Only characters: EObjs and coffers have no CommonSpawn (asking one for it panicked the server as
                // Kottos' first marker went off, Bob's bundle of 2026-10-26.)
                if area_side(other, &players_enemies).is_none() {
                    continue;
                }
                if spared.is_some_and(|status| {
                    other
                        .status_effects()
                        .is_some_and(|effects| effects.time_left(status).is_some())
                }) {
                    continue;
                }
                if shelter.is_some_and(|shelter| {
                    is_sheltered(
                        &shelters,
                        shelter.radius,
                        *id,
                        actor.position().0,
                        other.position().0,
                    )
                }) {
                    continue;
                }
                let other_spawn = other.get_common_spawn();
                if *id != from_actor_id
                    && (effects_builder.on_both_sides
                        || enemies
                            .get(other_spawn.battalion as usize)
                            .copied()
                            .unwrap_or(false))
                    && (hits_npcs || hit_like_a_player(*id))
                    && other_spawn.health_points > 0
                    && in_area(
                        shape,
                        actor.position().0,
                        rotation,
                        aimed_at,
                        other.position().0,
                        action_info.map_or(0.0, |info| info.area_hitbox(timeline.hitbox_radius)),
                    )
                {
                    area_bystanders.push((*id, effects_builder.effects.clone()));
                }
            }
            effects_builder.effects.clear();
        }

        // One in a granite gaol is out of an enemy's reach (`modifiers::in_a_gaol`.)
        if enemy_attacking {
            let gaoled = |id: ObjectId| {
                instance
                    .find_actor(id)
                    .and_then(|actor| actor.status_effects())
                    .is_some_and(|statuses| modifiers::passes_by(statuses, request.action_id))
            };
            area_bystanders.retain(|(id, _)| !gaoled(*id));
            if gaoled(request.target.object_id)
                && let Some(effects_builder) = &mut effects_builder
            {
                effects_builder.effects.clear();
                effects_builder.periodic.clear();
            }
        }

        // An attack a director only shows (`director:show_attacks`) is a miss on that target: no damage, no status.
        if let Some(effects_builder) = &mut effects_builder
            && only_shown(instance, from_actor_id, request.target.object_id)
        {
            effects_builder.effects = vec![TargetEffect(TargetEffectKind::Miss)];
            effects_builder.periodic.clear();
        }
        for (id, effects) in &mut area_bystanders {
            if only_shown(instance, from_actor_id, *id) {
                *effects = vec![TargetEffect(TargetEffectKind::Miss)];
            }
        }

        // A gaze lands only on those facing the caster; the rest are missed (their status and damage both), and stay
        // in the result as a miss, as retail showed them.
        if let Some(effects_builder) = &mut effects_builder
            && effects_builder.gaze
        {
            let caster = actor.position().0;
            let looks_away = |id: ObjectId| {
                id != from_actor_id
                    && instance
                        .find_actor(id)
                        .is_some_and(|other| !faces(other.position().0, other.rotation(), caster))
            };
            if looks_away(request.target.object_id) && !effects_builder.effects.is_empty() {
                effects_builder.effects = vec![TargetEffect(TargetEffectKind::Miss)];
                effects_builder.periodic.clear();
            }
            for (id, effects) in &mut area_bystanders {
                if looks_away(*id) {
                    *effects = vec![TargetEffect(TargetEffectKind::Miss)];
                }
            }
        }

        // An action evaded with a status (`EffectsBuilder::evaded_with`): nothing of it lands on whoever has the status,
        // and they stay in the result with the action's own effect alone, as retail showed them.
        if let Some(effects_builder) = &mut effects_builder {
            heard = effects_builder.heard;
            if let Some(status) = effects_builder.evaded_with {
                let evades = |id: ObjectId| {
                    id != from_actor_id
                        && instance
                            .find_actor(id)
                            .and_then(|other| other.status_effects())
                            .is_some_and(|statuses| statuses.get(status).is_some())
                };
                let only_itself = || evaded_effects(request.action_id);
                if evades(request.target.object_id) && !effects_builder.effects.is_empty() {
                    effects_builder.effects = only_itself();
                    effects_builder.periodic.clear();
                    evaded_by.push(request.target.object_id);
                }
                for (id, effects) in &mut area_bystanders {
                    if evades(*id) {
                        *effects = only_itself();
                        evaded_by.push(*id);
                    }
                }
            }
        }

        // What retail's recording says this NPC's action does to this kind of target (Timeline::recorded_amounts):
        // allies and enemies in quest battles hurt and heal each other, and the player, as much as they did there.
        let (target_level, caster_level) = levels_for_a_miss(
            instance,
            instance
                .find_actor(request.target.object_id)
                .map(|target| target.get_common_spawn().level)
                .unwrap_or(common_spawn.level),
            common_spawn.level,
        );
        let miss_percent = npc_miss_percent(target_level, caster_level)
            + instance
                .find_actor(request.target.object_id)
                .map_or(0, |target| {
                    modifiers::more_misses(&status_ids(actor), &status_ids(target))
                });
        // An attack split among those it hits (`RecordedAmount::shared_by`): each takes its share.
        let share = match actor {
            NetworkedActor::Npc { timeline, .. } => {
                timeline.share_factor(request.action_id, 1 + area_bystanders.len())
            }
            _ => 1.0,
        };
        let recorded = recorded_for(request.target.object_id).map(|amount| amount * share);

        if let Some(recorded) = recorded
            && let Some(effects_builder) = &mut effects_builder
        {
            let damage: u32 = effects_builder
                .effects
                .iter()
                .filter_map(|effect| match effect.0 {
                    TargetEffectKind::Damage {
                        amount, unk3, unk4, ..
                    } => Some(kawari::ipc::zone::damage_amount(amount, unk3, unk4)),
                    _ => None,
                })
                .sum();
            if damage > 0 {
                let scale = recorded / damage as f32;
                roll_npc_hit(&mut effects_builder.effects, scale, miss_percent);
                scale_npc_periodic_damage(&mut effects_builder.periodic, scale);
                // Under status 381 (its action 26) an NPC's swing lands twice (`sword_oath_swing`.)
                if let NetworkedActor::Npc {
                    timeline,
                    status_effects,
                    ..
                } = actor
                    && timeline.is_autoattack(request.action_id)
                    && status_effects.get(STATUS_SWORD_OATH).is_some()
                {
                    sword_oath_swing(&mut effects_builder.effects);
                }
            } else {
                scale_npc_heal(&mut effects_builder.effects, recorded);
                set_npc_periodic_damage(&mut effects_builder.periodic, recorded);
            }
        } else if npc_hitting_player && let Some(effects_builder) = &mut effects_builder {
            let scale = npc_damage_scale(actor, common_spawn.level);
            roll_npc_hit(&mut effects_builder.effects, scale, miss_percent);
            scale_npc_periodic_damage(&mut effects_builder.periodic, scale);
        }
        // Everyone else caught in an area attack is hit as that kind of target would be: what the recording says the
        // action does to a player or to an NPC, or for a player without one the NPC's usual scale.
        for (id, effects) in &mut area_bystanders {
            let Some(bystander) = instance.find_actor(*id) else {
                continue;
            };
            let is_player = hit_like_a_player(*id);
            let damage: u32 = effects
                .iter()
                .filter_map(|effect| match effect.0 {
                    TargetEffectKind::Damage {
                        amount, unk3, unk4, ..
                    } => Some(kawari::ipc::zone::damage_amount(amount, unk3, unk4)),
                    _ => None,
                })
                .sum();
            let recorded = recorded_for(*id).map(|amount| amount * share);
            // An area heal (no damage) heals each as much as the recording says.
            if let Some(recorded) = recorded
                && damage == 0
            {
                scale_npc_heal(effects, recorded);
                continue;
            }
            let scale = match recorded {
                Some(recorded) if damage > 0 => Some(recorded / damage as f32),
                _ if is_player => Some(npc_damage_scale(actor, common_spawn.level)),
                _ => None,
            };
            if let Some(scale) = scale {
                let (bystander_level, caster_level) = levels_for_a_miss(
                    instance,
                    bystander.get_common_spawn().level,
                    common_spawn.level,
                );
                let miss_percent = npc_miss_percent(bystander_level, caster_level)
                    + modifiers::more_misses(&status_ids(actor), &status_ids(bystander));
                roll_npc_hit(effects, scale, miss_percent);
            }
            // One that can't be hurt shows it (effect 7) and takes nothing, as a target does.
            if cannot_be_hurt(bystander) {
                // Nor an attack's statuses (`shown_to_the_invulnerable`.)
                let attack = effects
                    .iter()
                    .any(|effect| matches!(effect.0, TargetEffectKind::Damage { .. }));
                *effects = shown_to_the_invulnerable(effects, attack).0;
            }
        }

        // Boost, spent on this one (`modifiers::boost`.)
        if let Some(effects_builder) = &mut effects_builder
            && matches!(actor, NetworkedActor::Npc { .. })
            && effects_builder.consumed_effects.contains(&modifiers::BOOST)
            && let Some(boost) = actor.status_effects().and_then(modifiers::boost)
        {
            // (One that lands on no one leaves it for the next: a 535 that hit nobody, and the 537 after it had it.)
            if effects_builder.effects.is_empty() && area_bystanders.is_empty() {
                effects_builder
                    .consumed_effects
                    .retain(|status| *status != modifiers::BOOST);
            }
            scale_damage(&mut effects_builder.effects, boost);
            for (_, effects) in &mut area_bystanders {
                scale_damage(effects, boost);
            }
        }

        // What the director makes of an action for now (`director:scale_action`): The Whorleater (Hard)'s Tidal Wave
        // under the converter's barrier did 425 to 1632 for 9824 to 10622 without it (Bob's Chronofoil captures of
        // 2026-12-09.)
        if let Some(factor) = instance.action_scales.get(&request.action_id).copied() {
            if let Some(effects_builder) = &mut effects_builder {
                scale_damage(&mut effects_builder.effects, factor);
            }
            for (_, effects) in &mut area_bystanders {
                scale_damage(effects, factor);
            }
        }

        // A player's auto-attack shows their weapon's damage type.
        if let Some(effects_builder) = &mut effects_builder
            && matches!(actor, NetworkedActor::Player { .. })
            && request.action_type == ActionType::Action
            && AUTO_ATTACK_ACTIONS.contains(&request.action_id)
            && let Some(kind) = auto_attack_damage_type(common_spawn.classjob_id)
        {
            for effect in &mut effects_builder.effects {
                if let TargetEffectKind::Damage { damage_type, .. } = &mut effect.0 {
                    *damage_type = kind;
                }
            }
        }

        // What statuses, traits, critical hits and variance do (see `modifiers`.)
        if let Some(effects_builder) = &mut effects_builder {
            let target = instance.find_actor(request.target.object_id);
            let caster_statuses = status_ids(actor);
            let caster_damage_up = actor.status_effects().map_or(1.0, modifiers::damage_up);
            let caster_counted = actor
                .status_effects()
                .map_or(1.0, modifiers::counted_dealt_multiplier);
            let as_player = plays_as_player(instance, from_actor_id);
            match actor {
                NetworkedActor::Player { parameters, .. }
                | NetworkedActor::Npc { parameters, .. }
                    if as_player =>
                {
                    let target_statuses = target.map(status_ids).unwrap_or_default();
                    let strength_dealt = actor
                        .status_effects()
                        .map_or(1.0, modifiers::strength_dealt_multiplier);
                    let kind = damage_type_of(&effects_builder.effects);
                    modifiers::scale_periodic_by_buffs(
                        &mut effects_builder.periodic,
                        modifiers::damage_dealt_multiplier(&caster_statuses, kind) * strength_dealt,
                    );
                    modifiers::apply_player_hit(
                        &mut effects_builder.effects,
                        &modifiers::PlayerHit {
                            chances: modifiers::HitChances::from_stats(
                                parameters.critical_hit,
                                parameters.direct_hit_rate,
                                parameters.base_speed.max(0) as u32,
                                parameters.level_modifier.max(0) as u32,
                            ),
                            caster_statuses: &caster_statuses,
                            strength_dealt,
                            target_statuses: &target_statuses,
                            target_classjob: target
                                .map(|target| target.get_common_spawn().classjob_id)
                                .unwrap_or_default(),
                            target_is_player: matches!(target, Some(NetworkedActor::Player { .. })),
                            level_gap: match target {
                                Some(target @ NetworkedActor::Npc { .. }) => {
                                    target.get_common_spawn().level as i32
                                        - actor.get_common_spawn().level as i32
                                }
                                _ => 0,
                            },
                            rolls: [
                                fastrand::f32(),
                                if effects_builder.critical_guaranteed {
                                    0.0
                                } else {
                                    fastrand::f32()
                                },
                                if effects_builder.direct_hit_guaranteed {
                                    0.0
                                } else {
                                    fastrand::f32()
                                },
                            ],
                        },
                    );
                    let element = game_data
                        .lock()
                        .get_action_damage_element(request.action_id);
                    let taken = modifiers::element_taken_multiplier(&target_statuses, element, 1.0);
                    if taken != 1.0 {
                        scale_damage(&mut effects_builder.effects, taken);
                    }
                    // Damage and healing over time grow with Spell Speed (spells) or Skill Speed (the rest).
                    let speed = if action_category == Some(ActionCategory::Spell) {
                        parameters.spell_speed
                    } else {
                        parameters.skill_speed
                    };
                    modifiers::scale_periodic_by_speed(
                        &mut effects_builder.periodic,
                        speed,
                        parameters.base_speed.max(0) as u32,
                        parameters.level_div,
                    );
                    // A Monk's (or Pugilist's) critical weaponskill opens a chakra: four times in five from Deep
                    // Meditation (38), always from Deep Meditation II (74) (the job guide, 7.x).
                    let common = actor.get_common_spawn();
                    let chance = if common.level >= DEEP_MEDITATION_II_LEVEL {
                        1.0
                    } else {
                        0.8
                    };
                    if matches!(common.classjob_id, 2 | 20)
                        && common.level >= DEEP_MEDITATION_LEVEL
                        && fastrand::f32() < chance
                        && !AUTO_ATTACK_ACTIONS.contains(&request.action_id)
                        && effects_builder.effects.iter().any(|effect| {
                            matches!(effect.0, TargetEffectKind::Damage { damage_kind, .. }
                                if damage_kind.contains(DamageKind::CRITICAL))
                        })
                    {
                        effects_builder
                            .gauge_ops
                            .push(crate::lua::GaugeOp::Add(crate::lua::GaugeField::Chakra, 1));
                    }
                }
                NetworkedActor::Npc { .. } => {
                    // A player's defences; a party bot's as a player's, a party NPC's as retail's member took hits
                    // (`PartyBot::damage_taken`.)
                    let element = game_data
                        .lock()
                        .get_action_damage_element(request.action_id);
                    let mut defend = |effects: &mut Vec<TargetEffect>, id: ObjectId| {
                        let Some(defender) = instance.find_actor(id) else {
                            return;
                        };
                        let bot = enemy_attacking
                            .then(|| instance.party_bots.get(&id))
                            .flatten();
                        match (defender, bot) {
                            (_, Some(bot)) if bot.party_npc.is_some() => {
                                if member_recorded(id).is_none() {
                                    scale_damage(effects, bot.damage_taken())
                                }
                                // (Its amounts on them are without its Damage Up: Castrum Meridianum's soldiers' 30,
                                // and 120 with it.)
                                if caster_damage_up != 1.0 {
                                    scale_damage(effects, caster_damage_up);
                                }
                            }
                            (NetworkedActor::Player { .. }, _) | (_, Some(_)) => {
                                modifiers::apply_hit_on_player(
                                    effects,
                                    &caster_statuses,
                                    &status_ids(defender),
                                    defender.get_common_spawn().classjob_id,
                                    defences_of(defender),
                                );
                                // The statuses counted up, each by how many there are (`modifiers::COUNTED`):
                                // their Vulnerability Up, its Damage Up.
                                let kind = damage_type_of(effects);
                                let counted = defender.status_effects().map_or(1.0, |statuses| {
                                    modifiers::counted_taken_multiplier(statuses, kind)
                                }) * caster_counted
                                    * modifiers::element_taken_multiplier(
                                        &status_ids(defender),
                                        element,
                                        fastrand::f32(),
                                    );
                                if counted != 1.0 {
                                    scale_damage(effects, counted);
                                }
                                // Shields up (Bulwark, the Beastmaster's Vileskin.)
                                if modifiers::blocks(&status_ids(defender))
                                    && effects.iter().any(|effect| {
                                        matches!(effect.0, TargetEffectKind::Damage { .. })
                                    })
                                {
                                    scale_damage(effects, modifiers::BLOCKED);
                                    blocked.push(id);
                                }
                            }
                            (NetworkedActor::Npc { .. }, None) => {
                                if let (Some(from), Some(on)) =
                                    (actor.status_effects(), defender.status_effects())
                                {
                                    let multiplier =
                                        modifiers::between_npcs(from, on, damage_type_of(effects));
                                    if multiplier != 1.0 {
                                        scale_damage(effects, multiplier);
                                    }
                                }
                            }
                            _ => {}
                        }
                    };
                    defend(&mut effects_builder.effects, request.target.object_id);
                    for (id, effects) in &mut area_bystanders {
                        defend(effects, *id);
                    }
                }
                _ => {}
            }

            // The Echo: the party's damage and healing raised by the duty's Echo and Epic Echo
            // (`duty_finder::echo_multiplier`.)
            let echo =
                crate::server::duty_finder::echo_multiplier(instance.echo, instance.epic_echo);
            if echo > 1.0
                && (matches!(actor, NetworkedActor::Player { .. })
                    || instance.party_bots.contains_key(&from_actor_id))
            {
                let raise = |effects: &mut Vec<TargetEffect>| {
                    for effect in effects.iter_mut() {
                        match &mut effect.0 {
                            TargetEffectKind::Damage { amount, .. }
                            | TargetEffectKind::Heal { amount, .. } => {
                                *amount =
                                    (*amount as f32 * echo).round().min(u16::MAX as f32) as u16;
                            }
                            _ => {}
                        }
                    }
                };
                raise(&mut effects_builder.effects);
                for (_, effects) in &mut area_bystanders {
                    raise(effects);
                }
            }
        }
    }

    // tell them the action results
    // Gysahl Greens: the companion comes out after the ActionEffect, as retail's did.
    let mut summon_companion = false;
    if let Some(mut effects_builder) = effects_builder {
        // Only set for area-of-effect actions, which are applied differently.
        let mut aoe_result: Option<AreaOfEffectResult> = None;

        // Update our internal data model to their new HP
        {
            let mut data = data.lock();

            let Some(instance) = data.find_actor_instance_mut(request.target.object_id) else {
                return;
            };

            ends_protection(&network, instance, from_actor_id);
            // And what it held ends (Meditate and its kind, `channel.rs`), but for its own swings.
            if request.action_type != ActionType::Action
                || !AUTO_ATTACK_ACTIONS.contains(&request.action_id)
            {
                let mut game_data = game_data.lock();
                channel::break_off(
                    &network,
                    instance,
                    from_actor_id,
                    channel::BrokenBy::Acting,
                    |status| game_data.is_held_status(status),
                );
            }
            toll_as_an_action_lands(&network, instance, from_actor_id, request.action_id);

            // aggro any NPCs, more so the more damage this does
            {
                let multiplier =
                    enmity_multiplier_on(instance, from_actor_id, request.target.object_id);
                // Not one of its own side: the Akoman draining a yodomi (1127, quest battle 17) didn't turn the yodomi
                // on it; they kept on the player and Sylphie (Bob's Chronofoil capture df6f5af9.) The character flag's side
                // alone isn't enough: a passive monster (no HOSTILE flag: the Qiqirn, Sahagin and efts by Ul'dah) is on
                // the player's side by it, so a player's hits on one gave no enmity, and its death no credit for
                // quests, the Hunting Log or EXP (Bob's bundle 20261104-130013, Way of the Gladiator). The two must
                // also be battalions not at war with each other (the Battalion sheet, as area attacks cast on oneself
                // use; players are battalion 0, monsters 4.)
                let same_side = instance
                    .find_actor(from_actor_id)
                    .and_then(|caster| area_side(caster, &players_enemies))
                    .is_some_and(|caster| {
                        instance
                            .find_actor(request.target.object_id)
                            .and_then(|target| area_side(target, &players_enemies))
                            == Some(caster)
                    })
                    && match (
                        instance.find_actor(from_actor_id),
                        instance.find_actor(request.target.object_id),
                    ) {
                        (Some(from), Some(target)) => !game_data
                            .lock()
                            .get_battalion_enemies(from.get_common_spawn().battalion as u32)
                            .get(target.get_common_spawn().battalion as usize)
                            .copied()
                            .unwrap_or(false),
                        _ => true,
                    };
                let Some(actor) = instance.find_actor_mut(request.target.object_id) else {
                    return;
                };

                let damage: u32 = effects_builder
                    .effects
                    .iter()
                    .filter_map(|effect| match effect.0 {
                        TargetEffectKind::Damage {
                            amount, unk3, unk4, ..
                        } => Some(kawari::ipc::zone::damage_amount(amount, unk3, unk4)),
                        _ => None,
                    })
                    .sum();
                // A heal (or anything on oneself) doesn't make the target hate whoever used it: an NPC healed by an
                // ally got the healer on its enmity list, the healing enmity piled up there, and once its own target
                // fell it turned on its healer (Duty, Honor, Country's fistfighters on their spellweaver, Bob's
                // 2026-10-20 bundle).
                let heals_target = effects_builder.effects.iter().any(|effect| {
                    matches!(effect.0, TargetEffectKind::Heal { unk1, .. } if unk1[4] & EFFECT_ON_SOURCE == 0)
                });
                // Hits on an NPC that can't be hurt anger it no more than they hurt it: In the Eyes of Gods and Men's
                // wyvern (invulnerable, every hit effect 7) kept on the player in all three of Bob's retail runs while
                // both allies and an enemy marauder hit it; Kawari's turned on the gladiator (Bob's bundle
                // 20261110-095652.)
                let invulnerable = matches!(
                    actor,
                    NetworkedActor::Npc {
                        currently_invulnerable: true,
                        ..
                    }
                );
                if request.target.object_id != from_actor_id
                    && !same_side
                    && !invulnerable
                    && (damage > 0 || !heals_target)
                    // (Gauge only looks at it.)
                    && !effects_builder.beasts.contains(&familiar::BeastOrder::Gauge)
                {
                    actor.add_enmity(from_actor_id, damage.saturating_mul(multiplier));
                }
                if effects_builder.provoke {
                    actor.provoke(from_actor_id);
                }
            }

            // Esuna and the like: the target's first status that can be removed goes.
            if effects_builder.cleanse {
                let removed = instance
                    .find_actor(request.target.object_id)
                    .and_then(|actor| actor.status_effects())
                    .and_then(|statuses| {
                        let mut game_data = game_data.lock();
                        statuses
                            .data()
                            .into_iter()
                            .find(|status| game_data.is_dispellable(status.effect_id))
                    });
                if let Some(status) = removed {
                    instance.insert_task(
                        from_id,
                        request.target.object_id,
                        Duration::ZERO,
                        QueuedTaskData::LoseStatusEffect {
                            effect_id: status.effect_id,
                            effect_param: status.param,
                            effect_source_actor_id: status.source_actor_id,
                        },
                    );
                    // What taking one off gives (the Beastmaster's Scouring Ash.)
                    if let Some((field, amount, percent)) = effects_builder.on_cleanse {
                        effects_builder
                            .gauge_ops
                            .push(crate::lua::GaugeOp::Add(field, amount));
                        let healed =
                            instance
                                .find_actor(request.target.object_id)
                                .map_or(0, |actor| {
                                    actor.get_common_spawn().max_health_points * percent as u32
                                        / 100
                                });
                        familiar::restore(
                            &network,
                            instance,
                            request.target.object_id,
                            from_actor_id,
                            healed,
                        );
                    }
                }
            }

            // The first to attack it claims it (FirstAttack), sent before the action's results as retail does.
            if effects_builder.effects.iter().any(|effect| {
                matches!(
                    effect.0,
                    TargetEffectKind::Damage { .. } | TargetEffectKind::Miss
                )
            }) {
                first_attack::tag(
                    &mut network.lock(),
                    instance,
                    request.target.object_id,
                    from_actor_id,
                );
            }

            // Handle invulnerability
            {
                let Some(actor) = instance.find_actor_mut(request.target.object_id) else {
                    return;
                };

                // Someone already at 0 HP when it lands (it died during the cast) takes nothing from it but a raise's
                // offer: retail's History Repeating heal (1070) aimed at one of its side who fell meanwhile healed
                // nobody (Bob's Chronofoil capture d7993cf0), where Kawari's healed the corpse (bundle
                // 20261111-072219.)
                if actor.get_common_spawn().health_points == 0 && !effects_builder.for_the_fallen {
                    keep_for_the_dead(&mut effects_builder.effects);
                }

                // A hit from in front of one with its guard up does nothing, and its director hears of it
                // (`guards_against`.)
                let guarded = effects_builder
                    .effects
                    .iter()
                    .any(|effect| matches!(effect.0, TargetEffectKind::Damage { .. }))
                    && guards_against(instance, request.target.object_id, from_actor_id);
                if guarded {
                    effects_builder.effects = shown_to_a_guard(&effects_builder.effects);
                    effects_builder.periodic.retain(|spec| spec.on_self);
                    let layout_id = instance
                        .find_actor(request.target.object_id)
                        .map(|actor| actor.get_common_spawn().layout_id)
                        .unwrap_or_default();
                    if let Some(director) = instance.directors.first_mut() {
                        director.on_actor_guarded(layout_id, from_actor_id);
                    }
                }
                let Some(actor) = instance.find_actor_mut(request.target.object_id) else {
                    return;
                };

                if cannot_be_hurt(actor) {
                    // An attack leaves nothing on it, its statuses neither (`shown_to_the_invulnerable`): one from
                    // the other side, or anything that would have hurt it.
                    let target_side = area_side(actor, &players_enemies);
                    let attack = effects_builder
                        .effects
                        .iter()
                        .any(|effect| matches!(effect.0, TargetEffectKind::Damage { .. }))
                        || instance
                            .find_actor(from_actor_id)
                            .and_then(|caster| area_side(caster, &players_enemies))
                            .is_some_and(|caster| Some(caster) != target_side);
                    let (effects, statuses_gone) =
                        shown_to_the_invulnerable(&effects_builder.effects, attack);
                    effects_builder.effects = effects;
                    if statuses_gone {
                        effects_builder.periodic.retain(|spec| spec.on_self);
                    }
                }
            }

            // Handle combos as retail (Bob's Chronofoil captures): only actions in a combo (starting or continuing one)
            // change it, so other spells and weaponskills in between don't break it, and neither do abilities. Spells and
            // weaponskills show ExecuteCombo (value: the action, 128), with 1 when it continued a combo; a combo step
            // used out of its combo shows none, and abilities never do (retail: Fast Blade 205 of 208, Riot Blade 137 of
            // 141; Fight or Flight 0 of 20, Low Blow 0 of 12, Sprint 0 of 43). Sent on Fight or Flight, it made the
            // client drop the Fast Blade -> Riot Blade combo (2026-10-20 bundle.)
            if is_combo_action(action_category) && takes_part_in_combos {
                let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                    return;
                };

                if let NetworkedActor::Player {
                    last_combo_action,
                    combo_sequence,
                    ..
                } = actor
                {
                    *combo_sequence = next_combo_sequence(in_combo, *combo_sequence);
                    *last_combo_action = request.action_id as u16;
                }

                // Ensure we cancel any pending combo resets
                // We *intentionally* cancel all combos here because they're mutually exclusive with each other.
                // NOTE: retain() keeps what matches, so this must be negated. Otherwise every other queued task in
                // the instance (status effect expiries, death fade-outs, etc.) gets deleted whenever anyone uses an action.
                instance.retain_tasks(|task| {
                    !(task.from_actor_id == from_actor_id
                        && matches!(task.data, QueuedTaskData::ResetCombo))
                });

                // Add a new combo reset
                instance.insert_task(
                    from_id,
                    from_actor_id,
                    COMBO_TIMEOUT,
                    QueuedTaskData::ResetCombo,
                );
            }
            // What the user's job gauge gains, after the damage (`JobGauge::shown_gains`.)
            if let Some(NetworkedActor::Player { job_gauge, .. }) =
                instance.find_actor(from_actor_id)
            {
                let after_damage = effects_builder
                    .effects
                    .iter()
                    .rposition(|effect| {
                        matches!(
                            effect.0,
                            TargetEffectKind::Damage { .. } | TargetEffectKind::Heal { .. }
                        )
                    })
                    .map_or(0, |last| last + 1);
                let gains = job_gauge.shown_gains(&effects_builder.gauge_ops);
                effects_builder
                    .effects
                    .splice(after_damage..after_damage, gains);
            }
            let out_of_combo_step = combo_action_id != 0 && !in_combo;
            let caster_is_player = matches!(
                instance.find_actor(from_actor_id),
                Some(NetworkedActor::Player { .. })
            );
            if request.action_type == ActionType::Action
                && caster_is_player
                && is_combo_action(action_category)
                && !AUTO_ATTACK_ACTIONS.contains(&request.action_id)
                && !out_of_combo_step
                // Nor one that leaves the combo alone (the Action sheet's PreservesCombo): none of retail's 71 such
                // spells and weaponskills showed one in Bob's Chronofoil captures (Midare Setsugekka 169 times,
                // Higanbana 77, Enpi 38), and 216 of the other 236 did.
                && !preserves_combo
            {
                effects_builder
                    .effects
                    .push(TargetEffect(TargetEffectKind::ExecuteCombo {
                        sequence: u8::from(in_combo && combo_action_id != 0),
                        unk2: 0,
                        unk3: 0,
                        unk4: 0,
                        unk5: 128,
                        action_id: request.action_id as u16,
                    }));
            }

            // Players' (and party bots') area actions hit every enemy (or ally) inside; enemies' are handled above, on
            // their target.
            let caster_is_player = plays_as_player(instance, from_actor_id);
            if let Some(info) = action_info.filter(|info| {
                (info.is_area_of_effect() || shaped_area(info).is_some()) && caster_is_player
            }) {
                // Fill in the damage element shown to the client.
                {
                    let mut game_data = game_data.lock();
                    for effect in &mut effects_builder.effects {
                        if let TargetEffectKind::Damage { damage_element, .. } = &mut effect.0 {
                            *damage_element =
                                game_data.get_action_damage_element(request.action_id);
                        }
                    }
                }

                let caster_enemies = instance
                    .find_actor(from_actor_id)
                    .map(|caster| {
                        game_data
                            .lock()
                            .get_battalion_enemies(caster.get_common_spawn().battalion as u32)
                    })
                    .unwrap_or_default();
                aoe_result = Some(apply_area_of_effect(
                    network.clone(),
                    instance,
                    from_actor_id,
                    &request,
                    &info,
                    &party_members,
                    &effects_builder,
                    &caster_enemies,
                ));
            } else {
                // An enemy takes a status for less each time, or not at all (`status_as_taken`.)
                for effect in &mut effects_builder.effects {
                    *effect = status_as_taken(instance, request.target.object_id, *effect);
                }
                let heal_to_full = effects_builder.heal_to_full;
                let spares_life = effects_builder.spares_life;
                for effect in &mut effects_builder.effects {
                    match &mut effect.0 {
                        TargetEffectKind::Heal { unk1, amount } => {
                            // Drains heal whoever used them, not the target.
                            let healed = if unk1[4] & EFFECT_ON_SOURCE != 0 {
                                from_actor_id
                            } else {
                                request.target.object_id
                            };
                            let Some(actor) = instance.find_actor_mut(healed) else {
                                continue;
                            };
                            let common_spawn = actor.get_common_spawn_mut();
                            let before = common_spawn.health_points;
                            // You can't heal the dead, that's what Raise is for.
                            if common_spawn.health_points > 0 {
                                if heal_to_full {
                                    // Show how much was actually restored.
                                    *amount = (common_spawn.max_health_points
                                        - common_spawn.health_points)
                                        .min(u16::MAX as u32)
                                        as u16;
                                    common_spawn.health_points = common_spawn.max_health_points;
                                } else {
                                    common_spawn.health_points = (common_spawn.health_points
                                        + *amount as u32)
                                        .min(common_spawn.max_health_points);
                                }
                            }
                            let effective = common_spawn.health_points.saturating_sub(before);
                            add_healing_enmity(instance, from_actor_id, effective);
                        }
                        TargetEffectKind::Damage {
                            amount,
                            damage_element,
                            damage_type,
                            ..
                        } => {
                            // Barriers take it first (`server/barrier.rs`); one used up loses its status.
                            let through = crate::server::barrier::absorb_and_break(
                                network.clone(),
                                instance,
                                request.target.object_id,
                                *amount as u32,
                                *damage_type,
                            );
                            // A director's floor under an NPC's health (`Instance::health_floors`.)
                            let held_at = instance
                                .health_floors
                                .get(&request.target.object_id)
                                .copied()
                                .unwrap_or_default();
                            let Some(actor) = instance.find_actor_mut(request.target.object_id)
                            else {
                                continue;
                            };
                            let hit_player = matches!(actor, NetworkedActor::Player { .. });
                            let floor = u32::from(
                                modifiers::has_hp_floor(&status_ids(actor)) || spares_life,
                            )
                            .max(held_at);
                            let common_spawn = actor.get_common_spawn_mut();
                            if common_spawn.name_id != STRIKING_DUMMY_NAME_ID {
                                common_spawn.health_points = common_spawn
                                    .health_points
                                    .saturating_sub(through)
                                    .max(floor.min(common_spawn.health_points));
                            }

                            // Being hit interrupts searching something for a quest, and a quest's talk mid-scene.
                            if hit_player && *amount > 0 {
                                let mut network = network.lock();
                                instance.interrupt_event_action(
                                    &mut network,
                                    request.target.object_id,
                                    EventActionInterruption::Hit,
                                );
                                network.send_to_by_actor_id(
                                    request.target.object_id,
                                    FromServer::PlayerHit,
                                    DestinationNetwork::ZoneClients,
                                );
                            }

                            // Being hit wakes you up.
                            if *amount > 0
                                && let Some(sleep) = instance
                                    .find_actor(request.target.object_id)
                                    .and_then(|actor| actor.status_effects())
                                    .and_then(|statuses| statuses.get(modifiers::SLEEP))
                            {
                                instance.insert_task(
                                    from_id,
                                    request.target.object_id,
                                    Duration::ZERO,
                                    QueuedTaskData::LoseStatusEffect {
                                        effect_id: sleep.effect_id,
                                        effect_param: sleep.param,
                                        effect_source_actor_id: sleep.source_actor_id,
                                    },
                                );
                            }

                            // And ends what the director says a hit of this action ends (`Instance::hit_ends`.)
                            if *amount > 0 {
                                end_statuses_a_hit_ends(
                                    instance,
                                    request.target.object_id,
                                    request.action_id,
                                );
                                spend_on_a_hit(&network, instance, request.target.object_id);
                            }

                            // Update from game data
                            let mut game_data = game_data.lock();
                            *damage_element =
                                game_data.get_action_damage_element(request.action_id);
                        }
                        TargetEffectKind::InterruptAction => {
                            interrupt_cast(network.clone(), instance, request.target.object_id);
                        }
                        // (With a first byte it's a toss, `toss_target`, not a pet.)
                        TargetEffectKind::SummonPet { unk } if unk[0] == 0 => {
                            // (Whichever was out goes: it used to stay beside the new one.)
                            pet::dismiss(&mut network.lock(), instance, from_actor_id);
                            pet::summon_carbuncle(
                                &mut network.lock(),
                                &mut game_data.lock(),
                                instance,
                                from_actor_id,
                            );
                        }
                        TargetEffectKind::SummonCompanion { .. } => {
                            // Summoned once the action's results are out (server/companion.rs.)
                            summon_companion = true;
                        }
                        _ => {}
                    }
                }

                // An attack the target turns back on whoever made it, by a status it has (`reflect.rs`: Leviathan's
                // head turns back shots, his tail spells.)
                reflect_attack(
                    instance,
                    from_actor_id,
                    request.target.object_id,
                    request.action_id,
                    action_info.as_ref().map(|info| info.range),
                    &mut effects_builder.effects,
                );

                // Two NPCs with one health between them (`director:share_health`): what one lost, both have.
                share_health(network.clone(), instance, request.target.object_id);

                update_actor_hp_mp_after_hit(network.clone(), instance, request.target.object_id);
                if from_actor_id != request.target.object_id {
                    // The caster's HP may have changed too, e.g. from a drain.
                    update_actor_hp_mp(network.clone(), instance, from_actor_id);
                }

                // The packet shows the target (if the attack caught it) and the first others it caught; those
                // beyond get flying text of their own.
                let main_shown = usize::from(
                    request.target.object_id != from_actor_id
                        && !effects_builder.effects.is_empty(),
                );
                // Each one more of a status that counts up, as its target's is (`status_as_taken`): Vulnerability Up
                // stayed at one for whoever a helper's circle caught twice, until 2026-12-24. And one refused is refused:
                // the hound's 7873 does nothing but hurt X'rhun (quest battle 161; status_resistance.json.)
                for (target_id, effects) in &mut area_bystanders {
                    for effect in effects {
                        *effect = status_as_taken(instance, *target_id, *effect);
                    }
                }
                for (index, (target_id, effects)) in area_bystanders.iter().enumerate() {
                    hit_area_bystander(
                        network.clone(),
                        instance,
                        from_actor_id,
                        *target_id,
                        effects,
                        main_shown + index >= MAX_AOE_PACKET_TARGETS,
                        request.action_id,
                    );
                }
                // An enemy's knockback moves the NPCs it lands on (party bots, Duty Support members): a player's client
                // moves its own player, but nothing moved an NPC (`knock_back_npc`.)
                if matches!(
                    instance.actors.get(&from_actor_id),
                    Some(NetworkedActor::Npc { .. })
                ) {
                    let mut game_data = game_data.lock();
                    if request.target.object_id != from_actor_id {
                        knock_back_npc(
                            instance,
                            &mut game_data,
                            from_actor_id,
                            request.target.object_id,
                            &effects_builder.effects,
                        );
                    }
                    crate::server::rush::rush_to_target(
                        instance,
                        &mut game_data,
                        from_actor_id,
                        request.target.object_id,
                        &effects_builder.effects,
                    );
                    for (target_id, effects) in &area_bystanders {
                        knock_back_npc(
                            instance,
                            &mut game_data,
                            from_actor_id,
                            *target_id,
                            effects,
                        );
                    }
                }
            }
        }

        // TODO: send Cooldown ActorControlSelf

        // The ActionEffect's global sequence, which its results name, and who it showed effects on.
        let effect_sequence;
        let shown_on: Vec<ObjectId>;
        // Those it landed on (not missed: a gaze looked away from), for what lasts on them (`walk_to_caster`.)
        let landed_on: Vec<ObjectId>;
        // An NPC's: whom it gave a status, and the ones it took off.
        let mut npc_gave: Option<Vec<ObjectId>> = None;
        let mut npc_took: Vec<(ObjectId, u16)> = Vec::new();
        {
            let mut network = network.lock();

            // ActionResult
            {
                let as_object = |object_id: ObjectId| ObjectTypeId {
                    object_id,
                    object_type: ObjectTypeKind::None,
                };
                // Everyone the action landed on, with what it did to each: an area action shows every one of them, as
                // retail does (players' area actions and NPCs' area attacks alike), not one representative target with
                // flying text on the rest.
                let area_action = action_info
                    .is_some_and(|info| info.area_shape().is_some() || info.is_area_of_effect());
                // An NPC's action retail cast at no one (`cast_aims.json`'s "none": Cape Westwind's helpers' rows,
                // 28865) lands on no one too, though a director's `actor_use_action` gave the helper itself as its
                // target: retail's AoeEffect8 has 0xE0000000 as its animation's target, and the server's named the
                // helper, an actor the client doesn't draw (Bob's test of 2026-11-18, "some of his AOE don't have
                // effects"; Connor's Chronofoil capture e834e436.)
                // Aimed at the ground, at no one: retail's AoeEffect8 for the armour's 1128 named 0xE0000000 and the spot
                // (Bob's Chronofoil capture 6320ae56.)
                let ground_aim =
                    data.lock()
                        .find_actor_instance(from_actor_id)
                        .and_then(|instance| {
                            instance
                                .ground_aims
                                .get(&(from_actor_id, request.action_id))
                                .copied()
                        });
                let aimed_at_someone = ground_aim.is_none()
                    && aimed_at_someone(
                        request.target.object_id,
                        npc_cast_rotation.is_some(),
                        request.action_id,
                        action_info.as_ref().map(|info| info.cast_type),
                    );
                // An NPC's action at no one that isn't an area either (a leap: Cape Westwind's boss's 28872, retail's
                // AoeEffect8 with 0xE0000000 for its animation's target and no targets at all) shows no one: the
                // server's named the boss himself in an ActionEffect1, and Bob saw no leap, only the move that
                // follows it ("still teleporting to ring end and ring center", 2026-11-18.)
                let at_no_one = lands_on_no_one(
                    npc_cast_rotation.is_some(),
                    aimed_at_someone,
                    area_action,
                    request.target.object_id == from_actor_id,
                    effects_builder.effects.is_empty(),
                );
                let mut shown: Vec<(ObjectTypeId, Vec<TargetEffect>)> = match &aoe_result {
                    Some(aoe) => aoe
                        .shown
                        .iter()
                        .map(|(id, effects)| (as_object(*id), effects.clone()))
                        .collect(),
                    None => {
                        let mut shown = Vec::new();
                        // An area attack that missed its target (or one cast on oneself, whose caster takes nothing)
                        // shows only those it caught.
                        if (!area_action && !at_no_one)
                            || (request.target.object_id != from_actor_id
                                && !effects_builder.effects.is_empty())
                        {
                            shown.push((request.target, effects_builder.effects.clone()));
                        }
                        shown.extend(
                            area_bystanders
                                .iter()
                                .map(|(id, effects)| (as_object(*id), effects.clone())),
                        );
                        shown
                    }
                };
                for (target, effects) in &mut shown {
                    if blocked.contains(&target.object_id) {
                        shown_blocked(effects);
                    }
                }
                // AoeEffect8 for an area action unless it was aimed at someone and landed on exactly one (retail, Bob's
                // Copperbell Mines captures of 2026-10-25: area attacks that caught no one, several, or were aimed at
                // the ground went as AoeEffect8, 172 of them; one aimed at someone that caught one, as ActionEffect1.)
                // One on the whole party too, as an AoeEffect8 at its user naming each (`EffectsBuilder::on_party`.)
                let use_aoe_packet = (((area_action || at_no_one)
                    && !(shown.len() == 1 && aimed_at_someone))
                    || effects_builder.on_party)
                    && shown.len() <= MAX_AOE_PACKET_TARGETS;
                // An NPC's action closes each target's effects with its own number as a combo's
                // (`1B 00 00 00 00 80` and the action): every one of an enemy's or a battle's ally's that named a
                // target in Bob's Chronofoil captures of The Ultimate Weapon's last battle and the Porta Decumana
                // (114 of 114, 88 of 88, 83 of 83 and 254 of 255, the boss's auto-attacks among them, and each target
                // of an area: 28 of 30.) Party bots, Duty Support members, pets and chocobos aren't among them.
                let closes =
                    data.lock()
                        .find_actor_instance(from_actor_id)
                        .is_some_and(|instance| {
                            closes_with_its_number(instance, from_actor_id, &request)
                        });
                let closing = closes.then(|| {
                    TargetEffect(TargetEffectKind::ExecuteCombo {
                        sequence: 0,
                        unk2: 0,
                        unk3: 0,
                        unk4: 0,
                        unk5: 128,
                        action_id: request.action_id as u16,
                    })
                });
                let effects_of = |effects: &[TargetEffect]| {
                    // The packet only has room for 8 effects per target.
                    let mut packed = [TargetEffect::default(); 8];
                    let mut count = 0;
                    for effect in effects {
                        // (A script's own `execute_combo` is the closing one.)
                        if closing.is_some()
                            && matches!(effect.0, TargetEffectKind::ExecuteCombo { .. })
                        {
                            continue;
                        }
                        if count == packed.len() - usize::from(closing.is_some()) {
                            break;
                        }
                        packed[count] = *effect;
                        count += 1;
                    }
                    if let Some(closing) = closing {
                        packed[count] = closing;
                    }
                    packed
                };

                let action_animation_id;
                {
                    let mut game_data = game_data.lock();

                    // TODO: Not sure if this is correct in every item situation
                    // If the action is an item being used, the animation id doesn't necessarily match the action id.
                    action_animation_id = if request.action_type == ActionType::Item
                        && let Some((action_type, _, _)) = game_data
                            .lookup_item_action_data(item_and_hq(request.action_id).0, false)
                    {
                        action_type
                    } else {
                        // Otherwise, just assume the animation id is the action key for now.
                        request.action_id as u16
                    };
                }

                let animation_lock = npc_animation_lock.unwrap_or_else(|| {
                    animation_lock(request.action_type, request.action_id, has_cast_time)
                });
                if from_npc
                    && let Some(instance) = data.lock().find_actor_instance_mut(from_actor_id)
                {
                    let lock =
                        npc_animation_lock.unwrap_or(crate::server::npc_behavior::LEAST_LOCK);
                    instance.npc_locks.insert(
                        from_actor_id,
                        Instant::now() + Duration::from_secs_f32(lock.max(0.0)),
                    );
                }
                // An NPC stands where it is through the lock of an action it cast on itself (`stand_through_lock`), and
                // of one at no one (its leap: retail's boss began nothing and went nowhere for 28872's 2.1 s but
                // where the director put him.)
                if let Some(lock) = npc_animation_lock.filter(|_| {
                    !npc_auto_attack
                        && ((has_cast_time && request.target.object_id == from_actor_id)
                            || at_no_one)
                }) && let Some(instance) = data.lock().find_actor_instance_mut(from_actor_id)
                {
                    stand_through_lock(instance, from_actor_id, lock, Instant::now());
                }
                // Auto-attacks swing one of three ways, picked at random (retail, Bob's Chronofoil captures: 0, 1 and 2
                // about a third each over 663; Kawari always sent 0.)
                let animation_variation = if request.action_type == ActionType::Action
                    && (AUTO_ATTACK_ACTIONS.contains(&request.action_id) || npc_auto_attack)
                {
                    fastrand::u8(0..3)
                } else {
                    0
                };
                let ipc = if use_aoe_packet {
                    // Aimed at no one: the animation plays on no one, at the spot (retail: 0xE0000000 and the point.)
                    let (animation_target_id, position) = if aimed_at_someone {
                        (
                            animation_shown_on(
                                request.target,
                                from_actor_id,
                                npc_cast_rotation.is_some(),
                                request.action_id,
                                action_info.as_ref().map(|info| info.cast_type),
                            ),
                            Position::default(),
                        )
                    } else {
                        let aimed = data
                            .lock()
                            .find_actor_instance(from_actor_id)
                            .and_then(|instance| {
                                // Where the player aimed it at the ground.
                                if let Some(aim) = ground_aim {
                                    return Some(Position(aim));
                                }
                                // Where its director aimed it (`director:aim_action`), else where it was cast.
                                if let Some(aim) = instance
                                    .action_aims
                                    .get(&(from_actor_id, request.action_id))
                                {
                                    return Some(Position(*aim));
                                }
                                match instance.find_actor(from_actor_id) {
                                    Some(NetworkedActor::Npc { cast, .. }) => {
                                        own_cast(cast, request.action_id)
                                            .map(|cast| Position(cast.target_position))
                                    }
                                    _ => None,
                                }
                            })
                            .unwrap_or(common_spawn.position);
                        (as_object(ObjectId(0xE000_0000)), aimed)
                    };
                    AoeEffect {
                        animation_target_id,
                        action_id: request.action_id,
                        global_sequence: network.global_action_sequence,
                        animation_lock,
                        source_sequence: request.sequence,
                        rotation: npc_cast_rotation.unwrap_or(common_spawn.rotation),
                        spell_id: action_animation_id,
                        animation_variation,
                        action_type: request.action_type,
                        effects: shown
                            .iter()
                            .map(|(_, effects)| effects_of(effects))
                            .collect(),
                        targets: shown.iter().map(|(target, _)| *target).collect(),
                        position,
                        ..Default::default()
                    }
                    .package()
                    .unwrap()
                } else {
                    // At its target (an area attack keeps the way it was aimed, above.)
                    let single_target_rotation = facing_target
                        .or(npc_cast_rotation)
                        .unwrap_or(common_spawn.rotation);
                    let (targets, effects) = match shown.first() {
                        Some((target, effects)) => (vec![*target], effects.clone()),
                        None => (vec![request.target], Vec::new()),
                    };
                    ActionEffect {
                        animation_target_id: animation_shown_on(
                            request.target,
                            from_actor_id,
                            npc_cast_rotation.is_some(),
                            request.action_id,
                            action_info.as_ref().map(|info| info.cast_type),
                        ),
                        targets,
                        action_id: request.action_id,
                        animation_lock,
                        rotation: single_target_rotation,
                        spell_id: action_animation_id,
                        animation_variation,
                        source_sequence: request.sequence,
                        effects: effects_of(&effects),
                        action_type: request.action_type,
                        global_sequence: network.global_action_sequence,
                        ..Default::default()
                    }
                    .package()
                    .unwrap()
                };
                effect_sequence = network.global_action_sequence;
                if npc_cast_rotation.is_some() {
                    let on: Vec<(ObjectId, Vec<TargetEffect>)> = shown
                        .iter()
                        .map(|(target, effects)| (target.object_id, effects.clone()))
                        .collect();
                    npc_gave = Some(given_a_status(&on));
                    npc_took = statuses_taken_off(&on);
                }
                landed_on = shown
                    .iter()
                    .filter(|(_, effects)| {
                        effects
                            .iter()
                            .any(|effect| !matches!(effect.0, TargetEffectKind::Miss))
                    })
                    .map(|(target, _)| target.object_id)
                    .collect();
                shown_on = shown
                    .iter()
                    .take(if use_aoe_packet {
                        MAX_AOE_PACKET_TARGETS
                    } else {
                        1
                    })
                    .filter(|(_, effects)| !effects.is_empty())
                    .map(|(target, _)| target.object_id)
                    .collect();
                network.global_action_sequence += 1;

                let mut data = data.lock();

                let Some(instance) = data.find_actor_instance_mut(request.target.object_id) else {
                    return;
                };
                // The action that ends it (`Timeline::ends_with`): SetMode `[2, 2]` with it, as retail's.
                let was_dying = instance.dying.contains(&from_actor_id);
                crate::server::actor::ends_with_its_action(
                    &mut network,
                    instance,
                    from_actor_id,
                    request.action_id,
                );
                network.send_in_range_inclusive_instance(
                    from_actor_id,
                    instance,
                    FromServer::PacketSegment(ipc, from_actor_id),
                    DestinationNetwork::ZoneClients,
                );
                // An NPC or a party bot stays turned to whom it struck (a player's own client turns them.)
                if !use_aoe_packet
                    && let Some(rotation) = facing_target
                    && let Some(NetworkedActor::Npc { spawn, .. }) =
                        instance.find_actor_mut(from_actor_id)
                {
                    spawn.common.rotation = rotation;
                }
                // Its dying action (`Timeline::dying_action`): SetMode `[2, 2]` again after it, as retail's.
                if was_dying {
                    network.send_ac_in_range_inclusive_instance(
                        instance,
                        from_actor_id,
                        ActorControlCategory::SetMode {
                            mode: CharacterMode::Dead,
                            mode_arg: crate::server::actor::DYING_MODE_ARG as u32,
                        },
                    );
                }
                // What it shouts with it, in the same instant (`Timeline::shouts`.)
                if let Some(line) = npc_shout(instance, from_actor_id, request.action_id) {
                    network.send_ac_in_range_inclusive_instance(
                        instance,
                        from_actor_id,
                        ActorControlCategory::NpcShout { line },
                    );
                }
            }
        }

        if !npc_took.is_empty() {
            let mut data = data.lock();
            if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
                for (target, status) in npc_took {
                    effect::lose_effect_instance(network.clone(), instance, target, status);
                }
            }
        }

        if summon_companion {
            companion::summon(&data, &network, &game_data, from_actor_id);
        }
        // Those who blocked it, for what a block gives (`modifiers::TP_A_BLOCK`.)
        if !blocked.is_empty()
            && let Some(instance) = data.lock().find_actor_instance_mut(from_actor_id)
        {
            for id in blocked.iter().copied() {
                familiar::after_a_block(&network, instance, id);
            }
        }

        // What it gives, landing on each a moment after its effect: statuses, damage over time and barriers, with the
        // EffectResult that shows them (`landings.rs`.)
        let mut landings: Vec<(ObjectId, Landing)> = Vec::new();
        {
            let landing_on = |landings: &mut Vec<(ObjectId, Landing)>, id: ObjectId| -> usize {
                landings
                    .iter()
                    .position(|(on, _)| *on == id)
                    .unwrap_or_else(|| {
                        landings.push((
                            id,
                            Landing {
                                for_the_fallen: effects_builder.for_the_fallen,
                                ..Landing::new(
                                    from_actor_id,
                                    effect_sequence,
                                    if id == from_actor_id {
                                        request.target.object_id
                                    } else {
                                        id
                                    },
                                )
                            },
                        ));
                        landings.len() - 1
                    })
            };
            // An area's to each it gave some; anyone else's to its target, and an enemy's to those it caught too.
            let given: Vec<(ObjectId, Vec<Arriving>)> = match &aoe_result {
                Some(aoe) => aoe.status_targets.clone(),
                None => std::iter::once((
                    request.target.object_id,
                    landings::given(&effects_builder.effects),
                ))
                .chain(
                    area_bystanders
                        .iter()
                        .filter(|(_, effects)| {
                            !effects
                                .iter()
                                .any(|effect| matches!(effect.0, TargetEffectKind::Miss))
                        })
                        .map(|(id, effects)| (*id, landings::given(effects))),
                )
                .collect(),
            };
            for (id, statuses) in given {
                if !statuses.is_empty() {
                    let index = landing_on(&mut landings, id);
                    landings[index].1.statuses.extend(statuses);
                }
            }
            for effect in &effects_builder.effects {
                match effect.0 {
                    TargetEffectKind::GainEffectSelf {
                        effect_id,
                        duration,
                        param,
                        unk1,
                        ..
                    } => {
                        let index = landing_on(&mut landings, from_actor_id);
                        landings[index].1.statuses.push(Arriving {
                            status: effect_id,
                            strength: unk1 as i8,
                            param,
                            duration,
                        });
                    }
                    TargetEffectKind::LoseEffect { .. } => {
                        let index = landing_on(&mut landings, from_actor_id);
                        landings[index].1.taken += 1;
                    }
                    _ => {}
                }
            }
            // Whoever its over-time effects and barriers go to: those it gave a status, else its target.
            let gave: Vec<ObjectId> = aoe_result
                .as_ref()
                .map(|aoe| aoe.status_targets.iter().map(|(id, _)| *id).collect())
                .unwrap_or_else(|| vec![request.target.object_id]);
            let ticks_on = npc_gave.clone().filter(|_| aoe_result.is_none());
            for spec in &effects_builder.periodic {
                let on = if spec.on_self {
                    vec![from_actor_id]
                } else {
                    ticks_on.clone().unwrap_or_else(|| gave.clone())
                };
                for id in on {
                    let index = landing_on(&mut landings, id);
                    landings[index].1.periodic.push(*spec);
                }
            }
            for spec in &effects_builder.barriers {
                let on = if spec.on_self {
                    vec![from_actor_id]
                } else {
                    gave.clone()
                };
                for id in on {
                    let index = landing_on(&mut landings, id);
                    landings[index].1.barriers.push(*spec);
                }
            }
        }
        // (Those whose own EffectResult says it landed.)
        let told: Vec<ObjectId> = landings
            .iter()
            .filter(|(_, landing)| !landing.statuses.is_empty())
            .map(|(id, _)| *id)
            .collect();
        {
            let mut data = data.lock();
            if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
                for (id, landing) in landings {
                    landings::send(
                        instance,
                        id,
                        request.action_type,
                        request.action_id,
                        landing,
                    );
                }
            }
        }

        {
            // Players it lands on walk towards the one who used it, as the hit lands, for a while (`walk_to_caster`:
            // Lady Amandine's Beguiling Mist; retail's ForcedMoveTowards came with each one's result, 0.7 s after the
            // area's effect, and ForcedMoveEnd 3.0 s after it.)
            if let Some(walk) = effects_builder.walk_to_caster {
                let mut data = data.lock();
                if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
                    for player in landed_on.iter().copied() {
                        if player == from_actor_id
                            || !matches!(
                                instance.find_actor(player),
                                Some(NetworkedActor::Player { .. })
                            )
                        {
                            continue;
                        }
                        instance.insert_task(
                            ClientId::default(),
                            player,
                            EFFECT_RESULT_AFTER,
                            QueuedTaskData::WalkToCaster {
                                towards: from_actor_id,
                                speed: walk.speed,
                                pose: walk.pose,
                            },
                        );
                        instance.insert_task(
                            ClientId::default(),
                            player,
                            EFFECT_RESULT_AFTER + Duration::from_secs_f32(walk.seconds),
                            QueuedTaskData::WalkToCasterEnd { pose: walk.pose },
                        );
                    }
                }
            }

            // A director hears of a battle NPC's action that landed on players, as it lands (`onActionLanded`.)
            {
                let mut data = data.lock();
                // (And of a player's own action that asks for it, `EffectsBuilder::heard`: `onPlayerAction`.)
                if heard
                    && let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                    && !instance.directors.is_empty()
                    && let Some(NetworkedActor::Player { .. }) = instance.find_actor(from_actor_id)
                {
                    instance.insert_task(
                        ClientId::default(),
                        from_actor_id,
                        Duration::ZERO,
                        QueuedTaskData::PlayerAction {
                            action_id: request.action_id,
                        },
                    );
                }
                if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                    && !instance.directors.is_empty()
                    && let Some(NetworkedActor::Npc { .. }) = instance.find_actor(from_actor_id)
                {
                    let layout_id = instance
                        .find_actor(from_actor_id)
                        .map(|actor| actor.get_common_spawn().layout_id)
                        .unwrap_or_default();
                    let players: Vec<ObjectId> = landed_on
                        .iter()
                        .copied()
                        .filter(|target| {
                            !evaded_by.contains(target)
                                && matches!(
                                    instance.find_actor(*target),
                                    Some(NetworkedActor::Player { .. })
                                )
                        })
                        .collect();
                    // And the NPCs with a layout ID it landed on (`onActionLandedOnNpcs`.)
                    let npcs: Vec<u32> = landed_on
                        .iter()
                        .filter(|target| !evaded_by.contains(target))
                        .filter_map(|target| match instance.find_actor(*target) {
                            Some(actor @ NetworkedActor::Npc { .. }) => {
                                Some(actor.get_common_spawn().layout_id)
                            }
                            _ => None,
                        })
                        .filter(|layout| *layout != 0)
                        .collect();
                    // One whose script asks for it (`effects:heard()`) is heard of though it landed on nobody its
                    // director knows, as its user's own: Snowcloak's harriers' Dragon's Blood has no effect at all,
                    // and what follows it is the director's.
                    let npcs = if heard && layout_id != 0 && players.is_empty() && npcs.is_empty() {
                        vec![layout_id]
                    } else {
                        npcs
                    };
                    if (layout_id != 0 || heard) && (!players.is_empty() || !npcs.is_empty()) {
                        instance.insert_task(
                            ClientId::default(),
                            players.first().copied().unwrap_or(from_actor_id),
                            EFFECT_RESULT_AFTER,
                            QueuedTaskData::ActionLanded {
                                layout_id,
                                action_id: request.action_id,
                                players: players.len() as u32,
                                caster: from_actor_id,
                                npcs,
                            },
                        );
                    }
                    // And of one evaded (`EffectsBuilder::evaded_with`), from whoever evaded it.
                    for evader in &evaded_by {
                        instance.insert_task(
                            ClientId::default(),
                            *evader,
                            EFFECT_RESULT_AFTER,
                            QueuedTaskData::ActionEvaded {
                                layout_id,
                                action_id: request.action_id,
                                caster: from_actor_id,
                            },
                        );
                    }
                }
            }

            // Each target the effect showed on gets its result as the hit lands: its health, under the effect's
            // global sequence (EffectResultBasic; EffectResult when it gained statuses, above and below.) The client
            // holds an action's damage until then, so without it each hit only showed when the next action's effect
            // came (Bob's 2026-10-21 bundle). Retail sends it a time after the ActionEffect that is the action's own
            // (`landings.rs`.)
            {
                let mut data = data.lock();
                if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
                    for target_id in shown_on.iter().copied() {
                        if told.contains(&target_id) {
                            continue;
                        }
                        let lands_in = landings::after(
                            request.action_type,
                            request.action_id,
                            target_id == from_actor_id,
                        );
                        let Some(target) = instance.find_actor(target_id) else {
                            continue;
                        };
                        let current_hp = target.get_common_spawn().health_points;
                        let segment =
                            ServerZoneIpcSegment::new(ServerZoneIpcData::EffectResultBasic {
                                count: 1,
                                global_sequence: effect_sequence,
                                target_id,
                                current_hp,
                                unk3: 0,
                                unk4: 0,
                            });
                        instance.insert_task(
                            ClientId::default(),
                            target_id,
                            lands_in,
                            QueuedTaskData::EffectResultLands { segment },
                        );
                    }
                }
            }
        }

        // The Beastmaster's beasts: what the action asks of them, and what theirs does besides (`familiar.rs`.)
        if request.action_type == ActionType::Action {
            familiar::after_action(
                &data,
                &network,
                &game_data,
                from_id,
                from_actor_id,
                &request,
                action_info.as_ref().map_or(0, |info| info.effect_range),
                &landed_on,
                &effects_builder,
            );
        }

        // A thaumaturge NPC's Thunderhead (`thunderhead.rs`.)
        if matches!(request.action_type, ActionType::Action) {
            let mut data = data.lock();
            if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
                crate::server::thunderhead::after_action(
                    &network,
                    instance,
                    from_actor_id,
                    request.action_id,
                );
            }
        }

        // MP, consumed buffs and job gauges.
        apply_caster_results(
            network.clone(),
            data.clone(),
            from_id,
            from_actor_id,
            action_info,
            has_cast_time,
            &effects_builder,
        );
    }

    let mut network = network.lock();
    let msg = FromServer::NewTasks(lua_player.queued_tasks);
    network.send_to(from_id, msg, DestinationNetwork::ZoneClients);

    // Update cooldowns, currently only for the GM command
    {
        let data = data.lock();

        let Some(instance) = data.find_actor_instance(from_actor_id) else {
            return;
        };

        let Some(actor) = instance.find_actor(from_actor_id) else {
            return;
        };

        let NetworkedActor::Player {
            remove_cooldowns, ..
        } = actor
        else {
            return;
        };

        if *remove_cooldowns {
            let mut game_data = game_data.lock();
            let cooldown_group = game_data.get_action_cooldown_group(request.action_id) as u32 - 1;
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::ActorControlSelf(ActorControlCategory::SetCooldownTimer {
                    cooldown_group,
                    unk1: 0,
                    unk2: 0,
                }),
                DestinationNetwork::ZoneClients,
            );
        }
    }
}

/// The outcome of an area-of-effect action.
struct AreaOfEffectResult {
    /// Everyone the action gives status effects (and its over-time effects), with what they get.
    status_targets: Vec<(ObjectId, Vec<landings::Arriving>)>,
    /// Everyone it landed on with what it did to each, in the order the packet shows them.
    shown: Vec<(ObjectId, Vec<TargetEffect>)>,
}

/// Returns true if this actor is an enemy that is still alive: a battle NPC (not a pet, chocobo or party NPC) of a
/// battalion the caster's is at war with (`caster_enemies`, see `at_war`.)
fn is_living_enemy(actor: &NetworkedActor, caster_enemies: &[bool]) -> bool {
    matches!(actor, NetworkedActor::Npc { .. })
        && is_living_enemy_spawn(actor.get_common_spawn(), caster_enemies)
}

/// `is_living_enemy` for a battle NPC's common spawn data.
fn is_living_enemy_spawn(common: &CommonSpawn, caster_enemies: &[bool]) -> bool {
    // A part of an enemy (the Navel's Heart of the Mountain) is hit as an enemy is.
    matches!(
        common.object_kind,
        ObjectKind::BattleNpc(BattleNpcSubKind::Enemy | BattleNpcSubKind::Part)
    ) && common.health_points > 0
        && spawn_at_war(caster_enemies, common)
}

/// What an action leaves on one who evaded it (`EffectsBuilder::evaded_with`): its own effect alone (kind 27, the
/// action's ID), no damage and no status, as retail's results had the Path Infernal's duty's player while status 3709
/// was on them (Bob's Chronofoil capture d9454551 of 2026-12-06: 51 of the helpers' attacks, every one `[27]` alone.)
pub(crate) fn evaded_effects(action_id: u32) -> Vec<TargetEffect> {
    vec![TargetEffect(TargetEffectKind::ExecuteCombo {
        sequence: 0,
        unk2: 0,
        unk3: 0,
        unk4: 0,
        unk5: 128,
        action_id: action_id as u16,
    })]
}

/// An NPC no player's area action lands on, though it's of an enemy battalion and alive: one a director made
/// untargetable (the boss while the four fight for him), or a director's helper, held (`director:hold_bnpc`) and
/// spawned without the HOSTILE flag (retail's base 9020 and its like: battalion 4 as their boss, 44 HP, character flags
/// 1 where his are 3). Bob's Holy at Cape Westwind killed five of the twelve helpers that cast the boss's rows
/// (2026-11-18: the server's capture has their Kill and Defeated 273 s in.)
pub(crate) fn beyond_area_actions(
    instance: &Instance,
    id: ObjectId,
    actor: &NetworkedActor,
) -> bool {
    crate::server::npc_behavior::cannot_be_targeted(instance, id)
        || crate::server::launcher::is_launcher(instance, actor)
        || (instance.held_npcs.contains(&id)
            && matches!(actor, NetworkedActor::Npc { spawn, .. }
                if !spawn.character_data_flags.contains(CharacterDataFlag::HOSTILE)))
}

/// A status that counts up (`modifiers::COUNTED`), as `target` takes it: as many as they had and one more.
pub(crate) fn count_up(instance: &Instance, target: ObjectId, effect: &mut TargetEffect) {
    if let TargetEffectKind::GainEffect {
        effect_id, param, ..
    } = &mut effect.0
        && let Some(counted) = modifiers::counted(*effect_id)
    {
        let had = instance
            .find_actor(target)
            .and_then(|actor| actor.status_effects())
            .map_or(0, |statuses| counted.on(statuses))
            .max(landings::count_on_its_way(instance, target, *effect_id));
        *param = (had + (*param).max(1)).min(counted.most);
    }
}

/// Whom an NPC's action gave a status, of those it landed on: whoever its damage over time ticks on. An area cast on
/// itself lands on everyone in it but itself, and its ticks went to itself, where they ended at once: the freeze of
/// Snowcloak's shards hurt nobody (until 2026-12-24).
pub(crate) fn given_a_status(shown: &[(ObjectId, Vec<TargetEffect>)]) -> Vec<ObjectId> {
    shown
        .iter()
        .filter(|(_, effects)| {
            effects
                .iter()
                .any(|effect| matches!(effect.0, TargetEffectKind::GainEffect { .. }))
        })
        .map(|(id, _)| *id)
        .collect()
}

/// The statuses an NPC's action takes off those it landed on (effect 16): Shiva's 2442 breaks the freeze on all eight
/// (the Akh Afah Amphitheatre (Hard), Bob's Chronofoil capture d47efb6a of 2026-12-24.) Only shown until then.
pub(crate) fn statuses_taken_off(shown: &[(ObjectId, Vec<TargetEffect>)]) -> Vec<(ObjectId, u16)> {
    shown
        .iter()
        .flat_map(|(id, effects)| {
            effects.iter().filter_map(|effect| match effect.0 {
                TargetEffectKind::LoseEffect { effect_id, .. } => Some((*id, effect_id)),
                _ => None,
            })
        })
        .collect()
}

/// A status as the enemy `target` takes it from a player's action: for its time, for less (a second and third Stun),
/// or not at all, when the packet says so in the status's place (`resistance::Resistance`). Anyone's status that counts
/// up is one more than they had (`modifiers::COUNTED`: retail's effect and status carried the new count.)
/// Anyone else's, and anything but a status, is as it was.
pub(crate) fn status_as_taken(
    instance: &mut Instance,
    target: ObjectId,
    effect: TargetEffect,
) -> TargetEffect {
    let mut effect = effect;
    count_up(instance, target, &mut effect);
    let TargetEffectKind::GainEffect {
        effect_id,
        duration,
        ..
    } = effect.0
    else {
        return effect;
    };
    let base_id = match instance.find_actor(target) {
        Some(NetworkedActor::Npc { spawn, .. }) if !instance.party_bots.contains_key(&target) => {
            spawn.common.base_id
        }
        _ => return effect,
    };
    match instance
        .status_resistance
        .take(base_id, target, effect_id, duration, Instant::now())
    {
        Taken::For(seconds) => {
            let mut effect = effect;
            if let TargetEffectKind::GainEffect { duration, .. } = &mut effect.0 {
                *duration = seconds;
            }
            effect
        }
        Taken::Refused => TargetEffect(TargetEffectKind::StatusNoEffect {
            unk: [0; 5],
            effect_id,
        }),
    }
}

/// Applies an area-of-effect action to everyone it hits.
///
/// Damage (and any status effects, if the action deals damage) goes to enemies, while healing (and status effects otherwise) go to the caster and their party.
/// Where a player's area action is measured from: where they aimed it at the ground, else its target for one with a
/// range (Cure III), else themselves (Medica).
/// A player's area action that isn't a circle: a line, cone, cross or donut from them (the Action sheet's CastType,
/// `ActionInfo::area_shape`). Until 2026-11-26 only circles were areas for players; the rest landed on the target
/// alone, so the Praetorium's armour's Photon Stream (1129, a 10 by 2 line, aimed at the rider himself) hit the rider
/// for its 3000 and killed him in two uses (Bob's mark: "they killed me in two hits"; the server's capture has his
/// health at 26 after the first, 0 after the second, with no enemy's action on him), where retail's hit the enemies
/// in the line (capture 35e30205).
fn shaped_area(info: &ActionInfo) -> Option<AreaShape> {
    match info.area_shape()? {
        AreaShape::Circle { .. } => None,
        shape => Some(shape),
    }
}

/// How far past an area's edge it catches someone: an enemy's hitbox (its timeline's, else `UNKNOWN_HITBOX_RADIUS`),
/// a player's or a bot's.
fn area_reach(actor: &NetworkedActor) -> f32 {
    match actor {
        NetworkedActor::Npc { timeline, .. } if timeline.hitbox_radius > 0.0 => {
            timeline.hitbox_radius
        }
        NetworkedActor::Npc { .. } => UNKNOWN_HITBOX_RADIUS,
        _ => PLAYER_HITBOX_RADIUS,
    }
}

fn area_middle(
    ground_aim: Option<glam::Vec3A>,
    range: i8,
    target: Option<Position>,
    caster: Position,
) -> Position {
    match ground_aim {
        Some(aim) => Position(aim),
        None if range > 0 => target.unwrap_or(caster),
        None => caster,
    }
}

fn apply_area_of_effect(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    from_actor_id: ObjectId,
    request: &ActionRequest,
    info: &ActionInfo,
    party_members: &[ObjectId],
    effects_builder: &EffectsBuilder,
    caster_enemies: &[bool],
) -> AreaOfEffectResult {
    let Some(caster) = instance.find_actor(from_actor_id) else {
        return AreaOfEffectResult {
            status_targets: Vec::new(),
            shown: Vec::new(),
        };
    };
    let caster_position = caster.position();

    // Targeted area-of-effects (e.g. Cure III) are centered on the target, otherwise it's the caster (e.g. Medica); one
    // aimed at the ground where it was aimed (the Praetorium's armour's 1128: retail hit what stood round that spot,
    // up to 13 yalms from the rider, Bob's Chronofoil capture 6320ae56.)
    let center = area_middle(
        instance
            .ground_aims
            .get(&(from_actor_id, request.action_id))
            .copied(),
        info.range,
        instance
            .find_actor(request.target.object_id)
            .map(|actor| actor.position()),
        caster_position,
    );
    let radius = info.effect_range as f32 + AOE_HITBOX_LENIENCY;
    let distance_to = |actor: &NetworkedActor| actor.position().0.distance(center.0);
    // A line, cone, cross or donut from the caster, the way they faced as they used it, as the client draws it; a
    // circle as before.
    let shape = shaped_area(info);
    let caster_hitbox = info.area_hitbox(PLAYER_HITBOX_RADIUS);
    let inside = |actor: &NetworkedActor| match shape {
        Some(shape) => in_area_with_reach(
            shape,
            caster_position.0,
            request.rotation1,
            center.0,
            actor.position().0,
            caster_hitbox,
            area_reach(actor),
        ),
        None => distance_to(actor) <= radius,
    };

    let has_damage = effects_builder
        .effects
        .iter()
        .any(|effect| matches!(effect.0, TargetEffectKind::Damage { .. }));
    let has_heal = effects_builder
        .effects
        .iter()
        .any(|effect| matches!(effect.0, TargetEffectKind::Heal { .. }));
    let has_interrupt = effects_builder
        .effects
        .iter()
        .any(|effect| matches!(effect.0, TargetEffectKind::InterruptAction));
    let multiplier = enmity_multiplier(instance, from_actor_id);

    // Enemies in range, closest first, but the primary target always comes first.
    let mut hostiles: Vec<(ObjectId, f32)> = instance
        .actors
        .iter()
        .filter(|(_, actor)| is_living_enemy(actor, caster_enemies) && inside(actor))
        .filter(|(id, actor)| !beyond_area_actions(instance, **id, actor))
        .map(|(id, actor)| (*id, distance_to(actor)))
        .collect();
    hostiles.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut hostiles: Vec<ObjectId> = hostiles.into_iter().map(|(id, _)| id).collect();
    if let Some(index) = hostiles
        .iter()
        .position(|id| *id == request.target.object_id)
    {
        let id = hostiles.remove(index);
        hostiles.insert(0, id);
    }

    // The caster and any party members in range that are still alive, party bots and Duty Support's members among them
    // (they're NPCs here, and only players counted: Bob's Medica in the Stone Vigil with Duty Support healed him alone,
    // the others 1-13 yalms away, bundle 20261110-134029.) The primary target comes first.
    let leaders: Vec<ObjectId> = std::iter::once(from_actor_id)
        .chain(party_members.iter().copied())
        .collect();
    let bots: Vec<ObjectId> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.in_party && leaders.contains(&bot.leader))
        .map(|(id, _)| *id)
        .collect();
    let mut friendlies: Vec<ObjectId> = Vec::new();
    for id in leaders.iter().copied().chain(bots.iter().copied()) {
        if friendlies.contains(&id) {
            continue;
        }
        if let Some(actor) = instance.find_actor(id)
            && (matches!(actor, NetworkedActor::Player { .. }) || bots.contains(&id))
            && actor.get_common_spawn().health_points > 0
            && inside(actor)
        {
            friendlies.push(id);
        }
    }
    if let Some(index) = friendlies
        .iter()
        .position(|id| *id == request.target.object_id)
    {
        let id = friendlies.remove(index);
        friendlies.insert(0, id);
    }

    let mut touched: Vec<ObjectId> = Vec::new();
    // What each target took, for the packet.
    let mut damage_taken: Vec<(ObjectId, bool)> = Vec::new();
    let mut guarded_targets: Vec<ObjectId> = Vec::new();

    // Damage enemies
    if has_damage {
        let falloff = effects_builder.aoe_falloff_percent as u32;
        for (index, target_id) in hostiles.iter().enumerate() {
            first_attack::tag(&mut network.lock(), instance, *target_id, from_actor_id);

            // One with its guard up towards the caster takes nothing either (`guards_against`), shown as blocked.
            let guarded = guards_against(instance, *target_id, from_actor_id);
            if guarded {
                guarded_targets.push(*target_id);
            }
            let multiplier = if multiplier > 1 && off_tank_on(instance, from_actor_id, *target_id) {
                1
            } else {
                multiplier
            };
            let Some(actor) = instance.find_actor_mut(*target_id) else {
                continue;
            };
            let invulnerable = cannot_be_hurt(actor) || guarded;

            // The first target takes full damage, everyone else may take less.
            let total: u32 = effects_builder
                .effects
                .iter()
                .filter_map(|effect| match effect.0 {
                    TargetEffectKind::Damage {
                        amount, unk3, unk4, ..
                    } => Some(kawari::ipc::zone::damage_amount(amount, unk3, unk4)),
                    _ => None,
                })
                .map(|amount| {
                    if index == 0 {
                        amount
                    } else {
                        amount * (100 - falloff) / 100
                    }
                })
                .sum();
            // None from hits that can't hurt it (as for a single target, above.)
            if !invulnerable {
                actor.add_enmity(from_actor_id, total.saturating_mul(multiplier));
            }

            if !invulnerable {
                // Barriers take it first (`server/barrier.rs`.)
                let through = crate::server::barrier::absorb_and_break(
                    network.clone(),
                    instance,
                    *target_id,
                    total,
                    damage_type_of(&effects_builder.effects),
                );
                let Some(actor) = instance.find_actor_mut(*target_id) else {
                    continue;
                };
                let common_spawn = actor.get_common_spawn_mut();
                if common_spawn.name_id != STRIKING_DUMMY_NAME_ID {
                    common_spawn.health_points = common_spawn.health_points.saturating_sub(through);
                }

                // The packet shows the first eight; the rest get numbers of their own.
                if index >= MAX_AOE_PACKET_TARGETS {
                    let mut network = network.lock();
                    network.send_ac_in_range_inclusive_instance(
                        instance,
                        *target_id,
                        ActorControlCategory::DamageFlyingText {
                            unk1: 0,
                            amount: total,
                            source_actor_id: from_actor_id,
                            unk4: 0,
                        },
                    );
                }
            }

            if has_interrupt {
                interrupt_cast(network.clone(), instance, *target_id);
            }

            damage_taken.push((*target_id, invulnerable));
            touched.push(*target_id);
        }
    }

    // Heal the caster and their party
    if has_heal {
        let total: u32 = effects_builder
            .effects
            .iter()
            .filter_map(|effect| match effect.0 {
                TargetEffectKind::Heal { amount, .. } => Some(amount as u32),
                _ => None,
            })
            .sum();

        for target_id in &friendlies {
            let Some(actor) = instance.find_actor_mut(*target_id) else {
                continue;
            };
            let common_spawn = actor.get_common_spawn_mut();
            let before = common_spawn.health_points;
            common_spawn.health_points = if effects_builder.heal_to_full {
                common_spawn.max_health_points
            } else {
                (common_spawn.health_points + total).min(common_spawn.max_health_points)
            };
            let effective = common_spawn.health_points.saturating_sub(before);
            add_healing_enmity(instance, from_actor_id, effective);

            if !touched.contains(target_id) {
                touched.push(*target_id);
            }
        }
    }

    for target_id in &guarded_targets {
        let layout_id = instance
            .find_actor(*target_id)
            .map(|actor| actor.get_common_spawn().layout_id)
            .unwrap_or_default();
        if let Some(director) = instance.directors.first_mut() {
            director.on_actor_guarded(layout_id, from_actor_id);
        }
    }

    // Status effects go to whoever the action is aimed at, as it lands (`landings.rs`.)
    let for_enemies = has_damage || effects_builder.on_enemies;
    if effects_builder.on_enemies && !has_damage {
        for target_id in &hostiles {
            first_attack::tag(&mut network.lock(), instance, *target_id, from_actor_id);
            if let Some(actor) = instance.find_actor_mut(*target_id) {
                actor.add_enmity(from_actor_id, 1);
            }
        }
    }
    let status_receivers = if for_enemies { &hostiles } else { &friendlies };
    let mut status_targets: Vec<(ObjectId, Vec<landings::Arriving>)> = Vec::new();
    let mut statuses_taken: std::collections::HashMap<ObjectId, Vec<TargetEffect>> =
        std::collections::HashMap::new();
    for target_id in status_receivers {
        // One that can't be hurt takes none of an attack's statuses either (`shown_to_the_invulnerable`.)
        if has_damage
            && (instance.find_actor(*target_id).is_some_and(cannot_be_hurt)
                || guarded_targets.contains(target_id))
        {
            continue;
        }
        for effect in &effects_builder.effects {
            // An enemy takes it for less each time, or not at all (`status_as_taken`): what it took is what the
            // packet shows for it.
            let effect = if for_enemies && matches!(effect.0, TargetEffectKind::GainEffect { .. }) {
                let taken = status_as_taken(instance, *target_id, *effect);
                statuses_taken.entry(*target_id).or_default().push(taken);
                taken
            } else {
                *effect
            };
            let arriving = landings::given(&[effect]);
            if arriving.is_empty() {
                continue;
            }
            match status_targets.iter_mut().find(|(id, _)| id == target_id) {
                Some((_, statuses)) => statuses.extend(arriving),
                None => status_targets.push((*target_id, arriving)),
            }
        }
        toss_target(
            &mut network.lock(),
            instance,
            *target_id,
            &effects_builder.effects,
        );
    }

    for target_id in touched {
        update_actor_hp_mp_after_hit(network.clone(), instance, target_id);
    }

    // Each target with what it took: an enemy its own damage (less for all but the first), or Invincible; an ally
    // the heal; and the statuses on those they went to.
    let mut shown: Vec<(ObjectId, Vec<TargetEffect>)> = Vec::new();
    if has_damage {
        let falloff = effects_builder.aoe_falloff_percent as u32;
        for (index, (target_id, invulnerable)) in damage_taken.iter().enumerate() {
            let mut taken = statuses_taken
                .remove(target_id)
                .unwrap_or_default()
                .into_iter();
            let effects = effects_builder
                .effects
                .iter()
                .filter(|effect| !matches!(effect.0, TargetEffectKind::Heal { .. }))
                .map(|effect| {
                    let mut effect = *effect;
                    if matches!(effect.0, TargetEffectKind::GainEffect { .. })
                        && let Some(taken) = taken.next()
                    {
                        effect = taken;
                    }
                    match &mut effect.0 {
                        TargetEffectKind::Damage { .. } if guarded_targets.contains(target_id) => {
                            effect = TargetEffect(BLOCKED_FOR_NOTHING);
                        }
                        TargetEffectKind::Damage { .. } if *invulnerable => {
                            effect = TargetEffect(TargetEffectKind::Invincible {});
                        }
                        TargetEffectKind::Damage { amount, .. } if index > 0 => {
                            *amount = (*amount as u32 * (100 - falloff) / 100) as u16;
                        }
                        _ => {}
                    }
                    effect
                })
                .collect();
            shown.push((*target_id, effects));
        }
    }
    if effects_builder.on_enemies && !has_damage {
        for target_id in &hostiles {
            let taken = statuses_taken.remove(target_id).unwrap_or_default();
            shown.push((*target_id, taken));
        }
    } else if has_heal || !has_damage {
        for target_id in &friendlies {
            if shown.iter().any(|(id, _)| id == target_id) {
                continue;
            }
            let effects = effects_builder
                .effects
                .iter()
                .filter(|effect| {
                    !matches!(
                        effect.0,
                        TargetEffectKind::Damage { .. } | TargetEffectKind::InterruptAction
                    )
                })
                .filter(|effect| {
                    !matches!(effect.0, TargetEffectKind::GainEffect { .. }) || !has_damage
                })
                .copied()
                .collect();
            shown.push((*target_id, effects));
        }
    }

    AreaOfEffectResult {
        status_targets,
        shown,
    }
}

/// Handles everything that happens to the caster after an action resolves: MP, consumed buffs and job gauges.
#[allow(clippy::too_many_arguments)]
fn apply_caster_results(
    network: Arc<Mutex<NetworkState>>,
    data: Arc<Mutex<WorldServer>>,
    from_id: ClientId,
    from_actor_id: ObjectId,
    action_info: Option<ActionInfo>,
    has_cast_time: bool,
    effects_builder: &EffectsBuilder,
) {
    let mut data = data.lock();
    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
        return;
    };

    // Figure out the MP cost, and which buffs were used up.
    let mut consumed_effects = effects_builder.consumed_effects.clone();
    let mut mp_cost = effects_builder
        .mp_cost_override
        .unwrap_or_else(|| action_info.map(|info| info.mp_cost()).unwrap_or(0));
    if let Some(actor) = instance.find_actor(from_actor_id)
        && let Some(status_effects) = actor.status_effects()
    {
        if mp_cost > 0 && status_effects.get(EFFECT_THIN_AIR).is_some() {
            mp_cost = 0;
            consumed_effects.push(EFFECT_THIN_AIR);
        }
        if has_cast_time && status_effects.get(EFFECT_SWIFTCAST).is_some() {
            consumed_effects.push(EFFECT_SWIFTCAST);
        }
    }

    if mp_cost > 0 || effects_builder.restore_mp > 0 || effects_builder.restore_gp > 0 {
        if let Some(actor) = instance.find_actor_mut(from_actor_id) {
            let common_spawn = actor.get_common_spawn_mut();
            let mp = (common_spawn.resource_points.saturating_sub(mp_cost) as u32)
                .saturating_add(effects_builder.restore_mp)
                .saturating_add(
                    // (A gatherer's resource points are GP.)
                    if crate::common::is_gatherer(common_spawn.classjob_id) {
                        effects_builder.restore_gp
                    } else {
                        0
                    },
                )
                .min(common_spawn.max_resource_points as u32);
            common_spawn.resource_points = mp as u16;
        }
        update_actor_hp_mp(network.clone(), instance, from_actor_id);
    }

    for effect_id in consumed_effects {
        instance.insert_task(
            from_id,
            from_actor_id,
            Duration::ZERO,
            QueuedTaskData::LoseStatusEffect {
                effect_id,
                effect_param: 0,
                effect_source_actor_id: from_actor_id,
            },
        );
    }

    // Remove a single stack from stacking buffs (e.g. Sacred Sight), and the whole buff on the last stack.
    for effect_id in &effects_builder.consumed_stacks {
        let effect_id = *effect_id;
        let remaining_duration = instance
            .queued_tasks
            .iter()
            .find(|task| {
                task.from_actor_id == from_actor_id
                    && matches!(task.data, QueuedTaskData::LoseStatusEffect { effect_id: id, .. } if id == effect_id)
            })
            .map(|task| {
                task.point
                    .saturating_duration_since(Instant::now())
                    .as_secs_f32()
            });

        let Some(actor) = instance.find_actor_mut(from_actor_id) else {
            continue;
        };
        let Some(status_effects) = actor.status_effects_mut() else {
            continue;
        };
        let Some(effect) = status_effects.get(effect_id) else {
            continue;
        };

        if effect.param > 1 {
            status_effects.set_param(effect_id, effect.param - 1);
            if let Some(remaining_duration) = remaining_duration {
                status_effects.set_duration(effect_id, remaining_duration);
            }
            process_effects_list(network.clone(), instance, from_actor_id);
        } else {
            instance.insert_task(
                from_id,
                from_actor_id,
                Duration::ZERO,
                QueuedTaskData::LoseStatusEffect {
                    effect_id,
                    effect_param: effect.param,
                    effect_source_actor_id: from_actor_id,
                },
            );
        }
    }

    apply_gauge_ops(
        &network,
        instance,
        from_actor_id,
        &effects_builder.gauge_ops,
    );
}

/// Changes a player's job gauge and shows it to them, or a party bot's own (its rotation reads it, `bot_rotation`.)
pub(crate) fn apply_gauge_ops(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    ops: &[crate::lua::GaugeOp],
) {
    if ops.is_empty() {
        return;
    }
    let level = instance
        .find_actor(actor_id)
        .map(|actor| actor.get_common_spawn().level)
        .unwrap_or(1);
    if let Some(bot) = instance.party_bots.get_mut(&actor_id) {
        for op in ops {
            bot.gauge.apply(*op, level);
        }
    }
    if let Some(NetworkedActor::Player {
        spawn, job_gauge, ..
    }) = instance.find_actor_mut(actor_id)
    {
        for op in ops {
            job_gauge.apply(*op, level);
        }

        let ipc = job_gauge.to_ipc(spawn.common.classjob_id);
        network.lock().send_to_by_actor_id(
            actor_id,
            FromServer::PacketSegment(ipc, actor_id),
            DestinationNetwork::ZoneClients,
        );
    }
}

/// Whether this task is the end of a cast bar (whose Casting condition comes off as it lands, `set_casting`): an
/// action's, an event item's, or a key item thrown on the ground (its first landing; the event it starts on what it
/// landed on comes after, with no bar.)
pub(crate) fn ends_a_cast(task: &QueuedTaskData) -> bool {
    matches!(
        task,
        QueuedTaskData::CastAction { .. }
            | QueuedTaskData::EventItemOnGround {
                landed_on: None,
                ..
            }
    )
}

/// The player's Casting condition, as retail kept it (Bob's Chronofoil capture 44df02fc, every cast in The Lominsan
/// Way): on right after their ActorCast, off as the cast lands (before its ActionEffect) or is cut short (before the
/// CancelCast). Kawari never set it; a player's client then never acted or moved again once the server cut one of
/// their casts short (paralysis: Bob's bundles 20261104-150457, -151537 and -153016, whatever else was sent.)
pub fn set_casting(network: &mut NetworkState, actor_id: ObjectId, on: bool) {
    network.send_to_by_actor_id(
        actor_id,
        FromServer::ToggleCondition(Condition::Casting, on),
        DestinationNetwork::ZoneClients,
    );
}

pub fn cancel_action(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    from_id: ClientId,
    actor_id: ObjectId,
    action_id: u32,
) {
    let msg = FromServer::ActorControlSelf(ActorControlCategory::CancelCast {
        unk1: 538,
        unk2: 1,
        action_id,
        unk3: 0,
    });

    let mut network = network.lock();
    set_casting(&mut network, actor_id, false);
    network.send_to(from_id, msg, DestinationNetwork::ZoneClients);

    // An interrupted NPC can move and act again straight away.
    if let Some(actor) = instance.find_actor_mut(actor_id)
        && let NetworkedActor::Npc { cast, .. } = actor
    {
        *cast = None;
    }
}

/// Interrupts what an actor is casting (Head Graze, Interject): its cast tasks only (its statuses still run out), and
/// everyone nearby sees the cast bar cancelled.
fn interrupt_cast(network: Arc<Mutex<NetworkState>>, instance: &mut Instance, actor_id: ObjectId) {
    cut_cast_short(network, instance, actor_id, CAST_INTERRUPTED);
}

/// CancelCast's first number when a cast is interrupted (538, as Kawari always sent it), and when the fight itself
/// stops one (537: the Porta Decumana's boss's 29435, 28510 and 28990, cut short 19.0, 17.9 and 21.9 s into their
/// casts in both of Connor's and Bob's runs, Chronofoil captures af05916c and 9ba7d981: ActorControl 15 `[537, 1,
/// action, 0]`.)
pub const CAST_INTERRUPTED: u32 = 538;
pub const CAST_STOPPED: u32 = 537;

/// Cuts what an actor is casting short: its cast tasks dropped (it never lands), and CancelCast with `message` to
/// everyone nearby. The actions it was casting.
pub fn cut_cast_short(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    message: u32,
) -> Vec<u32> {
    let cancelled = instance.cancel_actor_casts(actor_id);
    if let Some(NetworkedActor::Npc { cast, .. }) = instance.find_actor_mut(actor_id) {
        *cast = None;
    }
    let mut network = network.lock();
    if !cancelled.is_empty()
        && let Some(NetworkedActor::Player { .. }) = instance.find_actor(actor_id)
    {
        set_casting(&mut network, actor_id, false);
    }
    for action_id in &cancelled {
        network.send_ac_in_range_inclusive_instance(
            instance,
            actor_id,
            ActorControlCategory::CancelCast {
                unk1: message,
                unk2: 1,
                action_id: *action_id,
                unk3: 0,
            },
        );
    }
    cancelled
}

/// The IDs of an actor's statuses.
/// Status 418 (Transcendent), which retail gives a raised player for 5 s: no damage reaches them while it lasts, and
/// their first action ends it (Consolegameswiki, "Resurrect": "removed when the timer expires or if the player
/// executes any action"; not in Bob's captures: nobody was raised in them.) Given by `revive_in_place` and to raised
/// party bots, who stand still and do nothing while they have it (`party_bot`.)
pub const STATUS_RAISED: u16 = 418;
/// A raise's offer of a revive (Raise, Resurrection: `effects:offer_revive`), the one thing that lands on the dead.
const STATUS_REVIVE_OFFER: u16 = 148;

/// What an action does to someone already at 0 HP when it lands: nothing but a raise's offer
/// (`STATUS_REVIVE_OFFER`.)
pub(crate) fn keep_for_the_dead(effects: &mut Vec<TargetEffect>) {
    effects.retain(|effect| {
        matches!(
            effect.0,
            TargetEffectKind::GainEffect { effect_id, .. } if effect_id == STATUS_REVIVE_OFFER
        )
    });
}

/// Whether a hit can't hurt `actor` (its damage shown as Invincible, effect 7, and none taken): an NPC made
/// invulnerable, or anyone just raised (`STATUS_RAISED`.)
pub fn cannot_be_hurt(actor: &NetworkedActor) -> bool {
    matches!(
        actor,
        NetworkedActor::Npc {
            currently_invulnerable: true,
            ..
        }
    ) || status_ids(actor).contains(&STATUS_RAISED)
}

/// What an action shows on a target that can't be hurt, and whether statuses meant for it went: each hit is
/// "Invincible" (effect 7), and an attack's statuses don't land. Retail, every Chronofoil capture at hand (Bob's and
/// Connor's, 1,270 actions on an invulnerable target): the effects were 7 alone (600), 7 with the combo's 27 (660) or
/// 7 twice, never a status, for actions that otherwise give one every time: Aero (121: 73 times 7 and 27; 1,965 times
/// damage, status, 27 elsewhere), Aero II (132: 101), Thunder (144), Thunder II (148), the Stone Vigil's and Castrum
/// Centri's shielded enemies among them. Kawari turned only the damage into 7, so Thunder's damage over time went on
/// a Magitek Vanguard H-1 behind its field generator and wore it down (Bob's mark of 2026-11-15: 226 and 218 a tick
/// through the shield.) Statuses on the caster stay; a friend's status on one that can't be hurt (`attack` false: a
/// heal's or a buff's on someone just raised) lands as ever.
pub(crate) fn shown_to_the_invulnerable(
    effects: &[TargetEffect],
    attack: bool,
) -> (Vec<TargetEffect>, bool) {
    let mut statuses_gone = false;
    let shown = effects
        .iter()
        .filter_map(|effect| match effect.0 {
            TargetEffectKind::Damage { .. } => Some(TargetEffect(TargetEffectKind::Invincible {})),
            TargetEffectKind::GainEffect { .. } if attack => {
                statuses_gone = true;
                None
            }
            _ => Some(*effect),
        })
        .collect();
    (shown, statuses_gone)
}

/// An action with a cast bar pays its tolls (`pay_action_tolls`) as the bar starts, and not again as it lands: retail's
/// Causality took its 600 in the instant of the ActorCast, 69 of 69 times in Bob's three captures of The Striking Tree
/// (Hard) (a36714ff, 13db7328, c121cda7), also for the casts cancelled a moment later (his Stone casts stopped with
/// 538 had each cost 600 already); an instant action's came with its use. `bar`: whether this one has a bar.
pub fn toll_as_an_action_begins(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    action_id: u32,
    bar: bool,
) {
    instance.tolls_paid_at_cast.remove(&actor_id);
    if bar && !instance.action_tolls.is_empty() {
        pay_action_tolls(network, instance, actor_id);
        instance.tolls_paid_at_cast.insert(actor_id, action_id);
    }
}

/// The action takes effect: its tolls now, unless its bar's start paid them (`toll_as_an_action_begins`.)
pub fn toll_as_an_action_lands(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    action_id: u32,
) {
    if instance.tolls_paid_at_cast.remove(&actor_id) != Some(action_id) {
        pay_action_tolls(network, instance, actor_id);
    }
}

/// Acting costs the bearer of a status the director named (`Instance::action_tolls`, `director:action_toll`): that
/// much of its health with each action it uses, auto-attacks too, shown as retail showed The Striking Tree (Hard)'s
/// Causality (514): an ActorControl 1541 `[status, amount, 0xE0000000, 0xFFFFFFFF]` from the bearer in the action's
/// instant (69 of 69, Bob's Chronofoil capture a36714ff: 600 each.) A toll whose status has gone is over.
pub fn pay_action_tolls(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
) {
    if instance.action_tolls.is_empty() {
        return;
    }
    let statuses = instance
        .find_actor(actor_id)
        .map(status_ids)
        .unwrap_or_default();
    instance
        .action_tolls
        .retain(|(who, status), _| *who != actor_id || statuses.contains(status));
    let mut due: Vec<(u16, u32)> = instance
        .action_tolls
        .iter()
        .filter(|((who, _), _)| *who == actor_id)
        .map(|((_, status), amount)| (*status, *amount))
        .collect();
    due.sort_unstable();
    for (status, amount) in due {
        let Some(actor) = instance.find_actor_mut(actor_id) else {
            return;
        };
        let common_spawn = actor.get_common_spawn_mut();
        if common_spawn.health_points == 0 {
            return;
        }
        common_spawn.health_points = common_spawn.health_points.saturating_sub(amount);
        network.lock().send_ac_in_range_inclusive_instance(
            instance,
            actor_id,
            ActorControlCategory::DamageFlyingText {
                unk1: status as u32,
                amount,
                source_actor_id: ObjectId::default(),
                unk4: u32::MAX,
            },
        );
        crate::server::actor::update_actor_hp_mp(network.clone(), instance, actor_id);
    }
}

/// A hit of an action ends the statuses the director named for it on whom it landed (`Instance::hit_ends`,
/// `director:hit_ends`), as being hit ends Sleep: The Striking Tree (Hard)'s Terror (66), gone as Ramuh's 2274 or
/// his helpers' 2277 or 2278 landed on its bearer (seven of seven; Bob's Chronofoil capture a36714ff.)
pub(crate) fn end_statuses_a_hit_ends(instance: &mut Instance, target: ObjectId, action_id: u32) {
    let Some(statuses) = instance.hit_ends.get(&action_id).cloned() else {
        return;
    };
    for status in statuses {
        let Some((effect_id, effect_param, effect_source_actor_id)) = instance
            .find_actor(target)
            .and_then(|actor| actor.status_effects())
            .and_then(|statuses| statuses.get(status))
            .map(|found| (found.effect_id, found.param, found.source_actor_id))
        else {
            continue;
        };
        instance.insert_task(
            ClientId::default(),
            target,
            Duration::ZERO,
            QueuedTaskData::LoseStatusEffect {
                effect_id,
                effect_param,
                effect_source_actor_id,
            },
        );
    }
}

/// The statuses the hit that landed on `target` used up (`modifiers::SPENT_ON_A_HIT`), and what they give for it.
pub(crate) fn spend_on_a_hit(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    target: ObjectId,
) {
    for spent in modifiers::SPENT_ON_A_HIT {
        let Some(actor) = instance.find_actor(target) else {
            return;
        };
        if !status_ids(actor).contains(&spent.status) {
            continue;
        }
        let level = actor.get_common_spawn().level;
        let healing = match actor {
            NetworkedActor::Player { parameters, .. } | NetworkedActor::Npc { parameters, .. } => {
                spent
                    .leaves
                    .map(|(.., potency)| parameters.calc_heal_amount(potency))
            }
            _ => None,
        };
        effect::lose_effect_instance(network.clone(), instance, target, spent.status);
        if let Some((field, amount, from)) = spent.gauge
            && level >= from
        {
            apply_gauge_ops(
                network,
                instance,
                target,
                &[crate::lua::GaugeOp::Add(field, amount)],
            );
        }
        if let Some((status, strength, duration, _)) = spent.leaves {
            gain_effect_of_strength(
                network.clone(),
                ClientId::default(),
                instance,
                target,
                (status, strength),
                0,
                duration,
                target,
                true,
            );
            if let Some(amount) = healing {
                add_periodic_effect(
                    instance,
                    target,
                    target,
                    &PeriodicSpec {
                        effect_id: status,
                        kind: PeriodicKind::Heal,
                        amount: amount as u32,
                        on_self: true,
                    },
                );
            }
        }
    }
}

/// Acting ends a raised one's protection (`STATUS_RAISED`): it's taken off, shown to everyone near as any status
/// that ends.
pub fn ends_protection(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
) {
    if instance
        .find_actor(actor_id)
        .is_some_and(|actor| status_ids(actor).contains(&STATUS_RAISED))
    {
        effect::lose_effect_instance(network.clone(), instance, actor_id, STATUS_RAISED);
    }
}

/// Turns an attack back on whoever made it when its target has a status that does (`reflect.rs`): the reflection's
/// three effects go into the target's list after the hit (before the combo marker, as retail's), and the attacker
/// loses that much (its health is sent with the caster's below.)
pub(crate) fn reflect_attack(
    instance: &mut Instance,
    from_actor_id: ObjectId,
    target: ObjectId,
    action_id: u32,
    range: Option<i8>,
    effects: &mut Vec<TargetEffect>,
) {
    if from_actor_id == target || !plays_as_player(instance, from_actor_id) {
        return;
    }
    let Some(damage_type) = effects.iter().find_map(|effect| match effect.0 {
        TargetEffectKind::Damage {
            damage_type,
            amount,
            unk3,
            unk4,
            ..
        } if kawari::ipc::zone::damage_amount(amount, unk3, unk4) > 0 => Some(damage_type),
        _ => None,
    }) else {
        return;
    };
    let Some(caster) = instance.find_actor(from_actor_id) else {
        return;
    };
    let class_job = caster.get_common_spawn().classjob_id;
    // An auto-attack is from out of melee when it's a shot; anything else by its reach.
    let ranged = if AUTO_ATTACK_ACTIONS.contains(&action_id) {
        crate::server::reflect::shoots(class_job)
    } else {
        range.is_some_and(|range| range > crate::server::reflect::MELEE_RANGE)
    };
    let statuses = instance
        .find_actor(target)
        .map(status_ids)
        .unwrap_or_default();
    let Some((reflection, amount)) = crate::server::reflect::reflected(
        &statuses,
        crate::server::reflect::attack_kind(damage_type, ranged),
        crate::server::reflect::is_tank(class_job),
    ) else {
        return;
    };
    let at = effects
        .iter()
        .position(|effect| matches!(effect.0, TargetEffectKind::ExecuteCombo { .. }))
        .unwrap_or(effects.len());
    for (index, effect) in crate::server::reflect::effects(&reflection, amount)
        .into_iter()
        .enumerate()
    {
        effects.insert(at + index, effect);
    }
    if let Some(caster) = instance.find_actor_mut(from_actor_id) {
        let common_spawn = caster.get_common_spawn_mut();
        common_spawn.health_points = common_spawn.health_points.saturating_sub(amount);
    }
}

/// Two NPCs with one health between them (`Instance::shared_health`, `director:share_health`): Leviathan's head and
/// tail, whose health went down together whichever was hit (Bob's Chronofoil captures of 2026-12-09: in 15 s the head
/// lost 21,707 to 14,312 dealt to it and 6,174 to the tail, and the tail's showed the head's each time it was sent);
/// they fell in the same instant. What `actor` has now, its partner has too (sent to everyone, and its fall.)
pub fn share_health(network: Arc<Mutex<NetworkState>>, instance: &mut Instance, actor: ObjectId) {
    let partners: Vec<ObjectId> = instance
        .shared_health
        .iter()
        .filter_map(|(a, b)| {
            if *a == actor {
                Some(*b)
            } else if *b == actor {
                Some(*a)
            } else {
                None
            }
        })
        .collect();
    let Some(health) = instance
        .find_actor(actor)
        .map(|actor| actor.get_common_spawn().health_points)
    else {
        return;
    };
    for partner in partners {
        let changed = instance.find_actor_mut(partner).is_some_and(|other| {
            let common_spawn = other.get_common_spawn_mut();
            let changed = common_spawn.health_points != health;
            common_spawn.health_points = health.min(common_spawn.max_health_points);
            changed
        });
        if changed {
            crate::server::actor::update_actor_hp_mp(network.clone(), instance, partner);
        }
    }
}

fn status_ids(actor: &NetworkedActor) -> Vec<u16> {
    actor
        .status_effects()
        .map(|statuses| statuses.ids().collect())
        .unwrap_or_default()
}

/// Whether an action takes part in combos: spells and weaponskills (ActionCategory 2 and 3.)
fn is_combo_action(category: Option<ActionCategory>) -> bool {
    matches!(
        category,
        Some(ActionCategory::Spell | ActionCategory::Weaponskill)
    )
}

/// The combo step after a spell or weaponskill: one more when it continued the combo, else back to the start.
fn next_combo_sequence(in_combo: bool, sequence: u8) -> u8 {
    if in_combo {
        sequence.saturating_add(1)
    } else {
        0
    }
}

/// Tank stances (Iron Will, Defiance, Grit, Royal Guard): their wearer's damage makes ten times the enmity, as retail
/// (Bob's Chronofoil captures: fitted ×10.05-10.8 in 9 eight-player duties; no tank bonus without a stance.)
const TANK_STANCE_STATUSES: [u16; 4] = [79, 91, 743, 1833];
const TANK_STANCE_ENMITY_MULTIPLIER: u32 = 10;

/// `enmity_multiplier` for a hit on `target`: an off-tank bot's stance doesn't count on what another tank of its party
/// holds (`off_tank_on`.)
fn enmity_multiplier_on(instance: &Instance, actor_id: ObjectId, target: ObjectId) -> u32 {
    let multiplier = enmity_multiplier(instance, actor_id);
    if multiplier > 1 && off_tank_on(instance, actor_id, target) {
        1
    } else {
        multiplier
    }
}

/// Whether `tank` is a tank bot hitting an enemy another tank bot of its party holds (the top of its list): its stance is
/// as off for that enemy, as retail's off-tanks' were. Two tank bots in stance took Leviathan's head from each other
/// every 1.5 s (Bob's run of 2026-12-10); retail's off-tank was at 4 to 7 % of the top (Bob's captures of 2026-12-09.)
pub(crate) fn off_tank_on(instance: &Instance, tank: ObjectId, target: ObjectId) -> bool {
    use crate::server::party_bot::BotRole;
    let Some(bot) = instance.party_bots.get(&tank) else {
        return false;
    };
    if bot.role != BotRole::Tank {
        return false;
    }
    let Some(NetworkedActor::Npc { enmity, .. }) = instance.find_actor(target) else {
        return false;
    };
    let Some((holder, _)) = enmity.iter().max_by_key(|(_, amount)| **amount) else {
        return false;
    };
    *holder != tank
        && instance
            .party_bots
            .get(holder)
            .is_some_and(|other| other.role == BotRole::Tank && other.leader == bot.leader)
}

/// What an actor's damage is multiplied by for enmity (`TANK_STANCE_STATUSES`.)
fn enmity_multiplier(instance: &Instance, actor_id: ObjectId) -> u32 {
    let in_stance = instance
        .find_actor(actor_id)
        .and_then(|actor| actor.status_effects())
        .is_some_and(|effects| {
            TANK_STANCE_STATUSES
                .iter()
                .any(|status| effects.get(*status).is_some())
        });
    if in_stance {
        TANK_STANCE_ENMITY_MULTIPLIER
    } else {
        1
    }
}

/// Healing makes enmity on every enemy that has the healer on its list: half of what was actually restored (overheal
/// doesn't count), shared between them (retail: 0.43-0.57 in the one clean case in Bob's captures.)
pub fn add_healing_enmity(instance: &mut Instance, healer: ObjectId, effective: u32) {
    if effective == 0 {
        return;
    }
    let enemies: Vec<ObjectId> = instance
        .actors
        .iter()
        .filter(|(_, actor)| {
            matches!(actor, NetworkedActor::Npc { enmity, .. } if enmity.contains_key(&healer))
        })
        .map(|(id, _)| *id)
        .collect();
    if enemies.is_empty() {
        return;
    }
    let share = effective / 2 / enemies.len() as u32;
    for enemy in enemies {
        if let Some(actor) = instance.find_actor_mut(enemy) {
            actor.add_enmity(healer, share);
        }
    }
}

/// When a director hears of an action that landed, and those it makes walk begin to: 0.5 s after its effect, the time
/// the duties' scripts were set by. (Its results have a time of their own, `landings.rs`.)
const EFFECT_RESULT_AFTER: Duration = Duration::from_millis(500);

/// LogMessage 579, "Cannot execute at this time."
const LOG_CANNOT_EXECUTE: u32 = 579;
/// LogMessage 563, "Invalid target."
const LOG_INVALID_TARGET: u32 = 563;

/// Why the server refuses a player's action, as the LogMessage retail answers with (ActorControlSelf 700,
/// `ActionRejected`), if it does. Only what retail was seen refusing (Bob's Chronofoil captures, 2026-06 to 2026-10,
/// 42 sessions): a caster who has died (579, the one such case), and a target that has died (563: in 8 of 9 the
/// target was killed 0-0.2 s before the request arrived, the 9th had gone) for an action that can't be used on the
/// dead. Retail never
/// refused for range, facing or line of sight in those captures (the client checks them, ActionManager
/// .GetActionInRangeOrLoS, see the fork's combat page), so neither does Kawari.
fn rejection(
    instance: &Instance,
    caster_id: ObjectId,
    caster: &NetworkedActor,
    request: &ActionRequest,
    can_target_dead: bool,
) -> Option<u32> {
    let target_id = request.target.object_id;
    // Only a character the server knows: layout objects and NPCs the client places itself aren't in the instance,
    // and objects have no health.
    let target_hp = if target_id.is_valid() && target_id != caster_id {
        match instance.find_actor(target_id) {
            Some(target @ (NetworkedActor::Player { .. } | NetworkedActor::Npc { .. })) => {
                Some(target.get_common_spawn().health_points)
            }
            _ => None,
        }
    } else {
        None
    };
    // One above a FATE's level who hasn't synced has no part in it (`fate::beyond`): nothing of theirs lands on its
    // enemies. Retail's client doesn't ask (none of Bob's captures has such a request), so which LogMessage its
    // server would answer with isn't known; the general one is sent.
    if matches!(caster, NetworkedActor::Player { .. })
        && let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor(target_id)
        && crate::server::fate::beyond_fate(
            &instance.fates,
            spawn.common.fate_id as u32,
            caster.get_common_spawn().level,
        )
    {
        return Some(LOG_CANNOT_EXECUTE);
    }
    rejection_log_message(
        caster.get_common_spawn().health_points,
        target_hp,
        can_target_dead,
    )
}

/// `rejection` without the instance: the caster's health, the target's (`None`: no target, the caster itself, or not a
/// character), and whether the action may be used on the dead.
fn rejection_log_message(
    caster_hp: u32,
    target_hp: Option<u32>,
    can_target_dead: bool,
) -> Option<u32> {
    if caster_hp == 0 {
        Some(LOG_CANNOT_EXECUTE)
    } else if target_hp == Some(0) && !can_target_dead {
        Some(LOG_INVALID_TARGET)
    } else {
        None
    }
}

/// Teleport and Return (General Action rows 5 and 6.)
const TELEPORT_ACTION: u32 = 5;
const RETURN_ACTION: u32 = 6;
/// Auto-attack (Action rows 7 and 8.)
const AUTO_ATTACK_ACTIONS: [u32; 2] = [7, 8];
/// How far a player's auto-attack reaches past their own hitbox and the target's (retail, Bob's Chronofoil captures of
/// 2026-10-18: a Gladiator's 597 auto-attacks all came within 3.6 yalms of the target's hitbox, on the ground; in 17 s
/// spent 3.6 to 4.7 yalms off, none came, and they started again 0.1 s after he stepped back in.)
const AUTO_ATTACK_RANGE: f32 = 3.0;
/// Archers, Bards, Machinists and Dancers shoot from 25 yalms (Sapphire's; not seen in Bob's captures.)
const RANGED_AUTO_ATTACK_RANGE: f32 = 25.0;
const RANGED_AUTO_ATTACK_CLASSES: [u8; 4] = [5, 23, 31, 38];
/// The hitbox assumed for an NPC whose timeline doesn't record one: with the player's 3.5 yalms that's 5, NPCs' own
/// default reach (`attack_range`.)
const UNKNOWN_HITBOX_RADIUS: f32 = 1.5;

/// Who a player's next auto-attack hits, if anyone. As on retail (Bob's Chronofoil captures: 663 auto-attacks, every
/// one on the player's current target, also after switching targets without turning auto-attack off and on), it's
/// their current target, not the one they turned it on with, and only an enemy (or their duel opponent) that's alive
/// and in reach; and none while they're casting (2 of 663 during a cast). Auto-attack stays on meanwhile.
pub fn auto_attack_target(
    instance: &Instance,
    player_id: ObjectId,
    players_enemies: &[bool],
) -> Option<ObjectId> {
    let Some(NetworkedActor::Player {
        spawn,
        dueling_opponent_id,
        ..
    }) = instance.find_actor(player_id)
    else {
        return None;
    };
    let target_id = spawn.common.target_id.object_id;
    if target_id == player_id || !target_id.is_valid() || spawn.common.health_points == 0 {
        return None;
    }
    let target = instance.find_actor(target_id)?;
    let target_hitbox = match target {
        NetworkedActor::Npc {
            spawn: npc,
            timeline,
            ..
        } if npc
            .character_data_flags
            .contains(CharacterDataFlag::HOSTILE)
            && at_war(players_enemies, target) =>
        {
            if timeline.hitbox_radius > 0.0 {
                timeline.hitbox_radius
            } else {
                UNKNOWN_HITBOX_RADIUS
            }
        }
        NetworkedActor::Player { .. } if target_id == *dueling_opponent_id => PLAYER_HITBOX_RADIUS,
        _ => return None,
    };
    if target.get_common_spawn().health_points == 0 {
        return None;
    }

    let casting = instance.queued_tasks.iter().any(|task| {
        task.from_actor_id == player_id
            && matches!(
                task.data,
                QueuedTaskData::CastAction {
                    interruptible: true,
                    ..
                }
            )
    });
    if casting {
        return None;
    }

    in_auto_attack_reach(
        spawn.common.classjob_id,
        spawn.common.position.0,
        target.position().0,
        target_hitbox,
    )
    .then_some(target_id)
}

/// Whether a player of this class at `from` reaches a target at `to` (with a hitbox of `target_hitbox`) with an
/// auto-attack. Distances are on the ground, as measured.
fn in_auto_attack_reach(class_job: u8, from: Vec3A, to: Vec3A, target_hitbox: f32) -> bool {
    let range = if RANGED_AUTO_ATTACK_CLASSES.contains(&class_job) {
        RANGED_AUTO_ATTACK_RANGE
    } else {
        AUTO_ATTACK_RANGE
    };
    let distance = Vec2::new(from.x - to.x, from.z - to.z).length();
    distance <= range + PLAYER_HITBOX_RADIUS + target_hitbox
}

/// The damage type a player's auto-attack shows: their weapon's (retail: Gladiators slashing, Conjurers and White Mages
/// blunt, Bob's Chronofoil captures; the other classes by their weapons.) Kawari's script sent "Physical" (7).
fn auto_attack_damage_type(class_job: u8) -> Option<DamageType> {
    match class_job {
        1 | 3 | 19 | 21 | 29 | 30 | 32 | 34 | 37 | 39 | 41 | 43 => Some(DamageType::Slashing),
        4 | 5 | 22 | 23 | 31 | 35 => Some(DamageType::Piercing),
        2 | 6 | 7 | 20 | 24 | 25 | 26 | 27 | 28 | 33 | 36 | 40 | 42 => Some(DamageType::Blunt),
        _ => None,
    }
}
/// The animation lock retail sends after a spell that had a cast, and after an auto-attack (Bob's Chronofoil captures:
/// Stone, Cure, Holy, Raise... all 0.1).
const ANIMATION_LOCK_AFTER_CAST: f32 = 0.1;
/// After Teleport and Return (2.1 on retail.)
const ANIMATION_LOCK_TELEPORT: f32 = 2.1;

/// The animation lock (ActionEffect's) for an action: 0.6 for instant ones, as retail sends.
/// A hit a guard took whole (`guards_against`): retail's `06 00 00 9C 00 00 00 00` where the damage would be (a
/// Summoner's 25811 on Cape Westwind's boss from straight in front, 0.9 s into his statuses 680 and 2195; Bob's
/// Chronofoil capture 9ba7d981, visit 0.6.)
pub(crate) const BLOCKED_FOR_NOTHING: TargetEffectKind = TargetEffectKind::Block {
    unk: [0, 0, 0x9C, 0, 0],
    amount: 0,
};

/// Whether `target` has its guard up (`director:guard_front`) towards `from`: `from` stands within the guard's reach
/// to either side of the way `target` faces. Retail's boss at Cape Westwind, his shield up for 7.76 s after his 28866:
/// the one hit from in front (0° off his facing) was blocked for nothing and answered; the nineteen from 46° to 68°
/// off landed as ever (four runs, Bob's and Connor's Chronofoil captures of 2026-11-16 and 2026-11-17.)
pub(crate) fn guards_against(instance: &Instance, target: ObjectId, from: ObjectId) -> bool {
    let Some(reach) = instance.front_guards.get(&target) else {
        return false;
    };
    let (Some(target), Some(from)) = (instance.find_actor(target), instance.find_actor(from))
    else {
        return false;
    };
    let (at, facing) = (target.position().0, target.get_common_spawn().rotation);
    let other = from.position().0;
    let bearing = (other.x - at.x).atan2(other.z - at.z);
    let off = (bearing - facing + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    off.abs() <= *reach
}

/// A hit that was blocked, as retail shows it: `06`, its damage's kind and what got through (`TargetEffectKind::Block`; what
/// retail's third byte was isn't known, and is left out.)
fn shown_blocked(effects: &mut [TargetEffect]) {
    for effect in effects {
        if let TargetEffectKind::Damage {
            amount,
            damage_type,
            damage_element,
            ..
        } = effect.0
        {
            *effect = TargetEffect(TargetEffectKind::Block {
                unk: [0, (damage_element as u8) << 4 | damage_type as u8, 0, 0, 0],
                amount,
            });
        }
    }
}

/// What an action shows on a target whose guard took it (`guards_against`): its damage blocked for nothing, none of
/// its statuses (retail's showed the block and the combo's 27, nothing else.)
pub(crate) fn shown_to_a_guard(effects: &[TargetEffect]) -> Vec<TargetEffect> {
    effects
        .iter()
        .filter_map(|effect| match effect.0 {
            TargetEffectKind::Damage { .. } => Some(TargetEffect(BLOCKED_FOR_NOTHING)),
            TargetEffectKind::GainEffect { .. } => None,
            _ => Some(*effect),
        })
        .collect()
}

/// The least lock an NPC stands through (`stand_through_lock`): a player's 0.6 and an auto-attack's 0.1 hold no one.
const STANDS_THROUGH_LOCK: f32 = 1.0;

/// An NPC whose own cast on itself just landed (an area round it or before it) stays where it stands for the action's
/// animation lock (the timeline's `animation_locks`, retail's own), as retail's does: Cape Westwind's boss never
/// moved sooner after one than its lock (four runs, Bob's and Connor's Chronofoil captures of 2026-11-16 and
/// 2026-11-17: 2.2 s at the least after 28868, 28871 and 28877, whose lock is 2.1; 3.2 s after 28870 and 28876, 3.1;
/// 5.2 s after 28878, 5.1), though it auto-attacked inside the longer ones. Kawari's walked off as the action landed,
/// the animation the lock is for cut short (Bob, 2026-11-18: "the timing of the AOE damage isn't exactly right".)
/// Not after an action without a cast or one cast on someone else: the four who come for him moved within half a
/// second of their 28884 to 28886 (lock 2.6, no cast), and he himself 0.6 s after his 28875 on the player (2.1).
/// A director's longer hold is kept.
pub(crate) fn stand_through_lock(instance: &mut Instance, id: ObjectId, lock: f32, now: Instant) {
    if lock < STANDS_THROUGH_LOCK {
        return;
    }
    let until = now + Duration::from_secs_f32(lock);
    let held = instance.rooted_npcs.entry(id).or_insert(until);
    if *held < until {
        *held = until;
    }
}

/// Whether an action's landing names its target as where its animation plays: not one aimed at no one, nor an NPC's
/// that retail cast at no one (`npc_behavior::retail_cast_aim`.)
pub(crate) fn aimed_at_someone(
    target: ObjectId,
    from_npc: bool,
    action_id: u32,
    cast_type: Option<u8>,
) -> bool {
    target.is_valid()
        && target != ObjectId(0xE000_0000)
        && !(from_npc
            && crate::server::npc_behavior::retail_cast_aim(action_id, cast_type)
                == crate::server::npc_behavior::CastAim::Ground)
}

/// Whom an action's animation plays on (its ActionEffect's or AoeEffect's first field): an NPC's that retail aimed at
/// the NPC itself (`npc_behavior::retail_cast_aim`: `CastAim::Caster`) on the NPC, whomever it struck, else its
/// target. Retail's wavespine Sahagin's 1863 (a cone) played on itself 48 times of 48 as it hit the party, Leviathan's
/// 1855, 1858, 1860, 1867 and 1876 every time (Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2); Kawari's
/// played them on the player they were aimed at.
pub(crate) fn animation_shown_on(
    target: ObjectTypeId,
    caster: ObjectId,
    from_npc: bool,
    action_id: u32,
    cast_type: Option<u8>,
) -> ObjectTypeId {
    if from_npc
        && crate::server::npc_behavior::retail_cast_aim(action_id, cast_type)
            == crate::server::npc_behavior::CastAim::Caster
    {
        return ObjectTypeId {
            object_id: caster,
            object_type: target.object_type,
        };
    }
    target
}

/// Whether an NPC's action shows no one at all when it lands (an AoeEffect8 with no targets, its animation at no one):
/// one that isn't an area, that retail aimed at no one (`aimed_at_someone`), given the NPC itself for a target by its
/// timeline (`"target": "nobody"`) and doing nothing to it. A leap: Cape Westwind's boss's 28872.
pub(crate) fn lands_on_no_one(
    from_npc: bool,
    aimed_at_someone: bool,
    area_action: bool,
    on_itself: bool,
    does_nothing: bool,
) -> bool {
    from_npc && !aimed_at_someone && !area_action && on_itself && does_nothing
}

fn animation_lock(action_type: ActionType, action_id: u32, has_cast_time: bool) -> f32 {
    // Mounting locks for 0.1 s on retail (Bob's Chronofoil captures.)
    if action_type == ActionType::Mount {
        return ANIMATION_LOCK_AFTER_CAST;
    }
    if action_type != ActionType::Action {
        return ANIMATION_LOCK_TIME;
    }
    // Actions retail gives their own lock (every use the same; Bob's Chronofoil captures.)
    if let Some((_, lock)) = SPECIAL_ANIMATION_LOCKS
        .iter()
        .find(|(id, _)| *id == action_id)
    {
        return *lock;
    }
    if action_id == TELEPORT_ACTION || action_id == RETURN_ACTION {
        ANIMATION_LOCK_TELEPORT
    } else if has_cast_time || AUTO_ATTACK_ACTIONS.contains(&action_id) {
        ANIMATION_LOCK_AFTER_CAST
    } else {
        ANIMATION_LOCK_TIME
    }
}

/// Actions whose animation lock isn't the usual 0.6 s on retail, and theirs.
const SPECIAL_ANIMATION_LOCKS: [(u32, f32); 30] = [
    // Sleigh Bells Ring's bell (nine uses, Bob's captures 0b3334f2 and 1e72789c.)
    (48515, 2.6),
    // The Beastmaster's combos, which come by themselves (`instinct.rs`; none is in a capture.)
    (44910, 0.0),
    (44911, 0.0),
    (44912, 0.0),
    (44913, 0.0),
    (44914, 0.0),
    (44915, 0.0),
    (44916, 0.0),
    // The Praetorium's armour's Magitek Cannon and Photon Stream: 2.1 every use (52 and 26, Bob's capture 35e30205.)
    (1128, 2.1),
    (1129, 2.1),
    (2259, 0.35),
    (2261, 0.35),
    (18805, 0.35),
    (18806, 0.35),
    (18807, 0.35),
    (92, 0.8),
    (94, 0.8),
    (96, 0.8),
    (2262, 0.8),
    (7515, 0.8),
    (16478, 0.8),
    (24401, 0.8),
    (24402, 0.8),
    (34684, 0.8),
    (16147, 0.5),
    (16146, 0.7),
    (37008, 0.7),
    (16150, 0.77),
    (16480, 1.5),
    (18780, 1.5),
];

/// Handles normal actions, powered by Lua.
pub fn execute_normal_action(
    lua: Arc<Mutex<KawariLua>>,
    request: &ActionRequest,
    lua_player: &mut LuaPlayer,
    in_combo: bool,
) -> Option<EffectsBuilder> {
    let mut effects_builder = None;
    let lua = lua.lock();
    let state = lua.0.app_data_ref::<KawariLuaState>().unwrap();

    let key = request.action_id;
    if let Some(action_script) = state.action_scripts.get(&key) {
        lua.0
            .scope(|scope| {
                let connection_data = scope.create_userdata_ref_mut(lua_player).unwrap();

                lua.0
                    .load(
                        std::fs::read(action_script).expect("Failed to locate scripts directory!"),
                    )
                    .set_name("@".to_string() + action_script)
                    .exec()
                    .unwrap();

                let func: Function = lua.0.globals().get("doAction").unwrap();

                // The action's ID too, for scripts registered for several (resources/scripts/gathering/.) A script's
                // error is logged and the action does nothing, where it stopped the whole tick (the Porta Decumana's
                // first boss's 28993 to 28995, 2026-11-28: every tick they came in was dropped, and what else it
                // was doing with it.)
                match func.call::<EffectsBuilder>((connection_data, in_combo, request.action_id)) {
                    Ok(effects) => effects_builder = Some(effects),
                    Err(error) => {
                        tracing::error!(
                            "Action {}'s script {action_script}: {error}",
                            request.action_id
                        )
                    }
                }

                Ok(())
            })
            .unwrap();
    } else {
        tracing::warn!("Action {key} isn't scripted yet!");
        // Still answer, with no effects: without an ActionEffect the client waits for one (its hotbar and animation
        // lock hang until they time out.)
        effects_builder = Some(EffectsBuilder::default());
    }

    effects_builder
}

/// Handles item actions, powered by Lua.
pub fn execute_item_action(
    game_data: Arc<Mutex<GameData>>,
    lua: Arc<Mutex<KawariLua>>,
    request: &ActionRequest,
    lua_player: &mut LuaPlayer,
) -> Option<EffectsBuilder> {
    let lua = lua.lock();

    let (key, hq) = item_and_hq(request.action_id);
    let (action_type, action_data, additional_data);
    let is_misc;
    {
        let mut game_data = game_data.lock();
        (action_type, action_data, additional_data) = game_data
            .lookup_item_action_data(key, hq)
            .unwrap_or_default();
        is_misc = game_data.item_is_misc(key);
    }

    let mut effects_builder = None;
    lua.0
        .scope(|scope| {
            let connection_data = scope.create_userdata_ref_mut(lua_player).unwrap();

            let func: Function = lua.0.globals().get("dispatchItem").unwrap();

            match func.call::<(String, u32)>((
                &connection_data,
                key,
                action_type,
                action_data,
                additional_data,
                is_misc,
                hq,
            )) {
                Ok((action_script, arg)) => {
                    lua.0
                        .load(
                            std::fs::read(
                                get_config().filesystem.locate_script_file(&action_script),
                            )
                            .expect("Failed to locate scripts directory!"),
                        )
                        .set_name("@".to_string() + &action_script)
                        .exec()
                        .unwrap();

                    let func: Function = lua.0.globals().get("doAction").unwrap();

                    effects_builder =
                        Some(func.call::<EffectsBuilder>((connection_data, arg)).unwrap());
                }
                Err(err) => {
                    tracing::error!("Error while calling dispatchItem: {:?}", err);
                }
            }

            Ok(())
        })
        .unwrap();

    effects_builder
}

/// An item as the client asks to use it: its ID, and whether it's the HQ copy, which retail's client sends as the ID
/// plus 1,000,000 (Bob's Chronofoil captures: 1006141, 1027878.) Until 2026-11-12 Kawari looked the HQ ID up as it was,
/// found no item, and ignored the request.
pub fn item_and_hq(action_id: u32) -> (u32, bool) {
    if action_id >= HQ_ITEM_OFFSET {
        (action_id - HQ_ITEM_OFFSET, true)
    } else {
        (action_id, false)
    }
}
const HQ_ITEM_OFFSET: u32 = 1_000_000;

/// Where an item was used from, by the request's last number: the bag's page in its low half, the slot in its high
/// (retail's Cordial from page 1, slot 16: `01 00 10 00`; the slot emptied next was that one.)
fn item_place(arg: u32) -> (u16, u16) {
    (arg as u16, (arg >> 16) as u16)
}

/// Handles mount-related actions.
pub fn execute_mount_action(
    network: Arc<Mutex<NetworkState>>,
    from_actor_id: ObjectId,
    request: &ActionRequest,
    actor: &NetworkedActor,
    instance: &Instance,
) -> Option<EffectsBuilder> {
    let mut network = network.lock();

    let common_spawn = actor.get_common_spawn();

    let mut effects = [TargetEffect::default(); 8];
    effects[0] = TargetEffect(TargetEffectKind::Mount {
        unk1: 1,
        unk2: 0,
        id: request.action_id as u16,
    });

    let ipc = ActionEffect {
        animation_target_id: request.target,
        targets: vec![request.target],
        action_id: request.action_id,
        animation_lock: ANIMATION_LOCK_AFTER_CAST, // retail's 0.1 (Bob's Chronofoil captures)
        rotation: common_spawn.rotation,
        spell_id: request.action_id as u16,
        source_sequence: request.sequence,
        effects,
        action_type: request.action_type,
        global_sequence: network.global_action_sequence,
        ..Default::default()
    }
    .package()
    .unwrap();
    network.global_action_sequence += 1;

    network.send_in_range_inclusive_instance(
        from_actor_id,
        instance,
        FromServer::PacketSegment(ipc, from_actor_id),
        DestinationNetwork::ZoneClients,
    );

    // The Mount packet itself follows MOUNT_ARRIVES_AFTER later (`execute_action` queues it.)
    None
}

/// The Mount action every mount casts (Action 4.)
pub const MOUNT_ACTION: u32 = 4;

/// How long after the mount action's effect the mount appears (its Mount packet): retail's 0.55-0.58 s in all six
/// mountings of Bob's Chronofoil captures (63fcdf06 and cc26e0ea: the ActionEffect at the bar's end, then the Mount.)
const MOUNT_ARRIVES_AFTER: Duration = Duration::from_millis(570);

/// The Mount packet: retail's for the Company Chocobo has 1, its colour, then its barding's three models (u16 model,
/// u16 variant); other mounts 1 and zeros.
pub fn mount_segment(mount: u32, barding: Option<[u8; 14]>) -> ServerZoneIpcSegment {
    ServerZoneIpcSegment::new(ServerZoneIpcData::Mount {
        id: mount as u16,
        unk1: barding.unwrap_or([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
    })
}

/// The action every fashion accessory's use is (Action 20061.)
const ORNAMENT_ACTION: u16 = 20061;

/// How long after its action's effect a fashion accessory comes out: retail's 0.62 to 0.66 s, eight of eight.
const ORNAMENT_ARRIVES_AFTER: Duration = Duration::from_millis(620);

/// The two effects of retail's (Bob's Chronofoil captures, all eight: `3D 00 00 00 00 00 00 00` and
/// `1B 00 00 00 00 80 5D 4E`.)
fn ornament_effects() -> [TargetEffect; 8] {
    let mut effects = [TargetEffect::default(); 8];
    effects[0] = TargetEffect(TargetEffectKind::SummonCompanion {
        param0: 0,
        param1: 0,
        param2: 0,
        param3: 0,
        param4: 0,
        value: 0,
    });
    effects[1] = TargetEffect(TargetEffectKind::ExecuteCombo {
        sequence: 0,
        unk2: 0,
        unk3: 0,
        unk4: 0,
        unk5: 0x80,
        action_id: ORNAMENT_ACTION,
    });
    effects
}

/// Handles ornament-related actions.
pub fn execute_ornament_action(
    network: Arc<Mutex<NetworkState>>,
    from_actor_id: ObjectId,
    request: &ActionRequest,
    actor: &NetworkedActor,
    instance: &Instance,
) -> Option<EffectsBuilder> {
    let mut network = network.lock();

    let common_spawn = actor.get_common_spawn();

    let ipc = ActionEffect {
        animation_target_id: request.target,
        targets: vec![request.target],
        action_id: request.action_id,
        animation_lock: ANIMATION_LOCK_AFTER_CAST, // retail's 0.1
        rotation: common_spawn.rotation,
        spell_id: ORNAMENT_ACTION,
        source_sequence: request.sequence,
        effects: ornament_effects(),
        action_type: request.action_type,
        global_sequence: network.global_action_sequence,
        ..Default::default()
    }
    .package()
    .unwrap();
    network.global_action_sequence += 1;

    network.send_in_range_inclusive_instance(
        from_actor_id,
        instance,
        FromServer::PacketSegment(ipc, from_actor_id),
        DestinationNetwork::ZoneClients,
    );

    // The accessory itself follows ORNAMENT_ARRIVES_AFTER later (`execute_action` queues it.)
    None
}

/// The accessory out: UsingFashionAccessory, then ActorControl 940 with its Ornament row, to its bearer and those around.
pub fn ornament_arrives(
    network: &mut NetworkState,
    instance: &mut Instance,
    player: ObjectId,
    id: u32,
) {
    let Some(actor) = instance.find_actor_mut(player) else {
        return;
    };
    // (New players see it.)
    actor.get_common_spawn_mut().ornament_id = id as u16;
    network.send_to_by_actor_id(
        player,
        FromServer::OrnamentOut(id as u16),
        DestinationNetwork::ZoneClients,
    );
    network.send_in_range_inclusive_instance(
        player,
        instance,
        FromServer::ActorControl(player, ActorControlCategory::SetOrnament { id, by: 0 }),
        DestinationNetwork::ZoneClients,
    );
}

/// Where the living battle NPCs that shelter from an area attack stand (`action_sheltered_by`), by actor ID.
pub(crate) fn shelters_of(
    instance: &Instance,
    shelter: Option<crate::gamedata::Shelter>,
) -> Vec<(ObjectId, Vec3A)> {
    let Some(shelter) = shelter else {
        return Vec::new();
    };
    instance
        .actors
        .iter()
        .filter_map(|(id, actor)| match actor {
            NetworkedActor::Npc { spawn, .. }
                if spawn.common.base_id == shelter.base
                    && spawn.common.health_points > 0
                    && !instance.no_shelter.contains(id) =>
            {
                Some((*id, spawn.common.position.0))
            }
            _ => None,
        })
        .collect()
}

/// Whether someone at `victim` is behind one of `shelters` from an attack coming from `caster`: a shelter (not the
/// victim itself) between the two on the ground, within `radius` of the line from the caster to them. The Howling Eye's
/// monoliths take Mistral Shriek for whoever hides behind them, and are hit themselves (Bob's Chronofoil captures of
/// 2026-11-08: Duty Support's members 0.5 yalms off the line through one, unhurt.)
fn is_sheltered(
    shelters: &[(ObjectId, Vec3A)],
    radius: f32,
    victim_id: ObjectId,
    caster: Vec3A,
    victim: Vec3A,
) -> bool {
    shelters
        .iter()
        .any(|(id, at)| *id != victim_id && behind_shelter(*at, radius, caster, victim))
}

/// Whether `victim` is behind a shelter at `at` from `caster` (`is_sheltered`.)
pub(crate) fn behind_shelter(at: Vec3A, radius: f32, caster: Vec3A, victim: Vec3A) -> bool {
    let to_victim = Vec2::new(victim.x - caster.x, victim.z - caster.z);
    let length = to_victim.length();
    if length < f32::EPSILON {
        return false;
    }
    let along = to_victim / length;
    let to_shelter = Vec2::new(at.x - caster.x, at.z - caster.z);
    let ahead = to_shelter.dot(along);
    let off_line = (to_shelter - along * ahead).length();
    ahead > 0.0 && ahead < length && off_line <= radius
}

/// A heal for whoever the action lands on (not a drain's, which heals its user.)
fn is_heal_on_target(effect: &TargetEffect) -> bool {
    matches!(effect.0, TargetEffectKind::Heal { unk1, .. } if unk1[4] & EFFECT_ON_SOURCE == 0)
}

/// An effect that makes an action hostile, and so spread over its area: damage, a throw, or a status put on someone of
/// the other side (`on_the_other_side`: a debuff, the Akoman's paralysing gaze, 513, which does no damage and caught
/// Sylphie and the player alike, Bob's Chronofoil capture df6f5af9). A status on one's own side is a buff (Like Mother,
/// Like Daughter's 1683s and 1687 cast 416 on themselves, its sprite 313), and a heal isn't hostile either: taken for
/// attacks (`801f36f`), buffs with an area went to the caster's enemies instead of it.
///
/// Of an area cast on oneself no one is named, so what the status is tells (`gamedata::is_harmful_status`, the Status
/// sheet's StatusCategory): a harmful one is for those around, as Shiva's 2466 froze all eight with 487 and not her
/// (three of three, Bob's Chronofoil captures d47efb6a, 0053823a and 6064cd09); Kawari's froze her alone, and what
/// shows her again (timeline 141) didn't play on her frozen (his marks of 2026-12-25: "we was not given the deep freeze
/// effect", "she's gone vanished entirely".) Kind 61 (`effects:item_work()`), which only shows, is for those in the area too (her
/// helper's 3094 on all eight, Leviathan's 1869 on two); on oneself without an area it isn't asked about.
fn is_hostile_effect(effect: &TargetEffect, on_the_other_side: bool) -> bool {
    match effect.0 {
        TargetEffectKind::Damage { .. } => true,
        // A throw with no damage is an attack all the same: The Whorleater (Hard)'s barge knocks all eight along
        // it with 1938 or 1937, a Knockback and nothing else (103 hits of 104 in Bob's three captures of
        // 2026-12-09); Kawari's knocker threw itself and no one else (Bob's mark of 2026-12-12: "the action effect
        // to slam on the barge doesn't move anyone like it does in retail".)
        TargetEffectKind::Knockback { .. } => true,
        TargetEffectKind::RushToTarget { .. } => true,
        TargetEffectKind::GainEffect { .. } => on_the_other_side,
        _ => false,
    }
}

/// Whether an area cast on oneself is for those around the caster (`is_hostile_effect`); `harmful` tells of a status.
fn is_for_those_around(effect: &TargetEffect, harmful: impl Fn(u16) -> bool) -> bool {
    match effect.0 {
        TargetEffectKind::GainEffect { effect_id, .. } => harmful(effect_id),
        TargetEffectKind::Unknown { magic: 61, .. } => true,
        _ => is_hostile_effect(effect, false),
    }
}

/// The Monk's Deep Meditation: from 38 a critical weaponskill opens a chakra, 80 % of the time; always from 74.
const DEEP_MEDITATION_LEVEL: u8 = 38;
const DEEP_MEDITATION_II_LEVEL: u8 = 74;

/// A player's (or party bot's) Defense, Magic Defense and level divisor, for `modifiers::defence_multiplier`; `None` for
/// an NPC without a player's stats.
fn defences_of(actor: &NetworkedActor) -> Option<modifiers::Defences> {
    let parameters = match actor {
        NetworkedActor::Player { parameters, .. } | NetworkedActor::Npc { parameters, .. } => {
            parameters
        }
        _ => return None,
    };
    parameters.retail_formula.then_some(modifiers::Defences {
        defense: parameters.defense,
        magic_defense: parameters.magic_defense,
        level_div: parameters.level_div,
        tenacity_over: parameters
            .tenacity
            .saturating_sub(parameters.base_speed.max(0) as u32),
    })
}

/// Whether `actor` uses its actions as a player does: a player, or a party bot (not a Duty Support member, whose kit
/// is retail's members', `party_npc.rs`): the scripts' player branch and players' area actions.
/// Whether `actor`'s action closes its targets' effects with its own number (see where it's used): an NPC that isn't
/// one of the party's (a bot, a Duty Support member), a pet or a chocobo.
pub(crate) fn closes_with_its_number(
    instance: &Instance,
    actor: ObjectId,
    request: &ActionRequest,
) -> bool {
    request.action_type == ActionType::Action
        && !instance.party_bots.contains_key(&actor)
        && matches!(
            instance.find_actor(actor),
            Some(NetworkedActor::Npc { spawn, .. })
                if !matches!(
                    spawn.common.object_kind,
                    ObjectKind::BattleNpc(
                        BattleNpcSubKind::Pet
                            | BattleNpcSubKind::Chocobo
                            | BattleNpcSubKind::NpcPartyMember
                    )
                )
        )
}

pub fn plays_as_player(instance: &Instance, actor: ObjectId) -> bool {
    matches!(
        instance.find_actor(actor),
        Some(NetworkedActor::Player { .. })
    ) || instance
        .party_bots
        .get(&actor)
        .is_some_and(|bot| bot.party_npc.is_none())
        // A Beastmaster's familiar, whose hits are worked out with its master's stats.
        || familiar::is_familiar(instance, actor)
}

/// Everyone in this player's party, if they have one.
pub(crate) fn party_of(network: &NetworkState, player: ObjectId) -> Vec<ObjectId> {
    get_party_id_from_actor_id(network, player)
        .and_then(|party_id| network.parties.get(&party_id))
        .map(|party| {
            party
                .members
                .iter()
                .filter(|member| member.is_valid())
                .map(|member| member.actor_id)
                .collect()
        })
        .unwrap_or_default()
}

/// Whose an actor is.
fn common_owner(actor: &NetworkedActor) -> ObjectId {
    actor.get_common_spawn().owner_id
}

/// Whether someone at `position` facing `rotation` looks toward `caster`, within 90 degrees either way: a gaze lands
/// on them (see `EffectsBuilder::gaze`). Rotation 0 faces +Z, as everywhere else.
/// An NPC's cast record, if it's still the one for this action: another action begun the tick the cast went off (a
/// timeline point due then) replaces it before the cast's own action runs.
/// Which way `from` faces looking at `to` (FFXIV's rotation: 0 towards +Z), unless they're on the same spot.
pub(crate) fn facing_towards(from: glam::Vec3A, to: glam::Vec3A) -> Option<f32> {
    let (x, z) = (to.x - from.x, to.z - from.z);
    (x * x + z * z > 1e-6).then(|| f32::atan2(x, z))
}

/// Counts an NPC's use of `action_id` and gives the line it shouts with it, if any (`Timeline::shouts`.)
pub(crate) fn npc_shout(instance: &mut Instance, npc: ObjectId, action_id: u32) -> Option<u32> {
    let Some(NetworkedActor::Npc {
        timeline,
        shouts_used,
        ..
    }) = instance.find_actor_mut(npc)
    else {
        return None;
    };
    let shouts = timeline.shouts.get(&action_id)?;
    let used = shouts_used.entry(action_id).or_default();
    *used += 1;
    shouts.line(*used)
}

fn own_cast(cast: &Option<NpcCast>, action_id: u32) -> Option<&NpcCast> {
    cast.as_ref().filter(|cast| cast.action_id == action_id)
}

pub fn faces(position: Vec3A, rotation: f32, caster: Vec3A) -> bool {
    let to_caster = Vec2::new(caster.x - position.x, caster.z - position.z);
    if to_caster.length_squared() < f32::EPSILON {
        return true;
    }
    Vec2::new(rotation.sin(), rotation.cos()).dot(to_caster) >= 0.0
}

/// A side of a target, for a weaponskill's bonus from its rear or its flank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetSide {
    Front,
    Flank,
    Rear,
    /// The target has none: every side counts as the one wanted (`GameData::has_no_sides`.)
    Any,
}

/// Which side of a target facing `rotation` someone at `attacker` is on: the quarters of the ring the client draws round
/// a target (90 degrees in front and behind, and one for each flank). Bob's Samurai's Gekko (its bonus from the rear) and
/// Kasha (from the flank) bear the front quarter out: of the 53 whose target's place and facing his Chronofoil captures
/// have, 39 of the 40 without the bonus (their damage's bonus byte 67, not 72) were made within 45 degrees of its front,
/// and 8 of the 13 with it outside that (the other five's targets had last been seen turning 4 to 11 s before.)
pub fn side_of(target: Vec3A, rotation: f32, attacker: Vec3A) -> TargetSide {
    let to_attacker = Vec2::new(attacker.x - target.x, attacker.z - target.z).normalize_or_zero();
    let ahead = Vec2::new(rotation.sin(), rotation.cos()).dot(to_attacker);
    if ahead >= std::f32::consts::FRAC_1_SQRT_2 || to_attacker == Vec2::ZERO {
        TargetSide::Front
    } else if ahead <= -std::f32::consts::FRAC_1_SQRT_2 {
        TargetSide::Rear
    } else {
        TargetSide::Flank
    }
}

/// The players' battalion: retail sends 0 for players and the NPCs fighting beside them, 4 for monsters (the Battalion
/// sheet's IsEnemyTo says which are at war with which.)
pub const PLAYER_BATTALION: u32 = 0;

/// Whether `actor` is in a battalion `at_war` (a Battalion row's IsEnemyTo, `GameData::get_battalion_enemies`) is at war
/// with. Which side an NPC is on is its battalion, not its HOSTILE character flag or its "Enemy" subkind: retail sends
/// both for allies too. Ul'dah's Most Wanted's gladiator came with flags 2, subkind 5 and battalion 0, the thugs with
/// flags 3, subkind 5 and battalion 4 (Bob's Chronofoil capture a763f0a0); taken by the flag and the subkind, the
/// gladiator was an enemy, the player's Total Eclipse hit him four times, he hated the player for it, and once the thugs
/// were down he turned on them (Bob's bundle 20261105-163414).
pub fn at_war(at_war: &[bool], actor: &NetworkedActor) -> bool {
    spawn_at_war(at_war, actor.get_common_spawn())
}

/// `at_war` for a spawn's common data.
fn spawn_at_war(at_war: &[bool], common: &CommonSpawn) -> bool {
    at_war
        .get(common.battalion as usize)
        .copied()
        .unwrap_or(false)
}

/// Which side of a fight an actor is on, for whom an NPC's area attack catches besides its target and who hates whom:
/// players and the battle NPCs on their side (`false`), or those at war with the players (`true`), by battalion
/// (`at_war`; `players_enemies` is the players' battalion's row.) `None` for anything that isn't a fighter.
fn area_side(actor: &NetworkedActor, players_enemies: &[bool]) -> Option<bool> {
    match actor {
        NetworkedActor::Player { .. } => Some(false),
        NetworkedActor::Npc { spawn, .. }
            if matches!(spawn.common.object_kind, ObjectKind::BattleNpc(_)) =>
        {
            Some(at_war(players_enemies, actor))
        }
        _ => None,
    }
}

/// Whether an area attack takes someone of this side (`other_side`, `area_side`) and battalion: everyone who fights with
/// one that's on both sides (`EffectsBuilder::on_both_sides`: the Keeper of the Lake's bombs, on the party and the
/// enemies under them alike), whom the caster is at war with (`caster_enemies`) when it's aimed at the other side, or its
/// target's side.
pub fn takes_this_side(
    on_both_sides: bool,
    caster_enemies: Option<&[bool]>,
    side: Option<bool>,
    other_side: Option<bool>,
    battalion: u8,
) -> bool {
    other_side.is_some()
        && (on_both_sides
            || match caster_enemies {
                Some(enemies) => enemies.get(battalion as usize).copied().unwrap_or(false),
                None => other_side == side,
            })
}

/// How far past an area attack's edge someone still counts as caught: nothing. Retail's edge is the marker's own: of
/// 234 circles round their caster that missed Bob or Connor standing still (every such cast in the 31 Chronofoil
/// captures at hand on 2026-11-18, shapes by Boss Mod's reading of the sheet), the nearest were 0.10, 0.10, 0.11 and
/// 0.13 yalms outside, and of 184 lines 0.05, 0.05 and 0.07 from the side; the furthest hit was inside. It was half a
/// yalm (`PLAYER_HITBOX_RADIUS`, taken to be the player's hitbox counting), and with the caster's hitbox added to
/// every circle too, Cape Westwind's boss hit Bob with a 7-yalm circle at 7.2 and 7.4 yalms and with a line 5 wide
/// 2.7, 2.8 and 3.0 from its middle, where retail's players stand 7.1 and 2.7 off and are missed (Bob, 2026-11-18:
/// "the combat mechanics is just wrong".)
pub const AREA_EDGE_REACH: f32 = 0.0;

/// Whether `point` is inside an area attack of this `shape`, used by an NPC at `caster` (with a hitbox of
/// `caster_radius`, none for a shape measured from its middle: `ActionInfo::area_hitbox`) facing `rotation` and aimed
/// at `aimed_at`. Distances are on the ground, to the marker's edge and no further (`AREA_EDGE_REACH`).
pub fn in_area(
    shape: AreaShape,
    caster: Vec3A,
    rotation: f32,
    aimed_at: Vec3A,
    point: Vec3A,
    caster_radius: f32,
) -> bool {
    in_area_with_reach(
        shape,
        caster,
        rotation,
        aimed_at,
        point,
        caster_radius,
        AREA_EDGE_REACH,
    )
}

/// How far above or below an area attack's middle (its caster, or where it's aimed for one put on a spot) it reaches,
/// in yalms. The shapes were taken flat, so one cast in Haukke Manor's cellar caught the player on the floor above,
/// 18.8 yalms up (Bob's bundle of 2026-11-02, 29776 twice). Retail's never hit anyone more than 1.71 yalms above or
/// below them (674 hits of area attacks in Bob's Chronofoil captures where both sides' positions were fresh); 5 is a
/// guess above that, well short of a floor.
pub const AREA_HALF_HEIGHT: f32 = 5.0;

/// `in_area` counting `reach` yalms past the shape's edge instead of the player's hitbox (party bots dodging keep a
/// margin beyond it: `dodge.rs`.)
pub fn in_area_with_reach(
    shape: AreaShape,
    caster: Vec3A,
    rotation: f32,
    aimed_at: Vec3A,
    point: Vec3A,
    caster_radius: f32,
    reach: f32,
) -> bool {
    let middle = match shape {
        AreaShape::Circle { on_target, .. } | AreaShape::Donut { on_target, .. } if on_target => {
            aimed_at
        }
        _ => caster,
    };
    if (point.y - middle.y).abs() > AREA_HALF_HEIGHT {
        return false;
    }
    let flat = |v: Vec3A| Vec2::new(v.x, v.z);
    let offset = flat(point) - flat(caster);
    let distance = offset.length();
    // Facing `rotation` means looking along (sin, cos) on the ground, the same way NPCs turn to their targets.
    let forward = Vec2::new(rotation.sin(), rotation.cos());

    match shape {
        AreaShape::Circle { radius, on_target } => {
            if on_target {
                flat(point).distance(flat(aimed_at)) <= radius + reach
            } else {
                distance <= radius + caster_radius + reach
            }
        }
        AreaShape::Cone { radius, angle } => {
            if distance > radius + caster_radius + reach {
                return false;
            }
            // Its width is taken from the caster's middle, inside its hitbox too: standing against a big enemy's side
            // or back is out of its cone. Kawari caught everyone within the hitbox, so the Stone Vigil's 1463 (518)
            // hit the player 115-167 degrees off at 2.5-5.6 yalms, and Chudo-Yudo's Swinge (903) killed them 75
            // degrees off at 2.7 (Bob's bundle 20261110-134659); on retail nobody that far off was hit, 3.3-5.7 yalms
            // from either (902 and 518: eleven times in Bob's Chronofoil captures 1cefedf4 and 341808b0.)
            if distance <= reach.max(PLAYER_HITBOX_RADIUS) {
                return true;
            }
            let between = (forward.dot(offset) / distance).clamp(-1.0, 1.0).acos();
            let graze = (reach / distance).atan();
            between <= angle.to_radians() / 2.0 + graze
        }
        AreaShape::Line { length, width } => {
            let along = offset.dot(forward);
            let across = offset.perp_dot(forward).abs();
            along >= -reach
                && along <= length + caster_radius + reach
                && across <= width / 2.0 + reach
        }
        AreaShape::Donut {
            radius,
            hole,
            on_target,
        } => {
            // The ring as the client draws it: its outer edge as a circle's, the hole that share of it.
            let (from_middle, outer) = if on_target {
                (flat(point).distance(flat(aimed_at)), radius)
            } else {
                (distance, radius + caster_radius)
            };
            from_middle <= outer + reach && from_middle + reach >= outer * hole
        }
        AreaShape::Cross { length, width } => {
            let along = offset.dot(forward).abs();
            let across = offset.perp_dot(forward).abs();
            let arm = length + caster_radius + reach;
            let half = width / 2.0 + reach;
            (along <= arm && across <= half) || (across <= arm && along <= half)
        }
    }
}

#[cfg(test)]
mod combo_tests {
    use super::*;

    /// What retail refused (ActorControlSelf 700): a dead caster, a dead target, but not Raise on a dead target.
    #[test]
    fn rejections() {
        assert_eq!(rejection_log_message(0, None, false), Some(579));
        assert_eq!(rejection_log_message(1000, Some(0), false), Some(563));
        assert_eq!(rejection_log_message(1000, Some(0), true), None);
        assert_eq!(rejection_log_message(1000, Some(5), false), None);
        assert_eq!(rejection_log_message(1000, None, false), None);
    }

    /// Fast Blade → Fight or Flight → Riot Blade: the ability in between doesn't touch the combo, the second
    /// weaponskill continues it, and an unrelated one starts over.
    #[test]
    fn abilities_dont_break_combos() {
        assert!(is_combo_action(Some(ActionCategory::Weaponskill)));
        assert!(is_combo_action(Some(ActionCategory::Spell)));
        assert!(!is_combo_action(Some(ActionCategory::Ability)));
        assert!(!is_combo_action(Some(ActionCategory::AutoAttack)));
        assert!(!is_combo_action(None));

        assert_eq!(next_combo_sequence(false, 0), 0);
        assert_eq!(next_combo_sequence(true, 0), 1);
        assert_eq!(next_combo_sequence(true, 1), 2);
        assert_eq!(next_combo_sequence(false, 2), 0);
    }

    /// Retail's animation locks (Bob's Chronofoil captures.)
    #[test]
    fn animation_locks() {
        assert_eq!(animation_lock(ActionType::Action, 119, true), 0.1); // Stone
        assert_eq!(animation_lock(ActionType::Action, 121, false), 0.6); // Aero
        assert_eq!(animation_lock(ActionType::Action, 7, false), 0.1); // auto-attack
        assert_eq!(animation_lock(ActionType::Action, 5, true), 2.1); // Teleport
        assert_eq!(animation_lock(ActionType::Action, 6, true), 2.1); // Return
        assert_eq!(animation_lock(ActionType::Item, 4551, false), 0.6);
        assert_eq!(animation_lock(ActionType::Mount, 1, false), 0.1);
        assert_eq!(animation_lock(ActionType::Action, 92, false), 0.8); // Jump
        assert_eq!(animation_lock(ActionType::Action, 2259, false), 0.35);
    }

    /// Retail's reach (Bob's Chronofoil captures): 3.5 yalms past the target's hitbox, on the ground.
    #[test]
    fn auto_attack_reach() {
        let reaches = |class_job, x, y, z, hitbox| {
            in_auto_attack_reach(class_job, Vec3A::ZERO, Vec3A::new(x, y, z), hitbox)
        };
        // A Gladiator next to an antling soldier (hitbox 1.95), and 3.4 / 3.7 yalms past its edge.
        assert!(reaches(1, 2.0, 0.0, 0.0, 1.95));
        assert!(reaches(1, 5.35, 0.0, 0.0, 1.95));
        assert!(!reaches(1, 5.65, 0.0, 0.0, 1.95));
        // Height doesn't count.
        assert!(reaches(1, 3.0, 2.5, 0.0, 0.4));
        // Bob's 2026-10-20 bundle: 9 yalms away is out of reach of a sun bat (0.4); an Archer reaches it.
        assert!(!reaches(1, 0.0, 0.0, 9.0, 0.4));
        assert!(reaches(5, 0.0, 0.0, 9.0, 0.4));

        assert_eq!(auto_attack_damage_type(1), Some(DamageType::Slashing));
        assert_eq!(auto_attack_damage_type(24), Some(DamageType::Blunt));
    }
}

#[cfg(test)]
mod area_tests {
    use super::*;

    /// Ul'dah's Most Wanted's gladiator and a thug, as retail spawned them (Bob's Chronofoil capture a763f0a0: the same
    /// subkind, Enemy, and both with the HOSTILE flag; battalion 0 and 4.) Only the thug is someone a player's area
    /// action lands on (Bob's bundle 20261105-163414: Total Eclipse hit the gladiator four times, and he turned on the
    /// player.)
    #[test]
    fn allies_are_on_the_players_side_by_battalion() {
        let spawn = |battalion| CommonSpawn {
            object_kind: ObjectKind::BattleNpc(BattleNpcSubKind::Enemy),
            battalion,
            health_points: 200,
            max_health_points: 200,
            ..Default::default()
        };
        // The players' battalion's IsEnemyTo, as far as these two go: not at war with itself, at war with monsters'.
        let mut players_enemies = vec![false; 8];
        players_enemies[4] = true;
        let gladiator = spawn(0);
        let thug = spawn(4);
        assert!(!is_living_enemy_spawn(&gladiator, &players_enemies));
        assert!(is_living_enemy_spawn(&thug, &players_enemies));
        // A battalion the row doesn't reach is no one's enemy.
        assert!(!spawn_at_war(&players_enemies, &spawn(200)));
        let mut dead = thug;
        dead.health_points = 0;
        assert!(!is_living_enemy_spawn(&dead, &players_enemies));
    }

    #[test]
    fn buffs_are_not_attacks() {
        let status = TargetEffect(TargetEffectKind::GainEffect {
            unk1: 0,
            unk2: 0,
            param: 50,
            unk3: 0,
            effect_id: 57,
            duration: 30.0,
        });
        // A debuff on the other side spreads; the same status on oneself or one's own side doesn't.
        assert!(is_hostile_effect(&status, true));
        assert!(!is_hostile_effect(&status, false));
        assert!(!is_hostile_effect(&TargetEffect::default(), true));
        // A throw with nothing else is an attack: The Whorleater (Hard)'s barge's knock (1938: Knockback row 32 and
        // no damage) landed on no one but its own knocker (Bob's mark of 2026-12-12.)
        let knock = TargetEffect(TargetEffectKind::Knockback {
            unk: [0; 5],
            knockback_id: 32,
        });
        assert!(is_hostile_effect(&knock, false));
        assert!(is_hostile_effect(&knock, true));
    }

    /// Bob's marks of 2026-12-25 in the Akh Afah Amphitheatre (Hard), "we was not given the deep freeze effect, or frozen
    /// in place in the least" and "she's gone vanished entirely": Shiva's 2466, cast on herself over 60 yalms, only
    /// gives a status. Harmful (487), it's for those around her; a buff (416) stays on its caster.
    #[test]
    fn an_area_on_oneself_that_only_harms_with_a_status_is_for_those_around() {
        let gives = |effect_id| {
            TargetEffect(TargetEffectKind::GainEffect {
                unk1: 0,
                unk2: 0,
                param: 1,
                unk3: 0,
                effect_id,
                duration: 20.0,
            })
        };
        let harmful = |status| status == 487;
        assert!(is_for_those_around(&gives(487), harmful));
        assert!(!is_for_those_around(&gives(416), harmful));
        assert!(!is_for_those_around(&TargetEffect::default(), harmful));
    }

    /// Snowcloak's last boss's glowing shards burst 2 s before his Lunar Cry lands and stand on for 2 s after it:
    /// whoever hid behind one is hit, as only the fourth shelters (Bob's Chronofoil capture 44b21690: the player at
    /// (12.3, 66.2), behind the burst one at (13, 65)'s line, took 4932.) `director:stops_sheltering`.
    #[test]
    fn a_burst_shard_shelters_no_one() {
        let mut world = crate::server::test_world::TestWorld::new();
        let mut shards = Vec::new();
        for (n, at) in [[13.0, 40.0, 65.0], [-11.0, 40.0, 65.0]].iter().enumerate() {
            let id = world.enemy(0x4000_0100 + n as u32, *at, 2589);
            if let Some(actor) = world.instance.find_actor_mut(id) {
                actor.get_common_spawn_mut().base_id = 14714;
            }
            shards.push(id);
        }
        let shelter = Some(crate::gamedata::Shelter {
            base: 14714,
            radius: 2.5,
        });
        assert_eq!(shelters_of(&world.instance, shelter).len(), 2);
        world.instance.no_shelter.insert(shards[0]);
        let left = shelters_of(&world.instance, shelter);
        assert_eq!(
            left.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![shards[1]]
        );
        let (boss, hidden) = (Vec3A::new(1.0, 40.0, 65.0), ObjectId(1));
        let safe = |x, z| is_sheltered(&left, 2.5, hidden, boss, Vec3A::new(x, 40.0, z));
        assert!(!safe(15.0, 65.0));
        assert!(safe(-13.0, 66.0));
    }

    /// The Howling Eye's Mistral Shriek from the north (0, -21.71): Duty Support's members at (-8, -4) were behind the
    /// monolith at (-6.37, -6.36) and unhurt (Bob's Chronofoil capture 6a5244ec); someone beside it or in front isn't.
    #[test]
    fn behind_a_monolith() {
        let shriek = Vec3A::new(0.0, -1.85, -21.71);
        let monolith = (ObjectId(7), Vec3A::new(-6.37, -1.83, -6.36));
        let shelters = [monolith];
        let sheltered =
            |x, z| is_sheltered(&shelters, 2.0, ObjectId(1), shriek, Vec3A::new(x, -1.7, z));
        assert!(sheltered(-8.0, -4.0));
        assert!(!sheltered(0.0, -4.0));
        assert!(!sheltered(-4.0, -12.0));
        // The monolith doesn't shelter itself.
        assert!(!is_sheltered(
            &shelters,
            2.0,
            ObjectId(7),
            shriek,
            monolith.1
        ));
    }

    /// An area heal spreads to its target's side (quest battle 86's 1070); a drain's heal is its user's and doesn't.
    /// The Praetorium's armour's 1128 is aimed at the ground: retail hit what stood round the spot (Bob's Chronofoil
    /// capture 6320ae56: five round (98.4, -5.9), 10.6 yalms before the rider); Kawari measured it from the rider and
    /// hit nothing (Bob's mark of 2026-11-25, "magitek canon ... aren't doing anything").
    #[test]
    fn an_action_aimed_at_the_ground_is_measured_from_there() {
        let rider = Position(glam::Vec3A::new(103.2, 67.4, -15.3));
        let spot = glam::Vec3A::new(98.4, 67.0, -5.9);
        assert_eq!(area_middle(Some(spot), 25, Some(rider), rider).0, spot);
        let target = Position(glam::Vec3A::new(1.0, 0.0, 1.0));
        assert_eq!(area_middle(None, 25, Some(target), rider).0, target.0);
        assert_eq!(area_middle(None, 0, Some(target), rider).0, rider.0);
    }

    #[test]
    fn area_heals_are_for_the_target() {
        let heal = |unk1| TargetEffect(TargetEffectKind::Heal { unk1, amount: 654 });
        assert!(is_heal_on_target(&heal([0; 5])));
        assert!(!is_heal_on_target(&heal([0, 0, 0, 0, EFFECT_ON_SOURCE])));
        assert!(!is_heal_on_target(&TargetEffect::default()));
    }

    #[test]
    fn a_gaze_needs_the_caster_in_front() {
        // Facing +z (rotation 0), the caster straight ahead, 58 degrees off (paralysed on retail), 94 degrees off and
        // behind (missed on retail, quest battle 17.)
        let me = Vec3A::ZERO;
        let at = |degrees: f32| {
            let r = degrees.to_radians();
            Vec3A::new(7.0 * r.sin(), 0.0, 7.0 * r.cos())
        };
        assert!(faces(me, 0.0, at(0.0)));
        assert!(faces(me, 0.0, at(58.0)));
        assert!(faces(me, 0.0, at(-58.0)));
        assert!(!faces(me, 0.0, at(94.0)));
        assert!(!faces(me, 0.0, at(180.0)));
        // Turned to face it, the one behind is in front.
        assert!(faces(me, std::f32::consts::PI, at(180.0)));
    }

    #[test]
    fn frost_breath_cone() {
        // An anole (hitbox 1.12) facing +z breathes a 90 degree, 6 yalm cone.
        let cone = AreaShape::Cone {
            radius: 6.0,
            angle: 90.0,
        };
        let at = |x: f32, z: f32| {
            in_area(
                cone,
                Vec3A::ZERO,
                0.0,
                Vec3A::ZERO,
                Vec3A::new(x, 0.0, z),
                1.12,
            )
        };
        assert!(at(0.0, 4.0)); // right in front
        assert!(at(2.5, 4.0)); // inside the cone's edge
        assert!(!at(0.0, -4.0)); // behind it
        assert!(!at(6.0, 1.0)); // well off to the side
        assert!(!at(0.0, 9.0)); // out of reach
    }

    #[test]
    fn a_cone_spares_the_sides_inside_the_hitbox() {
        // Chudo-Yudo's Swinge (60 degrees, 40 yalms) from a 4-yalm hitbox: ahead, close in, is caught; 75 degrees off
        // and behind, close in, aren't (Bob's bundle 20261110-134659).
        let swinge = AreaShape::Cone {
            radius: 40.0,
            angle: 60.0,
        };
        let at = |degrees: f32, distance: f32| {
            let r = degrees.to_radians();
            in_area(
                swinge,
                Vec3A::ZERO,
                0.0,
                Vec3A::ZERO,
                Vec3A::new(distance * r.sin(), 0.0, distance * r.cos()),
                4.0,
            )
        };
        assert!(at(0.0, 2.7));
        assert!(at(25.0, 30.0));
        assert!(!at(75.0, 2.7));
        assert!(!at(160.0, 3.0));
        assert!(at(120.0, 0.3)); // on top of its middle
    }

    #[test]
    fn ground_circle() {
        // Acorn Armageddon: a 6 yalm circle where the target stood.
        let circle = AreaShape::Circle {
            radius: 6.0,
            on_target: true,
        };
        let aimed = Vec3A::new(10.0, 0.0, 0.0);
        assert!(in_area(
            circle,
            Vec3A::ZERO,
            0.0,
            aimed,
            Vec3A::new(14.0, 0.0, 0.0),
            3.0
        ));
        assert!(!in_area(
            circle,
            Vec3A::ZERO,
            0.0,
            aimed,
            Vec3A::new(18.0, 0.0, 0.0),
            3.0
        ));
    }

    #[test]
    fn leaving_a_circle_is_a_miss() {
        // Terror Eye: 6 yalms around where the player stood. The 2026-10-17 bundle's player was hit at 6.6 and 6.7
        // yalms; only half a yalm past the edge (their own hitbox) still counts.
        let circle = AreaShape::Circle {
            radius: 6.0,
            on_target: true,
        };
        let at = |x: f32| {
            in_area(
                circle,
                Vec3A::ZERO,
                0.0,
                Vec3A::ZERO,
                Vec3A::new(x, 0.0, 0.0),
                1.44,
            )
        };
        assert!(at(4.5));
        assert!(at(6.0));
        // Since 2026-11-18 the edge is the marker's own (`AREA_EDGE_REACH`): retail missed at 0.1 past it.
        assert!(!at(6.1));
        assert!(!at(6.6));
        assert!(!at(6.7));
        assert!(!at(7.8));
    }

    /// Cape Westwind's boss (hitbox 1.5), Bob's and Connor's Chronofoil captures against Bob's test of 2026-11-18: his
    /// 28871 (CastType 2, 7 yalms) missed retail's players at 7.1 and hit at 5.9, where Kawari's hit at 7.2 and 7.4;
    /// his 28877 (14 yalms) missed at 14.1 and hit at 10.3; his 28870 (CastType 12, 30 by 5) missed 2.7 from its
    /// middle and hit at 2.0, where Kawari's hit at 2.7, 2.8 and 3.0; his 28876 (30 by 30) hit in front and missed
    /// beside and behind him. A circle round its user by CastType 5 and a line by 4 still start at its edge.
    #[test]
    fn an_area_is_its_markers_size() {
        let info = |cast_type: u8| ActionInfo {
            cast_type,
            ..Default::default()
        };
        let hitbox = 1.5;
        assert_eq!(info(2).area_hitbox(hitbox), 0.0);
        assert_eq!(info(12).area_hitbox(hitbox), 0.0);
        assert_eq!(info(13).area_hitbox(hitbox), 0.0);
        assert_eq!(info(10).area_hitbox(hitbox), 0.0);
        assert_eq!(info(5).area_hitbox(hitbox), hitbox);
        assert_eq!(info(4).area_hitbox(hitbox), hitbox);
        assert_eq!(info(3).area_hitbox(hitbox), hitbox);

        let at = |shape: AreaShape, forward: f32, side: f32| {
            in_area(
                shape,
                Vec3A::ZERO,
                0.0,
                Vec3A::ZERO,
                Vec3A::new(side, 0.0, forward),
                0.0,
            )
        };
        let small = AreaShape::Circle {
            radius: 7.0,
            on_target: false,
        };
        assert!(at(small, 0.5, -5.8));
        assert!(!at(small, 1.5, -7.0));
        assert!(!at(small, 7.1, 0.6));
        let big = AreaShape::Circle {
            radius: 14.0,
            on_target: false,
        };
        assert!(at(big, -1.4, -10.2));
        assert!(!at(big, -4.3, -13.5));
        let line = AreaShape::Line {
            length: 30.0,
            width: 5.0,
        };
        assert!(at(line, 4.4, 2.0));
        assert!(!at(line, 3.2, 2.7));
        assert!(!at(line, 7.3, -2.7));
        let wide = AreaShape::Line {
            length: 30.0,
            width: 30.0,
        };
        assert!(at(wide, 6.4, 0.0));
        assert!(at(wide, 9.2, -2.8));
        assert!(!at(wide, -1.1, 4.0));
        assert!(!at(wide, 12.8, -15.2));
    }

    /// The Path Infernal's duty's charge (the helpers' 35038: CastType 8, no EffectRange, XAxisModifier 20) has no
    /// area of the sheet's own: it's a lane from the helper to where the director aimed it, 20 wide. Retail's first in
    /// the clear went from (-7.0, -5.5) to the wall at (14.11, -14.15) (Bob's Chronofoil capture d9454551.)
    #[test]
    fn a_charge_s_lane_reaches_where_it_s_aimed() {
        let charge = ActionInfo {
            cast_type: 8,
            effect_range: 0,
            x_axis_modifier: 20,
            ..Default::default()
        };
        assert!(charge.area_shape().is_none());
        let from = Vec3A::new(-7.0, 0.0, -5.5);
        let aim = Vec3A::new(14.11, 0.0, -14.15);
        let lane = charge.lane_to(from, aim).expect("a lane");
        let AreaShape::Line { length, width } = lane else {
            panic!("a lane is a line");
        };
        assert!((length - 22.8).abs() < 0.1);
        assert_eq!(width, 20.0);
        let facing = facing_towards(from, aim).expect("somewhere to face");
        // Along it by `along` yalms and `aside` to its left.
        let caught = |along: f32, aside: f32| {
            let (dx, dz) = ((aim.x - from.x) / length, (aim.z - from.z) / length);
            let point = Vec3A::new(
                from.x + dx * along + dz * aside,
                0.0,
                from.z + dz * along - dx * aside,
            );
            in_area(lane, from, facing, from, point, 0.0)
        };
        assert!(caught(11.0, 0.0));
        assert!(caught(22.0, 9.0));
        assert!(caught(1.0, -9.0));
        assert!(!caught(11.0, 11.0));
        assert!(!caught(24.0, 0.0));
        assert!(!caught(-2.0, 0.0));
        // One with a length of the sheet's is the sheet's line, not a lane.
        let line = ActionInfo {
            cast_type: 4,
            effect_range: 10,
            x_axis_modifier: 2,
            ..Default::default()
        };
        assert!(line.lane_to(from, aim).is_none());
    }

    /// Bob's mark of 2026-11-26: "they killed me in two hits". His own Photon Stream (1129, a line aimed at himself)
    /// landed on him: a player's line went to its target alone. A line, cone, cross or donut is an area now, with the
    /// caster outside it, and retail's hits are in it (an enemy 8.75 ahead and 1.06 aside, capture 35e30205).
    #[test]
    fn a_player_s_line_is_an_area() {
        let photon_stream = ActionInfo {
            cast_type: 4,
            effect_range: 10,
            x_axis_modifier: 2,
            ..Default::default()
        };
        let line = shaped_area(&photon_stream).expect("a line");
        assert_eq!(
            line,
            AreaShape::Line {
                length: 10.0,
                width: 2.0
            }
        );
        let circle = ActionInfo {
            cast_type: 2,
            effect_range: 5,
            ..Default::default()
        };
        assert!(shaped_area(&circle).is_none());
        let caught = |forward: f32, side: f32, reach: f32| {
            in_area_with_reach(
                line,
                Vec3A::ZERO,
                0.0,
                Vec3A::ZERO,
                Vec3A::new(side, 0.0, forward),
                photon_stream.area_hitbox(PLAYER_HITBOX_RADIUS),
                reach,
            )
        };
        assert!(caught(8.75, 1.06, UNKNOWN_HITBOX_RADIUS));
        assert!(caught(10.05, -0.71, UNKNOWN_HITBOX_RADIUS));
        assert!(!caught(-6.0, 0.0, UNKNOWN_HITBOX_RADIUS));
        assert!(!caught(5.0, 6.0, UNKNOWN_HITBOX_RADIUS));
    }

    /// Bob, 2026-11-26: "onto Photon stream". Retail locked the Praetorium's armour's actions for 2.1 s every use
    /// (capture 35e30205); Kawari gave them the usual 0.6.
    #[test]
    fn the_armour_s_actions_lock_as_retail_s() {
        assert_eq!(animation_lock(ActionType::Action, 1128, false), 2.1);
        assert_eq!(animation_lock(ActionType::Action, 1129, false), 2.1);
        assert!(crate::client_rules::recast_uses_speed(
            ActionCategory::Weaponskill,
            1
        ));
    }

    #[test]
    fn a_floor_apart_is_out_of_reach() {
        // Haukke Manor: a 276 in the cellar (y -18.8) and the player on the floor above, 4-7 yalms across.
        let circle = AreaShape::Circle {
            radius: 8.0,
            on_target: false,
        };
        let caster = Vec3A::new(-33.5, -18.8, 3.3);
        assert!(!in_area(
            circle,
            caster,
            0.0,
            caster,
            Vec3A::new(-34.7, 0.0, 7.5),
            1.0
        ));
        assert!(in_area(
            circle,
            caster,
            0.0,
            caster,
            Vec3A::new(-34.7, -17.1, 7.5),
            1.0
        ));
        // Put on a spot: measured from the spot.
        let on_spot = AreaShape::Circle {
            radius: 6.0,
            on_target: true,
        };
        let spot = Vec3A::new(0.0, 10.0, 0.0);
        assert!(in_area(
            on_spot,
            Vec3A::ZERO,
            0.0,
            spot,
            Vec3A::new(1.0, 10.0, 0.0),
            1.0
        ));
        assert!(!in_area(
            on_spot,
            Vec3A::ZERO,
            0.0,
            spot,
            Vec3A::new(1.0, 0.0, 0.0),
            1.0
        ));
    }
}

/// Brings an NPC's heal (not one on itself from a drain) to `recorded`, the average retail's recording shows for it,
/// varied a little like its hits.
/// An NPC's damage over time is scaled as its hit was: the action script works it out from the NPC's own stats as
/// if it were a player's, which made the corsair conjurers' Aero tick for 26-28 on the player where retail's ticks
/// were 2-7 (its hit, scaled to the recorded 7, was right; Bob's bundle of 2026-10-22 and his Chronofoil capture of
/// 2026-10-21, both runs of Victory in Peril.) Aero's tick is 30 potency to the hit's 50, so the same scale gives 4.
fn scale_npc_periodic_damage(periodic: &mut [PeriodicSpec], scale: f32) {
    for spec in periodic.iter_mut() {
        if matches!(spec.kind, PeriodicKind::Damage) && !spec.on_self {
            spec.amount = ((spec.amount as f32 * scale).round() as u32).max(1);
        }
    }
}

/// An NPC's action with no hit, only a damage over time (the Thousand Maws of Toto-Rak's poisons: status 2089 from the
/// room bosses' 1014, 57 a tick on retail's player and 19 on a Duty Support member, its adds' 3-9): its recorded amount
/// is the tick's, as retail's ActionEffect gives it with the status (Bob's Chronofoil captures caa5e908 and 1fac2416.)
fn set_npc_periodic_damage(periodic: &mut [PeriodicSpec], recorded: f32) {
    for spec in periodic.iter_mut() {
        if matches!(spec.kind, PeriodicKind::Damage) && !spec.on_self {
            spec.amount = (recorded.round() as u32).max(1);
        }
    }
}

fn scale_npc_heal(effects: &mut [TargetEffect], recorded: f32) {
    for effect in effects.iter_mut() {
        if let TargetEffectKind::Heal { unk1, amount } = &mut effect.0
            && unk1[4] & EFFECT_ON_SOURCE == 0
        {
            let variance = 1.0 + (fastrand::f32() * 2.0 - 1.0) * NPC_DAMAGE_VARIANCE;
            *amount = (recorded * variance).round().clamp(1.0, u16::MAX as f32) as u16;
        }
    }
}

/// The kind of damage an effect list does (its first hit's.)
fn damage_type_of(effects: &[TargetEffect]) -> DamageType {
    effects
        .iter()
        .find_map(|effect| match effect.0 {
            TargetEffectKind::Damage { damage_type, .. } => Some(damage_type),
            _ => None,
        })
        .unwrap_or_default()
}

/// Rolls one enemy hit on a player: scaled to what retail does (see `npc_damage_scale`), with a little variance, and
/// a chance to miss, be parried or be critical. Drains give back what they took.
/// Multiplies an NPC hit's damage by `factor` (at least 1 a hit.)
fn scale_damage(effects: &mut [TargetEffect], factor: f32) {
    for effect in effects.iter_mut() {
        if let TargetEffectKind::Damage { amount, unk4, .. } = &mut effect.0 {
            // (An amount past a u16 is what it's given: it's there to fell.)
            if *unk4 & kawari::ipc::zone::DAMAGE_PAST_U16 != 0 {
                continue;
            }
            *amount = (*amount as f32 * factor)
                .round()
                .clamp(1.0, u16::MAX as f32) as u16;
        }
    }
}

/// The GimmickJump row an effect list tosses its target by, if it does (`EffectsBuilder::toss`: an effect of kind 62
/// whose first parameter is the row.)
pub fn tossed_by(effects: &[TargetEffect]) -> Option<u8> {
    effects.iter().find_map(|effect| match effect.0 {
        TargetEffectKind::SummonPet { unk } if unk[0] != 0 => Some(unk[0]),
        _ => None,
    })
}

/// Someone hit by an action that tosses them goes up into the air and comes down where they stood, as retail's Stone
/// Vigil whirlwinds did to whoever ran into one (28731: three hits in Bob's Chronofoil captures 1cefedf4 and
/// 341808b0): with the hit's status (its EffectResult, 0.18 s after the hit), an ActorControl 220
/// (ExecuteGimmickJump) from the one hit to everyone, landing where they stood at the hit (to 0.04 yalms, all
/// three), GimmickJump row 64 (the hit's effect of kind 62 carries the same 64, with 173), and a number counting the
/// duty's tosses (9, 10; 42); the player's own came with ActorControlSelf 236 (3, then 0), not sent here. The client
/// plays the jump. Kawari sent the damage and the status alone, and the player stood where they were hit (Bob's
/// bundle 20261110-182408: "tornado doesn't throw character in air when ran into".)
pub fn toss_target(
    network: &mut NetworkState,
    instance: &mut Instance,
    target_id: ObjectId,
    effects: &[TargetEffect],
) {
    let Some(gimmick_jump) = tossed_by(effects) else {
        return;
    };
    let Some(landing) = instance
        .find_actor(target_id)
        .map(|actor| actor.position().0)
    else {
        return;
    };
    instance.tosses += 1;
    network.send_ac_in_range_inclusive_instance(
        instance,
        target_id,
        ActorControlCategory::ExecuteGimmickJump {
            landing_position_x: landing.x,
            landing_position_y: landing.y,
            landing_position_z: landing.z,
            gimmick_jump_type: gimmick_jump as u32,
            unk1: instance.tosses,
        },
    );
}

/// Where a knockback straight away from `source` (the Knockback sheet's direction 0) throws someone at `here`,
/// `distance` yalms across the ground; one standing on the source goes the way it faces (`facing`.)
pub fn knocked_back_to(source: Vec3A, here: Vec3A, facing: f32, distance: f32) -> Vec3A {
    let away = Vec3A::new(here.x - source.x, 0.0, here.z - source.z)
        .try_normalize()
        .unwrap_or(Vec3A::new(facing.sin(), 0.0, facing.cos()));
    here + away * distance
}

/// Where a knockback the way its source faces (the Knockback sheet's direction 1), turned by `arg` degrees, throws
/// someone at `here`: The Whorleater (Hard)'s barge knocks everyone along it as Leviathan comes up, its four knockers
/// (BNpcBase 2765, all at (-1.21, -3.32) facing south) with 1938 (row 32, 180: north) as he comes up at the north end
/// and 1937 (row 31, 0: south) at the south (Bob's Chronofoil captures of 2026-12-09.)
pub fn knocked_along(facing: f32, arg: u8, here: Vec3A, distance: f32) -> Vec3A {
    let angle = facing + (arg as f32).to_radians();
    here + Vec3A::new(angle.sin(), 0.0, angle.cos()) * distance
}

/// How long after an action's effect its knockback throws someone: retail's party were thrown 0.84-1.02 s after
/// Augmented Suffering's AoeEffect8 (Bob's Chronofoil capture 35e30205, 1109.2 s into the Praetorium: the player's own
/// UpdatePositionHandlerInstance with the KNOCKBACK flag 1.01 s after it, two others' ActorMoves with it 0.84 and
/// 1.02 s after.)
pub const KNOCKBACK_DELAY: Duration = Duration::from_millis(900);

/// An NPC a knockback is throwing (`knock_back_npc`, `update_knockbacks`.)
#[derive(Debug, Clone, Copy)]
pub struct Knockback {
    pub actor: ObjectId,
    /// When it sets off (`KNOCKBACK_DELAY` after the hit), and when it lands.
    pub starts: Instant,
    pub lands: Instant,
    pub to: Vec3A,
    pub rotation: f32,
    pub started: bool,
    /// One shown by `NpcRush` (`server/rush.rs`): how many seconds it takes.
    pub rush: Option<f32>,
    pub kind: KnockbackKind,
}

/// What moves a `Knockback`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KnockbackKind {
    /// Thrown, shown as retail showed a thrown player to the others: one of the party's NPCs.
    #[default]
    Party,
    /// Thrown, shown by `NpcRush`: an enemy. Master Musosai's Rebuke (9505, Knockback row 1: 10 yalms at 20 a second)
    /// on Beroald (quest battle 157, BNpcBase 7852): 0.90 s after it NpcRush with the way he faced, 0.5 s and the spot
    /// 10.0 yalms off, as he fell, and an ActorMove there 0.8 s after that (Bob's Chronofoil capture 5f05f877.)
    Thrown,
    /// Rushing to its target by itself (`rush::rush_to_target`.)
    Rush,
}

/// From a throw's end to the ActorMove (`KnockbackKind::Thrown`: 0.8 s after it set off, its 0.5 s over.)
const THROWN_MOVES_AFTER: Duration = Duration::from_millis(300);

/// An NPC hit by an action's knockback (`TargetEffectKind::Knockback`) goes where it throws them, as a player's client
/// moves its player: the Knockback sheet's row, straight away from the one who hit it, across the ground (sliding along
/// walls, never off a ledge: `Collision::walk`), `KNOCKBACK_DELAY` after the hit, and it does nothing else until it
/// lands (`Instance::busy_npcs`; the row's Speed taken as yalms a second: retail's thrown players went their 12
/// yalms of row 156 in 0.4-0.7 s.) The Praetorium's second boss's 28476 (row 156, 12 yalms) and his Death Claw's 28480
/// (row 70, 20) threw retail's party apart; Kawari's bots stood where they were (Bob's mark of 2026-11-26: "nor are
/// they effected by the knockback of augmented suffering".) The way the source faces (direction 1) since 2026-12-09
/// (`knocked_along`); towards a point isn't built yet.
pub fn knock_back_npc(
    instance: &mut Instance,
    game_data: &mut GameData,
    from_actor_id: ObjectId,
    target_id: ObjectId,
    effects: &[TargetEffect],
) {
    let Some(row) = effects.iter().find_map(|effect| match effect.0 {
        TargetEffectKind::Knockback { knockback_id, .. } => Some(knockback_id),
        _ => None,
    }) else {
        return;
    };
    let Some(knockback) = game_data.get_knockback(row) else {
        return;
    };
    if !matches!(knockback.direction, 0 | 1) || knockback.distance <= 0.0 {
        tracing::debug!(
            "Knockback row {row} (direction {}) isn't moved on the server",
            knockback.direction
        );
        return;
    }
    let Some((source, source_facing)) = instance
        .find_actor(from_actor_id)
        .map(|actor| (actor.position().0, actor.get_common_spawn().rotation))
    else {
        return;
    };
    let Some(NetworkedActor::Npc { spawn, .. }) = instance.actors.get(&target_id) else {
        return;
    };
    let here = spawn.common.position.0;
    let rotation = spawn.common.rotation;
    let to = if knockback.direction == 1 {
        knocked_along(
            source_facing,
            knockback.direction_arg,
            here,
            knockback.distance,
        )
    } else {
        knocked_back_to(source, here, rotation, knockback.distance)
    };
    throw_npc(instance, game_data, target_id, to, knockback.speed);
}

/// An NPC is thrown towards `to` at `speed` yalms a second (`knock_back_npc`; a familiar's Tail Chase, Sticky Tongue...)
pub(crate) fn throw_npc(
    instance: &mut Instance,
    game_data: &mut GameData,
    target_id: ObjectId,
    to: Vec3A,
    speed: f32,
) {
    let Some(NetworkedActor::Npc { spawn, .. }) = instance.actors.get(&target_id) else {
        return;
    };
    let here = spawn.common.position.0;
    let rotation = spawn.common.rotation;
    // Off an arena one can fall off, with nothing to stop on (`brink.rs`.)
    let off = instance.party_bots.contains_key(&target_id)
        && instance.brink.is_some_and(|brink| brink.is_past(to));
    let landed = match instance.collision.as_deref() {
        _ if off => to,
        Some(collision) => {
            collision
                .walk(here, to, crate::server::npc_behavior::PATH_DROP_MARGIN)
                .at
        }
        // Without the collision, as far as the navmesh's ground goes, else nowhere.
        None if instance.navmesh.is_available() && instance.navmesh.ground_under(to).is_none() => {
            here
        }
        None => to,
    };
    let moved = Vec3A::new(landed.x - here.x, 0.0, landed.z - here.z).length();
    let starts = Instant::now() + KNOCKBACK_DELAY;
    let seconds = moved / speed.max(1.0);
    let enemies = game_data.get_battalion_enemies(PLAYER_BATTALION);
    let enemy = instance
        .find_actor(target_id)
        .is_some_and(|actor| at_war(&enemies, actor));
    let (rush, kind, settles) = if enemy {
        (Some(seconds), KnockbackKind::Thrown, THROWN_MOVES_AFTER)
    } else {
        (None, KnockbackKind::Party, Duration::ZERO)
    };
    let lands = starts + Duration::from_secs_f32(seconds) + settles;
    instance
        .knockbacks
        .retain(|pending| pending.actor != target_id);
    instance.knockbacks.push(Knockback {
        actor: target_id,
        starts,
        lands,
        to: landed,
        rotation,
        started: false,
        rush,
        kind,
    });
    instance.busy_npcs.insert(target_id, lands);
}

/// Throws the NPCs whose knockback has come (`knock_back_npc`) and lands them: as retail showed a thrown player to the
/// others, an ActorMove with the KNOCKBACK flag as they set off and one without it where they landed (capture 35e30205,
/// 1110.0-1110.7 s.) Its walk is set aside, so it goes on from where it landed.
pub fn update_knockbacks(network: &mut NetworkState, instance: &mut Instance, now: Instant) {
    if instance.knockbacks.is_empty() {
        return;
    }
    let mut pending = std::mem::take(&mut instance.knockbacks);
    let mut moves = Vec::new();
    pending.retain_mut(|knockback| {
        if !knockback.started && knockback.starts <= now {
            knockback.started = true;
            if let Some(duration) = knockback.rush {
                crate::server::rush::sets_off(network, instance, knockback, duration);
                return true;
            }
            moves.push((*knockback, kawari::common::MoveAnimationType::KNOCKBACK));
        }
        if knockback.lands <= now {
            moves.push((*knockback, kawari::common::MoveAnimationType::empty()));
            return false;
        }
        true
    });
    instance.knockbacks = pending;
    for (knockback, flag) in moves {
        let Some(NetworkedActor::Npc {
            spawn,
            navmesh_path,
            navmesh_path_lerp,
            last_position,
            ..
        }) = instance.actors.get_mut(&knockback.actor)
        else {
            continue;
        };
        if spawn.common.health_points == 0 && knockback.kind != KnockbackKind::Thrown {
            continue;
        }
        spawn.common.position = Position(knockback.to);
        navmesh_path.clear();
        *navmesh_path_lerp = 0.0;
        *last_position = None;
        if let Some(bot) = instance.party_bots.get_mut(&knockback.actor) {
            bot.path.clear();
        }
        network.send_in_range_instance(
            knockback.actor,
            instance,
            FromServer::ActorMove(
                knockback.actor,
                Position(knockback.to),
                knockback.rotation,
                flag,
                kawari::common::MoveAnimationState::None,
                kawari::common::JumpState::NoneOrFalling,
                None,
            ),
            DestinationNetwork::ZoneClients,
        );
        // Landed off an arena one can fall off: down it goes (`brink.rs`.)
        if !flag.contains(kawari::common::MoveAnimationType::KNOCKBACK) {
            crate::server::brink::thrown_to(instance, knockback.actor, knockback.to, now);
        }
    }
}

/// Status 381, which quest battle 89's first gives himself with his action 26 (param 100, no timer): from then on
/// each of his swings that lands carries a second damage entry and an entry naming action 193, as a Paladin's under
/// the same status. Bob's Chronofoil captures 440a1109, 7e2f73f6 and 77411363 (2026-12-15): 27 of the 27 swings that
/// landed after his 26 (two more missed), none of the 10 before it; the second entry 82 to 89 to the first's 108 to 121 on a Summoner
/// and a White Mage (0.72 and 0.75 of it, the medians), 50 to 68 to 73 on a Paladin (and blocked or parried by
/// itself, five times).
pub(crate) const STATUS_SWORD_OATH: u16 = 381;
const SWORD_OATH_ACTION: u16 = 193;
const SWORD_OATH_SHARE: f32 = 0.73;

/// The second entry of a swing under status 381: `SWORD_OATH_SHARE` of the first's, after it, and the entry naming
/// action 193. Nothing for a swing that missed (retail's three misses under it had the Miss alone.)
pub(crate) fn sword_oath_swing(effects: &mut Vec<TargetEffect>) {
    let Some(TargetEffectKind::Damage {
        damage_kind,
        damage_type,
        damage_element,
        bonus_percent,
        unk3,
        unk4,
        amount,
    }) = effects.first().map(|effect| effect.0)
    else {
        return;
    };
    let first = kawari::ipc::zone::damage_amount(amount, unk3, unk4) as f32;
    // (The first's own critical hit isn't the second's: it's worked back out of it.)
    let base = if damage_kind.contains(DamageKind::CRITICAL) {
        first / NPC_CRITICAL_MULTIPLIER
    } else {
        first
    };
    let (amount, unk3, unk4) =
        kawari::ipc::zone::damage_fields((base * SWORD_OATH_SHARE).round().max(1.0) as u32);
    effects.insert(
        1,
        TargetEffect(TargetEffectKind::Damage {
            damage_kind: DamageKind::default(),
            damage_type,
            damage_element,
            bonus_percent,
            unk3,
            unk4,
            amount,
        }),
    );
    effects.insert(
        2,
        TargetEffect(TargetEffectKind::ExecuteCombo {
            sequence: 0,
            unk2: 0,
            unk3: 0,
            unk4: 0,
            unk5: 0,
            action_id: SWORD_OATH_ACTION,
        }),
    );
}

pub(crate) fn roll_npc_hit(effects: &mut Vec<TargetEffect>, scale: f32, miss_percent: u8) {
    let roll = fastrand::u8(..100);
    // (Only a hit can miss: an action that does no damage, a draw-in or a status alone, always lands. Cape Westwind's
    // helper's 28880 is the chain's pull and nothing else.)
    let hits = effects
        .iter()
        .any(|effect| matches!(effect.0, TargetEffectKind::Damage { .. }));
    // (An amount past a u16, retail's 9999999, is what it's given: it doesn't miss, isn't parried and doesn't vary.)
    let whole = effects.iter().any(|effect| {
        matches!(effect.0, TargetEffectKind::Damage { unk4, .. } if unk4 & kawari::ipc::zone::DAMAGE_PAST_U16 != 0)
    });
    if whole {
        return;
    }
    let missed = hits && roll < miss_percent;
    let parried = hits && !missed && roll < miss_percent + NPC_PARRY_PERCENT;
    if missed {
        // Nothing lands: no damage, no drain and no knockback either (Rive's misses had only the Miss.)
        effects.retain(|effect| {
            !matches!(effect.0, TargetEffectKind::Heal { unk1, .. } if unk1[4] & EFFECT_ON_SOURCE != 0)
                && !matches!(
                    effect.0,
                    TargetEffectKind::Knockback { .. } | TargetEffectKind::Attract { .. }
                )
                && tossed_by(std::slice::from_ref(effect)).is_none()
        });
        for effect in effects.iter_mut() {
            if matches!(effect.0, TargetEffectKind::Damage { .. }) {
                effect.0 = TargetEffectKind::Miss;
            }
        }
    }
    let mut dealt = 0u32;
    for effect in effects.iter_mut() {
        if let TargetEffectKind::Damage {
            amount,
            damage_kind,
            ..
        } = &mut effect.0
        {
            let variance = 1.0 + (fastrand::f32() * 2.0 - 1.0) * NPC_DAMAGE_VARIANCE;
            let mut damage = *amount as f32 * scale * variance;
            if parried {
                damage *= NPC_PARRY_MULTIPLIER;
            } else if fastrand::u8(..100) < NPC_CRITICAL_PERCENT {
                damage *= NPC_CRITICAL_MULTIPLIER;
                *damage_kind |= DamageKind::CRITICAL;
            }
            *amount = damage.round().clamp(1.0, u16::MAX as f32) as u16;
            dealt += *amount as u32;
        }
    }

    for effect in effects.iter_mut() {
        if let TargetEffectKind::Heal { unk1, amount } = &mut effect.0
            && unk1[4] & EFFECT_ON_SOURCE != 0
        {
            *amount = dealt.min(u16::MAX as u32) as u16;
        }
    }
}

/// Lands an enemy's area attack on another player (or NPC of the target's side) inside it: their damage (shown as
/// flying text, since the ActionEffect packet only carries the target), or an area heal's healing, any statuses,
/// their new HP, and for an NPC enmity on the attacker as for its target.
/// Who's in the party here, for an action on all of it (`EffectsBuilder::on_party`): the players, then the party's NPCs
/// (party bots, Duty Support members) in the order they came (their actor IDs), those still standing.
pub(crate) fn whole_party(instance: &Instance) -> Vec<ObjectId> {
    let standing = |id: &ObjectId| {
        instance
            .find_actor(*id)
            .is_some_and(|actor| actor.get_common_spawn().health_points > 0)
    };
    let mut players: Vec<ObjectId> = instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, _)| *id)
        .filter(standing)
        .collect();
    players.sort_by_key(|id| id.0);
    let mut npcs: Vec<ObjectId> = instance
        .party_bots
        .keys()
        .copied()
        .filter(standing)
        .collect();
    npcs.sort_by_key(|id| id.0);
    players.extend(npcs);
    players
}

fn hit_area_bystander(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    from_actor_id: ObjectId,
    target_id: ObjectId,
    effects: &[TargetEffect],
    flying_text: bool,
    action_id: u32,
) {
    let damage: u32 = effects
        .iter()
        .filter_map(|effect| match effect.0 {
            TargetEffectKind::Damage {
                amount, unk3, unk4, ..
            } => Some(kawari::ipc::zone::damage_amount(amount, unk3, unk4)),
            _ => None,
        })
        .sum();
    // An area heal's (see `is_heal_on_target`.)
    let healed: u32 = effects
        .iter()
        .filter_map(|effect| match effect.0 {
            TargetEffectKind::Heal { amount, .. } if is_heal_on_target(effect) => {
                Some(amount as u32)
            }
            _ => None,
        })
        .sum();
    let missed = effects
        .iter()
        .any(|effect| matches!(effect.0, TargetEffectKind::Miss));

    let held_at = instance
        .health_floors
        .get(&target_id)
        .copied()
        .unwrap_or_default();
    let Some(actor) = instance.find_actor_mut(target_id) else {
        return;
    };
    let floor = u32::from(modifiers::has_hp_floor(&status_ids(actor))).max(held_at);
    if actor.get_common_spawn().health_points == 0 {
        return;
    }
    // None on one that can't be hurt, as for its target (quest battle 60's wyvern.)
    if !matches!(
        actor,
        NetworkedActor::Npc {
            currently_invulnerable: true,
            ..
        }
    ) {
        actor.add_enmity(from_actor_id, damage);
    }
    let common_spawn = actor.get_common_spawn_mut();
    common_spawn.health_points = common_spawn
        .health_points
        .saturating_sub(damage)
        .max(floor.min(common_spawn.health_points));
    common_spawn.health_points = common_spawn
        .health_points
        .saturating_add(healed)
        .min(common_spawn.max_health_points);

    if damage > 0 {
        end_statuses_a_hit_ends(instance, target_id, action_id);
        spend_on_a_hit(&network, instance, target_id);
    }
    if damage > 0 {
        let mut network = network.lock();
        // Being hit interrupts searching something for a quest, and a quest's talk mid-scene.
        instance.interrupt_event_action(&mut network, target_id, EventActionInterruption::Hit);
        network.send_to_by_actor_id(
            target_id,
            FromServer::PlayerHit,
            DestinationNetwork::ZoneClients,
        );
        // Shown in the area attack's packet otherwise (AoeEffect8.)
        if flying_text {
            network.send_ac_in_range_inclusive_instance(
                instance,
                target_id,
                ActorControlCategory::DamageFlyingText {
                    unk1: 0,
                    amount: damage,
                    source_actor_id: from_actor_id,
                    unk4: 0,
                },
            );
        }
    }

    // (Its statuses land with its result, `execute_action`.)
    if !missed {
        toss_target(&mut network.lock(), instance, target_id, effects);
    }

    update_actor_hp_mp_after_hit(network, instance, target_id);
}
