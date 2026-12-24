//! Party NPCs: retail's Duty Support members, the story's adventurers who go through a duty with you. See
//! `docs/src/fork/party-npcs.md`.
//!
//! They are party bots underneath (`party_bot::PartyBot`, with `party_npc` set), so they follow, pick targets, die
//! and get up as bots do, but each is a recorded member rather than a made-up one:
//!
//! * spawned as retail spawns it: its BNpcBase and BNpcName, owned by the player, of sub-kind NpcPartyMember, at the
//!   duty's level with retail's HP, its look and gear from the game data (BNpcBase's BNpcCustomize and NpcEquip);
//! * listed in the client's party list the way retail lists Duty Support (ActorControlSelf 257, 276 and 1525 for each
//!   slot, then the member's StatusEffectList), not with a PartyList;
//! * fighting with its own kit, at its own pace (`Kit`), the actions and timings retail's member used;
//! * talking: its lines during fights, and the duty's story lines when the director says (`queue_yell`);
//! * gone when the duty is cleared, as retail took them away.
//!
//! Every number here is from Bob's Chronofoil capture of 2026-10-23 (700cc294, visit 0.3: Sastasha with Duty Support,
//! the player a level 17 Conjurer), `questkit chronofoil --battle 0.3` and its packets. Only the members of that run
//! are known; any other member the client asks for is filled by a party bot of the role it lacks.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use kawari::{
    common::{ObjectId, ObjectTypeId, ObjectTypeKind, Position},
    config::get_config,
    ipc::zone::{
        ActorControlCategory, BattleNpcSubKind, CharacterDataFlag, CommonSpawn, DisplayFlag,
        ObjectKind, ServerZoneIpcData, ServerZoneIpcSegment, SpawnNpc, StatusEffect,
    },
};
use parking_lot::Mutex;

use crate::{
    FromServer, GameData,
    server::{
        actor::{NetworkedActor, NpcState},
        effect::send_effects_list,
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
        party_bot::{self, BotRole, PartyBot},
    },
};

/// One step of a member's burst: its action, how long after the member's previous action it goes, whether it's on
/// the member's GCD, and whether it's used on the member itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub action: u32,
    pub after: f32,
    pub gcd: bool,
    pub on_self: bool,
}

const fn gcd(action: u32, after: f32) -> Step {
    Step {
        action,
        after,
        gcd: true,
        on_self: false,
    }
}

const fn ability(action: u32, after: f32) -> Step {
    Step {
        action,
        after,
        gcd: false,
        on_self: false,
    }
}

const fn on_self(action: u32, after: f32) -> Step {
    Step {
        action,
        after,
        gcd: false,
        on_self: true,
    }
}

/// How a member fights: its GCD actions in turn (`filler`) every `gcd` seconds, and every `burst_every` seconds its
/// burst, step by step. The tank's ranged pull and area combo go through the bots' tank logic (`PartyBot`'s
/// `pull_action` and `aoe_action`); `opener` is a member's first action in each fight.
#[derive(Debug, Clone, Copy)]
pub struct Kit {
    pub gcd: f32,
    pub filler: &'static [u32],
    pub burst_every: f32,
    /// How long into a fight (from its first GCD action) the first burst comes: retail's came 9 s in (the tank, the
    /// Lancer) and 13-19 s (the Thaumaturge), in each fight.
    pub first_burst: f32,
    pub burst: &'static [Step],
    /// A burst that goes by the fillers used, not the clock: `(first, later)`, the fillers before a fight's first
    /// burst and between the later ones (the third set's Lancer: eight, then five, with or without its opener; its
    /// Thaumaturge at 41: six, then three.)
    pub burst_after_fillers: Option<(u8, u8)>,
    pub opener: Option<u32>,
    pub pull: Option<u32>,
    pub aoe: Option<u32>,
    /// The tank's provoke (an ability, on an enemy it takes off someone else) and its cooldown.
    pub provoke: Option<(u32, f32)>,
    /// A defensive ability on itself with this many enemies on the party, and its cooldown.
    pub defensive: Option<(u32, usize, f32)>,
    /// A healer's heal, on the lowest of the party when they're below this percent (`PartyBot::heal_below`.)
    pub heal: Option<(u32, f32)>,
    /// A healer's heals for everyone round it, used in turn while most of the party are below its heal's line
    /// (`PartyBot::area_heals`, `party_bot::AREA_HEAL_HURT`.)
    pub area_heals: &'static [u32],
}

/// A Duty Support member, as retail spawned it and as it fought.
#[derive(Debug, Clone, Copy)]
pub struct Member {
    /// What the client asks for in its Duty Support registration (DawnQuestMember.)
    pub dawn_quest_member: u8,
    pub base_id: u32,
    pub name_id: u32,
    pub classjob: u8,
    pub level: u8,
    pub hp: u32,
    /// ActorControlSelf 276's third value and 1525's second for its party slot.
    pub slot_member: u32,
    pub slot_resident: u32,
    /// How much of an enemy's hit on a player it takes. In the capture the same enemies' attacks did a third to the
    /// Marauder of what they did to Bob, a level 17 Conjurer (the median of 12 attacks seen on both: Sastasha's
    /// pirates' 16 against 49, 14/45, 10/32, 15/47..., all 0.27-0.44), and about the same to the Lancer and the
    /// Thaumaturge (33/49, 44/45, 54/45, 9-10/11).
    pub damage_taken: f32,
    /// Statuses it spawned with (the tank's 3124.)
    pub statuses: &'static [u16],
    pub auto_attack: u32,
    /// What its actions do to an enemy (the median, by action) where its BNpcBase came in another duty at other
    /// strengths, whose amounts that base's timeline has: Snowcloak's Lancer and Thaumaturge (14659 and 14660, the
    /// fourth set's bases too) hit 2.4 to 2.7 times as hard there as in the Porta Decumana. Empty: the timeline's.
    pub hits: &'static [(u32, f32)],
    /// How close it fights, centre to centre: the members' median distances from what they hit were 3.0 (tank), 3.4
    /// (lancer) and 8.1 yalms (thaumaturge.)
    pub attack_range: f32,
    pub kit: Kit,
    /// Another kit from this level on (the third set's Thaumaturge at 41), if it fought otherwise there.
    pub kit_from: Option<(u8, Kit)>,
    /// Its lines in fights (NpcYell), the first one at its first fight if `opens_with_first`.
    pub chatter: &'static [u32],
    pub opens_with_first: bool,
}

