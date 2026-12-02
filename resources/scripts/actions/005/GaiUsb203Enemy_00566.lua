-- Quest 834's enemy (BNpcBase 2189, layout 4293258): a 2.2 s cast on its target (not interruptible), first 8.4 s
-- after it came out and about every 10.9 s after: 280-296 magic damage to the player, a level 52 Paladin (Bob's
-- Chronofoil capture 1277d60a, 2026-12-02, `questkit chronofoil --battle 0.3`; one of the five missed). Its
-- timeline's `recorded_amounts` scales the hit.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end
