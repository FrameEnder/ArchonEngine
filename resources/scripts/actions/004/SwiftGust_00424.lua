-- An NPC's action on itself: status 31 for 15 s, and no damage. Legacy of Allag (quest 1709)'s fourth enemy (BNpcBase
-- 9490) used it once, 15.7 s into its fight: the result's one effect is the status (Bob's Chronofoil capture 9e8505e7
-- of 2026-12-08; `questkit chronofoil --statuses --npcs`.) Until then this did damage of a potency of 100, a guess
-- from when Quzal Huatotl's timeline was written (it uses it 16 s in; its recording has no amount for it.)
function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(31, 0, 15.0)

    return effects
end
