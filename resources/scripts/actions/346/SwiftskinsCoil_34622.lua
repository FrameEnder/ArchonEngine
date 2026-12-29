-- Swiftskins Coil (Lv. 65): 630 (680 from the rear); Swiftscaled and Swiftskin's Venom (30 s); 5 Serpent
-- Offerings from 90.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    vprDamage(effects, player, (sidedPotency(player, 630, 630, "rear", 50)))
    effects:gain_effect_self(VPR_EFFECT_SWIFTSCALED, 0, 40.0, -15)
    effects:gain_effect_self(VPR_EFFECT_SWIFTSKINS_VENOM, 0, 30.0)
    vprOfferings(effects, player, 5)

    return effects
end
