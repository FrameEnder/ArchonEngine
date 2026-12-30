-- FATE 487 (Coerthas Central Highlands): twelve enemies to defeat, with four guards on the players' side.
--
-- From Bob's Chronofoil captures d38c4cc8 (2026-12-30: from its third second to its end, completed) and e834e436 (the
-- guards' coming.) Numbers only. Drop-in layer FATE_00487, timelines FateEnemy_721, 722 and 723 and FateGuard_1668;
-- `server/fate_cast.rs` does the rest.
BNPC_LEADER = 4283973
BNPC_GUARD = 4283886
-- One layout brings out three kinds.
LAYOUT_ENEMY = 4283882
-- Their shouts in a fight.
CRIES = { 26, 27, 28, 29, 30, 31, 32, 33 }

function onSetup(fate)
    fate:own_side({ BNPC_LEADER }, {
        stands_by = true,
        comes = 0.4,
        steps = {
            { at = 1.7, speed = 2.0, walk = { { -34.3, 206.2, 438.7 } } },
            { since = "ends", at = 1.2, pose = 739 },
            { since = "ends", at = 6.6, pose = 696 },
            { since = "ends", at = 12.6, speed = 2.0, leaves = true, walk = { { -22.0, 208.0, 439.3 } } },
        },
    })
    -- They run in from the east as it begins. (Where they stood between two fights wasn't quite the same each time.)
    fate:own_side({ BNPC_GUARD, BNPC_GUARD, BNPC_GUARD, BNPC_GUARD }, {
        since = "begins",
        comes = 0.4,
        scatter = 6,
        together = true,
        cries = CRIES,
        posts = {
            { -83.8, 211.1, 431.1 }, { -78.3, 209.6, 439.7 }, { -83.3, 208.8, 455.4 }, { -80.6, 208.3, 455.3 },
        },
        steps = {
            { at = 5.3, walk = { { -68.2, 207.0, 439.5 } } },
            { since = "ends", at = 0.4, leaves = true, walk = { { -28.3, 207.3, 437.9 } } },
        },
    })
    fate:defeat_enemies(12, { { LAYOUT_ENEMY, 721 }, { LAYOUT_ENEMY, 722 }, { LAYOUT_ENEMY, 723 } }, 8, {
        first = 0.4,
        after = { 0.1, 0.5 },
        way = { { -157.0, 218.9, 432.1 }, { -127.7, 217.3, 426.4 }, { -118.5, 216.2, 429.0 } },
        out_of_reach = true,
        goes_for = "own_side",
    })
end
