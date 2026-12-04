//! Quest escorts: a quest's own battle NPC that walks behind the player who brought it out, never fights, and stands
//! where it is while something is after it (`player:spawn_quest_escort`).
//!
//! Retail's, from You Have Selected Regicide's (quest 1190, BNpcBase 2482, layout 4515258: battalion 0, 3883 HP) in
//! Bob's Chronofoil capture a6893e03 (visit 0.9, two goes: it fell in the first) and Connor's af05916c (visit 0.45):
//!
//! * **It comes** where its layout object stands and waits 5.7 to 5.9 s; then its first line (NpcYell) with ActorControl
//!   31 `[0]`, and it goes after its owner.
//! * **It follows** at 6.0 yalms a second (an ActorMove every 0.31 s) until it's 2.8 yalms from them, and stands. It
//!   looks again every 1.95 s (every one of 36 stretches it stood out of a fight was 1.9 to 2.0 s or a multiple) and
//!   goes on when they're further (it set off at 4.8 to 8.7 yalms; never at 3.5 or less.) It kept on at 38 yalms, the
//!   furthest either player got: nothing recorded makes it give up.
//! * **Its lines** out of a fight come every 10.0 to 11.8 s: the first again, the second after the first, then the
//!   first or the third (after 1937: 1939 every time, 12 of 12; after 1939: 1937 seven times, 1938 four); the "far"
//!   line instead when its owner is over 19 yalms off (1940 at 19.0, 20.3 and 24.7 yalms, never under 11.1.)
//! * **Something after it** (whoever a quest brings out while it's there goes for it first: all 16 ambushers' first
//!   hits were on it): ToggleWeapon `[1, 1, 0]`, SetBattle `[1]` and SetTarget none, ActionTimeline 768 0.08 s later
//!   and its "ambushed" line 0.58 s after that; then every 8.64 s ActionTimeline 954 and, 0.58 s later, the next of its
//!   fight lines in turn. It doesn't move and doesn't hit back. It began so 0.7 s before the first hit landed, so it's
//!   by who is after it, not by being hit.
//! * **Nothing after it any more** (the Kill of the last, whoever they were fighting by then): ToggleWeapon
//!   `[0, 1, 1]`, SetBattle `[0]`, and 0.05 s later its first line with ActorControl 31 again; it follows on.
//! * **It falls**: Kill, SetMode dead, Defeated by whoever felled it, the quest's LogMessage to its owner (the
//!   script's), DeadFadeOut 8.0 s after the Kill. What was after it turned on its owner 4.5 s later.
//! * **It's where it was going** (the quest moves on: 1190's scene 9 at the barrier threshold, with it 1.6 and 2.8
//!   yalms from its owner): ActorControl 607 (FadeOut) `[itself, 1, 0, 100]` with the quest's new sequence, ActorControl
//!   105 `[0, 0, 0, 0]` 1.02 and 1.03 s later, and it was last seen 0.1 and 0.36 s after that. (Bob's said its first
//!   line 0.08 s before the fade and Connor's nothing: not built, one of two.)

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use glam::Vec3A;
use parking_lot::Mutex;

use kawari::{
    common::{
        JumpState, MoveAnimationState, MoveAnimationType, ObjectId, ObjectTypeId, ObjectTypeKind,
        Position,
    },
    ipc::zone::{ActorControlCategory, ServerZoneIpcData, ServerZoneIpcSegment},
};

use crate::{
    FromServer, GameData,
    common::EscortLines,
    server::{
        actor::{NetworkedActor, NpcState},
        follow::Breadcrumbs,
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
    },
};

/// How long it stands where it came before its first line.
const SETS_OFF_AFTER: Duration = Duration::from_millis(5800);
/// How near its owner it stops, how often it looks again once stopped, and how far they must be for it to go on.
pub const STOPS_AT: f32 = 2.8;
const LOOKS_EVERY: Duration = Duration::from_millis(1950);
const GOES_ON_BEYOND: f32 = 4.0;
/// Its lines out of a fight, and how far off its owner is for the "far" one.
const LINE_EVERY: Duration = Duration::from_millis(10500);
const FAR: f32 = 19.0;
/// In a fight: the ActionTimeline after its controls, each line after its ActionTimeline, and the next ones.
const TIMELINE_AFTER: Duration = Duration::from_millis(80);
const LINE_AFTER_TIMELINE: Duration = Duration::from_millis(580);
const FIGHT_LINE_EVERY: Duration = Duration::from_millis(8640);
/// The unnamed ActorControl with its first line as it sets off, `[0]`.
const CONTROL_SETS_OFF: u32 = 31;
/// Sent away: the unnamed ActorControl `[0, 0, 0, 0]` after its FadeOut, and when it's gone.
const CONTROL_LEAVES: u32 = 105;
const LEAVES_AFTER_FADE: Duration = Duration::from_millis(1020);
const GONE_AFTER_FADE: Duration = Duration::from_millis(1120);
/// How far it moves between the times its owner's connection hears where it is (`FromServer::QuestEscortAt`.)
const TOLD_EVERY: f32 = 0.5;

