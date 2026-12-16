use diesel::prelude::*;
use physis::layer::WardDivision;

use super::{WorldDatabase, models, schema};
use crate::GameData;
use crate::database::House;
use crate::inventory::{GenericStorage, MAX_LARGE_STORAGE, StoredFurnishings};
use kawari::common::{
    EstateType, HouseId, HousingFlag, LandData, LandFlag, PlotState, internal_housing_row,
    internal_interior_style,
};
use kawari::ipc::zone::PlotSize;
use kawari::ipc::zone::{ApartmentBuildingState, HousingAppealTag, OwnedHousing};

/// The plots in each division of a ward.
const PLOTS_IN_A_DIVISION: u32 = 30;
/// The entries FurnitureList carries for a division: 15 lists of 100.
pub const WARD_FURNITURE: usize = 1500;

/// Where a plot's garden furnishings lie among a division's 1,500 entries, and how many entries it has: 40 for a
/// small plot, 60 for a medium one and 80 for a large one, the plots one after another. From retail's lists for the
/// Lavender Beds (Bob's Chronofoil capture b7cee495: the blocks of the plots whose entrances were in sight began at
/// 480, 520, 700, 740 and 800 for the tenth, eleventh, fifteenth, sixteenth and seventeenth plots, every block in the 15 lists began at a multiple of
/// 20, and a division's 18 small, 9 medium and 3 large plots come to 1,500.)
pub fn garden_block(sizes: &[PlotSize], plot: usize) -> (usize, usize) {
    let length = |size: &PlotSize| match size {
        PlotSize::Small => 40,
        PlotSize::Medium => 60,
        PlotSize::Large => 80,
    };
    let start = sizes.iter().take(plot).map(length).sum();
    (start, sizes.get(plot).map_or(0, length))
}

impl WorldDatabase {
    pub fn find_house(&mut self, the_house_id: HouseId) -> Option<House> {
        use schema::house::dsl::*;
        let the_id = i64::from(the_house_id);

        house
            .filter(house_id.eq(the_id))
            .first::<House>(&mut self.connection)
            .ok()
    }

    /// Returns all houses in the entire ward (including subdivision).
    pub fn find_houses_in_ward(
        &mut self,
        game_data: &mut GameData,
        zone_id: u16,
        ward_number: u16,
    ) -> [kawari::ipc::zone::House; 60] {
        use schema::house::dsl::*;

        let mut estates = [kawari::ipc::zone::House::default(); 60];

        if let Ok(the_houses) = house
            .select(models::House::as_select())
            .load(&mut self.connection)
        {
            for the_house in the_houses {
                // Skip plots that are being bid on
                if the_house.house_type == 0 {
                    continue;
                }

                let the_house_id: HouseId = the_house.house_id.into();

                if (the_house_id.territory_type_id == zone_id)
                    && (the_house_id.ward_index as u16 == ward_number)
                    && !the_house_id.unit.apartment_flag
                {
                    let exterior = self
                        .find_house_exterior_details(the_house_id)
                        .unwrap_or_default();
                    let plot_number = the_house_id.unit.apartment_division_plot_index as usize;

                    let Some(plot_size) = game_data.get_plot_size(zone_id, plot_number as u32)
                    else {
                        tracing::warn!(
                            "find_houses_in_ward: Unable to obtain plot size info for plot {plot_number} in zone id {zone_id}"
                        );
                        continue;
                    };

                    let mut flags = HousingFlag::LOCKED;
                    if the_house.is_free_company {
                        flags |= HousingFlag::OWNED_BY_FC;
                    }
                    if !the_house.is_locked {
                        flags |= HousingFlag::OPEN;
                    }

                    estates[plot_number] = kawari::ipc::zone::House {
                        status: if exterior.is_under_construction() {
                            PlotState::OwnedLand
                        } else {
                            PlotState::OwnedEstate
                        },
                        plot_size,
                        flags,
                        exterior,
                        ..Default::default() // TODO: free companies
                    };
                }
            }
        }

        estates
    }

