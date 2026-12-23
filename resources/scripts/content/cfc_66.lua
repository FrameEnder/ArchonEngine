-- Thornmarch (Hard) (ContentFinderCondition 66, InstanceContent 20011, territory 1067, director 0x80034E2B): a trial
-- for a full party of eight (two tanks, two healers, four damage dealers), level 50.
--
-- Two retail runs: Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: a level 50 Summoner with seven other
-- players, the king falling 137.1 s after he came) and Connor's af05916c (visit 0.46: a level 50 White Mage with
-- seven, 110.0 s); `questkit chronofoil --battle` and the visits' packets. Numbers only. Both were won in one go.
-- Gone over against both again on 2026-12-04, call by call (docs/src/fork/dungeons.md has what that changed.)
-- Its ShortCode isn't known without the game's sheets, hence the file's name.
--
-- Who's there (drop-in `territory_1067.json`, all the director's): seven moogles (bases 14620 to 14626, BNpcNames
-- 718 to 724, 25760 HP each) round the middle from the start, the first to be seen and fought, the other six unseen
-- and untargetable (display flags 393224) until their wave; twelve helpers (base 9020, layout 9135968) in the middle;
-- the king (base 14627, BNpcName 725, 335016 HP) once the seven have fallen.
--
-- The seven, in four waves (seconds from the duty's beginning):
--   * 2.0: all nineteen in the fight (ToggleWeapon, SetBattle), talk 33804, and 14620 goes for the nearest of the
--     party, as each later one does when it's shown (`goFor`). Each wave comes the moment the one before has all fallen
--     (14.6, 39.6 and 62.9 s in): SetTargetable, its lines (NpcYell), the director's 0x80000002 with the count of waves
--     fallen, ActionTimeline 4561 0.09 s later; 14621 and 14623, then 14622 and 14625, then 14624 and 14626.
--   * What each does is its timeline's (`ThornmarchHardMoogle_<base>.json`); round them, the director's: the helpers'
--     29192 on each of the party 1.07 s after 14623's 29191 lands (4.07 s after it begins), and the four towers 1.1 s
--     after 14624's 29193 lands (map effects 8 to 11, north, east, south and west of the middle, 10 yalms out; a
--     helper's 29194 on whoever stands in each 8.05 s later.) Each helper casts under the name of whom it casts for
--     (`Dungeon:castsFor`.)
--   * Each lies where it falls (Kill, Defeated and untargetable 2.05 s later: `director:lie_fallen`.) As the last
--     falls (91.2): talk 33805 and the director's music 1. 8.1 s later all seven are up, whole and untargetable, and
--     walk home; 11.1 s: talk 33806 and music 179, ActionTimeline 2508 on six and 2509 on 14624 (again 2.15 s later);
--     14.1 s: 14626's line 1982; 18.4 s: the king, in the middle.
--
-- The king, on one clock from his coming (`KING_CLOCK`; retail's fell 137.1 s into it): shown 0.76 s in (Appear with
-- 142), talk 33803 and his 29217 at 4.8, targetable at 5.8, talk 33807 and the seven hidden (ActionTimeline 7737) at
-- 13.8, his first auto-attack at 17.8. Then three times he walks to a spot, says a line and casts (29188, 29189,
-- 29190), and 1.5 s after it lands some of the seven are put on their spots, shown (4561), cast and are hidden again
-- (7737) 2.1 s after their cast lands:
--   * 22.9, from (0, -8): 14626's 29207 from the middle (event object 2002791 there for 18.1 s after: whoever is in
--     it is poisoned, status 3082) and 14623's 29191 with the helpers' 29192; his own 29203 with a helper's 29204 on
--     one of the party, and 29210;
--   * 72.1, from (0, -12): his 29196 round himself, 14621's 29197 from the south-west and 14620's from the
--     south-east, 2.5 s apart in an order that differs each time (`theRounds`), 14625's 29213 from the middle; his
--     29205 with a helper's 29206 on the second
--     he hates (the other tank), and 29210;
--   * 126.6, from the middle: 14624 and 14622 put 5 yalms east and west, 8 north. He fell 4.1 s later.
--
-- Checked on 2026-12-05 against The Scrub's guide (youtube.com/watch?v=3GX13CrTEHg, Bob's transcript) and Boss Mod's
-- module (BossMod.Modules/RealmReborn/Trial/T14ThornmarchH): they name what neither run reached, the third call's
-- towers with the king's comets and 14622's three rings, then a stack, a line at someone, a hit on his target and
-- 29210 twice, and the three calls again. Those are here as they describe them, at guessed times (`KING_CLOCK`.)
--
-- Not known from either run, so guessed or left out (also in `known-issues.md`): when anything after the third
-- call's two are brought comes, and what it takes; a moogle's casts after its first where it fell before a second
-- (its timeline says which); a tower nobody stands in (Boss Mod's 29195 on everyone); a wipe (everything as at the
-- start, and the first moogle 2 s after the duty begins again.)

-- Written with the dungeon framework (content/lib/Dungeon.lua, loaded first) for its party, clock and helpers; the
-- seven and their king aren't a framework boss (nothing pulls them: the fight begins by itself.)