/// Sastasha's three: a Marauder, a Lancer and a Thaumaturge (the run's player was the healer). Party slots in the order
/// the client chose them (36, 38, 37 in its registration: slot 0 the Marauder, 1 the Thaumaturge, 2 the Lancer, each
/// slot's ActorControlSelf 276 and 1525 as listed here.) With a tank the Conjurer comes instead of the Marauder (39:
/// Bob's Chronofoil capture c99fe374 of 2026-10-28, registered as 39, 38, 37 in the Tam-Tara Deepcroft and the
/// Copperbell Mines.)
pub const MEMBERS: [Member; 4] = [
    Member {
        dawn_quest_member: 36,
        base_id: 14646,
        name_id: 11326,
        classjob: 3,
        level: 15,
        hp: 411,
        slot_member: 10000,
        slot_resident: 1042776,
        damage_taken: 0.31,
        statuses: &[3124],
        auto_attack: 17058,
        hits: &[],
        attack_range: 3.0,
        kit: Kit {
            // Two GCD actions in turn every 2.67 s; every 20 s an ability (26230, with 29303 on itself straight
            // after), then its two stronger ones twice at 2.13 s, then 29766 on itself.
            gcd: 2.67,
            filler: &[29299, 29300],
            burst_every: 20.0,
            first_burst: 9.0,
            burst: &[
                ability(26230, 1.07),
                on_self(29303, 0.18),
                gcd(29764, 1.61),
                gcd(29765, 2.13),
                gcd(29764, 2.13),
                gcd(29765, 2.13),
                on_self(29766, 1.07),
            ],
            burst_after_fillers: None,
            opener: None,
            // Its first throw at a pack (21 times) and its area combo (34 times, up to 8 hit.)
            pull: Some(29291),
            aoe: Some(29294),
            // 25083 on an enemy turning on someone else, 30 s at least between them; 25082 on itself in big pulls,
            // 108 and 128 s apart.
            provoke: Some((25083, 30.0)),
            defensive: Some((25082, 3, 100.0)),
            heal: None,
            area_heals: &[],
        },
        // 13951 at its first fight (46 s in), then 13961, 13952 twice; in the Tam-Tara Deepcroft (Bob's capture of
        // 2026-10-24) 13953 three times and 13951.
        kit_from: None,
        chatter: &[13951, 13952, 13961, 13953],
        opens_with_first: true,
    },
    Member {
        dawn_quest_member: 37,
        base_id: 14647,
        name_id: 11327,
        classjob: 4,
        level: 15,
        hp: 322,
        slot_member: 10001,
        slot_resident: 1042777,
        damage_taken: 1.0,
        statuses: &[],
        auto_attack: 17059,
        hits: &[],
        attack_range: 3.0,
        kit: Kit {
            // Two GCD actions in turn every 2.67 s; every 11 s an ability (26230), a GCD, 29311 on itself, its
            // strongest (29772, 275 to trash) and 29767 on itself.
            gcd: 2.67,
            filler: &[29305, 29306],
            burst_every: 11.0,
            first_burst: 9.0,
            burst: &[
                ability(26230, 1.07),
                gcd(29305, 1.78),
                on_self(29311, 1.07),
                gcd(29772, 1.73),
                on_self(29767, 1.07),
            ],
            // Each fight starts with 29304 (21 times), as the tank throws.
            burst_after_fillers: None,
            opener: Some(29304),
            pull: None,
            aoe: None,
            provoke: None,
            defensive: None,
            heal: None,
            area_heals: &[],
        },
        kit_from: None,
        chatter: &[13962, 13964],
        opens_with_first: false,
    },
    Member {
        dawn_quest_member: 38,
        base_id: 14648,
        name_id: 11328,
        classjob: 7,
        level: 15,
        hp: 293,
        slot_member: 10002,
        slot_resident: 1042778,
        damage_taken: 1.0,
        statuses: &[],
        auto_attack: 0,
        hits: &[],
        attack_range: 8.0,
        kit: Kit {
            // Two spells in turn (1.7 s casts) every 3.07 s, and every third or so its strongest, 29312.
            gcd: 3.07,
            filler: &[29314, 29315],
            burst_every: 9.0,
            first_burst: 13.0,
            burst: &[gcd(29312, 3.07)],
            burst_after_fillers: None,
            opener: None,
            pull: None,
            aoe: None,
            provoke: None,
            defensive: None,
            heal: None,
            area_heals: &[],
        },
        kit_from: None,
        chatter: &[13972, 13974],
        opens_with_first: false,
    },
    Member {
        dawn_quest_member: 39,
        base_id: 14649,
        name_id: 11329,
        classjob: 6,
        level: 16,
        hp: 316,
        slot_member: 10003,
        slot_resident: 1042779,
        // Not measured (no enemy hit both it and a player of known defence.)
        damage_taken: 1.0,
        statuses: &[],
        // It struck what was close with its auto-attack (20 and 71 times, for 1.)
        auto_attack: 17235,
        hits: &[],
        // Its median distance from what it hit: 6.9 yalms.
        attack_range: 7.0,
        kit: Kit {
            // Stone every 2.1 s (the median between its spells; 1 s casts), Aero on what it fights every 12 s or so
            // (11.5-13.6, the first 12 s into a fight); Cure on the lowest of the party below 85 % (retail's were
            // at 73-76 % in the median, up to 85 %; 133 of 143 on the player, the tank.)
            gcd: 2.1,
            filler: &[29322],
            burst_every: 12.0,
            first_burst: 12.0,
            burst: &[gcd(29324, 2.1)],
            burst_after_fillers: None,
            opener: None,
            pull: None,
            aoe: None,
            provoke: None,
            defensive: None,
            heal: Some((29317, 85.0)),
            area_heals: &[],
        },
        kit_from: None,
        // Only the duties' story lines (`director:party_npc_yell`), none of its own in either run.
        chatter: &[],
        opens_with_first: false,
    },
];

/// The trials' three (DawnQuestMember 40, 41, 42; the Bowl of Embers with Duty Support in Bob's Chronofoil capture
/// b8432613 of 2026-10-27, registered as 40, 42, 41 under DawnContent 203): the same Marauder, Lancer and Thaumaturge
/// with BNpcBases and names of their own (14650-14652, 11330-11332) and their own ActorControlSelf 276 and 1525 values,
/// fighting with the same kits. Their level and HP there are in `DUTY_LEVELS`. With a tank, the Conjurer (43, registered
/// as 43, 42, 41 in Bob's capture c99fe374), with Stone II for Stone.
pub const TRIAL_MEMBERS: [Member; 4] = [
    Member {
        dawn_quest_member: 40,
        base_id: 14650,
        name_id: 11330,
        slot_member: 10004,
        slot_resident: 1042780,
        // 13952 in both of the capture's attempts at Ifrit (15.6 and 34.6 s into the fight); 13951, 13952 and 13953 in
        // the Thousand Maws of Toto-Rak (Bob's capture caa5e908 of 2026-10-30); 13961 once in Haukke Manor too (his
        // capture 5d9c7d7f of 2026-11-02, with 13952 thrice, 13953 four times and 13951 once.)
        chatter: &[13952, 13951, 13953, 13961],
        opens_with_first: false,
        ..MEMBERS[0]
    },
    Member {
        dawn_quest_member: 41,
        base_id: 14651,
        name_id: 11331,
        slot_member: 10005,
        slot_resident: 1042781,
        chatter: &[],
        ..MEMBERS[1]
    },
    Member {
        dawn_quest_member: 42,
        base_id: 14652,
        name_id: 11332,
        slot_member: 10006,
        slot_resident: 1042782,
        // 13972 (seven times) in the Thousand Maws of Toto-Rak (Bob's capture caa5e908 of 2026-10-30.)
        chatter: &[13972],
        ..MEMBERS[2]
    },
    Member {
        dawn_quest_member: 43,
        base_id: 14653,
        name_id: 11333,
        slot_member: 10007,
        slot_resident: 1042783,
        kit: Kit {
            filler: &[29323],
            ..MEMBERS[3].kit
        },
        ..MEMBERS[3]
    },
];

