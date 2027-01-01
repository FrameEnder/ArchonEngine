use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use glam::{Affine3A, EulerRot, Vec3A};
use parking_lot::Mutex;
use physis::{
    layer::{
        ExitRangeInstanceObject, InstanceObject, LayerEntryData, PopRangeInstanceObject,
        ServerPathInstanceObject, TriggerBoxShape, WardDivision,
    },
    lgb::Lgb,
    lvb::Lvb,
};

use crate::{
    FromServer, GameData, InstanceQuery, StatusEffects, TerritoryNameKind, ToServer, WarpInfo,
    common::{TerritoryTypeLocation, WarpTarget},
    lua::{KawariLua, KawariLuaState, LuaZone},
    server::{
        NetworkedActor, WorldDatabase, WorldServer,
        actor::{create_npc_common_spawn, field_enemy_base_hp, set_character_mode},
        fate::inform_fate_spawn,
        instance::{Instance, remove_actor_from_instance},
        job_gauge::JobGauge,
        network::{DestinationNetwork, NetworkState},
        party_bot, party_npc,
        task::QueuedTaskData,
    },
    zone_connection::{BaseParameters, TeleportQuery},
};
use kawari::{
    common::{
        CharacterMode, DUEL_RANGE, DistanceRange, DropIn, DropInLayer, DropInObjectData,
        ENTRANCE_CIRCLE_IDS, EOBJ_EXIT, EOBJ_HOUSING_ENTRANCE, EOBJ_SHORTCUT,
        EOBJ_SHORTCUT_EXPLORER_MODE, EstateType, EventState, GimmickAccessorType,
        GimmickRectTriggerType, HandlerType, ObjectId, PlotState, Position, TerritoryIntendedUse,
        WARP_DELAY, WarpType, cylinder_test, euler_to_direction, internal_apartment_lobby_zone_id,
        internal_apartment_zone_id, internal_fc_chamber_zone_id, internal_housing_row,
    },
    config::get_config,
    ipc::zone::{
        ActorControlCategory, ActorSetPos, CharacterDataFlag, CommonSpawn, Conditions, DisplayFlag,
        EventLogMessage, ObjectKind, PlayerVisibility, PrepareZoning, PrepareZoningFlag,
        ServerZoneIpcData, ServerZoneIpcSegment, SpawnNpc, SpawnObject, SpawnTreasure,
        WeatherChange,
    },
};

#[derive(Debug, Clone)]
pub enum MapGimmick {
    /// Seen for final boss triggers in Sastasha
    Generic,
    /// Jump pads like the ones in Gold Saucer.
    Jump {
        /// The position to land on.
        to_position: Vec3A,
        /// The GimmickJump type.
        gimmick_jump_type: u32,
        /// The animation ID to play for the EObj.
        sgb_animation_id: u32,
        /// The EObj's instance ID to play the animation for.
        eobj_instance_id: u32,
    },
    /// Unsure of what to call these, but these are "exit lines" like as seen in the overworld but go to another poprange in the same zone.
    /// Used heavily in instanced content.
    FakeExit {
        exit_pop_range_id: u32,
        /// The GimmickRect row, whose event says the line, and the line's LogMessage row (0 for none.)
        row: u32,
        log_message: u32,
    },
}

/// Simpler form of a MapRange object designed for collision detection.
#[derive(Debug, Default, Clone)]
pub struct MapRange {
    /// Trigger box shape.
    pub trigger_box_shape: TriggerBoxShape,
    /// Position of this range in the world.
    pub position: Vec3A,
    /// Relative scale of this range.
    pub scale: Vec3A,
    /// Whether this map range represents a sanctuary.
    pub sanctuary: bool,
    /// Whether this map range represents a PvP duel area.
    pub duel: bool,
    /// Whether this map range represents a gimmick, like a jumping pad.
    pub gimmick: Option<MapGimmick>,
    /// Game Object ID. Also known as the layout ID. The client sends this when discovering new areas.
    pub instance_id: u32,
    /// The MapRange's discovery index. Unclear if this is the same as DiscoveryIndex on the Map sheet.
    pub discovery_id: Option<u8>,
    /// Whether this map range represents an instance exit.
    pub entrance: bool,
    /// What FATE this MapRange is associated with, if any.
    pub fate: Option<u32>,
    /// Whether this belongs to the housing subdivision.
    pub housing_subdivision: bool,
}

impl MapRange {
    pub fn contains(&self, position: Vec3A) -> bool {
        match self.trigger_box_shape {
            TriggerBoxShape::Box => {
                // TODO: support oriented boxes (this is used by sanctuary boundaries, for some reason)
                let min_x = self.position.x - (self.scale[0]);
                let max_x = self.position.x + (self.scale[0]);

                let min_y = self.position.y - (self.scale[1]);
                let max_y = self.position.y + (self.scale[1]);

                let min_z = self.position.z - (self.scale[2]);
                let max_z = self.position.z + (self.scale[2]);

                position.x >= min_x
                    && position.x <= max_x
                    && position.y >= min_y
                    && position.y <= max_y
                    && position.z >= min_z
                    && position.z <= max_z
            }
            TriggerBoxShape::Cylinder => {
                // TODO: support arbitrarily-rotated cylinders
                let length = self.scale[1] * 2.0;
                let length_sq = f32::powi(length, 2);

                let pt1 = Vec3A::from_array([
                    self.position.x,
                    self.position.y - self.scale[1],
                    self.position.z,
                ]);
                let pt2 = Vec3A::from_array([
                    self.position.x,
                    self.position.y + self.scale[1],
                    self.position.z,
                ]);

                let radius = self.scale[0]; // TODO: support individual radii (if that's even a thing, assert please)
                let radius_sq = f32::powi(radius, 2);

                cylinder_test(pt1, pt2, length_sq, radius_sq, position) != -1.0
            }
            _ => false, // TODO: support other shapes
        }
    }
}

#[derive(Debug)]
struct HousingPlot {
    entrance_position: Vec3A,
}

/// Represents a loaded zone
#[derive(Debug, Default)]
pub struct Zone {
    pub id: u16,
    pub internal_name: String,
    pub region_name: String,
    pub place_name: String,
    pub intended_use: TerritoryIntendedUse,
    pub layer_groups: Vec<Lgb>,
    pub navimesh_path: String,
    /// The file the territory's navmesh was in before each territory had its own (`territory_navmesh_path`), when
    /// that's another one: used until its own is made.
    pub shared_navimesh_path: String,
    cached_npc_base_ids: HashMap<ObjectId, u32>,
    /// Where every event NPC and event object of the layout stands, whatever festival its layer is of: its layout ID, and
    /// whether it's an object (`event_npcs_near`.)
    event_npc_spots: Vec<(u32, Vec3A, bool)>,
    /// The base IDs of the map's own event objects by layout ID: aetherytes and shards, which the server doesn't
    /// spawn, and every event object of its layers (the client shows a quest's itself). Upstream keeps the spawned ones' on each connection (`ZoneConnection::cached_eobj_base_ids`.)
    cached_eobj_base_ids: HashMap<u32, u32>,
    pub map_ranges: Vec<MapRange>,
    dropin_layers: Vec<DropInLayer>,
    cached_objects: HashMap<u32, SpawnObject>,
    cached_npcs: HashMap<u32, SpawnNpc>,
    /// The same by layout ID and BNpcBase, for a layout that brings out several kinds (FATE 487's enemies.)
    cached_kinds: HashMap<(u32, u32), SpawnNpc>,
    cached_treasure: HashMap<u32, SpawnTreasure>,
    layer_set: i32,
    cached_housing_plots: Vec<HousingPlot>,
    pub cached_pop_ranges: HashMap<u32, (Position, f32)>,
    pub cached_paths: HashMap<u32, ServerPathInstanceObject>,
    /// Layout IDs of the drop-ins' battle NPCs that stand where they are instead of wandering.
    pub stationary_npcs: HashSet<u32>,
    /// Battle NPCs of a duty (layout IDs) that wander while idle, and how far from where they stand (a drop-in's
    /// `wanders`.)
    pub wanderers: HashMap<u32, f32>,
    /// Battle NPCs (layout IDs) that walk a path while idle, and its ServerPath's layout ID (a drop-in's `patrol`.)
    pub patrols: HashMap<u32, u32>,
    /// The drop-ins' unspoiled, legendary and ephemeral gathering points, spawned while they're up
    /// (`Instance::update_timed_gathering_points`.)
    pub timed_gathering_points: Vec<TimedGatheringPoint>,
    /// The duty's exits (EObj IDs), hidden until it's complete (`get_event_objects`): every event object whose gimmick
    /// is the duty exit (GimmickAccessor of the DutyExit kind), not only 2000139, which most dungeons use; the Thousand
    /// Maws of Toto-Rak's is 2000683 (its EObj Data the same GimmickAccessor, 5; retail spawned it hidden and showed it
    /// as the duty was complete, Bob's Chronofoil captures caa5e908 and 1fac2416 of 2026-10-30.)
    pub exit_eobjs: Vec<u32>,
    /// The duty's shortcuts (`is_duty_shortcut`): spawned hidden, shown when the director points them somewhere.
    pub shortcut_eobjs: Vec<u32>,
    /// Every event object (layout ID) in the zone's layers that are on (`get_event_objects`), spawned or not. The
    /// collision has the gimmicks of the others too (layers no layer set turns on, as the Praetorium's from before its
    /// remake), never spawned: see `Instance::mark_unspawned_gimmicks`.
    pub layer_eobjs: HashSet<u32>,
}

/// Whether this event object's gimmick is the duty exit (its EObj Data a GimmickAccessor of the DutyExit kind.)
fn is_duty_exit(game_data: &mut GameData, base_id: u32) -> bool {
    if base_id == EOBJ_EXIT {
        return true;
    }
    let data = game_data.get_eobj_data(base_id).0;
    data >> 16 == HandlerType::GimmickAccessor as u32
        && game_data
            .lookup_gimmick_accessor(data & 0xFFFF)
            .is_some_and(|(kind, ..)| matches!(kind, GimmickAccessorType::DutyExit))
}

/// Whether an EObj is a duty's shortcut: 2000700, or one whose event is the same gimmick as 2000700's (its
/// GimmickAccessor, from the EObj sheet's Data). Castrum Meridianum's is 2000603 (by the entrance, layout 9088364),
/// whose GimmickAccessor is 74 as 2000700's is in the duties before it (Bob's Chronofoil captures 6320ae56 and
/// deea324c: scene 1, flags 0x2001); retail spawned it hidden (state 7) until the last room, and Kawari, knowing
/// 2000700 alone, showed it from the start (Bob's mark of 2026-11-19).
pub fn is_duty_shortcut(game_data: &mut GameData, base_id: u32) -> bool {
    if base_id == EOBJ_SHORTCUT {
        return true;
    }
    let shortcut = game_data.get_eobj_data(EOBJ_SHORTCUT).0;
    shortcut >> 16 == HandlerType::GimmickAccessor as u32
        && game_data.get_eobj_data(base_id).0 == shortcut
}

/// A gathering point that's only up at certain Eorzea times.
#[derive(Debug, Clone)]
pub struct TimedGatheringPoint {
    pub spawn: SpawnObject,
    /// When it's up, in Eorzea minutes of the day (start, end.)
    pub windows: Vec<(u32, u32)>,
}

