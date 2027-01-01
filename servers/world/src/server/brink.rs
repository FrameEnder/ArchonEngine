//! An arena one can fall off: a round floor over nothing (`director:floor`), which a duty's director can make smaller.
//!
//! Retail's Navel (Hard) (territory 293; Bob's Chronofoil capture 4e6e5a6c of 2026-12-30): each of Titan's three
//! Geocrushes takes the floor's outer ring with it, and his Landslide throws whoever it catches 15 yalms. Two of the
//! party were thrown off after the second. Each fell (ActorMoves down at 26.7 yalms a second, 0.7 s to get to it) and,
//! 25 to 42 yalms below the floor, both on the same tick, died: ActorControl 80 with all the HP they had, Kill and
//! SetMode 2, then the player's PrepareZoning (warp type 25) at once and an ActorSetPos to the arena's middle 1.56 s
//! after, where they lay.
//!
//! The player's client falls by itself and tells where it is. The party's bots have no client: one that is thrown past
//! the edge (`action::throw_npc`, `thrown_to`), or stands on a ring that goes (`set`), falls here. Nothing else makes one
//! fall: nobody walks off, so one that's past the edge any other way was put there by the server, and is put back on it.

use std::{sync::Arc, time::Instant};

use glam::Vec3A;
use parking_lot::Mutex;

use kawari::{
    common::{CharacterMode, JumpState, MoveAnimationState, MoveAnimationType, ObjectId, Position},
    ipc::zone::{ActorControlCategory, ActorSetPos, ServerZoneIpcData, ServerZoneIpcSegment},
};

use crate::{
    FromServer,
    server::{
        actor::{NetworkedActor, kill_actor},
        director::{IN_DUTY_WARP_DELAY, warp_player_within},
        dodge::Arena,
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
    },
};

/// The floor, its edge and what's below it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Brink {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
    /// How low one has to be to be lost.
    pub lost_below: f32,
    /// Where they lie then.
    pub back: Position,
}

/// How fast one falls at the most, in yalms a second, and how soon (yalms a second, each second.)
const FALLS_AT: f32 = 26.7;
const FALLS_FASTER: f32 = 37.0;

/// One of the party's bots on its way down.
#[derive(Debug, Clone, Copy)]
pub struct Falling {
    pub actor: ObjectId,
    since: Instant,
    from: Vec3A,
    /// Lost: when it's put back on the floor.
    back_at: Option<Instant>,
}

impl Brink {
    /// Whether `at` is past the edge (its middle.)
    pub fn is_past(&self, at: Vec3A) -> bool {
        let (dx, dz) = (at.x - self.x, at.z - self.z);
        dx * dx + dz * dz > self.radius * self.radius
    }

    /// The floor the party keeps to.
    pub fn arena(&self) -> Arena {
        Arena::from_floor(&crate::server::director::ArenaFloor {
            x: self.x,
            z: self.z,
            half_x: self.radius,
            half_z: self.radius,
            round: true,
        })
    }
}

/// A spot beside someone (a place in the formation), on the instance's floor if it has one's edge: the bots that came into
/// the Navel (Hard) behind their player, 1 yalm from its edge, were put 0.6 to 1.4 yalms past it, and fell to their death
/// before he had seen the arena; three more walked there after him (Bob's mark of 2026-12-31.)
pub fn on_the_floor(brink: Option<&Brink>, spot: Vec3A) -> Vec3A {
    brink.map_or(spot, |brink| brink.arena().keep_inside(spot))
}

/// The instance's floor as its director has it. Whoever of the bots stood on what's gone of it falls.
pub fn set(instance: &mut Instance, brink: Option<Brink>, now: Instant) {
    let before = std::mem::replace(&mut instance.brink, brink);
    let (Some(before), Some(brink)) = (before, brink) else {
        return;
    };
    for (actor, at) in standing(instance) {
        if brink.is_past(at) && !before.is_past(at) {
            falls(instance, actor, at, now);
        }
    }
}

/// A bot a knockback threw has come to `to`: past the edge, it falls.
pub fn thrown_to(instance: &mut Instance, actor: ObjectId, to: Vec3A, now: Instant) {
    if instance.brink.is_some_and(|brink| brink.is_past(to))
        && standing(instance).iter().any(|(id, _)| *id == actor)
    {
        falls(instance, actor, to, now);
    }
}

