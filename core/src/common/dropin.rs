use crate::common::Position;
use physis::layer::ServerPathInstanceObject;
use serde_derive::{Deserialize, Serialize};

/// A JSON file that appends an existing (and usually empty) LGB.
///
/// These can only add gathering points for now.
#[derive(Deserialize, Serialize, PartialEq, Debug)]
pub struct DropIn {
    /// The path to the LGB this is appending.
    pub appends: String,
    /// The layers inside this dropin.
    pub layers: Vec<DropInLayer>,
}

/// Drop-in layer that appends one of `name`.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct DropInLayer {
    name: String,
    /// The territories this layer is for; none: every territory whose level has the LGB (FrameEnder fork,
    /// 2026-11-14). A level's LGB is shared by the territories made from it, so the open world's enemies and
    /// gathering points recorded in one (Mor Dhona, 156) came out in the others too: Castrum Centri as Escape from
    /// Castrum Centri has it (335) held 18 hostile imperials where retail's holds no battle NPC at all (Bob's mark of
    /// 2026-11-14; three captures, five visits.)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub territories: Vec<u16>,
    pub objects: Vec<DropInObject>,
}

impl DropInLayer {
    /// Whether this layer's objects are `territory`'s.
    pub fn is_for(&self, territory: u16) -> bool {
        self.territories.is_empty() || self.territories.contains(&territory)
    }
}

/// Drop-in object that can add new objects to a zone.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct DropInObject {
    /// The layout ID associated with this object. This really is for preservation purposes, as use of the drop-in implies this game object doesn't exist in the client LGB.
    /// Note that this is *not* guaranteed unique across objects. Multiple enemies in instanced content can share the same layout ID.
    pub layout_id: u32,
    pub position: Position,
    pub rotation: f32,
    pub data: DropInObjectData,
}

/// A battle NPC's looks as retail spawned it: CommonSpawn's bytes for each, so they go back out exactly as they came
/// (`questkit chronofoil --dropin` writes them for humanoid NPCs, ModelChara 0.)
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Default)]
pub struct DropInAppearance {
    /// Its ClassJob (the conjurer's 6), which the client shows and arms it by.
    pub class_job: u8,
    /// `main_weapon_model` and `sec_weapon_model` (8 bytes each.)
    pub main_weapon: Vec<u8>,
    pub sec_weapon: Vec<u8>,
    /// `models`, the ten gear slots (4 bytes each.)
    pub models: Vec<u8>,
    /// `look`, the 26 bytes of customize data.
    pub look: Vec<u8>,
}

#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
#[serde(tag = "type")]
pub enum DropInObjectData {
    /// Represents a single gathering point.
    #[serde(rename = "gathering_point")]
    GatheringPoint {
        /// Index into the GatheringPoint Excel sheet.
        base_id: u32,
        /// SpawnObject's args1 as retail sent it (Bob's Chronofoil captures): its bytes are the integrity, the point's
        /// slot in the client's phase table, which of the point's positions this is, and how many it has. Without
        /// it, the server works them out from the drop-ins.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spawn_args: Option<u32>,
    },
    /// Represents a battle NPC.
    #[serde(rename = "battle_npc")]
    BattleNpc {
        /// Index into the BNpcBase sheet.
        base_id: u32,
        /// Index into the BNpcName sheet.
        name_id: u32,
        /// If set, overrides the normal HP scaling.
        hp: Option<u32>,
        /// Level of this NPC.
        level: u32,
        /// If true, this NPC does not spawn automatically.
        nonpop: bool,
        /// Whether this NPC is hostile or not.
        hostile: bool,
        /// Gimmick ID, see `gimmick_id` in `SpawnNpc`.
        gimmick_id: u32,
        /// How many other BNpcs can be linked in this family.
        max_links: u8,
        /// If not zero, specifies which family this BNpc is linked to.
        link_family: u8,
        /// How far the link family can be apart.
        link_range: u8,
        /// If set, the spawn's display flags (`DisplayFlag`), as retail sent them. Scenery NPCs, e.g. To Guard a
        /// Guardian's guards and Ixali fighting in the background, have 0x208: no health bar, can't be targeted.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        display_flags: Option<u32>,
        /// If true, it stands where it is instead of wandering about, like retail's guards (seen idle for a minute or
        /// more without moving in Bob's Chronofoil captures.)
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        stationary: bool,
        /// If set, it wanders about while idle in a duty too, at most this many yalms from where it stands; without it a
        /// duty's NPCs wait where they're put. Retail's dungeons' enemies walk to a spot within 6 yalms of theirs, stand
        /// 20 to 32 s and walk on (`questkit idle-walks`, which writes this and `patrol`.)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanders: Option<f32>,
        /// If set, the layout ID of the `server_path` (this drop-in's) it walks while idle, point to point and round again
        /// (34 of nine dungeons' enemies.)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        patrol: Option<u32>,
        /// If set, SpawnNpc's character data flags as retail sent them, instead of what `hostile` gives (0x2 or 0).
        /// Retail sends 0x1 for passive enemies, 0x2 for aggressive ones and 0x4 for guards (the Brass Blades and
        /// Flames, Mor Dhona's), which shows no nameplate (Bob's Chronofoil captures of 2026-10-18 and 19.)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        character_data_flags: Option<u8>,
        /// If set, the spawn's Behavior row as retail sent it (guards each have their own, 30051-30055.)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        behavior: Option<u16>,
        /// If set, how a humanoid NPC looks and what class it is, as retail's SpawnNpc had it, instead of its
        /// BNpcBase's BNpcCustomize and NpcEquip. Trial by Wind's conjurer (BNpcBase 1661) came out a Miqo'te in
        /// other clothes from those, a Hyur on retail (Bob's 2026-10-27 bundle against his Chronofoil capture.)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        appearance: Option<DropInAppearance>,
        /// If set, it comes out riding this Mount row (CommonSpawn's current_mount), as retail's SpawnNpc had In the
        /// Eyes of Gods and Men's Haurchefant (mount 10; Bob's Chronofoil captures 3c56e09f, 130088ec, 21f967d2.) A
        /// director's `dismount_bnpc` gets it off.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mount: Option<u16>,
    },
    /// Represents a battle or event NPC.
    #[serde(rename = "event_npc")]
    EventNpc {
        /// Index into the ENpcBase and ENpcResident sheet.
        base_id: u32,
        /// If true, it doesn't appear by itself: a director brings it out (`spawn_bnpc` with its layout ID), as Like
        /// Mother, Like Daughter's quest battle has Sylphie standing by (an event NPC, layout 4249177, in retail's
        /// spawns; Bob's Chronofoil capture b23b91ef.)
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        nonpop: bool,
    },
    /// Represents a path for a battle NPC to follow.
    #[serde(rename = "server_path")]
    ServerPath(ServerPathInstanceObject),
}