    /// Returns the interior details for one house.
    pub fn find_house_interior_details(
        &mut self,
        the_house_id: HouseId,
    ) -> Option<kawari::ipc::zone::HousingInteriorDetails> {
        use schema::house_interior::dsl::*;
        let the_id = i64::from(the_house_id);

        if let Ok(the_interior) = house_interior
            .filter(house_id.eq(the_id))
            .first::<models::HouseInterior>(&mut self.connection)
        {
            let interior: kawari::ipc::zone::HousingInteriorDetails =
                serde_json::from_str(&the_interior.details).unwrap_or_default();
            return Some(interior);
        }

        None
    }

    /// Returns the exterior details for one house.
    pub fn find_house_exterior_details(
        &mut self,
        the_house_id: HouseId,
    ) -> Option<kawari::ipc::zone::HouseExterior> {
        use schema::house_exterior::dsl::*;
        let the_id = i64::from(the_house_id);
        if let Ok(the_exterior) = house_exterior
            .filter(house_id.eq(the_id))
            .first::<models::HouseExterior>(&mut self.connection)
        {
            let exterior: kawari::ipc::zone::HouseExterior =
                serde_json::from_str(&the_exterior.details).unwrap_or_default();
            return Some(exterior);
        }

        None
    }

    /// A house's furnishings as they were last saved: the garden's (or the interior's) placed items with where they
    /// stand, and its storeroom. Upstream left the columns unused and kept the furnishings in the session alone, so a
    /// furnishing placed was gone at the next login, item and all (Bob's mark of 2026-12-16.)
    pub fn find_house_furnishings(
        &mut self,
        the_house_id: HouseId,
        interior: bool,
    ) -> (StoredFurnishings, Vec<GenericStorage<MAX_LARGE_STORAGE>>) {
        let the_id = i64::from(the_house_id);
        let columns = if interior {
            use schema::house_interior::dsl::*;
            house_interior
                .filter(house_id.eq(the_id))
                .first::<models::HouseInterior>(&mut self.connection)
                .ok()
                .map(|row| (row.inventory, row.storeroom))
        } else {
            use schema::house_exterior::dsl::*;
            house_exterior
                .filter(house_id.eq(the_id))
                .first::<models::HouseExterior>(&mut self.connection)
                .ok()
                .map(|row| (row.inventory, row.storeroom))
        };
        let Some((the_inventory, the_storeroom)) = columns else {
            return Default::default();
        };
        (
            StoredFurnishings::from_column(&the_inventory),
            serde_json::from_str(&the_storeroom).unwrap_or_default(),
        )
    }

    /// Saves a house's furnishings (see `find_house_furnishings`.) False if the house has no row to hold them.
    pub fn set_house_furnishings(
        &mut self,
        the_house_id: HouseId,
        interior: bool,
        stored: &StoredFurnishings,
        stored_storeroom: &[GenericStorage<MAX_LARGE_STORAGE>],
    ) -> bool {
        let the_id = i64::from(the_house_id);
        let the_inventory = serde_json::to_string(stored).unwrap_or_default();
        let the_storeroom = serde_json::to_string(stored_storeroom).unwrap_or_default();
        let changed = if interior {
            use schema::house_interior::dsl::*;
            diesel::update(house_interior)
                .filter(house_id.eq(the_id))
                .set((inventory.eq(the_inventory), storeroom.eq(the_storeroom)))
                .execute(&mut self.connection)
        } else {
            use schema::house_exterior::dsl::*;
            diesel::update(house_exterior)
                .filter(house_id.eq(the_id))
                .set((inventory.eq(the_inventory), storeroom.eq(the_storeroom)))
                .execute(&mut self.connection)
        };
        matches!(changed, Ok(rows) if rows > 0)
    }

