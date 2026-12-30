//! What statuses, traits, critical hits and variance do to a player's (or an enemy's) damage and healing. See
//! docs/src/fork/combat.md, "Damage and healing modifiers".
//!
//! Retail numbers from Bob's Chronofoil captures (Conjurer 1–17, White Mage 80–88): player damage and heals vary about
//! ±5 %; damage is critical (flag 0x20 on the damage effect) about 4 % of the time at levels 1–20 and 12–13 % above,
//! for about 1.35–1.5×; heals have their own critical flag (0x20 in the heal's second byte); direct hits (0x40) are
//! almost never seen early on. The status percentages are the game's tooltips (Status sheet descriptions.)

use kawari::ipc::zone::{DamageElement, DamageKind, DamageType, TargetEffect, TargetEffectKind};

use crate::{StatusEffects, lua::EFFECT_ON_SOURCE};

/// ±5 % on every player hit and heal.
pub const PLAYER_VARIANCE: f32 = 0.05;
/// Direct hits multiply damage by 1.25.
const DIRECT_HIT_MULTIPLIER: f32 = 1.25;
/// The heal effect's critical flag, in its second byte.
const HEAL_CRITICAL: u8 = 0x20;

/// Statuses on whoever deals the damage: (status, physical multiplier, magic multiplier.)
const DAMAGE_DEALT: &[(u16, f32, f32)] = &[
    (76, 1.25, 1.25),   // Fight or Flight
    (125, 1.15, 1.15),  // Raging Strikes
    (1864, 1.10, 1.10), // Lance Charge
    (2720, 1.10, 1.10), // Power Surge
    (2677, 1.10, 1.10), // Surging Tempest
    // The other jobs' own and party buffs, as the job guide (7.x) has them (a party buff on whoever has it; the Astrologian's
    // Balance and Spear at their 6 %, Embolden at the party's 5 %):
    (1185, 1.05, 1.05), // Brotherhood
    (1181, 1.15, 1.15), // Riddle of Fire
    (2703, 1.05, 1.05), // Searing Light
    (1831, 1.20, 1.20), // No Mercy
    (3668, 1.10, 1.10), // Hunter's Instinct
    (2599, 1.03, 1.03), // Arcane Circle
    (1821, 1.05, 1.05), // Standard Finish
    (1822, 1.05, 1.05), // Technical Finish
    (1297, 1.05, 1.05), // Embolden
    (1878, 1.06, 1.06), // Divination
    (3887, 1.06, 1.06), // The Balance
    (3889, 1.06, 1.06), // The Spear
    (3685, 1.05, 1.05), // Starry Muse
    // A quest battle's role statuses (`director::QUEST_BATTLE_ROLE_STATUSES`): tanks' and healers' damage +30 % (Bob's
    // Chronofoil captures: their hits in quest battles against the same characters' elsewhere, 1.26-1.31 times for
    // Gladiators and Paladins, 1.25-1.30 for Conjurers and White Mages; their heals unchanged.) The DPS one (1265)
    // left the Arcanist's damage as it was.
    (1264, 1.30, 1.30),
    (1041, 1.30, 1.30),
    // The Echo of a quest battle begun at Very Easy after a loss (`director::QUEST_BATTLE_ECHO`): twice the damage. Bob's
    // White Mage in quest battle 65, the lost run against the next with it (Chronofoil capture d1c46dff): Stone II
    // 289 a hit (25) against 575 (27), Holy 190 (40) against 405 (26), Aero II 70 against 149.
    (239, 2.0, 2.0),
    // The Porta Decumana's ally's 3014 (5 s after the helpers' 28511, 50 s after 28542 in the last part): everything
    // the party did hit for three times as much while it was on them, to the unit where there's no variance (the Duty
    // Support members' 17235: 1 before, 3 with it, 20 of 20; 17058 9.4 to 28.6; the player's auto-attack 64.6 to
    // 196.9), in Bob's Chronofoil captures 9ba7d981 and 6320ae56. 3013 before it (its three counts) changed nothing.
    (3014, 3.0, 3.0),
    // Shiva's Frost Brand (527, her 2453 on herself, its effect's first byte 10), the Akh Afah Amphitheatre (Hard):
    // Bob's Chronofoil capture d47efb6a of 2026-12-24.
    (527, 1.10, 1.10),
    // The Ultimate Weapon's last battle's ally's 3123 (its effect's first byte is 150, its second 100: HP doubles,
    // `MAX_HP`): the player's hits after it against before, by action, in Bob's Chronofoil captures 9ba7d981,
    // 6320ae56 and 50e72631: the highest of each 2.41 to 2.57 times the highest before (2.49 or 2.50 for 9 of 14
    // actions), the medians 2.3 to 2.8. What the boss did to them didn't change (auto-attacks 151 before, 152 after.)
    (3123, 2.5, 2.5),
    // The Beastmaster's familiars' Tempered Releases, by their texts (`docs/src/fork/beastmaster.md`): King's Will, Frozen
    // Heart, Hypodermic Hustle's Keen Edge; and on an enemy, Seedsower's Seeds Sown.
    (5019, 1.10, 1.0),
    (5020, 1.0, 1.25),
    (4848, 1.20, 1.20),
    (4622, 0.90, 0.90),
    // 53, which marauders' and axes' 474 gives them (its effect's first byte 50): Master Musosai's two axes (quest battle
    // 157) hit for 165, 154 and 152 with it and 102 to 107 without (Bob's Chronofoil capture df31880a.) All of it was
    // seen on swings: that it leaves magic alone is a guess.
    (53, 1.50, 1.0),
    MINIMUM_DEALT,
    // On an enemy, from players:
    (1195, 0.90, 0.95), // Feint
    (1203, 0.95, 0.90), // Addle
    (1193, 0.90, 0.90), // Reprisal
];

/// Statuses on whoever deals the damage worth as much as the effect that gave them said (`StatusEffects::strengths`), and
/// what one given without a word is worth, in percent: Fugetsu's effect says 10, and 13 from 78 (its trait; Bob's
/// Chronofoil captures, 291 and 46 times.)
const DAMAGE_DEALT_BY_STRENGTH: &[(u16, i8)] = &[(1298, 13)];

/// Statuses that make their bearer quicker or slower, by as much as the effect that gave them said (percent, signed:
/// -20 takes a fifth off), and what one given without a word is worth: the haste in PlayerStats changed with each in
/// Bob's Chronofoil captures (100 to 90 with Fuka at 50, 80 with Presence of Mind 242 times, 85 with 1091, 115 to 160 with
/// Slow), and they multiply: Slow's 120 with Presence of Mind was 96, its 160 128. The others weren't on his own
/// characters: Haste (-30) and Swiftscaled (-15) are here by their effects, Circle of Power and Army's Muse by the
/// Status sheet's text, the same as theirs.
const HASTE: &[(u16, i8)] = &[
    (8, 0),      // Haste
    (9, 0),      // Slow
    (157, -20),  // Presence of Mind
    (738, -15),  // Circle of Power
    (1091, -15), // Haste
    (1299, -13), // Fuka
    (1932, 0),   // Army's Muse
    (3669, -15), // Swiftscaled
    (4962, -15), // Haste (the squirrel's Scamper)
    (1594, -75), // Hundred Fists (the crab's; the Status sheet says 80, its text 75)
];