impl Zone {
    pub fn load(game_data: &mut GameData, id: u16) -> Self {
        let mut zone = Self {
            id,
            ..Default::default()
        };

        let Some(row) = game_data.territory_type_sheet.row(id as u32) else {
            tracing::warn!("Invalid zone id {id}!");
            return zone;
        };

        if let Some(intended_use) = TerritoryIntendedUse::from_repr(row.TerritoryIntendedUse) {
            zone.intended_use = intended_use;
        } else {
            tracing::warn!(
                "Unknown TerritoryIntendedUse {} for zone id {id}. Please report this as a bug!",
                row.TerritoryIntendedUse
            );
        }

        if row.Bg.is_empty() {
            tracing::warn!("No BG path for zone id {id}. This is not a bug in Kawari.");
            return zone;
        }

        let path = format!("bg/{}.lvb", row.Bg);
        if let Ok(lvb) = game_data.resource.parsed::<Lvb>(&path) {
            let mut load_lgb = |path: &str| -> Option<Lgb> {
                let lgb = game_data.resource.parsed::<Lgb>(path);
                if let Err(e) = &lgb {
                    tracing::warn!("Failed to parse {path}: {e}. Please report this as a bug!")
                }

                lgb.ok()
            };

            for section in &lvb.sections {
                for path in &section.lgb_paths {
                    if let Some(lgb) = load_lgb(path) {
                        zone.layer_groups.push(lgb);
                    }
                }

                for layer_set in &section.layer_sets.layer_sets {
                    if layer_set.territory_type_id == id {
                        zone.layer_set = layer_set.id;
                        let shared_path = layer_set.nvm_path.value.replace("/server/data/", "");
                        // The level's other territories name the same file (Mor Dhona and its quest battles'
                        // copies): each has its own layers, so each gets its own.
                        let shared = section.layer_sets.layer_sets.iter().any(|other| {
                            other.id != layer_set.id
                                && other.nvm_path.value == layer_set.nvm_path.value
                        });
                        zone.navimesh_path = territory_navmesh_path(&shared_path, id, shared);
                        if zone.navimesh_path != shared_path {
                            zone.shared_navimesh_path = shared_path;
                        }

                        break;
                    }
                }
            }
            log_layer_filters(
                id,
                &lvb.sections[0].layer_sets.layer_sets,
                &zone.layer_groups,
            );

            let mut search_dirs: Vec<String> = get_config()
                .filesystem
                .additional_resource_paths
                .iter()
                .cloned()
                .map(|mut x| {
                    x.push_str("/dropins/");
                    x
                })
                .collect();
            search_dirs.push("resources/dropins/".to_string());

            // Every drop-in for this zone in the first folder that has any (a zone can have several, e.g. Middle La
            // Noscea's gathering points and its battle NPCs; it used to stop at the first, so only one of them loaded.)
            for search_dir in search_dirs {
                let Ok(search_dir) = std::fs::read_dir(search_dir) else {
                    continue;
                };
                let mut entries: Vec<_> = search_dir.flatten().collect();
                entries.sort_by_key(|entry| entry.file_name());
                let mut loaded_any = false;

                // Load drop-ins
                for entry in entries {
                    if !entry.file_name().to_str().unwrap().ends_with(".json") {
                        continue;
                    }

                    if let Ok(contents) = std::fs::read_to_string(entry.path()) {
                        match serde_json::from_str::<DropIn>(&contents) {
                            Ok(mut dropin) => {
                                // Its LGB is one of the level's, or it names the territory itself
                                // (`territory/1049`: a duty's own, whose level isn't known where it was written.)
                                if lvb
                                    .sections
                                    .iter()
                                    .any(|section| section.lgb_paths.contains(&dropin.appends))
                                    || dropin.appends == format!("territory/{id}")
                                {
                                    tracing::info!("Loaded dropin from {:?}", entry.path());
                                    // Only the layers that are this territory's (`DropInLayer::territories`.)
                                    dropin.layers.retain(|layer| layer.is_for(id));
                                    zone.dropin_layers.append(&mut dropin.layers);
                                    loaded_any = true;
                                }
                            }
                            Err(err) => {
                                tracing::warn!("Failed to load drop-in {:?}: {err:?}", entry.path())
                            }
                        }
                    }
                }
                if loaded_any {
                    break;
                }
            }
        }

        // create NPC ID cache
        for layer_group in &zone.layer_groups {
            for chunk in &layer_group.chunks {
                for layer in &chunk.layers {
                    zone.event_npc_spots
                        .extend(event_npc_spots_of(layer, zone.layer_set));
                    for object in &layer.objects {
                        let (scale, rotation, translation) =
                            Affine3A::from(object.transform).to_scale_rotation_translation();

                        match &object.data {
                            LayerEntryData::EventNPC(npc) => {
                                zone.cached_npc_base_ids.insert(
                                    ObjectId(object.instance_id),
                                    npc.parent_data.parent_data.base_id,
                                );
                            }
                            // Aetherytes and shards are part of the map (the server doesn't spawn them), and the
                            // client talks to them by layout ID; their base ID is the Aetheryte row, so quests can
                            // check `BASE_ID == AETHERYTE0` (Close to Home in Ul'dah.)
                            LayerEntryData::Aetheryte(aetheryte) => {
                                zone.cached_eobj_base_ids
                                    .insert(object.instance_id, aetheryte.parent_data.base_id);
                            }
                            // Event objects too: the server spawns only those of EObj PopType 1; the client shows
                            // the rest itself (a quest's, PopType 3, while the quest is at them) and talks to them
                            // by layout ID. Without their base ID here a quest's `BASE_ID == EOBJECT0` was never
                            // true: You Have Selected Regicide's barrier threshold (EObj 2003347, PopType 3) started
                            // the quest's event and finished it with nothing, nine times (Bob's marks of
                            // 2026-12-04.)
                            LayerEntryData::EventObject(eobj) => {
                                zone.cached_eobj_base_ids
                                    .entry(object.instance_id)
                                    .or_insert(eobj.parent_data.base_id);
                            }
                            LayerEntryData::MapRange(map_range) => {
                                zone.map_ranges.push(MapRange {
                                    trigger_box_shape: map_range.parent_data.trigger_box_shape,
                                    position: translation.into(),
                                    scale: scale.into(),
                                    sanctuary: map_range.rest_bonus_enabled,
                                    instance_id: object.instance_id,
                                    discovery_id: if map_range.discovery_enabled {
                                        Some(map_range.discovery_id)
                                    } else {
                                        None
                                    },
                                    housing_subdivision: map_range.housing_enabled
                                        && map_range.housing_subdivision
                                            == WardDivision::SubDivision,
                                    ..Default::default()
                                });
                            }
                            LayerEntryData::EventRange(event_range) => {
                                zone.map_ranges.push(MapRange {
                                    trigger_box_shape: event_range.parent_data.trigger_box_shape,
                                    position: translation.into(),
                                    scale: scale.into(),
                                    duel: object.instance_id == DUEL_RANGE,
                                    instance_id: object.instance_id,
                                    // A FATE is its territory's: only from a layer of this territory's layer
                                    // set. Mor Dhona's (layers FATE_..., territory 156's set only) began in Castrum
                                    // Centri as Escape from Castrum Centri has it (335, the same level): "FATE 521
                                    // isn't scripted yet!" five times as Bob went in, 2026-11-14.
                                    fate: fate_layer(zone.layer_set, |set| {
                                        layer.header.has_layer_set(set)
                                    })
                                    .then(|| game_data.find_fate_by_event_range(object.instance_id))
                                    .flatten(),
                                    ..Default::default()
                                });
                            }
                            LayerEntryData::PopRange(_) => {
                                // Don't check layer set here because it fails pop ranges in Moonfire Faire?
                                zone.cached_pop_ranges.insert(
                                    object.instance_id,
                                    (
                                        Position(translation.into()),
                                        euler_to_direction(rotation.to_euler(EulerRot::XYZ)),
                                    ),
                                );
                            }
                            _ => {}
                        }
                    }

                    // Second pass for eobjs
                    for object in &layer.objects {
                        if !layer.header.has_layer_set(zone.layer_set as u32) {
                            continue;
                        }

                        if let LayerEntryData::EventObject(eobj) = &object.data {
                            let eobj_data = game_data.get_eobj_data(eobj.parent_data.base_id);

                            if eobj_data.handler_type() == HandlerType::GimmickRect {
                                // GimmickRects are used for stuff like the Golden Saucer jumping pads, and is handled server-side.
                                // Thus, we need to go through and mark these MapRanges to play said event.
                                if let Some(gimmick_rect_info) =
                                    game_data.get_gimmick_rect_info(eobj_data.event_id())
                                    && let Some(target_pop_range) =
                                        zone.find_pop_range(gimmick_rect_info.Params[1])
                                {
                                    let gimmick_jump_type = gimmick_rect_info.Params[0];
                                    let target_event_range = gimmick_rect_info.LayoutID;
                                    let sgb_animation_id = gimmick_rect_info.Params[2];

                                    // 8 seems to indicate a jumping pad
                                    if GimmickRectTriggerType::from_repr(
                                        gimmick_rect_info.TriggerIn,
                                    )
                                    .unwrap()
                                        == GimmickRectTriggerType::Jump
                                    {
                                        let (_, _, translation) =
                                            Affine3A::from(target_pop_range.0.transform)
                                                .to_scale_rotation_translation();

                                        let map_gimmick = MapGimmick::Jump {
                                            to_position: translation.into(),
                                            gimmick_jump_type,
                                            sgb_animation_id,
                                            eobj_instance_id: object.instance_id,
                                        };

                                        for map_range in &mut zone.map_ranges {
                                            if map_range.instance_id == target_event_range {
                                                map_range.gimmick = Some(map_gimmick);
                                                break;
                                            }
                                        }
                                    } else {
                                        tracing::warn!(
                                            "Unsupported Gimmick trigger for EventObj {}",
                                            gimmick_rect_info.TriggerIn
                                        );
                                    }
                                } else {
                                    tracing::warn!("Failed to lookup Gimmick {}?!", eobj_data);
                                }
                            }
                        } else if let LayerEntryData::EventRange(_) = &object.data
                            && let Some(gimmick_rect_info) =
                                game_data.lookup_gimmick_rect(object.instance_id)
                        {
                            let mut map_gimmick = None;
                            match GimmickRectTriggerType::from_repr(gimmick_rect_info.TriggerIn)
                                .unwrap()
                            {
                                // (FaithTalk: where Duty Support's members say a line. Which one says what is the
                                // duty's script's: what the row's own param means isn't known.)
                                GimmickRectTriggerType::Cutscene
                                | GimmickRectTriggerType::VVDRouteTrigger
                                | GimmickRectTriggerType::FaithTalk => {
                                    // FIXME: We should make this less "generic".
                                    map_gimmick = Some(MapGimmick::Generic {});
                                }
                                GimmickRectTriggerType::FakeExit => {
                                    // Seen for same-zone "exit ranges" like the one in the beginning of Sycrus Tower
                                    map_gimmick = Some(MapGimmick::FakeExit {
                                        exit_pop_range_id: gimmick_rect_info.Params[0],
                                        row: game_data
                                            .gimmick_rect_lookup
                                            .get(&object.instance_id)
                                            .copied()
                                            .unwrap_or_default(),
                                        log_message: gimmick_rect_info.Params[1],
                                    });
                                }
                                _ => tracing::warn!(
                                    "Unknown GimmickRect type: {} for EventRange {}",
                                    gimmick_rect_info.TriggerIn,
                                    object.instance_id
                                ),
                            }

                            for map_range in &mut zone.map_ranges {
                                if map_range.instance_id == object.instance_id {
                                    map_range.gimmick = map_gimmick;
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        // load names
        let fallback = "<Unable to load name!>";
        zone.internal_name = game_data
            .get_territory_name(id as u32, TerritoryNameKind::Internal)
            .unwrap_or(fallback.to_string());
        zone.region_name = game_data
            .get_territory_name(id as u32, TerritoryNameKind::Region)
            .unwrap_or(fallback.to_string());
        zone.place_name = game_data
            .get_territory_name(id as u32, TerritoryNameKind::Place)
            .unwrap_or(fallback.to_string());

        // create housing plot cache
        if zone.intended_use == TerritoryIntendedUse::HousingOutdoor
            && let Some(housing_row) = internal_housing_row(id)
            && let Some(land_sets) = game_data.get_land_sets(housing_row)
        {
            for land_set in land_sets {
                if let Some(map_range) = zone
                    .map_ranges
                    .iter()
                    .find(|x| x.instance_id == land_set.MapRange)
                {
                    let sheet =
                        game_data.get_plot_entrance(id, zone.cached_housing_plots.len() as u16);
                    zone.cached_housing_plots.push(HousingPlot {
                        entrance_position: plot_entrance(map_range.position, sheet),
                    });
                } else {
                    tracing::warn!(
                        "Failed to find map range for {land_set:?}? The entrance won't spawn!"
                    );
                }
            }
        }

        // create path cache
        for layer in &zone.dropin_layers {
            for object in &layer.objects {
                if let DropInObjectData::ServerPath(server_path) = &object.data {
                    zone.cached_paths
                        .insert(object.layout_id, server_path.clone());
                }
            }
        }

        zone
    }

    /// Search for an exit box matching an id.
    pub fn find_exit_box(
        &self,
        instance_id: u32,
    ) -> Option<(&InstanceObject, &ExitRangeInstanceObject)> {
        for layer_group in &self.layer_groups {
            for layer in &layer_group.chunks[0].layers {
                if !of_zone(&layer.header, self.layer_set) {
                    continue;
                }

                for object in &layer.objects {
                    if let LayerEntryData::ExitRange(exit_range) = &object.data
                        && object.instance_id == instance_id
                    {
                        return Some((object, exit_range));
                    }
                }
            }
        }

        None
    }

    /// Every layout object in the current layer set (world bots' places: `world_bots`.)
    pub fn layout_objects(&self) -> impl Iterator<Item = &InstanceObject> {
        self.layer_groups
            .iter()
            .flat_map(|layer_group| layer_group.chunks[0].layers.iter())
            .filter(|layer| layer.header.has_layer_set(self.layer_set as u32))
            .flat_map(|layer| layer.objects.iter())
    }

    /// Any layout object by its instance ID, in the current layer set.
    pub fn find_layout_object(&self, instance_id: u32) -> Option<&InstanceObject> {
        self.layer_groups
            .iter()
            .flat_map(|layer_group| layer_group.chunks[0].layers.iter())
            .filter(|layer| of_zone(&layer.header, self.layer_set))
            .flat_map(|layer| layer.objects.iter())
            .find(|object| object.instance_id == instance_id)
    }

    /// The pop range nearest an exit box of this zone: where those who come in by that zone line land.
    pub fn nearest_pop_range(&self, exit_box_id: u32) -> Option<u32> {
        let (exit_box, _) = self.find_exit_box(exit_box_id)?;
        let at = glam::Vec3::from_array(exit_box.transform.translation);
        self.cached_pop_ranges
            .iter()
            .map(|(id, (position, _))| (*id, (glam::Vec3::from(position.0) - at).length()))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// A pop range by its layout ID: on a layer of this zone's, or on one that's no layer set's in particular
    /// (`of_no_layer_set`), whichever festival is on.
    pub fn find_pop_range(
        &self,
        instance_id: u32,
    ) -> Option<(&InstanceObject, &PopRangeInstanceObject)> {
        for layer_group in &self.layer_groups {
            for layer in &layer_group.chunks[0].layers {
                if !of_zone(&layer.header, self.layer_set) {
                    continue;
                }

                for object in &layer.objects {
                    if let LayerEntryData::PopRange(pop_range) = &object.data
                        && object.instance_id == instance_id
                    {
                        return Some((object, pop_range));
                    }
                }
            }
        }

        None
    }

    /// Where each of this zone's exit boxes leads (the territory), for scripts (`player.zone:exit_territory(id)`.)
    fn exit_territories(&self) -> HashMap<u32, u16> {
        let mut exits = HashMap::new();
        for layer_group in &self.layer_groups {
            for layer in &layer_group.chunks[0].layers {
                if !of_zone(&layer.header, self.layer_set) {
                    continue;
                }
                for object in &layer.objects {
                    if let LayerEntryData::ExitRange(exit_range) = &object.data {
                        exits.insert(object.instance_id, exit_range.territory_type);
                    }
                }
            }
        }
        exits
    }

    pub fn to_lua_zone(&self, weather_id: u8, query: InstanceQuery) -> LuaZone {
        LuaZone {
            zone_id: self.id,
            weather_id,
            internal_name: self.internal_name.clone(),
            region_name: self.region_name.clone(),
            place_name: self.place_name.clone(),
            intended_use: self.intended_use,
            cached_npc_base_ids: self.cached_npc_base_ids.clone(),
            cached_eobj_base_ids: self.cached_eobj_base_ids.clone(),
            cached_pop_ranges: self.cached_pop_ranges.clone(),
            exit_territories: self.exit_territories(),
            query,
            housing_subdivision_map_range: self
                .map_ranges
                .iter()
                .find(|x| x.housing_subdivision)
                .cloned(),
            ..Default::default()
        }
    }

    /// The entrance by its circle's EObj ID (`Some(base_id)`) or its layout ID.
    fn find_entrance_from_base_id(&self, base_id: u32) -> Option<&InstanceObject> {
        self.find_entrance_by(Some(base_id), None)
    }

    fn find_entrance_by(
        &self,
        base_id: Option<u32>,
        layout_id: Option<u32>,
    ) -> Option<&InstanceObject> {
        // First, we need to find the EventObject for the entrance:
        let mut bound_id = None;
        for layer_group in &self.layer_groups {
            for layer in &layer_group.chunks[0].layers {
                if !layer.header.has_layer_set(self.layer_set as u32) {
                    continue;
                }

                for object in &layer.objects {
                    if let LayerEntryData::EventObject(eobj) = &object.data
                        && (base_id == Some(eobj.parent_data.base_id)
                            || layout_id == Some(object.instance_id))
                    {
                        bound_id = Some(eobj.bound_instance_id);
                        break;
                    }
                }
            }
        }

        bound_id?;

        // Then find the linked instance object, which is usually a SGB.
        for layer_group in &self.layer_groups {
            for layer in &layer_group.chunks[0].layers {
                if !layer.header.has_layer_set(self.layer_set as u32) {
                    continue;
                }

                for object in &layer.objects {
                    if object.instance_id == bound_id.unwrap() {
                        return Some(object);
                    }
                }
            }
        }

        None
    }

    /// Tries to locate the entrance circle used in instanced content.
    ///
    /// Fork: retail's circle for this territory first, by its layout ID (`entrance_circles.json`), as an EObj ID can
    /// be a circle in one duty and something else in another; the EObj IDs only for a duty not recorded.
    pub fn find_entrance(&self) -> Option<&InstanceObject> {
        if let Some(layout_id) = crate::entrance_facing::entrance_circle(self.id)
            && let Some(object) = self.find_entrance_by(None, Some(layout_id))
        {
            return Some(object);
        }
        for base_id in ENTRANCE_CIRCLE_IDS {
            if let Some(object) = self.find_entrance_from_base_id(base_id) {
                return Some(object);
            }
        }

        None
    }

    /// Where the summoning bell with this layout ID stands: its EventObject among the zone's layers. A retainer called
    /// at it stands by it (`retainer::spot_by_bell`, docs/src/fork/retainers.md).
    pub fn bell_position(&self, bell_id: u32) -> Option<Position> {
        for layer_group in &self.layer_groups {
            for layer in &layer_group.chunks[0].layers {
                if !of_zone(&layer.header, self.layer_set) {
                    continue;
                }
                for object in &layer.objects {
                    if let LayerEntryData::EventObject(_) = &object.data
                        && object.instance_id == bell_id
                    {
                        return Some(Position(Vec3A::from_array(object.transform.translation)));
                    }
                }
            }
        }
        None
    }

    /// Returns a random pop range in this zone.
    pub fn find_random_pop_range(&self) -> Option<&InstanceObject> {
        let object_id = fastrand::choice(&self.cached_pop_ranges)?.0;
        self.find_pop_range(*object_id).map(|x| x.0)
    }

    /// Returns a random pop range from a given layer.
    pub fn find_pop_range_by_layer(&self, name: &str) -> Option<u32> {
        for layer_group in &self.layer_groups {
            for layer in &layer_group.chunks[0].layers {
                if layer.header.name.value == name
                    && layer.header.has_layer_set(self.layer_set as u32)
                {
                    for object in &layer.objects {
                        // Return the first one for now
                        if let LayerEntryData::PopRange(_) = &object.data {
                            return Some(object.instance_id);
                        }
                    }
                }
            }
        }

        None
    }

    /// Returns a list of event objects to spawn by default. If `explorer_mode`, replaces the shortcut object.
    ///
    /// For example, the Gold Saucer arcade machines or shortcuts in dungeons.
    /// Notes the event objects in its layers that are on (`layer_eobjs`), spawned or not.
    pub fn note_layer_eobjs(&mut self) {
        let mut eobjs = HashSet::new();
        for layer_group in &self.layer_groups {
            for layer in &layer_group.chunks[0].layers {
                if !layer.header.has_layer_set(self.layer_set as u32) {
                    continue;
                }
                for object in &layer.objects {
                    if let LayerEntryData::EventObject(_) = &object.data {
                        eobjs.insert(object.instance_id);
                    }
                }
            }
        }
        self.layer_eobjs = eobjs;
    }

    pub fn get_event_objects(
        &mut self,
        game_data: &mut GameData,
        explorer_mode: bool,
    ) -> Vec<(SpawnObject, String)> {
        let mut object_spawns = Vec::new();

        for layer_group in &self.layer_groups {
            for layer in &layer_group.chunks[0].layers {
                if !layer.header.has_layer_set(self.layer_set as u32) {
                    continue;
                }

                for object in &layer.objects {
                    let (scale, rotation, translation) =
                        Affine3A::from(object.transform).to_scale_rotation_translation();

                    if let LayerEntryData::EventObject(eobj) = &object.data {
                        let base_id = if eobj.parent_data.base_id == EOBJ_SHORTCUT && explorer_mode
                        {
                            EOBJ_SHORTCUT_EXPLORER_MODE
                        } else {
                            eobj.parent_data.base_id
                        };

                        // Hide shortcuts and exits, these are spawned later by the director.
                        let exit = is_duty_exit(game_data, eobj.parent_data.base_id);
                        if exit && !self.exit_eobjs.contains(&eobj.parent_data.base_id) {
                            self.exit_eobjs.push(eobj.parent_data.base_id);
                        }
                        let shortcut = is_duty_shortcut(game_data, eobj.parent_data.base_id);
                        if shortcut && !self.shortcut_eobjs.contains(&eobj.parent_data.base_id) {
                            self.shortcut_eobjs.push(eobj.parent_data.base_id);
                        }
                        let event_state = if (shortcut && !explorer_mode) || exit {
                            EventState::OFF | EventState::UNK2 | EventState::UNK3
                        } else if explorer_mode {
                            // HACK: disable all walls in Explorer Mode
                            EventState::OFF | EventState::UNK2 | EventState::UNK3
                        } else {
                            EventState::empty()
                        };

                        let (pop_type, targetable) =
                            game_data.get_eobj_extra_data(eobj.parent_data.base_id);

                        let spawn = SpawnObject {
                            kind: ObjectKind::EventObj,
                            base_id,
                            not_targetable: !targetable,
                            event_state,
                            entity_id: Instance::generate_actor_id(),
                            layout_id: object.instance_id,
                            bind_layout_id: eobj.bound_instance_id,
                            radius: scale[0],
                            rotation: euler_to_direction(rotation.to_euler(EulerRot::XYZ)),
                            position: Position(translation.into()),
                            ..Default::default()
                        };
                        self.cached_objects.insert(eobj.parent_data.base_id, spawn);
                        if pop_type == 1 {
                            object_spawns.push((spawn, layer.header.name.value.clone()));
                        }
                    }

                    if let LayerEntryData::Treasure(treasure) = &object.data
                        && !explorer_mode
                    {
                        self.cached_treasure.insert(
                            treasure.parent_data.base_id,
                            SpawnTreasure {
                                base_id: treasure.parent_data.base_id,
                                entity_id: Instance::generate_actor_id(),
                                layout_id: object.instance_id,
                                rotation: euler_to_direction(rotation.to_euler(EulerRot::XYZ)),
                                position: Position(translation.into()),
                                ..Default::default()
                            },
                        );
                    }
                }
            }
        }

        // Only dropins are checked for gathering points, because they strip that from retail LGBs.
        object_spawns.extend(self.gathering_point_spawns(game_data));

        // housing plot entrances
        for (i, plot) in self.cached_housing_plots.iter().enumerate() {
            let spawn = SpawnObject {
                kind: ObjectKind::EventObj,
                base_id: EOBJ_HOUSING_ENTRANCE,
                entity_id: Instance::generate_actor_id(),
                radius: 1.0,
                position: Position(plot.entrance_position),
                args2: u32::from_le_bytes([0, i as u8, 0, 0]),
                ..Default::default()
            };
            object_spawns.push((spawn, String::default()));
        }

        object_spawns
    }

    /// The drop-ins' gathering points that are always up, and (in `timed_gathering_points`) the timed ones. As retail
    /// (Bob's Chronofoil captures), every position of a point is sent; the client shows the one its phase table picks
    /// (`args1`: integrity, phase slot, this position's index, how many positions; 7.57 `0x140E8E8F0`.) A layout in
    /// two drop-ins is spawned once, from the one with retail's arguments; points without them get theirs worked out
    /// here (positions in descending layout ID order, as retail numbered them, and a free phase slot.)
    fn gathering_point_spawns(&mut self, game_data: &mut GameData) -> Vec<(SpawnObject, String)> {
        let mut points: Vec<(u32, u32, Position, Option<u32>)> = Vec::new(); // layout, point, position, args
        for layer in &self.dropin_layers {
            for object in &layer.objects {
                if let DropInObjectData::GatheringPoint {
                    base_id,
                    spawn_args,
                } = object.data
                {
                    match points.iter_mut().find(|p| p.0 == object.layout_id) {
                        Some(existing) => {
                            if existing.3.is_none() {
                                *existing =
                                    (object.layout_id, base_id, object.position, spawn_args);
                            }
                        }
                        None => {
                            points.push((object.layout_id, base_id, object.position, spawn_args))
                        }
                    }
                }
            }
        }

        let used_slots: HashSet<u8> = points
            .iter()
            .filter_map(|p| p.3.map(|args| args.to_le_bytes()[1]))
            .collect();
        let mut free_slots = (1..crate::gathering::PHASE_SLOTS as u8)
            .rev()
            .filter(|slot| !used_slots.contains(slot));
        let mut derived: HashMap<u32, (u8, Vec<u32>)> = HashMap::new(); // point -> slot, its layouts
        for (layout, point, _, args) in &points {
            if args.is_none() {
                derived
                    .entry(*point)
                    .or_insert_with(|| (free_slots.next().unwrap_or(0), Vec::new()))
                    .1
                    .push(*layout);
            }
        }

        let mut spawns = Vec::new();
        self.timed_gathering_points.clear();
        for (layout, point, position, args) in points {
            let (_, _, count, _, point_type) = game_data.get_gathering_point(point);
            // Levequest points only appear for their leve.
            if point_type == 3 {
                continue;
            }
            let args1 = args.unwrap_or_else(|| {
                let (slot, mut layouts) = derived[&point].clone();
                layouts.sort_unstable_by(|a, b| b.cmp(a));
                let index = layouts.iter().position(|l| *l == layout).unwrap_or(0);
                u32::from_le_bytes([count, slot, index as u8, layouts.len().min(3) as u8])
            });
            let spawn = SpawnObject {
                kind: ObjectKind::GatheringPoint,
                base_id: point,
                entity_id: Instance::generate_actor_id(),
                layout_id: layout,
                radius: 1.0,
                args1,
                position,
                ..Default::default()
            };
            let windows = game_data.get_gathering_point_windows(point);
            if !windows.is_empty() {
                self.timed_gathering_points
                    .push(TimedGatheringPoint { spawn, windows });
                continue;
            }
            self.cached_objects.insert(point, spawn);
            spawns.push((spawn, String::default()));
        }
        spawns
    }

    /// Returns an SpawnObject for the given base ID.
    pub fn get_event_object(&self, base_id: u32) -> Option<SpawnObject> {
        self.cached_objects.get(&base_id).cloned()
    }

    /// The event object (of the zone's layout, spawned or the client's own) nearest `position` on the ground, within
    /// `radius` yalms of it, for something thrown or placed there (a ground-targeted key item, `action::
    /// event_item_on_ground_landed`.)
    pub fn event_object_near(&self, position: Vec3A, radius: f32) -> Option<SpawnObject> {
        self.cached_objects
            .values()
            .filter(|object| object.kind == ObjectKind::EventObj)
            .map(|object| {
                let offset = object.position.0 - position;
                (object, offset.x.hypot(offset.z))
            })
            .filter(|(_, distance)| *distance <= radius)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(object, _)| *object)
    }

    /// The event NPCs and event objects of the layout within `radius` yalms of `position` on the ground, the nearest first,
    /// with whether each is an object: what a quest's area action reaches (`action::use_action_among_event_npcs`.)
    pub fn event_npcs_near(&self, position: Vec3A, radius: f32) -> Vec<(u32, bool)> {
        spots_near(&self.event_npc_spots, position, radius)
    }

    /// Returns an SpawnNpc for the given instance ID.
    pub fn get_battle_npc(&self, instance_id: u32) -> Option<SpawnNpc> {
        self.cached_npcs.get(&instance_id).cloned()
    }

    /// The battle NPC of this layout and BNpcBase; any of the layout's for a base of 0.
    pub fn get_battle_npc_of(&self, instance_id: u32, base_id: u32) -> Option<SpawnNpc> {
        if base_id == 0 {
            return self.get_battle_npc(instance_id);
        }
        self.cached_kinds.get(&(instance_id, base_id)).cloned()
    }

    /// Returns an SpawnTreasure for the given base ID.
    pub fn get_treasure(&self, base_id: u32) -> Option<SpawnTreasure> {
        self.cached_treasure.get(&base_id).cloned()
    }

    /// Returns a list of battle NPCs to spawn.
    pub fn get_npcs(&mut self, game_data: &mut GameData) -> Vec<SpawnNpc> {
        let mut npc_spawns = Vec::new();

        // Only dropins are checked for battle npcs, because they strip that from retail LGBs.
        for layer in &self.dropin_layers {
            for object in &layer.objects {
                if let DropInObjectData::BattleNpc {
                    base_id,
                    name_id,
                    hp,
                    level,
                    nonpop,
                    hostile,
                    gimmick_id,
                    max_links,
                    link_family,
                    link_range,
                    display_flags,
                    stationary,
                    wanders,
                    patrol,
                    character_data_flags,
                    behavior,
                    ref appearance,
                    mount,
                } = object.data
                {
                    if stationary {
                        self.stationary_npcs.insert(object.layout_id);
                    }
                    if let Some(yalms) = wanders {
                        self.wanderers.insert(object.layout_id, yalms);
                    }
                    if let Some(path) = patrol {
                        self.patrols.insert(object.layout_id, path);
                    }
                    // Without a set HP, an ordinary enemy of its zone's expansion at its level.
                    let hp = hp.or_else(|| {
                        let ex_version = game_data.get_ex_version(self.id).unwrap_or(0);
                        field_enemy_base_hp(ex_version, level as u8)
                    });
                    let base_npc = create_npc_common_spawn(game_data, base_id, name_id, hp, level);
                    let mut spawn = SpawnNpc {
                        gimmick_id,
                        character_data_flags: match character_data_flags {
                            Some(flags) => CharacterDataFlag::from_bits_retain(flags),
                            None if hostile => CharacterDataFlag::HOSTILE,
                            None => CharacterDataFlag::empty(),
                        },
                        max_links,
                        link_family,
                        link_range,
                        common: CommonSpawn {
                            position: object.position,
                            rotation: object.rotation,
                            layout_id: object.layout_id,
                            display_flags: display_flags
                                .map(DisplayFlag)
                                .unwrap_or(base_npc.common.display_flags),
                            behavior: behavior.unwrap_or(base_npc.common.behavior),
                            current_mount: mount.unwrap_or(base_npc.common.current_mount),
                            ..base_npc.common
                        },
                        ..base_npc
                    };
                    if let Some(appearance) = appearance {
                        apply_appearance(&mut spawn, appearance);
                    }

                    self.cached_npcs.insert(object.layout_id, spawn.clone());
                    self.cached_kinds
                        .insert((object.layout_id, base_id), spawn.clone());
                    if !nonpop {
                        npc_spawns.push(spawn);
                    }
                }
                if let DropInObjectData::EventNpc { base_id, nonpop } = object.data {
                    let (model_chara, customize, _, behavior) =
                        game_data.find_enpc(base_id).unwrap();

                    let spawn = SpawnNpc {
                        common: CommonSpawn {
                            base_id,
                            name_id: base_id,
                            model_chara,
                            object_kind: ObjectKind::EventNpc,
                            position: object.position,
                            rotation: object.rotation,
                            look: customize,
                            layout_id: object.layout_id,
                            behavior,
                            ..game_data.get_enpc_equip(base_id)
                        },
                        ..Default::default()
                    };

                    self.cached_npcs.insert(object.layout_id, spawn.clone());
                    if !nonpop {
                        npc_spawns.push(spawn);
                    }
                }
            }
        }

        npc_spawns
    }

    /// Returns a list of MapRanges that overlap this position.
    pub fn get_overlapping_map_ranges(&self, position: Vec3A) -> Vec<&MapRange> {
        self.map_ranges
            .iter()
            .filter(|x| x.contains(position))
            .collect()
    }
}

/// What retail's PrepareZoning says for a warp of each type: how the character is hidden, the fade, the flags and the
/// VFX. From every PrepareZoning in Bob's Chronofoil captures (3,123 of them, counted 2026-12-16 with the housing
/// capture b7cee495): each type had one look, and **flag 0x08 was set exactly when the warp went to another
/// territory**, whatever the type (upstream's name for it is `PRESERVE_COMPANION`.)
///
/// | Type | Hidden | Fade | Flags | VFX | Seen |
/// |---|---|---|---|---|---|
/// | 1 Normal (a Warp row: ferries, lifts, doors; a quest's move) | 1 | 1 | 0 | | 588 (79 with 0x01 too, when isn't known) |
/// | 2 | 1 | 1 | 0 | | 16 |
/// | 3 Translate (a zone line; a ward's zone line menu) | 0 | 255 | 0 | | 156 |
/// | 4 Teleport, 6 a ticket, 7 Return | 1 | 1 | 0x02 | | 816, 62, 42 |
/// | 10 a porter's ride, 14, 20, 23 | 1 | 1 | 0x02 | | 17, 1, 1, 12 |
/// | 12 into a duty or quest battle | 1 | 1 | 0x01 | | 253 |
/// | 13 out of one | 1 | 1 | 0x03 | | 253 |
/// | 15 TownTranslate (aethernet, a city's residential aethernet) | 2 | 1 | 0x02 | 112 | 396 |
/// | 18 the layer filter's | 1 | 1 | 0 | | 68 |
/// | 22 | 1 | 1 | 0 | | 7 |
///
/// The revive (5: 2, 3, 0x02, VFX 181), the return to a start (8: 2, 1, 0x02, VFX 113) and an event's move (25) are
/// sent by their own code. Teleporting within a zone with warp type 1 and nothing hidden, as Kawari did, left the
/// player in the teleport animation after landing (Bentbranch, 2026-10-16 bundle; Moraby Drydocks, 2026-10-22
/// bundle); until 2026-12-16 only Teleport, Return, a ticket, a porter and the layer filter had retail's look, and
/// every other warp went out with nothing hidden and no 0x08.
///
/// Since upstream's warps (merged 2026-12-16) a warp can say its look itself (`WarpInfo`, Lua's `WarpBuilder`):
/// `prepare_zoning_look` takes it at its word, and still sets 0x08 by the territory for the types in this table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ZoningLook {
    pub player_visibility: PlayerVisibility,
    pub fade_out_length: u8,
    pub flags: PrepareZoningFlag,
    pub vfx_id: u16,
}

/// Retail's look for a warp of this type, `None` for a type that wasn't seen or whose sender says it itself.
pub(crate) fn zoning_look(warp_type: WarpType, same_zone: bool) -> Option<ZoningLook> {
    let unk2 = PrepareZoningFlag::UNK2;
    let none = PrepareZoningFlag::default();
    let hide = PlayerVisibility::Hide;
    let (player_visibility, fade_out_length, mut flags, vfx_id) = match warp_type {
        WarpType::Normal | WarpType::Unk2 | WarpType::Unk18 | WarpType::Unk22 => (hide, 1, none, 0),
        WarpType::Translate => (PlayerVisibility::Keep, 255, none, 0),
        WarpType::Teleport
        | WarpType::Ticket
        | WarpType::Return
        | WarpType::ChocoboTaxi
        | WarpType::Unk14
        | WarpType::HousingTeleport
        | WarpType::Unk23 => (hide, 1, unk2, 0),
        WarpType::EnterInstanceContent => (hide, 1, PrepareZoningFlag::HIDE_TERRITORY_NAME, 0),
        WarpType::LeaveInstanceContent => {
            (hide, 1, PrepareZoningFlag::HIDE_TERRITORY_NAME | unk2, 0)
        }
        WarpType::TownTranslate => (PlayerVisibility::FadeOut, 1, unk2, 112),
        // Back from the dead: in a duty (four in Bob's captures) and home from the field (4178e9bd, two.)
        WarpType::Resurrection => (PlayerVisibility::FadeOut, 1, unk2, 113),
        _ => return None,
    };
    if !same_zone {
        flags |= PrepareZoningFlag::PRESERVE_COMPANION;
    }
    Some(ZoningLook {
        player_visibility,
        fade_out_length,
        flags,
        vfx_id,
    })
}

/// What a warp's PrepareZoning says: what the warp says itself (upstream's `WarpBuilder`), or, when it names only its
/// type, retail's look for the type. Either way 0x08 goes by whether the territory changes, for the types retail's
/// captures cover: upstream's scripts set it or leave it out whatever the destination.
pub(crate) fn prepare_zoning_look(info: &WarpInfo, same_zone: bool) -> ZoningLook {
    let by_type = zoning_look(info.warp_type, same_zone);
    let says_itself = info.player_visibility != PlayerVisibility::Keep
        || info.flags != PrepareZoningFlag::default()
        || info.vfx_id != 0
        || info.fade_out_length != 1;
    let mut look = match by_type {
        Some(look) if !says_itself => look,
        _ => ZoningLook {
            player_visibility: info.player_visibility,
            fade_out_length: info.fade_out_length,
            flags: info.flags,
            vfx_id: info.vfx_id,
        },
    };
    if by_type.is_some() {
        look.flags
            .set(PrepareZoningFlag::PRESERVE_COMPANION, !same_zone);
    }
    look
}

/// Retail's PrepareZoning into and out of a duty or a quest battle, which the server's own zone changes there didn't
/// send (253 entries and 253 exits in Bob's captures: type 12 with flags 0x09 on the way in, the duty's territory;
/// type 13 with 0x0B on the way out, the territory gone back to, with 0x8000 set in 42 exits of 52 looked at; what
/// the bit says isn't known.)
pub(crate) fn send_content_prepare_zoning(
    network: &mut NetworkState,
    actor_id: ObjectId,
    territory_type_id: u16,
    entering: bool,
) {
    let warp_type = if entering {
        WarpType::EnterInstanceContent
    } else {
        WarpType::LeaveInstanceContent
    };
    let Some(look) = zoning_look(warp_type, false) else {
        return;
    };
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::PrepareZoning(PrepareZoning {
        territory_type_id: if entering {
            territory_type_id
        } else {
            territory_type_id | 0x8000
        },
        warp_type,
        vfx_id: look.vfx_id,
        player_visibility: look.player_visibility,
        fade_out_length: look.fade_out_length,
        flags: look.flags,
        ..Default::default()
    }));
    network.send_to_by_actor_id(
        actor_id,
        FromServer::PacketSegment(ipc, actor_id),
        DestinationNetwork::ZoneClients,
    );
}

pub fn begin_change_zone<'a>(
    data: &'a mut WorldServer,
    network: &mut NetworkState,
    game_data: &mut GameData,
    lua: &KawariLua,
    territory_type_id: u16,
    actor_id: ObjectId,
    query: Option<InstanceQuery>,
    info: &WarpInfo,
) -> (&'a mut Instance, bool) {
    let mut needs_init_zone = false;
    let same_zone = data
        .find_actor_instance(actor_id)
        .is_some_and(|instance| instance.zone.id == territory_type_id);
    let look = prepare_zoning_look(info, same_zone);
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::PrepareZoning(PrepareZoning {
        territory_type_id,
        warp_type: info.warp_type,
        vfx_id: look.vfx_id,
        loading_screen_vfx_id: info.loading_screen_vfx_id,
        player_visibility: look.player_visibility,
        fade_out_length: look.fade_out_length,
        flags: look.flags,
        ..Default::default()
    }));

    network.send_to_by_actor_id(
        actor_id,
        FromServer::PacketSegment(ipc, actor_id),
        DestinationNetwork::ZoneClients,
    );

    if let Some(current_instance) = data.find_actor_instance_mut(actor_id) {
        // This is to prevent actors from disappearing when warping within the same zone.
        if current_instance.zone.id != territory_type_id {
            needs_init_zone = true;
        }
    } else {
        needs_init_zone = true;
    }

    // The ward is only populated when ToServer::ChangeZone is sent, and is generally needed for all housing I guess
    if matches!(query, Some(InstanceQuery::Ward { .. })) {
        needs_init_zone = true;
    }

    if needs_init_zone {
        remove_actor_from_instance(data, network, actor_id);
    }

    // TODO: use these
    let mut position = Default::default();
    let mut rotation = Default::default();

    // Only call ensure_exists if we actually need to create a zone, otherwise it could throw away housing information
    let instance = if needs_init_zone {
        if let Some(query) = query {
            data.ensure_exists_query(game_data, lua, territory_type_id, query)
        } else {
            data.ensure_exists(
                network,
                game_data,
                lua,
                actor_id,
                territory_type_id,
                &mut position,
                &mut rotation,
            )
        }
    } else {
        // Within the same zone they stay in the instance they're in. A private area (the Waking Sands) would
        // otherwise get a new instance for every warp in it, and the player stayed behind in the old one as well:
        // the next zone change took them out of the old one only, so they were in two instances, and the quest
        // battle they entered next was loaded from Eastern Thanalan's (its monsters, its FATEs, no director;
        // Bob's bundle of 2026-10-28.)
        data.find_actor_instance_mut(actor_id).unwrap()
    };

    if needs_init_zone {
        // Insert an empty actor that will be filled later
        instance.insert_empty_actor(actor_id);
    }

    (instance, needs_init_zone)
}

/// Whether a layer includes "these layer sets" and names none: a festival's (all 111 of Old Gridania's event NPC layers), which
/// is on with its festival in whichever territory of the level, and a few of event areas' own. `has_layer_set` says no to those.
///
/// A Warp can send players to a pop range on one, and not only of the festival that's on: 20 of the 569 there are do. The
/// way out of 2026's Starlight Stalls (131587, festival 258) is a pop range of 2024's (153), 2.5 yalms in front of the NPC who
/// takes you in, and Bob came out at 0, 0, 0 (his mark of 2026-12-29: "Failed to find pop range 11111121 in zone 133".)
fn of_no_layer_set(header: &physis::layer::LayerHeader) -> bool {
    let sets = &header.layer_set_referenced_list;
    matches!(
        sets.referenced_type,
        physis::layer::LayerSetReferencedType::Include
    ) && sets.layer_set_ids.is_empty()
}

/// Whether something of a layer's, asked for by its ID or by where it stands, is this zone's to find: the layer's of the zone's
/// layer set, or of none in particular (`of_no_layer_set`). What the server spawns, or picks at random, goes by `has_layer_set`
/// alone: a festival's event objects are the client's (retail spawned none), and are there only while it's on.
///
/// The one place this is asked. The way out of the Starlight Stalls and the children the sleigh's bell is rung for were each
/// missed for the same reason an hour apart (Bob's marks of 2026-12-29.)
fn of_zone(header: &physis::layer::LayerHeader, layer_set: i32) -> bool {
    header.has_layer_set(layer_set as u32) || of_no_layer_set(header)
}

/// Where a layer's event NPCs and event objects stand (`Zone::event_npc_spots`), none if the layer isn't the zone's.
fn event_npc_spots_of(layer: &physis::layer::Layer, layer_set: i32) -> Vec<(u32, Vec3A, bool)> {
    if !of_zone(&layer.header, layer_set) {
        return Vec::new();
    }
    layer
        .objects
        .iter()
        .filter_map(|object| {
            let is_object = match object.data {
                LayerEntryData::EventNPC(_) => false,
                LayerEntryData::EventObject(_) => true,
                _ => return None,
            };
            Some((
                object.instance_id,
                Vec3A::from_array(object.transform.translation),
                is_object,
            ))
        })
        .collect()
}

/// Finds a random position from the pop range. Most have several positions available to stop people from spawning in the same place.
fn pick_point_in_pop_range(object: &InstanceObject) -> Position {
    let LayerEntryData::PopRange(pop_range) = &object.data else {
        return Position(glam::Vec3A::from_array(object.transform.translation));
    };

    let Some(rand) = fastrand::choice(&pop_range.positions) else {
        return Position(glam::Vec3A::from_array(object.transform.translation));
    };

    Position(glam::Vec3A::from_array(object.transform.translation) + glam::Vec3A::from_slice(rand))
}

/// Sends the needed information to ZoneConnection for a zone change.
pub fn change_zone_warp_to_pop_range(
    data: &mut WorldServer,
    network: &mut NetworkState,
    game_data: &mut GameData,
    lua: &KawariLua,
    destination_zone_id: u16,
    destination_instance_id: u32,
    from_actor_id: ObjectId,
    query: Option<InstanceQuery>,
    info: &WarpInfo,
) {
    let (target_instance, needs_init_zone) = begin_change_zone(
        data,
        network,
        game_data,
        lua,
        destination_zone_id,
        from_actor_id,
        query,
        info,
    );

    let exit_position;
    let exit_rotation;
    if let Some((destination_object, _)) =
        target_instance.zone.find_pop_range(destination_instance_id)
    {
        let (_, rotation, _) =
            Affine3A::from(destination_object.transform).to_scale_rotation_translation();
        exit_position = Some(pick_point_in_pop_range(destination_object));
        exit_rotation = Some(euler_to_direction(rotation.to_euler(EulerRot::XYZ)));
    } else if let Some(npc) = target_instance.zone.get_battle_npc(destination_instance_id) {
        // An NPC's layout ID: in front of it, facing it. The GATEs' "pop ranges" (GFATEParams' LGBPopRange) are their
        // entrances' NPCs, and retail's GATE Keepers put the player 4.5 yalms in front of Sabotender Guia, turned to
        // her (Bob's Chronofoil capture 2c98f9e8: ActorSetPos at (-53.36, 3.26, -65.00), facing -1.82, from her at
        // (-57.86, 3.26, -65.40) facing 1.35.)
        const IN_FRONT: f32 = 4.5;
        let facing = npc.common.rotation;
        let position = npc.common.position.0
            + Vec3A::new(facing.sin() * IN_FRONT, 0.0, facing.cos() * IN_FRONT);
        exit_position = Some(Position(position));
        let turned = facing + std::f32::consts::PI;
        exit_rotation = Some(if turned > std::f32::consts::PI {
            turned - std::f32::consts::TAU
        } else {
            turned
        });
    } else {
        tracing::warn!(
            "Failed to find pop range {destination_instance_id} in zone {}",
            target_instance.zone.id
        );
        exit_position = None;
        exit_rotation = None;
    }

    do_change_zone(
        network,
        target_instance,
        needs_init_zone,
        exit_position,
        exit_rotation,
        from_actor_id,
        info,
    );
}

/// A player over a line to elsewhere in the zone (a GimmickRect's TriggerIn 6), sent on as retail's: the line's
/// LogMessage from its own event, the move within the duty (`warp_player_within`), and their bots with them, as every
/// character of a party was. The Keeper of the Lake's two (rows 971 and 973, messages 2407 and 2408: the message and the
/// PrepareZoning together, everyone's ActorSetPos 1.52 s later; Bob's Chronofoil capture a65853e2.)
pub fn send_on(
    network: &mut NetworkState,
    instance: &mut Instance,
    actor_id: ObjectId,
    pop_range: u32,
    line: kawari::common::HandlerId,
    log_message: u32,
) {
    let Some((object, _)) = instance.zone.find_pop_range(pop_range) else {
        tracing::warn!("Failed to find pop range {pop_range} for {line}!");
        return;
    };
    let (_, rotation, _) = Affine3A::from(object.transform).to_scale_rotation_translation();
    let rotation = euler_to_direction(rotation.to_euler(EulerRot::XYZ));
    let position = pick_point_in_pop_range(object);
    send_to_spot(
        network,
        instance,
        actor_id,
        position,
        rotation,
        line,
        log_message,
    );
}

/// `send_on`'s sending, to a spot: the line's log message, the player's warp within the zone, and their party's Player
/// NPCs beside them.
pub fn send_to_spot(
    network: &mut NetworkState,
    instance: &mut Instance,
    actor_id: ObjectId,
    position: Position,
    rotation: f32,
    line: kawari::common::HandlerId,
    log_message: u32,
) {
    if log_message != 0 {
        let ipc = EventLogMessage {
            handler_id: line,
            message_type: log_message,
            params: Vec::new(),
        }
        .package()
        .unwrap();
        network.send_to_by_actor_id(
            actor_id,
            FromServer::PacketSegment(ipc, actor_id),
            DestinationNetwork::ZoneClients,
        );
    }
    crate::server::director::warp_player_within(instance, network, actor_id, position, rotation);
    crate::server::party_bot::warp_beside(network, instance, actor_id, position.0, rotation);
}

/// Sends the needed information to ZoneConnection for a zone change.
pub fn change_zone_warp_to_entrance(
    network: &mut NetworkState,
    game_data: &mut GameData,
    target_instance: &mut Instance,
    needs_init_zone: bool,
    from_actor_id: ObjectId,
    warp_info: &WarpInfo,
) {
    let mut destiation_object = None;

    if let Some(director) = &target_instance
        .directors
        .iter()
        .find(|x| x.id.handler_type() == HandlerType::PublicContent)
    {
        // Some PublicContent has the pop range defined in the Excel sheet, we can use that if available.
        if let Some(pop_range_id) = game_data.find_public_content_pop_range(director.id.event_id())
        {
            destiation_object = target_instance
                .zone
                .find_pop_range(pop_range_id)
                .map(|(x, _)| x);
        }
    }

    // An InstanceContent's players face the way its entrance rect (an EventRange) does, as Sapphire does it: the
    // entrance circle's own object faced 0 in the Copperbell Mines, where retail turned players to 1.788 in all three
    // runs (Bob's captures and bundle of 2026-10-25).
    let entrance_rect_rotation = target_instance
        .content_handler_id()
        .filter(|id| id.handler_type() == HandlerType::InstanceContent)
        .and_then(|id| game_data.find_instance_content_entrance_rect(id.event_id()))
        .and_then(|rect| {
            let object = target_instance.zone.find_layout_object(rect);
            if object.is_none() {
                tracing::warn!("Entrance rect {rect} isn't in the zone's layout!");
            }
            object
        })
        .map(|rect| {
            let (_, rotation, _) = Affine3A::from(rect.transform).to_scale_rotation_translation();
            let facing = euler_to_direction(rotation.to_euler(EulerRot::XYZ));
            tracing::info!("The entrance rect {} faces {facing}", rect.instance_id);
            facing
        });

    let mut exit_position;
    let mut exit_rotation;
    if let Some(destination_object) = destiation_object.or(target_instance.zone.find_entrance()) {
        let (_, rotation, _) =
            Affine3A::from(destination_object.transform).to_scale_rotation_translation();
        exit_position = Some(pick_point_in_pop_range(destination_object));
        exit_rotation = Some(euler_to_direction(rotation.to_euler(EulerRot::XYZ)));
    } else {
        // Fork: a duty whose entrance circle isn't in ENTRANCE_CIRCLE_IDS. `questkit chronofoil <captures> --layers`
        // names the circle from a retail capture of the duty.
        tracing::error!(
            "Territory {}'s entrance circle isn't in ENTRANCE_CIRCLE_IDS: players come in at a random pop range",
            target_instance.zone.id
        );
        // I strongly suspect things like the Battlehall actuall end up doing this anyway (but not as a fallback)
        if let Some(destination_object) = target_instance.zone.find_random_pop_range() {
            tracing::warn!("Picking a random poprange as a fallback...");

            let (_, rotation, _) =
                Affine3A::from(destination_object.transform).to_scale_rotation_translation();
            exit_position = Some(pick_point_in_pop_range(destination_object));
            exit_rotation = Some(euler_to_direction(rotation.to_euler(EulerRot::XYZ)));
        } else {
            exit_position = None;
            exit_rotation = None;
        }
    }
    // Which way they face: a duty script's `ENTRANCE_ROTATION`, else retail's recorded facing (`entrance_facing.json`),
    // else the entrance rect's, else the entrance object's. The rect's was wrong in most duties (Toto-Rak 0 for
    // retail's 1.5708; Bob's bundle 20261030-165554.)
    let script_rotation = target_instance
        .directors
        .iter()
        .find(|director| director.id.handler_type() == HandlerType::InstanceContent)
        .and_then(|director| director.entrance_rotation());
    let territory = target_instance.zone.id;
    if let Some(rotation) = script_rotation {
        exit_rotation = Some(rotation);
    } else if let Some(rotation) = crate::entrance_facing::entrance_facing(territory) {
        tracing::info!("Players come in facing {rotation} (retail's, recorded for {territory})");
        exit_rotation = Some(rotation);
    } else if entrance_rect_rotation.is_some() {
        exit_rotation = entrance_rect_rotation;
    }
    // One of a party, or whose party the Duty Finder fills: a spot of their own by the circle (`Instance::entrance_spot`.)
    // Alone, or with Duty Support, retail's player came in at its middle.
    let filling = target_instance.pending_duty_bots.contains(&from_actor_id);
    let with_others = !filling
        || (crate::server::duty_finder::fills_the_party(target_instance.content_settings())
            && !target_instance
                .pending_duty_support
                .contains_key(&from_actor_id));
    if needs_init_zone
        && with_others
        && let Some(spot) = target_instance.entrance_spot(from_actor_id, filling)
    {
        exit_position = Some(spot);
    }

    do_change_zone(
        network,
        target_instance,
        needs_init_zone,
        exit_position,
        exit_rotation,
        from_actor_id,
        warp_info,
    );
}

/// Teleports one player to another.
pub fn change_zone_to_player(
    network: &mut NetworkState,
    data: &mut WorldServer,
    game_data: &mut GameData,
    lua: &KawariLua,
    from_actor_id: ObjectId,
    to_actor_id: ObjectId,
) {
    let destination_zone_id;
    {
        let Some(target_instance) = data.find_actor_instance(to_actor_id) else {
            return;
        };

        destination_zone_id = target_instance.zone.id;
    }

    let (target_instance, needs_init_zone) = begin_change_zone(
        data,
        network,
        game_data,
        lua,
        destination_zone_id,
        from_actor_id,
        None,
        &WarpInfo::default(),
    );

    let Some(target_actor) = target_instance.find_actor(to_actor_id) else {
        return;
    };

    do_change_zone(
        network,
        target_instance,
        needs_init_zone,
        Some(target_actor.position()),
        Some(target_actor.rotation()),
        from_actor_id,
        &WarpInfo::default(),
    );
}

/// Where a plot's entrance object stands: the sheet's spot when it is the range's own (within the range's footprint),
/// the range's centre otherwise. The Lavender Beds' ranges sit on retail's spots; the Goblet's are 5.7 to 7.6 yalms
/// above them and Shirogane's 21.3 (the eighth plot's centre at 31.3 over ground at 10: Bob's mark of 2026-12-16,
/// where the client had the door out of reach), the ranges there being boxes centred above the ground.
pub(crate) fn plot_entrance(range: Vec3A, sheet: Option<[f32; 3]>) -> Vec3A {
    // How far the two may lie apart on the ground and still be one spot (retail's were within 0.4).
    const SAME_SPOT: f32 = 3.0;
    match sheet {
        Some([x, y, z]) if (x - range.x).hypot(z - range.z) <= SAME_SPOT => Vec3A::new(x, y, z),
        Some(sheet) => {
            tracing::warn!(
                "A plot's entrance in the sheet {sheet:?} isn't at its range {range:?}; the range is used"
            );
            range
        }
        None => range,
    }
}

/// Sends the needed information to ZoneConnection for a zone change.
pub fn change_zone_warp_to_house_entrance(
    data: &mut WorldServer,
    network: &mut NetworkState,
    game_data: &mut GameData,
    lua: &KawariLua,
    destination_zone_id: u16,
    from_actor_id: ObjectId,
    query: Option<InstanceQuery>,
    info: &WarpInfo,
) {
    let (target_instance, needs_init_zone) = begin_change_zone(
        data,
        network,
        game_data,
        lua,
        destination_zone_id,
        from_actor_id,
        query,
        info,
    );

    // seems to be in all housing zones
    let destination_instance_id = target_instance
        .zone
        .find_pop_range_by_layer("LVD_entrance_01")
        .unwrap_or_default();

    let exit_position;
    let exit_rotation;
    if let Some((destination_object, _)) =
        target_instance.zone.find_pop_range(destination_instance_id)
    {
        let (_, rotation, _) =
            Affine3A::from(destination_object.transform).to_scale_rotation_translation();
        exit_position = Some(pick_point_in_pop_range(destination_object));
        exit_rotation = Some(euler_to_direction(rotation.to_euler(EulerRot::XYZ)));
    } else {
        tracing::warn!(
            "Failed to find pop range {destination_instance_id} in zone {}",
            target_instance.zone.id
        );
        exit_position = None;
        exit_rotation = None;
    }

    do_change_zone(
        network,
        target_instance,
        needs_init_zone,
        exit_position,
        exit_rotation,
        from_actor_id,
        info,
    );
}

/// Sends the needed information to ZoneConnection for a zone change.
pub fn do_change_zone(
    network: &mut NetworkState,
    target_instance: &mut Instance,
    needs_init_zone: bool,
    exit_position: Option<Position>,
    exit_rotation: Option<f32>,
    from_actor_id: ObjectId,
    info: &WarpInfo,
) {
    let from_id = network.find_by_actor(from_actor_id).unwrap();
    let state = network.get_state_mut(from_id).unwrap();

    if needs_init_zone {
        // Clear spawn pools
        state.actor_allocator.clear();
        state.object_allocator.clear();
        state.zoned_in = None;

        // now that we have all of the data needed, inform the connection of where they need to be
        let msg = FromServer::ChangeZone(
            exit_position.unwrap_or_default(),
            exit_rotation.unwrap_or_default(),
            target_instance.lua_zone(),
            target_instance.content_handler_id(),
        );
        network.send_to(from_id, msg, DestinationNetwork::ZoneClients);
    } else {
        // Where they'll be, kept now: a client that doesn't move once it's there sends no position to say so, and
        // what goes by the player's position in the meantime went by where they had been. After a wipe, the party's
        // NPCs got up where the player had fallen, beside the boss brought back, and started the fight again before
        // the recommencement (Bob's bundle 20261109-195426, the Navel.)
        if let Some(position) = exit_position
            && let Some(NetworkedActor::Player { spawn, .. }) =
                target_instance.find_actor_mut(from_actor_id)
        {
            spawn.common.position = position;
            if let Some(rotation) = exit_rotation {
                spawn.common.rotation = rotation;
            }
        }
        // We want to delay sending this to give time for the client to fade out. Riding, they stay on (`set_pos_arg`.)
        let arg = match target_instance.find_actor(from_actor_id) {
            Some(NetworkedActor::Player { spawn, .. }) => {
                crate::server::director::set_pos_arg(spawn.common.mode, spawn.common.current_mount)
            }
            _ => 2,
        };
        let segment = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorSetPos(ActorSetPos {
            position: exit_position.unwrap_or_default(),
            rotation: exit_rotation.unwrap_or_default(),
            warp_type: info.warp_type,
            arg,
            ..Default::default()
        }));
        target_instance.insert_task(
            from_id,
            from_actor_id,
            WARP_DELAY,
            QueuedTaskData::PacketSegment { segment },
        );
    }
}

/// Process zone-related messages.
pub fn handle_zone_messages(
    data: Arc<Mutex<WorldServer>>,
    network: Arc<Mutex<NetworkState>>,
    game_data: Arc<Mutex<GameData>>,
    lua: Arc<Mutex<KawariLua>>,
    database: Arc<Mutex<WorldDatabase>>,
    msg: &ToServer,
) -> bool {
    match msg {
        ToServer::ZoneLoaded(from_id, from_actor_id, player_spawn) => {
            tracing::info!(
                "Client {from_id:?} has now loaded into the zone, sending them existing player data."
            );

            let mut data = data.lock();

            // replace the connection's actor in the table
            let instance = data.find_actor_instance_mut(*from_actor_id).unwrap();
            let actor = instance.find_actor_mut(*from_actor_id).unwrap();
            // The conditions the connection told us of as they zoned in (UpdateConditions), kept: what the tick
            // compares against (InCombat and others) has to be what the client has.
            let conditions = match actor {
                NetworkedActor::Player { conditions, .. } => *conditions,
                _ => Conditions::default(),
            };
            *actor = NetworkedActor::Player {
                spawn: player_spawn.clone(),
                status_effects: StatusEffects::default(),
                teleport_query: TeleportQuery::default(),
                distance_range: DistanceRange::Normal,
                conditions,
                executing_gimmick_jump: false,
                inside_instance_exit: false,
                parameters: BaseParameters::default(),
                dueling_opponent_id: ObjectId::default(),
                remove_cooldowns: false,
                last_combo_action: 0,
                combo_sequence: 0,
                autoattack_target: None,
                autoattack_timing: 0,
                job_gauge: JobGauge::default(),
                homepoint: 0,
            };

            // The bots of their party that came with them (`party_bot::pack_for_travel`) appear beside them, in the
            // party. In through the Duty Finder: the party's empty places are filled with bots (`server/party_bot.rs`),
            // for the roles no one in it plays, unless the party went in as it is (Unrestricted Party, Explorer Mode).
            // Through Duty Support: the members chosen first (party NPCs, `server/party_npc.rs`), announced to the
            // client as retail does, then bots for any role still missing. The client is told its party list.
            let content = instance.content_finder_condition_id;
            let filling = instance.pending_duty_bots.remove(from_actor_id);
            let chosen = instance.pending_duty_support.remove(from_actor_id);
            let settings = instance.content_settings();
            let usable: HashMap<u32, String> = {
                let lua = lua.lock();
                let state = lua.0.app_data_ref::<KawariLuaState>().unwrap();
                state.action_scripts.clone()
            };
            let mut game_data = game_data.lock();
            // In a duty, its one party's places besides the player; none in a solo duty (a quest battle) or an
            // alliance's, so the party's bots wait outside until the player comes back out.
            let room = (content != 0).then(|| {
                game_data
                    .content_party_roles(content)
                    .map(|roles| roles.members.saturating_sub(1) as usize)
                    .unwrap_or(0)
            });
            let mut party_roles = Vec::new();
            if let Some(chosen) = chosen {
                let (_, roles) =
                    party_npc::fill_duty_support(instance, &mut game_data, *from_actor_id, &chosen);
                party_roles = roles;
                party_npc::announce(&network, instance, *from_actor_id);
            }
            let room = room.map(|room| room.saturating_sub(party_roles.len()));
            party_roles.extend(party_bot::arrive(
                &mut data,
                &mut game_data,
                &usable,
                *from_actor_id,
                room,
            ));
            if filling {
                let filled = if crate::server::duty_finder::fills_the_party(settings) {
                    party_bot::fill_duty_party(
                        &mut data,
                        &mut game_data,
                        &usable,
                        *from_actor_id,
                        content,
                        &party_roles,
                    )
                    .len()
                } else {
                    0
                };
                if let Some(instance) = data.find_actor_instance_mut(*from_actor_id) {
                    instance.loot_rule = crate::server::duty_finder::loot_rule(
                        settings,
                        game_data.content_allows_loot_rules(content),
                        filled,
                    );
                    tracing::info!(
                        "Duty Finder: {from_actor_id} went in with {settings:?}: {filled} places filled, loot {:?}",
                        instance.loot_rule
                    );
                }
            }
            if let Some(instance) = data.find_actor_instance_mut(*from_actor_id) {
                party_bot::come_in(instance, &mut game_data, *from_actor_id);
            }
            if let Some(instance) = data.find_actor_instance(*from_actor_id)
                && let Some(members) = party_bot::party_list(instance, *from_actor_id)
            {
                let mut network = network.lock();
                network.send_to(
                    *from_id,
                    FromServer::BotParty(Some(members)),
                    DestinationNetwork::ZoneClients,
                );
            }

            // Epic Echo for an unrestricted party without Level Sync, by the duty's level and the highest member's
            // (bots too); then everyone gets the duty's Echo (`server/duty_finder.rs`.)
            if content != 0
                && let Some(instance) = data.find_actor_instance_mut(*from_actor_id)
            {
                use crate::server::duty_finder;
                if duty_finder::unsynced_unrestricted(settings) {
                    let duty_level = game_data.find_content_synced_level(content).unwrap_or(0);
                    let highest = instance
                        .actors
                        .iter()
                        .filter(|(id, actor)| {
                            matches!(actor, NetworkedActor::Player { .. })
                                || instance.party_bots.contains_key(id)
                        })
                        .map(|(_, actor)| actor.get_common_spawn().level)
                        .max()
                        .unwrap_or(0);
                    instance.epic_echo = duty_finder::epic_echo_percent(duty_level, highest);
                }
                if instance.echo > 0 || instance.epic_echo > 0 {
                    duty_finder::refresh_echo(&network, instance);
                }
            }

            true
        }
        ToServer::Warp(from_actor_id, warp_info, query) => {
            let mut data = data.lock();
            let mut network = network.lock();
            let mut game_data = game_data.lock();
            let lua = lua.lock();

            // first, find the warp and it's destination
            match &warp_info.target {
                WarpTarget::None => {}
                WarpTarget::Aetheryte(id) => {
                    let (destination_instance_id, destination_zone_id) = game_data
                        .get_aetheryte(*id)
                        .expect("Failed to find the aetheryte!");

                    change_zone_warp_to_pop_range(
                        &mut data,
                        &mut network,
                        &mut game_data,
                        &lua,
                        destination_zone_id,
                        destination_instance_id,
                        *from_actor_id,
                        None,
                        warp_info,
                    );
                }
                WarpTarget::HousingWard {
                    territory_type_id,
                    pop_range_id,
                    ward,
                } => {
                    change_zone_warp_to_pop_range(
                        &mut data,
                        &mut network,
                        &mut game_data,
                        &lua,
                        *territory_type_id,
                        *pop_range_id,
                        *from_actor_id,
                        Some(InstanceQuery::Ward { ward: *ward }),
                        warp_info,
                    );
                }
                WarpTarget::TerritoryType {
                    territory_type_id,
                    location,
                } => match location {
                    TerritoryTypeLocation::PositionRotation { position, rotation } => {
                        let (target_instance, needs_init_zone) = begin_change_zone(
                            &mut data,
                            &mut network,
                            &mut game_data,
                            &lua,
                            *territory_type_id,
                            *from_actor_id,
                            *query,
                            warp_info,
                        );
                        do_change_zone(
                            &mut network,
                            target_instance,
                            needs_init_zone,
                            *position,
                            *rotation,
                            *from_actor_id,
                            warp_info,
                        );
                    }
                    TerritoryTypeLocation::PopRange(id) => {
                        change_zone_warp_to_pop_range(
                            &mut data,
                            &mut network,
                            &mut game_data,
                            &lua,
                            *territory_type_id,
                            *id,
                            *from_actor_id,
                            None,
                            warp_info,
                        );
                    }
                },
                // The fork's: a pop range of the zone they're in (Lua's `move_to_pop_range`; `ToServer::MoveToPopRange`
                // until upstream's warps of 2026-12.)
                WarpTarget::PopRangeHere(id) => {
                    let Some(zone_id) = data
                        .find_actor_instance(*from_actor_id)
                        .map(|instance| instance.zone.id)
                    else {
                        return true;
                    };
                    change_zone_warp_to_pop_range(
                        &mut data,
                        &mut network,
                        &mut game_data,
                        &lua,
                        zone_id,
                        *id,
                        *from_actor_id,
                        None,
                        warp_info,
                    );
                }
                WarpTarget::Warp(id) => {
                    let (destination_instance_id, destination_zone_id) =
                        game_data.get_warp(*id).expect("Failed to find the warp!");

                    change_zone_warp_to_pop_range(
                        &mut data,
                        &mut network,
                        &mut game_data,
                        &lua,
                        destination_zone_id,
                        destination_instance_id,
                        *from_actor_id,
                        None,
                        warp_info,
                    );
                }
                WarpTarget::House(house_id) => {
                    // The zone id we need has to be looked up.
                    let zone_id;
                    {
                        let mut database = database.lock();

                        // Select the zone id based on the interior type. Apartments & FC chambers ask their respective functions and houses ask the database.
                        zone_id = if house_id.is_apartment_lobby()
                            && let Some(apt_lobby_zone_id) =
                                internal_apartment_lobby_zone_id(house_id.territory_type_id)
                        {
                            Some(apt_lobby_zone_id)
                        } else if house_id.is_apartment()
                            && let Some(apt_zone_id) =
                                internal_apartment_zone_id(house_id.territory_type_id)
                        {
                            Some(apt_zone_id)
                        } else if house_id.is_fc_chamber()
                            && let Some(chamber_zone_id) =
                                internal_fc_chamber_zone_id(house_id.territory_type_id)
                        {
                            Some(chamber_zone_id)
                        } else if house_id.is_house()
                            && let Some(style) = database.find_estate_style(*house_id)
                        {
                            game_data.get_housing_territory_from_housingrenovation(style)
                        } else {
                            None
                        };
                    }

                    if let Some(zone_id) = zone_id {
                        change_zone_warp_to_house_entrance(
                            &mut data,
                            &mut network,
                            &mut game_data,
                            &lua,
                            zone_id,
                            *from_actor_id,
                            Some(InstanceQuery::House {
                                house_id: *house_id,
                            }),
                            warp_info,
                        );
                    } else {
                        // TODO: How can we better handle this?
                        tracing::warn!("Unable to find zone id for house id: {:?}!?", *house_id);
                    }
                }
                WarpTarget::ExitBox(id) => {
                    // first, find the zone jump in the current zone
                    let mut destination_zone_id;
                    let mut destination_instance_id;
                    let mut ward_query = None;
                    if let Some(current_instance) = data.find_actor_instance(*from_actor_id) {
                        let Some((_, new_exit_box)) = current_instance.zone.find_exit_box(*id)
                        else {
                            tracing::warn!("Couldn't find exit box {id}?!");
                            return true;
                        };
                        destination_zone_id = new_exit_box.territory_type;

                        // Seen when attempting to enter underwater portals in Ruby Sea
                        if new_exit_box.territory_type == 0
                            && new_exit_box.zone_id == 0
                            && new_exit_box.exit_type == physis::layer::ExitType::Invisible
                        {
                            destination_zone_id = current_instance.zone.id;
                        }

                        destination_instance_id = new_exit_box.destination_instance_id;

                        // The fork's. A residential district's zone line: the client names the ward its menu chose
                        // with the jump (ZoneJump's `landset_index`, which comes here as the warp's query; retail,
                        // Bob's Chronofoil capture b7cee495: Mist's line from Lower La Noscea with 1, 15 and 29, the
                        // Goblet's with 12; -1 to leave, and at every other zone line.)
                        if let Some(InstanceQuery::Ward { ward }) = query {
                            if internal_housing_row(destination_zone_id).is_some() {
                                // In from outside: the line's own landing, in that ward.
                                ward_query = Some(InstanceQuery::Ward { ward: *ward });
                            } else if internal_housing_row(current_instance.zone.id).is_some()
                                && let Some(landing) = current_instance.zone.nearest_pop_range(*id)
                            {
                                // From ward to ward at the line that leads out: the same district, where that
                                // line's arrivals land (retail landed on the pop range it came in by: 4323020 in
                                // Mist, 4389297 in the Goblet), which is the pop range nearest the line.
                                destination_zone_id = current_instance.zone.id;
                                destination_instance_id = landing;
                                ward_query = Some(InstanceQuery::Ward { ward: *ward });
                            }
                        }
                    } else {
                        tracing::warn!("Couldn't find the instance for actor {from_actor_id}?!");
                        return true;
                    }

                    change_zone_warp_to_pop_range(
                        &mut data,
                        &mut network,
                        &mut game_data,
                        &lua,
                        destination_zone_id,
                        destination_instance_id,
                        *from_actor_id,
                        ward_query,
                        warp_info,
                    );
                }
            }

            true
        }
        ToServer::ZoneIn(from_id, from_actor_id, by_teleport) => {
            tracing::info!("Player {from_id:?} has finally zoned in, informing other players...");

            let mut data = data.lock();
            let mut is_raise = false;
            let mut is_teleport = *by_teleport;
            // In: whoever waited for them goes on (`Instance::arriving`.)
            if let Some(instance) = data.find_actor_instance_mut(*from_actor_id) {
                instance.arriving.remove(from_actor_id);
            }
            if let Some(instance) = data.find_actor_instance_mut(*from_actor_id)
                && let Some(actor) = instance.find_actor_mut(*from_actor_id)
            {
                // HACK: maybe there's states where you're dead, zone in and yet not raised?
                is_raise = actor.get_common_spawn().mode == CharacterMode::Dead;

                if let NetworkedActor::Player { teleport_query, .. } = actor {
                    is_teleport |= teleport_query.aetheryte_id != 0;
                }
            }

            // Inform all clients to play the zone in animation
            let mut network = network.lock();
            let mut to_remove = Vec::new();
            for (id, (handle, _)) in &mut network.clients {
                let id = *id;

                let category = ActorControlCategory::ZoneIn {
                    warp_finish_anim: 1,
                    raise_anim: if is_raise { 1 } else { 0 },
                    unk1: if is_teleport { 110 } else { 0 },
                };

                if id == *from_id {
                    let msg = FromServer::ActorControlSelf(category);

                    if handle.send(msg).is_err() {
                        to_remove.push(id);
                    }
                } else {
                    let msg = FromServer::ActorControl(*from_actor_id, category);

                    if handle.send(msg).is_err() {
                        to_remove.push(id);
                    }
                }
            }
            network.to_remove.append(&mut to_remove);

            // Then update the PlayerSpawn so respawning this player doesn't appear invisible again
            if let Some(instance) = data.find_actor_instance_mut(*from_actor_id)
                && let Some(actor) = instance.find_actor_mut(*from_actor_id)
            {
                actor
                    .get_common_spawn_mut()
                    .display_flags
                    .remove(DisplayFlag::INVISIBLE);

                // Send them the current list of FATEs
                if let Some(director) = &instance.directors.first()
                    && director.id.handler_type() == HandlerType::Fate
                {
                    for fate in &instance.fates {
                        inform_fate_spawn(&mut network, *from_actor_id, fate);
                    }
                }
            }

            if let Some(instance) = data.find_actor_instance_mut(*from_actor_id)
                && is_raise
            {
                set_character_mode(
                    instance,
                    &mut network,
                    *from_actor_id,
                    CharacterMode::Normal,
                    0,
                    true,
                );
            }

            true
        }
        ToServer::NewLocationDiscovered(from_id, layout_id, _pos, zone_id) => {
            let data = data.lock();
            let mut network = network.lock();

            for instance in &data.instances {
                if instance.zone.id == *zone_id {
                    for range in &instance.zone.map_ranges {
                        if range.instance_id == *layout_id
                            && let Some(discovery_id) = range.discovery_id
                        {
                            // TODO: Check if the player is actually in this range?
                            // Most maps are revealed part by part as the player runs into them; A Realm Reborn's
                            // field zones all at once, with the part retail sends for that (see WHOLE_MAP_DISCOVERY.)
                            let mut game_data = game_data.lock();
                            let Some(map_id) = game_data.get_territory_info_map_data(*zone_id)
                            else {
                                tracing::error!(
                                    "Unable to get Map column data from TerritoryInfo sheet for zone id {zone_id}"
                                );
                                return true;
                            };

                            let part = if game_data.reveals_whole_map(*zone_id) {
                                crate::common::WHOLE_MAP_DISCOVERY
                            } else {
                                discovery_id.into()
                            };
                            let msg = FromServer::LocationDiscovered(map_id.into(), part);
                            network.send_to(*from_id, msg, DestinationNetwork::ZoneClients);
                            return true;
                        }
                    }

                    // If we somehow didn't get any discoverable ranges, exit early. Is that even possible?
                    break;
                }
            }

            true
        }
        ToServer::PlaceFurniture(
            from_actor_id,
            container,
            slot,
            item_id,
            stain,
            position,
            indoors,
            rotation,
            plot_index,
        ) => {
            let mut network = network.lock();
            let data = data.lock();

            let Some(instance) = data.find_actor_instance(*from_actor_id) else {
                return true;
            };

            let msg = FromServer::FurniturePlaced(
                *container,
                *slot,
                *item_id,
                *stain,
                *position,
                *indoors,
                *rotation,
                *plot_index,
            );

            // We *do* want to include the sender here
            network.send_in_range_inclusive_instance(
                *from_actor_id,
                instance,
                msg,
                DestinationNetwork::ZoneClients,
            );

            true
        }
        ToServer::TranslateFurniture(
            from_actor_id,
            plot_info,
            slot,
            position,
            rotation,
            indoors,
        ) => {
            let mut network = network.lock();
            let data = data.lock();

            let Some(instance) = data.find_actor_instance(*from_actor_id) else {
                return true;
            };

            let msg =
                FromServer::FurnitureTranslated(*plot_info, *slot, *position, *rotation, *indoors);

            // We *don't* want to include the sender here
            network.send_in_range_instance(
                *from_actor_id,
                instance,
                msg,
                DestinationNetwork::ZoneClients,
            );

            true
        }
        ToServer::UpdateHouseExterior(from_actor_id, update_house) => {
            let mut network = network.lock();
            let data = data.lock();

            let Some(instance) = data.find_actor_instance(*from_actor_id) else {
                return true;
            };

            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::UpdateHouse(*update_house));

            network.send_in_range_inclusive_instance(
                *from_actor_id,
                instance,
                FromServer::PacketSegment(ipc, *from_actor_id),
                DestinationNetwork::ZoneClients,
            );

            true
        }
        ToServer::ChangeWeather(from_actor_id, weather_id) => {
            let mut network = network.lock();
            let mut data = data.lock();

            let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
                return true;
            };

            instance.weather_id = *weather_id;

            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::WeatherId(WeatherChange {
                weather_id: *weather_id,
                fade_length: 1.0,
                ..Default::default()
            }));
            network.send_to_instance(
                ObjectId::default(),
                instance,
                FromServer::PacketSegment(ipc, ObjectId::default()),
                DestinationNetwork::ZoneClients,
            );

            true
        }
        ToServer::IsOkToVacateApartment(from_id, instance_query) => {
            if !matches!(instance_query, InstanceQuery::House { .. }) {
                return true;
            }

            let mut network = network.lock();
            let data = data.lock();

            let mut okay_to_vacate = true;

            for instance in &data.instances {
                if instance.query == *instance_query {
                    okay_to_vacate = false;
                    break;
                }
            }

            let msg = FromServer::VacateApartmentReply(okay_to_vacate);
            network.send_to(*from_id, msg, DestinationNetwork::ZoneClients);

            true
        }
        ToServer::ApartmentBuildingUpdated(
            from_actor_id,
            instance_query,
            zone_id,
            building_is_full,
            is_subdivision,
        ) => {
            if !matches!(instance_query, InstanceQuery::Ward { .. }) {
                return true;
            }

            let mut network = network.lock();
            let data = data.lock();

            for instance in &data.instances {
                if (instance.zone.id == *zone_id) && (instance.query == *instance_query) {
                    let msg =
                        FromServer::ActorControlSelf(ActorControlCategory::UpdateWardMapIcon {
                            plot_index: if *is_subdivision { 129 } else { 128 }, // Apartment buildings always use these plot numbers.
                            plot_state: if *building_is_full {
                                PlotState::UnownedLandOrApartmentsFull
                            } else {
                                PlotState::NoneOrApartmentsOpen
                            },
                            estate_type: EstateType::ApartmentBuilding,
                        });
                    network.send_to_instance(
                        *from_actor_id,
                        instance,
                        msg,
                        DestinationNetwork::ZoneClients,
                    );
                    break;
                }
            }

            true
        }
        _ => false,
    }
}

