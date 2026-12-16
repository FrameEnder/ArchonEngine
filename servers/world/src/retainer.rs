//! Retainers: who they are, what they hold, and how they're shown at a summoning bell. See docs/src/fork/retainers.md.
//!
//! The packets and numbers are from Bob's Chronofoil captures of retail (2026-09-15, two retainers, eleven visits to
//! summoning bells.)

use std::io::Cursor;

use binrw::{BinRead, BinWrite};
use kawari::{
    common::{ContainerType, LegacyEquipmentModelId, ObjectId, ObjectTypeId, Position},
    ipc::zone::{
        CommonSpawn, DisplayFlag, ObjectKind, PLAYER_RETAINER_ENTRIES, PlayerRetainerEntry,
        PlayerRetainerInfo, ServerZoneIpcData, SpawnNpc,
    },
};
use physis::savedata::chardat::CustomizeData;
use serde::{Deserialize, Serialize};

use crate::{
    GameData,
    inventory::{EquippedStorage, GenericStorage, Inventory, Item, Storage},
};

/// How many slots each of a retainer's seven inventory pages has (175 in all.)
pub const RETAINER_PAGE_SLOTS: usize = 25;
/// How many items a retainer can have on the market.
pub const RETAINER_MARKET_SLOTS: usize = 20;
/// How many slots the bell's list has; the client always gets all ten.
pub const RETAINER_LIST_SLOTS: usize = 10;
/// What RetainerInfoEnd says the character may hire. Retail sent 2 (the base two, without extra retainers bought), but
/// on Kawari anyone may have all ten.
pub const MAX_RETAINERS: u8 = 10;
/// The Item ID of gil, in a retainer's gil container.
const GIL_ITEM_ID: u32 = 1;
/// Crystals are items 2 (Fire Shard) to 19 (Water Cluster), one slot each in this order.
const FIRST_CRYSTAL_ITEM_ID: u32 = 2;
const CRYSTAL_SLOTS: usize = 18;

/// How far in front of the player a retainer appears when the bell isn't among the zone's objects
/// (`Zone::bell_position`: one a player set down in a house.)
const SUMMON_DISTANCE: f32 = 1.8;
/// How far from the bell its retainer stands: 0.60 yalms in every one of retail's calls (`spot_by_bell`.)
const BELL_DISTANCE: f32 = 0.6;
/// The HP retail gave retainers (721 and 1,124 for two of them; only shown on their nameplate if at all.)
const RETAINER_HP: u32 = 1000;
/// Their MP on retail.
const RETAINER_MP: u16 = 400;

/// Everything a retainer keeps: seven pages of items, what they wear, their gil, crystals, and what they have on the
/// market with its asking prices.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetainerInventory {
    pub pages: [GenericStorage<RETAINER_PAGE_SLOTS>; 7],
    pub equipped: EquippedStorage,
    pub gil: GenericStorage<1>,
    pub crystals: GenericStorage<CRYSTAL_SLOTS>,
    pub market: GenericStorage<RETAINER_MARKET_SLOTS>,
    /// The asking price (per item) of each market slot.
    pub market_prices: Vec<u32>,
}

impl Default for RetainerInventory {
    fn default() -> Self {
        let mut gil = GenericStorage::new(ContainerType::RetainerGil);
        gil.slots[0].item_id = GIL_ITEM_ID;
        let mut crystals = GenericStorage::new(ContainerType::RetainerCrystals);
        for (i, slot) in crystals.slots.iter_mut().enumerate() {
            slot.item_id = FIRST_CRYSTAL_ITEM_ID + i as u32;
        }
        Self {
            pages: [
                GenericStorage::new(ContainerType::RetainerPage1),
                GenericStorage::new(ContainerType::RetainerPage2),
                GenericStorage::new(ContainerType::RetainerPage3),
                GenericStorage::new(ContainerType::RetainerPage4),
                GenericStorage::new(ContainerType::RetainerPage5),
                GenericStorage::new(ContainerType::RetainerPage6),
                GenericStorage::new(ContainerType::RetainerPage7),
            ],
            equipped: EquippedStorage::default(),
            gil,
            crystals,
            market: GenericStorage::new(ContainerType::RetainerMarket),
            market_prices: vec![0; RETAINER_MARKET_SLOTS],
        }
    }
}

