-- The barge's knock on all eight as he comes back up at the barge's west or east north end, 2.18 s after his 1860 (one
-- of the four of BNpcBase 2765): the Knockback sheet's row 32, nothing else (retail's `1F 20 ...` on all eight, 13
-- times.) Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The Whorleater
-- (Hard)).
local KNOCKBACK = 32

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:knockback(KNOCKBACK)

    return effects
end
