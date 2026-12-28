//! What coffers hold (`resources/data/coffers.json`): every item whose use opens one (ItemAction's actions 4647 and
//! 29153, 673 of them.) The client's data doesn't say, so the contents are the community's: LuminaSupplemental's table
//! of what comes out of what, set against ffxiv-teamcraft's (they agree on 208 of the 4647s; the rest are weapons added
//! for later jobs, the belts that are gone, and a few of one's or the other's alone) and against the Item sheet (its
//! item level, one piece a slot for each class.) Every coffer opened in Bob's and Connor's Chronofoil captures (36
//! kinds) gave what's here.
//!
//! A coffer is one of three kinds, by its own description: what the current class can wear of it ("determined by"), all
//! of it, or one thing out of many.

use std::{collections::HashMap, ops::RangeInclusive, sync::OnceLock};

use serde::Deserialize;

/// One thing a coffer of one out of many can give.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loot {
    pub item: u32,
    pub least: u32,
    pub most: u32,
    pub high_quality: bool,
    /// How often it comes, against the others'.
    pub weight: u32,
}

/// What a coffer holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Coffer {
    /// The current class or job gets every piece it can wear: a gladiator the sword and the shield, a conjurer the wand
    /// and the shield that conjurers can hold (retail's 31332, 31335 and 31336) and no other.
    ByClass(Vec<u32>),
    /// Whoever opens it gets it all.
    Everything(Vec<u32>),
    /// One of these.
    OneOf(Vec<Loot>),
}

#[derive(Deserialize)]
struct Table {
    by_class: HashMap<u32, String>,
    everything: HashMap<u32, String>,
    /// The coffers whose pieces are of high quality.
    high_quality: String,
    /// Item, least, most, 1 for high quality, weight.
    one_of: HashMap<u32, Vec<[u32; 5]>>,
}

/// "1611 1758-1760" as ranges.
fn ranges(text: &str) -> impl Iterator<Item = RangeInclusive<u32>> + '_ {
    text.split_whitespace().filter_map(|part| {
        let (first, last) = part.split_once('-').unwrap_or((part, part));
        Some(first.parse().ok()?..=last.parse().ok()?)
    })
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../resources/data/coffers.json"))
            .expect("resources/data/coffers.json doesn't read")
    })
}

/// What a coffer holds, or `None` for an item that isn't one (or whose contents aren't known: 22357.)
pub fn coffer(item: u32) -> Option<Coffer> {
    let table = table();
    if let Some(pieces) = table.by_class.get(&item) {
        return Some(Coffer::ByClass(ranges(pieces).flatten().collect()));
    }
    if let Some(pieces) = table.everything.get(&item) {
        return Some(Coffer::Everything(ranges(pieces).flatten().collect()));
    }
    table.one_of.get(&item).map(|loot| {
        Coffer::OneOf(
            loot.iter()
                .map(|[item, least, most, high_quality, weight]| Loot {
                    item: *item,
                    least: *least,
                    most: *most,
                    high_quality: *high_quality != 0,
                    weight: *weight,
                })
                .collect(),
        )
    })
}

/// Whether a coffer's pieces come in high quality: the level 71 to 100 dungeon gear's (retail's 26868 and 26872 gave
/// 1026276 and 1026319; the later two rows of the same coffers are taken to be alike), not the "Level N" coffers', whose
/// pieces could be and weren't (22 of them.)
pub fn gives_high_quality(coffer: u32) -> bool {
    ranges(&table().high_quality).any(|range| range.contains(&coffer))
}

