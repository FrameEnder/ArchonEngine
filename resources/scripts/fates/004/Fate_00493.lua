-- FATE 493 (Coerthas Central Highlands): one enemy to defeat.
--
-- From Bob's Chronofoil capture 7ec954a9 (2026-12-30), fought by him and one other: its one enemy is BNpcBase 2160,
-- level 40, 16138 HP, layout 4308046 (drop-in layer FATE_00493, timeline Fate493Boss_2160); the FATE's progress was the
-- share of its health taken, and it ended as FATE 586 does. `fate:spawn_boss` does all of that (server/fate.rs.)
BNPC_BOSS = 4308046

function onSetup(fate)
    fate:spawn_boss(BNPC_BOSS)
end
