//! When an action's results land: the statuses, barriers and ticks it gives, and the client's word that its hit is
//! home (EffectResult, EffectResultBasic), a time after its ActionEffect that is the action's own.
//!
//! Until 2026-12-29 every status was given the moment its action went off. On retail Fight or Flight's comes 0.62 s
//! after it, Disembowel's 1.65 s, Raise's offer 0.58 s, every time (`resources/data/action_landings.json`, every use in
//! Bob's Chronofoil captures; `questkit landings` makes it again), and does nothing before. The hit's damage and
//! healing are worked out as it goes off, as they were.

use std::{collections::HashMap, sync::Arc, sync::OnceLock, time::Duration};

use kawari::{
    common::ObjectId,
    ipc::zone::{
        ActionType, EffectEntry, EffectResult, ServerZoneIpcData, ServerZoneIpcSegment,
        TargetEffect, TargetEffectKind,
    },
};
use parking_lot::Mutex;
use serde::Deserialize;

use crate::{
    ClientId, FromServer,
    lua::{BarrierSpec, PeriodicSpec},
    server::{
        effect::{gain_effect_of_strength, process_effects_list},
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
        periodic::add_periodic_effect,
        task::QueuedTaskData,
    },
};

#[derive(Deserialize)]
struct Table {
    /// The medians over the actions, for one no capture has: on its user, on others.
    usual: [f32; 2],
    actions: HashMap<u32, [f32; 2]>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../resources/data/action_landings.json"
        ))
        .expect("resources/data/action_landings.json doesn't read")
    })
}

/// An item's: 0.62 s for medicine, 0.89 s for food (retail, Bob's captures of 2026-12-26 to 29: 7 and 13 of them.)
const MEDICINE: Duration = Duration::from_millis(620);
const FOOD: Duration = Duration::from_millis(890);
/// Well Fed.
const STATUS_WELL_FED: u16 = 48;

/// How long after its effect an action lands, on whoever used it or on anyone else.
pub fn after(action_type: ActionType, action: u32, on_user: bool) -> Duration {
    if action_type != ActionType::Action {
        return MEDICINE;
    }
    let table = table();
    let [own, others] = table.actions.get(&action).copied().unwrap_or(table.usual);
    Duration::from_secs_f32(if on_user { own } else { others })
}

/// A status on its way to someone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arriving {
    pub status: u16,
    /// `StatusEffects::strengths`.
    pub strength: i8,
    pub param: u16,
    pub duration: f32,
}

/// What an action gives one actor, landing together.
#[derive(Debug, Clone)]
pub struct Landing {
    /// Who used it, and the ActionEffect's global sequence, which the result names.
    pub source: ObjectId,
    pub sequence: u32,
    /// Whom the result names: the action's target, even in its user's own.
    pub target: ObjectId,
    pub statuses: Vec<Arriving>,
    /// Statuses it takes away: each is an entry with nothing in it.
    pub taken: u8,
    pub periodic: Vec<PeriodicSpec>,
    pub barriers: Vec<BarrierSpec>,
    /// It works on the dead (a raise's offer); anything else is lost on one who fell before it landed.
    pub for_the_fallen: bool,
    /// Its ActionEffect didn't show them, so each is told of as it lands (ActorControl 20, before the EffectResult):
    /// Capture's (Bob's Chronofoil capture 65d51be7.)
    pub announced: bool,
}

impl Landing {
    pub fn new(source: ObjectId, sequence: u32, target: ObjectId) -> Self {
        Self {
            source,
            sequence,
            target,
            statuses: Vec::new(),
            taken: 0,
            periodic: Vec::new(),
            barriers: Vec::new(),
            for_the_fallen: false,
            announced: false,
        }
    }

    /// The statuses among an action's effects that whoever it's aimed at gets.
    pub fn with_statuses(mut self, effects: &[TargetEffect]) -> Self {
        self.statuses = given(effects);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.statuses.is_empty()
            && self.taken == 0
            && self.periodic.is_empty()
            && self.barriers.is_empty()
    }
}

/// The statuses an action's effects give whoever it's aimed at.
pub fn given(effects: &[TargetEffect]) -> Vec<Arriving> {
    effects
        .iter()
        .filter_map(|effect| match effect.0 {
            TargetEffectKind::GainEffect {
                effect_id,
                duration,
                param,
                unk1,
                ..
            } => Some(Arriving {
                status: effect_id,
                strength: unk1 as i8,
                param,
                duration,
            }),
            _ => None,
        })
        .collect()
}

