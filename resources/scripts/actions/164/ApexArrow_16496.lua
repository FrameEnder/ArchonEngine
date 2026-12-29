-- Apex Arrow (Lv. 80): 140 up to 700 with the Soul Voice spent (20 at least); at 80 or more Blast Arrow Ready (10 s) from 86.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local voice = player:gauge("soul_voice")
    local least = tierPotency(player, { { 94, 140 }, { 1, 100 } })
    local most = tierPotency(player, { { 94, 700 }, { 1, 500 } })
    local potency = math.floor(least + (most - least) * math.max(voice - 20, 0) / 80)
    local amount = physicalDamage(player, classPotency(player, potency, TRAITS_ARC_ACTION_DAMAGE))
    effects:damage(DAMAGE_TYPE_PIERCING, amount)
    effects:gauge_set("soul_voice", 0)
    if voice >= 80 and player.level >= 86 then
        effects:gain_effect_self(BRD_EFFECT_BLAST_ARROW_READY, 0, 10.0)
    end

    return effects
end
