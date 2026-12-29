-- Holy Circle (Lv. 72): 100 round the Paladin, 250 under Divine Might, 350 under Requiescat; heals it 400 from 84.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, pldMagicPotency(effects, player, 100, 250, 350)))
    pldSpellHeal(effects, player)

    return effects
end