/// One of a coffer's rows by its weight, and how many: `pick(n)` is a number below n.
pub fn draw(loot: &[Loot], mut pick: impl FnMut(u32) -> u32) -> Option<(u32, u32, bool)> {
    let total: u32 = loot.iter().map(|row| row.weight).sum();
    if total == 0 {
        return None;
    }
    let mut left = pick(total);
    for row in loot {
        if left < row.weight {
            let quantity = row.least + pick(row.most.saturating_sub(row.least) + 1);
            return Some((row.item, quantity, row.high_quality));
        }
        left -= row.weight;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Retail's openings, each piece in what's listed here (Bob's and Connor's Chronofoil captures.)
    #[test]
    fn retails_openings_are_in_the_table() {
        for (id, given) in [
            (31329, &[1611, 2241, 2002, 2149][..]),
            (31330, &[1614, 2242, 2010, 2151]),
            (31331, &[1625, 2246, 2011, 2156]),
            (31332, &[1627, 2250, 1967, 2160]),
            (31333, &[1637, 2260, 2023, 2166]),
            (31334, &[1639, 2262, 2026, 2169]),
            (31335, &[1650, 2270, 1974, 2174]),
            (31336, &[1659, 2287, 1981, 2185]),
            (31337, &[1663, 2296, 2189]),
            (31691, &[1666, 2302, 2048, 2193]),
            (31701, &[7356]),
            (35716, &[29267]),
            (36138, &[14890]),
            (36140, &[8345]),
            (36141, &[9017]),
            (26868, &[26276]),
            (26872, &[26319]),
        ] {
            let Some(Coffer::ByClass(pieces)) = coffer(id) else {
                panic!("{id} isn't a coffer by class");
            };
            for item in given {
                assert!(pieces.contains(item), "{id} doesn't hold {item}");
            }
        }
        // Bob, 2026-12-28: "coffers I used during the last bunch of quests wasn't implemented" (20620, the Samurai's.)
        for (id, first) in [
            (20620, 20460),
            (20621, 20465),
            (20642, 6049),
            (20648, 6074),
            (20650, 6084),
            (24587, 24582),
            (52649, 50727),
        ] {
            assert_eq!(
                coffer(id),
                Some(Coffer::Everything((first..first + 5).collect()))
            );
        }
        assert_eq!(
            coffer(41559),
            Some(Coffer::Everything((41555..=41558).collect()))
        );
        assert_eq!(coffer(4551), None);
        assert!(gives_high_quality(26868) && gives_high_quality(26872));
        assert!(!gives_high_quality(31335) && !gives_high_quality(20620));
    }

    /// Every coffer holds something, and no item twice.
    #[test]
    fn every_coffer_holds_something() {
        let table = table();
        assert_eq!(
            (
                table.by_class.len(),
                table.everything.len(),
                table.one_of.len()
            ),
            (374, 292, 7)
        );
        for id in table.by_class.keys().chain(table.everything.keys()) {
            let (Some(Coffer::ByClass(mut pieces)) | Some(Coffer::Everything(mut pieces))) =
                coffer(*id)
            else {
                panic!("{id}");
            };
            let listed = pieces.len();
            pieces.sort_unstable();
            pieces.dedup();
            assert!(listed > 0 && pieces.len() == listed, "{id}");
        }
    }

    /// The Keybound Coffer's (Bob, 2026-11-15: "completely non-functional") and the Wrapped Gift's.
    #[test]
    fn one_out_of_many_comes_by_its_weight() {
        let loot = |item, least, most, high_quality, weight| Loot {
            item,
            least,
            most,
            high_quality,
            weight,
        };
        let rows = [
            loot(5827, 1, 1, false, 4),
            loot(41708, 3, 3, false, 3),
            loot(46253, 1, 1, true, 2),
        ];
        let drawn: Vec<u32> = (0..9)
            .map(|n| draw(&rows, |below| n % below).unwrap().0)
            .collect();
        assert_eq!(
            drawn,
            [5827, 5827, 5827, 5827, 41708, 41708, 41708, 46253, 46253]
        );
        assert_eq!(draw(&rows, |below| below - 1), Some((46253, 1, true)));
        assert_eq!(draw(&[], |_| 0), None);
        assert_eq!(
            draw(&[loot(20931, 10, 13, false, 1)], |below| below - 1),
            Some((20931, 13, false))
        );
        let Some(Coffer::OneOf(keybound)) = coffer(52450) else {
            panic!("52450");
        };
        assert!(keybound.contains(&loot(41708, 3, 3, false, 1106)));
        assert!(
            keybound
                .iter()
                .any(|row| row.item == 46253 && row.high_quality)
        );
    }
}
