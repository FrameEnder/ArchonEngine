-- Ultrasonics, familiar 19's Tempered Release: 450; accuracy down, a detrimental one off each of the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:gain_effect(28, 0, 21.0)
    effects:party_cleanse()

    return effects
end
