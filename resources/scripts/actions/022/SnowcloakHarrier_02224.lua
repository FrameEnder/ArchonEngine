-- Dragon's Blood: Snowcloak's harriers' (BNpcBase 3361) 7.7 s cast on themselves, nothing in its effect list;
-- content/cfc_27.lua has one that finishes it back as an aevis.
-- From Bob's Chronofoil capture 44b21690 (2026-12-21, visit 0.4: Snowcloak, territory 1062, one run with Duty
-- Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heard()

    return effects
end
