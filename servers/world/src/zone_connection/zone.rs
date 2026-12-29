//! All things zone related, such as changing the weather or warping.

use crate::{
    InstanceQuery, TeleportReason, TerritoryTypeLocation, ToServer, ZoneConnection,
    common::{WarpInfo, WarpTarget},
    inventory::BuyBackList,
    lua::LuaZone,
    zone_connection::{OldLocation, TeleportQuery},
};
use kawari::{
    common::{
        CharacterMode, EstateType, FestivalId, HandlerId, HandlerType, HouseId, HouseUnit,
        HousingFlag, PlotState, Position, TerritoryIntendedUse, WarpType, timestamp_secs,
    },
    constants::{
        DISCOVERY_MAPS_WITH_UP_TO_16_REGIONS_BITMASK_SIZE, MAP_DISCOVERY_BITMASK_SIZE,
        OBFUSCATION_ENABLED_MODE,
    },
    ipc::zone::{
        ActorControlCategory, Condition, DutyFinderSetting, Furniture, FurnitureList, House,
        HouseList, ServerZoneIpcData, ServerZoneIpcSegment, UpdateMapMarkersForWardDivision,
        WardDivisionInfo, WardMapInfo, WardMapInfoFlags, ZoneInit, ZoneInitFlags,
    },
    packet::{ConnectionState, PacketSegment, ScramblerKeyGenerator, SegmentData, SegmentType},
};
use physis::layer::WardDivision;

/// The conditions a player has throughout Keybound Brawler (bits 3 and 66 of retail's Condition.)
const KEYBOUND_CONDITIONS: [Condition; 2] =
    [Condition::SufferingStatusAffliction, Condition::Unknown96];

impl ZoneConnection {
    /// The fork's: a change of zone to a given TerritoryType and position/rotation by its warp type (upstream's
    /// `change_zone` until its warps of 2026-12; a `ToServer::Warp` to a territory now.)
    pub async fn change_zone(
        &mut self,
        new_zone_id: u16,
        new_position: Option<Position>,
        new_rotation: Option<f32>,
        warp_type: WarpType,
        loading_screen_vfx_id: u16,
    ) {
        self.handle
            .send(ToServer::Warp(
                self.player_data.character.actor_id,
                WarpInfo {
                    target: WarpTarget::TerritoryType {
                        territory_type_id: new_zone_id,
                        location: TerritoryTypeLocation::PositionRotation {
                            position: new_position,
                            rotation: new_rotation,
                        },
                    },
                    warp_type,
                    loading_screen_vfx_id,
                    ..Default::default()
                },
                None,
            ))
            .await;
    }

