-- FATE 555 (Southern Thanalan): fifteen enemies to defeat. The Rise and Fall of Gentlemen (quest 1204) wants it
-- completed (its FATE0).
--
-- From Bob's Chronofoil capture 76e7c0c8 (2026-12-19), the FATE run twice with Bob alone on it: failed with fourteen
-- defeated when its 900 s were up, begun again 387 s after that, and completed. Both times five enemies stood at
-- once, 3.1 s after it began (BNpcName 2332, level 43, 1891 HP: two of layout 4492735 and one of 4492745, BNpcBase
-- 2390; two of 4492739, BNpcBase 2391; drop-in layer FATE_00555, timelines Fate555_2390 and Fate555_2391), and each
-- one defeated was followed 5.2 s after its Defeated by another of its layout until fifteen had come. Its progress was
-- the share of the fifteen defeated. `fate:defeat_enemies` does all of that (server/fate.rs.)
TOTAL = 15
STANDING = { 4492735, 4492735, 4492739, 4492739, 4492745 }
-- How far from the middle of its layout's spawns one came: 9.1 yalms at most for 4492739 (15 of them), 9.3 for
-- 4492735 (8).
SCATTER = 9
-- (It began again 387 s after it failed: it has a group of FATEs to itself, resources/data/fate_groups.json.)

function onSetup(fate)
    fate:defeat_enemies(TOTAL, STANDING, SCATTER)
end
