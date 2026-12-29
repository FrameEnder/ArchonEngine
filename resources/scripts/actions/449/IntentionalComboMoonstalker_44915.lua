-- Intentional Combo: Moonstalker: a Beastmaster's combo lands (`server/instinct.rs` works out its potency), as unique
-- damage.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_UNIQUE, physicalDamage(player, player:gauge("combo_potency")))

    return effects
end
