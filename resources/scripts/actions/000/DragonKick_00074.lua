-- Dragon Kick (Lv. 50): changes to raptor form.
-- In Opo-opo form gives Opo-opo's Fury (the gauge's "opo_fury").
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 320 }, { 84, 280 }, { 1, 240 } }
local FORM_DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if isPlayerCaster(player) then
        mnkBeastChakra(effects, player, 1)
    end
    mnkUsePerfectBalance(effects, player)
    -- In Opo-opo form it gives Opo-opo's Fury.
    if isPlayerCaster(player) and mnkInOpoOpo(player) then
        effects:gauge_set("opo_fury", 1)
    end
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, tierPotency(player, POTENCY)))
    mnkShift(effects, player, STATUS_RAPTOR_FORM)

    return effects
end
