-- Used for the housing menu available through Ferry Skippers and Aetherytes, and at a residential district's zone
-- line.
--
-- As retail played it (Bob's Chronofoil capture b7cee495 of 2026-12-16: the three districts, each entered by its
-- ferry or zone line and by its city's aetheryte, ward to ward, and left again):
-- * The menu is scene 0 (HIDE_HOTBAR | NO_DEFAULT_CAMERA) with the territory on the other side: the district's from
--   outside, the outside zone's from inside a ward. The one who nests the event plays it (Warp.lua, Aetheryte.lua);
--   at a zone line the client starts the event itself by walking in (EventStart of type 10 with the exit box) and
--   it's played here.
-- * The answer is {1, ward, territory} (the ward counted from 0, -1 to leave), or {0} when the menu is closed.
-- * From a ferry skipper or an aetheryte the server warps: to the ward (PrepareZoning of type 1 from a skipper, 15
--   from an aetheryte, which the server tells apart by the event the menu was nested in), or out by the skipper's
--   Warp (-1, passed to the parent).
-- * At a zone line the server ends the event and sends ActorControlSelf 208 with the ward (`{0, ward}`; seven of
--   seven): the client then sends the zone line's ZoneJump with that ward in it (`landset_index`), and that goes to
--   the ward, to another ward, or out (`ToServer::EnterZoneJump`.) Without the 208 the client does nothing.

-- Retail's condition for the menu is 8 (Occupied33), alone at a zone line and beside the skipper's or aetheryte's 7
-- when nested (16 of 16 in the same capture); the default, 7, went out here before.
CONDITION = 8

-- The exit box walked into, when the menu was opened by a zone line.
walked_into = nil

function onEnterTrigger(player, arg)
    local other_side = player.zone:exit_territory(arg)
    if other_side == nil then
        player:finish_event()
        return
    end
    walked_into = arg
    player:play_scene(0, HIDE_HOTBAR | NO_DEFAULT_CAMERA, { other_side })
end

-- The answer comes as a scene's return of three results. Until upstream's opcode fix (merged on upstream-sync on
-- 2026-12-16) that packet was read as a yield, so both lead here.
function onReturn(scene, results, player)
    answered(results, player)
end

function onYield(scene, id, results, player)
    answered(results, player)
end

function answered(results, player)
    if results[1] ~= 1 or results[2] == nil then
        player:finish_event()
        return
    end
    if walked_into ~= nil then
        -- The event ends, and the client is told the ward chosen (ActorControlSelf 208, after the EventFinish as
        -- retail): its ZoneJump with that ward does the rest.
        player:finish_event()
        player:residential_ward_chosen(results[2])
        return
    end

    local choice = results[1]
    local ward = results[2]
    local territory_id = results[3]
    local pop_range_id

    -- To handle switching wards while already in a housing zone
    if player.zone.intended_use == TERRITORY_INTENDED_USE_HOUSING_OUTDOOR then
        territory_id = player.zone.id
    end

    -- There's no link between these, so we have to maintain our own.
    if territory_id == TERRITORY_S1H1 then
        pop_range_id = HOUSING_POP_RANGE_S1H1
    elseif territory_id == TERRITORY_F1H1 then
        pop_range_id = HOUSING_POP_RANGE_F1H1
    elseif territory_id == TERRITORY_W1H1 then
        pop_range_id = HOUSING_POP_RANGE_W1H1
    elseif territory_id == TERRITORY_E1H1 then
        pop_range_id = HOUSING_POP_RANGE_E1H1
    elseif territory_id == TERRITORY_R1H1 then
        pop_range_id = HOUSING_POP_RANGE_R1H1
    else
        print("Unknown housing territory id: "..territory_id)
    end

    if choice == 1 then
        if ward == -1 then
            -- exit residential district
            player:finish_event({1}) -- (passed to the parent Warp)
            return
        elseif pop_range_id ~= nil then
            -- go to ward. Only the target is named: the server gives the warp its type by what the menu was nested in
            -- (a ferry skipper's 1, a city aetheryte's 15, as retail; `zone_connection/lua.rs`), which is why it is
            -- queued before the event ends. Upstream's builder said type 15 with 0x08 for both.
            local builder = WarpBuilder()
            builder:to_housing_ward(territory_id, pop_range_id, ward)
            player:warp(builder)
            player:finish_event()
        else
            player:finish_event()
        end
    else
        player:finish_event()
    end
end