/// Those of `spots` within `radius` yalms of `position` on the ground, the nearest first (`Zone::event_npcs_near`.)
fn spots_near(spots: &[(u32, Vec3A, bool)], position: Vec3A, radius: f32) -> Vec<(u32, bool)> {
    let mut near: Vec<(u32, bool, f32)> = spots
        .iter()
        .map(|(id, at, is_object)| {
            let offset = *at - position;
            (*id, *is_object, offset.x.hypot(offset.z))
        })
        .filter(|(_, _, distance)| *distance <= radius)
        .collect();
    near.sort_by(|a, b| a.2.total_cmp(&b.2));
    near.into_iter()
        .map(|(id, is_object, _)| (id, is_object))
        .collect()
}

/// Whether an event range's layer is one a territory's FATEs come from: any layer when the territory's layer set
/// isn't known (0), else one of that set (`has_layer_set`).
pub fn fate_layer(layer_set: i32, has_layer_set: impl Fn(u32) -> bool) -> bool {
    layer_set == 0 || has_layer_set(layer_set as u32)
}

/// The file a territory's navmesh and collision are kept in, from the one its layer set names (`path`): its own
/// (`l1f1.t309.nvm`) when the level's other layer sets name the same file (`shared`), since each is built from its
/// territory's own layers (FrameEnder fork, 2026-11-14).
///
/// One file a level, built from every layer of it, had the walls of each territory's own set pieces in all of them:
/// in Every Little Thing She Does Is Magitek (territory 309, Mor Dhona's level) an enemy's way to the reaper it was
/// sent after went round by the south and stopped at a wall, and the boss was held up twice following the player
/// across open ground (Bob's marks of 2026-11-14), where retail's ran 35 yalms straight (three runs.)
pub fn territory_navmesh_path(path: &str, territory: u16, shared: bool) -> String {
    if !shared {
        return path.to_string();
    }
    match path.rsplit_once('.') {
        Some((stem, extension)) => format!("{stem}.t{territory}.{extension}"),
        None => format!("{path}.t{territory}"),
    }
}

