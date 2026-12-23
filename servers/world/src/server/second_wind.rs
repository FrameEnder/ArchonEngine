//! Duty Support's second wind: having lost to a boss with Duty Support, the player is caught the next time they'd fall
//! to it. Retail (Bob's Chronofoil captures: fourteen falls caught in 075f502a, 1cefedf4, 6320ae56, 650dbfd8, b8432613
//! and 44b21690, in five duties; never in a Duty Finder party):
//!
//! * as a boss the party has wiped at is pulled again, status 2954 on the player, in the pull's own instant, its param
//!   how many times it catches them: as many as the wipes at that boss so far (1 at the second pull, 2 at the third;
//!   another boss starts from none);
//! * a hit that would fell them leaves them at 1 HP: 0.8 s after it status 2955 (param 11949, 6 s) and log 9463, one
//!   less of 2954 (off as the last goes), the player held where they are (the conditions of a status that stops them,
//!   still targetable);
//! * while it lasts two heals of half their HP (ActorControl 1540, 2095 each to 4191 HP), 2.1 and 5.1 s in; at its end
//!   they're whole, with status 418 (Transcendent) for 6 s or until they act;
//! * as the boss falls, 2954 goes.
//!
//! That nothing hurts them under 2955 is taken from its being a rescue: nothing hit anyone then in the captures.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use kawari::{
    common::{HandlerType, ObjectId},
    ipc::zone::ActorControlCategory,
};
use parking_lot::Mutex;

use crate::{
    ClientId, FromServer,
    server::{
        action::STATUS_RAISED,
        actor::{NetworkedActor, update_actor_hp_mp},
        effect::{gain_effect_instance, lose_effect_instance},
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
    },
};

/// The status that will catch them, and the one they're caught with.
pub const SECOND_WIND: u16 = 2954;
pub const CAUGHT: u16 = 2955;
/// Retail's param for the second, every time.
const CAUGHT_PARAM: u16 = 11949;
const CAUGHT_SECONDS: f32 = 6.0;
const CAUGHT_LOG: u32 = 9463;
/// From the hit to the status.
const CAUGHT_AFTER: Duration = Duration::from_millis(800);
/// From the status to each heal of half their HP.
const HEALS_AFTER: [Duration; 2] = [Duration::from_millis(2130), Duration::from_millis(5150)];
/// Transcendent after it.
const RAISED_SECONDS: f32 = 6.0;

/// A player caught: when, and how far it has got (0: hit; 1: the status on; 2 and 3: healed once, twice.)
#[derive(Debug, Clone, Copy)]
pub struct Caught {
    hit: Instant,
    stage: u8,
}

/// An instance's second winds.
#[derive(Debug, Default)]
pub struct SecondWinds {
    /// The wipes so far at each boss (layout ID.)
    wipes: HashMap<u32, u16>,
    /// The bosses whose fight has given it already.
    given: HashSet<u32>,
    caught: HashMap<ObjectId, Caught>,
}

/// Only with Duty Support: the party's NPCs are retail's members.
fn has_duty_support(instance: &Instance) -> bool {
    instance
        .content_handler_id()
        .is_some_and(|id| id.handler_type() == HandlerType::InstanceContent)
        && instance
            .party_bots
            .values()
            .any(|bot| bot.party_npc.is_some())
}

fn players(instance: &Instance) -> Vec<ObjectId> {
    instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, _)| *id)
        .collect()
}

fn param_of(instance: &Instance, player: ObjectId) -> Option<u16> {
    instance
        .find_actor(player)?
        .status_effects()?
        .data()
        .iter()
        .find(|effect| effect.effect_id == SECOND_WIND)
        .map(|effect| effect.param)
}

/// The bosses being fought, by layout ID.
fn fought(instance: &Instance) -> Vec<u32> {
    instance
        .directors
        .first()
        .map(|director| director.layouts_fought().collect())
        .unwrap_or_default()
}

/// The party wiped: one more for each boss it was fighting, and what they had for this fight goes.
pub fn wiped(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance) {
    let bosses = if has_duty_support(instance) {
        fought(instance)
    } else {
        Vec::new()
    };
    lost_to(network, instance, &bosses);
}

pub(crate) fn lost_to(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance, bosses: &[u32]) {
    for boss in bosses {
        *instance.second_winds.wipes.entry(*boss).or_default() += 1;
    }
    instance.second_winds.given.clear();
    instance.second_winds.caught.clear();
    take_away(network, instance);
}

fn take_away(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance) {
    for player in players(instance) {
        if param_of(instance, player).is_some() {
            lose_effect_instance(network.clone(), instance, player, SECOND_WIND);
        }
    }
}