    /// Completes the zone change.
    pub async fn handle_zone_change(
        &mut self,
        exit_position: Position,
        exit_rotation: f32,
        lua_zone: &LuaZone,
        handler_id: Option<HandlerId>,
    ) {
        // The fork's code below goes by these, as it did when they came with the message.
        let new_zone_id = lua_zone.zone_id;
        let weather_id = lua_zone.weather_id;
        // The instance's duty: instanced content's, and a quest battle's own (`Instance::lua_zone`.)
        let content_finder_condition_id = lua_zone.content_finder_condition_id;

        // Reset data
        self.spawned_in = false;
        self.fate_motivation_npcs.clear();
        // Out of a duty or quest battle (its director's zone) into another zone.
        let left_content = left_content(self.content_handler_id, handler_id);
        self.content_handler_id = handler_id;
        self.player_data.buyback_list = BuyBackList::default();
        self.synced_level = None;
        self.cached_eobj_base_ids.clear();
        self.cached_eobj_args2.clear();
        // Out of a Duty Finder duty into the world (the ZoneInit's flags below.)
        let left_duty = self.content_finder_condition_id != 0 && content_finder_condition_id == 0;
        self.content_finder_condition_id = content_finder_condition_id;
        if content_finder_condition_id == 0 {
            self.entered_with = None;
            self.entered_roulette = None;
        }

        // In a duty they haven't cleared, they're one of its newcomers (the first-timer bonus is everyone's then.)
        if let Some(handler) = handler_id
            && handler.handler_type() == HandlerType::InstanceContent
            && !self.has_cleared_content(handler.event_id() as u16)
        {
            self.handle
                .send(ToServer::DutyNewcomer(self.player_data.character.actor_id))
                .await;
        }

        // Quest battles are instanced content too, but don't come from the Duty Finder.
        let bound_by_duty = content_finder_condition_id != 0
            || handler_id.is_some_and(|x| x.handler_type() == HandlerType::QuestBattle);

        // Riding into a zone without mounts gets them off: retail's spawn there had no mount and the Condition after
        // the load none (Bob's Chronofoil captures: into Ul'dah, the Waking Sands, the Twins' Gridania; elsewhere it
        // re-sent the mount.) Kawari kept the mount in the spawn, and they rode through Ul'dah (Bob's bundle
        // 20261029-162434.)
        // A duty's mount stays in it too: out of the Praetorium on its magitek armour (Mount 17), Bob rode it in
        // Northern Thanalan (his mark of 2026-11-25: "when exiting a duty you shouldn't still be mounted").
        if self.player_data.volatile.current_mount != 0
            && (left_content || !self.game_data.lock().zone_allows_mounts(new_zone_id))
        {
            tracing::info!(
                "{} rode into zone {new_zone_id} (out of a duty: {left_content}), which they can't ride into: \
                 dismounted",
                self.player_data.character.name
            );
            self.player_data.volatile.current_mount = 0;
            if self.player_data.volatile.mode == CharacterMode::Mounted {
                self.player_data.volatile.mode = CharacterMode::Normal;
                self.player_data.volatile.mode_arg = 0;
            }
        }

        // Store old location if needed
        if !lua_zone.query.can_log_out_of() {
            self.old_location = Some(OldLocation {
                zone_id: self.player_data.volatile.zone_id as u16,
                query: self.player_data.volatile.query,
                position: self.player_data.volatile.position,
                rotation: self.player_data.volatile.rotation as f32,
            });
        }

        // Commit back our zone id and other volatile info on zone change.
        {
            self.player_data.volatile.zone_id = lua_zone.zone_id as i32;
            self.player_data.volatile.query = lua_zone.query;
            self.player_data.volatile.position = exit_position;
            self.player_data.volatile.rotation = exit_rotation as f64;

            let mut db = self.database.lock();
            db.commit_volatile(&self.player_data);
        }

        let seed1 = fastrand::u8(..);
        let seed2 = fastrand::u8(..);
        let seed3 = fastrand::u32(..);

        // Generate obsfucation-related keys if needed.
        if self.config.enable_packet_obsfucation {
            // What's queued was sent under the keys the client has now.
            self.flush_segments().await;
            let generator = ScramblerKeyGenerator::new();

            let ConnectionState::Zone { scrambler_keys, .. } = &mut self.state else {
                panic!("Unexpected connection type!");
            };
            *scrambler_keys = Some(generator.generate(seed1, seed2, seed3));

            tracing::info!(
                "You enabled packet obsfucation in your World config, if things break please report it!",
            );
        }

        // they send the initialize packet again for some reason
        self.send_segment(PacketSegment {
            segment_type: SegmentType::Initialize,
            data: SegmentData::Initialize {
                actor_id: self.player_data.character.actor_id,
                timestamp: timestamp_secs(),
            },
            ..Default::default()
        })
        .await;

        // Send obsfucation init
        let ipc = if self.config.enable_packet_obsfucation {
            ServerZoneIpcSegment::new(ServerZoneIpcData::InitializeObfuscation {
                unk_before: [0; 6],
                obsfucation_mode: OBFUSCATION_ENABLED_MODE,
                seed1: !seed1,
                seed2: !seed2,
                seed3: !seed3,
            })
        } else {
            ServerZoneIpcSegment::new(ServerZoneIpcData::InitializeObfuscation {
                unk_before: [0; 6],
                obsfucation_mode: 0,
                seed1: 0,
                seed2: 0,
                seed3: 0,
            })
        };
        self.send_ipc_self(ipc).await;

        self.send_ipc_self(ServerZoneIpcSegment::new(ServerZoneIpcData::InitResponse {
            actor_id: self.player_data.character.actor_id,
        }))
        .await;

        // Send owned housing list (unsure where this fits in before ZoneInit?!)
        {
            let owned_housing;
            {
                let mut db = self.database.lock();
                owned_housing =
                    db.find_owned_housing(self.player_data.character.content_id as u64, false);
            }

            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::OwnedHousing(owned_housing));
            self.send_ipc_self(ipc).await;
        }

        // Send the list of available items if we're in an inn, since its only accessible via their beds.
        if lua_zone.intended_use == TerritoryIntendedUse::Inn {
            let display_ids;
            {
                let mut game_data = self.game_data.lock();
                display_ids = game_data.get_latest_fittingshop_display_ids();
            }

            let ipc =
                ServerZoneIpcSegment::new(ServerZoneIpcData::UpdateFittingShop { display_ids });
            self.send_ipc_self(ipc).await;
        }

