-- Summon Garuda (Lv. 45): Garuda-Egi's Aerial Blast, 600 (50 % less round it); four wind attunement; Garuda's Favor from 86.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(50)
    smnSummon(effects, player, 4, 3, 4, tierPotency(player, { { 50, 600 }, { 1, 100 } }))
    if player.level >= 86 then
        effects:gain_effect_self(SMN_EFFECT_GARUDAS_FAVOR, 0, 30.0)
    end

    return effects
end