#[cfg(test)]
mod navmesh_path_tests {
    use super::territory_navmesh_path;

    /// Mor Dhona's FATE layers are of territory 156's layer set (73541) only.
    #[test]
    fn a_fate_is_its_territory_s() {
        let of_mor_dhona = |set: u32| set == 73541;
        assert!(super::fate_layer(73541, of_mor_dhona));
        // Castrum Centri as Escape from Castrum Centri has it: another layer set of the same level.
        assert!(!super::fate_layer(92260, of_mor_dhona));
        // A territory whose layer set isn't known keeps what it had.
        assert!(super::fate_layer(0, of_mor_dhona));
    }

    #[test]
    fn a_territory_sharing_a_level_has_its_own_file() {
        let shared = "bg/ffxiv/lak_l1/fld/l1f1/navimesh/l1f1.nvm";
        assert_eq!(
            territory_navmesh_path(shared, 309, true),
            "bg/ffxiv/lak_l1/fld/l1f1/navimesh/l1f1.t309.nvm"
        );
        assert_eq!(
            territory_navmesh_path(shared, 156, true),
            "bg/ffxiv/lak_l1/fld/l1f1/navimesh/l1f1.t156.nvm"
        );
        // The only territory of its level keeps the file it has.
        assert_eq!(territory_navmesh_path(shared, 156, false), shared);
    }
}