        // The configured festivals and the events that are on now (`server/game_events.rs`.)
        let (festival_ids, festival_phases) =
            crate::server::game_events::festivals(self.config.active_festivals);
        let mut game_festival_ids = festival_ids.map(FestivalId);
        let mut game_festival_phases = festival_phases;

        // Keybound Brawler's duty has the event's festival for the windows only: retail's ZoneInit there had no game
        // festival (223 of 223), where the Gold Saucer's has 257. With it the client asked for the Gold Saucer's
        // things in the duty (client trigger 1011 `[3818]` and `[3811]`, in none of retail's runs.)
        // And so every duty: retail's ZoneInit into Guardian of Eorzea's quest battle (territory 379, twice) and The
        // Striking Tree (Hard) had no game festival either, with 257, 256 and 120 in the fields before and after and
        // the three still among the UI's (Bob's Chronofoil captures 77411363, 440a1109 and a36714ff.) Kawari sent
        // 257 into territory 379, a whole Mor Dhona, where Bob's client slowed to a stall and ran out of memory four
        // times (2026-12-22).
        if duty_has_no_game_festival(content_finder_condition_id) {
            game_festival_ids = Default::default();
            game_festival_phases = Default::default();
        }

        // Set up ocean fishing
        if let InstanceQuery::InstancedContent {
            content_finder_condition_id,
            ..
        } = lua_zone.query
        {
            let mut game_data = self.game_data.lock();
            if let Some(spots) =
                game_data.lookup_ikd_route_spots_via_content(content_finder_condition_id as u32)
            {
                // Special festivals used for ocean fishing.
                game_festival_ids = [
                    FestivalId(101),
                    FestivalId(102),
                    FestivalId::default(),
                    FestivalId::default(),
                    FestivalId::default(),
                    FestivalId::default(),
                    FestivalId::default(),
                    FestivalId::default(),
                ];

                game_festival_phases = [
                    spots[0] as u16 + 1, // IKDSpot + 1
                    23,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                ];
            }
        }

