-- Riot Blade (Lv. 4), after Fast Blade. Combo bonus: restores MP.
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 170 }, { 84, 140 }, { 1, 100 } }
local COMBO_POTENCY = { { 94, 330 }, { 84, 300 }, { 1, 260 } }
local COMBO_MP = 1000

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, POTENCY)
    if in_combo then
        potency = tierPotency(player, COMBO_POTENCY)
    end
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency))
    if in_combo then
        effects:restore_mp(COMBO_MP)
    end

    return effects
end
