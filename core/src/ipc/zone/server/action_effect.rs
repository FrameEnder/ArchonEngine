use binrw::binrw;
use bitflags::bitflags;
use serde_derive::{Deserialize, Serialize};
use strum_macros::{Display, EnumIter, FromRepr};

use crate::{
    common::{ObjectId, ObjectTypeId, read_quantized_rotation, write_quantized_rotation},
    ipc::zone::{ActionType, ServerZoneIpcData, ServerZoneIpcSegment},
};

/// (FrameEnder fork.) A Damage effect's flag for an amount past a u16: its high byte is in `unk3` then. Retail's 9999999
/// (The Ultimate Weapon's last battle's helper's 29565 on the player) went out as `unk3` 0x98, `unk4` 0x40, amount
/// 0x967F (Bob's Chronofoil capture 9ba7d981.)
pub const DAMAGE_PAST_U16: u8 = 0x40;

/// (FrameEnder fork.) A Damage effect's whole amount, from its three fields.
pub fn damage_amount(amount: u16, unk3: u8, unk4: u8) -> u32 {
    if unk4 & DAMAGE_PAST_U16 != 0 {
        ((unk3 as u32) << 16) | amount as u32
    } else {
        amount as u32
    }
}

/// (FrameEnder fork.) An amount as a Damage effect's (`amount`, `unk3`, `unk4`): past a u16 with its high byte and the
/// flag, up to 0xFFFFFF.
pub fn damage_fields(whole: u32) -> (u16, u8, u8) {
    if whole > u16::MAX as u32 {
        let whole = whole.min(0xFF_FFFF);
        (whole as u16, (whole >> 16) as u8, DAMAGE_PAST_U16)
    } else {
        (whole as u16, 0, 0)
    }
}

#[binrw]
#[derive(Eq, PartialEq, Clone, Copy, Default)]
pub struct DamageKind(u8);

bitflags! {
    impl DamageKind: u8 {
        const CRITICAL = 0x20;
        const DIRECT_HIT = 0x40;
    }
}

impl std::fmt::Debug for DamageKind {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        bitflags::parser::to_writer(self, f)
    }
}