    /// A house's standing furnishings as the client is told them: by slot (an interior's counted through its
    /// containers, 50 to each), each with the catalogue number its item has.
    pub fn find_house_furniture(
        &mut self,
        game_data: &mut GameData,
        the_house_id: HouseId,
        want_interior: bool,
    ) -> Vec<(u16, kawari::ipc::zone::Furniture)> {
        let (stored, _) = self.find_house_furnishings(the_house_id, want_interior);
        stored
            .standing()
            .into_iter()
            .filter_map(|(slot, item, placed)| {
                Some((
                    slot,
                    kawari::ipc::zone::Furniture {
                        id: game_data.get_furniture_item_id(item.item_id)?,
                        id2: 0,
                        stain: 0,
                        rotation: placed.rotation,
                        position: placed.position,
                    },
                ))
            })
            .collect()
    }

    /// The garden furnishings of every plot in one division of a ward, as FurnitureList carries them: 1,500 entries
    /// (15 lists of 100), each plot's in a block of its own, the blocks in the plots' order and as long as the plot
    /// is big (`garden_block`), a furnishing at its slot within its plot's block.
    pub fn find_furniture_in_ward(
        &mut self,
        game_data: &mut GameData,
        zone_id: u16,
        ward_number: u16,
        ward_division: WardDivision,
    ) -> Vec<kawari::ipc::zone::Furniture> {
        let first_plot = if ward_division == WardDivision::SubDivision {
            PLOTS_IN_A_DIVISION
        } else {
            0
        };
        let sizes: Vec<PlotSize> = (first_plot..first_plot + PLOTS_IN_A_DIVISION)
            .map(|plot| game_data.get_plot_size(zone_id, plot).unwrap_or_default())
            .collect();
        let mut furniture = vec![kawari::ipc::zone::Furniture::default(); WARD_FURNITURE];

        let owned: Vec<HouseId> = {
            use schema::house::dsl::*;
            house
                .select(models::House::as_select())
                .load(&mut self.connection)
                .unwrap_or_default()
                .into_iter()
                .filter(|the_house| the_house.house_type != 0)
                .map(|the_house| HouseId::from(the_house.house_id))
                .collect()
        };
        for the_house_id in owned {
            let plot = the_house_id.unit.apartment_division_plot_index as u32;
            if the_house_id.territory_type_id != zone_id
                || the_house_id.ward_index as u16 != ward_number
                || the_house_id.unit.apartment_flag
                || !(first_plot..first_plot + PLOTS_IN_A_DIVISION).contains(&plot)
            {
                continue;
            }
            let (start, length) = garden_block(&sizes, (plot - first_plot) as usize);
            for (slot, entry) in self.find_house_furniture(game_data, the_house_id, false) {
                if (slot as usize) < length && start + (slot as usize) < furniture.len() {
                    furniture[start + slot as usize] = entry;
                }
            }
        }

        furniture
    }

    // Adds a new estate to the database.
    // TODO: Free companies' estates, later on down the road.
    pub fn add_house(
        &mut self,
        game_data: &mut GameData,
        the_house_id: HouseId,
        for_owner_id: u64,
    ) {
        use schema::house::dsl::*;
        use schema::house_exterior::dsl::*;
        use schema::house_interior::dsl::*;

        let the_id = i64::from(the_house_id);
        let the_owner = for_owner_id as i64;
        let the_appeal_tags = serde_json::to_string(&[HousingAppealTag::None; 3]).unwrap();

        let the_house = models::House {
            house_id: the_id,
            owner_id: the_owner,
            appeal_tags: the_appeal_tags,
            is_locked: true,
            ..Default::default()
        };

        diesel::insert_into(house)
            .values(the_house)
            .execute(&mut self.connection)
            .unwrap();

        let the_exterior = models::HouseExterior {
            house_id: the_id,
            ..Default::default()
        };

        diesel::insert_into(house_exterior)
            .values(the_exterior)
            .execute(&mut self.connection)
            .unwrap();

        // If this estate is an actual house, we need to pick an appropriate default region-specific interior.
        let the_house_style = if the_house_id.is_house() {
            if let Some(plot_size) = game_data.get_plot_size(
                the_house_id.territory_type_id,
                the_house_id.unit.apartment_division_plot_index as u32,
            ) && let Some(the_style) =
                internal_interior_style(the_house_id.territory_type_id, plot_size)
            {
                the_style
            } else {
                1 // Default to a small Limsa cottage interior if something goes wrong
            }
        } else {
            0 // If it's not a house, we still need to set it, so we'll set it to an invalid value which isn't checked elsewhere.
        };

        let the_interior = models::HouseInterior {
            house_id: the_id,
            house_style: the_house_style,
            ..Default::default()
        };

        diesel::insert_into(house_interior)
            .values(the_interior)
            .execute(&mut self.connection)
            .unwrap();
    }

