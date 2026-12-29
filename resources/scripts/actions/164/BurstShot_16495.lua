-- Burst Shot (Lv. 76, replaces Heavy Shot): 220; 35 % chance of Hawk's Eye (30 s); Repertoire and Soul Voice in a song
-- (Global.lua's brdRepertoire).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.
function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 220 }, { 1, 200 } })
    local amount = physicalDamage(player, classPotency(player, potency, TRAITS_ARC_ACTION_DAMAGE))
    effects:damage(DAMAGE_TYPE_PIERCING, amount)
    brdHawksEye(effects, 0.35)
    brdRepertoire(effects, player)
    return effects
end