/// The third set (DawnQuestMember 44-47; Brayflox's Longstop with Duty Support in Bob's Chronofoil capture 44df02fc of
/// 2026-11-03, visit 0.20, registered as 44, 47, 46 under DawnContent 206): the Marauder, Lancer, Thaumaturge and Conjurer
/// again, with BNpcBases 14654-14657 (BNpcNames 11330-11333, the trials' names) and ActorControlSelf 276/1525 values of
/// their own (10008-10011, 1042784-1042787; slots 0-2 held 44, 47, 46). The Lancer (45, 14655) came with a tank's party
/// in the Stone Vigil (his capture 216f28eb of 2026-11-17: slots 0-2 held 47, 46, 45, the Lancer's 10009 and 1042785). Their level and HP there are in `DUTY_LEVELS`.
pub const THIRD_MEMBERS: [Member; 4] = [
    Member {
        dawn_quest_member: 44,
        base_id: 14654,
        name_id: 11330,
        slot_member: 10008,
        slot_resident: 1042784,
        kit: Kit {
            // At 32 its combo has a third step (29301), and its burst one of each of its stronger actions and 29768
            // (58, 58 and 54 uses), not two of each: 26230 and 29303 on itself, 29764, 29765, 29768, then 29766 on
            // itself, the same gaps.
            filler: &[29299, 29300, 29301],
            burst: &[
                ability(26230, 1.07),
                on_self(29303, 0.18),
                gcd(29764, 1.61),
                gcd(29765, 2.15),
                gcd(29768, 2.14),
                on_self(29766, 1.07),
            ],
            ..TRIAL_MEMBERS[0].kit
        },
        // 13955 six times and 13956 once (Bob's capture 44df02fc.)
        chatter: &[13955, 13956],
        ..TRIAL_MEMBERS[0]
    },
    Member {
        dawn_quest_member: 45,
        base_id: 14655,
        name_id: 11331,
        slot_member: 10009,
        slot_resident: 1042785,
        // As it fought at 41 in the Stone Vigil (the seven runs of Bob's capture 216f28eb of 2026-11-17, a Paladin's
        // party: the only ones with it; what it does at 32 and 34 isn't recorded): five GCD actions in turn every
        // 2.67 s (29305, 29306, 29307, 29305, 29308, from the first again in each fight), and after the first eight
        // and every five from then its burst: 26230 at its target 1.07 s after the last, 29310 on itself 0.18 s on,
        // then 29769, 29770 and 29771 on its GCD with 29311 on itself before the last and 29767 after it (1,478
        // auto-attacks, 545, 307, 302 and 212 fillers, 246, 212 and 200 of the burst's three.) 29304 opens a fight
        // it has to run to (100 times), as before.
        kit: Kit {
            filler: &[29305, 29306, 29307, 29305, 29308],
            burst: &[
                ability(26230, 1.07),
                on_self(29310, 0.18),
                gcd(29769, 1.6),
                gcd(29770, 2.67),
                on_self(29311, 1.07),
                gcd(29771, 1.6),
                on_self(29767, 1.07),
            ],
            burst_after_fillers: Some((8, 5)),
            ..TRIAL_MEMBERS[1].kit
        },
        // 13965 fifteen times and 13966 seven in those runs.
        chatter: &[13965, 13966],
        ..TRIAL_MEMBERS[1]
    },
    Member {
        dawn_quest_member: 46,
        base_id: 14656,
        name_id: 11332,
        slot_member: 10010,
        slot_resident: 1042786,
        // At 41 in the Stone Vigil (Bob's capture 216f28eb of 2026-11-17, seven runs) it had a third spell, 29316
        // (384 uses to 29314's 504 and 29315's 462; twice their damage), in turn with the two, and 29313 after the
        // first six of a fight (18.5 s in) and every fourth spell from then (12.3 s apart; up to three enemies hit,
        // ten times the others' damage). At 32 and 34 it showed neither 29316 nor that order.
        kit_from: Some((
            41,
            Kit {
                filler: &[29314, 29315, 29316],
                burst: &[gcd(29313, 3.07)],
                burst_after_fillers: Some((6, 3)),
                ..TRIAL_MEMBERS[2].kit
            },
        )),
        // 13975 three times and 13976 twice (Bob's capture 44df02fc.)
        chatter: &[13975, 13976],
        ..TRIAL_MEMBERS[2]
    },
    Member {
        dawn_quest_member: 47,
        base_id: 14657,
        name_id: 11333,
        slot_member: 10011,
        slot_resident: 1042787,
        ..TRIAL_MEMBERS[3]
    },
];

/// The fourth set (DawnQuestMember 48-51; Castrum Meridianum, the Praetorium and the Porta Decumana with Duty Support,
/// DawnContent 210, 211 and 212: Connor's Chronofoil capture af05916c of 2026-11-09, registered as 48, 50, 49, and
/// Bob's 9ba7d981 of 2026-11-17, registered as 48, 51, 50): the Marauder, Lancer, Thaumaturge and Conjurer again, level
/// 50, with BNpcBases 14658-14661, BNpcNames 11334-11337 and ActorControlSelf 276/1525 values 10012-10015 and
/// 1042788-1042791. Their kits are what they did in the Porta Decumana (visits 0.12 and 0.18, 18 minutes each): the
/// fight's mechanics kept breaking their turns, so the order is from the stretches nothing broke.
pub const FOURTH_MEMBERS: [Member; 4] = [
    Member {
        dawn_quest_member: 48,
        base_id: 14658,
        name_id: 11334,
        level: 50,
        hp: 4375,
        slot_member: 10012,
        slot_resident: 1042788,
        kit: Kit {
            // 29299, 29300, 29301 twice round, then 26230, 29303, 29764, 29765, 29302 (the third set's 29768 here)
            // and 29766, 23 s from burst to burst (417 fillers and 239 bursts' steps of each kind in the two runs.)
            filler: &[29299, 29300, 29301],
            burst: &[
                ability(26230, 1.07),
                on_self(29303, 0.18),
                gcd(29764, 1.61),
                gcd(29765, 2.15),
                gcd(29302, 2.14),
                on_self(29766, 1.07),
            ],
            ..TRIAL_MEMBERS[0].kit
        },
        // 13958 once (Connor's run.)
        chatter: &[13958],
        ..TRIAL_MEMBERS[0]
    },
    Member {
        dawn_quest_member: 49,
        base_id: 14659,
        name_id: 11335,
        level: 50,
        hp: 3132,
        slot_member: 10013,
        slot_resident: 1042789,
        kit: Kit {
            // Six GCD actions in turn every 2.67 s (29305, 29306, 29307, 29305, 29308, 29309), then its burst: 26230,
            // 29310 on itself, 29769, 29774, 29311 on itself, 29773, 29767 on itself (the third set's 29770 and 29771
            // are 29774 and 29773 here), 24 s from burst to burst when nothing broke its turn (Connor's run: 107
            // fillers, 35 bursts.)
            filler: &[29305, 29306, 29307, 29305, 29308, 29309],
            burst: &[
                ability(26230, 1.07),
                on_self(29310, 0.18),
                gcd(29769, 1.6),
                gcd(29774, 2.67),
                on_self(29311, 1.07),
                gcd(29773, 1.6),
                on_self(29767, 1.07),
            ],
            burst_after_fillers: Some((9, 6)),
            ..TRIAL_MEMBERS[1].kit
        },
        // 14407 and 13968 once each (Connor's run): the duty's lines, not its own.
        chatter: &[],
        ..TRIAL_MEMBERS[1]
    },
    Member {
        dawn_quest_member: 50,
        base_id: 14660,
        name_id: 11336,
        level: 50,
        hp: 2770,
        slot_member: 10014,
        slot_resident: 1042790,
        // As the third set's at 41: 29314, 29315, 29316 in turn and 29313 after every third (12 s apart: 85, 82, 85
        // and 107 uses in the two runs.)
        kit: Kit {
            filler: &[29314, 29315, 29316],
            burst: &[gcd(29313, 3.07)],
            burst_after_fillers: Some((3, 3)),
            ..TRIAL_MEMBERS[2].kit
        },
        kit_from: None,
        // 13978 and 13979 (three and two times in the two runs.)
        chatter: &[13978, 13979],
        ..TRIAL_MEMBERS[2]
    },
    Member {
        dawn_quest_member: 51,
        base_id: 14661,
        name_id: 11337,
        level: 50,
        hp: 2796,
        slot_member: 10015,
        slot_resident: 1042791,
        kit: Kit {
            // 29323 every 2.1 s and 29325 every 19 s (152 and 59 uses in Bob's run); 29318 on the lowest of the party
            // (28 times: 1654 to 1732 a heal), and with most of them hurt 29321 (15: 510 to 541 to each and status
            // 150) and 29320 (11: 816 to 865 to each) in turn, three seconds apart.
            filler: &[29323],
            burst_every: 19.0,
            first_burst: 10.0,
            burst: &[gcd(29325, 2.1)],
            heal: Some((29318, 85.0)),
            area_heals: &[29321, 29320],
            ..MEMBERS[3].kit
        },
        ..TRIAL_MEMBERS[3]
    },
];