    // Removes a house from the database.
    // TODO: Eventually, also shared tenants and the ban list
    pub fn remove_house(&mut self, the_house_id: HouseId, for_owner_id: u64) {
        use schema::house::dsl::*;
        use schema::house_exterior::dsl::*;
        use schema::house_interior::dsl::*;

        let the_id = i64::from(the_house_id);

        diesel::delete(house_exterior.filter(schema::house_exterior::house_id.eq(the_id)))
            .execute(&mut self.connection)
            .unwrap();

        diesel::delete(house_interior.filter(schema::house_interior::house_id.eq(the_id)))
            .execute(&mut self.connection)
            .unwrap();

        diesel::delete(
            house
                .filter(schema::house::house_id.eq(the_id))
                .filter(owner_id.eq(for_owner_id as i64)),
        )
        .execute(&mut self.connection)
        .unwrap();
    }

    // Modifies a house interior's information, such as its inventories (TODO!), orchestrion song, or details.
    pub fn modify_interior(
        &mut self,
        the_house_id: HouseId,
        the_details: Option<kawari::ipc::zone::HousingInteriorDetails>,
        song_id: Option<u32>,
    ) {
        use schema::house_interior::dsl::*;

        let the_id = i64::from(the_house_id);

        if let Some(the_details) = the_details {
            diesel::update(house_interior)
                .filter(house_id.eq(the_id))
                .set(details.eq(serde_json::to_string(&the_details).unwrap()))
                .execute(&mut self.connection)
                .unwrap();
        }

        if let Some(song_id) = song_id {
            diesel::update(house_interior)
                .filter(house_id.eq(the_id))
                .set(orchestrion_song.eq(song_id as i32))
                .execute(&mut self.connection)
                .unwrap();
        }
    }

    // Modifies a house exterior's information, such as its inventories (TODO!) or details.
    pub fn modify_exterior(
        &mut self,
        the_house_id: HouseId,
        the_details: Option<kawari::ipc::zone::HouseExterior>,
    ) {
        use schema::house_exterior::dsl::*;

        let the_id = i64::from(the_house_id);

        if let Some(the_details) = the_details {
            diesel::update(house_exterior)
                .filter(house_id.eq(the_id))
                .set(details.eq(serde_json::to_string(&the_details).unwrap()))
                .execute(&mut self.connection)
                .unwrap();
        }
    }

    /// Sets the estate's name, displayed in EstateProfile and in the ward selection menu.
    pub fn set_estate_name(&mut self, the_house_id: HouseId, the_name: String) {
        use schema::house::dsl::*;
        let the_id = i64::from(the_house_id);

        diesel::update(house)
            .filter(house_id.eq(the_id))
            .set(house_name.eq(the_name))
            .execute(&mut self.connection)
            .unwrap();
    }

    /// Sets the estate's greeting message, displayed in EstateProfile.
    pub fn set_estate_greeting(&mut self, the_house_id: HouseId, the_greeting: String) {
        use schema::house::dsl::*;
        let the_id = i64::from(the_house_id);

        diesel::update(house)
            .filter(house_id.eq(the_id))
            .set(house_greeting.eq(the_greeting))
            .execute(&mut self.connection)
            .unwrap();
    }

    /// Sets the estate's HousingAppealTags, displayed in EstateProfile.
    pub fn set_estate_appealtags(
        &mut self,
        the_house_id: HouseId,
        the_tags: [HousingAppealTag; 3],
    ) {
        use schema::house::dsl::*;
        let the_id = i64::from(the_house_id);

        let tags_string = serde_json::to_string(&the_tags).unwrap_or_default();
        diesel::update(house)
            .filter(house_id.eq(the_id))
            .set(appeal_tags.eq(tags_string))
            .execute(&mut self.connection)
            .unwrap();
    }

