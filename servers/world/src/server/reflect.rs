//! Attacks an enemy turns back on whoever made them, by a status it has: The Whorleater (Hard)'s Leviathan (Bob's
//! Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09, three runs, 189 reflected hits).
//!
//! His head gives itself status 478 (action 2165, param 100, no end) and turns back physical attacks from out of reach
//! of melee: a Machinist's shots and auto-attacks, a Gunbreaker's Lightning Shot, a Paladin's Shield Lob (101 hits);
//! his tail gives itself 477 (2164) and turns back magic: every caster's and healer's spell on it (34 hits). Neither
//! turned back a melee hit or a physical one on the tail, or a spell on the head. Retail sent the hit and, after it in
//! the same effect list on the target, `[28, 6]` (the head; `[28, 7]` the tail), the reflection's own action as a
//! combo marker (`[27, 2163]`, `[27, 2162]`), and its damage to the attacker with flags 0xA0 (on the source): from the
//! head water magic (type byte 0x65), 562 to the damage dealers and healers (median of 95; 232 to 615) and 334 to the
//! tanks (6; 292 to 356); from the tail unaspected piercing (0x72), 472 (34; 105 to 514). Whatever the hit did, the
//! reflection was about the same: it's the enemy's own attack, not a share of the hit. No tank's spell hit the tail;
//! a tank takes its share of a physical hit here too (0.59), a guess.

use kawari::ipc::zone::{DamageElement, DamageKind, DamageType, TargetEffect, TargetEffectKind};

/// A hit's reach beyond which it's from out of melee (the Action sheet's Range: melee weaponskills 3, Shield Lob 20,
/// the Machinist's shots 25.)
pub const MELEE_RANGE: i8 = 5;

/// What an attack is, as a reflection tells them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackKind {
    /// Physical, from out of melee.
    PhysicalRanged,
    Magic,
}

/// One status that turns an attack back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reflection {
    pub status: u16,
    pub turns_back: AttackKind,
    /// `[28, marker]` in the effect list.
    pub marker: u16,
    /// The reflection's own action (`[27, action]`).
    pub action: u16,
    pub damage_type: DamageType,
    pub element: DamageElement,
    /// To a damage dealer or a healer.
    pub amount: u32,
    /// A tank's share of it.
    pub tank_share: f32,
}

pub const REFLECTIONS: &[Reflection] = &[
    // Leviathan's head (BNpcBase 2663), "Veil" from 2165.
    Reflection {
        status: 478,
        turns_back: AttackKind::PhysicalRanged,
        marker: 6,
        action: 2163,
        damage_type: DamageType::Magic,
        element: DamageElement::Water,
        amount: 562,
        tank_share: 334.0 / 562.0,
    },
    // His tail (2694), from 2164.
    Reflection {
        status: 477,
        turns_back: AttackKind::Magic,
        marker: 7,
        action: 2162,
        damage_type: DamageType::Piercing,
        element: DamageElement::Unaspected,
        amount: 472,
        tank_share: 334.0 / 562.0,
    },
];

/// The jobs whose auto-attacks are shots: Archer, Bard, Machinist, Dancer.
pub fn shoots(class_job: u8) -> bool {
    matches!(class_job, 5 | 23 | 31 | 38)
}

/// Gladiator, Marauder, Paladin, Warrior, Dark Knight, Gunbreaker.
pub fn is_tank(class_job: u8) -> bool {
    matches!(class_job, 1 | 3 | 19 | 21 | 32 | 37)
}

/// What kind of attack a hit of `damage_type` is, `ranged` when it came from out of melee.
pub fn attack_kind(damage_type: DamageType, ranged: bool) -> Option<AttackKind> {
    match damage_type {
        DamageType::Magic => Some(AttackKind::Magic),
        DamageType::Slashing
        | DamageType::Piercing
        | DamageType::Blunt
        | DamageType::Shot
        | DamageType::Physical
            if ranged =>
        {
            Some(AttackKind::PhysicalRanged)
        }
        _ => None,
    }
}