/// The fifth set (DawnQuestMember 52-55; Snowcloak with Duty Support, DawnContent 213: Bob's Chronofoil captures
/// 44b21690, a White Mage, registered with 52, 54 and 53; ae9f13ce, a Paladin, with the Conjurer for the Marauder; and
/// 7cf9b2be, a Summoner, with it for the Lancer; 2026-12-23): the Marauder on a base of its own (14733), the others on the
/// fourth set's (14659 to 14661), under the trials' names (11330-11333), level 50 with 7043, 5042, 4459 and 4501 HP,
/// ActorControlSelf 276/1525 values 10016-10019 and 1043427-1043430. They fight as the fourth set does (the Marauder's 86,
/// 77 and 67 fillers to 44 bursts, the Lancer's 94, 49, 47, 39 and 35 to 38, the Thaumaturge's 81, 74 and 70 to 60 of
/// 29313, the Conjurer's 190 of 29323 to 76 of 29325), harder (`hits`).
pub const FIFTH_MEMBERS: [Member; 4] = [
    Member {
        dawn_quest_member: 52,
        base_id: 14733,
        name_id: 11330,
        hp: 7043,
        slot_member: 10016,
        slot_resident: 1043427,
        // 642 to the player's 1642 of the second boss's 29582 (six), 348 to 855 of 2225 (six), 350 to 882 of 3079
        // (three): 0.39 to 0.41.
        damage_taken: 0.4,
        // 13957, 13958 and 13959.
        chatter: &[13957, 13958, 13959],
        ..FOURTH_MEMBERS[0]
    },
    Member {
        dawn_quest_member: 53,
        base_id: 14659,
        name_id: 11331,
        hp: 5042,
        slot_member: 10017,
        slot_resident: 1043428,
        damage_taken: 0.86,
        hits: &[
            (17059, 35.0),
            (29304, 358.5),
            (29305, 357.5),
            (29306, 362.0),
            (29307, 718.0),
            (29308, 358.0),
            (29309, 722.0),
            (29769, 1083.0),
            (29773, 3545.0),
            (29774, 1427.5),
        ],
        // 13968, 13969 and 13970.
        chatter: &[13968, 13969, 13970],
        ..FOURTH_MEMBERS[1]
    },
    Member {
        dawn_quest_member: 54,
        base_id: 14660,
        name_id: 11332,
        hp: 4459,
        slot_member: 10018,
        slot_resident: 1043429,
        hits: &[
            (17235, 1.0),
            (29313, 2231.0),
            (29314, 395.0),
            (29315, 401.0),
            (29316, 788.0),
        ],
        // 13978, 13979 and 13980.
        chatter: &[13978, 13979, 13980],
        ..FOURTH_MEMBERS[2]
    },
    Member {
        dawn_quest_member: 55,
        base_id: 14661,
        name_id: 11333,
        hp: 4501,
        slot_member: 10019,
        slot_resident: 1043430,
        // Its heals are the fourth set's (29318 1675, 29320 835, 29321 525 in the median of 191, 26 and 32), its blows
        // 214 and 249 (29323) and 2354 and 2770 (29325) in the two runs.
        hits: &[(17235, 1.0), (29323, 231.0), (29325, 2562.0)],
        // 13988, twice in the one run and never in the other.
        chatter: &[13988],
        kit: Kit {
            // 29325 every 14.6 s (136 uses.)
            burst_every: 14.6,
            ..FOURTH_MEMBERS[3].kit
        },
        ..FOURTH_MEMBERS[3]
    },
];

/// The level the members come at in a duty (its ContentFinderCondition) and each one's HP there, by
/// `dawn_quest_member`: retail's Sastasha members were level 15 (Bob's capture of 2026-10-23), the Tam-Tara
/// Deepcroft's the same three at 16 with 443, 347 and 316 HP (his capture of 2026-10-24, 3ec702a8 visit 0.3), the
/// Copperbell Mines' at 17 with 476, 372 and 339 (his capture of 2026-10-25, bd298651 visit 0.5.) A duty not here
/// takes the member's own `level` and `hp`.
/// The Conjurer (39, 43) the same (Bob's captures c99fe374 and cc62ad94 of 2026-10-28): 293 HP at 15 in Sastasha, 316 at
/// 16, 339 at 17, 432 at 20.
pub const DUTY_LEVELS: [(u16, u8, &[(u8, u32)]); 11] = [
    (4, 15, &[(36, 411), (37, 322), (38, 293), (39, 293)]),
    (2, 16, &[(36, 443), (37, 347), (38, 316), (39, 316)]),
    (3, 17, &[(36, 476), (37, 372), (38, 339), (39, 339)]),
    // The Bowl of Embers (Bob's capture b8432613 of 2026-10-27, visit 0.16): the trials' three at 20.
    (56, 20, &[(40, 618), (41, 469), (42, 428), (43, 432)]),
    // The Thousand Maws of Toto-Rak (Bob's capture caa5e908 of 2026-10-30, visit 0.15): the trials' three (40, 42 and the
    // Conjurer, 43) at 24 with 842, 583 and 588. The Lancer (41) wasn't there: 639 is a guess, the Marauder's HP by the
    // Lancer's share of it at 20 (469 of 618.)
    (1, 24, &[(40, 842), (41, 639), (42, 583), (43, 588)]),
    // Haukke Manor (Bob's capture 5d9c7d7f of 2026-11-02, visit 0.2): the Marauder, the Thaumaturge and the Conjurer
    // (40, 42, 43) at 28 with 1026, 710 and 717. The Lancer (41) wasn't there: 779 is a guess, the Marauder's HP by the
    // Lancer's share of it at 20 (469 of 618.)
    (6, 28, &[(40, 1026), (41, 779), (42, 710), (43, 717)]),
    // Brayflox's Longstop (Bob's capture 44df02fc of 2026-11-03, visit 0.20): the third set's Marauder, Thaumaturge and
    // Conjurer (44, 46, 47) at 32 with 1476, 1013 and 1022. The Lancer (45) wasn't there: 1120 is a guess, the
    // Marauder's HP by the Lancer's share of it at 20 (469 of 618.)
    (8, 32, &[(44, 1476), (45, 1120), (46, 1013), (47, 1022)]),
    // The Navel (Bob's capture 650dbfd8 of 2026-11-06, visit 0.1, during Lord of Crags): the third set's Marauder,
    // Thaumaturge and Conjurer (44, 46, 47) at 34 with 1607, 1103 and 1113. The Lancer (45) wasn't there: 1220 is a
    // guess, the Marauder's HP by the Lancer's share of it at 20 (469 of 618.)
    (57, 34, &[(44, 1607), (45, 1220), (46, 1103), (47, 1113)]),
    // The Stone Vigil (Bob's capture 1cefedf4 of 2026-11-07, visit 0.1, during In Pursuit of the Past): the third set's
    // Marauder, Thaumaturge and Conjurer (44, 46, 47) at 41 with 2422, 1662 and 1678. The Lancer (45) had 1884 there
    // with a Paladin (his capture 216f28eb of 2026-11-17, seven runs: 45, 46, 47 with the same 1662 and 1678.)
    (11, 41, &[(44, 2422), (45, 1884), (46, 1662), (47, 1678)]),
    // The Porta Decumana (Connor's Chronofoil capture af05916c of 2026-11-09, visit 0.12, and Bob's 9ba7d981 of
    // 2026-11-17, visit 0.18): the fourth set at 50, the Marauder with 4375 in both, the Lancer 3132 (Connor's), the
    // Thaumaturge 2770 in both, the Conjurer 2796 (Bob's).
    (830, 50, &[(48, 4375), (49, 3132), (50, 2770), (51, 2796)]),
    // Snowcloak (Bob's captures 44b21690, ae9f13ce and 7cf9b2be of 2026-12-23): the fifth set at 50.
    (27, 50, &[(52, 7043), (53, 5042), (54, 4459), (55, 4501)]),
];

impl Member {
    /// How it fights at `level`: its kit, or the one it has from a level on.
    pub fn kit_at(&self, level: u8) -> &Kit {
        match &self.kit_from {
            Some((from, kit)) if level >= *from => kit,
            _ => &self.kit,
        }
    }
}