-- Which way players face as they come in: north, at the seven (all eight players' spawns in the capture, 3.139 at
-- (0.1, 0, 14.9); the capturing player's first position update came too late to say.)
ENTRANCE_ROTATION = 3.1416

MOOGLES = { 9135959, 9135958, 9135957, 9135956, 9135955, 9135954, 9135953 } -- bases 14620 to 14626
M_14620, M_14621, M_14622, M_14623, M_14624, M_14625, M_14626 = 9135959, 9135958, 9135957, 9135956, 9135955, 9135954,
    9135953
KING = 9135952
HELPER = 9135968
HELPER_COUNT = 12

FLOOR = 0.0
MIDDLE = { x = 0.0, y = 0.0, z = 0.0 }
-- Where each stands at the start, and walks back to once up again.
HOME = {
    [M_14620] = { 0.0, -6.0 }, [M_14621] = { -6.0, 3.0 }, [M_14622] = { 0.0, 6.0 }, [M_14623] = { 6.0, 3.0 },
    [M_14624] = { 6.0, -3.0 }, [M_14625] = { 0.0, 0.0 }, [M_14626] = { -6.0, -3.0 },
}
NAME = { [M_14620] = 718, [M_14621] = 719, [M_14622] = 720, [M_14623] = 721, [M_14624] = 722, [M_14625] = 723,
         [M_14626] = 724 }
NAME_KING = 725
NAME_UNSEEN = 11461

-- The waves, each one's lines as it comes and as it falls (NpcYell.)
WAVES = { { M_14620 }, { M_14621, M_14623 }, { M_14622, M_14625 }, { M_14624, M_14626 } }
LINE_COMES = { [M_14621] = 1950, [M_14623] = 1960, [M_14622] = 1955, [M_14625] = 1973, [M_14624] = 1965,
               [M_14626] = 1978 }
LINE_FALLS = { [M_14620] = 1947, [M_14621] = 1952, [M_14623] = 1962, [M_14622] = 1957, [M_14625] = 1975,
               [M_14624] = 1967, [M_14626] = 1980 }
-- 2.0 and 2.4 s after the duty began in the two runs.
FIRST_GOES_AFTER = 2.2
TALK_FIRST = 33804
TALK_FIRST_MS = 5000
-- The director's count of waves fallen (ActorControlSelf 109 with 0x80000002.)
COMMAND_WAVES = 0x80000002
TIMELINE_SHOWN = 4561
TIMELINE_HIDDEN = 7737
SHOWN_AFTER = 0.09
-- Untargetable with its Defeated, 2.05 s after it falls.
UNTARGETABLE_AFTER = 2.05

-- From the last moogle's fall.
TALK_ALL_FALLEN = 33805
BGM_ALL_FALLEN = 1
UP_AFTER = 8.1
TALK_KING_NEAR = 33806
BGM_KING = 179
-- 10.35 and 11.14 s after the last fell in the two runs (3.1 s after each: ActorControl 81 `[0]` on all seven, and
-- 8.1 s: all up); what follows was the same from it in both.
KING_NEAR_AFTER = 10.75
CONTROL_AFTER_FALL = 81
CONTROL_AFTER_FALL_AFTER = 3.1
TIMELINE_CHEER = 2508
TIMELINE_CHEER_14624 = 2509
CHEER_AFTER = KING_NEAR_AFTER + 0.13
CHEER_AGAIN_AFTER = KING_NEAR_AFTER + 2.28
LINE_KING_NEAR = 1982
LINE_KING_NEAR_AFTER = KING_NEAR_AFTER + 3.04
KING_COMES_AFTER = KING_NEAR_AFTER + 7.35
WALK = 90 -- ActorMove's speed byte, retail's for their way home

-- The helpers' round the seven's casts.
ACTION_SPREAD_CALL = 29191
ACTION_SPREAD = 29192
-- From 29191's beginning: 4.06 and 4.07 s all four times (its 2.7 s cast lands 3.0 s in, and 1.07 s; 3.77 until
-- 2026-12-04, the cast's own time counted for the landing.)
SPREAD_AFTER = 4.07
LOCKON_SPREAD = 311
ACTION_TOWERS_CALL = 29193
ACTION_TOWER = 29194
ACTION_TOWER_EMPTY = 29195
TOWERS_AFTER = 4.1 -- from 29193's beginning: its 3.0 s to the landing, and 1.1 s
TOWERS_FOR = 8.05
-- With their king they stand twice as long: 16 s for every set after the first, by Boss Mod's module (never seen in
-- the two runs.)
TOWERS_FOR_KING = 16.0
TALK_TOWERS = 33809
TALK_TOWERS_MS = 7000
TOWER_RADIUS = 5.0
-- Map effects 8 to 11 (and 0 to 3 with them as they come), { index, x, z }.
TOWERS = { { 8, 0.0, -10.0 }, { 9, 10.0, 0.0 }, { 10, 0.0, 10.0 }, { 11, -10.0, 0.0 } }
-- { timeline, state }: as they come (0 to 3: 1, 4), someone in one, no one in it, gone 0.09 s before 29194.
TOWER_COMES = { 2, 1 }
TOWER_COMES_OTHER = { 1, 4 }
TOWER_STOOD_IN = { 32, 16 }
TOWER_EMPTY = { 64, 1 }
TOWER_GONE = { 8, 4 }
-- With 8 to 11 gone as the one that called them falls before they land (Connor's run, 5.1 s after they came): 0 to
-- 3 to this, and no 29194.
TOWER_GONE_OTHER = { 2, 4 }
-- 14622 heals itself once its health is under a fifth: line 13786 and 29212 (2.7 s: 3369), 0.4 s after it fell
-- to 19.996 % in Connor's run; in Bob's it fell from 20.05 % to nothing in 2.4 s without one.
-- 14622's 29212 heals one of its wave, itself or 14625, when it's under a fifth of its health: itself in Connor's
-- run (5151 of 25760), 14625 in the run Boss Mod's module was made from (its action list has the cast on 14625); "can
-- also cast Pom Cure which can heal the moogle it casts on" in The Scrub's guide. Once for each here (it was seen
-- once in a wave.)
ACTION_HEAL = 29212
LINE_HEAL = 13786
HEAL_UNDER = 20
HEALS = { M_14622, M_14625 }
-- Two of the party to each tower, by role (the player goes where they like.)
TOWER_SPOTS = { tank = { 0.0, -10.0 }, healer = { 0.0, 10.0 }, melee = { 10.0, 0.0 }, ranged = { -10.0, 0.0 },
                dps = { 10.0, 0.0 }, dps2 = { -10.0, 0.0 } }
