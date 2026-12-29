-- An auto-attack of a Beastmaster's familiars: Bob's, at levels 3 and 4, did what 160 does with their master's stats
-- (his Chronofoil capture 65d51be7).

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, BST_FAMILIAR_AUTO_ATTACK))

    return effects
end