/// A member's level and HP in the duty `content_finder_condition`.
pub fn level_and_hp(member: &Member, content_finder_condition: u16) -> (u8, u32) {
    DUTY_LEVELS
        .iter()
        .find(|(duty, _, _)| *duty == content_finder_condition)
        .and_then(|(_, level, hps)| {
            hps.iter()
                .find(|(id, _)| *id == member.dawn_quest_member)
                .map(|(_, hp)| (*level, *hp))
        })
        .unwrap_or((member.level, member.hp))
}

/// The recorded member the client means by `dawn_quest_member`, if it's one of them.
pub fn member(dawn_quest_member: u8) -> Option<&'static Member> {
    MEMBERS
        .iter()
        .chain(TRIAL_MEMBERS.iter())
        .chain(THIRD_MEMBERS.iter())
        .chain(FOURTH_MEMBERS.iter())
        .chain(FIFTH_MEMBERS.iter())
        .find(|member| member.dawn_quest_member == dawn_quest_member)
}

/// The members the client chose in its Duty Support registration: one byte each in the word after the DawnContent
/// (`RegisterDutySupport`'s unk1), in party slot order, up to the first 0. Retail's run sent 0x00252624: 36, 38, 37.
/// The words after it aren't members: Bob's client sent 0x6FFF in the third (Kawari read it as members 255 and 111,
/// and a Player NPC joined for them: his bundle of 2026-10-23.)
pub fn chosen_members(words: [u32; 4]) -> Vec<u8> {
    words[0]
        .to_le_bytes()
        .into_iter()
        .take_while(|byte| *byte != 0)
        .collect()
}

/// Lines between fights' chatter: the members spoke every few minutes of fighting (10 lines in 30 minutes.)
const CHATTER_MIN: f32 = 150.0;
const CHATTER_MAX: f32 = 400.0;
/// The tank's first line came 2.7 s into the first fight.
const FIRST_LINE_AFTER: f32 = 2.7;
/// A fight this long after the last action is a new one (the opener again.)
const NEW_FIGHT_AFTER: Duration = Duration::from_secs(8);

/// Where a member is in its kit, and when it next talks.
#[derive(Debug, Clone)]
pub struct MemberState {
    pub member: &'static Member,
    /// Its party slot (the client's order.)
    pub slot: u8,
    /// Its kit at the level it came at (`Member::kit_at`.)
    kit: &'static Kit,
    filler: usize,
    /// The fillers since its last burst (or the fight's start), and whether this fight has had a burst.
    fillers_since_burst: u8,
    bursted: bool,
    burst: Option<usize>,
    burst_ready: Option<Instant>,
    last_action: Option<Instant>,
    last_gcd: Option<Instant>,
    opened: bool,
    provoke_ready: Option<Instant>,
    defensive_ready: Option<Instant>,
    next_line: Option<(Instant, u32)>,
    spoke_first: bool,
}

impl MemberState {
    pub fn new(member: &'static Member, slot: u8, level: u8) -> Self {
        Self {
            member,
            slot,
            kit: member.kit_at(level),
            filler: 0,
            fillers_since_burst: 0,
            bursted: false,
            burst: None,
            burst_ready: None,
            last_action: None,
            last_gcd: None,
            opened: false,
            provoke_ready: None,
            defensive_ready: None,
            next_line: None,
            spoke_first: false,
        }
    }

    fn since(at: Option<Instant>, now: Instant) -> f32 {
        at.map(|at| now.duration_since(at).as_secs_f32())
            .unwrap_or(f32::INFINITY)
    }

    /// Something else used its GCD (the tank's pull or area combo.)
    pub fn used_gcd(&mut self, now: Instant) {
        if self.burst_ready.is_none() {
            self.burst_ready = Some(now + Duration::from_secs_f32(self.kit.first_burst));
        }
        self.last_gcd = Some(now);
        self.last_action = Some(now);
        self.opened = true;
    }

    /// Out of combat: the next fight starts with its opener again.
    pub fn out_of_combat(&mut self, now: Instant) {
        if Self::since(self.last_action, now) >= NEW_FIGHT_AFTER.as_secs_f32() {
            self.opened = false;
            self.burst = None;
            self.burst_ready = None;
            // Its fillers from the first again (retail's Lancer and Thaumaturge began every fight of seven runs
            // with theirs: Bob's capture 216f28eb.)
            self.filler = 0;
            self.fillers_since_burst = 0;
            self.bursted = false;
        }
    }

    /// Its next action, if one is due: `(action, on itself)`. `in_reach` is whether its target is close enough for
    /// its attacks, `in_range` for its opener.
    pub fn choose(&mut self, now: Instant, in_reach: bool, in_range: bool) -> Option<(u32, bool)> {
        let kit = self.kit;
        if !self.opened {
            if let Some(opener) = kit.opener {
                if !in_range {
                    return None;
                }
                self.opened = true;
                self.used_gcd(now);
                return Some((opener, false));
            }
            self.opened = true;
        }

        // A burst under way goes on step by step.
        if self.burst.is_none()
            && !kit.burst.is_empty()
            && in_reach
            && match kit.burst_after_fillers {
                Some((first, later)) => {
                    self.fillers_since_burst >= if self.bursted { later } else { first }
                }
                None => self.burst_ready.is_some_and(|ready| now >= ready),
            }
            && Self::since(self.last_action, now) >= kit.burst[0].after
        {
            self.burst = Some(0);
            self.bursted = true;
            self.fillers_since_burst = 0;
            self.burst_ready = Some(now + Duration::from_secs_f32(kit.burst_every));
        }
        if let Some(index) = self.burst {
            let step = kit.burst[index];
            if Self::since(self.last_action, now) < step.after || !(in_reach || step.on_self) {
                return None;
            }
            self.burst = (index + 1 < kit.burst.len()).then_some(index + 1);
            self.last_action = Some(now);
            if step.gcd {
                self.last_gcd = Some(now);
            }
            return Some((step.action, step.on_self));
        }

        if in_reach && !kit.filler.is_empty() && Self::since(self.last_gcd, now) >= kit.gcd {
            let action = kit.filler[self.filler % kit.filler.len()];
            self.filler += 1;
            self.fillers_since_burst = self.fillers_since_burst.saturating_add(1);
            self.used_gcd(now);
            return Some((action, false));
        }
        None
    }

    /// The tank's provoke on an enemy it's taking off someone else, if it's ready.
    pub fn provoke(&mut self, now: Instant) -> Option<u32> {
        let (action, cooldown) = self.kit.provoke?;
        if self.provoke_ready.is_some_and(|ready| now < ready) {
            return None;
        }
        self.provoke_ready = Some(now + Duration::from_secs_f32(cooldown));
        self.last_action = Some(now);
        Some(action)
    }

    /// Its defensive ability on itself, with `enemies` fighting the party, if it's ready.
    pub fn defensive(&mut self, now: Instant, enemies: usize) -> Option<u32> {
        let (action, needs, cooldown) = self.kit.defensive?;
        if enemies < needs || self.defensive_ready.is_some_and(|ready| now < ready) {
            return None;
        }
        // Between GCD actions, as retail's came (1.07 s after the area combo.)
        if Self::since(self.last_action, now) < 1.0 {
            return None;
        }
        self.defensive_ready = Some(now + Duration::from_secs_f32(cooldown));
        self.last_action = Some(now);
        Some(action)
    }

    /// The line it says now, while the party fights, if it's time.
    pub fn chatter(&mut self, now: Instant) -> Option<u32> {
        let lines = self.member.chatter;
        if lines.is_empty() {
            return None;
        }
        let Some((at, line)) = self.next_line else {
            let (after, line) = if self.member.opens_with_first && !self.spoke_first {
                (FIRST_LINE_AFTER, lines[0])
            } else {
                (
                    CHATTER_MIN + fastrand::f32() * (CHATTER_MAX - CHATTER_MIN),
                    lines[fastrand::usize(..lines.len())],
                )
            };
            self.next_line = Some((now + Duration::from_secs_f32(after), line));
            return None;
        };
        if now < at {
            return None;
        }
        self.spoke_first = true;
        let after = CHATTER_MIN + fastrand::f32() * (CHATTER_MAX - CHATTER_MIN);
        self.next_line = Some((
            now + Duration::from_secs_f32(after),
            lines[fastrand::usize(..lines.len())],
        ));
        Some(line)
    }
}