fn falls(instance: &mut Instance, actor: ObjectId, from: Vec3A, now: Instant) {
    instance.falling.push(Falling {
        actor,
        since: now,
        from,
        back_at: None,
    });
}

/// The party's bots that are up, not falling and not being thrown, and where they are.
fn standing(instance: &Instance) -> Vec<(ObjectId, Vec3A)> {
    instance
        .party_bots
        .keys()
        .filter(|id| {
            !instance.falling.iter().any(|falling| falling.actor == **id)
                && !instance
                    .knockbacks
                    .iter()
                    .any(|thrown| thrown.actor == **id)
        })
        .filter_map(|id| match instance.actors.get(id)? {
            NetworkedActor::Npc { spawn, .. } if spawn.common.health_points > 0 => {
                Some((*id, spawn.common.position.0))
            }
            _ => None,
        })
        .collect()
}

/// How far down one is `seconds` after they began to fall.
pub fn fallen(seconds: f32) -> f32 {
    let to_full = FALLS_AT / FALLS_FASTER;
    if seconds <= to_full {
        0.5 * FALLS_FASTER * seconds * seconds
    } else {
        0.5 * FALLS_FASTER * to_full * to_full + FALLS_AT * (seconds - to_full)
    }
}

/// A player's client said where they are: below the floor's depth, they're lost.
pub fn player_moved(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    position: Position,
) {
    let Some(brink) = instance.brink else {
        return;
    };
    if position.0.y < brink.lost_below && is_up(instance, actor_id) {
        lost(network, instance, actor_id);
        warp_player_within(instance, &mut network.lock(), actor_id, brink.back, 0.0);
    }
}

fn is_up(instance: &Instance, actor_id: ObjectId) -> bool {
    instance.find_actor(actor_id).is_some_and(|actor| {
        let common = actor.get_common_spawn();
        common.health_points > 0 && common.mode != CharacterMode::Dead
    })
}

/// All they had goes (ActorControl 80), and they die.
fn lost(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance, actor_id: ObjectId) {
    let Some(actor) = instance.find_actor_mut(actor_id) else {
        return;
    };
    let common = actor.get_common_spawn_mut();
    let amount = std::mem::take(&mut common.health_points);
    tracing::info!("{actor_id} fell off the arena, with {amount} HP");
    network.lock().send_in_range_inclusive_instance(
        actor_id,
        instance,
        FromServer::ActorControl(actor_id, ActorControlCategory::DamageEffect { amount }),
        DestinationNetwork::ZoneClients,
    );
    kill_actor(network.clone(), instance, actor_id);
}

/// The party's bots that fall, and those lost put back in the middle. One past the edge that neither was thrown there nor
/// stood on a ring that went is put on the floor: Bob's marks of 2026-12-31 and 2027-01-01 in the Navel (Hard), four of
/// his seven bots dead as he came in, put past the edge as they were spawned.
pub fn update(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance, now: Instant) {
    let Some(brink) = instance.brink else {
        instance.falling.clear();
        return;
    };
    for (actor, at) in standing(instance) {
        if !brink.is_past(at) {
            continue;
        }
        let on = on_the_floor(Some(&brink), at);
        tracing::warn!(
            "Party bot {actor} was past the arena's edge at {at} with nothing to throw it there; put at {on}"
        );
        put_back(network, instance, actor, Position(on));
    }
    if instance.falling.is_empty() {
        return;
    }
    let mut falling = std::mem::take(&mut instance.falling);
    falling.retain_mut(|one| {
        if let Some(back_at) = one.back_at {
            if back_at > now {
                return true;
            }
            put_back(network, instance, one.actor, brink.back);
            return false;
        }
        let seconds = now.saturating_duration_since(one.since).as_secs_f32();
        let at = one.from - Vec3A::Y * fallen(seconds);
        instance
            .busy_npcs
            .insert(one.actor, now + IN_DUTY_WARP_DELAY);
        if !place(network, instance, one.actor, at) {
            return false;
        }
        if at.y < brink.lost_below {
            lost(network, instance, one.actor);
            one.back_at = Some(now + IN_DUTY_WARP_DELAY);
        }
        true
    });
    instance.falling = falling;
}

