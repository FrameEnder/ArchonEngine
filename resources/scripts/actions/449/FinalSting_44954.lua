-- Final Sting, familiar 10's Tempered Release: 2,000 to 3,000 as its target's health goes down; and it leaves.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = 2000 + math.floor(1000 * (1 - player.target_health))
    effects:damage(DAMAGE_TYPE_PIERCING, physicalDamage(player, potency))

    return effects
end