/// The party role a director names a speaker by: "tank", "healer", "melee" or "ranged" (the ClassJob sheet's Role.)
pub fn role_name(role_column: u8) -> &'static str {
    match role_column {
        1 => "tank",
        2 => "melee",
        3 => "ranged",
        4 => "healer",
        _ => "",
    }
}

/// A story line the director queued for whoever plays `role` in the party (`director:party_npc_yell`).
#[derive(Debug, Clone)]
pub struct QueuedYell {
    pub at: Instant,
    pub role: String,
    pub yell: u32,
    /// Said instead by this role when no party NPC plays `role`: retail's lines for a role the player played went to
    /// another member as a line of its own (Bob's Chronofoil capture c99fe374 of 2026-10-28, a tank: the Tam-Tara
    /// Deepcroft's last line 14313 from the Conjurer, not 14312 from the tank; the Copperbell Mines' first boss's 14319
    /// from the Thaumaturge, not 14318), at the same moment (26.8 and 6.2 s against 26.5 and 6.8.)
    pub otherwise: Option<(String, u32)>,
}

/// Queues a story line for the party NPC playing `role`, `delay` seconds from now. Nobody of that role: `otherwise`'s
/// line from its role, else it's dropped (also when the one of that role has fallen.)
pub fn queue_yell(
    instance: &mut Instance,
    role: &str,
    yell: u32,
    delay: f32,
    otherwise: Option<(String, u32)>,
) {
    instance.party_npc_yells.push(QueuedYell {
        at: Instant::now() + Duration::from_secs_f32(delay.max(0.0)),
        role: role.to_lowercase(),
        yell,
        otherwise: otherwise.map(|(role, yell)| (role.to_lowercase(), yell)),
    });
}

/// Has a party NPC yell a line (NpcYell): its speech bubble and the line in chat, under its BNpcName as retail sent it.
pub fn yell(
    network: &Arc<Mutex<NetworkState>>,
    instance: &Instance,
    actor_id: ObjectId,
    yell: u32,
) {
    let Some(state) = instance
        .party_bots
        .get(&actor_id)
        .and_then(|bot| bot.party_npc.as_ref())
    else {
        return;
    };
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::NpcYell {
        object_id: ObjectTypeId {
            object_id: actor_id,
            object_type: ObjectTypeKind::None,
        },
        name_id: state.member.name_id,
        npc_yell_id: yell,
        param1: 0,
        param2: 0,
        param3: 0,
        param4: 0,
    });
    network.lock().send_to_instance(
        ObjectId::default(),
        instance,
        FromServer::PacketSegment(ipc, actor_id),
        DestinationNetwork::ZoneClients,
    );
}

/// The story lines that are due: each goes to the living party NPC of its role.
pub fn update_yells(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    now: Instant,
) {
    if instance.party_npc_yells.is_empty() {
        return;
    }
    let (due, later): (Vec<QueuedYell>, Vec<QueuedYell>) =
        std::mem::take(&mut instance.party_npc_yells)
            .into_iter()
            .partition(|queued| queued.at <= now);
    instance.party_npc_yells = later;
    let role_of = |state: &MemberState| {
        let role = game_data
            .lock()
            .classjob_role(state.member.classjob)
            .map(|(role, _, _)| role)
            .unwrap_or_default();
        role_name(role)
    };
    // The living party NPC playing `role`, and whether one plays it at all.
    let speaker_of = |role: &str| {
        let mut plays = false;
        let mut speaker = None;
        for (id, bot) in &instance.party_bots {
            let Some(state) = bot.party_npc.as_ref() else {
                continue;
            };
            if role_of(state) != role {
                continue;
            }
            plays = true;
            if instance
                .find_actor(*id)
                .is_some_and(|actor| actor.get_common_spawn().health_points > 0)
            {
                speaker = Some(*id);
            }
        }
        (plays, speaker)
    };
    for queued in due {
        let (plays, speaker) = speaker_of(&queued.role);
        let line = match (&queued.otherwise, plays) {
            (Some((other, line)), false) => speaker_of(other).1.map(|id| (id, *line)),
            _ => speaker.map(|id| (id, queued.yell)),
        };
        // Line 0: nothing (a line only said when nobody plays `role`.)
        if let Some((speaker, line)) = line.filter(|(_, line)| *line != 0) {
            yell(network, instance, speaker, line);
        }
    }
}

/// Spawns `member` for the player `leader` in their instance, in party slot `slot`. Returns its actor ID.
fn spawn_member(
    instance: &mut Instance,
    game_data: &mut GameData,
    leader: ObjectId,
    member: &'static Member,
    slot: u8,
) -> Option<ObjectId> {
    let (_, _, look, _, npc_equip, behavior) = game_data.find_bnpc(member.base_id)?;
    let gear = game_data
        .get_npc_equip(npc_equip as u32)
        .unwrap_or_default();
    let (role_column, _, _) = game_data.classjob_role(member.classjob)?;
    let (level, hp) = level_and_hp(member, instance.content_finder_condition_id);

    // Its stats: a player's of its class, race and level in the best gear it could wear then, with retail's HP.
    let wearable = game_data.wearable_restrictions(look.race, look.gender);
    let best = game_data.best_gear(member.classjob, level, &wearable);
    let items: Vec<u32> = best.iter().map(|(_, id)| *id).collect();
    // Its weapon counts as a player's does (f(WD), `stats.rs`): without it, until 2026-11-12, its hits and heals got
    // only the level's share of f(WD), not the weapon's damage, wherever its timeline has no recorded amount for them.
    let weapon = best
        .iter()
        .find(|(slot, _)| *slot == party_bot::MAIN_HAND)
        .map(|(_, id)| *id);
    let mut parameters = party_bot::bot_parameters(
        game_data,
        member.classjob,
        look.tribe as u8,
        level,
        &items,
        weapon,
    )?;
    parameters.hp = hp;

    let leader_actor = instance.find_actor(leader)?;
    let (position, facing) = (leader_actor.position().0, leader_actor.rotation());

    let mut status_effects = [StatusEffect::default(); 30];
    for (index, status) in member.statuses.iter().enumerate().take(30) {
        status_effects[index] = StatusEffect {
            effect_id: *status,
            ..Default::default()
        };
    }
    let spawn = SpawnNpc {
        common: CommonSpawn {
            base_id: member.base_id,
            name_id: member.name_id,
            // Retail's: 1, 5, 9 by party slot, whoever is in it (Bob's captures of 2026-10-23 and c99fe374.)
            pet_id: 1 + 4 * slot as u32,
            handler_id: instance
                .find_actor(leader)
                .map(|actor| actor.get_common_spawn().handler_id)
                .unwrap_or_default(),
            owner_id: leader,
            max_health_points: hp,
            health_points: hp,
            // Retail's: 3,000 MP, behavior 634 (the BNpcBase's), display flags 0x40000.
            max_resource_points: 3000,
            resource_points: 3000,
            behavior,
            display_flags: DisplayFlag::UNK1,
            object_kind: ObjectKind::BattleNpc(BattleNpcSubKind::NpcPartyMember),
            battalion: 0,
            model_chara: 0,
            level,
            classjob_id: member.classjob,
            position: Position(position),
            rotation: facing,
            look,
            main_weapon_model: gear.main_weapon_model,
            sec_weapon_model: gear.sec_weapon_model,
            models: gear.models,
            glasses_ids: gear.glasses_ids,
            status_effects,
            ..Default::default()
        },
        // Retail sent 0x2 (HOSTILE) for them, which Kawari reads as an enemy's; left out, as for the bots shown as
        // party members. Its link range was 20, as other NPCs'.
        character_data_flags: CharacterDataFlag::empty(),
        normal_scaling: true,
        link_range: 20,
        ..Default::default()
    };

    let actor_id = Instance::generate_actor_id();
    let config = get_config();
    // Its timeline (`resources/timelines/*_<base>.json`) is its auto-attack, hitbox and what its actions did on retail.
    instance.insert_npc(actor_id, spawn, &config, game_data);
    if let Some(NetworkedActor::Npc {
        timeline,
        parameters: npc_parameters,
        state,
        ..
    }) = instance.find_actor_mut(actor_id)
    {
        timeline.autoattack_action_id = member.auto_attack;
        timeline.attack_range = member.attack_range;
        timeline.rotation = None;
        for (action, amount) in member.hits {
            timeline.recorded_amounts.entry(*action).or_default().npcs = Some(*amount);
        }
        *npc_parameters = parameters;
        *state = NpcState::Follow;
    }

    let order = instance
        .party_bots
        .values()
        .filter(|bot| bot.leader == leader)
        .map(|bot| bot.order + 1)
        .max()
        .unwrap_or(0);
    let mut bot = PartyBot::new(
        leader,
        BotRole::from_classjob_role(role_column),
        member.attack_range,
        order,
    );
    let kit = member.kit_at(level);
    bot.pull_action = kit.pull;
    bot.aoe_action = kit.aoe;
    if let Some((heal, below)) = kit.heal {
        bot.heal_action = Some(heal);
        bot.heal_below = below;
    }
    bot.area_heals = kit.area_heals;
    bot.party_npc = Some(MemberState::new(member, slot, level));
    instance.party_bots.insert(actor_id, bot);
    tracing::info!(
        "Party NPC {} (BNpcBase {}, class {}, level {}) joined {leader} in slot {slot} as {actor_id}",
        member.name_id,
        member.base_id,
        member.classjob,
        level
    );
    Some(actor_id)
}

