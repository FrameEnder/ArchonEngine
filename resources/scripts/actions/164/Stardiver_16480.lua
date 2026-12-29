-- Stardiver (Lv. 80): 840 to the first enemy round it, 40 % less to the rest; only in Life of the Dragon; Starcross Ready (20 s) from 100.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(40)
    effects:damage(DAMAGE_TYPE_PIERCING, drgDamage(player, tierPotency(player, { { 94, 840 }, { 1, 720 } })))
    if player.level >= 100 then
        effects:gain_effect_self(DRG_EFFECT_STARCROSS_READY, 0, 20.0)
    end

    return effects
end