/// The reflection a target with `statuses` makes of an attack of `kind`, and how much it does to the attacker.
pub fn reflected(
    statuses: &[u16],
    kind: Option<AttackKind>,
    tank: bool,
) -> Option<(Reflection, u32)> {
    let kind = kind?;
    let reflection = REFLECTIONS.iter().find(|reflection| {
        reflection.turns_back == kind && statuses.contains(&reflection.status)
    })?;
    let amount = if tank {
        (reflection.amount as f32 * reflection.tank_share).round() as u32
    } else {
        reflection.amount
    };
    Some((*reflection, amount))
}

/// Whether a target with `statuses` would turn back an attack of `kind` (the party's bots go for another.)
pub fn turns_back(statuses: &[u16], kind: AttackKind) -> bool {
    REFLECTIONS
        .iter()
        .any(|reflection| reflection.turns_back == kind && statuses.contains(&reflection.status))
}

/// What goes in the target's effect list after the hit: the marker, the action, the damage to the attacker.
pub fn effects(reflection: &Reflection, amount: u32) -> [TargetEffect; 3] {
    let (amount, unk3, _) = kawari::ipc::zone::damage_fields(amount);
    [
        TargetEffect(TargetEffectKind::Unknown {
            magic: 28,
            param0: 0,
            param1: 0,
            param2: 0,
            param3: 0,
            param4: 0,
            value: reflection.marker,
        }),
        TargetEffect(TargetEffectKind::ExecuteCombo {
            sequence: 0,
            unk2: 0,
            unk3: 0,
            unk4: 0,
            unk5: 0,
            action_id: reflection.action,
        }),
        TargetEffect(TargetEffectKind::Damage {
            damage_kind: DamageKind::default(),
            damage_type: reflection.damage_type,
            damage_element: reflection.element,
            bonus_percent: 0,
            unk3,
            unk4: EFFECT_ON_SOURCE_REFLECTED,
            amount,
        }),
    ]
}

/// Retail's flags on the reflected damage: on the source (0x80) and 0x20.
pub const EFFECT_ON_SOURCE_REFLECTED: u8 = 0xA0;

#[cfg(test)]
mod tests {
    use super::*;

    /// Retail's: a Machinist's shot on the head is turned back (562), a Gunbreaker's (a tank) for less, a spell on the
    /// head and a melee hit on either aren't; a Sage's spell on the tail is (472).
    #[test]
    fn the_head_turns_back_shots_and_the_tail_spells() {
        let head = [478];
        let tail = [477];
        let shot = attack_kind(DamageType::Piercing, true);
        let spell = attack_kind(DamageType::Magic, true);
        let melee = attack_kind(DamageType::Slashing, false);
        assert_eq!(
            reflected(&head, shot, false).map(|(r, amount)| (r.action, amount)),
            Some((2163, 562))
        );
        assert_eq!(
            reflected(&head, shot, true).map(|(_, amount)| amount),
            Some(334)
        );
        assert_eq!(reflected(&head, spell, false), None);
        assert_eq!(reflected(&head, melee, false), None);
        assert_eq!(
            reflected(&tail, spell, false).map(|(r, amount)| (r.action, amount)),
            Some((2162, 472))
        );
        assert_eq!(reflected(&tail, shot, false), None);
        assert_eq!(reflected(&tail, melee, false), None);
        assert!(turns_back(&tail, AttackKind::Magic));
        assert!(!turns_back(&head, AttackKind::Magic));
    }

    /// The effect list's three after the hit, as retail's bytes: `[28, 6]`, `[27, 2163]`, `[3, 562, 0, 0x65, …, 0xA0]`.
    #[test]
    fn a_reflection_s_effects_are_retail_s() {
        let (reflection, amount) =
            reflected(&[478], Some(AttackKind::PhysicalRanged), false).unwrap();
        let [marker, action, damage] = effects(&reflection, amount);
        assert!(matches!(
            marker.0,
            TargetEffectKind::Unknown {
                magic: 28,
                value: 6,
                ..
            }
        ));
        assert!(matches!(
            action.0,
            TargetEffectKind::ExecuteCombo {
                action_id: 2163,
                ..
            }
        ));
        assert!(matches!(
            damage.0,
            TargetEffectKind::Damage {
                damage_type: DamageType::Magic,
                damage_element: DamageElement::Water,
                unk4: 0xA0,
                amount: 562,
                ..
            }
        ));
    }
}