/// The haste someone with these statuses has, as PlayerStats puts it: 100 is none, less is quicker.
pub fn haste(statuses: &StatusEffects) -> u32 {
    strengths_in(HASTE, statuses).fold(100, |haste, percent| {
        haste * (100 + percent as i32).max(1) as u32 / 100
    })
}

/// How strong each of someone's statuses in `table` is: what its effect said, else what the table says.
fn strengths_in(table: &[(u16, i8)], statuses: &StatusEffects) -> impl Iterator<Item = i8> {
    statuses.strengths().filter_map(move |(id, said)| {
        let (_, unsaid) = table.iter().find(|(status, _)| *status == id)?;
        Some(if said == 0 { *unsaid } else { said })
    })
}

/// How much more someone deals by the statuses whose effect said how much (`DAMAGE_DEALT_BY_STRENGTH`.)
pub fn strength_dealt_multiplier(statuses: &StatusEffects) -> f32 {
    strengths_in(DAMAGE_DEALT_BY_STRENGTH, statuses)
        .map(|percent| 1.0 + percent as f32 / 100.0)
        .product()
}

/// Damage over time keeps what its caster's statuses made of it as it was given: a Samurai's Higanbana (45 a tick) under
/// Fugetsu ticked for 64 and 66 where their Hakaze (180) did 234 and 242 (Bob's Chronofoil captures df31880a and
/// 5f05f877: 60 to its potency with the 10 %, 54 without, before criticals.)
pub fn scale_periodic_by_buffs(periodic: &mut [crate::lua::PeriodicSpec], dealt: f32) {
    for spec in periodic.iter_mut() {
        if spec.kind == crate::lua::PeriodicKind::Damage {
            spec.amount = (spec.amount as f32 * dealt).round() as u32;
        }
    }
}

/// A status that the hit it cuts takes off its bearer, and what they get for it.
pub struct SpentOnAHit {
    pub status: u16,
    /// Added to their job gauge from this level.
    pub gauge: Option<(crate::lua::GaugeField, i16, u8)>,
    /// A status it leaves them: its ID, its strength, how long, and the potency it heals them for over time.
    pub leaves: Option<(u16, i8, f32, u32)>,
}

/// The Samurai's guards, by the game's own text: the next attack does 10 % less and gives 10 Kenki (Third Eye from 52,
/// where Kenki comes in), and Tengentsu leaves its Foresight 9 s: 10 % less still, and 200 over time.
pub const SPENT_ON_A_HIT: &[SpentOnAHit] = &[
    SpentOnAHit {
        status: 1232, // Third Eye
        gauge: Some((crate::lua::GaugeField::Kenki, 10, 52)),
        leaves: None,
    },
    SpentOnAHit {
        status: 3853, // Tengentsu
        gauge: Some((crate::lua::GaugeField::Kenki, 10, 52)),
        leaves: Some((3854, -10, 9.0, 200)),
    },
];

/// Minimum (438), as the aether's 7872 gives it in The Crimson Duelist (quest battle 161), its effect's first two bytes 166
/// (-90 as a signed one) and 50: X'rhun's hits did 22, 23 and 45 under it where they did 218, 220 and 440 (a tenth), and
/// the hound's on him 871 to 913 where they did 607 just after (once and a half; Bob's Chronofoil capture 5f05f877.)
const MINIMUM_DEALT: (u16, f32, f32) = (438, 0.1, 0.1);
const MINIMUM_TAKEN: (u16, f32) = (438, 1.5);

/// Statuses on whoever takes the damage: (status, multiplier.)
const DAMAGE_TAKEN: &[(u16, f32)] = &[
    MINIMUM_TAKEN,
    (1191, 0.80), // Rampart
    // The Samurai's (their effects' first byte -10): Third Eye and Tengentsu are gone with the hit they cut
    // (`modifiers::SPENT_ON_A_HIT`.)
    (1232, 0.90), // Third Eye
    (3853, 0.90), // Tengentsu
    (3854, 0.90), // Tengentsu's Foresight
    // Shiva's Frost Blade (526, her 2451 on herself): its effect's second byte is 246, -10 as a signed one, and the
    // Status sheet's text takes damage off (the same capture as 527, above.)
    (526, 0.90),
    (74, 0.70),   // Sentinel
    (1856, 0.85), // Sheltron (retail's status, Bob's Chronofoil captures)
    (89, 0.70),   // Vengeance
    (1873, 0.90), // Temperance (the party's status; 1872, the White Mage's, is healing +20 %)
    (3254, 1.10), // Trick Attack (on an enemy)
    (2586, 1.10), // Death's Design (on an enemy: the Reaper's 10 %, here everyone's)
    // The other jobs' mitigation (the job guide, 7.x; physical and magic halves averaged):
    (747, 0.70),  // Shadow Wall
    (746, 0.85),  // Dark Mind
    (2682, 0.90), // Oblation
    (1894, 0.92), // Dark Missionary
    (1832, 0.90), // Camouflage
    (1834, 0.70), // Nebula
    (3838, 0.60), // Great Nebula
    (1839, 0.92), // Heart of Light
    (1840, 0.85), // Heart of Stone
    (2683, 0.85), // Heart of Corundum
    (2684, 0.85), // Clarity of Corundum
    (1951, 0.85), // Tactician
    (1826, 0.85), // Shield Samba
    (849, 0.90),  // Collective Unconscious
    (3890, 0.90), // The Bole
    (3896, 0.90), // Sun Sign
    (2618, 0.90), // Kerachole
    (2619, 0.90), // Taurochole
    (3003, 0.90), // Holos
    (2711, 0.90), // Desperate Measures (Expedient)
    (1174, 0.90), // Intervention
    (1175, 0.85), // Passage of Arms
    (1362, 0.90), // Divine Veil (its barrier as a reduction)
];

/// Statuses on whoever takes the damage that change only one kind of it: (status, physical multiplier, magic multiplier.)
/// The Beastmaster's Beastskin, and its familiars' Tempered Releases (their texts.)
const DAMAGE_TAKEN_BY_KIND: &[(u16, f32, f32)] = &[
    (4621, 0.75, 1.0), // Beastskin
    (4963, 0.80, 1.0), // Physical Vulnerability Down
    (4964, 1.0, 0.80), // Magic Vulnerability Down
    (5180, 1.10, 1.0), // Physical Vulnerability Up
    (5181, 1.0, 1.10), // Magic Vulnerability Up
];