/// Spawns the recorded members a player who registered through Duty Support chose, in their instance. Returns the
/// party NPCs' actor IDs and the roles they play (ClassJob Role), so party bots can take the rest (members nobody has
/// recorded yet.)
pub fn fill_duty_support(
    instance: &mut Instance,
    game_data: &mut GameData,
    leader: ObjectId,
    chosen: &[u8],
) -> (Vec<ObjectId>, Vec<u8>) {
    let mut spawned = Vec::new();
    let mut roles = Vec::new();
    let mut unknown = Vec::new();
    for (slot, wanted) in chosen.iter().enumerate() {
        let Some(member) = member(*wanted) else {
            unknown.push(*wanted);
            continue;
        };
        if let Some(actor_id) = spawn_member(instance, game_data, leader, member, slot as u8) {
            spawned.push(actor_id);
            if let Some((role, _, _)) = game_data.classjob_role(member.classjob) {
                roles.push(role);
            }
        }
    }
    if !unknown.is_empty() {
        tracing::warn!(
            "Duty Support: no recording of members {unknown:?} yet; party bots take their roles"
        );
    }
    (spawned, roles)
}

/// Tells the leader's client about its party NPCs as retail did on entering (per slot, last first: ActorControlSelf
/// 257 with the slot and the member, 276 with the slot and its member number, 1525 with the slot and its ENpcResident),
/// then sends each member's StatusEffectList, from which the client's party list shows its class, level and HP.
pub fn announce(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance, leader: ObjectId) {
    let mut members: Vec<(ObjectId, &MemberState)> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.leader == leader)
        .filter_map(|(id, bot)| bot.party_npc.as_ref().map(|state| (*id, state)))
        .collect();
    if members.is_empty() {
        return;
    }
    members.sort_by_key(|(_, state)| std::cmp::Reverse(state.slot));
    let send = |category: ActorControlCategory| {
        network.lock().send_to_by_actor_id(
            leader,
            FromServer::ActorControlSelf(category),
            DestinationNetwork::ZoneClients,
        );
    };
    // Retail's first: no pet (slot 0, nobody, 1, 1.)
    send(ActorControlCategory::SetupPet {
        owner_id: leader,
        pet_id: 0,
        pet_actor_id: ObjectId::default(),
        unk2: 1,
        unk3: 1,
    });
    for (actor_id, state) in &members {
        send(ActorControlCategory::SetupPet {
            owner_id: leader,
            pet_id: state.slot as u32,
            pet_actor_id: *actor_id,
            unk2: 1,
            unk3: 2,
        });
        send(ActorControlCategory::Unknown {
            category: 276,
            param1: state.slot as u32,
            param2: 1,
            param3: state.member.slot_member,
            param4: 0,
            param5: 0,
        });
        send(ActorControlCategory::Unknown {
            category: 1525,
            param1: state.slot as u32,
            param2: state.member.slot_resident,
            param3: 0,
            param4: 0,
            param5: 0,
        });
    }
    let members: Vec<ObjectId> = members.into_iter().map(|(actor_id, _)| actor_id).collect();
    for actor_id in members {
        send_effects_list(network.clone(), instance, actor_id);
    }
}

