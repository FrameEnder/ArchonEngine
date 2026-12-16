use std::collections::HashMap;

use mlua::{UserData, UserDataFields};

use kawari::{
    common::{ObjectId, Position, TerritoryIntendedUse},
    ipc::zone::ServerZoneIpcSegment,
    packet::PacketSegment,
};
use physis::layer::WardDivision;

use crate::{InstanceQuery, MapRange};

use super::QueueSegments;

/// A strange concentration of Instance and Zone data, this is given by the server state.
#[derive(Debug, Default, Clone)]
pub struct LuaZone {
    pub zone_id: u16,
    pub query: InstanceQuery,
    // TODO: this is not updated when changed by the server state!
    pub weather_id: u8,
    pub internal_name: String,
    pub region_name: String,
    pub place_name: String,
    pub intended_use: TerritoryIntendedUse,
    pub queued_segments: Vec<PacketSegment<ServerZoneIpcSegment>>,
    /// Used to pass BASE_ID to Lua.
    pub cached_npc_base_ids: HashMap<ObjectId, u32>,
    /// The base IDs of the map's own event objects (aetherytes, shards and its layers' event objects, spawned or
    /// not), by layout ID (`Zone::cached_eobj_base_ids`.)
    pub cached_eobj_base_ids: HashMap<u32, u32>,
    /// The instance's duty (ContentFinderCondition), 0 for none: `query`'s for instanced content, a quest battle's
    /// own too (`Instance::lua_zone`.)
    pub content_finder_condition_id: u16,
    pub cached_pop_ranges: HashMap<u32, (Position, f32)>,
    /// Where each of the zone's exit boxes leads (the territory): a residential district's zone line opens its menu
    /// with it (`events/generic/ExitRange.lua`.)
    pub exit_territories: HashMap<u32, u16>,
    pub housing_subdivision_map_range: Option<MapRange>,
}

impl LuaZone {
    pub fn get_ward_division(&self, position: Position) -> WardDivision {
        if let Some(map_range) = &self.housing_subdivision_map_range
            && map_range.contains(position.0)
        {
            WardDivision::SubDivision
        } else {
            WardDivision::MainDivision
        }
    }
}

impl UserData for LuaZone {
    fn add_methods<M: mlua::UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("exit_territory", |_, this, exit_box_id: u32| {
            Ok(this.exit_territory(exit_box_id))
        });
    }

    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("id", |_, this| {
            // For now, we interpret asking for the zone id as the ward's zone id if we're in an interior.
            if let InstanceQuery::House { house_id } = this.query {
                Ok(house_id.territory_type_id)
            } else {
                Ok(this.zone_id)
            }
        });
        fields.add_field_method_get("weather_id", |_, this| Ok(this.weather_id));
        fields.add_field_method_get("internal_name", |_, this| Ok(this.internal_name.clone()));
        fields.add_field_method_get("region_name", |_, this| Ok(this.region_name.clone()));
        fields.add_field_method_get("place_name", |_, this| Ok(this.place_name.clone()));
        fields.add_field_method_get("intended_use", |_, this| Ok(this.intended_use));
        fields.add_field_method_get("ward", |_, this| {
            if let InstanceQuery::Ward { ward } = this.query {
                Ok(mlua::Value::Integer(ward as i64))
            } else if let InstanceQuery::House { house_id } = this.query {
                Ok(mlua::Value::Integer(house_id.ward_index as i64))
            } else {
                Ok(mlua::Value::Nil)
            }
        });
        fields.add_field_method_get("in_apartment_lobby", |_, this| {
            if let InstanceQuery::House { house_id } = this.query {
                Ok(house_id.is_apartment_lobby())
            } else {
                Ok(false)
            }
        });
    }
}

impl LuaZone {
    fn exit_territory(&self, exit_box_id: u32) -> Option<u16> {
        self.exit_territories.get(&exit_box_id).copied()
    }
}

impl QueueSegments for LuaZone {
    fn queue_segment(&mut self, segment: PacketSegment<ServerZoneIpcSegment>) {
        self.queued_segments.push(segment);
    }
}
