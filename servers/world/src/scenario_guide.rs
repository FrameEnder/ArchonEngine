//! Which main scenario quest the Scenario Guide shows: the quest completed last and the ones to do next, worked out
//! from the ScenarioTree's quests and the player's completed ones (`GameData::get_scenario_guide` reads the sheets,
//! `ZoneConnection::send_scenario_guide` sends it). See `docs/src/fork/quests.md` (Scenario Guide).
//!
//! Retail's steps, which the tests below play: A Hero in the Making (511) then the three Grand Companies' The Company
//! You Keep (681, 680, 682), and on to 513 and 3856 (Bob's Chronofoil captures b8432613, c99fe374 and cc62ad94); a
//! split, where two quests are both to be done before the one that joins them, one branch at a time: 986 then 1001
//! alone, 1001 then 1002, 1002 then 3871, 3871 then 1004 (Bob's Chronofoil capture da424662, 2026-11-12).

use std::collections::HashSet;

/// A ScenarioTree quest as the guide sees it (Quest sheet IDs, as the sheet has them.)
#[derive(Debug, Clone, Default)]
pub struct GuideQuest {
    pub id: u32,
    /// Its PreviousQuest (the zeros left out.)
    pub previous: Vec<u32>,
    /// Its QuestLock (the zeros left out): quests that, done, close it.
    pub locks: Vec<u32>,
    /// Where it stands in the story: Expansion, then SortKey.
    pub order: (u8, u16),
    /// What makes it one of a few versions of a step, only one of which a player does: ClassJobRequired,
    /// ClassJobUnlock and GrandCompany (Close to Home per class, The Company You Keep per company.)
    pub variant: (u8, u8, u8),
    /// Between versions of a step, which comes first (the starting class's, then by city; `get_scenario_guide`.)
    pub rank: (bool, usize),
}

/// Whether two quests are versions of one step (only one is done) rather than two branches that are both to be done:
/// one closes the other, or they're for a different class or Grand Company.
fn alternatives(a: &GuideQuest, b: &GuideQuest) -> bool {
    a.locks.contains(&b.id) || b.locks.contains(&a.id) || a.variant != b.variant
}

/// The quest completed last and the ones to do next (up to three), from `quests` (the ScenarioTree's, in the sheet's
/// order), which are `done`, and which are `available` (could be taken up now: their PreviousQuest done, not locked,
/// for this class and company). None when nothing is to be done next.
///
/// What's next after a done quest is what's available after it; when nothing is (a split: the quest after it also
/// waits on the other branch), it's the other branch, the available quests that share a PreviousQuest with it (1001
/// done, 1004 waits on 3871 after 1002: 1002 is next). The quest completed last is the latest done (by `order`) that
/// has something next and none of whose followers is done. Of the quests next, versions of one step are all listed
/// (by `rank`); of branches that are both to be done, retail names only the first (986 then 1001, not 1002 too).
pub fn scenario_guide_step(
    quests: &[GuideQuest],
    done: impl Fn(u32) -> bool,
    available: &HashSet<u32>,
) -> Option<(u32, Vec<u32>)> {
    let followers = |id: u32| {
        quests
            .iter()
            .filter(move |quest| quest.previous.contains(&id))
    };
    let next_after = |quest: &GuideQuest| -> Vec<&GuideQuest> {
        let after: Vec<&GuideQuest> = followers(quest.id)
            .filter(|next| available.contains(&next.id))
            .collect();
        if !after.is_empty() {
            return after;
        }
        quests
            .iter()
            .filter(|other| {
                other.id != quest.id
                    && available.contains(&other.id)
                    && other.previous.iter().any(|id| quest.previous.contains(id))
            })
            .collect()
    };

    let last = quests
        .iter()
        .filter(|quest| done(quest.id))
        .filter(|quest| !followers(quest.id).any(|next| done(next.id)))
        .filter(|quest| !next_after(quest).is_empty())
        .max_by_key(|quest| quest.order)?;

    let mut next = next_after(last);
    // Versions by `rank`; branches both to be done, the earlier in the story first.
    next.sort_by_key(|quest| (quest.rank, quest.order));
    let first = next[0];
    let shown = std::iter::once(first).chain(
        next.iter()
            .skip(1)
            .filter(|quest| alternatives(first, quest))
            .copied(),
    );
    Some((last.id, shown.take(3).map(|quest| quest.id).collect()))
}