impl RetainerInventory {
    pub fn container(&self, container_type: ContainerType) -> Option<&dyn Storage> {
        Some(match container_type {
            ContainerType::RetainerPage1 => &self.pages[0],
            ContainerType::RetainerPage2 => &self.pages[1],
            ContainerType::RetainerPage3 => &self.pages[2],
            ContainerType::RetainerPage4 => &self.pages[3],
            ContainerType::RetainerPage5 => &self.pages[4],
            ContainerType::RetainerPage6 => &self.pages[5],
            ContainerType::RetainerPage7 => &self.pages[6],
            ContainerType::RetainerEquippedItems => &self.equipped,
            ContainerType::RetainerGil => &self.gil,
            ContainerType::RetainerCrystals => &self.crystals,
            ContainerType::RetainerMarket => &self.market,
            _ => return None,
        })
    }

    pub fn container_mut(&mut self, container_type: ContainerType) -> Option<&mut dyn Storage> {
        Some(match container_type {
            ContainerType::RetainerPage1 => &mut self.pages[0],
            ContainerType::RetainerPage2 => &mut self.pages[1],
            ContainerType::RetainerPage3 => &mut self.pages[2],
            ContainerType::RetainerPage4 => &mut self.pages[3],
            ContainerType::RetainerPage5 => &mut self.pages[4],
            ContainerType::RetainerPage6 => &mut self.pages[5],
            ContainerType::RetainerPage7 => &mut self.pages[6],
            ContainerType::RetainerEquippedItems => &mut self.equipped,
            ContainerType::RetainerGil => &mut self.gil,
            ContainerType::RetainerCrystals => &mut self.crystals,
            ContainerType::RetainerMarket => &mut self.market,
            _ => return None,
        })
    }

    /// The containers in the order retail sends them as a retainer is called: the pages, gil, crystals, market, then
    /// what they wear.
    pub const SUMMON_ORDER: [ContainerType; 11] = [
        ContainerType::RetainerPage1,
        ContainerType::RetainerPage2,
        ContainerType::RetainerPage3,
        ContainerType::RetainerPage4,
        ContainerType::RetainerPage5,
        ContainerType::RetainerPage6,
        ContainerType::RetainerPage7,
        ContainerType::RetainerGil,
        ContainerType::RetainerCrystals,
        ContainerType::RetainerMarket,
        ContainerType::RetainerEquippedItems,
    ];

    /// How many of their inventory slots are filled (RetainerInfo's item count.)
    pub fn item_count(&self) -> u8 {
        self.pages
            .iter()
            .flat_map(|page| page.slots.iter())
            .filter(|item| !item.is_empty_slot())
            .count() as u8
    }

    /// The market slots that hold something, with their asking prices.
    pub fn market_listings(&self) -> Vec<(u16, Item, u32)> {
        self.market
            .slots
            .iter()
            .enumerate()
            .filter(|(_, item)| !item.is_empty_slot())
            .map(|(slot, item)| {
                (
                    slot as u16,
                    *item,
                    self.market_prices.get(slot).copied().unwrap_or(0),
                )
            })
            .collect()
    }

    pub fn gil(&self) -> u32 {
        self.gil.slots[0].quantity.max(0) as u32
    }
}