fn damage_taken_by_kind(statuses: &[u16], damage_type: DamageType) -> f32 {
    if matches!(damage_type, DamageType::Unique | DamageType::LimitBreak) {
        return 1.0;
    }
    let physical = is_physical(damage_type);
    DAMAGE_TAKEN_BY_KIND
        .iter()
        .filter(|(id, ..)| statuses.contains(id))
        .map(|(_, on_physical, on_magic)| if physical { *on_physical } else { *on_magic })
        .product()
}

/// Statuses that change what damage of one element does to their bearer (the familiars' Tempered Releases, by their
/// texts): a fifth more for an enemy's resistance down; 15 % less for the party's up, and sometimes none.
const ELEMENT_TAKEN: &[(u16, DamageElement, f32)] = &[
    (5021, DamageElement::Water, 1.20),
    (5022, DamageElement::Air, 1.20),
    (5023, DamageElement::Fire, 1.20),
    (5024, DamageElement::Lightning, 1.20),
    (5025, DamageElement::Earth, 1.20),
    (5026, DamageElement::Ice, 1.20),
    (4997, DamageElement::Fire, 0.85),
    (4998, DamageElement::Water, 0.85),
    (4999, DamageElement::Air, 0.85),
    (5000, DamageElement::Lightning, 0.85),
    (5001, DamageElement::Earth, 0.85),
    (5002, DamageElement::Ice, 0.85),
];
/// "Occasionally nullifying it entirely": one time in ten, a guess.
const ELEMENT_NULLIFIED: f32 = 0.10;

/// What an element's damage does to someone with these statuses; `roll` in [0, 1) decides whether it's nullified.
pub fn element_taken_multiplier(statuses: &[u16], element: DamageElement, roll: f32) -> f32 {
    ELEMENT_TAKEN
        .iter()
        .filter(|(id, of, _)| *of == element && statuses.contains(id))
        .map(|(.., multiplier)| {
            if *multiplier < 1.0 && roll < ELEMENT_NULLIFIED {
                0.0
            } else {
                *multiplier
            }
        })
        .product()
}

/// Statuses under which every attack is blocked: Bulwark, and the Beastmaster's Vileskin (their texts.)
const BLOCKS: &[u16] = &[77, VILESKIN];
pub const VILESKIN: u16 = 4620;
/// What a block lets through: a shield's block strength takes about a fifth (a guess: shields' own aren't counted.)
pub const BLOCKED: f32 = 0.80;

pub fn blocks(statuses: &[u16]) -> bool {
    statuses.iter().any(|id| BLOCKS.contains(id))
}

/// How much more often, in percent, an enemy with `from` misses someone with `on`: Blind and Accuracy Down (the Status
/// sheet's 10), Evasion Up as the Beastmaster's Cloud Skim gives it (5, its text.)
pub fn more_misses(from: &[u16], on: &[u16]) -> u8 {
    [(15, 10), (28, 10)]
        .iter()
        .filter(|(id, _)| from.contains(id))
        .chain([(2402, 5)].iter().filter(|(id, _)| on.contains(id)))
        .map(|(_, percent)| *percent)
        .sum()
}

/// Beastskin's +5 % critical hit rate.
const MORE_CRITICALS: &[(u16, f32)] = &[(4621, 0.05)];

/// Statuses that stop damage altogether.
const INVULNERABLE: &[u16] = &[
    82, // Hallowed Ground
    // The Gunbreaker's:
    1836, // Superbolide
    // Duty Support's second wind (`second_wind.rs`)
    crate::server::second_wind::CAUGHT,
];

/// Statuses that keep HP from dropping below 1.
const HP_FLOOR: &[u16] = &[
    409, // Holmgang
    810, // Living Dead (Walking Dead's heal back to full isn't done)
];

/// Statuses that multiply their bearer's maximum HP: (status, multiplier.)
const MAX_HP: &[(u16, f32)] = &[
    // The Ultimate Weapon's last battle's ally's 29344 gives the fallen player 3123: their maximum HP in PlayerStats
    // went from 2377 to 4754 with it, and stayed (Bob's Chronofoil capture 9ba7d981; 2433 to 4866 in 6320ae56.)
    (3123, 2.0),
];

/// How many times their maximum HP someone with these statuses has.
pub fn max_hp_multiplier(statuses: &[u16]) -> f32 {
    MAX_HP
        .iter()
        .filter(|(id, _)| statuses.contains(id))
        .map(|(_, multiplier)| *multiplier)
        .product()
}

/// Statuses on whoever is healed: (status, multiplier.)
const HEALING_RECEIVED: &[(u16, f32)] = &[
    (102, 1.10), // Mantra
    (87, 1.20),  // Thrill of Battle
    // Rampart's +15 % healing received is a level 94 trait: retail's Rampart below that has none (58 effects in Bob's
    // captures), so it isn't here.

    // The other jobs' (the job guide, 7.x):
    (3888, 1.10), // The Arrow
    (2622, 1.20), // Krasis
    (2620, 1.10), // Physis II
    (2710, 1.10), // Protraction
];

/// Statuses on whoever heals: (status, multiplier.) The quest battles' Echo: Bob's Cure II 767 a cast without it
/// (4) and 1552 with it (4), the same capture.
const HEALING_DEALT: &[(u16, f32)] = &[(239, 2.0)];

/// Classes and jobs whose Tank Mastery takes 20 % off the damage they take from level 1 (GLA, MRD, PLD, WAR, DRK,
/// GNB.)
const TANKS: &[u8] = &[1, 3, 19, 21, 32, 37];
const TANK_MASTERY: f32 = 0.80;
/// How much of a hit a player's defense takes off: floor(15 × defense / level divisor) percent, physical hits by
/// Defense, magic and breath by Magic Defense, unique ones by neither. Fitted to Bob's Chronofoil captures (10,600 enemy
/// hits on his characters, 149 pairs of the same enemy's auto-attack on characters with different defense, 52 of its
/// other actions; levels 1-50): 15 with Tank Mastery's 0.8 is within the noise of the best fit (18.5, 0.86), and spells
/// fit Magic Defense better than Defense in 6 of 7 clear pairs.
const DEFENSE_COEFFICIENT: f32 = 15.0;
/// The mitigation (percent) the amounts Kawari scales enemy hits to were recorded with: Bob's casters and healers
/// (`Timeline::recorded_amounts`' `players`, `npc_damage_scale`), whose gear took a median 8 % of physical and 15 % of
/// magic damage at nearly every level from 1 to 50 in the same captures (3-4 % where they were under-geared). A
/// player's own mitigation is taken relative to it, so one geared like them takes what retail did; until 2026-11-12
/// gear made no difference, and tanks had a flat 0.83 for their armour (the Stone Vigil's 0.67 of the Arcanist's
/// damage on a Paladin, which this gives: about 400 defense against 160 at 42, 0.85 × Tank Mastery's 0.8.)
const RECORDED_PHYSICAL_MITIGATION: f32 = 8.0;
const RECORDED_MAGIC_MITIGATION: f32 = 15.0;

