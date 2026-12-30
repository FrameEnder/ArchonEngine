-- FATE 466 (Coerthas Central Highlands): fifteen enemies to defeat before they destroy the four objects they are after.
--
-- From Bob's Chronofoil capture d38c4cc8 (2026-12-30), the whole FATE, completed; that it fails with the last of the
-- four gone is read from three runs nobody was at, which failed 284, 299 and 305 s in (3c56e09f, 437f16e1, 21f967d2.)
-- Numbers only; lines are NpcYell rows. Drop-in layer FATE_00466, timelines FateEnemy_398, FateGuard_1668 and
-- FateObject_2104; `server/fate_cast.rs` does the rest.
BNPC_OBJECTS = { 4316839, 4316846, 4316847, 4316872 }
BNPC_CALLER = 4317030
BNPC_GUARDS = { 4331803, 4331802 }
BNPC_ENEMY = 4316976
-- Their shouts in a fight.
CRIES = { 26, 27, 28, 29, 30, 31, 32, 33 }

function onSetup(fate)
    fate:own_side(BNPC_OBJECTS, { kept_whole = true })
    -- He comes running, calls the player (21.2 s), says the enemies are there as they come, and runs home.
    fate:own_side({ BNPC_CALLER }, {
        stands_by = true,
        steps = {
            { at = 9.0, say = 1346 },
            { at = 9.3, walk = {
                { 193.1, 222.7, 353.0 }, { 219.2, 222.2, 338.3 }, { 224.3, 222.0, 329.0 }, { 225.3, 222.2, 314.7 },
            } },
            { at = 21.2, say = 1347 },
            { at = 21.3, pose = 713 },
            { since = "begins", at = 0.0, say = 1348 },
            { since = "begins", at = 0.1, pose = 689 },
            { since = "begins", at = 6.1, say = 1349 },
            { since = "begins", at = 6.4, leaves = true, walk = {
                { 224.0, 222.0, 331.3 }, { 217.5, 222.2, 339.4 }, { 192.2, 223.0, 355.4 }, { 183.9, 223.6, 364.6 },
            } },
        },
    })
    fate:own_side(BNPC_GUARDS, {
        since = "begins",
        comes = 10.1,
        cries = CRIES,
        posts = { { 227.1, 222.5, 307.3 }, { 226.4, 222.4, 311.1 } },
        steps = {
            { at = 5.0, say = 1350 },
            { at = 5.3, walk = { { 220.1, 222.4, 334.5 }, { 222.2, 222.1, 327.6 } } },
            { since = "ends", at = 0.0, say = 1351 },
            { since = "ends", at = 0.4, leaves = true, walk = { { 220.9, 222.0, 333.7 }, { 204.2, 222.1, 340.5 } } },
        },
    })
    -- Three at first; with the third defeated three more, with the fourth one, and so again. Each goes for one of the
    -- objects, from where it comes, until someone draws it off.
    fate:defeat_enemies(15, { BNPC_ENEMY, BNPC_ENEMY, BNPC_ENEMY }, 8, {
        first = 0.4,
        after = { 0.1, 0.5 },
        with_each = { 0, 0, 3, 1 },
        goes_for = "kept_whole",
    })
end