    /// Sets the estate's locked status.
    pub fn set_estate_guest_access(&mut self, the_house_id: HouseId, locked: bool) {
        use schema::house::dsl::*;
        let the_id = i64::from(the_house_id);

        diesel::update(house)
            .filter(house_id.eq(the_id))
            .set(is_locked.eq(locked))
            .execute(&mut self.connection)
            .unwrap();
    }

    // Returns an OwnedHousing containing properties the given content id owns or has estates shared with.
    pub fn find_owned_housing(&mut self, for_content_id: u64, force_all: bool) -> OwnedHousing {
        use schema::house::dsl::*;

        let mut owned_housing = OwnedHousing::default();

        if let Ok(the_houses) = house
            .filter(owner_id.eq(for_content_id as i64))
            .select(models::House::as_select())
            .load(&mut self.connection)
        {
            for estate in the_houses {
                let the_house_id = HouseId::from(estate.house_id);

                // If we're not forcing returning them all, skip estates that are owned but not claimed for purposes of the fake lotto
                if !force_all && estate.house_type == 0 && !the_house_id.unit.apartment_flag {
                    continue;
                }

                // TODO: Don't hardcode the LandFlags
                if the_house_id.unit.apartment_flag {
                    owned_housing.apartment = LandData {
                        id: the_house_id,
                        land_flags: LandFlag::ESTATE_HALL_BUILT | LandFlag::TELEPORTABLE,
                        ..Default::default()
                    };
                } else {
                    owned_housing.personal = LandData {
                        id: the_house_id,
                        land_flags: LandFlag::ESTATE_HALL_BUILT | LandFlag::TELEPORTABLE,
                        ..Default::default()
                    };
                    // TODO: Free company estate, shared estates
                }
            }
        }

        owned_housing
    }

    /// Sets the housing sequence for this estate. Used to advance the lottery state.
    pub fn set_housing_sequence(&mut self, for_house_id: HouseId, sequence: i32) {
        let the_id = i64::from(for_house_id);
        use schema::house::dsl::*;
        diesel::update(house)
            .filter(house_id.eq(the_id))
            .set(house_type.eq(sequence))
            .execute(&mut self.connection)
            .unwrap();
    }

    /// Returns the appeal tags for this estate.
    pub fn find_appeal_tags(&mut self, for_house_id: HouseId) -> [HousingAppealTag; 3] {
        let house_details = self.find_house(for_house_id).unwrap_or_default();
        let tags: [HousingAppealTag; 3] =
            serde_json::from_str(&house_details.appeal_tags).unwrap_or_default();

        tags
    }

    /// Returns the estate's interior style. This helps determine which zone id the server should spawn when entering a house.
    pub fn find_estate_style(&mut self, the_house_id: HouseId) -> Option<i32> {
        use schema::house_interior::dsl::*;
        let the_id = i64::from(the_house_id);

        if let Ok(the_style) = house_interior
            .filter(house_id.eq(the_id))
            .select(house_style)
            .first::<i32>(&mut self.connection)
        {
            return Some(the_style);
        }

        None
    }

    pub fn find_estate_type(&mut self, the_house_id: HouseId) -> EstateType {
        use schema::house::dsl::*;
        let the_id = i64::from(the_house_id);

        if let Ok(house_info) = house
            .filter(house_id.eq(the_id))
            .first::<House>(&mut self.connection)
        {
            if the_house_id.is_house() {
                if house_info.is_free_company {
                    EstateType::FreeCompanyEstate
                } else {
                    EstateType::PersonalEstate
                }
            } else if the_house_id.is_apartment() {
                EstateType::ApartmentRoom
            } else {
                EstateType::PersonalChambers
            }
        } else if the_house_id.is_apartment_lobby() {
            EstateType::ApartmentBuilding
        } else {
            EstateType::Unknown
        }
    }