#[derive(Debug, Clone, PartialEq)]
enum Phase {
    /// Just come: standing until then.
    Waiting(Instant),
    /// Standing near its owner (or waiting for them to be further off.)
    Standing,
    /// Going after its owner.
    Following,
    /// Something is after it: since when, and how many of its fight lines have come.
    Beset(Instant, u32),
}

#[derive(Debug, Clone)]
enum Later {
    Timeline(u32),
    Line(u32),
}

/// An escort that is out (`Instance::escorts`, by its actor.)
#[derive(Debug, Clone)]
pub struct Escort {
    pub owner: ObjectId,
    pub layout_id: u32,
    lines: EscortLines,
    phase: Phase,
    looks_at: Instant,
    line_at: Instant,
    /// Which of `lines.follow` it said last.
    last_line: usize,
    /// Its owner's way, as far as it hasn't walked it (`server/follow.rs`), and when it last took a step.
    way: Breadcrumbs,
    stepped_at: Instant,
    later: Vec<(Instant, Later)>,
    /// Where its owner's connection last heard it was.
    told_at: Option<Vec3A>,
    /// Sent away (`dismiss`): since when, and whether its ActorControl 105 has come.
    leaving: Option<(Instant, bool)>,
}

impl Escort {
    pub fn new(owner: ObjectId, layout_id: u32, lines: EscortLines, now: Instant) -> Self {
        Self {
            owner,
            layout_id,
            lines,
            phase: Phase::Waiting(now + SETS_OFF_AFTER),
            looks_at: now,
            line_at: now,
            last_line: 0,
            way: Breadcrumbs::default(),
            stepped_at: now,
            later: Vec::new(),
            told_at: None,
            leaving: None,
        }
    }

    /// The next of its lines out of a fight: the first after any other but the second, after which the first or the
    /// third; `roll` picks between two.
    fn next_line(&mut self, far: bool, roll: bool) -> Option<u32> {
        if far && self.lines.far != 0 {
            return Some(self.lines.far);
        }
        let count = self.lines.follow.len();
        if count == 0 {
            return None;
        }
        let next = match (self.last_line, count) {
            (_, 1) => 0,
            (0, _) => 1,
            (1, 2) => 0,
            (1, _) => {
                if roll {
                    0
                } else {
                    2
                }
            }
            (_, _) => {
                if roll {
                    0
                } else {
                    1
                }
            }
        };
        self.last_line = next;
        Some(self.lines.follow[next])
    }
}

/// The escort this player has out here, if any (one sent away is out no more.)
pub fn of(instance: &Instance, owner: ObjectId) -> Option<ObjectId> {
    instance
        .escorts
        .iter()
        .find(|(_, escort)| escort.owner == owner && escort.leaving.is_none())
        .map(|(id, _)| *id)
}