#[binrw]
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum TargetEffectKind {
    #[default]
    /// There's no effect entry.
    #[brw(magic = 0u8)]
    None,
    /// The attack missed.
    #[brw(magic = 1u8)]
    Miss,
    /// Do damage!
    #[brw(magic = 3u8)]
    Damage {
        damage_kind: DamageKind,
        #[br(temp)]
        #[bw(ignore)]
        param1: u8,
        #[br(calc = DamageType::from_repr(param1 & 0x0F).unwrap())]
        #[bw(ignore)]
        damage_type: DamageType,
        #[br(calc = DamageElement::from_repr(param1 >> 4).unwrap())]
        #[bw(ignore)]
        damage_element: DamageElement,
        #[br(ignore)]
        #[bw(calc = ((*damage_element as u8) << 4) | *damage_type as u8)]
        actual_param1: u8,
        bonus_percent: u8,
        unk3: u8,
        unk4: u8,
        amount: u16,
    },
    /// Heals for a specified amount.
    #[brw(magic = 4u8)]
    Heal { unk1: [u8; 5], amount: u16 },
    /// The hit was blocked: `amount` is what got through (fork: retail's players blocking an enemy's hit, `06 00 71 F1
    /// 00 00 23 00` for 35; and a hit on Cape Westwind's boss from in front while he holds his shield up, nothing at
    /// all, `06 00 00 9C 00 00 00 00`, Bob's Chronofoil capture 9ba7d981. `unk[1]` is the damage's kind where there
    /// was any; what `unk[2]` is isn't known.)
    #[brw(magic = 6u8)]
    Block { unk: [u8; 5], amount: u16 },
    /// Seen while attacking giant clams.
    #[brw(magic = 7u8)]
    Invincible,
    /// Seen during Head Graze.
    #[brw(magic = 8u8)]
    InterruptAction,
    /// GP given back (fork: a high-quality Cordial's, `0D 00 00 00 00 00 5E 01`, Bob's Chronofoil capture 63fcdf06.)
    #[brw(magic = 13u8)]
    GainGp { unk: [u8; 5], amount: u16 },
    /// Executes/combies an action combo.
    #[brw(magic = 27u8)]
    ExecuteCombo {
        /// Unknown, but seen set to 1 during Fountain (which comboes with Cascade.)
        sequence: u8,
        unk2: u8,
        unk3: u8,
        unk4: u8,
        unk5: u8,
        /// Which action begun this combo, I guess.
        action_id: u16,
    },
    /// Seen during Sprint.
    #[brw(magic = 14u8)]
    GainEffect {
        unk1: u8,
        unk2: u8,
        /// Status-specific parameter.
        param: u16,
        unk3: u8,
        /// Index into the Status Excel sheet.
        effect_id: u16,

        // HACK: this shouldn't be here, instead we should maybe create a lua-specific struct for all of this information
        #[brw(ignore)]
        duration: f32,
    },
    /// Seen during Cascade (and gaining Silken Symmetry.)
    /// Guessed at it's purpose, not 100% certain it's for applying to yourself.
    #[brw(magic = 15u8)]
    GainEffectSelf {
        unk1: u8,
        unk2: u8,
        /// Status-specific parameter.
        param: u16,
        unk3: u8,
        /// Index into the Status Excel sheet.
        effect_id: u16,

        // HACK: this shouldn't be here, instead we should maybe create a lua-specific struct for all of this information
        #[brw(ignore)]
        duration: f32,
    },
    /// Seen during the Unveil action.
    #[brw(magic = 16u8)]
    LoseEffect {
        param: u16,
        unk: [u8; 3], // empty?
        effect_id: u16,
    },
    /// Knocks the target back: the client moves them itself, by its Knockback sheet's row (fork: The Lominsan Way's
    /// Rive, 1299, on the player: `1F 00 00 00 00 00 01 00` after the damage, and the client's own position updates
    /// then took the player about 8 yalms on the way the line went; none on a miss. Bob's Chronofoil capture 44df02fc.)
    #[brw(magic = 31u8)]
    Knockback { unk: [u8; 5], knockback_id: u16 },
    /// Draws the target to the action's source: the client moves them itself, by its Attract sheet's row (not the
    /// Knockback sheet's). Cape Westwind's helper's 28880 on the player, `20 00 00 00 00 00 11 00`: row 17, and the
    /// client's own position updates then took them from 10.0 yalms off the helper to 0.1 in 0.9 s (Bob's Chronofoil
    /// capture 178b0de0 of 2026-11-18 and three older runs, each to the same spot.) Sent as a Knockback with the same
    /// row until then, which pushed Bob 5 yalms the other way.
    #[brw(magic = 32u8)]
    Attract { unk: [u8; 5], attract_id: u16 },
    /// (FrameEnder fork.) Takes the action's source to its target, by the Attract sheet's row: BNpcBase 3509's 3086 in
    /// The Reason Roaille's battle, `21 00 00 00 00 80 33 00`: row 51 (15 yalms a second, 20 at the most, measured
    /// between their hitboxes). 0.6 s later retail's `NpcRush` told where to and for how long, six of six, the target
    /// where they stood (Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of 2026-12-25;
    /// `server/rush.rs`.)
    #[brw(magic = 33u8)]
    RushToTarget { unk: [u8; 5], attract_id: u16 },
    /// (FrameEnder fork.) Ties the action's source and its target with a Channeling sheet's row's line: the same 3086,
    /// `38 00 00 00 00 80 37 00`, row 55, till the source fell (the same six.)
    #[brw(magic = 56u8)]
    Channel { unk: [u8; 5], channeling_id: u16 },
    /// (FrameEnder fork.) Kind 50, meaning unknown: first on the fallen player in The Ultimate Weapon's last battle's
    /// ally's 29344, `32 00 00 00 00 00 01 00`, ahead of the status that doubles their HP (Bob's Chronofoil captures
    /// 9ba7d981, 6320ae56 and 50e72631.)
    #[brw(magic = 50u8)]
    Unknown50 { unk: [u8; 5], value: u16 },
    /// (FrameEnder fork.) Kind 73, meaning unknown: first in that battle's boss's 29754 on himself,
    /// `49 00 00 00 00 80 06 00`, as the four he calls come (the same three captures.)
    #[brw(magic = 73u8)]
    Unknown73 { unk: [u8; 5], value: u16 },
    /// Seen during mounting.
    #[brw(magic = 39u8)]
    Mount { unk1: u8, unk2: u32, id: u16 },
    /// The status had no effect on the target (fork: retail's answer where a Stun would have been given to an enemy
    /// that refuses it: `37 00 00 00 00 00 02 00` in place of `0E .. 02 00`, 1,336 times in Bob's and Connor's
    /// Chronofoil captures, every one of them Stun. `servers/world/src/server/resistance.rs`.)
    #[brw(magic = 55u8)]
    StatusNoEffect { unk: [u8; 5], effect_id: u16 },
    /// Play this VFX.
    #[brw(magic = 59u8)]
    PlayVFX { unk: [u8; 5], effect_id: u16 },
    /// Seen with the Gyshal Greens item and while deciphering maps.
    #[brw(magic = 61u8)]
    SummonCompanion {
        param0: u8,
        param1: u8,
        param2: u8,
        param3: u8,
        param4: u8,
        value: u16,
    },
    /// Seen in the Summon Carbuncle action.
    #[brw(magic = 62u8)]
    SummonPet { unk: [u8; 7] },
    /// Unknown effect (that should be added!)
    Unknown {
        magic: u8,
        param0: u8,
        param1: u8,
        param2: u8,
        param3: u8,
        param4: u8,
        value: u16,
    },
}

