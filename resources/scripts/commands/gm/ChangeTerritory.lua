required_rank = GM_RANK_DEBUG
command_sender = "[teri] "

-- A residential district's wards are instances of one territory, and a warp there has to say which: one that
-- doesn't is turned away to New Gridania (the zone safety check.) The district's pop range is the one the
-- residential menu uses (ExitRange.lua), from AetheryteSystemDefine.
local DISTRICTS <const> = {
    [TERRITORY_S1H1] = "HOUSING_POP_RANGE_S1H1",
    [TERRITORY_F1H1] = "HOUSING_POP_RANGE_F1H1",
    [TERRITORY_W1H1] = "HOUSING_POP_RANGE_W1H1",
    [TERRITORY_E1H1] = "HOUSING_POP_RANGE_E1H1",
    [TERRITORY_R1H1] = "HOUSING_POP_RANGE_R1H1",
}
local WARDS <const> = 30

function onCommand(player, args, name)
    local id = args[1]
    local builder = WarpBuilder()

    local pop_range = DISTRICTS[id] and GAME_DATA:aetheryte_define(DISTRICTS[id])
    if pop_range ~= nil then
        -- The ward as the game numbers it, from 1; the first when none is given.
        local ward = args[2]
        if ward == nil or ward < 1 or ward > WARDS then
            ward = 1
        end
        builder:to_housing_ward(id, pop_range, ward - 1)
        player:warp(builder)
        printf(player, "Changing territory to %s, ward %s.", id, ward)
        return
    end

    builder:to_territory_type(id)

    player:warp(builder)

    printf(player, "Changing territory to %s.", id)
end
