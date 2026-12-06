use crate::ZoneConnection;

use kawari::{
    common::{EstateType, HouseId, HouseUnit, HousingFlag, LogMessageType},
    config::get_config,
    ipc::zone::{
        EstateProfile, EstateProfileIcon, HousingEstateGreeting, HousingWardInfo,
        HousingWardSummaryItem, HousingWardSummaryItemFlags, PurchaseType, ServerZoneIpcData,
        ServerZoneIpcSegment, TenantType,
    },
};

impl ZoneConnection {
    pub async fn send_estateprofile(&mut self, zone_id: u32, plot_index: u8, ward_index: u8) {
        let house_id = HouseId {
            unit: HouseUnit {
                apartment_flag: false,
                apartment_division_plot_index: plot_index,
            },
            unk1: 0,
            ward_index,
            territory_type_id: zone_id as u16,
            room_number: 0,
            world_id: self.config.world_id,
        };

        // See if this house is owned or not.
        let house_info;
        let house_exterior;
        let appeal_tags;
        {
            let mut database = self.database.lock();
            house_info = database.find_house(house_id);
            house_exterior = database
                .find_house_exterior_details(house_id)
                .unwrap_or_default();
            appeal_tags = database.find_appeal_tags(house_id);
        }

        if let Some(house_info) = house_info {
            let owner_info;
            {
                let mut database = self.database.lock();
                if !house_info.is_free_company {
                    owner_info = database.find_character(Some(house_info.owner_id as u64), None);
                } else {
                    // TODO: Free companies aren't implemented yet
                    owner_info = None;
                }
            }

            let house_icon = if house_exterior.is_under_construction() {
                EstateProfileIcon::EstateNotBuilt
            } else if house_info.is_locked {
                EstateProfileIcon::NoVisitors
            } else {
                EstateProfileIcon::VisitorsAllowed
            };

            let estate_profile =
                ServerZoneIpcSegment::new(ServerZoneIpcData::EstateProfile(EstateProfile {
                    house_icon,
                    estate_name: house_info.house_name,
                    estate_greeting: house_info.house_greeting,
                    owner_name: if let Some(owner_info) = owner_info {
                        owner_info.name
                    } else {
                        "(Unable to retrieve)".to_string()
                    },
                    owner_id: house_info.owner_id as u64,
                    estate_type: EstateType::PersonalEstate, // TODO: Don't hardcode this
                    tags: appeal_tags,
                    ..Default::default()
                }));
            self.send_ipc_self(estate_profile).await;
        } else {
            tracing::warn!(
                "send_estateprofile: Unable to retrieve house info for HouseId {:?}!",
                house_id
            );
        }
    }

    pub async fn send_plotpriceinfo(&mut self, zone_id: u32, plot_index: u8) {
        let plot_price;
        {
            let mut game_data = self.game_data.lock();
            plot_price = game_data.get_plot_price(zone_id as u16, plot_index);
        }

        if let Some(plot_price) = plot_price {
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::PlotPriceInfo {
                plot_price,
                next_devaluation_timestamp: 0,
            });

            self.send_ipc_self(ipc).await;
        } else {
            tracing::warn!(
                "send_plotpriceinfo: Unable to find plot price for plot {plot_index} in zone {zone_id}"
            );
        }
    }

    pub async fn send_estate_greeting(&mut self, zone_id: u32, plot_index: u8, ward_index: u8) {
        let world_id = get_config().world.world_id;
        let house_id = HouseId::from_plot_ids(zone_id as u16, ward_index, plot_index, world_id);
        let house_details;
        {
            let mut database = self.database.lock();
            house_details = database.find_house(house_id);
        }

        if let Some(house_details) = house_details {
            let greeting = house_details.house_greeting.clone();
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::GetHousingEstateGreeting(
                HousingEstateGreeting {
                    id: house_id,
                    greeting,
                },
            ));
            self.send_ipc_self(ipc).await;
        } else {
            tracing::warn!(
                "send_estate_greeting: Unable to find house details for house id {}",
                i64::from(house_id)
            );
            self.send_eventlogmessage(None, LogMessageType::UnexpectedErrorOccurred, None)
                .await;
        }
    }

    pub async fn send_housing_ward_info(&mut self, zone_id: u32, ward_index: u32) {
        type SummaryFlags = HousingWardSummaryItemFlags;

        let world_id = get_config().world.world_id;

        let mut info = HousingWardInfo {
            id: HouseId::from_plot_ids(zone_id as u16, ward_index as u8, 0, world_id),
            house_summaries: vec![HousingWardSummaryItem::default(); HousingWardSummaryItem::COUNT],
            // TODO: Don't hardcode these purchase and tenant types someday?
            main_division_tenant_type: TenantType::Personal,
            main_division_purchase_type: PurchaseType::Lottery,
            sub_division_tenant_type: TenantType::Personal,
            sub_division_purchase_type: PurchaseType::Lottery,
        };

        {
            let mut database = self.database.lock();
            let mut game_data = self.game_data.lock();
            let houses =
                database.find_houses_in_ward(&mut game_data, zone_id as u16, ward_index as u16);
            for (index, plot) in info.house_summaries.iter_mut().enumerate() {
                plot.plot_price = game_data
                    .get_plot_price(zone_id as u16, index as u8)
                    .unwrap_or_default();

                let house_id =
                    HouseId::from_plot_ids(zone_id as u16, ward_index as u8, index as u8, world_id);
                let house_details = database.find_house(house_id);
                if let Some(house_details) = house_details {
                    plot.tags = database.find_appeal_tags(house_id);

                    let house_flags = houses[index].flags;
                    if house_flags & HousingFlag::OPEN == HousingFlag::OPEN {
                        plot.flags |= SummaryFlags::VISITORS_ALLOWED;
                    }

                    if house_flags & HousingFlag::OWNED_BY_FC == HousingFlag::OWNED_BY_FC {
                        plot.flags |= SummaryFlags::OWNED_BY_FC;
                    }

                    if !house_details.house_greeting.is_empty() {
                        plot.flags |= SummaryFlags::HAS_SEARCH_COMMENT;
                    }

                    let house_exterior = database
                        .find_house_exterior_details(house_id)
                        .unwrap_or_default();
                    if !house_exterior.is_under_construction() {
                        plot.flags |= SummaryFlags::HOUSE_BUILT;
                    }
                    // TODO: Fetch FC name instead if the plot is owned by an FC
                    let chara_details = database
                        .find_character(Some(house_details.owner_id as u64), None)
                        .unwrap_or_default();
                    plot.name = if !chara_details.name.is_empty() {
                        chara_details.name
                    } else {
                        "(Unable to retrieve)".to_string()
                    };
                }
            }
        }
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::HousingWardInfo(info));
        self.send_ipc_self(ipc).await;
    }
}
