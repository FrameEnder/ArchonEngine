-- Magitek Ray, the Magitek Colossus's in Escape from Castrum Centri (quest battle 65, BNpcBase 2178): a 3 s cast on the
-- ground, 6 yalms round (the Action sheet's, with its omen), once in Bob's Kawari Recorder run of 2026-11-12, dodged:
-- how hard it hits isn't recorded, an attack's worth. The Reason Roaille's (quest battle 101, BNpcBase 3510) did 691 to
-- 932, and 1940 with its Boost (203), which it spends (`modifiers::boost`; Bob's Chronofoil captures of 2026-12-25.)
local POTENCY = 100
local BOOST = 203

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    if player:get_effect(BOOST) ~= nil then
        effects:consume_effect(BOOST)
    end

    return effects
end
