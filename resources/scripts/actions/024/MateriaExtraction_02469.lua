-- Materia extraction (action 2469, ActionCategory 14 with casting a glamour, 2471, and dyeing, 2472): the client names
-- the gear with ClientTrigger 437 (its container and slot) and uses this in the same moment. Retail's ActionEffect
-- came at once with effect 61 (nothing in it) and the combo effect every action has, and the materia 2.35 to 2.40 s
-- after (Bob's Chronofoil capture abdc2c14 of 2026-12-05, three extractions; docs/src/fork/spiritbond.md.)
function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:item_work()
    effects:execute_combo(0)
    player:begin_materia_extraction()
    return effects
end
