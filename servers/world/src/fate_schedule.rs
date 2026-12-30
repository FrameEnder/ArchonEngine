//! How a zone's FATEs take turns (`resources/data/fate_groups.json`): retail's, recorded.
//!
//! Upstream ran five of a zone's FATEs, picked at random, and began another the moment one ended. On retail a zone's
//! FATEs are in groups, each with a place for one FATE at a time (some have more): when one ends another of its group
//! comes some minutes later, not the same one unless the group has no other (it was 11 times of the 1,136 seen). Two
//! FATEs of one group were never there together in Bob's Chronofoil captures (250 of them, 140 hours in 23 zones), which
//! is how the groups were told apart (`questkit chronofoil <captures> --fates`.)

use std::{collections::HashMap, sync::OnceLock, time::Duration};

use kawari::common::{FATE_TIME_LIMIT, MAXIMUM_FATES};
use serde::Deserialize;

/// The longest a place stays empty between two FATEs: the two halves of it are rolled apart (`until_next`), which puts
/// most at half of it. Retail's 1,136 gaps: a tenth under 0.5 minutes, half under 4.1, nine tenths under 7.4; after a
/// FATE that ran out of time (221) half under 5.0, nine tenths under 8.1. (The spread is fitted to those: what rolls it
/// on retail isn't known.)
const EMPTY_AT_MOST: Duration = Duration::from_mins(9);

/// A FATE whose start NPC nobody talks to is gone after this long (retail's all 268 times, to a tenth of a second.)
pub const WAITS_FOR_ITS_START: Duration = Duration::from_mins(10);

/// FATEs of a zone that take turns.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct FateGroup {
    /// How many of them can be there at once.
    pub places: usize,
    /// Indices into the Fate Excel sheet.
    pub fates: Vec<u32>,
    /// The one that ended last.
    #[serde(skip)]
    pub last: Option<u32>,
}

#[derive(Deserialize)]
struct Zone {
    groups: Vec<FateGroup>,
}

#[derive(Deserialize)]
struct Table {
    time_limits: HashMap<u32, u64>,
    prologues: HashMap<u32, [f32; 2]>,
    own: HashMap<u32, u8>,
    zones: HashMap<u16, Zone>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../resources/data/fate_groups.json"))
            .expect("resources/data/fate_groups.json doesn't read")
    })
}

/// How long this FATE runs.
pub fn time_limit(fate_id: u32) -> Duration {
    table()
        .time_limits
        .get(&fate_id)
        .map_or(FATE_TIME_LIMIT, |seconds| Duration::from_secs(*seconds))
}

/// How long a FATE is there before it runs (its state 3 before its 4), its own NPCs taking their places, for one that no
/// start NPC keeps waiting: between the shortest and the longest seen, by a `roll` of 0 to 1. Most are the same every
/// time (487: 6.3 to 6.6 s, fourteen times.)
pub fn prologue(fate_id: u32, roll: f32) -> Option<Duration> {
    let [least, most] = *table().prologues.get(&fate_id)?;
    Some(Duration::from_secs_f32(least + (most - least) * roll))
}

/// Byte 13 of this FATE's FateStatus: retail's was the same every time a FATE's was sent (5 for 487's 16.) What it says
/// isn't known.
pub fn own_byte(fate_id: u32) -> u8 {
    table().own.get(&fate_id).copied().unwrap_or(0)
}

/// A zone's groups, of the FATEs it can have (`candidates`: those with a range in its layout, but for the special ones
/// and those another FATE leads to.) `special` are the special ones a server may have turned on: they take turns among
/// themselves.
///
/// A zone the captures don't cover has one group of them all, with upstream's five places. In one they do cover, a FATE
/// that never came is left out: the layouts still have ranges for old events' (155's 709 is an Easter's of 2014.)
pub fn groups(territory: u16, candidates: &[u32], special: &[u32]) -> Vec<FateGroup> {
    let mut groups = match table().zones.get(&territory) {
        Some(zone) => zone.groups.clone(),
        None => vec![FateGroup {
            places: MAXIMUM_FATES,
            fates: candidates.to_vec(),
            last: None,
        }],
    };
    for group in &mut groups {
        group.fates.retain(|fate| candidates.contains(fate));
    }
    groups.push(FateGroup {
        places: 1,
        fates: special.to_vec(),
        last: None,
    });
    groups.retain(|group| !group.fates.is_empty());
    groups
}

