//! An NPC's action that takes it to its target (`TargetEffectKind::RushToTarget`): BNpcBase 3509's 3086 in The Reason
//! Roaille's quest battle, from 24 yalms off. Retail's six (Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of
//! 2026-12-25): the ActionEffect; 0.63 s later `NpcRush` with the way it faces, where to and how long; an ActorMove to
//! the same spot 0.1 s after that time was up. It stopped 2.5 yalms short of its target's middle and went the rest at
//! the Attract row's speed: 20.0 yalms in 1.33 s and 11.7 in 0.78 s at row 51's 15 yalms a second.

use std::time::{Duration, Instant};

use glam::Vec3A;
use kawari::{
    common::{ObjectId, Position},
    ipc::zone::{ServerZoneIpcData, ServerZoneIpcSegment, TargetEffect, TargetEffectKind},
};

use crate::{
    FromServer,
    gamedata::{Attract, GameData},
    server::{
        action::{Knockback, KnockbackKind},
        actor::NetworkedActor,
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
    },
};

/// From the action's effect to `NpcRush` (0.63 s, six of six.)
const SETS_OFF_AFTER: Duration = Duration::from_millis(630);
/// From the rush's end to the ActorMove (0.1 s.)
const MOVES_AFTER: Duration = Duration::from_millis(100);
/// How far short of its target's middle it stops (2.50, 2.51, 2.45, 2.51, 2.44 and 2.42 yalms.)
const SHORT_OF: f32 = 2.5;

/// Where someone at `from` ends up rushing to `target` by an Attract row, and how many seconds it takes; nowhere if
/// they're beside them already.
pub fn rush(from: Vec3A, target: Vec3A, attract: Attract) -> Option<(Vec3A, f32)> {
    let way = Vec3A::new(target.x - from.x, 0.0, target.z - from.z);
    let distance = way.length();
    let goes = (distance - SHORT_OF).min(attract.max_distance);
    if goes <= 0.0 || attract.speed <= 0.0 {
        return None;
    }
    let mut to = from + way * (goes / distance);
    // (On its target's height when it gets there; the ground settles the rest.)
    to.y = from.y + (target.y - from.y) * (goes / (distance - SHORT_OF));
    Some((to, goes / attract.speed))
}

/// Starts the rush an NPC's action takes it on, if any of its `effects` does.
pub fn rush_to_target(
    instance: &mut Instance,
    game_data: &mut GameData,
    actor_id: ObjectId,
    target_id: ObjectId,
    effects: &[TargetEffect],
) {
    let Some(row) = effects.iter().find_map(|effect| match effect.0 {
        TargetEffectKind::RushToTarget { attract_id, .. } => Some(attract_id),
        _ => None,
    }) else {
        return;
    };
    let Some(attract) = game_data.get_attract(row) else {
        return;
    };
    begin(instance, actor_id, target_id, attract, Instant::now());
}

pub(crate) fn begin(
    instance: &mut Instance,
    actor_id: ObjectId,
    target_id: ObjectId,
    attract: Attract,
    now: Instant,
) {
    let place = |id: ObjectId| instance.find_actor(id).map(|actor| actor.position().0);
    let (Some(from), Some(target)) = (place(actor_id), place(target_id)) else {
        return;
    };
    let Some((mut to, duration)) = rush(from, target, attract) else {
        return;
    };
    if let Some(collision) = &instance.collision {
        to = collision.settle(to);
    }
    let rotation = f32::atan2(target.x - from.x, target.z - from.z);
    let starts = now + SETS_OFF_AFTER;
    let lands = starts + Duration::from_secs_f32(duration) + MOVES_AFTER;
    // It goes nowhere else from now on: its walk is set aside.
    stands_still(instance, actor_id);
    instance.knockbacks.push(Knockback {
        actor: actor_id,
        starts,
        lands,
        to,
        rotation,
        started: false,
        rush: Some(duration),
        kind: KnockbackKind::Rush,
    });
    instance.busy_npcs.insert(actor_id, lands);
}

/// Its walk is set aside, and whatever else was moving it.
fn stands_still(instance: &mut Instance, actor_id: ObjectId) {
    if let Some(NetworkedActor::Npc {
        navmesh_path,
        navmesh_path_lerp,
        ..
    }) = instance.actors.get_mut(&actor_id)
    {
        navmesh_path.clear();
        *navmesh_path_lerp = 0.0;
    }
    instance
        .knockbacks
        .retain(|pending| pending.actor != actor_id);
}

/// Tells everyone round it that it's off (`action::update_knockbacks`, which lands it.)
pub fn sets_off(
    network: &mut NetworkState,
    instance: &Instance,
    rushing: &Knockback,
    duration: f32,
) {
    // (One thrown goes though the hit was its last, as it falls.)
    let thrown = rushing.kind == KnockbackKind::Thrown;
    if !matches!(instance.actors.get(&rushing.actor),
        Some(NetworkedActor::Npc { spawn, .. }) if thrown || spawn.common.health_points > 0)
    {
        return;
    }
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::NpcRush {
        rotation: rushing.rotation,
        duration,
        // (2 on every rush, 0 on the one throw.)
        unk1: if thrown { 0 } else { 2 },
        position: Position(rushing.to),
    });
    network.send_in_range_instance(
        rushing.actor,
        instance,
        FromServer::PacketSegment(ipc, rushing.actor),
        DestinationNetwork::ZoneClients,
    );
}