/// f(SPD) on damage and healing over time: × (1000 + floor(130 × (speed − base) / divisor)) / 1000, the community's
/// formula (Allagan Studies), as cast times already use the same 130 (`BaseParameters::get_adjusted_cast_time`). Bob's
/// captures don't separate it: below 50 his characters' speed stood at or within a few points of the base.
pub fn scale_periodic_by_speed(
    periodic: &mut [crate::lua::PeriodicSpec],
    speed: u32,
    base: u32,
    level_div: u32,
) {
    let factor = speed_factor(speed, base, level_div);
    if factor == 1000 {
        return;
    }
    for spec in periodic.iter_mut() {
        if matches!(
            spec.kind,
            crate::lua::PeriodicKind::Damage | crate::lua::PeriodicKind::Heal
        ) {
            spec.amount = (spec.amount as u64 * factor / 1000) as u32;
        }
    }
}

/// f(SPD) in thousandths.
fn speed_factor(speed: u32, base: u32, level_div: u32) -> u64 {
    let over = speed.saturating_sub(base);
    (SPEED_COEFFICIENT * over as f32 / level_div.max(1) as f32).floor() as u64 + 1000
}
const SPEED_COEFFICIENT: f32 = 130.0;

/// A defender's Defense and Magic Defense and their level's divisor (ParamGrow's LevelModifier.)
#[derive(Debug, Clone, Copy)]
pub struct Defences {
    pub defense: u32,
    pub magic_defense: u32,
    pub level_div: u32,
    /// Tenacity above the level's base: takes floor(100 × it / divisor) thousandths off every hit (the community's
    /// formula; the recordings' casters and healers had none.)
    pub tenacity_over: u32,
}

/// What a defender's defences leave of a hit of this type, against what the recordings' characters' left.
pub fn defence_multiplier(defences: Option<Defences>, damage_type: DamageType) -> f32 {
    let Some(defences) = defences else {
        return 1.0;
    };
    let (value, recorded) = match damage_type {
        DamageType::Unique | DamageType::LimitBreak => return 1.0,
        DamageType::Magic | DamageType::Breath => {
            (defences.magic_defense, RECORDED_MAGIC_MITIGATION)
        }
        _ => (defences.defense, RECORDED_PHYSICAL_MITIGATION),
    };
    let mitigation = (DEFENSE_COEFFICIENT * value as f32 / defences.level_div.max(1) as f32)
        .floor()
        .min(95.0);
    let tenacity = (crate::zone_connection::TENACITY_SCALE * defences.tenacity_over as f32
        / defences.level_div.max(1) as f32)
        .floor()
        / 1000.0;
    (100.0 - mitigation) / (100.0 - recorded) * (1.0 - tenacity)
}

fn is_physical(damage_type: DamageType) -> bool {
    !matches!(
        damage_type,
        DamageType::Magic | DamageType::Breath | DamageType::Unique | DamageType::LimitBreak
    )
}

/// How much more (or less) damage someone with these statuses deals.
pub fn damage_dealt_multiplier(statuses: &[u16], damage_type: DamageType) -> f32 {
    let physical = is_physical(damage_type);
    DAMAGE_DEALT
        .iter()
        .filter(|(id, _, _)| statuses.contains(id))
        .map(|(_, physical_multiplier, magic_multiplier)| {
            if physical {
                *physical_multiplier
            } else {
                *magic_multiplier
            }
        })
        .product()
}

/// How much of the damage someone with these statuses (and this class or job) takes.
pub fn damage_taken_multiplier(statuses: &[u16], classjob: u8, is_player: bool) -> f32 {
    let from_statuses: f32 = DAMAGE_TAKEN
        .iter()
        .filter(|(id, _)| statuses.contains(id))
        .map(|(_, multiplier)| *multiplier)
        .product();
    let tank = if is_player && TANKS.contains(&classjob) {
        TANK_MASTERY
    } else {
        1.0
    };
    from_statuses * tank
}

/// Vulnerability Up (1789): given again it's one more (`action::status_as_taken`), and each is a fifth more damage
/// taken. Thornmarch (Hard), Bob's Chronofoil capture a6893e03: its effect's first byte was 20 and its parameter the
/// count (1, 2, 3; 60 s each time), and a Samurai with one took 1.20 times what the others of the party did from the
/// next two hits on everyone (1453 for their 1209 from 29192, 1389 for 1109 from 29211: 1.00 and 1.04 without it.)
/// The captures' fact table has it from 48 actions of other duties, counted the same way, up to 6.
pub const VULNERABILITY_UP: u16 = 1789;

/// A status whose parameter is how many of it its bearer has: given again it's one more (`action::status_as_taken`), up
/// to `most`, and each is `taken` more of the damage its bearer takes or `dealt` more of what they deal.
pub struct Counted {
    pub status: u16,
    pub most: u16,
    pub taken: f32,
    pub dealt: f32,
    /// The only kind of damage it's for (all of it when not given.)
    pub only: Option<DamageType>,
}

/// The Akh Afah Amphitheatre (Hard)'s two (Bob's Chronofoil capture d47efb6a of 2026-12-24): the first byte of each
/// one's effect is its percent, as 1789's is; `most` is the Status sheet's.
///
/// 202: Shiva's helpers' 2462 gave it (20, for 60 s.)
/// 443: her 2461 gave it her (3, no time; 1 and then 2.)
pub const COUNTED: &[Counted] = &[
    // (Retail's most isn't known: 6 was seen.)
    Counted {
        status: VULNERABILITY_UP,
        most: 16,
        taken: 0.20,
        dealt: 0.0,
        only: None,
    },
    Counted {
        status: 202,
        most: 8,
        taken: 0.20,
        dealt: 0.0,
        only: None,
    },
    Counted {
        status: 443,
        most: 16,
        taken: 0.0,
        dealt: 0.03,
        only: None,
    },
    // Slashing Resistance Down: the hound's 3245 in The Crimson Duelist (quest battle 161) gives it, its effect's first
    // byte 244 (-12 as a signed one), 7.2 s; one more each time it lands again meanwhile (1, 2, 3; the Status sheet's
    // most is 8.) Bob's Chronofoil capture 5f05f877 of 2026-12-27.
    Counted {
        status: 572,
        most: 8,
        taken: 0.12,
        dealt: 0.0,
        only: Some(DamageType::Slashing),
    },
];

