-- FATE 227 (Middle La Noscea): fifteen enemies to defeat, with three guards on the players' side.
--
-- From Bob's Chronofoil captures e0ec7ded (2026-12-27), 60bb0f75, 1f510529 (its end, completed), 0851b445 (its beginning)
-- and ea704111. Numbers only. Drop-in layer FATE_00227, timelines FateEnemy_338 and FateGuard_1152;
-- `server/fate_cast.rs` does the rest.
BNPC_CALLER = 4101491
BNPC_GUARD = 4101479
BNPC_ENEMY = 4101455

function onSetup(fate)
    -- He runs for the guards, comes back with them and stands by; when it's over he walks off.
    fate:own_side({ BNPC_CALLER }, {
        stands_by = true,
        comes = 0.3,
        steps = {
            { at = 0.2, walk = { { 23.1, 43.5, 128.1 } } },
            { at = 18.0, walk = { { 33.2, 44.5, 139.4 }, { 60.6, 45.9, 145.3 }, { 72.1, 46.6, 131.4 } } },
            { since = "ends", at = 8.0, speed = 2.0, leaves = true, walk = {
                { 47.7, 45.4, 140.9 }, { 19.1, 43.3, 139.5 }, { 3.9, 42.4, 133.1 },
            } },
        },
    })
    -- One that falls is followed by another 0.3 to 0.4 s after its Defeated (twice.)
    fate:own_side({ BNPC_GUARD, BNPC_GUARD, BNPC_GUARD }, {
        since = "begins",
        comes = 0.3,
        scatter = 3,
        replaced = 0.4,
        posts = { { 71.8, 46.6, 120.0 }, { 71.9, 46.4, 113.2 }, { 63.1, 46.4, 135.5 } },
        steps = {
            { at = 5.3, walk = { { 18.4, 43.3, 139.4 }, { 21.7, 43.4, 139.1 }, { 66.6, 46.8, 127.5 } } },
        },
    })
    -- In threes: three more with the first defeated, the fourth, the seventh and the tenth.
    fate:defeat_enemies(15, { BNPC_ENEMY, BNPC_ENEMY, BNPC_ENEMY }, 0, {
        first = 0.3,
        after = { 0.1, 0.5 },
        with_each = { 3, 0, 0 },
        spots = {
            { 77.0, 52.9, 207.8 }, { 79.7, 55.9, 220.1 }, { 72.4, 54.9, 217.2 }, { 70.5, 57.8, 238.6 },
            { 76.5, 58.0, 235.9 }, { 56.5, 55.2, 221.8 }, { 72.9, 55.2, 218.5 }, { 82.8, 57.2, 226.4 },
            { 85.3, 57.0, 224.0 }, { 78.5, 56.6, 223.8 }, { 76.0, 56.4, 223.5 }, { 76.7, 55.0, 216.5 },
        },
        way = { { 80.7, 46.0, 142.0 } },
        speed = 3.0,
        goes_for = "own_side",
    })
end