/// Logs a zone's layer filters (its LVB's layer sets) and which of its layers each one shows, with their event NPCs,
/// once per zone, when it has more than one: where the story changes a place (the Waking Sands), retail's server picks
/// the filter by quest progress (`layer_filters`), and this is what tells which key goes with which part of the story.
fn log_layer_filters(
    territory: u16,
    layer_sets: &[physis::scn::ScnLayerSet],
    layer_groups: &[Lgb],
) {
    static LOGGED: std::sync::Mutex<Option<HashSet<u16>>> = std::sync::Mutex::new(None);
    if layer_sets.len() < 2 {
        return;
    }
    if let Ok(mut logged) = LOGGED.lock()
        && !logged.get_or_insert_with(HashSet::new).insert(territory)
    {
        return;
    }
    let sets: Vec<String> = layer_sets
        .iter()
        .map(|set| {
            format!(
                "{} (territory {}, duty {})",
                set.id, set.territory_type_id, set.content_finder_condition_id
            )
        })
        .collect();
    tracing::info!(
        "Zone {territory}'s layer filters: {}; the key sent is `layer_filters`'",
        sets.join(", ")
    );
    for lgb in layer_groups {
        for chunk in &lgb.chunks {
            for layer in &chunk.layers {
                let filter = &layer.header.layer_set_referenced_list;
                if matches!(
                    filter.referenced_type,
                    physis::layer::LayerSetReferencedType::All
                ) {
                    continue;
                }
                let npcs: Vec<u32> = layer
                    .objects
                    .iter()
                    .filter_map(|object| match &object.data {
                        LayerEntryData::EventNPC(npc) => Some(npc.parent_data.parent_data.base_id),
                        _ => None,
                    })
                    .collect();
                tracing::info!(
                    "  layer {} ({}): {:?} {:?}, {} objects, event NPCs {:?}",
                    layer.header.layer_id,
                    layer.header.name.value,
                    filter.referenced_type,
                    filter.layer_set_ids,
                    layer.objects.len(),
                    npcs
                );
            }
        }
    }
}