impl FateGroup {
    /// The FATE that comes next, `roll` picking among those it can be: none there now (`there`), and not the one that
    /// ended last unless the group has no other.
    pub fn next(&self, there: &[u32], roll: impl Fn(usize) -> usize) -> Option<u32> {
        let away: Vec<u32> = self
            .fates
            .iter()
            .copied()
            .filter(|fate| !there.contains(fate))
            .collect();
        let others: Vec<u32> = away
            .iter()
            .copied()
            .filter(|fate| Some(*fate) != self.last)
            .collect();
        let from = if others.is_empty() { away } else { others };
        (!from.is_empty()).then(|| from[roll(from.len()).min(from.len() - 1)])
    }

    /// Whether another of the group can come.
    pub fn has_place(&self, there: &[u32]) -> bool {
        self.fates
            .iter()
            .filter(|fate| there.contains(fate))
            .count()
            < self.places
    }
}

/// How long a place stays empty before its next FATE, from two rolls of 0 to 1.
pub fn until_next(roll: (f32, f32)) -> Duration {
    EMPTY_AT_MOST.mul_f32((roll.0 + roll.1) / 2.0)
}

/// Whether a place of a zone that has just been set up has a FATE from the first (`roll`, 0 to 1): the share of the time
/// it would have one, had the zone been there all along.
pub fn begins_taken(roll: f32) -> bool {
    let empty = EMPTY_AT_MOST.as_secs_f32() / 2.0;
    let runs = FATE_TIME_LIMIT.as_secs_f32();
    roll < runs / (runs + empty)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Coerthas Central Highlands, which Bob's captures of 2026-12-30 watch for three hours on end.
    #[test]
    fn a_group_s_fates_take_turns() {
        let candidates: Vec<u32> = (460..=508).chain([699, 709]).collect();
        let groups = groups(155, &candidates, &[653]);
        // Eight places there, never more; the special one has its own.
        assert_eq!(groups.iter().map(|group| group.places).sum::<usize>(), 9);
        assert!(!groups.iter().any(|group| group.fates.contains(&709)));

        // 498 and 499 take turns, whatever is rolled.
        let mut pair = groups
            .iter()
            .find(|group| group.fates.contains(&498))
            .unwrap()
            .clone();
        assert_eq!(pair.fates, [498, 499]);
        assert!(pair.has_place(&[500, 508]));
        assert!(!pair.has_place(&[499]));
        for (last, next) in [(498, 499), (499, 498)] {
            pair.last = Some(last);
            for roll in 0..2 {
                assert_eq!(pair.next(&[], |_| roll), Some(next));
            }
        }

        // A FATE with a group to itself comes back: 555, which began again 387 s after it failed.
        let mut alone = super::groups(146, &[555], &[])[0].clone();
        alone.last = Some(555);
        assert_eq!(alone.next(&[], |_| 0), Some(555));
        assert_eq!(alone.next(&[555], |_| 0), None);
    }

    #[test]
    fn a_zone_without_captures_has_upstream_s_five() {
        let groups = groups(1, &[1, 2, 3, 4, 5, 6, 7], &[]);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].places, MAXIMUM_FATES);
        assert!(!groups[0].has_place(&[1, 2, 3, 4, 5]));
    }

    #[test]
    fn times() {
        assert_eq!(time_limit(460), FATE_TIME_LIMIT);
        assert_eq!(time_limit(507), Duration::from_mins(30));
        // One with nothing before it (a boss), one whose guards take their places, one that waits for a player.
        assert_eq!(prologue(493, 0.5), None);
        let ready = prologue(487, 0.5).unwrap().as_secs_f32();
        assert!((6.3..=6.7).contains(&ready), "{ready}");
        assert_eq!(prologue(486, 0.5), None);
        assert_eq!((own_byte(487), own_byte(466), own_byte(493)), (5, 4, 0));
        assert_eq!(until_next((0.0, 0.0)), Duration::ZERO);
        assert_eq!(until_next((1.0, 1.0)), EMPTY_AT_MOST);
        // Three places in four.
        assert!(begins_taken(0.76) && !begins_taken(0.78));
    }
}