/// Where a falling bot is now, told to everyone. False if it's gone.
fn place(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor: ObjectId,
    at: Vec3A,
) -> bool {
    let Some(NetworkedActor::Npc {
        spawn,
        navmesh_path,
        navmesh_path_lerp,
        last_position,
        ..
    }) = instance.actors.get_mut(&actor)
    else {
        return false;
    };
    spawn.common.position = Position(at);
    let rotation = spawn.common.rotation;
    navmesh_path.clear();
    *navmesh_path_lerp = 0.0;
    *last_position = None;
    if let Some(bot) = instance.party_bots.get_mut(&actor) {
        bot.path.clear();
    }
    network.lock().send_in_range_instance(
        actor,
        instance,
        FromServer::ActorMove(
            actor,
            Position(at),
            rotation,
            MoveAnimationType::empty(),
            MoveAnimationState::None,
            JumpState::NoneOrFalling,
            None,
        ),
        DestinationNetwork::ZoneClients,
    );
    true
}

fn put_back(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor: ObjectId,
    back: Position,
) {
    let Some(found) = instance.find_actor_mut(actor) else {
        return;
    };
    let common = found.get_common_spawn_mut();
    common.position = back;
    let segment = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorSetPos(ActorSetPos {
        position: back,
        rotation: common.rotation,
        warp_type: kawari::common::WarpType::Event,
        arg: 2,
        ..Default::default()
    }));
    network.lock().send_in_range_instance(
        actor,
        instance,
        FromServer::PacketSegment(segment, actor),
        DestinationNetwork::ZoneClients,
    );
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::server::test_world::{TestWorld, control_from};

    /// Bob's mark of 2026-12-31 in the Navel (Hard): "I just spawned in with my bot party dead in the middle of the arena
    /// before they was revived". He comes in at (0, 24), the floor's edge at 25, and the places behind him were past it.
    #[test]
    fn the_party_comes_in_on_the_floor() {
        use crate::server::party_bot::spots_beside;
        let mut world = TestWorld::new();
        let player = world.player(1, [0.0, 0.0, 24.0]);
        let places = [(-1.5, -2.0), (-2.4, 0.7), (-1.5, 1.9), (-2.4, -0.7)];
        let bots: Vec<ObjectId> = (0..4)
            .map(|n| world.player_npc(100 + n, player, [n as f32 - 2.0, 0.0, 26.4]))
            .collect();
        for (bot, place) in bots.iter().zip(places) {
            world.instance.party_bots.get_mut(bot).unwrap().diamond = Some(place);
        }
        // In before their director said what floor it is, or after: they're put on it, not left to fall.
        let now = Instant::now();
        set(&mut world.instance, Some(navel(25.0)), now);
        for tick in 0..8 {
            update(
                &world.network,
                &mut world.instance,
                now + Duration::from_millis(500 * tick),
            );
        }
        for bot in &bots {
            assert_eq!(hp(&world, *bot), 1500);
        }
        // And every place beside him is on it, each its own.
        let spots = spots_beside(
            &world.instance,
            player,
            Vec3A::new(0.0, 0.0, 24.0),
            -std::f32::consts::PI,
        );
        assert_eq!(spots.len(), 4);
        for (index, (_, spot)) in spots.iter().enumerate() {
            assert!(!navel(25.0).is_past(*spot), "{spot}");
            for (_, other) in &spots[..index] {
                assert!(spot.distance(*other) > 0.5);
            }
        }
        // A ring that goes later takes whoever stands on it, as before.
        set(&mut world.instance, Some(navel(20.0)), now);
        update(&world.network, &mut world.instance, now);
        assert_eq!(world.instance.falling.len(), 4);
    }

    fn navel(radius: f32) -> Brink {
        Brink {
            x: 0.0,
            z: 0.0,
            radius,
            lost_below: -30.0,
            back: Position(Vec3A::ZERO),
        }
    }

    fn hp(world: &TestWorld, id: ObjectId) -> u32 {
        world
            .instance
            .find_actor(id)
            .map(|actor| actor.get_common_spawn().health_points)
            .unwrap_or_default()
    }

    /// Bob in capture 4e6e5a6c: thrown off by a Landslide, at -24.95 half a second before he was lost, at -33.38 as he
    /// was. All the HP he had, then where he lies.
    #[test]
    fn who_falls_off_the_arena_is_lost_and_lies_in_its_middle() {
        let mut world = TestWorld::new();
        let player = world.player(1, [18.4, 0.0, 9.7]);
        world.instance.brink = Some(navel(20.0));
        let network = world.network.clone();
        for y in [-0.1, -8.3, -24.95] {
            player_moved(
                &network,
                &mut world.instance,
                player,
                Position(Vec3A::new(21.3, y, 11.4)),
            );
            assert!(hp(&world, player) > 0);
        }
        let had = hp(&world, player);
        world.sent(player);
        player_moved(
            &network,
            &mut world.instance,
            player,
            Position(Vec3A::new(21.3, -33.38, 11.4)),
        );
        assert_eq!(hp(&world, player), 0);
        let sent = world.sent(player);
        assert!(sent.iter().any(|message| control_from(message, player, |category| {
            matches!(category, ActorControlCategory::DamageEffect { amount } if *amount == had)
        })));
        // Once: he tells where he falls on for another second and a half.
        player_moved(
            &network,
            &mut world.instance,
            player,
            Position(Vec3A::new(21.3, -50.0, 11.4)),
        );
        assert!(!world.sent(player).iter().any(|message| control_from(
            message,
            player,
            |category| { matches!(category, ActorControlCategory::DamageEffect { .. }) }
        )));
    }

    /// A bot on the ring a Geocrush takes falls as retail's other one did (-36.7 yalms 1.8 s on), and is put back in the
    /// middle; one on what's left stays.
    #[test]
    fn a_bot_on_a_ring_that_goes_falls() {
        let mut world = TestWorld::new();
        let player = world.player(1, [0.0, 0.0, 0.0]);
        let out = world.player_npc(2, player, [0.0, 0.0, 22.0]);
        let inside = world.player_npc(3, player, [0.0, 0.0, 19.0]);
        let network = world.network.clone();
        let start = Instant::now();
        set(&mut world.instance, Some(navel(23.0)), start);
        update(&network, &mut world.instance, start);
        assert!(world.instance.falling.is_empty());
        set(&mut world.instance, Some(navel(20.0)), start);
        let mut lost_at = None;
        for tick in 0..90 {
            let now = start + Duration::from_millis(50 * tick);
            update(&network, &mut world.instance, now);
            if hp(&world, out) == 0 && lost_at.is_none() {
                lost_at = Some(0.05 * tick as f32);
            }
        }
        let lost_at = lost_at.expect("it was lost");
        assert!((1.4..1.7).contains(&lost_at), "{lost_at}");
        assert!(hp(&world, inside) > 0);
        assert_eq!(
            world.instance.find_actor(out).unwrap().position().0,
            Vec3A::ZERO
        );
        assert!(world.instance.falling.is_empty());
        assert!((fallen(1.72) - 36.7).abs() < 1.5);
    }
    /// A bot a Landslide throws past the edge falls; one thrown short of it doesn't.
    #[test]
    fn a_bot_thrown_off_falls() {
        let mut world = TestWorld::new();
        let player = world.player(1, [0.0, 0.0, 0.0]);
        let off = world.player_npc(2, player, [0.0, 0.0, 21.0]);
        let on = world.player_npc(3, player, [0.0, 0.0, 19.0]);
        let now = Instant::now();
        set(&mut world.instance, Some(navel(20.0)), now);
        thrown_to(&mut world.instance, off, Vec3A::new(0.0, 0.0, 21.0), now);
        thrown_to(&mut world.instance, on, Vec3A::new(0.0, 0.0, 19.0), now);
        update(
            &world.network,
            &mut world.instance,
            now + Duration::from_secs(2),
        );
        assert_eq!(hp(&world, off), 0);
        assert_eq!(hp(&world, on), 1500);
    }
}