#[cfg(test)]
mod tests {
    use glam::Vec3A;
    use physis::layer::{PathControlPoint, PathInstanceObject};

    use super::*;

    /// Every drop-in the fork ships reads as the server reads it (a broken one only logs at runtime, and its zone loses
    /// its spawns; the quest enemies' layers of 2026-11-11 added `behavior` and `appearance` to quest layers.)
    #[test]
    fn every_shipped_drop_in_reads() {
        let mut read = 0;
        for entry in std::fs::read_dir("../resources/dropins").unwrap().flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "json")
            {
                let json = std::fs::read_to_string(&path).unwrap();
                if let Err(error) = serde_json::from_str::<DropIn>(&json) {
                    panic!("{}: {error}", path.display());
                }
                read += 1;
            }
        }
        assert!(read > 0);
    }

    #[test]
    fn test_simple_example() {
        let json = std::fs::read_to_string("../resources/data/tests/example_dropin.json").unwrap();
        let dropin: DropIn = serde_json::from_str(&json).unwrap();

        assert_eq!(
            dropin,
            DropIn {
                appends: "bg/ffxiv/sea_s1/fld/s1f1/level/planlive.lgb".to_string(),
                layers: vec![DropInLayer {
                    territories: Vec::new(),
                    name: "CRF_MINING_LV20".to_string(),
                    objects: vec![DropInObject {
                        layout_id: 4001271,
                        position: Position(Vec3A::from_array([-266.0561, 29.50931, -562.5141])),
                        rotation: 0.0,
                        data: DropInObjectData::GatheringPoint {
                            base_id: 30001,
                            spawn_args: None,
                        }
                    }]
                }]
            }
        );
    }

    /// Mor Dhona's open-world enemies (recorded in territory 156) aren't Castrum Centri's as Escape from Castrum
    /// Centri has it (335, the same level), where retail has no battle NPC (Bob's mark of 2026-11-14.)
    #[test]
    fn a_layer_is_for_the_territories_it_names() {
        let json = r#"{"appends": "bg/ffxiv/lak_l1/fld/l1f1/level/planmap.lgb", "layers": [
            {"name": "BNPCS_RETAIL", "territories": [156], "objects": []},
            {"name": "QB_ManFst407_001", "objects": []}]}"#;
        let dropin: DropIn = serde_json::from_str(json).unwrap();
        assert!(dropin.layers[0].is_for(156));
        assert!(!dropin.layers[0].is_for(335));
        // One that names none is every territory's of the level, as before.
        assert!(dropin.layers[1].is_for(335));
        // And it's written back out as it was read.
        let again: DropIn = serde_json::from_str(&serde_json::to_string(&dropin).unwrap()).unwrap();
        assert_eq!(again, dropin);
        assert!(
            !serde_json::to_string(&dropin.layers[1])
                .unwrap()
                .contains("territories")
        );
    }

    #[test]
    fn test_serverpath_example() {
        let json =
            std::fs::read_to_string("../resources/data/tests/example_serverpath_dropin.json")
                .unwrap();
        let dropin: DropIn = serde_json::from_str(&json).unwrap();

        assert_eq!(
            dropin,
            DropIn {
                appends: "bg/ffxiv/sea_s1/fld/s1f1/level/planlive.lgb".to_string(),
                layers: vec![DropInLayer {
                    territories: Vec::new(),
                    name: "CRF_MINING_LV20".to_string(),
                    objects: vec![DropInObject {
                        layout_id: 4001271,
                        position: Position(Vec3A::from_array([-266.0561, 29.50931, -562.5141])),
                        rotation: 0.0,
                        data: DropInObjectData::ServerPath(ServerPathInstanceObject {
                            parent_data: PathInstanceObject {
                                control_points: vec![PathControlPoint {
                                    position: [5.0, 0.0, -5.0],
                                    point_id: 1,
                                    select: false
                                }]
                            }
                        })
                    }]
                }]
            }
        );
    }
}