impl Counted {
    /// How many of it these statuses have (one without a count is one.)
    pub fn on(&self, statuses: &StatusEffects) -> u16 {
        statuses
            .get(self.status)
            .map_or(0, |status| status.param.max(1).min(self.most))
    }
}

pub fn counted(status: u16) -> Option<&'static Counted> {
    COUNTED.iter().find(|counted| counted.status == status)
}

/// How much more someone with these statuses takes, by how many of each counted one they have.
pub fn counted_taken_multiplier(statuses: &StatusEffects, damage_type: DamageType) -> f32 {
    COUNTED
        .iter()
        .filter(|counted| counted.only.is_none_or(|only| only == damage_type))
        .map(|counted| 1.0 + counted.taken * counted.on(statuses) as f32)
        .product()
}

/// How much more someone with these statuses deals, by how many of each counted one they have, and Damage Up's own.
pub fn counted_dealt_multiplier(statuses: &StatusEffects) -> f32 {
    COUNTED
        .iter()
        .map(|counted| 1.0 + counted.dealt * counted.on(statuses) as f32)
        .product::<f32>()
        * damage_up(statuses)
}

/// Damage Up (290, no time), which isn't worth the same everywhere: its parameter goes with how much. Castrum
/// Meridianum's first boss's soldiers' own (28777: 44) made their swings on Duty Support's members 120 and 124, the
/// medians (13 hits), from 30 (240 without it; Bob's and Connor's Chronofoil captures of its five runs.) The one the
/// Howling Eye (Hard)'s red-tethered sister is to Garuda (0): her Friction did 1500 to a Monk and 1376 to a Sage
/// with it, 1141 and 1053 before, 1166 to the Monk after (capture f7428381.)
pub const DAMAGE_UP: u16 = 290;
const DAMAGE_UP_BY_PARAM: &[(u16, f32)] = &[(44, 4.0), (0, 1.3)];

pub fn damage_up(statuses: &StatusEffects) -> f32 {
    statuses.get(DAMAGE_UP).map_or(1.0, |status| {
        DAMAGE_UP_BY_PARAM
            .iter()
            .find(|(param, _)| *param == status.param)
            .map_or(1.0, |(_, dealt)| *dealt)
    })
}

/// What the statuses of two NPCs, neither of them the party's, make of one's hit on the other. Their hits are what
/// retail's recordings show (`RecordedAmount`), an average with whatever they had on: only the statuses those recordings
/// were read without are counted here, those counted up and Minimum.
pub fn between_npcs(from: &StatusEffects, on: &StatusEffects, damage_type: DamageType) -> f32 {
    let mut multiplier = counted_dealt_multiplier(from) * counted_taken_multiplier(on, damage_type);
    if from.get(MINIMUM_DEALT.0).is_some() {
        multiplier *= MINIMUM_DEALT.1;
    }
    if on.get(MINIMUM_TAKEN.0).is_some() {
        multiplier *= MINIMUM_TAKEN.1;
    }
    multiplier
}

/// Boost: its bearer's next special attack, the one whose script spends it (`effects:consume_effect(203)`), does its
/// parameter's percent more. The Reason Roaille's magitek colossus (BNpcBase 3510) gave himself it at 150 with 538
/// before each 535 and one 537: that 537 did 1940 where three without it did 691 to 932 (826, the median; 2.35 times),
/// the auto-attack between the two was as any other, and the hit took it off him (its effect 17 names 203; Bob's
/// Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of 2026-12-25.)
pub const BOOST: u16 = 203;

/// What `BOOST` makes of the hit it's spent on.
pub fn boost(statuses: &StatusEffects) -> Option<f32> {
    statuses
        .get(BOOST)
        .map(|status| 1.0 + status.param as f32 / 100.0)
}

/// How much more someone with these statuses heals for.
pub fn healing_dealt_multiplier(statuses: &[u16]) -> f32 {
    HEALING_DEALT
        .iter()
        .filter(|(id, _)| statuses.contains(id))
        .map(|(_, multiplier)| *multiplier)
        .product()
}

pub fn healing_received_multiplier(statuses: &[u16]) -> f32 {
    HEALING_RECEIVED
        .iter()
        .filter(|(id, _)| statuses.contains(id))
        .map(|(_, multiplier)| *multiplier)
        .product()
}

/// Stun, Sleep, Petrification and the Navel's Granite Gaol (292, on whomever Titan's Rock Throw hit until the gaol
/// round them breaks: retail's gaoled Duty Support members did nothing for its 11-22 s, Bob's Chronofoil capture
/// 650dbfd8): an NPC with one does nothing. Petrification (1, 9 s) is quest battle 61's Stone Gaze's: retail's
/// petrified allies did nothing for its 9 s seven times in ten (the other three acted within a second, as if it had
/// been lifted; Bob's Chronofoil captures 130088ec and 3c56e09f.)
///
/// The Porta Decumana's gaol (3249) too: the boss's 28987 put it on the player and the three Duty Support members as
/// it landed, with no timer, each untargetable and doing nothing (the player's Condition with
/// SufferingStatusAffliction and SufferingStatusAffliction2) until the four of base 14590 round them fell 25.1 s later
/// and it went (Bob's Chronofoil captures 9ba7d981, 6320ae56 and 50e72631, all four each time.)
///
/// Terror (66, "frozen with fear and unable to execute actions": the Status sheet locks its bearer's movement and
/// actions) too: The Striking Tree (Hard)'s Ramuh's 2280 gives it for 40 s, or until one of his lightnings lands on
/// its bearer (`Instance::hit_ends`; Bob's Chronofoil capture a36714ff of 2026-12-15.)
///
/// Snowcloak's Deep Freeze (3479, 10 s with a tick every 3 s) and a second wind's 2955 too: the player's Condition had
/// the same two afflictions, and they stayed targetable (`stays_targetable`; his capture 44b21690 of 2026-12-23, two of
/// the first and one of the second.)
///
/// Shiva's Deep Freeze (487, 20 s with a tick every 3 s, till her 2442 breaks it) too: nobody of the eight did anything
/// for the 4.9 s they had it, and none was sent SetTargetable (the Akh Afah Amphitheatre (Hard), his capture d47efb6a
/// of 2026-12-24.)
///
/// Seized (609, "held in a vicelike grip and cannot act"; no timer, a tick every 3 s) too: The Reason Roaille's two held
/// by the grappling machines (BNpcBase 3509) did nothing from 7.6 to 57.6 s, till their machine fell (`ENDS_WITH_ITS_SOURCE`),
/// and none was sent SetTargetable (Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of 2026-12-25, six of six.)
const INCAPACITATED: &[u16] = &[
    PETRIFICATION,
    2,
    3,
    GRANITE_GAOL,
    PORTA_DECUMANA_GAOL,
    TERROR,
    DEEP_FREEZE,
    SHIVA_DEEP_FREEZE,
    SEIZED,
    NIGHTMARE,
    crate::server::second_wind::CAUGHT,
];
/// Nightmare (the treant's Acorn Bomb: the Status sheet locks its bearer's movement and actions, as Sleep's.)
pub const NIGHTMARE: u16 = 423;
/// Statuses that hold only as long as whoever gave them stands: LoseEffect for each as they fall. Seized 0.00 to 0.05 s
/// after the death animation, six of six; Rehabilitation (279, no timer, 1000 a tick on the battle's colossus from its
/// healer's 3197) as the healer fell, two of two (the same captures.)
pub const ENDS_WITH_ITS_SOURCE: &[u16] = &[SEIZED, REHABILITATION];
/// Rehabilitation.
pub const REHABILITATION: u16 = 279;
/// Seized.
pub const SEIZED: u16 = 609;
/// Snowcloak's Deep Freeze.
pub const DEEP_FREEZE: u16 = 3479;
/// Shiva's, in the Akh Afah Amphitheatre (Hard).
pub const SHIVA_DEEP_FREEZE: u16 = 487;
/// Terror.
pub const TERROR: u16 = 66;
/// The Porta Decumana's gaol.
pub const PORTA_DECUMANA_GAOL: u16 = 3249;
/// Petrification.
pub const PETRIFICATION: u16 = 1;
/// The Navel's Granite Gaol.
pub const GRANITE_GAOL: u16 = 292;