#[repr(u8)]
#[derive(
    Debug, Eq, PartialEq, Clone, Copy, Default, Display, Deserialize, Serialize, FromRepr, EnumIter,
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum DamageType {
    /// Usually reserved for special enemy actions.
    Unique,
    Slashing,
    Piercing,
    Blunt,
    Shot,
    /// Magical damage makes up the breadth of most player spells.
    Magic,
    Breath,
    /// Physical damage makes up the breadth of most player weaponskills.
    #[default]
    Physical,
    LimitBreak,
}

#[cfg(feature = "server")]
impl mlua::IntoLua for DamageType {
    fn into_lua(self, _: &mlua::Lua) -> mlua::Result<mlua::Value> {
        Ok(mlua::Value::Integer(self as i64))
    }
}

#[cfg(feature = "server")]
impl mlua::FromLua for DamageType {
    fn from_lua(value: mlua::Value, _: &mlua::Lua) -> mlua::Result<Self> {
        match value {
            mlua::Value::Integer(integer) => Ok(Self::from_repr(integer as u8).unwrap()),
            _ => unreachable!(),
        }
    }
}

#[repr(u8)]
#[derive(
    Debug, Eq, PartialEq, Clone, Copy, Default, Display, Deserialize, Serialize, FromRepr, EnumIter,
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum DamageElement {
    Unknown,
    Fire,
    Ice,
    Air,
    Earth,
    Lightning,
    Water,
    #[default]
    Unaspected,
}

#[cfg(feature = "server")]
impl mlua::IntoLua for DamageElement {
    fn into_lua(self, _: &mlua::Lua) -> mlua::Result<mlua::Value> {
        Ok(mlua::Value::Integer(self as i64))
    }
}