/// A drop-in's recorded looks over what the sheets gave (`DropInAppearance`): each part only when it's the right size.
fn apply_appearance(spawn: &mut SpawnNpc, appearance: &kawari::common::DropInAppearance) {
    use binrw::BinRead;
    fn read<T: for<'a> BinRead<Args<'a> = ()>>(bytes: &[u8], size: usize) -> Option<T> {
        (bytes.len() == size)
            .then(|| T::read_le(&mut std::io::Cursor::new(bytes)).ok())
            .flatten()
    }
    spawn.common.classjob_id = appearance.class_job;
    if let Some(weapon) = read(&appearance.main_weapon, 8) {
        spawn.common.main_weapon_model = weapon;
    }
    if let Some(weapon) = read(&appearance.sec_weapon, 8) {
        spawn.common.sec_weapon_model = weapon;
    }
    if let Some(models) = read(&appearance.models, 40) {
        spawn.common.models = models;
    }
    if let Some(look) = read(&appearance.look, 26) {
        spawn.common.look = look;
    }
}

#[cfg(test)]
mod appearance_tests {
    use super::*;

    /// Trial by Wind's conjurer as retail spawned him (Bob's Chronofoil capture b23b91ef, the drop-in's numbers.)
    #[test]
    fn retail_appearance() {
        let appearance = kawari::common::DropInAppearance {
            class_job: 6,
            main_weapon: vec![189, 2, 1, 0, 6, 0, 0, 0],
            sec_weapon: vec![0; 8],
            models: [
                7, 0, 129, 0, 7, 0, 36, 0, 7, 0, 117, 0, 7, 0, 82, 0, 10, 0, 148, 0,
            ]
            .into_iter()
            .chain([0; 20])
            .collect(),
            look: vec![
                1, 1, 1, 50, 1, 3, 9, 1, 17, 59, 13, 0, 0, 0, 2, 59, 1, 3, 2, 0, 0, 75, 0, 25, 0, 0,
            ],
        };
        let mut spawn = SpawnNpc::default();
        apply_appearance(&mut spawn, &appearance);
        assert_eq!(spawn.common.classjob_id, 6);
        assert_eq!(spawn.common.main_weapon_model.id, 701);
        assert_eq!(spawn.common.models[0].id, 7);
        assert_eq!(spawn.common.models[0].variant, 129);
        assert_eq!(spawn.common.look.face, 3);
        assert_eq!(spawn.common.look.hair, 9);

        // A part of the wrong size is left as it was.
        let mut spawn = SpawnNpc::default();
        let short = kawari::common::DropInAppearance {
            look: vec![1, 2, 3],
            ..appearance
        };
        apply_appearance(&mut spawn, &short);
        assert_eq!(spawn.common.look.face, SpawnNpc::default().common.look.face);
    }
}

