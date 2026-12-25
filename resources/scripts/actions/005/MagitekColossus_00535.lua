-- Grand Strike, a magitek colossus's (The Reason Roaille, quest battle 101, BNpcBase 3510): a 1.2 s cast down a line 30
-- yalms long and 4 wide, right after the Boost (203) it gives itself with 538, which this spends (`modifiers::boost`:
-- 1615, 1722 and 2610, a critical hit, with it; Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of
-- 2026-12-25, never without.)
local POTENCY = 100
local BOOST = 203

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:consume_effect(BOOST)

    return effects
end