/// Where a retainer called at a bell stands, as retail places them: 0.60 yalms from the bell, a quarter turn round it
/// from the player (the player's left as they face the bell), at the bell's height, wherever the player stood to ring
/// it. Bob's Chronofoil captures, June to December 2026: 33 calls at eleven bells in ten territories (three cities,
/// four inn rooms and four housing lobbies; clients 2026.09.15 to 2026.11.03), seventeen different places to stand
/// from 0.6 to 2.8 yalms off: the distance 0.60 and the angle 1.57 rad every time, and the same spot again whenever
/// the player hadn't moved. The retainer faces the player (`facing`); the client turns the player to the bell.
/// Until 2026-12-15 Kawari drew a point of the nearest pop range (the inn room's bed-side arrival spots, Bob's mark:
/// "retainer spawn position logic is not correct at all").
pub fn spot_by_bell(bell: Position, player: Position) -> Position {
    let (x, z) = (player.0.x - bell.0.x, player.0.z - bell.0.z);
    let distance = (x * x + z * z).sqrt();
    // The player on the bell itself (never seen): as if they stood south of it.
    let (x, z) = if distance > 0.001 {
        (x / distance, z / distance)
    } else {
        (0.0, 1.0)
    };
    Position(glam::Vec3A::new(
        bell.0.x + BELL_DISTANCE * z,
        bell.0.y,
        bell.0.z - BELL_DISTANCE * x,
    ))
}

/// The number retail's SpawnNpc for a retainer has where an NPC's layout ID goes, by territory
/// (`resources/data/retainer_spawn_ids.json`): the same at every bell of a territory and in every capture, and not
/// the retainer's place (an event NPC's or object's ID from elsewhere in the zone's layout). 0 where no call was
/// captured.
pub fn spawn_layout_id(territory: u16) -> u32 {
    static TABLE: std::sync::LazyLock<std::collections::HashMap<u16, u32>> =
        std::sync::LazyLock::new(|| {
            #[derive(Deserialize)]
            struct File {
                territories: std::collections::HashMap<String, u32>,
            }
            let file: File = serde_json::from_str(include_str!(
                "../../../resources/data/retainer_spawn_ids.json"
            ))
            .expect("retainer_spawn_ids.json is valid");
            file.territories
                .into_iter()
                .filter_map(|(territory, id)| Some((territory.parse().ok()?, id)))
                .collect()
        });
    TABLE.get(&territory).copied().unwrap_or(0)
}

/// The rotation of someone at `from` facing `to`: retail's retainers faced the player exactly (Bob's Chronofoil
/// captures.)
pub fn facing(from: Position, to: Position) -> f32 {
    (to.0.x - from.0.x).atan2(to.0.z - from.0.z)
}

/// A retainer's ID as the two numbers the bell's scenes use (high half first.)
pub fn split_id(id: u64) -> [u32; 2] {
    [(id >> 32) as u32, id as u32]
}

pub fn join_id(high: u32, low: u32) -> u64 {
    ((high as u64) << 32) | low as u64
}

/// Whether a container belongs to a retainer.
pub fn is_retainer_container(container_type: ContainerType) -> bool {
    matches!(
        container_type,
        ContainerType::RetainerPage1
            | ContainerType::RetainerPage2
            | ContainerType::RetainerPage3
            | ContainerType::RetainerPage4
            | ContainerType::RetainerPage5
            | ContainerType::RetainerPage6
            | ContainerType::RetainerPage7
            | ContainerType::RetainerEquippedItems
            | ContainerType::RetainerGil
            | ContainerType::RetainerCrystals
            | ContainerType::RetainerMarket
    )
}

/// One of a character's retainers.
#[derive(Debug, Clone)]
pub struct Retainer {
    pub id: u64,
    pub content_id: u64,
    /// Their slot in the bell's list (0-9.)
    pub display_order: u8,
    pub name: String,
    pub classjob: u8,
    pub level: u8,
    /// FFXIVClientStructs' RetainerTown: 1 Limsa Lominsa, 2 Gridania, 3 Ul'dah.
    pub town: u8,
    pub customize: CustomizeData,
    pub voice: u8,
    pub inventory: RetainerInventory,
    /// Unix time.
    pub hired_at: i64,
}

impl Retainer {
    /// A new retainer ID. Retail's look like 0x0078_0017_xxxx_xxxx; ours are random, below 2^63 so they fit the
    /// database's signed column.
    pub fn new_id() -> u64 {
        fastrand::u64(1 << 48..1 << 62)
    }