/// The duty was cleared: retail emptied the party slots (ActorControlSelf 257 with each slot and nobody, 1, 2) and
/// took the members away (DeleteActor, 0.3 s later.)
pub fn dismiss(network: &mut NetworkState, instance: &mut Instance) {
    let members: Vec<(ObjectId, ObjectId, u8)> = instance
        .party_bots
        .iter()
        .filter_map(|(id, bot)| {
            bot.party_npc
                .as_ref()
                .map(|state| (*id, bot.leader, state.slot))
        })
        .collect();
    for (actor_id, leader, slot) in members {
        network.send_to_by_actor_id(
            leader,
            FromServer::ActorControlSelf(ActorControlCategory::SetupPet {
                owner_id: leader,
                pet_id: slot as u32,
                pet_actor_id: ObjectId::default(),
                unk2: 1,
                unk3: 2,
            }),
            DestinationNetwork::ZoneClients,
        );
        instance.party_bots.remove(&actor_id);
        network.remove_actor(instance, actor_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retails_registration() {
        // Bob's capture: RegisterDutySupport's first word after the DawnContent was 0x00252624.
        assert_eq!(chosen_members([0x0025_2624, 0, 0, 0]), vec![36, 38, 37]);
        // Bob's Kawari client (his bundle of 2026-10-23): something else in the third word.
        assert_eq!(
            chosen_members([0x0025_2624, 0, 0x6FFF, 0]),
            vec![36, 38, 37]
        );
        assert_eq!(member(36).map(|m| m.base_id), Some(14646));
        // Snowcloak (Bob's capture 44b21690): 52, 54, 53 under DawnContent 213, the fifth set at 50, on two of the
        // fourth's bases with hits of their own.
        assert_eq!(chosen_members([0x0035_3634, 0, 0, 0]), vec![52, 54, 53]);
        let lancer = member(53).unwrap();
        assert_eq!((lancer.base_id, lancer.name_id), (14659, 11331));
        assert_eq!(level_and_hp(lancer, 27), (50, 5042));
        assert!(lancer.hits.contains(&(29305, 357.5)));
        assert!(member(49).unwrap().hits.is_empty());
        // Its Conjurer (his ae9f13ce and 7cf9b2be): 4501 HP, the fourth's kit with 29325 sooner.
        let conjurer = member(55).unwrap();
        assert_eq!(
            (conjurer.base_id, conjurer.name_id, conjurer.slot_member),
            (14661, 11333, 10019)
        );
        assert_eq!(level_and_hp(conjurer, 27), (50, 4501));
        assert_eq!(conjurer.kit.heal, member(51).unwrap().kit.heal);
        assert_eq!(conjurer.kit.burst_every, 14.6);
        // The Porta Decumana (Connor's capture af05916c: 48, 50, 49 under DawnContent 212; Bob's 9ba7d981: 48, 51,
        // 50), the fourth set at 50 there.
        assert_eq!(chosen_members([0x0031_3230, 0, 0, 0]), vec![48, 50, 49]);
        assert_eq!(chosen_members([0x0032_3330, 0, 0, 0]), vec![48, 51, 50]);
        let fourth: Vec<_> = (48..=51)
            .map(|id| member(id).unwrap())
            .map(|m| {
                (
                    m.base_id,
                    m.name_id,
                    m.classjob,
                    m.slot_member,
                    m.slot_resident,
                )
            })
            .collect();
        assert_eq!(
            fourth,
            vec![
                (14658, 11334, 3, 10012, 1042788),
                (14659, 11335, 4, 10013, 1042789),
                (14660, 11336, 7, 10014, 1042790),
                (14661, 11337, 6, 10015, 1042791),
            ]
        );
        assert_eq!(level_and_hp(member(48).unwrap(), 830), (50, 4375));
        assert_eq!(level_and_hp(member(51).unwrap(), 830), (50, 2796));
        // Its Conjurer heals the lowest with 29318, and everyone with 29321 and 29320 in turn.
        let conjurer = member(51).unwrap().kit_at(50);
        assert_eq!(conjurer.heal, Some((29318, 85.0)));
        assert_eq!(conjurer.area_heals, &[29321, 29320]);
        assert_eq!(member(48).unwrap().kit_at(50).burst[4].action, 29302);
        // Brayflox's Longstop (Bob's capture 44df02fc): 44, 47, 46 under DawnContent 206, at 32 there.
        assert_eq!(chosen_members([0x002E_2F2C, 0, 0, 0]), vec![44, 47, 46]);
        let marauder = member(44).unwrap();
        assert_eq!((marauder.base_id, marauder.classjob), (14654, 3));
        assert_eq!(marauder.kit.filler, &[29299, 29300, 29301]);
        assert_eq!(level_and_hp(marauder, 8), (32, 1476));
        assert_eq!(
            member(47).map(|m| (m.base_id, m.classjob)),
            Some((14657, 6))
        );
        // A tank's (Bob's capture c99fe374): the Conjurer first, 39, 38, 37; 43, 42, 41 in the Bowl of Embers, the
        // Conjurer at 16 in the Tam-Tara Deepcroft and 20 there.
        assert_eq!(chosen_members([0x0025_2627, 0, 0, 0]), vec![39, 38, 37]);
        let conjurer = member(39).unwrap();
        assert_eq!((conjurer.base_id, conjurer.classjob), (14649, 6));
        assert_eq!(level_and_hp(conjurer, 2), (16, 316));
        let trial_conjurer = member(43).unwrap();
        assert_eq!(trial_conjurer.base_id, 14653);
        assert_eq!(trial_conjurer.kit.filler, &[29323]);
        assert_eq!(level_and_hp(trial_conjurer, 56), (20, 432));
        // The Bowl of Embers' registration (Bob's capture b8432613): 40, 42, 41, the trials' three, at 20 there.
        assert_eq!(chosen_members([0x0029_2a28, 0, 0, 0]), vec![40, 42, 41]);
        let marauder = member(40).unwrap();
        assert_eq!((marauder.base_id, marauder.classjob), (14650, 3));
        assert_eq!(level_and_hp(marauder, 56), (20, 618));
        assert_eq!(
            member(42).map(|m| (m.base_id, m.slot_member)),
            Some((14652, 10006))
        );
    }

    #[test]
    fn the_tank_fights_as_retails() {
        let tank = member(36).unwrap();
        let mut state = MemberState::new(tank, 0, tank.level);
        let start = Instant::now();
        let mut used = Vec::new();
        // Ticks of half a second, as the server's.
        for tick in 0..60 {
            let now = start + Duration::from_millis(tick * 500);
            if let Some((action, _)) = state.choose(now, true, true) {
                used.push(action);
            }
        }
        // Its two GCD actions in turn, then its burst once it's had a GCD and its cooldown allows.
        assert_eq!(&used[..2], &[29299, 29300]);
        assert!(used.contains(&26230));
        let burst = used.iter().position(|a| *a == 26230).unwrap();
        assert_eq!(
            &used[burst..burst + 7],
            &[26230, 29303, 29764, 29765, 29764, 29765, 29766]
        );
    }

    /// The third set's Lancer and Thaumaturge at 41, as in the seven Stone Vigil runs of Bob's capture 216f28eb
    /// (2026-11-17): the Lancer's five fillers in turn with its burst after the first eight and every five from
    /// then, with its opener or without; the Thaumaturge's three spells in turn with 29313 after the first six and
    /// every fourth from then; both from the first again in a new fight.
    #[test]
    fn the_third_set_at_41_fights_as_retails() {
        fn fight(state: &mut MemberState, start: Instant, seconds: u64, opener: bool) -> Vec<u32> {
            let mut used = Vec::new();
            for tick in 0..seconds * 2 {
                let now = start + Duration::from_millis(tick * 500);
                // Out of reach for its first tick: the opener's for a fight it has to run to.
                let in_reach = !(opener && tick == 0);
                if let Some((action, _)) = state.choose(now, in_reach, true) {
                    used.push(action);
                }
            }
            used
        }
        const ROUND: [u32; 12] = [
            29305, 29308, 29305, 29306, 29307, 26230, 29310, 29769, 29770, 29311, 29771, 29767,
        ];
        let lancer = member(45).unwrap();
        assert_eq!(level_and_hp(lancer, 11), (41, 1884));
        assert_eq!((lancer.slot_member, lancer.slot_resident), (10009, 1042785));
        let mut state = MemberState::new(lancer, 2, 41);
        let start = Instant::now();
        let used = fight(&mut state, start, 70, true);
        assert_eq!(
            &used[..16],
            &[
                29304, 29305, 29306, 29307, 29305, 29308, 29305, 29306, 29307, 26230, 29310, 29769,
                29770, 29311, 29771, 29767
            ]
        );
        assert_eq!(&used[16..28], &ROUND);
        // The next fight: its opener and the same eight first.
        state.out_of_combat(start + Duration::from_secs(90));
        let used = fight(&mut state, start + Duration::from_secs(90), 60, true);
        assert_eq!(&used[..3], &[29304, 29305, 29306]);
        assert_eq!(used.iter().position(|a| *a == 26230), Some(9));

        let thaumaturge = member(46).unwrap();
        // At 32 (Brayflox's Longstop) its two spells; at 41 the three.
        assert_eq!(thaumaturge.kit_at(32).filler, &[29314, 29315]);
        let mut state = MemberState::new(thaumaturge, 1, 41);
        let used = fight(&mut state, start, 50, false);
        assert_eq!(
            &used[..12],
            &[
                29314, 29315, 29316, 29314, 29315, 29316, 29313, 29314, 29315, 29316, 29313, 29314
            ]
        );
        state.out_of_combat(start + Duration::from_secs(90));
        let used = fight(&mut state, start + Duration::from_secs(90), 10, false);
        assert_eq!(&used[..3], &[29314, 29315, 29316]);
    }

    #[test]
    fn the_lancer_opens_then_alternates() {
        let lancer = member(37).unwrap();
        let mut state = MemberState::new(lancer, 2, lancer.level);
        let now = Instant::now();
        assert_eq!(state.choose(now, false, true), Some((29304, false)));
        let later = now + Duration::from_secs(3);
        assert_eq!(
            state.choose(later, true, true).map(|(a, _)| a).is_some(),
            true
        );
    }

    #[test]
    fn the_first_line_comes_at_the_first_fight() {
        let tank = member(36).unwrap();
        let mut state = MemberState::new(tank, 0, tank.level);
        let now = Instant::now();
        assert_eq!(state.chatter(now), None);
        assert_eq!(state.chatter(now + Duration::from_secs(3)), Some(13951));
    }

    #[test]
    fn each_duty_has_its_level() {
        // Sastasha (ContentFinderCondition 4) at 15, the Tam-Tara Deepcroft (2) at 16, as retail spawned them.
        let tank = member(36).unwrap();
        assert_eq!(level_and_hp(tank, 4), (15, 411));
        assert_eq!(level_and_hp(tank, 2), (16, 443));
        assert_eq!(level_and_hp(member(38).unwrap(), 2), (16, 316));
        assert_eq!(level_and_hp(tank, 9999), (tank.level, tank.hp));
    }
}