        // Init Zone
        {
            let mut flags = if self.initial_login {
                ZoneInitFlags::INITIAL_LOGIN
            } else if bound_by_duty {
                ZoneInitFlags::INSTANCED_CONTENT | ZoneInitFlags::UNK5
            } else if left_duty {
                // Retail's first ZoneInit after a duty resets the client's Duty Finder (the Gold Saucer's after
                // Keybound Brawler: flags 4 in 223 of 223, and 0 in the 21 arrivals there that followed no duty.
                // Other duties' weren't counted.)
                ZoneInitFlags::RESET_CONTENTS_FINDER_QUEUE
            } else {
                ZoneInitFlags::default()
            };

            if bound_by_duty {
                self.offered_teleport = None; // Discard any previously offered teleports once we're in a duty.

                let mut game_data = self.game_data.lock();
                if game_data.is_duty_recorder_allowed(content_finder_condition_id) {
                    flags |= ZoneInitFlags::ENABLE_RECORD_READY_CHECK;
                }
            } else {
                // Flying, where the zone has an AetherCurrentCompFlgSet and the player has completed it (A Realm
                // Reborn's 19 for its field zones), as retail's ZoneInit sets it: 641 of them across Bob's Chronofoil
                // captures, his flying character's (sets 1-19) and his story characters' (none), not one otherwise.
                // Upstream set it everywhere outside duties, and new characters flew in Southern Thanalan (Bob's
                // bundle 20261031-203841).
                let flying_set = self.game_data.lock().flying_set(new_zone_id);
                if flying_set.is_some_and(|set| {
                    self.player_data
                        .aether_current
                        .comp_flg_set
                        .contains(set - 1)
                }) {
                    flags |= ZoneInitFlags::ENABLE_FLYING;
                }
            }

            if self.initial_login {
                // The key below is picked from the completed quests: put them right first (`quest.rs`.)
                self.bring_completed_quests_up_to_date();
            }
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ZoneInit(ZoneInit {
                territory_type: new_zone_id,
                // Which of the zone's layer filters to show, by the story (`layer_filters`.)
                transition_territory_filter_key: self.layer_filter_key(new_zone_id),
                weather_id: weather_id as u8,
                flags,
                // (The instance's: a quest battle's own duty too, `Instance::lua_zone`.)
                content_finder_condition_id,
                game_festival_ids,
                game_festival_phases,
                ui_festival_ids: festival_ids.map(FestivalId),
                ui_festival_phases: festival_phases,
                unk1: 8.59375,
                // Where the player comes in: retail fills it in every ZoneInit, out in the world and in duties (Bob's
                // Chronofoil capture b23b91ef: Trial by Wind's start spot, the East Shroud's arrivals); Kawari sent
                // the origin.
                position: exit_position,
                ..Default::default()
            }));
            self.send_ipc_self(ipc).await;
        }

        let level;
        {
            let mut game_data = self.game_data.lock();

            level = self
                .player_data
                .inventory
                .equipped
                .calculate_item_level(&mut game_data) as u32;
        }

        self.actor_control_self(ActorControlCategory::SetItemLevel { level })
            .await;

        if !bound_by_duty {
            self.send_ipc_self(ServerZoneIpcSegment::new(ServerZoneIpcData::DailyQuests {
                unk1: [0; 56],
            }))
            .await;

            self.send_ipc_self(ServerZoneIpcSegment::new(
                ServerZoneIpcData::DailyQuestRepeatFlags { unk1: [0; 8] },
            ))
            .await;
        }

        if self.initial_login {
            self.send_quest_information().await;
            self.send_crafting_gathering_information().await;
            self.send_player_currencies().await;
            self.send_hunting_logs().await;
        }

        // The GATE on in the Gold Saucer, if any: its director, before the lotteries' (`zone_connection/gate.rs`.)
        self.send_gate_director().await;
        // A new Air Force One takes its score again.
        self.ride_shooting_scored = false;

        // The Gold Saucer's lotteries, as retail told them at every zone change: when the Jumbo Cactpot's weeks begin
        // (912) and what's been played (914; Bob's Chronofoil captures, `gold_saucer.rs`.)
        self.actor_control_self(ActorControlCategory::SetWeeklyLotOffsetTime {
            offset_time: crate::gold_saucer::WEEKLY_LOT_OFFSET_TIME as u32,
        })
        .await;
        self.send_gold_saucer_flags().await;

        // The furnishings of the player's own house here, if this is it (none otherwise.)
        self.load_house_furnishings(lua_zone);

        if lua_zone.intended_use == TerritoryIntendedUse::HousingOutdoor
            && let InstanceQuery::Ward { ward } = lua_zone.query
        {
            let ward_division = lua_zone.get_ward_division(exit_position);
            self.populate_ward(lua_zone.zone_id, ward, ward_division)
                .await;
        }

        if lua_zone.intended_use == TerritoryIntendedUse::HousingIndoor
            && let InstanceQuery::House { house_id } = lua_zone.query
        {
            let interior_details;
            let interior_furniture;
            let estate_type;
            {
                let mut db = self.database.lock();
                let mut game_data = self.game_data.lock();
                interior_details = db.find_house_interior_details(house_id);
                interior_furniture = db.find_house_furniture(&mut game_data, house_id, true);
                estate_type = db.find_estate_type(house_id);
            }

            self.send_ipc_self(ServerZoneIpcSegment::new(
                ServerZoneIpcData::HousingInteriorDetails(interior_details.unwrap_or_default()),
            ))
            .await;

            // Apartment lobbies never have player-placed furniture
            if !house_id.is_apartment_lobby() {
                // TODO: Limit this by interior size soon...
                for index in 0..6 {
                    // Each furnishing at its slot (counted through the interior's containers), 100 to a list.
                    let first = index as usize * Furniture::COUNT;
                    let mut furniture = vec![Furniture::default(); Furniture::COUNT];
                    for (slot, entry) in &interior_furniture {
                        if let Some(place) = (*slot as usize)
                            .checked_sub(first)
                            .and_then(|place| furniture.get_mut(place))
                        {
                            *place = *entry;
                        }
                    }

                    self.send_ipc_self(ServerZoneIpcSegment::new(
                        ServerZoneIpcData::FurnitureList(FurnitureList {
                            id: house_id,
                            count: 6,
                            index,
                            estate_type,
                            unk2: 100, // Indoors
                            furniture,
                        }),
                    ))
                    .await;
                }
            } else {
                self.actor_control_self(ActorControlCategory::SetHousingInteriorKind {
                    house_id,
                    estate_type,
                })
                .await;
            }
        }

        self.conditions
            .toggle_condition(Condition::BoundByDuty, bound_by_duty);
        self.conditions
            .toggle_condition(Condition::BoundByDuty56, bound_by_duty);
        // Keybound Brawler's two conditions, for as long as the player is in it (retail's Condition from ZoneInit to
        // the way out: `08 02 00 10 | 00 00 00 00 | 04`, 223 of 223 runs, and in no other place captured.)
        let keybound = content_finder_condition_id == crate::server::KEYBOUND_DUTY;
        for condition in KEYBOUND_CONDITIONS {
            self.conditions.toggle_condition(condition, keybound);
        }
        // No one arrives in a zone fighting or casting: the new zone's enemies set InCombat again if any are after
        // them. A player who lost a quest battle came out with InCombat still set (the server's copy of their
        // conditions starts empty in the new zone, so nothing there ever cleared it), and the client refused to
        // change gear, teleport or mount out in the open (Bob's bundle 20261110-095652.)
        self.conditions.remove_condition(Condition::InCombat);
        self.conditions.remove_condition(Condition::Casting);
        // Nor flying or swimming; a fashion accessory comes along, but not into a duty.
        self.conditions.remove_condition(Condition::InFlight);
        self.conditions.remove_condition(Condition::Swimming);
        let accessory = self.ornament_shown() != 0;
        self.conditions
            .toggle_condition(Condition::UsingFashionAccessory, accessory);

        self.send_conditions().await;

        self.synced_level = None;
        self.synced_item_level = None;
        self.minimum_item_level = None;
        self.echo_multiplier = 1.0;
        self.haste = 100;
        self.synced_fate = None;
        self.match_class_to_equipment();
        self.wear_job_crystal(true).await;
        self.update_class_info().await;
        self.send_stats().await;

        // Inform the server we're ready for it to send director data
        self.handle
            .send(ToServer::ReadyDirectorData(
                self.player_data.character.actor_id,
            ))
            .await;

        self.initial_login = false;
    }

    /// On retail, the Teleport general action unlocks once you've attuned to a second Aetheryte (shards don't count.)
    /// Unlocks it then; `notify` tells the client straight away (otherwise it's in PlayerSetup, at login.)
    pub async fn check_teleport_unlock(&mut self, notify: bool) {
        let (link, attuned) = {
            let mut game_data = self.game_data.lock();
            let Some(link) = game_data.get_teleport_unlock_link() else {
                return;
            };
            let unlocked = &self.player_data.aetheryte.unlocked;
            (
                link,
                game_data.count_main_aetherytes(|id| unlocked.contains(id)),
            )
        };
        if attuned < 2 || self.player_data.unlock.unlocks.contains(link) {
            return;
        }

        tracing::info!("Unlocking Teleport (unlock link {link}): {attuned} aetherytes attuned.");
        self.player_data.unlock.unlocks.set(link);
        if notify {
            self.actor_control_self(ActorControlCategory::ToggleUnlock {
                id: link,
                unlocked: true,
            })
            .await;
        }
    }

    /// What follows a warp event's PrepareZoning on retail (Bob's Chronofoil capture 7a4214b7, 2026-11-17: the
    /// Wolves' Den ferry, warp 131131): ActorControlSelf 147 with the warp, then the event's EventFinish. Whether the
    /// packet just sent was that PrepareZoning; the caller then finishes the event still open.
    pub async fn warp_prepared(&mut self, sent: &ServerZoneIpcData) -> bool {
        if !matches!(sent, ServerZoneIpcData::PrepareZoning(_)) {
            return false;
        }
        let Some(warp_id) = self.warp_started.take() else {
            return false;
        };
        self.actor_control_self(ActorControlCategory::WarpStarted { warp_id })
            .await;
        true
    }

    pub async fn populate_ward(&mut self, zone_id: u16, ward_id: u16, ward_division: WardDivision) {
        // First, send some house info!
        let mut houses = [House::default(); 30];
        let mut division_map_markers = [WardMapInfo::default(); 30];

        let furniture;
        let (main_apt_state, sub_apt_state);
        {
            let mut database = self.database.lock();
            let mut gamedata = self.game_data.lock();
            let all_houses = database.find_houses_in_ward(&mut gamedata, zone_id, ward_id);
            furniture =
                database.find_furniture_in_ward(&mut gamedata, zone_id, ward_id, ward_division);
            (main_apt_state, sub_apt_state) = database
                .find_apartment_building_states(zone_id, ward_id as u8)
                .unwrap_or_default();
            // First get the ranges of the division we're entering, and the opposite division we're NOT entering.
            // `database.find_houses_in_ward` returns all 60 plots in order, so we can safely divide it up in halves.
            let (main_range, opposite_range) = if ward_division == WardDivision::SubDivision {
                (30..all_houses.len(), 0..30)
            } else {
                (0..30, 30..all_houses.len())
            };

            // Copy house info for the division we're entering.
            houses[..].copy_from_slice(&all_houses[main_range]);

            // Finally, grab house icon info for the opposite division.
            for (house, marker) in all_houses[opposite_range]
                .iter()
                .zip(division_map_markers.iter_mut())
            {
                let mut flags = if house.status != PlotState::UnownedLandOrApartmentsFull {
                    WardMapInfoFlags::HAS_OWNER
                } else {
                    WardMapInfoFlags::default()
                };

                if (house.flags & HousingFlag::OWNED_BY_FC) == HousingFlag::OWNED_BY_FC {
                    flags |= WardMapInfoFlags::IS_FREE_COMPANY;
                }

                *marker = WardMapInfo {
                    state: house.status,
                    size: house.plot_size,
                    flags,
                };
            }
        }

        let ward_base_id = HouseId {
            ward_index: ward_id as u8,
            territory_type_id: zone_id,
            world_id: self.config.world_id,
            room_number: 0,
            unit: HouseUnit {
                apartment_division_plot_index: 0,
                apartment_flag: false,
            },
            unk1: 0,
        };

        let division_info = WardDivisionInfo {
            apartment_building_state: main_apt_state,
            ward_division,
        };

        self.send_ipc_self(ServerZoneIpcSegment::new(ServerZoneIpcData::HouseList(
            HouseList {
                ward_base_id,
                division_info,
                houses,
            },
        )))
        .await;

        // We want the *opposite* division because HouseList already updates the division we're in.
        let opposite_division = match ward_division {
            WardDivision::MainDivision => WardDivision::SubDivision,
            WardDivision::SubDivision => WardDivision::MainDivision,
            _ => unreachable!(), // In theory, anyway...
        };

        self.send_ipc_self(ServerZoneIpcSegment::new(
            ServerZoneIpcData::UpdateMapMarkersForWardDivision(UpdateMapMarkersForWardDivision {
                ward_division_info: WardDivisionInfo {
                    apartment_building_state: sub_apt_state,
                    ward_division: opposite_division,
                },
                info: division_map_markers,
            }),
        ))
        .await;

        // Finally, the gardens' furnishings: the division's 1,500 entries, 100 to a list.
        for (index, entries) in furniture.chunks(Furniture::COUNT).enumerate() {
            self.send_ipc_self(ServerZoneIpcSegment::new(ServerZoneIpcData::FurnitureList(
                FurnitureList {
                    // Retail's ward lists name no house (all ones.)
                    id: HouseId::from(-1i64),
                    estate_type: EstateType::Ward,
                    count: 15,
                    index: index as u8,
                    furniture: entries.to_vec(),
                    ..Default::default()
                },
            )))
            .await;
        }
    }

    /// Handles anything that needs to happen before warping like teleport offers.
    ///
    /// Upstream's single way to warp (2026-12), with what the fork keeps as a warp begins: why the player is
    /// teleporting (`teleport_reason`, which the landing reads) and which Warp row it is (`warp_started`.)
    pub async fn warp(&mut self, warp: WarpInfo, zone: &LuaZone, query: Option<InstanceQuery>) {
        match &warp.target {
            WarpTarget::Aetheryte(_) => self.teleport_reason = TeleportReason::Aetheryte,
            WarpTarget::Warp(warp_id) => {
                self.teleport_reason = TeleportReason::NotSpecified;
                self.warp_started = Some(*warp_id);
            }
            _ => {}
        }
        if let WarpTarget::Aetheryte(id) = &warp.target {
            if self.can_offer_teleport(*id) {
                let teleport_info = TeleportQuery {
                    aetheryte_id: *id as u16,
                    // TODO: Verify if this does get sent at all to other players
                    unk_flags: 0,
                };

                self.handle
                    .send(ToServer::OfferTeleportToParty(
                        Some(self.party_id),
                        self.player_data.character.actor_id,
                        self.player_data.volatile.zone_id as u16,
                        teleport_info,
                    ))
                    .await;
            }

            // If we're using the housing aethernet, we need to inform the client about the division they're going to.
            if let InstanceQuery::Ward { ward } = zone.query {
                let ward_division = {
                    let mut gamedata = self.game_data.lock();
                    gamedata.get_aetheryte_division(*id)
                };

                self.populate_ward(zone.zone_id, ward, ward_division).await;
            }
        }
        self.handle
            .send(ToServer::Warp(
                self.player_data.character.actor_id,
                warp,
                query,
            ))
            .await;
    }

    /// The fork's: a teleport to the given `aetheryte_id` (an index in the Aetheryte or HousingAethernet Excel sheet)
    /// by its warp type alone; what PrepareZoning hides follows from the type (`server/zone.rs`, `warp_appearance`.)
    pub async fn warp_aetheryte(
        &mut self,
        aetheryte_id: u32,
        taking_offered_teleport: bool,
        warp_type: WarpType,
        zone: &LuaZone,
    ) {
        self.warp(
            WarpInfo {
                target: WarpTarget::Aetheryte(aetheryte_id),
                warp_type,
                ..Default::default()
            },
            zone,
            None,
        )
        .await;

        if taking_offered_teleport {
            self.offered_teleport = None;
        }
    }

    /// Dead out in the world, back to the home point. No teleport: nothing to pay, and none to offer the party.
    pub async fn revive_at_homepoint(&mut self) {
        self.teleport_reason = TeleportReason::NotSpecified;
        self.handle
            .send(ToServer::Warp(
                self.player_data.character.actor_id,
                WarpInfo {
                    target: WarpTarget::Aetheryte(self.player_data.aetheryte.homepoint as u32),
                    warp_type: WarpType::Resurrection,
                    ..Default::default()
                },
                None,
            ))
            .await;
    }

    /// What teleporting from here to this aetheryte costs: free to the character's free destination, half to a
    /// favourite (retail; see `GameData::teleport_cost`.)
    pub fn teleport_cost(&self, aetheryte_id: u32) -> u32 {
        let aetheryte = &self.player_data.aetheryte;
        if aetheryte.free_aetheryte != 0 && aetheryte.free_aetheryte as u32 == aetheryte_id {
            return 0;
        }
        let favourite = aetheryte
            .favorite_aetherytes
            .0
            .iter()
            .any(|favourite| *favourite as u32 == aetheryte_id);
        self.game_data.lock().teleport_cost(
            self.player_data.volatile.zone_id as u16,
            aetheryte_id,
            favourite,
        )
    }

    /// Takes a teleport's gil as it lands, as retail: the gil slot, then the log line (LogMessage 4590, the cost.)
    pub async fn pay_for_teleport(&mut self, aetheryte_id: u32) {
        let cost = self.teleport_cost(aetheryte_id);
        if cost == 0 {
            return;
        }
        let gil = &mut self.player_data.inventory.currency.gil;
        gil.quantity = gil.quantity.saturating_sub(cost as i32).max(0);
        self.send_inventory().await;
        self.actor_control_self(ActorControlCategory::LogMessagePlayer {
            log_message: TELEPORT_PAID_LOG,
            param1: cost,
            param2: 0,
            param3: 0,
            param4: 0,
            param5: 0,
        })
        .await;
    }

    /// Where a map's discovered parts are kept in the discovery bitmask: the byte they start at, and how many parts
    /// there's room for.
    fn map_discovery_slot(&self, map_id: u32) -> Option<(usize, u32)> {
        let (index, two_bytes) = self.game_data.lock().get_map_discovery_index(map_id)?;
        if index < 0 {
            return None;
        }
        Some(if two_bytes {
            (index as usize * 2, 16)
        } else {
            (
                DISCOVERY_MAPS_WITH_UP_TO_16_REGIONS_BITMASK_SIZE * 2 + index as usize * 4,
                32,
            )
        })
    }

    /// The parts of a map discovered so far, as bits (part n is bit n, like Map's DiscoveryFlag.)
    pub fn discovered_map_parts(&self, map_id: u32) -> u32 {
        let Some((offset, width)) = self.map_discovery_slot(map_id) else {
            return 0;
        };
        let discovered = &self.player_data.unlock.map_discovery.data;
        (0..width / 8)
            .map(|byte| discovered.get(offset + byte as usize).copied().unwrap_or(0) as u32)
            .enumerate()
            .fold(0, |parts, (byte, bits)| parts | (bits << (byte * 8)))
    }

    pub async fn discover_location(&mut self, map_id: u32, map_part_id: u32) {
        // Remember it, so the map stays discovered after logging out (sent back in PlayerSetup.)
        // The whole map at once (A Realm Reborn's field zones) is every part in Map's DiscoveryFlag.
        let parts = if map_part_id == crate::common::WHOLE_MAP_DISCOVERY {
            self.game_data
                .lock()
                .get_map_discovery_flag(map_id)
                .unwrap_or(0)
        } else if map_part_id < 32 {
            1 << map_part_id
        } else {
            0
        };
        match self.map_discovery_slot(map_id) {
            Some((offset, width)) => {
                let discovered = &mut self.player_data.unlock.map_discovery.data;
                discovered.resize(MAP_DISCOVERY_BITMASK_SIZE, 0);
                if parts != 0
                    && (width == 32 || parts >> width == 0)
                    && offset + (width as usize / 8) <= discovered.len()
                {
                    for byte in 0..width as usize / 8 {
                        discovered[offset + byte] |= (parts >> (byte * 8)) as u8;
                    }
                } else {
                    tracing::warn!(
                        "Map {map_id} part {map_part_id} doesn't fit its discovery bitmask, it won't be remembered"
                    );
                }
            }
            _ => tracing::warn!("Map {map_id} has no discovery index, it won't be remembered"),
        }

        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::LocationDiscovered {
            map_id,
            map_part_id,
        });
        self.send_ipc_self(ipc).await;

        // The whole map discovered completes its "Mapping the Realm" achievement.
        self.check_achievements(true).await;
    }

    pub async fn join_content(&mut self, id: u16, settings: DutyFinderSetting) {
        self.entered_with = Some(settings);
        self.entered_roulette = self.queued_roulette.take();
        self.handle
            .send(ToServer::JoinContent(
                self.player_data.character.actor_id,
                id,
                settings,
                self.duty_support.take(),
            ))
            .await;
    }

    /// Enters a quest battle, `zone_id` being the territory it takes place in.
    pub async fn join_quest_battle(&mut self, quest_battle_id: u32, zone_id: u16) {
        // Store our old information, for when we leave the instance (`handle_zone_change` keeps it for instanced
        // content and houses; a quest battle's instance is neither.)
        self.old_location = Some(OldLocation {
            zone_id: self.player_data.volatile.zone_id as u16,
            query: self.player_data.volatile.query,
            position: self.player_data.volatile.position,
            rotation: self.player_data.volatile.rotation as f32,
        });
        // Very Easy, asked after a loss: the battle begins with the Echo.
        self.quest_battle_echo = self.quest_battle_difficulty == crate::QUEST_BATTLE_VERY_EASY;
        self.quest_battle_difficulty = 0;

        self.handle
            .send(ToServer::JoinQuestBattle(
                self.id,
                self.player_data.character.actor_id,
                quest_battle_id,
                zone_id,
                self.quest_battle_echo,
            ))
            .await;
    }

    /// Changes the time of day in the current zone for our client.
    pub async fn set_eorzean_time(&mut self, offset: i64) {
        self.send_ipc_self(ServerZoneIpcSegment::new(
            ServerZoneIpcData::EorzeanTimeOffset { offset },
        ))
        .await;
    }

    /// Go back to the old location, only useful for things like instanced content and houses.
    pub async fn go_to_old_location(&mut self, warp_type: WarpType, lua_zone: &LuaZone) {
        // The fork's: out of a duty or a quest battle by `ToServer::LeaveContent`, which sees to the party's bots
        // and Duty Support's members first and sends no PrepareZoning (as before upstream's warps of 2026-12.)
        if self.in_instance_to_leave()
            && !matches!(self.player_data.volatile.query, InstanceQuery::House { .. })
        {
            self.handle
                .send(ToServer::LeaveContent(
                    self.id,
                    self.player_data.character.actor_id,
                    self.leave_location(),
                ))
                .await;
            return;
        }
        if let Some(old_location) = self.old_location.take() {
            self.warp(
                WarpInfo {
                    target: WarpTarget::TerritoryType {
                        territory_type_id: old_location.zone_id,
                        location: TerritoryTypeLocation::PositionRotation {
                            position: Some(old_location.position),
                            rotation: Some(old_location.rotation),
                        },
                    },
                    warp_type,
                    ..Default::default()
                },
                lua_zone,
                Some(old_location.query),
            )
            .await;
        }
    }
}