#[cfg(test)]
mod event_object_near_tests {
    use super::*;

    /// The way out of the Starlight Stalls is on a layer that names no layer set (Bob's mark of 2026-12-29); one that names
    /// another territory's is still that one's.
    #[test]
    fn a_festival_s_layer_is_of_no_layer_set() {
        use physis::layer::{LayerHeader, LayerSetReferencedType};
        const OLD_GRIDANIA: u32 = 67906;
        let layer = |referenced_type, layer_set_ids: &[u32]| {
            let mut header = LayerHeader::default();
            header.layer_set_referenced_list.referenced_type = referenced_type;
            header.layer_set_referenced_list.layer_set_ids = layer_set_ids.to_vec();
            header
        };
        let festival = layer(LayerSetReferencedType::Include, &[]);
        assert!(!festival.has_layer_set(OLD_GRIDANIA) && of_no_layer_set(&festival));
        let elsewhere = layer(LayerSetReferencedType::Include, &[83071]);
        assert!(!elsewhere.has_layer_set(OLD_GRIDANIA) && !of_no_layer_set(&elsewhere));
        let own = layer(LayerSetReferencedType::Include, &[OLD_GRIDANIA]);
        assert!(own.has_layer_set(OLD_GRIDANIA) && !of_no_layer_set(&own));
    }