fn flat_distance(a: Vec3A, b: Vec3A) -> f32 {
    ((a.x - b.x).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

/// Who a line is said as (the NpcYell row's name), from the game's data.
type Names<'a> = &'a mut dyn FnMut(u32) -> u32;

fn say(
    network: &mut NetworkState,
    names: Names,
    instance: &Instance,
    actor_id: ObjectId,
    npc_yell_id: u32,
) {
    if npc_yell_id == 0 {
        return;
    }
    // Under the row's name, or its own when the row has none (1190's rows have none; retail sent its escort's
    // BNpcName, 2359, with each.)
    let name_id = match names(npc_yell_id) {
        0 => match instance.find_actor(actor_id) {
            Some(NetworkedActor::Npc { spawn, .. }) => spawn.common.name_id,
            _ => 0,
        },
        name_id => name_id,
    };
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::NpcYell {
        object_id: ObjectTypeId {
            object_id: actor_id,
            object_type: ObjectTypeKind::None,
        },
        name_id,
        npc_yell_id,
        param1: 0,
        param2: 0,
        param3: 0,
        param4: 0,
    });
    network.send_in_range_instance(
        actor_id,
        instance,
        FromServer::PacketSegment(ipc, actor_id),
        DestinationNetwork::ZoneClients,
    );
}

fn control(
    network: &mut NetworkState,
    instance: &Instance,
    actor_id: ObjectId,
    category: ActorControlCategory,
) {
    network.send_ac_in_range_instance(instance, actor_id, category);
}

/// Its first line with ActorControl 31: as it sets off, and as a fight round it ends.
fn sets_off(
    network: &mut NetworkState,
    names: Names,
    instance: &Instance,
    actor_id: ObjectId,
    escort: &mut Escort,
    now: Instant,
) {
    if let Some(line) = escort.lines.follow.first().copied() {
        say(network, names, instance, actor_id, line);
    }
    control(
        network,
        instance,
        actor_id,
        ActorControlCategory::Unknown {
            category: CONTROL_SETS_OFF,
            param1: 0,
            param2: 0,
            param3: 0,
            param4: 0,
            param5: 0,
        },
    );
    escort.last_line = 0;
    escort.line_at = now + LINE_EVERY;
    escort.looks_at = now;
    escort.phase = Phase::Standing;
}

/// Tells its owner's connection it's gone without having fallen (they fell, or it was sent away), so their scripts
/// know (`LuaPlayer::quest_escort`.)
fn gone(network: &mut NetworkState, escort: &Escort) {
    network.send_to_by_actor_id(
        escort.owner,
        FromServer::QuestEscortGone(escort.layout_id),
        DestinationNetwork::ZoneClients,
    );
}

/// Sends the owner's escort away (`player:dismiss_quest_escort`: it's where it was going). It fades as retail's did,
/// and `update` takes it away.
pub fn dismiss(network: &mut NetworkState, instance: &mut Instance, owner: ObjectId, now: Instant) {
    let Some(actor_id) = of(instance, owner) else {
        return;
    };
    control(
        network,
        instance,
        actor_id,
        ActorControlCategory::FadeOut {
            actor: actor_id,
            kind: 1,
            unk: 0,
            time: 100,
        },
    );
    if let Some(escort) = instance.escorts.get_mut(&actor_id) {
        escort.later.clear();
        escort.leaving = Some((now, false));
    }
}

/// An escort fell (`actor::kill_actor`): what was after it turns on its owner, and it's an escort no more. Its owner
/// hears of the fall as of any quest NPC's of theirs (`credit_battle_npc_kill`).
pub fn fell(instance: &mut Instance, actor_id: ObjectId) {
    let Some(escort) = instance.escorts.remove(&actor_id) else {
        return;
    };
    for actor in instance.actors.values_mut() {
        if let NetworkedActor::Npc { enmity, .. } = actor
            && enmity.remove(&actor_id).is_some()
        {
            enmity.entry(escort.owner).or_insert(1);
        }
    }
}

/// The escort was taken away with its owner's other quest NPCs (`actor::quest_enemies_leave`: the owner fell.)
pub fn left(network: &mut NetworkState, instance: &mut Instance, actor_id: ObjectId) {
    if let Some(escort) = instance.escorts.remove(&actor_id) {
        instance.held_npcs.remove(&actor_id);
        gone(network, &escort);
    }
}

/// Whether anything alive is after this actor.
fn beset(instance: &Instance, actor_id: ObjectId) -> bool {
    instance.actors.values().any(|actor| {
        matches!(actor, NetworkedActor::Npc { enmity, state, spawn, .. }
            if *state != NpcState::Dead
                && spawn.common.health_points > 0
                && enmity.contains_key(&actor_id))
    })
}

/// Every escort's turn: once a server tick, before the NPCs move.
pub fn update(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    now: Instant,
) {
    if instance.escorts.is_empty() {
        return;
    }
    update_with(network, instance, now, &mut |npc_yell_id| {
        game_data
            .lock()
            .get_npc_yell_name_id(npc_yell_id)
            .unwrap_or_default()
    });
}

/// `update` with the lines' names from `names`.
pub fn update_with(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    now: Instant,
    names: Names,
) {
    let ids: Vec<ObjectId> = instance.escorts.keys().copied().collect();
    let mut network = network.lock();
    for actor_id in ids {
        let Some(mut escort) = instance.escorts.remove(&actor_id) else {
            continue;
        };

        // Gone some other way than falling.
        let position = match instance.find_actor(actor_id) {
            Some(NetworkedActor::Npc { spawn, state, .. })
                if *state != NpcState::Dead && spawn.common.health_points > 0 =>
            {
                spawn.common.position.0
            }
            _ => {
                instance.held_npcs.remove(&actor_id);
                gone(&mut network, &escort);
                continue;
            }
        };
        // Its owner has left: so does it.
        let Some(owner_position) = instance
            .find_actor(escort.owner)
            .filter(|actor| matches!(actor, NetworkedActor::Player { .. }))
            .map(|actor| actor.position().0)
        else {
            instance.held_npcs.remove(&actor_id);
            instance.quest_spawned_npcs.remove(&actor_id);
            network.remove_actor(instance, actor_id);
            continue;
        };
        // Sent away: its last ActorControl, and gone.
        if let Some((since, told)) = escort.leaving {
            if now >= since + GONE_AFTER_FADE {
                instance.held_npcs.remove(&actor_id);
                instance.quest_spawned_npcs.remove(&actor_id);
                network.remove_actor(instance, actor_id);
                continue;
            }
            if !told && now >= since + LEAVES_AFTER_FADE {
                control(
                    &mut network,
                    instance,
                    actor_id,
                    ActorControlCategory::Unknown {
                        category: CONTROL_LEAVES,
                        param1: 0,
                        param2: 0,
                        param3: 0,
                        param4: 0,
                        param5: 0,
                    },
                );
                escort.leaving = Some((since, true));
            }
            instance.held_npcs.insert(actor_id);
            instance.escorts.insert(actor_id, escort);
            continue;
        }
        // Its owner's connection hears where it is, for their scripts (`player:escort_within`.)
        if escort
            .told_at
            .is_none_or(|told| told.distance(position) >= TOLD_EVERY)
        {
            escort.told_at = Some(position);
            network.send_to_by_actor_id(
                escort.owner,
                FromServer::QuestEscortAt(escort.layout_id, Position(position)),
                DestinationNetwork::ZoneClients,
            );
        }
        let distance = flat_distance(position, owner_position);
        let beset = beset(instance, actor_id);
        // Its owner's way, for when it follows; none of it left to walk while they stand by it.
        if distance <= GOES_ON_BEYOND && !matches!(escort.phase, Phase::Following) {
            escort.way.clear();
        } else {
            escort.way.leader_at(owner_position);
        }

        match escort.phase.clone() {
            Phase::Beset(since, lines) => {
                if !beset {
                    control(
                        &mut network,
                        instance,
                        actor_id,
                        ActorControlCategory::ToggleWeapon {
                            shown: false,
                            unk_flag: 1,
                            unk2: 1,
                        },
                    );
                    control(
                        &mut network,
                        instance,
                        actor_id,
                        ActorControlCategory::SetBattle { battle: false },
                    );
                    escort.later.clear();
                    sets_off(&mut network, names, instance, actor_id, &mut escort, now);
                } else if now >= since + TIMELINE_AFTER + FIGHT_LINE_EVERY * (lines + 1) {
                    escort
                        .later
                        .push((now, Later::Timeline(escort.lines.fight_timeline)));
                    if !escort.lines.fight.is_empty() {
                        let line = escort.lines.fight[lines as usize % escort.lines.fight.len()];
                        escort
                            .later
                            .push((now + LINE_AFTER_TIMELINE, Later::Line(line)));
                    }
                    escort.phase = Phase::Beset(since, lines + 1);
                }
            }
            _ if beset => {
                control(
                    &mut network,
                    instance,
                    actor_id,
                    ActorControlCategory::ToggleWeapon {
                        shown: true,
                        unk_flag: 1,
                        unk2: 0,
                    },
                );
                control(
                    &mut network,
                    instance,
                    actor_id,
                    ActorControlCategory::SetBattle { battle: true },
                );
                control(
                    &mut network,
                    instance,
                    actor_id,
                    ActorControlCategory::SetTarget,
                );
                escort.later.push((
                    now + TIMELINE_AFTER,
                    Later::Timeline(escort.lines.ambushed_timeline),
                ));
                escort.later.push((
                    now + TIMELINE_AFTER + LINE_AFTER_TIMELINE,
                    Later::Line(escort.lines.ambushed),
                ));
                escort.phase = Phase::Beset(now, 0);
            }
            Phase::Waiting(until) => {
                if now >= until {
                    sets_off(&mut network, names, instance, actor_id, &mut escort, now);
                }
            }
            Phase::Standing => {
                if now >= escort.looks_at {
                    if distance > GOES_ON_BEYOND {
                        escort.phase = Phase::Following;
                    } else {
                        escort.looks_at = now + LOOKS_EVERY;
                    }
                }
            }
            Phase::Following => {
                if distance <= STOPS_AT + 0.1 {
                    escort.phase = Phase::Standing;
                    escort.looks_at = now + LOOKS_EVERY;
                }
            }
        }

        // Its lines along the way.
        if matches!(escort.phase, Phase::Standing | Phase::Following) && now >= escort.line_at {
            if let Some(line) = escort.next_line(distance > FAR, fastrand::bool()) {
                say(&mut network, names, instance, actor_id, line);
            }
            escort.line_at = now + LINE_EVERY;
        }

        // What was put off.
        let mut due = Vec::new();
        escort.later.retain(|(at, what)| {
            if now >= *at {
                due.push(what.clone());
                false
            } else {
                true
            }
        });
        for what in due {
            match what {
                Later::Timeline(0) => {}
                Later::Timeline(id) => control(
                    &mut network,
                    instance,
                    actor_id,
                    ActorControlCategory::PlayActionTimeline { timeline_id: id },
                ),
                Later::Line(line) => say(&mut network, names, instance, actor_id, line),
            }
        }

        // Following, it walks in its owner's footsteps (`follow::Breadcrumbs`): no navmesh and no collision in it.
        // Planned as a chasing enemy's way is, it stopped where the navmesh ends before a gate its owner had walked
        // through (Bob's marks of 2026-12-03); taking the nearest of their footsteps each tick, it went back and
        // forth over a stretch they'd walked both ways (his mark of 2026-12-04.)
        if escort.phase == Phase::Following {
            let seconds = now
                .saturating_duration_since(escort.stepped_at)
                .as_secs_f32()
                .min(1.0);
            let (to, facing) = escort.way.step(
                position,
                owner_position,
                crate::server::npc_behavior::NPC_RUN_SPEED * seconds,
                STOPS_AT,
            );
            if let Some(rotation) = facing
                && let Some(NetworkedActor::Npc {
                    spawn,
                    last_position,
                    ..
                }) = instance.find_actor_mut(actor_id)
            {
                spawn.common.position = Position(to);
                spawn.common.rotation = rotation;
                *last_position = Some(to);
                network.send_in_range_instance(
                    actor_id,
                    instance,
                    FromServer::ActorMove(
                        actor_id,
                        Position(to),
                        rotation,
                        MoveAnimationType::empty(),
                        MoveAnimationState::None,
                        JumpState::NoneOrFalling,
                        Some((crate::server::npc_behavior::NPC_RUN_SPEED * 10.0) as u8),
                    ),
                    DestinationNetwork::ZoneClients,
                );
            }
        }
        escort.stepped_at = now;

        // It's always held (its steps are its own, above), and it never hates anyone back.
        instance.held_npcs.insert(actor_id);
        if let Some(NetworkedActor::Npc {
            state,
            enmity,
            timeline,
            navmesh_path,
            navmesh_target,
            spawn,
            ..
        }) = instance.find_actor_mut(actor_id)
        {
            enmity.clear();
            *state = NpcState::Follow;
            timeline.attack_range = STOPS_AT;
            timeline.autoattack_action_id = 0;
            spawn.common.target_id = ObjectTypeId::default();
            navmesh_path.clear();
            *navmesh_target = None;
        }

        instance.escorts.insert(actor_id, escort);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> EscortLines {
        EscortLines {
            follow: vec![1937, 1939, 1938],
            far: 1940,
            ambushed: 1941,
            fight: vec![1942, 1943, 1944],
            ambushed_timeline: 768,
            fight_timeline: 954,
        }
    }

    /// Retail's 30 lines out of a fight in the two captures: 1939 after every 1937, 1937 or 1938 after 1939, 1940
    /// only far off.
    #[test]
    fn its_lines_along_the_way() {
        let mut escort = Escort::new(ObjectId(1), 4515258, lines(), Instant::now());
        assert_eq!(escort.next_line(false, true), Some(1939));
        assert_eq!(escort.next_line(false, true), Some(1937));
        assert_eq!(escort.next_line(false, false), Some(1939));
        assert_eq!(escort.next_line(false, false), Some(1938));
        assert_eq!(escort.next_line(false, false), Some(1939));
        assert_eq!(escort.next_line(true, false), Some(1940));
        // The far line isn't one of the round.
        assert_eq!(escort.next_line(false, true), Some(1937));
    }
}