/// What still reaches one in a granite gaol: the gaol's own Granite Sepulchre. All else passes them by: with one of two
/// gaoled in the Navel (Hard), Titan's Tumults, Rock Busters and Weights of the Land hit the other alone, and with both
/// no one, and he swung at nobody (Bob's Chronofoil capture 1fe61bf6 of 2026-12-30: 19 attacks.)
pub const REACHES_INTO_A_GAOL: &[u32] = &[1477];

/// Whether whoever has these statuses is in a granite gaol, out of everyone's reach.
pub fn in_a_gaol(statuses: &StatusEffects) -> bool {
    statuses.get(GRANITE_GAOL).is_some()
}

/// Whether an enemy's action passes whoever has these statuses by.
pub fn passes_by(statuses: &StatusEffects, action: u32) -> bool {
    in_a_gaol(statuses) && !REACHES_INTO_A_GAOL.contains(&action)
}
/// Sleep, which ends when they're hit.
pub const SLEEP: u16 = 3;
/// Bind: an enemy with it doesn't move (but still attacks.)
const BIND: u16 = 13;
/// Bind+, which nothing takes off.
const BIND_PLUS: u16 = 457;

pub fn is_incapacitated(statuses: &StatusEffects) -> bool {
    statuses.ids().any(|id| INCAPACITATED.contains(&id))
}

/// Whether whoever is stopped by these stays targetable: retail sent no SetTargetable with Deep Freeze or a second
/// wind's status, where a gaol takes its bearer out of reach.
pub fn stays_targetable(statuses: &StatusEffects) -> bool {
    statuses
        .ids()
        .filter(|id| INCAPACITATED.contains(id))
        .all(|id| {
            matches!(id, DEEP_FREEZE | SHIVA_DEEP_FREEZE | SEIZED)
                || id == crate::server::second_wind::CAUGHT
        })
}

/// Statuses that keep a player where they stand, free to act: Cape Westwind's boss's 28879's (3134, the chain of his
/// last part.) Retail set the player's condition 43 (`Condition::SufferingStatusAffliction72`) in the Condition
/// packet that came with the action's landing, and took it off as they left, 107 s later, the status still on them
/// (Bob's Chronofoil capture 178b0de0 of 2026-11-18; Bob: "it should pull you to him, and freeze you in place only to
/// attack".) Only that one status was seen to do it.
const HELD_IN_PLACE: &[u16] = &[3134];

pub fn is_held_in_place(statuses: &StatusEffects) -> bool {
    statuses.ids().any(|id| HELD_IN_PLACE.contains(&id))
}

/// Just raised (status 418, Transcendent: `action::STATUS_RAISED`): no damage reaches them until it ends, after 5 s or
/// at their first action, not by moving. A raised party bot or party NPC keeps it so: it walks, follows and dodges as
/// ever but uses no action, auto-attacks included, until it ends (Bob, 2026-11-10: "allowing the bot to move is fine,
/// just don't have them use an action until transcendence is done".)
const RAISED: u16 = crate::server::action::STATUS_RAISED;

/// Causality (514, "damage is taken each time an action is used"): The Striking Tree (Hard)'s Ramuh's 2281 ties two
/// of the party with it, and each action of theirs cost them 600 (`Instance::action_tolls`). A party bot or party
/// NPC with it uses no action, auto-attacks included, and still walks (to the orbs whose third ends it,
/// content/cfc_77.lua): the capturing player's 21 and 10 actions under it felled them twice (Bob's Chronofoil
/// capture a36714ff of 2026-12-15.)
pub const CAUSALITY: u16 = 514;

/// An NPC that uses no action now: just raised (`RAISED`), or every action would cost it (`CAUSALITY`.)
pub fn holds_actions(statuses: &StatusEffects) -> bool {
    statuses.ids().any(|id| id == RAISED || id == CAUSALITY)
}

pub fn is_rooted(statuses: &StatusEffects) -> bool {
    statuses
        .ids()
        .any(|id| id == BIND || id == BIND_PLUS || INCAPACITATED.contains(&id))
}

pub fn is_invulnerable(statuses: &[u16]) -> bool {
    statuses.iter().any(|id| INVULNERABLE.contains(id))
}

pub fn has_hp_floor(statuses: &[u16]) -> bool {
    statuses.iter().any(|id| HP_FLOOR.contains(id))
}

/// A player's chances: critical hit rate and multiplier, direct hit rate, from their Critical Hit and Direct Hit
/// Rate (the usual formulas: rate = ⌊200 × (CRIT − sub) / div + 50⌋ / 1000, multiplier = ⌊200 × (CRIT − sub) / div +
/// 1400⌋ / 1000, direct hit rate = ⌊550 × (DH − sub) / div⌋ / 1000; sub is the level's base substat, div its
/// LevelModifier.)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitChances {
    pub critical_rate: f32,
    pub critical_multiplier: f32,
    pub direct_hit_rate: f32,
}

impl HitChances {
    pub fn from_stats(critical_hit: u32, direct_hit: u32, level_sub: u32, level_div: u32) -> Self {
        let div = level_div.max(1) as f32;
        let crit = critical_hit.saturating_sub(level_sub) as f32;
        let dh = direct_hit.saturating_sub(level_sub) as f32;
        Self {
            critical_rate: (200.0 * crit / div + 50.0).floor() / 1000.0,
            critical_multiplier: (200.0 * crit / div + 1400.0).floor() / 1000.0,
            direct_hit_rate: (550.0 * dh / div).floor() / 1000.0,
        }
    }
}