-- With their king (the third call) 14622's rings come from the middle while they're stood in, the first 10 yalms
-- round it landing as they do and the next (10 to 20) 2 s after: the outer half of each tower, out of the first, and
-- in once it has gone off (the guide: "stand outside the first central AoE until that inside AoE goes off and move
-- into it".) The bots keep a cue's spot through what lands after it's over (`dodge::authored_spot`.)
TOWER_SPOTS_KING = { tank = { 0.0, -12.5 }, healer = { 0.0, 12.5 }, melee = { 12.5, 0.0 }, ranged = { -12.5, 0.0 },
                     dps = { 12.5, 0.0 }, dps2 = { -12.5, 0.0 } }

-- The king's own.
ACTION_ALL = 29217
ACTION_RAIDWIDE = 29210
ACTION_STACK_CALL = 29203
ACTION_STACK = 29204
STACK_AFTER = 4.16 -- from 29203's beginning: its 3.0 s, and 1.16 s
STACK_FOR = 5.9
LOCKON_STACK = 93
ACTION_TANKS_CALL = 29205
ACTION_TANKS = 29206
LOCKON_TANKS = 259
ACTION_ROUND_KING = 29196
ACTION_ROUND_MOOGLE = 29197
ACTION_POOL = 29207
ACTION_BREATH = 29213
ACTION_MOOGLE_ALL = 29211
EOBJ_POOL = 2002791
EOBJ_POOL_ARGS = 0x00500003
EOBJ_POOL_FLAGS = 5
POOL_AFTER = 5.8 -- from 29207's beginning: its 5.0 s, and 0.8 s
POOL_FOR = 18.1
-- Hidden (ActorControl 106 `[7]`) 14.83 s after it came in both runs, 3.26 s before it was deleted.
POOL_HIDDEN_AFTER = 14.83
-- Whoever is in it is poisoned: status 3082 for 15 s from no one (the status list's source 0xE0000000, no action),
-- 457 to 501 every 3 s to a Monk and a tank alike, five times, in Bob's run (gained 3.2 and 3.9 s after it came by
-- the two who were within 8 yalms of its middle then; one who ran through it 0.4 to 2.8 s after it came there, and
-- Connor's two who did 0.5 to 2.1 s after and after it was hidden, got nothing.) So: from 3.0 s after it comes until
-- it's hidden, 8 yalms round it (29207's area, and Boss Mod's for it.)
POOL_STATUS = 3082
POOL_STATUS_FOR = 15.0
POOL_STATUS_TICK = 470
POOL_HARMS_AFTER = 3.0
POOL_STATUS_AGAIN = 3.0
POOL_RADIUS = 8.0
APPEAR_TIMELINE = 142
APPEAR_AFTER = 0.76
-- Yalms a second to his spot: his cast began 1.78 s after his line from the middle to (0, -8) in both runs, and
-- 0.84 and 1.34 s after it for (0, -12) from where each party had him.
KING_RUN = 4.5
KING_WALK_LEAST = 0.8
-- The three round casts (the king's 29196 from (0, -12), 14621's 29197 from the south-west and 14620's from the
-- south-east: 8.7 s, 20 yalms round each), one every 2.5 s in an order that differs from run to run: the king's,
-- 14621's, 14620's (Bob's capture a6893e03, Connor's af05916c), the king's, 14620's, 14621's (Bob's 9e8505e7) and
-- 14620's, the king's, 14621's (Bob's fbdfa5cc, 2026-12-08: until then the first order was the script's every
-- time.) Each says its line (13781, 13783, 13782) 0.09 s before its cast, and each of the two is hidden 11.1 s after
-- its cast began (four runs: 11.1 each time.) Three of the six orders were seen; here it's any of the six.
ROUND_EVERY = 2.5
ROUND_LINE = { king = 13781, [M_14621] = 13783, [M_14620] = 13782 }
ROUND_CAST_AFTER_LINE = 0.09
ROUND_HIDDEN_AFTER = 11.12
ROUND_CAST = 8.7
-- Where the party's bots stand: the south edge is out of the king's whenever it lands (20 yalms from (0, -12) ends
-- at z 8), so only the two's matter. West of the middle there is out of the south-east one's and east of it out of
-- the south-west one's (20.4 yalms each), 11 yalms apart: at the one out of whichever of the two casts first until
-- that lands, then the other. Fbdfa5cc's party did the same along that edge (its player at (-3, 20) as 14620's
-- landed and (16, 10) as 14621's did); the two runs with the king first had seven of eight at the east edge and then
-- by the king, which only works in that order.
ROUND_SPOT_OUT_OF = { [M_14620] = { -5.5, 19.5 }, [M_14621] = { 5.5, 19.5 } }

CUTSCENE_END = 402
CUTSCENE_END_PARAMS = { 1, 18, 0, 0 }
-- The coffer as he falls (SpawnTreasure 0.09 and 0.13 s after the closing scene began: Treasure 228, layout 4377981,
-- 12.9 yalms north of the middle; the server puts it where its layout object is), and the two items each run's
-- held (Bob's, then Connor's.)
COFFER = 228
-- (The other fourteen: the rest of the item level 75 weapons the wiki lists for the Mogpon Coffer, 36138, and the
-- conjurer's wand it says the coffer leaves out; each with the coffer, as both runs' were. Not recorded.)
LOOT = { [COFFER] = { { 2208, 36138 }, { 1742, 36138 }, { 1672, 36138 }, { 1812, 36138 }, { 10446, 36138 },
                      { 1881, 36138 }, { 20368, 36138 }, { 9229, 36138 }, { 1951, 36138 }, { 10508, 36138 },
                      { 2137, 36138 }, { 2207, 36138 }, { 20369, 36138 }, { 1992, 36138 }, { 14890, 36138 },
                      { 10570, 36138 } } }

-- The king's clock: { seconds from his coming, what, ... }.
--   "talk", text, ms     "king", action     "yell", layout, line     "hide", layout     "fn", name
--   "cast", layout, action, facing someone
--   "bring", { { layout, x, z }... }, { { layout, line }... }
--   "call", talk, x, z, rows: his line, his walk to the spot, and the rows from his cast's beginning as he gets
--     there (the same from it in both runs, whatever his walk took.)
-- `again`: the row comes again every `KING_AGAIN` after it.
-- 15.1 s after a call's last 29210 began the next call's line came, both times: the first call again that long after
-- the third's (with a second's walk.)
KING_AGAIN = 188.25