    /// Whom Sleigh Bells Ring's bell reached beside the first child on retail (Bob's Chronofoil capture 0b3334f2, by the
    /// layout's spots): the boy, the girl and the object behind them, the nearest first, and no one farther than its 8 yalms.
    #[test]
    fn the_bell_reaches_those_around() {
        let spots = [
            (12415601, Vec3A::new(-47.78, 0.0, -18.10), true),
            (4880288, Vec3A::new(-47.29, 0.0, -4.00), true),
            (12415573, Vec3A::new(-48.42, 0.0, -15.18), false),
            (12415576, Vec3A::new(-47.07, 0.0, -14.39), false),
        ];
        assert_eq!(
            spots_near(&spots, Vec3A::new(-48.9, 0.0, -13.9), 8.5),
            [(12415573, false), (12415576, false), (12415601, true)]
        );
    }

    /// Bob's bell of 2026-12-29 (21:08:51), 1.6 yalms from the second child: it went to an NPC of the zone's own 8 yalms off, as
    /// the children, on a festival's layer, weren't among those to look for ("doesn't seem to work".) From the layout's layers
    /// on, by where he stood.
    #[test]
    fn the_bell_reaches_a_festival_s_children() {
        use physis::layer::{Layer, LayerHeader, LayerSetReferencedType};
        const CENTRAL_SHROUD: i32 = 1;
        let layer = |sets: &[u32], id, at: [f32; 3]| {
            let mut header = LayerHeader::default();
            header.layer_set_referenced_list.referenced_type = LayerSetReferencedType::Include;
            header.layer_set_referenced_list.layer_set_ids = sets.to_vec();
            let mut object = InstanceObject {
                instance_id: id,
                data: LayerEntryData::EventNPC(Default::default()),
                ..Default::default()
            };
            object.transform.translation = at;
            Layer {
                header,
                objects: vec![object],
            }
        };
        let layers = [
            layer(&[1], 9925203, [69.0, -6.0, 67.5]),
            layer(&[], 12415577, [70.914, -6.0, 57.19]),
            // One of another territory of the level's.
            layer(&[2], 5, [70.9, -6.0, 58.0]),
        ];
        let zone = Zone {
            event_npc_spots: layers
                .iter()
                .flat_map(|layer| event_npc_spots_of(layer, CENTRAL_SHROUD))
                .collect(),
            ..Default::default()
        };
        assert_eq!(
            zone.event_npcs_near(Vec3A::new(70.924, -6.0, 58.79), 9.0),
            [(12415577, false), (9925203, false)]
        );
    }

    /// Rock of Rancor's throws: the destination where retail's landed, a gathering point closer still (never a target),
    /// and a throw too far off.
    #[test]
    fn nearest_event_object_within_reach() {
        let mut zone = Zone::default();
        let object = |kind, layout_id, x, z| SpawnObject {
            kind,
            layout_id,
            position: Position(Vec3A::new(x, -66.3, z)),
            ..Default::default()
        };
        zone.cached_objects.insert(
            2001983,
            object(ObjectKind::EventObj, 4273290, -222.8, 396.7),
        );
        zone.cached_objects.insert(
            2001984,
            object(ObjectKind::EventObj, 4273291, -212.0, 380.0),
        );
        zone.cached_objects
            .insert(30001, object(ObjectKind::GatheringPoint, 9, -223.0, 396.8));

        let landed = |x, z| {
            zone.event_object_near(Vec3A::new(x, -66.35, z), 2.0)
                .map(|object| object.layout_id)
        };
        assert_eq!(landed(-222.89, 396.55), Some(4273290));
        assert_eq!(landed(-225.17, 394.39), None);
    }
}