#[cfg(feature = "server")]
impl mlua::FromLua for DamageElement {
    fn from_lua(value: mlua::Value, _: &mlua::Lua) -> mlua::Result<Self> {
        match value {
            mlua::Value::Integer(integer) => Ok(Self::from_repr(integer as u8).unwrap()),
            _ => unreachable!(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, Copy, Default)]
pub struct TargetEffect(#[brw(pad_size_to = 8)] pub TargetEffectKind);

#[binrw]
#[derive(Clone, Copy, Eq, PartialEq, Default)]
pub struct ActionEffectFlag(u8);

bitflags! {
    impl ActionEffectFlag : u8 {
        const FORCE_ANIMATION_LOCK = 0x1;
    }
}

impl std::fmt::Debug for ActionEffectFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        bitflags::parser::to_writer(self, f)
    }
}

#[binrw]
#[derive(Debug, Clone, Default)]
#[brw(import{max_targets: usize})]
#[brw(assert(targets.len() <= max_targets, "Too many targets! {} > {}", targets.len(), max_targets))]
pub struct ActionEffect {
    pub animation_target_id: ObjectTypeId,
    /// Index into the Action Excel sheet.
    pub action_id: u32,
    pub global_sequence: u32,
    /// Controls how long the next action should be delayed, in seconds.
    pub animation_lock: f32,
    /// Only used when ActionCategory is 11.
    pub ballista_entity_id: ObjectId,
    /// The same as `sequence` from this action's `ActionRequest`.
    pub source_sequence: u16,
    #[br(map = read_quantized_rotation)]
    #[bw(map = write_quantized_rotation)]
    pub rotation: f32,
    /// Usually the same as `action_id`.
    pub spell_id: u16,
    pub animation_variation: u8,
    /// The kind of action.
    pub action_type: ActionType,
    pub flags: ActionEffectFlag,
    #[br(temp)]
    #[bw(calc = targets.len() as u8)]
    pub target_count: u8,
    #[brw(pad_before = 8)] // not read?
    pub effects: [TargetEffect; 8],
    #[brw(pad_before = 6, pad_after = 4)]
    #[br(count = max_targets)]
    #[brw(pad_size_to = max_targets * 8)]
    pub targets: Vec<ObjectTypeId>,
}

impl ActionEffect {
    pub fn package(&self) -> Option<ServerZoneIpcSegment> {
        match self.targets.len() {
            0..=1 => Some(ServerZoneIpcSegment::new(ServerZoneIpcData::ActionEffect1(
                self.clone(),
            ))),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::read, io::Cursor, path::PathBuf};

    use binrw::BinRead;

    use crate::common::ObjectId;

    use crate::server_zone_tests_dir;

    use super::*;

    #[test]
    fn a_rush_and_its_line_are_retails_bytes() {
        use binrw::BinWrite;
        for (bytes, kind) in [
            (
                [0x21, 0, 0, 0, 0, 0x80, 0x33, 0],
                TargetEffectKind::RushToTarget {
                    unk: [0, 0, 0, 0, 0x80],
                    attract_id: 51,
                },
            ),
            (
                [0x38, 0, 0, 0, 0, 0x80, 0x37, 0],
                TargetEffectKind::Channel {
                    unk: [0, 0, 0, 0, 0x80],
                    channeling_id: 55,
                },
            ),
        ] {
            let effect = TargetEffect::read_le(&mut Cursor::new(&bytes)).unwrap();
            assert_eq!(effect.0, kind);
            let mut written = Cursor::new(Vec::new());
            effect.write_le(&mut written).unwrap();
            assert_eq!(written.into_inner(), bytes);
        }
    }

    #[test]
    fn read_actionresult() {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push(server_zone_tests_dir!("action_result.bin"));

        let buffer = read(d).unwrap();
        let mut buffer = Cursor::new(&buffer);

        let action_result =
            ActionEffect::read_le_args(&mut buffer, ActionEffectBinReadArgs { max_targets: 1 })
                .unwrap();
        assert_eq!(
            action_result.animation_target_id.object_id,
            ObjectId(0x40070E42)
        );
        assert_eq!(action_result.action_id, 31);
        assert_eq!(action_result.global_sequence, 2662353);
        assert_eq!(action_result.animation_lock, 0.6);
        assert_eq!(action_result.ballista_entity_id, ObjectId::default());
        assert_eq!(action_result.source_sequence, 1);
        assert_eq!(action_result.rotation, 1.207309);
        assert_eq!(action_result.spell_id, 31);
        assert_eq!(action_result.animation_variation, 0);
        assert_eq!(action_result.flags, ActionEffectFlag::empty());
        assert_eq!(action_result.action_type, ActionType::Action);

        // effect 0: attack
        assert_eq!(
            action_result.effects[0].0,
            TargetEffectKind::Damage {
                damage_kind: DamageKind::default(),
                damage_type: DamageType::Slashing,
                damage_element: DamageElement::Unaspected,
                bonus_percent: 0,
                unk3: 0,
                unk4: 0,
                amount: 22
            }
        );

        // effect 1: start action combo
        assert_eq!(
            action_result.effects[1].0,
            TargetEffectKind::ExecuteCombo {
                sequence: 0,
                unk2: 0,
                unk3: 0,
                unk4: 0,
                unk5: 128,
                action_id: 31
            }
        );

        assert_eq!(action_result.targets[0].object_id, ObjectId(0x40070E42));
    }

    #[test]
    fn read_actionresult_sprint() {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push(server_zone_tests_dir!("action_result_sprint.bin"));

        let buffer = read(d).unwrap();
        let mut buffer = Cursor::new(&buffer);

        let action_result =
            ActionEffect::read_le_args(&mut buffer, ActionEffectBinReadArgs { max_targets: 1 })
                .unwrap();
        assert_eq!(
            action_result.animation_target_id.object_id,
            ObjectId(277554542)
        );
        assert_eq!(action_result.action_id, 3);
        assert_eq!(action_result.global_sequence, 776386);
        assert_eq!(action_result.animation_lock, 0.6);
        assert_eq!(action_result.ballista_entity_id, ObjectId::default());
        assert_eq!(action_result.source_sequence, 1);
        assert_eq!(action_result.rotation, 2.6254003);
        assert_eq!(action_result.spell_id, 3);
        assert_eq!(action_result.animation_variation, 0);
        assert_eq!(action_result.flags, ActionEffectFlag::empty());
        assert_eq!(action_result.action_type, ActionType::Action);

        assert_eq!(
            action_result.effects[0].0,
            TargetEffectKind::GainEffect {
                unk1: 0,
                unk2: 48,
                unk3: 0,
                effect_id: 50,
                duration: 0.0,
                param: 30,
            }
        );

        assert_eq!(action_result.targets[0].object_id, ObjectId(277554542));
    }

    #[test]
    fn read_actionresult_mount() {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push(server_zone_tests_dir!("action_result_mount.bin"));

        let buffer = read(d).unwrap();
        let mut buffer = Cursor::new(&buffer);

        let action_result =
            ActionEffect::read_le_args(&mut buffer, ActionEffectBinReadArgs { max_targets: 1 })
                .unwrap();
        assert_eq!(
            action_result.animation_target_id.object_id,
            ObjectId(277114100)
        );
        assert_eq!(action_result.action_id, 55);
        assert_eq!(action_result.global_sequence, 4232092);
        assert_eq!(action_result.animation_lock, 0.1);
        assert_eq!(action_result.ballista_entity_id, ObjectId::default());
        assert_eq!(action_result.source_sequence, 4);
        assert_eq!(action_result.rotation, -0.8154669);
        assert_eq!(action_result.spell_id, 4);
        assert_eq!(action_result.animation_variation, 0);
        assert_eq!(action_result.flags, ActionEffectFlag::empty());
        assert_eq!(action_result.action_type, ActionType::Mount);

        assert_eq!(
            action_result.effects[0].0,
            TargetEffectKind::Mount {
                unk1: 1,
                unk2: 0,
                id: 55,
            }
        );

        assert_eq!(action_result.targets[0].object_id, ObjectId(277114100));
    }

    #[test]
    fn read_actionresult_unveil() {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push(server_zone_tests_dir!("action_result_unveil.bin"));

        let buffer = read(d).unwrap();
        let mut buffer = Cursor::new(&buffer);

        let action_result =
            ActionEffect::read_le_args(&mut buffer, ActionEffectBinReadArgs { max_targets: 1 })
                .unwrap();
        assert_eq!(
            action_result.animation_target_id.object_id,
            ObjectId(277114100)
        );
        assert_eq!(action_result.action_id, 13266);
        assert_eq!(action_result.global_sequence, 749);
        assert_eq!(action_result.animation_lock, 0.6);
        assert_eq!(action_result.ballista_entity_id, ObjectId::default());
        assert_eq!(action_result.source_sequence, 18);
        assert_eq!(action_result.rotation, -2.0225368);
        assert_eq!(action_result.spell_id, 13266);
        assert_eq!(action_result.animation_variation, 0);
        assert_eq!(action_result.flags, ActionEffectFlag::empty());
        assert_eq!(action_result.action_type, ActionType::Action);

        assert_eq!(
            action_result.effects[0].0,
            TargetEffectKind::LoseEffect {
                param: 219,
                unk: [0; 3],
                effect_id: 565
            }
        );

        assert_eq!(action_result.targets[0].object_id, ObjectId(277114100));
    }

    /// The Lominsan Way's Rive on the player, as retail sent it (Bob's Chronofoil capture 44df02fc).
    #[test]
    fn knockback_layout() {
        use binrw::BinWrite;

        let bytes = [0x1f, 0, 0, 0, 0, 0, 0x01, 0];
        let effect = TargetEffect::read_le(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(
            effect.0,
            TargetEffectKind::Knockback {
                unk: [0; 5],
                knockback_id: 1
            }
        );

        let mut written = Cursor::new(Vec::new());
        effect.write_le(&mut written).unwrap();
        assert_eq!(written.into_inner(), bytes);

        // Cape Westwind's helper's 28880 on the player: the Attract sheet's row 17 (Bob's Chronofoil capture 178b0de0
        // of 2026-11-18.) It was sent as a Knockback of the same row.
        let bytes = [0x20, 0, 0, 0, 0, 0, 0x11, 0];
        let effect = TargetEffect::read_le(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(
            effect.0,
            TargetEffectKind::Attract {
                unk: [0; 5],
                attract_id: 17
            }
        );
        let mut written = Cursor::new(Vec::new());
        effect.write_le(&mut written).unwrap();
        assert_eq!(written.into_inner(), bytes);
    }
}