    /// Their entry in the bell's list.
    pub fn info(&self, sequence: u32) -> ServerZoneIpcData {
        let listings = self.inventory.market_listings();
        ServerZoneIpcData::RetainerInfo {
            sequence,
            unk2: 0,
            retainer_id: self.id,
            index: self.display_order,
            item_count: self.inventory.item_count(),
            gil: self.inventory.gil(),
            market_item_count: listings.len() as u8,
            town: self.town,
            classjob_id: self.classjob,
            level: self.level,
            // TODO: listings ending (retail: seven days after the retainer was last called.)
            market_expire: 0,
            venture_id: 0,
            venture_complete: 0,
            available: 1,
            unk11: 0,
            name: self.name.clone(),
        }
    }

    /// The retainer as an NPC standing in front of the player at `position`, facing `rotation` (the player's.) The
    /// server moves them to the bell's spot when it has one.
    pub fn spawn(&self, game_data: &mut GameData, position: Position, rotation: f32) -> SpawnNpc {
        let mut position = position;
        position.0.x += SUMMON_DISTANCE * rotation.sin();
        position.0.z += SUMMON_DISTANCE * rotation.cos();
        let facing = if rotation > 0.0 {
            rotation - std::f32::consts::PI
        } else {
            rotation + std::f32::consts::PI
        };

        // The model helpers work on an inventory's equipped items.
        let wearing = Inventory {
            equipped: self.inventory.equipped,
            ..Default::default()
        };
        // A retainer wearing nothing there has retail's retainer outfit instead (body, hands, legs and feet: model 38,
        // variants 25, 75, 52 and 106; the Equip retail sent for a newly hired retainer, Bob's 2026-10-18 capture.)
        let mut models = wearing.legacy_model_ids(game_data);
        for (slot, variant) in RETAINER_OUTFIT {
            if models[slot].id == 0 {
                models[slot] = LegacyEquipmentModelId {
                    id: RETAINER_OUTFIT_MODEL,
                    variant,
                    stain: 0,
                };
            }
        }

        SpawnNpc {
            common: CommonSpawn {
                main_weapon_model: wearing.get_main_weapon_id(game_data),
                sec_weapon_model: wearing.get_sub_weapon_id(game_data),
                max_health_points: RETAINER_HP,
                health_points: RETAINER_HP,
                max_resource_points: RETAINER_MP,
                resource_points: RETAINER_MP,
                display_flags: DisplayFlag::UNK1,
                rotation: facing,
                object_kind: ObjectKind::Retainer,
                voice: self.voice,
                level: self.level,
                classjob_id: self.classjob,
                position,
                models,
                second_model_stain_ids: wearing.second_model_stain_ids(),
                name: self.name.clone(),
                look: self.customize.clone(),
                target_id: ObjectTypeId {
                    object_id: ObjectId::default(),
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

/// The retainer outfit's model, and its variant for each model slot it covers (1 body, 2 hands, 3 legs, 4 feet.)
const RETAINER_OUTFIT_MODEL: u16 = 38;
const RETAINER_OUTFIT: [(usize, u8); 4] = [(1, 25), (2, 75), (3, 52), (4, 106)];

/// The character's retainers for the marketboard (PlayerRetainerInfo.)
pub fn player_retainer_info(retainers: &[Retainer]) -> PlayerRetainerInfo {
    let mut info = PlayerRetainerInfo::default();
    for (entry, retainer) in info
        .entries
        .iter_mut()
        .zip(retainers.iter().take(PLAYER_RETAINER_ENTRIES))
    {
        *entry = PlayerRetainerEntry {
            retainer_id: retainer.id,
            // The numbers retail sent; unknown.
            unk1: 0,
            unk2: 1,
            unk3: 0,
            unk4: 5,
            name: retainer.name.clone(),
        };
    }
    info
}

/// A CustomizeData as the hex the database keeps.
pub fn customize_to_hex(customize: &CustomizeData) -> String {
    let mut buffer = Cursor::new(Vec::new());
    customize.write_le(&mut buffer).unwrap();
    buffer
        .into_inner()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn customize_from_hex(hex: &str) -> Option<CustomizeData> {
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .filter_map(|i| hex.get(i..i + 2))
        .filter_map(|pair| u8::from_str_radix(pair, 16).ok())
        .collect();
    CustomizeData::read_le(&mut Cursor::new(bytes)).ok()
}

/// Whether `name` is one a retainer can have: one word of 3 to 20 letters (and apostrophes or hyphens), starting with a
/// capital, as the client's own check asks.
pub fn valid_name(name: &str) -> bool {
    let length = name.chars().count();
    (3..=20).contains(&length)
        && name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_alphabetic() || c == '\'' || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retainers_face_the_player() {
        // Three calls at a Limsa Lominsa bell on retail (Bob's Chronofoil capture of 2026-10-18): the retainer's
        // position and rotation, and where the player stood.
        let calls = [
            ([-149.066, 18.206, 20.005], [-148.292, 18.2, 20.905], 0.71),
            ([-149.641, 18.206, 20.108], [-148.641, 18.2, 20.065], 1.614),
            ([-149.687, 18.206, 20.15], [-148.075, 18.2, 19.375], 2.019),
        ];
        for (retainer, player, rotation) in calls {
            let from = Position(glam::Vec3A::from_array(retainer));
            let to = Position(glam::Vec3A::from_array(player));
            assert!((facing(from, to) - rotation).abs() < 0.01, "{retainer:?}");
        }
    }

    #[test]
    fn retainers_stand_a_quarter_turn_round_the_bell_from_the_player() {
        // Every different call in Bob's and Connor's Chronofoil captures (June to December 2026; 33 calls, these 17
        // apart): the territory, the bell (its EventObject in the layout), where the player stood, and where retail
        // put the retainer, facing which way.
        let calls: [(u16, [f32; 3], [f32; 3], [f32; 3], f32); 17] = [
            (
                429,
                [-4.893, 0.8, 5.863],
                [-3.901, -0.0, 4.242],
                [-5.404, 0.8, 5.549],
                2.2253,
            ),
            (
                628,
                [19.401, 4.05, 53.041],
                [20.538, 4.0, 54.968],
                [19.918, 4.05, 52.736],
                0.2718,
            ),
            (
                819,
                [-69.817, -7.7, 123.494],
                [-67.071, -7.482, 123.84],
                [-69.742, -7.7, 122.899],
                1.2329,
            ),
            (
                129,
                [-149.261, 18.206, 20.573],
                [-148.292, 18.2, 20.905],
                [-149.066, 18.206, 20.005],
                0.7098,
            ),
            (
                129,
                [-149.261, 18.206, 20.573],
                [-148.075, 18.2, 19.375],
                [-149.687, 18.206, 20.15],
                2.0187,
            ),
            (
                129,
                [-149.261, 18.206, 20.573],
                [-148.641, 18.2, 20.065],
                [-149.641, 18.206, 20.108],
                1.6138,
            ),
            (
                131,
                [118.578, 4.014, -92.973],
                [117.036, 4.0, -93.195],
                [118.493, 4.014, -92.379],
                -2.0812,
            ),
            (
                478,
                [0.385, 206.499, 51.433],
                [-0.936, 206.499, 50.76],
                [0.112, 206.499, 51.968],
                -2.4268,
            ),
            (
                131,
                [148.941, 4.0, -44.178],
                [149.177, 4.0, -42.388],
                [149.536, 4.0, -44.256],
                -0.1902,
            ),
            (
                177,
                [-2.518, 0.0, 5.202],
                [-1.552, 0.0, 4.616],
                [-2.829, 0.0, 4.689],
                1.6281,
            ),
            (
                178,
                [-2.419, 0.0, 4.011],
                [-2.319, 0.014, 3.392],
                [-3.011, -0.0, 3.915],
                2.2175,
            ),
            (
                178,
                [-2.419, 0.0, 4.011],
                [-0.807, 0.014, 4.092],
                [-2.389, -0.0, 3.412],
                1.1645,
            ),
            (
                178,
                [-2.419, 0.0, 4.011],
                [-3.516, -0.0, 3.564],
                [-2.645, -0.0, 4.567],
                -2.4261,
            ),
            (
                179,
                [-2.441, 0.0, 5.037],
                [-1.93, 0.0, 3.744],
                [-2.999, 0.0, 4.816],
                2.3573,
            ),
            (
                179,
                [-2.441, 0.0, 5.037],
                [-1.733, 0.0, 3.694],
                [-2.972, 0.0, 4.757],
                2.28,
            ),
            (
                133,
                [171.036, 15.5, -101.464],
                [170.526, 15.5, -102.351],
                [170.516, 15.5, -101.165],
                3.1338,
            ),
            (
                179,
                [-2.441, 0.0, 5.037],
                [-2.362, 0.0, 3.013],
                [-3.041, 0.0, 5.013],
                2.8145,
            ),
        ];
        for (territory, bell, player, retainer, rotation) in calls {
            let bell = Position(glam::Vec3A::from_array(bell));
            let player = Position(glam::Vec3A::from_array(player));
            let spot = spot_by_bell(bell, player);
            let off = spot.0.distance(glam::Vec3A::from_array(retainer));
            assert!(off < 0.03, "{territory}: {off:.3} yalms from retail's");
            // (Within 0.01 rad but for the first, 0.06 off: a bell 0.8 yalms above the floor the player stood on.)
            let turn = (facing(spot, player) - rotation).abs();
            assert!(
                turn < 0.08 || (turn - std::f32::consts::TAU).abs() < 0.08,
                "{territory}: facing {turn:.3} off"
            );
        }
        // The number in the spawn's layout ID is the territory's, not a place.
        assert_eq!(spawn_layout_id(131), 4255823);
        assert_eq!(spawn_layout_id(132), 0);
    }

    #[test]
    fn retainer_ids_in_scenes() {
        // A retail retainer ID and the two numbers the bell's return had (Bob's 2026-09-15 capture.)
        assert_eq!(split_id(0x0078_0017_4aa7_e097), [0x0078_0017, 0x4aa7_e097]);
        assert_eq!(join_id(0x0078_0017, 0x4aa7_e097), 0x0078_0017_4aa7_e097);
        // As the client returns it: the low half negative (the 2026-10-18 bundle.)
        assert_eq!(
            join_id(235_309_321, -1_966_305_711i64 as u32),
            0x0E06_8909_8ACC_8E51
        );
    }

    #[test]
    fn names() {
        assert!(valid_name("Abc"));
        assert!(valid_name("Mi'ra"));
        assert!(!valid_name("ab"));
        assert!(!valid_name("abc"));
        assert!(!valid_name("Two Words"));
        assert!(!valid_name("Abcdefghijklmnopqrstu"));
    }

    #[test]
    fn new_retainer_inventory() {
        let inventory = RetainerInventory::default();
        assert_eq!(inventory.item_count(), 0);
        assert_eq!(inventory.gil(), 0);
        assert_eq!(inventory.gil.slots[0].item_id, 1);
        assert_eq!(inventory.crystals.slots[17].item_id, 19);
        assert!(inventory.market_listings().is_empty());
        let json = serde_json::to_string(&inventory).unwrap();
        let back: RetainerInventory = serde_json::from_str(&json).unwrap();
        assert_eq!(back.pages[6].kind, ContainerType::RetainerPage7);
    }

    #[test]
    fn retainer_containers() {
        for container in RetainerInventory::SUMMON_ORDER {
            assert!(is_retainer_container(container));
            assert!(RetainerInventory::default().container(container).is_some());
        }
        assert!(!is_retainer_container(ContainerType::Inventory0));
    }
}
