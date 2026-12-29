-- Holy Spirit (Lv. 64): 400, 500 under Divine Might, 700 under Requiescat (Divine Might first); heals the Paladin 400 from 84.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 400 }, { 84, 350 }, { 1, 300 } })
    local potency_2 = tierPotency(player, { { 94, 500 }, { 84, 450 }, { 1, 400 } })
    local potency_3 = tierPotency(player, { { 94, 700 }, { 84, 650 }, { 1, 600 } })
    local amount = magicalDamage(player, pldMagicPotency(effects, player, potency, potency_2, potency_3))
    effects:damage(DAMAGE_TYPE_MAGIC, amount)
    pldSpellHeal(effects, player)

    return effects
end