    /// Returns the first open apartment room number in a given ward & division, or None if the building is full.
    pub fn find_first_vacant_apartment(
        &mut self,
        ward_zone_id: u16,
        ward_index: u8,
        want_subdivision: bool,
    ) -> Option<u16> {
        use schema::house::dsl::*;

        // Basic sanity check to ensure this zone is a housing zone and this ward is in range (0-29 since there are 30 wards)
        if internal_housing_row(ward_zone_id).is_none() || (ward_index > 29) {
            return None;
        }

        let mut found_apartments = Vec::new();

        if let Ok(the_estates) = house
            .select(models::House::as_select())
            .load(&mut self.connection)
        {
            // First, find all of the apartments in this division.
            for estate in the_estates {
                let the_house_id = HouseId::from(estate.house_id);
                let in_subdivision = the_house_id.unit.apartment_division_plot_index == 1;

                if !the_house_id.is_apartment()
                    || (the_house_id.ward_index != ward_index)
                    || (the_house_id.territory_type_id != ward_zone_id)
                    || (in_subdivision && !want_subdivision)
                {
                    continue;
                }
                found_apartments.push(the_house_id.room_number);
            }

            // Finally, if possible, report the first open room. If every room is taken/found, `.find` will return None.
            let room_numbers: [u16; 90] = std::array::from_fn(|i| (i + 1) as u16); // Room numbers always start from 1, room 0 is the lobby.
            return room_numbers
                .iter()
                .find(|number| !found_apartments.contains(number))
                .copied();
        }

        None
    }

    /// Returns `ApartmentBuildingState`s for both of a ward's divisions.
    pub fn find_apartment_building_states(
        &mut self,
        ward_zone_id: u16,
        ward_index: u8,
    ) -> Option<(ApartmentBuildingState, ApartmentBuildingState)> {
        use schema::house::dsl::*;

        // Basic sanity check to ensure this zone is a housing zone and this ward is in range (0-29 since there are 30 wards)
        if internal_housing_row(ward_zone_id).is_none() || (ward_index > 29) {
            return None;
        }

        let mut main_apt_count = 0;
        let mut sub_apt_count = 0;

        if let Ok(the_estates) = house
            .select(models::House::as_select())
            .load(&mut self.connection)
        {
            for estate in the_estates {
                let the_house_id = HouseId::from(estate.house_id);

                // Only interested in relevant apartments here
                if !the_house_id.is_apartment()
                    || (the_house_id.ward_index != ward_index)
                    || (the_house_id.territory_type_id != ward_zone_id)
                {
                    continue;
                }

                let in_subdivision = the_house_id.unit.apartment_division_plot_index == 1;

                if in_subdivision {
                    main_apt_count += 1;
                } else {
                    sub_apt_count += 1;
                }
            }

            // Finally, set the states based on what we found.
            // For now, we intentionally only send Isfull and None and not the full suite of `ApartmentBuildingState`s due to a client quirk:
            // If the player DOES NOT own an apartment in this division -> the ApartmentBuildingState is treated as the enum as usual and will accept any value sent. However, due to this, it's pointless to send anything but IsFull because the client automatically changes to the IsOwn or IsOwnAndFull icon.
            // if the player DOES own an apartment in this division -> the ApartmentBuildingState is casted to a bool and is used to determine if the apartment building is full.
            // In the future, if a client update addresses this, then we can easily update accordingly.
            let mut states = (ApartmentBuildingState::None, ApartmentBuildingState::None);
            let max_apartments_per_division = 90; // Retail caps it at 90 currently, but the client understands up to 512.
            let main_division_full = main_apt_count == max_apartments_per_division;
            let sub_division_full = sub_apt_count == max_apartments_per_division;

            states.0 = if main_division_full {
                ApartmentBuildingState::IsFull
            } else {
                ApartmentBuildingState::None
            };

            states.1 = if sub_division_full {
                ApartmentBuildingState::IsFull
            } else {
                ApartmentBuildingState::None
            };

            return Some(states);
        }

        None
    }
}
