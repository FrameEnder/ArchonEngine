-- Demolish (Lv. 30): changes to opo-opo form.
-- Gives two Coeurl's Fury (the gauge's "coeurl_fury"). 60 more from the target's rear (retail's bonus
-- was 17 on 340).
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 360 }, { 84, 320 }, { 1, 280 } }
local FORM_DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if isPlayerCaster(player) then
        mnkBeastChakra(effects, player, 3)
    end
    mnkUsePerfectBalance(effects, player)
    if isPlayerCaster(player) then
        effects:gauge_set("coeurl_fury", 2)
    end
    local base = tierPotency(player, POTENCY)
    local potency, bonus = sidedPotency(player, base, base, "rear", 60)
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, potency), bonus)
    mnkShift(effects, player, STATUS_OPO_OPO_FORM)

    return effects
end