/// Sends `landing` on its way to `receiver`.
pub fn send(
    instance: &mut Instance,
    receiver: ObjectId,
    action_type: ActionType,
    action: u32,
    landing: Landing,
) {
    if landing.is_empty() {
        return;
    }
    let in_time = if landing
        .statuses
        .iter()
        .any(|given| given.status == STATUS_WELL_FED)
        && action_type == ActionType::Item
    {
        FOOD
    } else {
        after(action_type, action, receiver == landing.source)
    };
    instance.insert_task(
        ClientId::default(),
        receiver,
        in_time,
        QueuedTaskData::StatusesLand {
            landing: Box::new(landing),
        },
    );
}

/// The most of a counted status (`modifiers::COUNTED`) on its way to `target`: the next one counts on from it.
pub fn count_on_its_way(instance: &Instance, target: ObjectId, status: u16) -> u16 {
    instance
        .queued_tasks
        .iter()
        .filter(|task| task.from_actor_id == target)
        .filter_map(|task| match &task.data {
            QueuedTaskData::StatusesLand { landing } => landing
                .statuses
                .iter()
                .find(|given| given.status == status)
                .map(|given| given.param),
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

/// `landing` reaches `receiver`: its statuses, barriers and ticks begin, everyone near is told (EffectResult, with their
/// health as it is now), and their StatusEffectList follows, as retail's did.
pub fn land(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    receiver: ObjectId,
    landing: &Landing,
) {
    let Some(actor) = instance.find_actor(receiver) else {
        return;
    };
    if actor.get_common_spawn().health_points == 0 && !landing.for_the_fallen {
        return;
    }

    let mut entries = [EffectEntry::default(); 4];
    let mut count = 0;
    for given in &landing.statuses {
        let index = gain_effect_of_strength(
            network.clone(),
            ClientId::default(),
            instance,
            receiver,
            (given.status, given.strength),
            given.param,
            given.duration,
            landing.source,
            landing.announced, // (The EffectResult shows it otherwise.)
        );
        if let Some(entry) = entries.get_mut(count) {
            *entry = EffectEntry {
                index,
                id: given.status,
                param: given.param,
                duration: given.duration,
                source_actor_id: landing.source,
                ..Default::default()
            };
            count += 1;
        }
    }
    // Statuses lost: entries counted, with nothing in them.
    count = (count + landing.taken as usize).min(entries.len());

    for spec in &landing.periodic {
        add_periodic_effect(instance, receiver, landing.source, spec);
    }
    // Barriers come with the statuses, before the EffectResult that shows them (`server/barrier.rs`.)
    for spec in &landing.barriers {
        crate::server::barrier::grant_spec(instance, receiver, spec);
    }

    if count > 0 {
        let shield = crate::server::barrier::share(instance, receiver);
        let Some(actor) = instance.find_actor(receiver) else {
            return;
        };
        let common = actor.get_common_spawn();
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::EffectResult(EffectResult {
            count: 1,
            // The ActionEffect's own (retail: 6,603 of 6,838 results in Bob's 2026-10-21 capture.)
            global_sequence: landing.sequence,
            target_id: landing.target,
            health_points: common.health_points,
            max_health_points: common.max_health_points,
            resource_points: common.resource_points,
            classjob_id: common.classjob_id,
            shield,
            entry_count: count as u8,
            statuses: entries,
            ..Default::default()
        }));
        network.lock().send_in_range_inclusive_instance(
            receiver,
            instance,
            FromServer::PacketSegment(ipc, receiver),
            DestinationNetwork::ZoneClients,
        );
    }
    process_effects_list(network.clone(), instance, receiver);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seconds(action: u32, on_user: bool) -> f32 {
        after(ActionType::Action, action, on_user).as_secs_f32()
    }

    /// Retail's own times (Bob's Chronofoil captures; medians of 530, 281, 48 and 128 uses.)
    #[test]
    fn retails_times() {
        assert_eq!(seconds(20, true), 0.62); // Fight or Flight
        assert_eq!(seconds(87, true), 1.65); // Disembowel
        assert_eq!(seconds(125, false), 0.58); // Raise
        assert_eq!(seconds(124, true), 1.02); // Medica, on its user
        assert!(seconds(124, false) > seconds(124, true)); // and further off
        // One nobody recorded.
        assert_eq!(seconds(u32::MAX, true), 0.8);
        assert!(table().actions.values().flatten().all(|time| *time < 15.0));
    }
}