/// Everything about one player action that changes its numbers.
pub struct PlayerHit<'a> {
    pub chances: HitChances,
    /// The caster's statuses.
    pub caster_statuses: &'a [u16],
    /// What the caster's statuses with a strength of their own make of it (`strength_dealt_multiplier`.)
    pub strength_dealt: f32,
    /// The target's statuses, class or job, and whether it's a player.
    pub target_statuses: &'a [u16],
    pub target_classjob: u8,
    pub target_is_player: bool,
    /// How many levels the target (an enemy) stands above the caster; 0 or less for none (`level_gap_multiplier`.)
    pub level_gap: i32,
    /// Random numbers in [0, 1): variance, critical roll, direct hit roll (passed in so tests can fix them.)
    pub rolls: [f32; 3],
}

/// What a player's hit does to an enemy above their level: retail's players did about 0.895 as much one to three levels
/// up, 0.86 at four or five and 0.81 at six or seven (Bob's Chronofoil captures, open world, a few hundred hits against
/// the formula; `combat.md`). Further up wasn't recorded: the last step is kept.
pub fn level_gap_multiplier(gap: i32) -> f32 {
    match gap {
        i32::MIN..=0 => 1.0,
        1..=3 => 0.895,
        4..=5 => 0.86,
        _ => 0.81,
    }
}

/// Applies variance, critical and direct hits, and the status modifiers to a player's damage and heals (the effects
/// their action's script returned.) Heals that go back to the caster (drains) only get the variance.
pub fn apply_player_hit(effects: &mut [TargetEffect], hit: &PlayerHit) {
    let variance = 1.0 + (hit.rolls[0] * 2.0 - 1.0) * PLAYER_VARIANCE;
    let critical_rate = hit.chances.critical_rate
        + MORE_CRITICALS
            .iter()
            .filter(|(id, _)| hit.caster_statuses.contains(id))
            .map(|(_, rate)| rate)
            .sum::<f32>();
    let critical = hit.rolls[1] < critical_rate;
    let direct = hit.rolls[2] < hit.chances.direct_hit_rate;
    for effect in effects.iter_mut() {
        match &mut effect.0 {
            TargetEffectKind::Damage {
                amount,
                damage_kind,
                damage_type,
                ..
            } => {
                if *amount == 0 {
                    continue;
                }
                let mut damage = *amount as f32 * variance * level_gap_multiplier(hit.level_gap);
                // (Unique damage is neither critical nor direct: the Beastmaster's combos.)
                let critical = critical && *damage_type != DamageType::Unique;
                let direct = direct && *damage_type != DamageType::Unique;
                if critical {
                    damage *= hit.chances.critical_multiplier;
                    *damage_kind |= DamageKind::CRITICAL;
                }
                if direct {
                    damage *= DIRECT_HIT_MULTIPLIER;
                    *damage_kind |= DamageKind::DIRECT_HIT;
                }
                damage *= damage_dealt_multiplier(hit.caster_statuses, *damage_type);
                damage *= hit.strength_dealt;
                damage *= damage_taken_multiplier(
                    hit.target_statuses,
                    hit.target_classjob,
                    hit.target_is_player,
                ) * damage_taken_by_kind(hit.target_statuses, *damage_type);
                *amount = damage.round().clamp(1.0, u16::MAX as f32) as u16;
            }
            TargetEffectKind::Heal { unk1, amount } => {
                if *amount == 0 {
                    continue;
                }
                let mut heal =
                    *amount as f32 * variance * healing_dealt_multiplier(hit.caster_statuses);
                if unk1[4] & EFFECT_ON_SOURCE == 0 {
                    if critical {
                        heal *= hit.chances.critical_multiplier;
                        unk1[1] |= HEAL_CRITICAL;
                    }
                    heal *= healing_received_multiplier(hit.target_statuses);
                }
                *amount = heal.round().clamp(1.0, u16::MAX as f32) as u16;
            }
            _ => {}
        }
    }
}

