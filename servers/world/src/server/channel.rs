//! Statuses held only while their bearer stands still and does nothing: Meditate, Flamethrower, Passage of Arms,
//! Collective Unconscious, Improvisation, Ten Chi Jin, Anatman and others. Moving, turning or using another action ends
//! them ("Effect ends upon using another action or moving (including facing a different direction)", their tooltips.)
//! Which they are is in the game's data: the Status sheet's Flags are 27 for those 28 and no other.
//!
//! Until 2026-12-29 nothing ended them but time.

use std::sync::Arc;

use kawari::common::ObjectId;
use parking_lot::Mutex;

use crate::server::{
    actor::NetworkedActor, effect::lose_effect_instance, instance::Instance, network::NetworkState,
    task::QueuedTaskData,
};

/// The Status sheet's Flags of a status that has to be held.
pub const HELD_FLAGS: u8 = 27;

/// Ten Chi Jin's: the mudras it is there for don't end it (`TenChiJin`'s scripts count them), moving does.
const TEN_CHI_JIN: u16 = 1186;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BrokenBy {
    Moving,
    Acting,
}

/// `actor` moved, turned or acted: what it was holding (`held` says which statuses are) ends, and what's still on its
/// way (`landings.rs`) doesn't come.
pub fn break_off(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor: ObjectId,
    by: BrokenBy,
    mut held: impl FnMut(u16) -> bool,
) {
    let mut ends = |status: u16| held(status) && !(by == BrokenBy::Acting && status == TEN_CHI_JIN);
    for task in &mut instance.queued_tasks {
        if task.from_actor_id == actor
            && let QueuedTaskData::StatusesLand { landing } = &mut task.data
        {
            landing.statuses.retain(|given| !ends(given.status));
        }
    }
    let ending: Vec<u16> = instance
        .find_actor(actor)
        .and_then(NetworkedActor::status_effects)
        .map(|effects| effects.ids().filter(|status| ends(*status)).collect())
        .unwrap_or_default();
    for status in ending {
        lose_effect_instance(network.clone(), instance, actor, status);
    }
}