/// Whether someone whose health ran out is caught instead of falling: at 1 HP for the rest of `tick`.
pub fn catches(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    player: ObjectId,
    now: Instant,
) -> bool {
    let already = instance.second_winds.caught.contains_key(&player);
    if !already && param_of(instance, player).is_none() {
        return false;
    }
    let Some(actor @ NetworkedActor::Player { .. }) = instance.find_actor_mut(player) else {
        return false;
    };
    actor.get_common_spawn_mut().health_points = 1;
    if !already {
        instance
            .second_winds
            .caught
            .insert(player, Caught { hit: now, stage: 0 });
        tracing::info!("Second wind: {player} would have fallen, and is caught");
    }
    update_actor_hp_mp(network.clone(), instance, player);
    true
}

/// Every tick: given as a boss lost to is pulled, taken away as its fight is over, and whoever is caught seen through.
pub fn tick(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance, now: Instant) {
    let bosses = fought(instance);
    follow(network, instance, &bosses, now);
}

pub(crate) fn follow(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    fought: &[u32],
    now: Instant,
) {
    for boss in fought {
        let Some(wipes) = instance.second_winds.wipes.get(boss).copied() else {
            continue;
        };
        if instance.party_wipe.is_none() && instance.second_winds.given.insert(*boss) {
            for player in players(instance) {
                give(network, instance, player, SECOND_WIND, wipes, 0.0);
            }
        }
    }
    let was = instance.second_winds.given.len();
    instance
        .second_winds
        .given
        .retain(|boss| fought.contains(boss));
    if was > 0 && instance.second_winds.given.is_empty() {
        take_away(network, instance);
    }

    let caught: Vec<(ObjectId, Caught)> = instance
        .second_winds
        .caught
        .iter()
        .map(|(id, caught)| (*id, *caught))
        .collect();
    for (player, mut state) in caught {
        if instance.find_actor(player).is_none() {
            instance.second_winds.caught.remove(&player);
            continue;
        }
        let since = now.duration_since(state.hit);
        if state.stage == 0 && since >= CAUGHT_AFTER {
            state.stage = 1;
            let left = param_of(instance, player).unwrap_or(1).saturating_sub(1);
            network.lock().send_to_by_actor_id(
                player,
                FromServer::ActorControlSelf(ActorControlCategory::LogMessagePlayer {
                    log_message: CAUGHT_LOG,
                    param1: 0,
                    param2: 0,
                    param3: 0,
                    param4: 0,
                    param5: 0,
                }),
                DestinationNetwork::ZoneClients,
            );
            give(
                network,
                instance,
                player,
                CAUGHT,
                CAUGHT_PARAM,
                CAUGHT_SECONDS,
            );
            if left == 0 {
                lose_effect_instance(network.clone(), instance, player, SECOND_WIND);
            } else if let Some(effects) = instance
                .find_actor_mut(player)
                .and_then(|actor| actor.status_effects_mut())
            {
                // (Retail said nothing of the one spent while more were left.)
                effects.add(SECOND_WIND, left, 0.0, ObjectId::default());
            }
        }
        for (heal, after) in HEALS_AFTER.iter().enumerate() {
            if state.stage == heal as u8 + 1 && since >= CAUGHT_AFTER + *after {
                state.stage += 1;
                let half = heal_to(instance, player, 0.5);
                network.lock().send_ac_in_range_inclusive_instance(
                    instance,
                    player,
                    ActorControlCategory::HotDot {
                        status_id: 0,
                        amount: half,
                        source_actor_id: ObjectId::default(),
                        critical: 0,
                    },
                );
                update_actor_hp_mp(network.clone(), instance, player);
            }
        }
        if state.stage == 3 && since >= CAUGHT_AFTER + Duration::from_secs_f32(CAUGHT_SECONDS) {
            instance.second_winds.caught.remove(&player);
            heal_to(instance, player, 1.0);
            give(network, instance, player, STATUS_RAISED, 0, RAISED_SECONDS);
            lose_effect_instance(network.clone(), instance, player, CAUGHT);
            update_actor_hp_mp(network.clone(), instance, player);
            continue;
        }
        instance.second_winds.caught.insert(player, state);
    }
}

fn give(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    player: ObjectId,
    status: u16,
    param: u16,
    seconds: f32,
) {
    gain_effect_instance(
        network.clone(),
        ClientId::default(),
        instance,
        player,
        status,
        param,
        seconds,
        ObjectId::default(),
        true,
    );
}

/// Heals a player by a share of their HP; how much that is.
fn heal_to(instance: &mut Instance, player: ObjectId, share: f32) -> u32 {
    let Some(actor) = instance.find_actor_mut(player) else {
        return 0;
    };
    let common = actor.get_common_spawn_mut();
    let amount = (common.max_health_points as f32 * share) as u32;
    common.health_points = (common.health_points + amount).min(common.max_health_points);
    amount
}