/// What an enemy's hit on a player becomes after the enemy's debuffs (Feint, Addle, Reprisal) and the player's
/// defences (Rampart, Sentinel... Tank Mastery; Hallowed Ground stops it.) Its variance and criticals are already
/// rolled (`roll_npc_hit`.)
pub fn apply_hit_on_player(
    effects: &mut [TargetEffect],
    enemy_statuses: &[u16],
    player_statuses: &[u16],
    player_classjob: u8,
    defences: Option<Defences>,
) {
    let invulnerable = is_invulnerable(player_statuses);
    for effect in effects.iter_mut() {
        if let TargetEffectKind::Damage {
            amount,
            damage_type,
            unk4,
            ..
        } = &mut effect.0
        {
            if invulnerable {
                effect.0 = TargetEffectKind::Invincible;
                continue;
            }
            // An amount past a u16 (retail's 9999999) is what it's given: nothing takes any of it off.
            if *unk4 & kawari::ipc::zone::DAMAGE_PAST_U16 != 0 {
                continue;
            }
            let damage = *amount as f32
                * damage_dealt_multiplier(enemy_statuses, *damage_type)
                * damage_taken_multiplier(player_statuses, player_classjob, true)
                * damage_taken_by_kind(player_statuses, *damage_type)
                * defence_multiplier(defences, *damage_type);
            *amount = damage.round().clamp(1.0, u16::MAX as f32) as u16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn damage(amount: u16, damage_type: DamageType) -> TargetEffect {
        TargetEffect(TargetEffectKind::Damage {
            damage_kind: DamageKind::default(),
            damage_type,
            damage_element: DamageElement::Unaspected,
            bonus_percent: 0,
            unk3: 0,
            unk4: 0,
            amount,
        })
    }

    fn amount(effect: &TargetEffect) -> u16 {
        match effect.0 {
            TargetEffectKind::Damage { amount, .. } | TargetEffectKind::Heal { amount, .. } => {
                amount
            }
            _ => 0,
        }
    }

    const LOW_LEVEL: HitChances = HitChances {
        critical_rate: 0.05,
        critical_multiplier: 1.4,
        direct_hit_rate: 0.0,
    };

    /// Damage Up (290) by its parameter: the red-tethered Garuda's (0) and Castrum Meridianum's soldiers' (44); one with
    /// a parameter retail wasn't seen with is worth nothing.
    #[test]
    fn damage_up_goes_by_its_parameter() {
        for (param, dealt) in [(0, 1.3), (44, 4.0), (7, 1.0)] {
            let mut statuses = StatusEffects::default();
            statuses.add(DAMAGE_UP, param, 0.0, kawari::common::ObjectId::default());
            assert_eq!(counted_dealt_multiplier(&statuses), dealt);
        }
        assert_eq!(counted_dealt_multiplier(&StatusEffects::default()), 1.0);
    }

    #[test]
    fn statuses_change_damage() {
        // Fight or Flight on the caster, Trick Attack on the enemy.
        let mut effects = [damage(1000, DamageType::Slashing)];
        apply_player_hit(
            &mut effects,
            &PlayerHit {
                chances: LOW_LEVEL,
                caster_statuses: &[76],
                strength_dealt: 1.0,
                target_statuses: &[3254],
                target_classjob: 0,
                target_is_player: false,
                level_gap: 0,
                rolls: [0.5, 0.99, 0.99],
            },
        );
        assert_eq!(amount(&effects[0]), 1375);

        // Feint on an enemy only softens its physical hits much.
        assert_eq!(damage_dealt_multiplier(&[1195], DamageType::Blunt), 0.9);
        assert_eq!(damage_dealt_multiplier(&[53], DamageType::Slashing), 1.5);
        assert_eq!(damage_dealt_multiplier(&[1195], DamageType::Magic), 0.95);

        // A quest battle's tank and healer statuses: +30 %; the DPS one changes nothing.
        assert_eq!(damage_dealt_multiplier(&[1041], DamageType::Magic), 1.3);
        assert_eq!(damage_dealt_multiplier(&[1264], DamageType::Slashing), 1.3);
        assert_eq!(damage_dealt_multiplier(&[1265], DamageType::Magic), 1.0);
        // The Porta Decumana's ally's 3014: three times, whatever the hit; 3013 before it nothing.
        assert_eq!(damage_dealt_multiplier(&[3014], DamageType::Magic), 3.0);
        assert_eq!(damage_dealt_multiplier(&[3014], DamageType::Slashing), 3.0);
        assert_eq!(damage_dealt_multiplier(&[3013], DamageType::Magic), 1.0);
        // The Echo doubles what its player deals and heals, on top of the healer's 30 %.
        assert_eq!(
            damage_dealt_multiplier(&[239, 1041], DamageType::Magic),
            2.6
        );
        assert_eq!(healing_dealt_multiplier(&[239]), 2.0);
        assert_eq!(healing_dealt_multiplier(&[1041]), 1.0);
    }

    #[test]
    fn variance_and_criticals() {
        let hit = |rolls| {
            let mut effects = [damage(100, DamageType::Magic)];
            apply_player_hit(
                &mut effects,
                &PlayerHit {
                    chances: LOW_LEVEL,
                    caster_statuses: &[],
                    strength_dealt: 1.0,
                    target_statuses: &[],
                    target_classjob: 0,
                    target_is_player: false,
                    level_gap: 0,
                    rolls,
                },
            );
            effects[0].0
        };
        // ±5 %.
        assert!(matches!(
            hit([0.0, 0.9, 0.9]),
            TargetEffectKind::Damage { amount: 95, .. }
        ));
        assert!(matches!(
            hit([0.999, 0.9, 0.9]),
            TargetEffectKind::Damage { amount: 105, .. }
        ));
        // A critical: ×1.4 and the flag.
        let TargetEffectKind::Damage {
            amount,
            damage_kind,
            ..
        } = hit([0.5, 0.01, 0.9])
        else {
            panic!()
        };
        assert_eq!(amount, 140);
        assert!(damage_kind.contains(DamageKind::CRITICAL));
    }

    #[test]
    fn tanks_and_defences() {
        // A level 42 Paladin (about 400 defense, divisor 272: 22 %) under Rampart: 0.78 / 0.92 x Tank Mastery x
        // Rampart.
        let paladin = Some(Defences {
            defense: 400,
            magic_defense: 400,
            level_div: 272,
            tenacity_over: 0,
        });
        let mut effects = [damage(1000, DamageType::Slashing)];
        apply_hit_on_player(&mut effects, &[], &[1191], 19, paladin);
        assert_eq!(amount(&effects[0]), 543);

        let mut effects = [damage(1000, DamageType::Slashing)];
        apply_hit_on_player(&mut effects, &[], &[82], 19, paladin);
        assert!(matches!(effects[0].0, TargetEffectKind::Invincible));

        // A White Mage geared as the recordings' characters were (8 % and 15 %) takes it all, by either.
        let geared = Some(Defences {
            defense: 146,
            magic_defense: 273,
            level_div: 272,
            tenacity_over: 0,
        });
        let mut effects = [damage(1000, DamageType::Slashing)];
        apply_hit_on_player(&mut effects, &[], &[], 24, geared);
        assert_eq!(amount(&effects[0]), 1000);
        let mut effects = [damage(1000, DamageType::Magic)];
        apply_hit_on_player(&mut effects, &[], &[], 24, geared);
        assert_eq!(amount(&effects[0]), 1000);

        // Naked, more; a unique hit ignores defences.
        let naked = Some(Defences {
            defense: 0,
            magic_defense: 0,
            level_div: 272,
            tenacity_over: 0,
        });
        let mut effects = [damage(1000, DamageType::Slashing)];
        apply_hit_on_player(&mut effects, &[], &[], 24, naked);
        assert_eq!(amount(&effects[0]), 1087);
        let mut effects = [damage(1000, DamageType::Unique)];
        apply_hit_on_player(&mut effects, &[], &[], 24, naked);
        assert_eq!(amount(&effects[0]), 1000);
    }

    /// Speed above the base raises damage and healing over time; at the base nothing changes. Tenacity takes a little
    /// off hits.
    #[test]
    fn speed_and_tenacity() {
        assert_eq!(speed_factor(155, 155, 168), 1000);
        // 400 over the base at a divisor of 1000: 52 thousandths.
        assert_eq!(speed_factor(800, 400, 1000), 1052);
        let tank = Some(Defences {
            defense: 0,
            magic_defense: 0,
            level_div: 272,
            tenacity_over: 27,
        });
        // floor(100 × 27 / 272) = 9 thousandths off, on top of defense's 1 / 0.92.
        let multiplier = defence_multiplier(tank, DamageType::Slashing);
        assert!((multiplier - 0.991 / 0.92).abs() < 1e-4);
    }

    #[test]
    fn enemies_above_take_less() {
        assert_eq!(level_gap_multiplier(-3), 1.0);
        assert_eq!(level_gap_multiplier(2), 0.895);
        assert_eq!(level_gap_multiplier(5), 0.86);
        assert_eq!(level_gap_multiplier(7), 0.81);
    }

    #[test]
    fn chances_from_stats() {
        // At level 1 (sub 56, div 56) with base Critical Hit: 5 % for ×1.4.
        let chances = HitChances::from_stats(56, 56, 56, 56);
        assert_eq!(chances.critical_rate, 0.05);
        assert_eq!(chances.critical_multiplier, 1.4);
        assert_eq!(chances.direct_hit_rate, 0.0);
    }
}