/// What the Scenario Guide is told to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuideShown {
    /// A main scenario quest in the journal (the AcceptQuest packet), and the one completed last.
    Underway { quest: u32, last_completed: u32 },
    /// None in the journal (ScenarioGuide): the one completed last, and those to do next with their IssuerLocations.
    Next {
        last_completed: u32,
        next: Vec<(u32, u32)>,
    },
}

impl GuideShown {
    /// The quest shown as underway.
    pub fn underway(&self) -> Option<u32> {
        match self {
            GuideShown::Underway { quest, .. } => Some(*quest),
            GuideShown::Next { .. } => None,
        }
    }

    /// Whether the client shows the same for both. (A quest underway is all it shows of one.)
    pub fn same_as(&self, other: &GuideShown) -> bool {
        match (self.underway(), other.underway()) {
            (None, None) => self == other,
            (mine, theirs) => mine == theirs,
        }
    }
}

/// What to show: the main scenario quest underway while there is one (`underway`, those in the journal in the story's
/// order), as retail did at 100 logins of 350; else what's `next`. Of several, the one shown stays, then the one the
/// guide names next, then the first (which of several retail picks isn't recorded: a guess.) Nothing when there's
/// nothing to do next: retail never sent a guide without a next quest.
pub fn guide_shown(
    last_completed: u32,
    next: Vec<(u32, u32)>,
    underway: &[u32],
    shown: Option<&GuideShown>,
) -> Option<GuideShown> {
    let stays = shown
        .and_then(GuideShown::underway)
        .filter(|quest| underway.contains(quest));
    let named = next
        .iter()
        .map(|(quest, _)| *quest)
        .find(|quest| underway.contains(quest));
    if let Some(quest) = stays.or(named).or(underway.first().copied()) {
        return Some(GuideShown::Underway {
            quest,
            last_completed,
        });
    }
    (!next.is_empty()).then_some(GuideShown::Next {
        last_completed,
        next,
    })
}

/// What the guide is told as a quest is taken: retail's AcceptQuest with none completed last for one of the main scenario,
/// nothing for any other. Kawari told it of every quest, and one that isn't in the ScenarioTree sheet stops it.
pub fn guide_as_taken(quest: u32, main_scenario: bool) -> Option<GuideShown> {
    main_scenario.then_some(GuideShown::Underway {
        quest,
        last_completed: 0,
    })
}

