-- FATE 487's enemies' (BNpcBases 722 and 723) 2.2 s cast round themselves: 357 to 384 to the FATE's guards, magic. From
-- Bob's Chronofoil capture d38c4cc8 (2026-12-30). Its area and cast are the Action sheet's; the timelines'
-- `recorded_amounts` scale it.
local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end