/// LogMessage for a teleport's gil (retail's, with the cost.)
const TELEPORT_PAID_LOG: u32 = 4590;

/// Whether a zone change takes a player out of the duty or quest battle they were in (its director's zone), whatever
/// it takes them into.
fn left_content(old: Option<HandlerId>, new: Option<HandlerId>) -> bool {
    old.is_some_and(|old| new != Some(old))
}

#[cfg(test)]
mod left_content_tests {
    use super::*;

    /// Out of the Praetorium (InstanceContent 86) into Northern Thanalan, Bob was still on its armour (his mark of
    /// 2026-11-25): leaving it is leaving content, a zone change within it or in the world isn't.
    #[test]
    fn out_of_a_duty_is_leaving_it() {
        let praetorium = HandlerId::new(HandlerType::InstanceContent, 86);
        assert!(left_content(Some(praetorium), None));
        assert!(left_content(
            Some(praetorium),
            Some(HandlerId::new(HandlerType::InstanceContent, 15))
        ));
        assert!(!left_content(Some(praetorium), Some(praetorium)));
        assert!(!left_content(None, None));
        assert!(!left_content(None, Some(praetorium)));
    }
}

/// Whether a ZoneInit carries no game festival: one into a duty (see where it's used.)
pub(crate) fn duty_has_no_game_festival(content_finder_condition_id: u16) -> bool {
    content_finder_condition_id != 0
}