/// Whether a quest's ClassJobCategory (its `classes`) leaves out only those who don't fight: a main scenario quest for
/// "Disciples of War or Magic" is shown to a crafter or gatherer all the same (retail named 363 at three logins of a
/// Miner's), and only a class's own version (Close to Home) goes by the class.
pub fn for_any_fighter(classes: &[u8]) -> bool {
    /// Gladiator to Thaumaturge, and Arcanist: the classes a character starts with.
    const STARTING_CLASSES: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 26];
    STARTING_CLASSES.iter().all(|class| classes.contains(class))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quest(id: u32, previous: &[u32], sort: u16) -> GuideQuest {
        GuideQuest {
            id,
            previous: previous.to_vec(),
            order: (0, sort),
            ..Default::default()
        }
    }

    /// Mor Dhona's split (Bob's Chronofoil capture da424662): 986 opens Drowning Out the Voices (1001) and Acting the
    /// Part (1002); 1002 opens Dressed for Conquest (3871); Fool Me Twice (1004) waits on 1001 and 3871. Retail named
    /// one branch at a time. Kawari sent nothing once 1001 was done, and the guide stayed on it (Bob's bundle of
    /// 2026-11-13: "Drowning out the Voices ... didn't remove itself from the Main Scenario Guide").
    #[test]
    fn a_split_one_branch_at_a_time() {
        let quests = vec![
            quest(986, &[984], 1),
            quest(1001, &[986], 2),
            quest(1002, &[986], 3),
            quest(3871, &[1002], 4),
            quest(1004, &[1001, 3871], 5),
        ];
        let step = |done: &[u32]| {
            let is_done = |id: u32| id == 984 || done.contains(&id);
            let available: HashSet<u32> = quests
                .iter()
                .filter(|q| !is_done(q.id) && q.previous.iter().all(|p| is_done(*p)))
                .map(|q| q.id)
                .collect();
            scenario_guide_step(&quests, is_done, &available)
        };
        assert_eq!(step(&[986]), Some((986, vec![1001])));
        assert_eq!(step(&[986, 1001]), Some((1001, vec![1002])));
        assert_eq!(step(&[986, 1001, 1002]), Some((1002, vec![3871])));
        assert_eq!(step(&[986, 1001, 1002, 3871]), Some((3871, vec![1004])));
        // The other way round (not in a capture): Acting the Part first, then its follower and on.
        assert_eq!(step(&[986, 1002]), Some((1002, vec![3871])));
    }

    /// After A Hero in the Making (511), the three Grand Companies' The Company You Keep, each closed by the other two,
    /// all listed (retail's 681, 680, 682: `rank`); after one, that company's enlistment alone.
    #[test]
    fn versions_of_a_step_all_listed() {
        let company = |id: u32, others: [u32; 2], gc: u8, rank: usize| GuideQuest {
            id,
            previous: vec![511],
            locks: others.to_vec(),
            order: (0, 10),
            variant: (0, 0, gc),
            rank: (false, rank),
        };
        let quests = vec![
            quest(511, &[510], 9),
            company(680, [681, 682], 0, 1),
            company(681, [680, 682], 0, 0),
            company(682, [680, 681], 0, 2),
            quest(683, &[681], 11),
        ];
        let done = |id: u32| id == 510 || id == 511;
        let available: HashSet<u32> = [680, 681, 682].into();
        assert_eq!(
            scenario_guide_step(&quests, done, &available),
            Some((511, vec![681, 680, 682]))
        );
        let done = |id: u32| [510, 511, 681].contains(&id);
        assert_eq!(
            scenario_guide_step(&quests, done, &[683].into()),
            Some((681, vec![683]))
        );
    }

    /// A main scenario quest in the journal is what's shown, one that isn't leaves the guide as it is (Bob's marks of
    /// 2026-10-29, 2026-11-12 and 2026-12-31: the guide stuck on My Little Chocobo, O Brother, Where Art Thou and A
    /// Recurring Problem after a side quest had been sent as the one underway.) Retail's pairs: 3765 underway with 3764
    /// last, 786 with 787 and 787 with 786.
    #[test]
    fn the_quest_underway_is_shown() {
        let next = vec![(1709, 5)];
        let idle = guide_shown(1708, next.clone(), &[], None).unwrap();
        assert_eq!(
            idle,
            GuideShown::Next {
                last_completed: 1708,
                next: next.clone()
            }
        );
        assert_eq!(guide_as_taken(1047, false), None);
        let taken = guide_as_taken(1709, true).unwrap();
        assert!(!idle.same_as(&taken));
        // Taken: told once, with no last quest; the same with one isn't told again.
        let after = guide_shown(1708, next.clone(), &[1709], Some(&taken)).unwrap();
        assert_eq!(
            after,
            GuideShown::Underway {
                quest: 1709,
                last_completed: 1708
            }
        );
        assert!(after.same_as(&taken));
        // Given up: what's next again.
        let given_up = guide_shown(1708, next, &[], Some(&taken)).unwrap();
        assert_eq!(given_up, idle);
        // Two in the journal: the one shown stays; with it done, the other.
        let shown = GuideShown::Underway {
            quest: 787,
            last_completed: 0,
        };
        let both = guide_shown(785, vec![(786, 1)], &[786, 787], Some(&shown)).unwrap();
        assert_eq!(both.underway(), Some(787));
        assert_eq!(
            guide_shown(787, vec![(786, 1)], &[786], Some(&shown)),
            Some(GuideShown::Underway {
                quest: 786,
                last_completed: 787
            })
        );
        assert_eq!(guide_shown(786, vec![], &[], None), None);
    }

    /// Retail's guide at a Miner's login (89 done, 363 next, three times) named a quest for fighters.
    #[test]
    fn a_crafter_or_gatherer_is_shown_the_story() {
        assert!(for_any_fighter(
            &(1..=42)
                .filter(|c| !(8..=18).contains(c))
                .collect::<Vec<_>>()
        ));
        assert!(!for_any_fighter(&[4, 22]));
        assert!(!for_any_fighter(&[]));
    }

    #[test]
    fn nothing_next_nothing_shown() {
        let quests = vec![quest(1, &[], 1), quest(2, &[1], 2)];
        assert_eq!(
            scenario_guide_step(&quests, |_| true, &HashSet::new()),
            None
        );
    }
}