-- After the third call (never seen: Bob's king fell 4.1 s after its two were brought, Connor's before it). What comes
-- is The Scrub's guide's (youtube.com/watch?v=3GX13CrTEHg: "this time some players will get an AoE tracking them for
-- three small AoEs", "several sized circular AoEs from the middle of the arena... stand outside the first central
-- AoE until that inside AoE goes off and move into it", "a stack marker followed by the King casting a straight line
-- AoE at a random player, then a tankbuster and several roomwide AoEs. Mechanics will repeat from here") and Boss
-- Mod's module's (which action is which, their casts and areas, three comets, the towers' 16 s); the Action sheet
-- has the same areas. When each comes is a guess, laid out as the first two calls were.
ACTION_COMET_CALL = 29198 -- the king's, 3.0 s
ACTION_COMET = 29199 -- a helper's, 3.0 s, 6 yalms round where someone stood
COMET_CAST = 3.0
COMETS = 3
COMET_ON = 2 -- how many of the party each time (a guess: "some players")
COMET_AFTER = 4.1 -- from 29198's beginning, as the towers after 29193
-- A second apart (Bob, 2026-12-05, of retail's: "it should drop 3 AOE's delayed by a second that follow a
-- player/bot dropping where they stood when it was activated on them"; 2.5 s here before.)
COMET_EVERY = 1.0
-- The marker over each of the two as his 29198 begins (Bob's mark of 2026-12-05: "the AOE tracking marker doesn't
-- seem to be on any bot or player"; none was sent.) No retail capture has it: Lockon 197 is the sheet's
-- tracking_lockon01i, its marker for an attack that follows someone.
LOCKON_COMET = 197
-- Where a bot the comets follow takes them (`director:member_position`): from one spot by the wall between two
-- towers to another, running all the while they're placed (a second apart, each where it stands as it begins), so
-- each lands behind it. Both spots, and the straight run between them, 7.2 yalms or more from whoever stands in a
-- tower's outer half (a comet is 6 round, and a body.) { yalms from the middle, degrees round it from, to }, one
-- row for each of the two. No retail party is recorded at it: it's what the guide's "an AoE tracking them" asks.
COMET_BAIT_OUT = 18.5
COMET_BAITS = { { 15.0, 75.0 }, { 195.0, 255.0 } }
ACTION_STONE_CALL = 29200 -- 14622's, 3.0 s
-- Helpers' from the middle, 5.0 s each: 10 yalms round it, then the ring from 10 to 20, then from 20 to 30.
ACTION_STONES = { 29201, 29202, 29619 }
STONE_AFTER = 4.1
STONE_EVERY = 2.0
ACTION_LINE = 29208 -- the king's, 3.0 s, 50 yalms long and 10 wide, at one of the party
ACTION_CHARGE = 29209 -- the king's, 5.0 s, on his target
KING_CLOCK = {
    { 4.75, "talk", 33803, 3000 },
    { 4.83, "king", ACTION_ALL },
    { 5.77, "fn", "kingTargetable" },
    { 13.78, "talk", 33807, 3000 },
    { 13.86, "fn", "hideSeven" },
    { 13.9, "fn", "kingFights" },
    -- The first: 14626 and 14623.
    { 22.95, "call", 33800, 0.0, -8.0, {
        { 0.0, "king", 29188 },
        { 5.45, "bring", { { M_14626, 0.0, 0.0 }, { M_14623, 5.0, 0.0 } }, { { M_14626, 13788 }, { M_14623, 1963 } } },
        { 10.41, "yell", M_14626, 1981 },
        { 10.50, "cast", M_14626, ACTION_POOL },
        { 13.13, "king", ACTION_STACK_CALL },
        { 17.60, "hide", M_14626 },
        { 21.53, "cast", M_14623, ACTION_SPREAD_CALL },
        { 32.29, "king", ACTION_RAIDWIDE },
        { 33.64, "hide", M_14623 },
    }, again = true },
    -- The second: 14620, 14621 and 14625.
    { 72.13, "call", 33801, 0.0, -12.0, {
        { 0.0, "king", 29189 },
        { 5.43, "bring", { { M_14620, 10.39, 6.0 }, { M_14621, -10.39, 6.0 }, { M_14625, 0.0, 0.1 } }, {} },
        -- (The king's round and the two's, in an order of that time's: `theRounds`.)
        { 10.06, "fn", "theRounds" },
        { 23.40, "yell", M_14625, 13787 },
        { 24.20, "cast", M_14625, ACTION_BREATH, true },
        { 28.37, "king", ACTION_TANKS_CALL },
        { 31.31, "hide", M_14625 },
        { 38.51, "king", ACTION_RAIDWIDE },
    }, again = true },
    -- The third: 14624 and 14622. Bob's king fell 4.1 s after they were brought (Connor's before the call): from
    -- their coming on it's the guide's and Boss Mod's, at guessed times (above.)
    { 126.60, "call", 33802, 0.0, 0.0, {
        { 0.0, "king", 29190 },
        { 5.47, "bring", { { M_14624, 5.0, -8.0 }, { M_14622, -5.0, -8.0 } }, { { M_14624, 13789 } } },
        { 10.5, "cast", M_14624, ACTION_TOWERS_CALL },
        { 13.1, "king", ACTION_COMET_CALL },
        { 15.6, "hide", M_14624 },
        { 21.5, "cast", M_14622, ACTION_STONE_CALL },
        { 28.6, "hide", M_14622 },
        { 36.0, "king", ACTION_STACK_CALL },
        { 46.5, "king", ACTION_LINE },
        { 52.0, "king", ACTION_CHARGE },
        { 60.0, "king", ACTION_RAIDWIDE },
        { 68.5, "king", ACTION_RAIDWIDE },
    }, again = true },
}

DUNGEON = Dungeon.new()
D = DUNGEON

-- "wait" (before the duty begins or after a wipe), "seven", "between" (the seven fallen, the king to come), "king",
-- "over".
part = "wait"
wave = 0
fallen = {}
moogle = {} -- layout -> actor ID
king = nil
helpers = {}
towers = nil
king_target = nil
king_second = nil
healed = {}
pool = nil

-- The party is whoever is in the arena (it's some 21 yalms round the middle; 30 here, to be sure of its edge.)
D.in_the_party = function(actor)
    return actor.x * actor.x + actor.z * actor.z <= 30.0 * 30.0
end

-- Nobody's line: retail's DirectorPopupMessage named no speaker (0) for 33804, 33806, 33809 and the king's three
-- calls (33800 to 33802) in both runs, only a BNpcName; 33805 came from 14620 and 33803 and 33807 from the king.
NOBODY = 0

function talk(director, speaker, name, text, ms)
    director:battle_talk(speaker, name, text, 0, ms)
end

function bringAll(director)
    part = "wait"
    wave = 0
    healed = {}
    pool = nil
    fallen = {}
    moogle = {}
    king = nil
    towers = nil
    for i, layout in ipairs(MOOGLES) do
        moogle[layout] = director:spawn_bnpc(layout) or layout
        director:lie_fallen(moogle[layout])
        -- None notices anyone by itself: each fights when its wave comes.
        director:set_notice(layout, false)
        if i > 1 then
            director:hold_bnpc(moogle[layout])
            director:set_targetable(moogle[layout], false, true)
        end
    end
    helpers = {}
    for i = 1, HELPER_COUNT do
        helpers[i] = director:spawn_bnpc(HELPER, MIDDLE.x, FLOOR, MIDDLE.z, 0.0) or HELPER
        director:hold_bnpc(helpers[i])
    end
    D.helpers = helpers
    D.next_helper = 0
end

CONTROL_WEAPON = 0
CONTROL_BATTLE = 4
function inTheFight(director, who)
    director:bnpc_control(who, CONTROL_WEAPON, { 1, 1 })
    director:bnpc_control(who, CONTROL_BATTLE, { 1 })
end

-- Whom a helper casts for (`Dungeon:castsFor`): one of the seven, or the king.
function whose(layout)
    if layout == KING then
        return { id = king, name = NAME_KING }
    end
    return { id = moogle[layout], name = NAME[layout] }
end

function begin(director)
    if part ~= "wait" then
        return
    end
    part = "seven"
    wave = 1
    -- All of them are in the fight from now, the six unseen and the helpers too: ToggleWeapon `[1, 1]` and SetBattle
    -- `[1]` on all nineteen 0.04 s before the talk in both runs (the first moogle's are the server's, as it goes for
    -- someone.)
    for i, layout in ipairs(MOOGLES) do
        if i > 1 then
            inTheFight(director, moogle[layout])
        end
    end
    for _, helper in ipairs(helpers) do
        inTheFight(director, helper)
    end
    talk(director, NOBODY, NAME[M_14620], TALK_FIRST, TALK_FIRST_MS)
    director:set_notice(M_14620, true)
    goFor(director, M_14620)
end

-- One of the seven goes for whoever of the party is nearest it, with the least enmity there is: its clock begins,
-- and the first to hit it has it. Retail's first went for the nearest in both runs (a tank running in, 13.8 and
-- 11.3 yalms off); each later one's first target came 0.27 to 0.66 s after it was shown and wasn't the fallen one's
-- (twelve in two runs: the nearest five times, the fifth and sixth nearest twice, both of a wave the same player three
-- times of six: whoever hit them first, it seems), while its casts kept time from its being shown to 0.02 s.
function goFor(director, layout)
    local at = D.info[layout]
    local x, z = HOME[layout][1], HOME[layout][2]
    if at ~= nil and at.x ~= nil then
        x, z = at.x, at.z
    end
    local nearest, least = nil, nil
    for _, member in ipairs(D.party) do
        local dx, dz = member.x - x, member.z - z
        local away = dx * dx + dz * dz
        if (member.hp == nil or member.hp > 0) and (least == nil or away < least) then
            nearest, least = member, away
        end
    end
    director:set_hate(layout, nearest and nearest.id or nil)
end

-- The next wave: targetable, its lines with the fallen one's, the count of waves fallen, shown 0.09 s later, and each
-- after whoever is nearest it (`goFor`; until 2026-12-04 they took the fallen one's enmity whole, and went for its
-- tank.)
function nextWave(director)
    wave = wave + 1
    local these = WAVES[wave]
    for _, layout in ipairs(these) do
        director:hold_bnpc(moogle[layout], false)
        director:set_targetable(moogle[layout], true)
        director:yell(layout, LINE_COMES[layout])
    end
    director:command(COMMAND_WAVES, { wave - 1 })
    D:after(SHOWN_AFTER, function(d)
        if part ~= "seven" then
            return
        end
        for _, layout in ipairs(these) do
            d:play_action_timeline(layout, TIMELINE_SHOWN)
            d:set_notice(layout, true)
            goFor(d, layout)
        end
    end)
end

function moogleFell(director, layout)
    fallen[layout] = true
    if layout == M_14624 then
        towersFall(director)
    end
    director:yell(layout, LINE_FALLS[layout])
    local who = moogle[layout]
    D:after(UNTARGETABLE_AFTER, function(d)
        d:set_targetable(who, false)
        d:hold_bnpc(who)
    end)
    for _, other in ipairs(WAVES[wave] or {}) do
        if not fallen[other] then
            return
        end
    end
    if wave < #WAVES then
        nextWave(director)
    else
        allFallen(director)
    end
end

-- The seven fallen: they get up, walk home and cheer, and the king comes.
function allFallen(director)
    part = "between"
    towers = nil
    director:party_positions(nil)
    talk(director, M_14620, NAME[M_14620], TALK_ALL_FALLEN, 3000)
    D:music(director, BGM_ALL_FALLEN)
    D:after(CONTROL_AFTER_FALL_AFTER, function(d)
        for _, layout in ipairs(MOOGLES) do
            d:bnpc_control(moogle[layout], CONTROL_AFTER_FALL, { 0 })
        end
    end)
    D:after(UP_AFTER, function(d)
        for _, layout in ipairs(MOOGLES) do
            d:raise_bnpc(moogle[layout])
            d:hold_bnpc(moogle[layout])
            d:set_targetable(moogle[layout], false)
            d:move_bnpc(moogle[layout], HOME[layout][1], FLOOR, HOME[layout][2], 0.0, WALK)
        end
    end)
    D:after(KING_NEAR_AFTER, function(d)
        talk(d, NOBODY, NAME_UNSEEN, TALK_KING_NEAR, 3000)
        D:music(d, BGM_KING)
    end)
    D:after(CHEER_AFTER, function(d)
        for _, layout in ipairs(MOOGLES) do
            d:play_action_timeline(layout, layout == M_14624 and TIMELINE_CHEER_14624 or TIMELINE_CHEER)
        end
    end)
    D:after(CHEER_AGAIN_AFTER, function(d)
        d:play_action_timeline(M_14624, TIMELINE_CHEER_14624)
    end)
    D:after(LINE_KING_NEAR_AFTER, function(d)
        d:yell(M_14626, LINE_KING_NEAR)
    end)
    D:after(KING_COMES_AFTER, bringKing)
end

function bringKing(director)
    if part ~= "between" then
        return
    end
    part = "king"
    king = director:spawn_bnpc(KING, MIDDLE.x, FLOOR, MIDDLE.z, 0.0) or KING
    -- He stands and casts until the seven are hidden: nobody's after him, and he after nobody, till then.
    director:hold_bnpc(king)
    director:set_targetable(king, false, true)
    director:appear_bnpc(king, APPEAR_TIMELINE, APPEAR_AFTER)
    kingClock(director, 0)
end

-- The clock's rows from now; those that come again, `KING_AGAIN` after each.
function kingClock(director, round)
    local rows = {}
    for _, row in ipairs(KING_CLOCK) do
        if round == 0 or row.again then
            rows[#rows + 1] = row
        end
    end
    D:schedule(director, rows, function() return part == "king" end, kingStep)
    D:after(KING_AGAIN, function(d)
        if part == "king" then
            kingClock(d, round + 1)
        end
    end)
end

function kingTargetable(director)
    director:set_targetable(king, true)
end

function hideSeven(director)
    for _, layout in ipairs(MOOGLES) do
        director:play_action_timeline(layout, TIMELINE_HIDDEN)
    end
end

-- He fights: after whoever the party's hits have him hate, or whoever he notices.
function kingFights(director)
    director:hold_bnpc(king, false)
    director:set_notice(KING, true)
end

-- One of the party who's standing.
function someoneOfTheParty()
    local standing = {}
    for _, member in ipairs(D.party) do
        if member.hp == nil or member.hp > 0 then
            standing[#standing + 1] = member
        end
    end
    if #standing == 0 then
        return nil
    end
    return standing[math.random(#standing)]
end

function facing(from_x, from_z, to)
    if to == nil then
        return 0.0
    end
    return math.atan(to.x - from_x, to.z - from_z)
end

moogle_at = {}
function kingStep(director, row)
    local what = row[2]
    if what == "talk" then
        talk(director, KING, NAME_KING, row[3], row[4])
    elseif what == "call" then
        talk(director, NOBODY, NAME_KING, row[3], 5000)
        local him = D.info[KING]
        local walk = KING_WALK_LEAST
        if him ~= nil and him.x ~= nil then
            local dx, dz = him.x - row[4], him.z - row[5]
            walk = math.max(walk, math.sqrt(dx * dx + dz * dz) / KING_RUN)
        end
        director:busy_bnpc(KING, walk + 0.2)
        director:sweep_bnpc(KING, row[4], FLOOR, row[5], KING_RUN, 0)
        local rows = {}
        for i, step in ipairs(row[6]) do
            rows[i] = { step[1] + walk, table.unpack(step, 2) }
        end
        D:schedule(director, rows, function() return part == "king" end, kingStep)
    elseif what == "king" then
        kingCasts(director, row[3])
    elseif what == "bring" then
        for _, one in ipairs(row[3]) do
            moogle_at[one[1]] = { x = one[2], z = one[3] }
            director:warp_bnpc(moogle[one[1]], one[2], FLOOR, one[3], 0.0)
        end
        for _, line in ipairs(row[4]) do
            director:yell(line[1], line[2])
        end
        local these = row[3]
        D:after(0.04, function(d)
            for _, one in ipairs(these) do
                d:play_action_timeline(one[1], TIMELINE_SHOWN)
            end
        end)
    elseif what == "yell" then
        director:yell(row[3], row[4])
    elseif what == "hide" then
        director:play_action_timeline(row[3], TIMELINE_HIDDEN)
    elseif what == "cast" then
        moogleCasts(director, row[3], row[4], row[5])
    elseif what == "fn" then
        _G[row[3]](director)
    end
end

function kingCasts(director, action)
    if action == ACTION_LINE then
        -- At one of the party.
        local whom = someoneOfTheParty()
        director:actor_use_action(king, action, whom and whom.id or nil)
        return
    elseif action == ACTION_CHARGE then
        director:actor_use_action(king, action, king_target)
        return
    end
    director:actor_use_action(king, action)
    if action == ACTION_COMET_CALL then
        comets(director)
    elseif action == ACTION_STACK_CALL then
        D:after(STACK_AFTER, stack)
    elseif action == ACTION_TANKS_CALL then
        -- On the second he hates (the other tank both times: 20 and 54 on his EnmityList to the first's 100, while
        -- his auto-attacks stayed on the first); on his target when there's no second.
        local whom = king_second or king_target
        local helper = D:helperAt(director, MIDDLE.x, FLOOR, MIDDLE.z)
        if helper ~= nil and whom ~= nil then
            D:castsFor(director, helper, whose(KING))
            director:actor_use_action(helper, ACTION_TANKS, whom)
            D:lockon(director, whom, LOCKON_TANKS)
        end
    end
end

-- The king's comets: three times, a second apart, a helper's 29199 where each of two of the party stands as it
-- begins (the same two, marked as his 29198 begins: "an AoE tracking them".)
function comets(director)
    -- (Different ones, while there are that many standing.)
    local seen, left = {}, {}
    for _, member in ipairs(D.party) do
        if member.hp == nil or member.hp > 0 then
            left[#left + 1] = member
        end
    end
    local chosen = {}
    for _ = 1, math.min(COMET_ON, #left) do
        chosen[#chosen + 1] = table.remove(left, math.random(#left))
    end
    -- Each to the run that begins nearer it (4.1 s to get there: 24 yalms at a run), not across the floor.
    if #chosen == 2 and baitFrom(chosen[1], 1) + baitFrom(chosen[2], 2)
        > baitFrom(chosen[1], 2) + baitFrom(chosen[2], 1) then
        chosen[1], chosen[2] = chosen[2], chosen[1]
    end
    for row, whom in ipairs(chosen) do
        seen[whom.id] = row
        D:lockon(director, whom.id, LOCKON_COMET)
        -- To where its run begins (a bot: a player goes where they like.)
        baitAt(director, whom.id, row, 1, COMET_AFTER)
    end
    for n = 1, COMETS do
        D:after(COMET_AFTER + (n - 1) * COMET_EVERY, function(d)
            for _, member in ipairs(D.party) do
                local row = seen[member.id]
                if row ~= nil and part == "king" and (member.hp == nil or member.hp > 0) then
                    if n == 1 then
                        -- Off along the wall till the last has landed.
                        baitAt(d, member.id, row, 2, (COMETS - 1) * COMET_EVERY + COMET_CAST + 0.3)
                    end
                    local helper = D:helperAt(d, member.x, member.y, member.z)
                    if helper ~= nil then
                        D:castsFor(d, helper, whose(KING))
                        d:actor_use_action(helper, ACTION_COMET)
                    end
                end
            end
        end)
    end
    -- The last landed: back to their towers.
    D:after(COMET_AFTER + (COMETS - 1) * COMET_EVERY + COMET_CAST + 0.3, function(d)
        for id in pairs(seen) do
            d:member_position(id)
        end
    end)
end

-- Where the `n`th end of the `row`th run is (x, z.)
function baitSpot(row, n)
    local angles = COMET_BAITS[(row - 1) % #COMET_BAITS + 1]
    local angle = math.rad(angles[n])
    return MIDDLE.x + math.sin(angle) * COMET_BAIT_OUT, MIDDLE.z + math.cos(angle) * COMET_BAIT_OUT
end

-- How far `member` is from where the `row`th run begins.
function baitFrom(member, row)
    local x, z = baitSpot(row, 1)
    return math.sqrt((member.x - x) ^ 2 + (member.z - z) ^ 2)
end

-- Sends the `row`th of those the comets follow to the `n`th end of its run.
function baitAt(director, id, row, n, seconds)
    local x, z = baitSpot(row, n)
    director:member_position(id, x, z, seconds)
end

-- 14622's stones: the helpers' three from the middle, the inner first.
function stones(director)
    for n, action in ipairs(ACTION_STONES) do
        D:after(STONE_AFTER + (n - 1) * STONE_EVERY, function(d)
            if part ~= "king" then
                return
            end
            local helper = D:helperAt(d, MIDDLE.x, FLOOR, MIDDLE.z)
            if helper ~= nil then
                D:castsFor(d, helper, whose(M_14622))
                d:actor_use_action(helper, action)
            end
        end)
    end
end

-- A helper's 29204 on one of the party, who all stand with them for it.
function stack(director)
    if part ~= "king" then
        return
    end
    local whom = someoneOfTheParty()
    local helper = D:helperAt(director, MIDDLE.x, FLOOR, MIDDLE.z)
    if whom == nil or helper == nil then
        return
    end
    D:castsFor(director, helper, whose(KING))
    director:actor_use_action(helper, ACTION_STACK, whom.id)
    D:lockon(director, whom.id, LOCKON_STACK)
    local spot = { whom.x, whom.z }
    director:party_positions({ tank = spot, healer = spot, melee = spot, ranged = spot, dps = spot, dps2 = spot },
        STACK_FOR)
end

-- The order of the three rounds this time: "king", and the two's layout IDs.
function roundsOrder()
    local left, order = { "king", M_14621, M_14620 }, {}
    while #left > 0 do
        order[#order + 1] = table.remove(left, math.random(#left))
    end
    return order
end

function theRounds(director)
    local order = roundsOrder()
    for slot, who in ipairs(order) do
        local function begin(d)
            if part ~= "king" then
                return
            end
            d:yell(who == "king" and KING or who, ROUND_LINE[who])
            D:after(ROUND_CAST_AFTER_LINE, function(d2)
                if part ~= "king" then
                    return
                end
                if who == "king" then
                    kingCasts(d2, ACTION_ROUND_KING)
                else
                    moogleCasts(d2, who, ACTION_ROUND_MOOGLE)
                    D:after(ROUND_HIDDEN_AFTER, function(d3)
                        if part == "king" then
                            d3:play_action_timeline(who, TIMELINE_HIDDEN)
                        end
                    end)
                end
            end)
        end
        if slot == 1 then
            begin(director)
        else
            D:after((slot - 1) * ROUND_EVERY, begin)
        end
    end
    awayFromTheRounds(director, order)
end

-- The bots out of each of the two's rounds as it lands (`ROUND_SPOT_OUT_OF`.)
function awayFromTheRounds(director, order)
    local first_slot, first, second
    for slot, who in ipairs(order) do
        if who ~= "king" then
            if first == nil then
                first, first_slot = who, slot
            else
                second = who
            end
        end
    end
    local function all(spot)
        return { tank = spot, healer = spot, melee = spot, ranged = spot, dps = spot, dps2 = spot }
    end
    -- Until the first of the two's has landed, then the rest of the time the last one's takes.
    local until_first = (first_slot - 1) * ROUND_EVERY + ROUND_CAST_AFTER_LINE + ROUND_CAST + 0.4
    local until_last = 2 * ROUND_EVERY + ROUND_CAST_AFTER_LINE + ROUND_CAST + 0.6
    director:party_positions(all(ROUND_SPOT_OUT_OF[first]), until_first)
    D:after(until_first, function(d)
        if part == "king" then
            d:party_positions(all(ROUND_SPOT_OUT_OF[second]), until_last - until_first)
        end
    end)
end

-- One of the seven casts with its king, from where it was put (facing someone for its 29213.)
function moogleCasts(director, layout, action, at_someone)
    local at = moogle_at[layout] or MIDDLE
    if at_someone then
        director:warp_bnpc(moogle[layout], at.x, FLOOR, at.z, facing(at.x, at.z, someoneOfTheParty()))
    end
    director:actor_use_action(moogle[layout], action)
    afterCast(director, action)
end

-- What the director does round a cast of the seven's, in their waves or with their king.
function afterCast(director, action)
    local during = part
    if action == ACTION_SPREAD_CALL then
        D:after(SPREAD_AFTER, function(d)
            if part == during then
                D:helpersOnEach(d, ACTION_SPREAD, FLOOR, { lockon = LOCKON_SPREAD, at = MIDDLE,
                                                           whose = whose(M_14623) })
            end
        end)
    elseif action == ACTION_TOWERS_CALL then
        D:after(TOWERS_AFTER, function(d)
            if part == during then
                if during == "king" then
                    bringTowers(d, TOWERS_FOR_KING, TOWER_SPOTS_KING)
                else
                    bringTowers(d, TOWERS_FOR, TOWER_SPOTS)
                end
            end
        end)
    elseif action == ACTION_STONE_CALL then
        stones(director)
    elseif action == ACTION_POOL then
        local at = moogle_at[M_14626] or MIDDLE
        -- The bots leave it, keep out of it and go round it (`dodge::Hazard`), from the cast on: out before it poisons.
        director:hazard(EOBJ_POOL, at.x, FLOOR, at.z, POOL_RADIUS, POOL_AFTER + POOL_HIDDEN_AFTER)
        D:after(POOL_AFTER, function(d)
            if part == during then
                d:spawn_eobj(EOBJ_POOL, { x = at.x, y = FLOOR, z = at.z }, EOBJ_POOL_ARGS, 0, EOBJ_POOL_FLAGS)
            end
        end)
        D:after(POOL_AFTER + POOL_HARMS_AFTER, function(d)
            if part == during then
                pool = { x = at.x, z = at.z, given = {} }
            end
        end)
        D:after(POOL_AFTER + POOL_HIDDEN_AFTER, function(d)
            pool = nil
            if part == during then
                d:hide_eobj(EOBJ_POOL)
            end
        end)
        D:after(POOL_AFTER + POOL_FOR, function(d)
            d:delete_eobj(EOBJ_POOL)
        end)
    end
end

-- The pool poisons whoever of the party is in it (`POOL_STATUS`), and again every 3 s they stay (a guess: neither of
-- retail's two stayed.)
function poolHarms(director)
    if pool == nil or part ~= "king" then
        return
    end
    local now = D.now or 0
    for _, member in ipairs(D.party) do
        local last = pool.given[member.id]
        if (member.hp == nil or member.hp > 0) and Dungeon.within(member, pool, POOL_RADIUS)
            and (last == nil or now - last >= POOL_STATUS_AGAIN) then
            pool.given[member.id] = now
            director:gain_effect(member.id, POOL_STATUS, 0, POOL_STATUS_FOR, POOL_STATUS_TICK)
        end
    end
end

-- The four towers: there for 8.05 s (16 s with their king), each showing whether someone stands in it; then a
-- helper's 29194 from each stood in, 29195 for one that isn't.
function bringTowers(director, stand_for, spots)
    stand_for = stand_for or TOWERS_FOR
    towers = { stood = {}, during = part }
    for i, tower in ipairs(TOWERS) do
        director:map_effect(i - 1, TOWER_COMES_OTHER[1], TOWER_COMES_OTHER[2])
        director:map_effect(tower[1], TOWER_COMES[1], TOWER_COMES[2])
    end
    -- Every bot, Duty Finder's too (`PartyCue::everyone`): nothing but someone in it stops a tower, and no shape tells
    -- a bot to stand in one (Bob's capture of 2026-12-05: none went, all four landed empty and the party died.)
    director:party_positions(spots or TOWER_SPOTS, stand_for + 0.3, true)
    watchTowers(director)
    D:after(stand_for - 0.09, function(d)
        if towers == nil then
            return
        end
        for _, tower in ipairs(TOWERS) do
            d:map_effect(tower[1], TOWER_GONE[1], TOWER_GONE[2])
        end
    end)
    D:after(stand_for, function(d)
        if towers == nil then
            return
        end
        watchTowers(d)
        local stood = towers.stood
        towers = nil
        for i, tower in ipairs(TOWERS) do
            local helper = D:helperAt(d, tower[2], FLOOR, tower[3])
            if helper ~= nil then
                D:castsFor(d, helper, whose(M_14624))
                d:actor_use_action(helper, stood[i] and ACTION_TOWER or ACTION_TOWER_EMPTY)
            end
        end
    end)
end

-- The one that called them falls before they land: they go, and nothing lands.
function towersFall(director)
    if towers == nil then
        return
    end
    towers = nil
    for i, tower in ipairs(TOWERS) do
        director:map_effect(i - 1, TOWER_GONE_OTHER[1], TOWER_GONE_OTHER[2])
        director:map_effect(tower[1], TOWER_GONE[1], TOWER_GONE[2])
    end
    director:party_positions(nil)
end

function watchTowers(director)
    if towers == nil then
        return
    end
    for i, tower in ipairs(TOWERS) do
        local at = { x = tower[2], z = tower[3] }
        local stood = D:anyone(function(member) return Dungeon.within(member, at, TOWER_RADIUS) end)
        if stood ~= (towers.stood[i] or false) then
            towers.stood[i] = stood
            local effect = stood and TOWER_STOOD_IN or TOWER_EMPTY
            director:map_effect(tower[1], effect[1], effect[2])
        end
    end
end

function clear(director)
    for _, layout in ipairs(MOOGLES) do
        director:despawn_bnpc(layout)
    end
    director:despawn_bnpc(KING)
    for _, helper in ipairs(helpers) do
        director:despawn_bnpc(helper)
    end
    helpers = {}
    D.helpers = {}
    pool = nil
    director:clear_hazard(EOBJ_POOL)
    director:delete_eobj(EOBJ_POOL)
    director:party_positions(nil)
    if towers ~= nil then
        for _, tower in ipairs(TOWERS) do
            director:map_effect(tower[1], TOWER_GONE[1], TOWER_GONE[2])
        end
        towers = nil
    end
end

-- ---- What the server calls ----

function onSetup(director)
    director:set_sequence(1)
    for coffer, openings in pairs(LOOT) do
        director:treasure_loot(coffer, openings)
    end
    bringAll(director)
end

function onCommence(director)
    D:after(FIRST_GOES_AFTER, begin)
end

function onDutyRecommence(director)
    D:after(FIRST_GOES_AFTER, begin)
end

function onActorCast(director, layout_id, action_id, actor_id, x, y, z)
    -- (With their king the director has them cast, and does what goes with it there.)
    if part == "seven" and (action_id == ACTION_SPREAD_CALL or action_id == ACTION_TOWERS_CALL) then
        if action_id == ACTION_TOWERS_CALL then
            -- Its line as its cast begins (0.09 s before it.)
            talk(director, NOBODY, NAME[M_14624], TALK_TOWERS, TALK_TOWERS_MS)
        end
        afterCast(director, action_id)
    end
end

function onUpdate(director, health, player_health, info)
    D:update(director, health, player_health, info, function(d)
        local him = D.info[KING]
        king_target = him and (him.target_id or him.target) or nil
        king_second = him and him.second_id or nil
        watchTowers(d)
        poolHarms(d)
        if part == "seven" and wave == 3 and not fallen[M_14622] and (health[M_14622] or 0) > 0 then
            for _, layout in ipairs(HEALS) do
                local its = health[layout]
                if not healed[layout] and not fallen[layout] and its ~= nil and its > 0 and its < HEAL_UNDER then
                    healed[layout] = true
                    d:yell(M_14622, LINE_HEAL)
                    d:actor_use_action(moogle[M_14622], ACTION_HEAL, moogle[layout])
                    break
                end
            end
        end
    end)
end

function onActorDeath(director, layout_id, position)
    if part == "seven" and LINE_FALLS[layout_id] ~= nil and not fallen[layout_id] then
        moogleFell(director, layout_id)
    elseif layout_id == KING and part == "king" then
        part = "over"
        D.later = {}
        D.timed = {}
        clearAfterKing(director)
        director:spawn_treasure(COFFER)
        director:play_cutscene(CUTSCENE_END, CUTSCENE_END_PARAMS)
        director:complete_duty()
    end
end

-- As he falls the seven and the helpers are taken away (DeleteActor for all nineteen 0.09 s after the closing scene
-- began), each helper let go first (ActorControl 417 with no one, with the scene.)
function clearAfterKing(director)
    for _, layout in ipairs(MOOGLES) do
        director:despawn_bnpc(layout)
    end
    for _, helper in ipairs(helpers) do
        director:release_bnpc(helper)
        director:despawn_bnpc(helper)
    end
    helpers = {}
    D.helpers = {}
    pool = nil
    director:clear_hazard(EOBJ_POOL)
    director:delete_eobj(EOBJ_POOL)
    director:party_positions(nil)
    towers = nil
end

-- Everyone down: everything as at the start (retail's wasn't seen.)
function onPartyWipe(director)
    if part == "over" then
        return
    end
    D:wipe(director)
    D.timed = {}
    clear(director)
    D:music(director, 0)
    bringAll(director)
end

-- No shortcuts in a trial.
function getDebugShortcut(id)
    return 0
end
