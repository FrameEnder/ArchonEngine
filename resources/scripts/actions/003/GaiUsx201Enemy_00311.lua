-- An NPC's action on itself (a 1.2 s cast): status 197 for 20 s. Legacy of Allag (quest 1709)'s third enemy (BNpcBase
-- 9489) used it once, 4.0 s into its fight: the result's one effect is the status (Bob's Chronofoil capture 9e8505e7
-- of 2026-12-08; `questkit chronofoil --statuses --npcs`.) What the status does isn't known.
function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(197, 0, 20.0)

    return effects
end
