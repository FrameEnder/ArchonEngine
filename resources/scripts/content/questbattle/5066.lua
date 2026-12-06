-- The Path Infernal's duty (quest 4798: its QUESTBATTLE0 is InstanceContent 5066, not a QuestBattle; director
-- 0x800313CA, territory 1166, ContentFinderCondition 959.) A quest's solo battle as Cape Westwind is (5060.lua):
-- entered from the quest (`join_quest_battle`), begun as a duty is (DutyCommence, no scene 60000), won into the
-- quest's sequence 2 and lost out to where the player came in from: nobody is raised inside.
--
-- Five retail runs, all Bob's Chronofoil capture d9454551 of 2026-12-06 (a level 50 job synced to item level 110):
-- visits 0.8, 0.10, 0.12 and 0.14 lost (the player down 96, 97, 163 and 104 s after the pull) and 0.16 won, 404 s
-- from the pull. Layout IDs, HP, positions and flags are their SpawnNpcs' (drop-in `territory_1166.json`.) Times
-- below are seconds from the pull (talk 37901) unless a part says otherwise, and the clear's where only it got there.
--
-- The arena is a circle of 20 yalms round (0, 0, 0). The enemy (10069992, base 16356, BNpcName 12564, 329450 HP)
-- never auto-attacks: it follows whom it's after to 11 yalms and does what the clock says, each of its actions with
-- a set of the fifty-seven helpers' (base 9020, layout 0, 44 HP) cast 0.09 s after it began, from its spot unless
-- said. Its ally (10085297, base 16357, BNpcName 12565, 8673 HP) fights it from the pull, and it turns on him 5 s in.
--
--   The player's two duty actions (ActorControlSelf 1512 [23], 1513 [33997, 0, 34790, 0], 1515 [1], 1516 [1, 1] as
--         they come in): 33997, a dodge (status 3709 for 2.0 s, in which the enemy's attacks do nothing to them),
--         and 34790 (9883 to the enemy.) An attack that must be dodged comes with a helper's cast over the same area
--         that ends 3.2 to 3.3 s sooner and gives status 3787 for 2.0 s; as that ends the player has 3711 (the
--         moment to dodge) until they dodge or are hit. A hit that did nothing to one who had dodged: ActorControl
--         1543 [0] from them 0.9 s on and status 3710 for 5.0 s (33997 is 34515 while it lasts: 3294 to the enemy);
--         with it talk 37914, and the director's log message 10338 1.5 s on, until the player has used 34515 once
--         (once in each of the four lost runs, where they did after the first dodge; twice in the clear, where the
--         first 3710 ran out unused.) A helper's 36149 on them 0.1 s after the attack either way. Every other attack
--         of the helpers' that lands gives status 783.
--   The actions (`MECHANICS`), by the enemy's cast and its helpers' (their own cast times in seconds):
--         35043 (4.9 s): 35045 (2.5, the moment's), 35928 (5.3) and 35044 (5.7: 30 yalms round it.)
--         35050 (no cast): 1.16 s on, ActorControl 34 [376] on the ally and the player and, on each of them, 35052
--         (2.4, the moment's), 35051 (5.1), 35936 (5.4) and 36051 (5.5): 5 yalms round each, twice.
--         36246 (3.2 s): 36247 (3.7: 10 yalms round it), 36248 (5.8), 36249 (7.9) and 36250 (10.0: the rings to 20,
--         30 and 40 yalms, their markers 2.1, 4.2 and 6.3 s in), and 36251 to 36254 (3.5 to 9.8.)
--         34791 (2.0 s): 34793 (0.3), 35925 (3.8) and 34792 (4.2: a cone before it), facing as it does.
--         35047 (3.2 s): 35049 (0.3), 35929 (3.8) and 35048 (4.2: a cone behind it), facing the other way.
--         35040 (2.3 s): at five spots, 35042 (0.2), 35041 (3.2), 35927 (3.6) and 36050 (4.0: 6 yalms round each):
--         where the player stands and the four nearest them of a grid (x a multiple of 8, z 4 more than one.)
--         35037 (3.2 s, at the wall beyond the player: `wallBeyondPlayer`): 35039 (0.3), 35926 (3.6) and 35038 (4.2: a
--         lane 20 wide to there); it's at the wall 3.5 s in.
--         35053 (3.7 s, at the east wall or the middle): from there 35055 (1.5, the moment's), 35930 (4.5) and 35054
--         (4.7: 40 yalms round there); it lands there 4.0 s in, and stands there facing west until it leaps again or
--         the first quick time event has moved it.
--         35046 (2.7 s): status 3771 on it.
--   The clock: 35043 at 3.1 and 14.9, 35050 at 26.8 and 36.0, 36246 at 48.2, 34791 at 56.2, 35050 at 65.1, 35040 at
--         74.5, 35037 at 82.7, 35047 at 89.9 (four runs agree to 0.1 s as far as each went.) At 97.5 its health
--         decides: at 64.2 % (the clear) it went on; at 69.7 % (visit 0.12) it did 35043 at 99.2, 36246 at 112.1 and
--         34791 at 120.1 first and went on at 127.0 (`GATE_PERCENT`: 65 here; whether it would wait a second round
--         wasn't seen, and here it does.)
--   It goes on (seconds from there): 35053 to the east wall; 35046 at 8.4 (NpcYell 16240 0.9 s on, talk 37902 at
--         13.4); 35056 at 14.5 (8.7 s), its four charges: lanes from the east wall to the west, to (10, -17.35), to
--         (-10, 17.32) and back east, the helpers' 35061 (5.5) and 35060 (9.4) for the first as it begins and a
--         35060 for each of the others 2.0, 4.0 and 6.0 s later (with the third a 35903, which catches the ally:
--         3902 and status 1963), the enemy along them 9.0, 11.1 (35057), 13.1 (35058) and 15.2 s in (35059),
--         ActorControl 63 [28] from 9.7 to 15.9 s, NpcYells 16234 to 16237 at 3.5, 10.0, 12.1 and 13.9 s and the
--         ally's 35096 and 35895 at 10.1 and 12.1; 35062 on the ally at 32.3 (status 3755 on him, 26 s), talk 37903
--         at 38.4, 35064 at 40.5 (as it lands ActorControl 35 [0, 249, the ally, 15], and 63 [6] 0.8 s on), talk
--         37904 at 46.5, and at 49.4 the first quick time event.
--   The first quick time event (seconds from its start): the enemy can't be targeted (and nothing lands on it), map
--         effect 6 (state 1, timeline 2) and the event object 2013511 (layout 10145856) usable (ActorControl 106
--         [0]); log message 10335 [1] a second on. The player takes the object (StartTalkEvent on it, GimmickAccessor
--         1113: 1.1 s in): the event starts and ends at once with ActorControl 47 [0] from the enemy, map effect 6
--         (state 4, timeline 8), the object's 106 [7], a WalkInEvent (ClientPath 10154315 to (-4, 0, 0) facing west,
--         speed 150, argument 1, kind 6) and ActorControlSelf 236 [1] and 263 [1]. The client's ClientTrigger 606 [1]
--         (0.5 s on): ActorControl 59 [1, 34] from the player and QTEActivate (0x80000008 [0]); the enemy's 35066
--         1.0 s on (it's 5.4 yalms before the player from then), status 3409 (param 6115) on the player at 1.4,
--         63 [7] and status 2056 (param 645) on the enemy at 2.0, the ally's ActorControl 1540 [0, 869, the player]
--         at 2.15 and [0, 872, the player] at 5.15, and 0x8000000A [0] at 4.0. The client's ClientTrigger 808
--         [the director, 0x80000002, 0] 8.0 s after the 606: ActorControl 59 [0, 0], ActorControlSelf 263 [0], 253
--         [0, 1, 0, 487338, 6] and 260 [0, 0, 0, 7], QTEDeactivate (0x80000009), ActorControl 1543 [3] from the
--         player and 0x8000001A [1, 1]; the ally's 35097 at once (his 3755 gone), talk 37905 1.5 s on; 7.0 s on
--         0x8000001B [1, 0], the enemy targetable, its 35068 and a helper's 35069 on the player (Knockback 206), its
--         2056 and the player's 3409 gone; 63 [0] and its 3771 gone 1.2 s after that, talk 37906 5.5 s after it.
--         (The ally's 3755 went 2.0 s after the answer: his 35097's.)
--   After it (seconds from the 35068): 36246 at 7.2, 35050 at 12.8, 35037 at 22.7, 35047 at 29.8, 35050 at 36.5,
--         34791 at 46.5, 35043 at 52.4, 35053 to the middle at 63.8, 35046 at 71.8, and at 78.9 the second quick time
--         event.
--   The second quick time event (seconds from its start): the enemy's 36129 and a helper's 36130 (0.5 s: everyone,
--         225 to the player with status 783); 36117 at 3.1 and a helper's 36118 on the player (1.1 s) from 5 yalms
--         towards them, which draws them to it (Attract 62); QTEActivate (0x80000008 [1]) at 4.6; 35073 at 6.2
--         (status 2056 on itself) and 63 [31] 0.75 s on; 35075 at 8.95 and 63 [32] 0.65 s on; ActorControlSelf 240
--         [42439] at 9.9; at 11.9 it can't be targeted, and 0x8000000A [0]. The client's ClientTrigger 808 [the
--         director, 0x80000002, 1] (4.1 s on): QTEDeactivate, 1543 [3] from the player, 0x8000001A [1, 1], 2056 gone
--         from both (the player had it, param 651, from 9.6 s, status 2999 from 3.1 and 3409 from 9.9); the ally's
--         1963 gone at 1.6 s, his ActionTimeline 7740 at 2.05 and 7750 at 13.05, talk 37909 at 2.5, 63 [0] at 3.0,
--         the enemy's 3771 and the player's 3409 gone at 10.0; at 17.0 the player's 2999 gone, 0x8000001B
--         [1, 0] and the enemy targetable, talk 37910 a second on; 35053 to the east wall at 22.7, and at 30.2 the
--         four.
--   The four (seconds from the enemy's 35077: status 2056 on itself, and it can't be targeted): 63 [4] at 1.15; the
--         four that have stood there all along (10085299, 10085310, 10085311, 10085312: base 16463, 26252 HP,
--         never moving or acting) play ActionTimeline 4564, two at 2.1 and two at 3.1; talk 37911 at 5.0; at 5.2
--         they can be targeted, each with ActorControl 35 [0, 5, the enemy, 15], and the duty's gauge (ContentGauge
--         76) starts at 0 and gains 125 a second (of 10000: 80 s); the director's time left (0x80000004) at 7.7; six
--         spots at 9.7 and again at 15.7, the helpers' 35079 (0.2), 35931 (3.3), 35078 (3.7) and 36052 (3.9: 8 yalms
--         round each): where the player and the ally stand and (-16, 5), (-8, -15), (0, 5), (16, -5), then the same
--         four mirrored north to south; talks 37917 and 37918 at 22.7 and 35.3; the ally's 36255 at 29.4 (4.7 s:
--         21001 to each of the four; NpcYell 16525 1.4 s on.) Each of the four fades 8.0 s after it falls.
--   The four down (seconds from the last): talk 37907 at 2.0, the enemy's 35080 at 2.1 (2.7 s), 63 [0] and a
--         helper's 35082 3.6 s after that began (2703 to the player and 4944 to the ally with the gauge at 4125), its
--         2056 gone; at 10.2 it can be targeted and the gauge is put away ([76, 0xFFFFFFFF]); talk 37912 at 11.2;
--         35053 to the middle at 15.9; 35083 at 24.2 and every 25.4 s from then.
--   35083 (4.2 s, from the middle; seconds from its start are the helpers' cast times): 35085 (2.5) and 35087 (6.7)
--         show the cones 35084 (6.4, to the north, with 35932) and 35086 (10.6, to the south, with 35933: their
--         markers 3.7 and 7.9 s in), 35089 (10.9) the circle 35088 (14.8: 16 yalms, its marker 12.1 s in, with
--         35934), then 35091 (15.8, the moment's) and 35090 (19.0: everything, with 35935.) From its second use
--         spots too (`RAMPAGE_SPOTS`): 36257 with the first cone, 36260 with the second and 36263 with the circle
--         (8 yalms round each; 36256, 36259 and 36262 a little sooner and 36258, 36261 and 36264 at each.) NpcYells
--         16244 and 16245 5.6 and 14.0 s in.
--   Its health at 1 (it goes no lower): it can't be targeted, the objective done (0x80000016 [0, 1]) and the
--         director's scene 4 (flags 0x08502401; cutscene 3240, then 1), 132 s; as it ends the quest to sequence 2 and
--         out to Old Gridania at (-45.28, 10.88, -221.64), where the quest's entering scene takes it on.
--   The player falls (four runs): talk 37915 and the director's scene 5 (flags 0x0C002001, params 1, 2) in a
--         GameProgress event with argument 2 at once, and out as it ends, 3.0 to 3.1 s on (Cape Westwind's.)
--
-- Not seen on retail, so guessed: what the attacks nobody was hit by take (`actions/…/PathInfernalHelper_*.lua`);
-- a quick time event failed (here the event only ends when the client says it has, or after `QTE_GIVEN_UP`; the
-- first waits for the player to take its object however long they leave it); the
-- gauge full (here the enemy's 35080 comes as if the four had fallen, and they go); the six spots after the second
-- set while the four stand (none came in the 23 s after it); 35083's spots from its fourth use (here the second's
-- and the third's turn about); the ally's health at 0 (it stops at 1 here); and the ally's own NpcYells with his
-- attacks (16238, 16239, 16241 to 16243, 16246: thirty of them, after no one action of his every time), which
-- aren't said.
-- Unknown: what ActorControl 63, 59, 47, 1540 and 1543, ActorControlSelf 236, 240, 253, 260 and 263, the director's
-- 0x8000001A and 0x8000001B and statuses 2056, 2999, 3409, 3755 and 3771 do (sent and given as retail did.)

START_POSITION = { x = -15.0, y = 0.0, z = 0.0 }
START_ROTATION = 1.571
OPENING_SCENE_FLAGS = 0x0C002001
-- Won, the player is put elsewhere in Old Gridania than where they came in from (the clear's ZoneInit and first
-- facing; the four lost runs went back to (-30.0, 10.4, -259.4), where the quest took them in.)
EXIT_AFTER_WIN = { territory = 133, x = -45.28, y = 10.88, z = -221.64, rotation = 0.108 }

BOSS = 10069992
ALLY = 10085297
-- The one who stands in the middle, unseen (base 16358: he never acts.)
ALLY_STAND_IN = 10085298
ADDS = { 10085299, 10085310, 10085311, 10085312 }
-- Which two of them stir first (ActionTimeline 4564, a second before the others.)
ADDS_FIRST = { [10085311] = true, [10085312] = true }
HELPER = 0
HELPER_COUNT = 57

NAME_ALLY = 12565
ICON_ALLY = 73214
TALKS_FROM_HIM = { [37906] = true, [37917] = true, [37918] = true }
-- (A layout ID nothing has: a battle talk from it names no speaker.)
NO_ONE = 1

MIDDLE = { 0.0, 0.0, 0.0 }
ARENA_RADIUS = 20.0
-- Where it's put at the wall: its casts name 19.97 yalms out, and it stands at 19.6.
WALL_AIM = 19.97
WALL_STAND = 19.6
EAST = { WALL_STAND, 0.0, 0.0 }
EAST_AIM = { WALL_AIM, 0.0, 0.0 }
FACING_WEST = -1.571
FACING_NORTH = math.pi
FACING_SOUTH = 0.0
LEAP_MOVE_SPEED = 60

-- The statuses of the dodge.
STATUS_WARNED = 3787
STATUS_DODGE_NOW = 3711
STATUS_DODGING = 3709
STATUS_DODGED = 3710
STATUS_DODGED_SECONDS = 5.0
STATUS_WARNED_SECONDS = 2.0
ACTION_DODGE = 33997
ACTION_STRIKE = 34790
ACTION_AFTER_HIT = 36149
-- The helpers' casts that give 3787 (`effects:heard()` tells the director whom), and the attacks they warn of.
WARNINGS = { [35045] = true, [35052] = true, [35055] = true, [35091] = true }
DODGED_ATTACKS = { [35044] = true, [35051] = true, [36051] = true, [35054] = true, [35090] = true }
CONTROL_DODGED = 1543
TALK_DODGED = 37914
ACTION_STRIKE_BACK = 34515
LOG_DODGED = 10338
LOG_QTE = 10335

CONTROL_SELF_DUTY_ACTIONS = { { 1512, { 23 } }, { 1513, { ACTION_DODGE, 0, ACTION_STRIKE, 0 } }, { 1515, { 1 } },
    { 1516, { 1, 1 } } }
COMMAND_TEXT_1 = 0x10000001
COMMAND_TEXT_2 = 0x10000002
TEXT_START = 37900
COMMAND_TIME_LEFT = 0x80000004
DUTY_SECONDS = 3600
COMMAND_QTE_ON = 0x80000008
COMMAND_QTE_OFF = 0x80000009
COMMAND_QTE_INPUT = 0x8000000A
COMMAND_GAUGE = 0x8000000C
COMMAND_1A = 0x8000001A
COMMAND_1B = 0x8000001B
TRIGGER_QTE_DONE = 0x80000002
-- A quick time event the client never answers ends anyway this long after its input began (a guess: retail's
-- clients answered 4.0 and 4.1 s in.)
QTE_GIVEN_UP = 15.0

CONTROL_63 = 63
CONTROL_TETHER = 35
CONTROL_LOCKON = 34
LOCKON_PAIR = 376
CONTROL_47 = 47
CONTROL_59 = 59
CONTROL_1540 = 1540
CONTROL_EOBJ_STATE = 106
EOBJ_QTE = 2013511
MAP_EFFECT_QTE = 6
WALK_PATH = 10154315
WALK_TO = { x = -4.0, y = 0.0, z = 0.0 }
WALK_SPEED = 150
WALK_ARGUMENT = 1
WALK_KIND = 6
-- Where the enemy is from its 35066: 5.4 yalms before where the player was walked to.
QTE_STAND = { 1.4, 0.0, 0.0 }
STATUS_QTE_PLAYER = 3409
STATUS_QTE_PLAYER_PARAM = 6115
STATUS_QTE_RESULT = 2999
STATUS_ENEMY_AWAY = 2056
STATUS_ENEMY_AWAY_PARAM = 645
STATUS_ALLY_BOUND = 3755
STATUS_ALLY_STRUCK = 1963
STATUS_ENRAGED = 3771
STATUS_QTE2_PLAYER_PARAM = 651

GAUGE = 76
GAUGE_STEP = 125
GAUGE_FULL = 10000
GAUGE_AWAY = 0xFFFFFFFF
ADD_TIMELINE = 4564
ADD_FADES_AFTER = 8.0

-- Its health (%) at or below which it goes on at 97.5 s.
GATE_PERCENT = 65
QUEST_SEQUENCE_AFTER_WIN = 2
FINISH_SCENE = 4
FINISH_SCENE_FLAGS = 0x08502401
FINISH_PARAMS = { 3240, 1 }
LOSS_SCENE = 5
LOSS_SCENE_FLAGS = 0x0C002001
LOSS_SCENE_PARAMS = { 1, 2 }
LOSS_EVENT_ARG = 2
LOSS_OUT_AFTER = 3.0
TALK_LOST = 37915

-- 35056's lanes: from each point to the next.
CHARGE_POINTS = { { WALL_STAND, 0.0, 0.0 }, { -20.0, 0.0, 0.0 }, { 10.0, 0.0, -17.35 }, { -10.0, 0.0, 17.32 },
    { WALL_AIM, 0.0, 0.0 } }
-- The six spots while the four stand: the player's and the ally's, and these (the second set's mirrored.)
ADD_SPOTS = { { -16.0, 0.0, 5.0 }, { -8.0, 0.0, -15.0 }, { 0.0, 0.0, 5.0 }, { 16.0, 0.0, -5.0 } }
-- 35083's spots in its second and third uses: with the first cone (36257), the second (36260) and the circle (36263.)
RAMPAGE_SPOTS = {
    {
        { { -11, 10 }, { 0, 17 }, { 0, 3 } },
        { { -11, -10 }, { 0, -3 }, { 13, -3 } },
        { { 0, -17 }, { -17, 0 }, { 0, 17 }, { 12, 12 } },
    },
    {
        { { -13, 3 }, { 0, 17 }, { 0, 3 }, { 13, 3 } },
        { { -13, -3 }, { 0, -17 }, { 0, -3 }, { 11, -10 } },
        { { 12, -12 }, { 0, -17 }, { -12, -12 }, { -12, 12 }, { 0, 17 }, { 12, 12 } },
    },
}
RAMPAGE_SPOT_ACTIONS = { { 36256, 36257, 36258 }, { 36259, 36260, 36261 }, { 36262, 36263, 36264 } }
RAMPAGE_EVERY = 25.4

-- 0 before the pull; "open", "east" (it has gone on), "qte1", "qte1 won", "middle" (after it), "qte2", "qte2 won",
-- "adds", "last"; "won", "lost" and "out".
part = 0
boss = nil
helpers = {}
next_helper = 0
player_id = nil
player_at = nil
ally_id = nil
ally_at = nil
boss_at = nil
boss_facing = FACING_WEST
boss_percent = 100
commenced_at = 0
ticks = 0
updating = false
later = {}
-- Steps set for a part are dropped when another begins (`nextPart`.)
epoch = 0
dodges = 0
dodged_at = -100
struck_back = false
-- Which quick time event waits for the client (1, 2), its input begun, and the step that gives it up.
qte = nil
qte_asked = false
adds_left = 0
add_ids = {}
add_fallen = {}
gauge = nil
gauge_since = 0
rampages = 0

-- Half-second updates from now. Set between two updates (a death, a client's answer), it counts from the next.
function after(seconds, fn, always)
    local updates = math.max(1, math.floor(seconds * 2 + 0.5))
    if not updating then
        updates = updates + 1
    end
    table.insert(later, { at = ticks + updates, fn = fn, epoch = (not always) and epoch or nil })
end

function runLater(director)
    local due, waiting = {}, {}
    for _, entry in ipairs(later) do
        if entry.epoch ~= nil and entry.epoch ~= epoch then
            -- (Its part is over.)
        elseif entry.at <= ticks then
            table.insert(due, entry)
        else
            table.insert(waiting, entry)
        end
    end
    later = waiting
    table.sort(due, function(a, b) return a.at < b.at end)
    for _, entry in ipairs(due) do
        entry.fn(director)
    end
end

function nextPart(name)
    part = name
    epoch = epoch + 1
end

-- The ally's lines: his name and portrait, with no speaker in the packet (twelve of retail's fifteen) but for the
-- three he's named in (`TALKS_FROM_HIM`.)
function talk(director, text)
    director:battle_talk(TALKS_FROM_HIM[text] and ALLY or NO_ONE, NAME_ALLY, text, ICON_ALLY, 4000)
end

-- The next helper in turn, put at a spot.
function helperAt(director, spot, facing)
    next_helper = next_helper % #helpers + 1
    local helper = helpers[next_helper]
    director:warp_bnpc(helper, spot[1], spot[2], spot[3], facing or FACING_NORTH)
    return helper
end

-- A helper's cast from a spot: on itself, on `target`, or (with `aim`) at a point.
function helperCast(director, action, spot, facing, target, aim)
    local helper = helperAt(director, spot, facing)
    if aim ~= nil then
        director:aim_action(helper, action, aim[1], aim[2], aim[3])
    end
    director:actor_use_action(helper, action, target)
    return helper
end

function bossSpot()
    local at = boss_at or { x = 10.0, y = 0.0, z = 0.0 }
    return { at.x, at.y, at.z }
end

function playerSpot()
    local at = player_at or START_POSITION
    return { at.x, at.y, at.z }
end

function allySpot()
    local at = ally_at or { x = -12.5, y = 0.0, z = -3.0 }
    return { at.x, at.y, at.z }
end

-- 35043: everything within 30 yalms of it, to be dodged.
function spin(director)
    director:actor_use_action(BOSS, 35043)
    local spot = bossSpot()
    for _, action in ipairs({ 35928, 35045, 35044 }) do
        helperCast(director, action, spot, boss_facing)
    end
end

-- 35050: 5 yalms round the ally and the player, twice, to be dodged.
function pair(director)
    director:actor_use_action(BOSS, 35050)
    after(1.0, function(d)
        local spot = bossSpot()
        for _, target in ipairs({ ally_id, player_id }) do
            if target ~= nil then
                d:actor_control(target, CONTROL_LOCKON, { LOCKON_PAIR, target })
                for _, action in ipairs({ 36051, 35936, 35052, 35051 }) do
                    helperCast(d, action, spot, boss_facing, target)
                end
            end
        end
    end)
end

-- 36246: 10 yalms round it, then the rings to 20, 30 and 40.
function rings(director)
    director:actor_use_action(BOSS, 36246)
    local spot = bossSpot()
    for action = 36254, 36247, -1 do
        helperCast(director, action, spot, boss_facing)
    end
end

-- 34791 and 35047: a cone before it, or behind it.
function cone(director, behind)
    director:actor_use_action(BOSS, behind and 35047 or 34791)
    local spot = bossSpot()
    local facing = boss_facing
    local actions = { 35925, 34793, 34792 }
    if behind then
        actions = { 35929, 35049, 35048 }
        facing = facing + math.pi
        if facing > math.pi then
            facing = facing - 2 * math.pi
        end
    end
    for _, action in ipairs(actions) do
        helperCast(director, action, spot, facing)
    end
end

-- 35040's spots: where the player stands and the four of the grid nearest them (x a multiple of 8, z 4 more than
-- one; the nearest first, as far as (0, 20) to either side.)
function gridSpots()
    local at = playerSpot()
    local grid = {}
    for x = -16, 16, 8 do
        for z = -20, 20, 8 do
            if x * x + z * z <= ARENA_RADIUS * ARENA_RADIUS + 0.5 then
                table.insert(grid, { x, 0.0, z, distance = (x - at[1]) ^ 2 + (z - at[3]) ^ 2 })
            end
        end
    end
    table.sort(grid, function(a, b)
        if a.distance == b.distance then
            return a[1] * 100 + a[3] < b[1] * 100 + b[3]
        end
        return a.distance < b.distance
    end)
    return { grid[1], grid[2], grid[3], grid[4], at }
end

function spots(director)
    director:actor_use_action(BOSS, 35040)
    for _, spot in ipairs(gridSpots()) do
        for _, action in ipairs({ 35927, 36050, 35042, 35041 }) do
            helperCast(director, action, spot)
        end
    end
end

-- Where 35037 goes: the wall's point, of its twenty-four (every 15 degrees round the middle), nearest to where the
-- line from the enemy through the player meets the wall. The three uses in the captures went to 135, -75 and -165
-- degrees, where that line met it at 133, -82 and -172.5 (the last between two: here the one nearer north then.)
function wallBeyondPlayer()
    local from, through = bossSpot(), playerSpot()
    local dx, dz = through[1] - from[1], through[3] - from[3]
    local length = math.sqrt(dx * dx + dz * dz)
    if length < 0.1 then
        dx, dz, length = math.sin(boss_facing), math.cos(boss_facing), 1.0
    end
    dx, dz = dx / length, dz / length
    -- (from + t * d on the circle of WALL_AIM, the further of the two.)
    local b = from[1] * dx + from[3] * dz
    local c = from[1] * from[1] + from[3] * from[3] - WALL_AIM * WALL_AIM
    local t = -b + math.sqrt(math.max(b * b - c, 0))
    local step = math.pi / 12
    local angle = math.atan(from[1] + dx * t, from[3] + dz * t) / step
    -- (Half a step exactly goes the way retail's one did: towards the lesser angle in size.)
    local nearest = math.floor(math.abs(angle) + 0.5 - 1e-3)
    angle = (angle < 0 and -nearest or nearest) * step
    return { math.sin(angle) * WALL_AIM, 0.0, math.cos(angle) * WALL_AIM }
end

-- 35037: a lane 20 wide from it to the wall beyond the player, and it's there 3.5 s in.
function charge(director)
    local aim = wallBeyondPlayer()
    local spot = bossSpot()
    director:aim_action(BOSS, 35037, aim[1], aim[2], aim[3])
    director:actor_use_action(BOSS, 35037)
    for _, action in ipairs({ 35926, 35039, 35038 }) do
        helperCast(director, action, spot, boss_facing, nil, aim)
    end
    after(3.5, function(d)
        local scale = WALL_STAND / WALL_AIM
        d:jump_bnpc(BOSS, aim[1] * scale, aim[2], aim[3] * scale, nil, LEAP_MOVE_SPEED, true)
    end)
end

-- 35053: its leap to the east wall or the middle, everything within 40 yalms of there to be dodged; it stands there.
function leap(director, aim, stand)
    director:aim_action(BOSS, 35053, aim[1], aim[2], aim[3])
    director:actor_use_action(BOSS, 35053)
    for _, action in ipairs({ 35930, 35055, 35054 }) do
        helperCast(director, action, aim)
    end
    director:root_bnpc(BOSS, 3600)
    after(4.0, function(d)
        d:jump_bnpc(BOSS, stand[1], stand[2], stand[3], FACING_WEST, LEAP_MOVE_SPEED)
    end)
end

function enraged(director)
    director:actor_use_action(BOSS, 35046)
end

MECHANICS = {
    spin = spin,
    pair = pair,
    rings = rings,
    cone = cone,
    behind = function(director) cone(director, true) end,
    spots = spots,
    charge = charge,
    east = function(director) leap(director, EAST_AIM, EAST) end,
    middle = function(director) leap(director, MIDDLE, MIDDLE) end,
    enraged = enraged,
}

-- A part's clock: `{ seconds, what }`, `what` one of `MECHANICS` or a function.
function schedule(steps)
    for _, step in ipairs(steps) do
        local what = step[2]
        after(step[1], type(what) == "function" and what or MECHANICS[what])
    end
end

OPEN = {
    { 3.0, "spin" }, { 15.0, "spin" }, { 27.0, "pair" }, { 36.0, "pair" }, { 48.0, "rings" }, { 56.0, "cone" },
    { 65.0, "pair" }, { 74.5, "spots" }, { 82.5, "charge" }, { 90.0, "behind" },
}
GATE_AT = 97.5
-- Its health still above `GATE_PERCENT`: these first, and the gate again at the end (seconds from the gate.)
GATE_FILLER = { { 1.5, "spin" }, { 14.5, "rings" }, { 22.5, "cone" } }
GATE_AGAIN = 29.5

function gate(director)
    if boss_percent > GATE_PERCENT then
        schedule(GATE_FILLER)
        after(GATE_AGAIN, gate)
        return
    end
    goOn(director)
end

-- 35056: the four charges.
function charges(director)
    local points = CHARGE_POINTS
    director:aim_action(BOSS, 35056, points[2][1], points[2][2], points[2][3])
    director:actor_use_action(BOSS, 35056)
    helperCast(director, 35061, points[1], FACING_WEST, nil, points[2])
    for lane = 1, 4 do
        after((lane - 1) * 2.0, function(d)
            if lane == 3 then
                helperCast(d, 35903, points[lane], nil, nil, points[lane + 1])
            end
            helperCast(d, 35060, points[lane], nil, nil, points[lane + 1])
        end)
    end
    for lane, at in ipairs({ 9.0, 11.0, 13.0, 15.0 }) do
        after(at, function(d)
            local to = points[lane + 1]
            if lane > 1 then
                d:aim_action(BOSS, 35055 + lane, to[1], to[2], to[3])
                d:actor_use_action(BOSS, 35055 + lane)
            end
            -- (It stops 19.6 yalms out, where its lanes name 20.)
            local scale = WALL_STAND / ARENA_RADIUS
            if lane == 4 then
                to, scale = EAST, 1.0
            end
            -- It lands facing the way it goes next (2.094, -0.525 and 2.095 on retail), and west at the end.
            local facing = FACING_WEST
            if lane < 4 then
                local on = points[lane + 2]
                facing = math.atan(on[1] - to[1], on[3] - to[3])
            end
            d:jump_bnpc(BOSS, to[1] * scale, to[2], to[3] * scale, facing, LEAP_MOVE_SPEED)
        end)
    end
    after(9.5, function(d) d:bnpc_control(BOSS, CONTROL_63, { 28 }) end)
    after(16.0, function(d) d:bnpc_control(BOSS, CONTROL_63, { 0 }) end)
    after(3.5, function(d) d:yell(ALLY, 16234) end)
    after(10.0, function(d)
        d:yell(ALLY, 16235)
        d:actor_use_action(ALLY, 35096)
    end)
    after(12.0, function(d)
        d:yell(ALLY, 16236)
        d:actor_use_action(ALLY, 35895)
    end)
    after(14.0, function(d) d:yell(ALLY, 16237) end)
end

-- Its health at the gate: to the east wall, and on to the first quick time event.
function goOn(director)
    nextPart("east")
    schedule({
        { 0, "east" },
        { 8.5, "enraged" },
        { 9.5, function(d) d:yell(ALLY, 16240) end },
        { 13.5, function(d) talk(d, 37902) end },
        { 14.5, charges },
        { 32.5, function(d)
            if ally_id ~= nil then
                d:actor_use_action(BOSS, 35062, ally_id)
            end
        end },
        { 38.5, function(d) talk(d, 37903) end },
        { 40.5, function(d) d:actor_use_action(BOSS, 35064) end },
        { 43.5, function(d)
            if ally_id ~= nil then
                d:bnpc_control(BOSS, CONTROL_TETHER, { 0, 249, ally_id, 15 })
            end
        end },
        { 44.0, function(d) d:bnpc_control(BOSS, CONTROL_63, { 6 }) end },
        { 46.5, function(d) talk(d, 37904) end },
        { 49.5, firstQte },
    })
end

-- The enemy out of the fight: nothing targets it, nothing lands on it, the ally stands.
function enemyAway(director, away)
    director:set_targetable(BOSS, not away)
    director:set_invulnerable(BOSS, away)
    director:hold_bnpc(ALLY, away)
end

function firstQte(director)
    nextPart("qte1")
    qte = 1
    qte_asked = false
    enemyAway(director, true)
    director:map_effect(MAP_EFFECT_QTE, 2, 1)
    director:eobj_control(EOBJ_QTE, CONTROL_EOBJ_STATE, { 0 })
    after(1.0, function(d) d:log_message(LOG_QTE, { 1 }) end)
end

-- The player took the object: the event is over at once, and the client walks them to their place.
function onGimmickAccessor(director, actor_id, id, params)
    director:finish_gimmick(actor_id)
    if id ~= EOBJ_QTE or part ~= "qte1" or qte_asked then
        return
    end
    qte_asked = true
    director:bnpc_control(BOSS, CONTROL_47, { 0 })
    director:map_effect(MAP_EFFECT_QTE, 8, 4)
    director:eobj_control(EOBJ_QTE, CONTROL_EOBJ_STATE, { 7 })
    director:walk_in_event(actor_id, WALK_PATH, WALK_TO, FACING_WEST, WALK_SPEED, WALK_ARGUMENT, WALK_KIND)
    director:control_self(236, { 1 })
    director:control_self(263, { 1 })
end

-- They're there: the event itself.
function onWalkInFinished(director, actor_id, argument)
    if part ~= "qte1" or not qte_asked or qte ~= 1 or argument ~= WALK_ARGUMENT then
        return
    end
    qte = "1 on"
    director:actor_control(actor_id, CONTROL_59, { 1, 34 })
    director:command(COMMAND_QTE_ON, { 0 })
    after(1.0, function(d)
        d:aim_action(BOSS, 35066, QTE_STAND[1], QTE_STAND[2], QTE_STAND[3])
        d:actor_use_action(BOSS, 35066)
        d:jump_bnpc(BOSS, QTE_STAND[1], QTE_STAND[2], QTE_STAND[3], FACING_WEST, LEAP_MOVE_SPEED)
    end)
    after(1.5, function(d) d:gain_effect(actor_id, STATUS_QTE_PLAYER, STATUS_QTE_PLAYER_PARAM, 0) end)
    after(2.0, function(d)
        d:bnpc_control(BOSS, CONTROL_63, { 7 })
        d:gain_effect(BOSS, STATUS_ENEMY_AWAY, STATUS_ENEMY_AWAY_PARAM, 0)
        d:actor_control(ALLY, CONTROL_1540, { 0, 869, actor_id })
    end)
    after(4.0, function(d)
        d:command(COMMAND_QTE_INPUT, { 0 })
        after(QTE_GIVEN_UP, function(d2) qteDone(d2, actor_id, 0) end)
    end)
    after(5.0, function(d) d:actor_control(ALLY, CONTROL_1540, { 0, 872, actor_id }) end)
end

-- The client's answer to a quick time event (ClientTrigger 808 [the director, 0x80000002, which].)
function onDirectorTrigger(director, actor_id, id, which)
    if id == TRIGGER_QTE_DONE then
        qteDone(director, actor_id, which)
    end
end

function qteDone(director, actor_id, which)
    if which == 0 and qte == "1 on" then
        qte = nil
        nextPart("qte1 won")
        director:actor_control(actor_id, CONTROL_59, { 0, 0 })
        director:control_self(263, { 0 })
        director:control_self(253, { 0, 1, 0, 487338, 6 })
        director:control_self(260, { 0, 0, 0, 7 })
        director:command(COMMAND_QTE_OFF)
        director:actor_control(actor_id, CONTROL_DODGED, { 3 })
        director:gain_effect(actor_id, STATUS_QTE_RESULT, 0, 0)
        director:command(COMMAND_1A, { 1, 1 })
        director:actor_use_action(ALLY, 35097)
        director:lose_effect(ALLY, STATUS_ALLY_BOUND)
        after(1.5, function(d) talk(d, 37905) end)
        after(7.0, function(d)
            d:lose_effect(actor_id, STATUS_QTE_RESULT)
            d:command(COMMAND_1B, { 1, 0 })
            enemyAway(d, false)
            d:actor_use_action(BOSS, 35068)
            helperCast(d, 35069, QTE_STAND, FACING_WEST, actor_id)
            d:lose_effect(BOSS, STATUS_ENEMY_AWAY)
            d:lose_effect(actor_id, STATUS_QTE_PLAYER)
            d:root_bnpc(BOSS, 0)
            afterFirstQte(d)
        end)
    elseif which == 1 and qte == "2 on" then
        qte = nil
        nextPart("qte2 won")
        director:command(COMMAND_QTE_OFF)
        director:actor_control(actor_id, CONTROL_DODGED, { 3 })
        director:lose_effect(actor_id, STATUS_ENEMY_AWAY)
        director:lose_effect(BOSS, STATUS_ENEMY_AWAY)
        director:command(COMMAND_1A, { 1, 1 })
        schedule({
            { 1.5, function(d) d:lose_effect(ALLY, STATUS_ALLY_STRUCK) end },
            { 2.0, function(d) d:play_action_timeline(ALLY, 7740) end },
            { 2.5, function(d) talk(d, 37909) end },
            { 3.0, function(d) d:bnpc_control(BOSS, CONTROL_63, { 0 }) end },
            { 10.0, function(d)
                d:lose_effect(BOSS, STATUS_ENRAGED)
                d:lose_effect(actor_id, STATUS_QTE_PLAYER)
            end },
            { 13.0, function(d) d:play_action_timeline(ALLY, 7750) end },
            { 17.0, function(d)
                d:lose_effect(actor_id, STATUS_QTE_RESULT)
                d:command(COMMAND_1B, { 1, 0 })
                enemyAway(d, false)
            end },
            { 18.0, function(d) talk(d, 37910) end },
            { 22.5, "east" },
            { 30.0, bringAdds },
        })
    end
end

function afterFirstQte(director)
    nextPart("middle")
    schedule({
        { 1.0, function(d)
            d:bnpc_control(BOSS, CONTROL_63, { 0 })
            d:lose_effect(BOSS, STATUS_ENRAGED)
        end },
        { 5.5, function(d) talk(d, 37906) end },
        { 5.5, function(d) d:actor_use_action(ALLY, 35101, boss) end },
        { 7.0, "rings" }, { 13.0, "pair" }, { 22.5, "charge" }, { 30.0, "behind" }, { 36.5, "pair" },
        { 46.5, "cone" }, { 52.5, "spin" }, { 64.0, "middle" }, { 72.0, "enraged" }, { 79.0, secondQte },
    })
end

function secondQte(director)
    nextPart("qte2")
    qte = 2
    director:actor_use_action(BOSS, 36129)
    helperCast(director, 36130, bossSpot(), FACING_WEST)
    schedule({
        { 3.0, function(d)
            if player_id ~= nil then
                d:gain_effect(player_id, STATUS_QTE_RESULT, 0, 0)
            end
            d:actor_use_action(BOSS, 36117)
            -- A helper 5 yalms from it towards the player draws them in.
            local from, to = bossSpot(), playerSpot()
            local dx, dz = to[1] - from[1], to[3] - from[3]
            local length = math.max(math.sqrt(dx * dx + dz * dz), 0.1)
            helperCast(d, 36118, { from[1] + dx / length * 5.0, from[2], from[3] + dz / length * 5.0 }, nil,
                player_id)
        end },
        { 4.5, function(d) d:command(COMMAND_QTE_ON, { 1 }) end },
        { 6.0, function(d) d:actor_use_action(BOSS, 35073) end },
        { 7.0, function(d) d:bnpc_control(BOSS, CONTROL_63, { 31 }) end },
        { 9.0, function(d) d:actor_use_action(BOSS, 35075) end },
        { 9.5, function(d)
            d:bnpc_control(BOSS, CONTROL_63, { 32 })
            if player_id ~= nil then
                d:gain_effect(player_id, STATUS_ENEMY_AWAY, STATUS_QTE2_PLAYER_PARAM, 0)
            end
        end },
        { 10.0, function(d)
            d:control_self(240, { 42439 })
            if player_id ~= nil then
                d:gain_effect(player_id, STATUS_QTE_PLAYER, STATUS_QTE_PLAYER_PARAM, 0)
            end
        end },
        { 12.0, function(d)
            qte = "2 on"
            enemyAway(d, true)
            d:command(COMMAND_QTE_INPUT, { 0 })
            after(QTE_GIVEN_UP, function(d2) qteDone(d2, player_id, 1) end)
        end },
    })
end

function setGauge(director, value)
    if gauge == nil then
        gauge_since = ticks
    end
    gauge = value
    director:command(COMMAND_GAUGE, { GAUGE, value })
end

-- The six spots while the four stand.
function addSpots(director, mirrored)
    local list = { playerSpot(), allySpot() }
    for _, spot in ipairs(ADD_SPOTS) do
        table.insert(list, { spot[1], spot[2], mirrored and -spot[3] or spot[3] })
    end
    for _, spot in ipairs(list) do
        for _, action in ipairs({ 36052, 35931, 35079, 35078 }) do
            helperCast(director, action, spot)
        end
    end
end

function bringAdds(director)
    nextPart("adds")
    enemyAway(director, true)
    director:hold_bnpc(ALLY, false)
    director:actor_use_action(BOSS, 35077)
    adds_left = #ADDS
    schedule({
        { 1.0, function(d) d:bnpc_control(BOSS, CONTROL_63, { 4 }) end },
        { 2.0, function(d)
            for _, add in ipairs(ADDS) do
                if ADDS_FIRST[add] then
                    d:play_action_timeline(add, ADD_TIMELINE)
                end
            end
        end },
        { 3.0, function(d)
            for _, add in ipairs(ADDS) do
                if not ADDS_FIRST[add] then
                    d:play_action_timeline(add, ADD_TIMELINE)
                end
            end
        end },
        { 5.0, function(d)
            talk(d, 37911)
            for _, add in ipairs(ADDS) do
                if boss ~= nil then
                    d:bnpc_control(add, CONTROL_TETHER, { 0, 5, boss, 15 })
                end
                d:set_invulnerable(add, false)
                d:set_targetable(add, true)
            end
            d:set_hate(ALLY, ADDS[1], 1)
            d:actor_use_action(ALLY, 35101, add_ids[ADDS[1]])
            setGauge(d, 0)
        end },
        { 7.5, function(d)
            d:command(COMMAND_TIME_LEFT, { math.max(DUTY_SECONDS - math.floor((ticks - commenced_at) / 2), 0) })
        end },
        { 9.5, function(d) addSpots(d, false) end },
        { 15.5, function(d) addSpots(d, true) end },
        { 22.5, function(d) talk(d, 37917) end },
        { 29.5, allyClears },
        { 35.5, function(d) talk(d, 37918) end },
    })
end

-- The ally's 36255 on the four (21001 to each), and again every 15 s while any stands (once on retail: a guess.)
function allyClears(director)
    if part ~= "adds" or adds_left <= 0 then
        return
    end
    director:actor_use_action(ALLY, 36255)
    after(1.5, function(d) d:yell(ALLY, 16525) end)
    after(15.0, allyClears)
end

-- The four down (or the gauge full): the enemy comes back.
function afterAdds(director)
    nextPart("last")
    local filled = gauge
    gauge = nil
    schedule({
        { 2.0, function(d)
            talk(d, 37907)
            d:actor_use_action(BOSS, 35080)
        end },
        { 5.5, function(d)
            d:bnpc_control(BOSS, CONTROL_63, { 0 })
            d:lose_effect(BOSS, STATUS_ENEMY_AWAY)
            helperCast(d, 35082, bossSpot(), FACING_WEST)
            -- (The gauge full: those of the four still there go with it.)
            if filled ~= nil and filled >= GAUGE_FULL then
                for _, add in ipairs(ADDS) do
                    if not add_fallen[add] then
                        d:set_targetable(add, false)
                        d:set_invulnerable(add, true)
                        d:fade_out_bnpc(add)
                        after(3.0, function(d2) d2:despawn_bnpc(add) end, true)
                    end
                end
            end
        end },
        { 10.0, function(d)
            enemyAway(d, false)
            d:set_hate(ALLY, BOSS, 1)
            d:command(COMMAND_GAUGE, { GAUGE, GAUGE_AWAY })
        end },
        { 11.0, function(d) talk(d, 37912) end },
        { 16.0, "middle" },
        { 24.0, rampage },
    })
end

-- 35083, from the middle: two cones, a circle and everything, with spots from its second use.
function rampage(director)
    if part ~= "last" then
        return
    end
    rampages = rampages + 1
    director:actor_use_action(BOSS, 35083)
    local casts = {
        { 35088, FACING_WEST }, { 35086, FACING_SOUTH }, { 35084, FACING_NORTH }, { 35935, FACING_WEST },
        { 35091, FACING_WEST }, { 35090, FACING_WEST }, { 35934, FACING_WEST }, { 35089, FACING_WEST },
        { 35933, FACING_SOUTH }, { 35087, FACING_SOUTH }, { 35932, FACING_NORTH }, { 35085, FACING_NORTH },
    }
    for _, cast in ipairs(casts) do
        helperCast(director, cast[1], MIDDLE, cast[2])
    end
    if rampages >= 2 then
        local sets = RAMPAGE_SPOTS[(rampages - 2) % #RAMPAGE_SPOTS + 1]
        for wave, set in ipairs(sets) do
            for _, spot in ipairs(set) do
                for _, action in ipairs(RAMPAGE_SPOT_ACTIONS[wave]) do
                    helperCast(director, action, { spot[1], 0.0, spot[2] })
                end
            end
        end
    end
    after(5.5, function(d) d:yell(ALLY, 16244) end)
    after(14.0, function(d) d:yell(ALLY, 16245) end)
    after(RAMPAGE_EVERY, rampage)
end

function bring(director)
    -- (The battle simulator's spawns return nothing: the layout IDs stand in there.)
    boss = director:spawn_bnpc(BOSS) or BOSS
    director:set_health_floor(BOSS, 1)
    director:spawn_bnpc(ALLY)
    director:set_health_floor(ALLY, 1)
    director:spawn_bnpc(ALLY_STAND_IN)
    director:hold_bnpc(ALLY_STAND_IN)
    for _, add in ipairs(ADDS) do
        add_ids[add] = director:spawn_bnpc(add) or add
        director:hold_bnpc(add)
        director:set_targetable(add, false, true)
        director:set_invulnerable(add, true)
    end
    helpers = {}
    for i = 1, HELPER_COUNT do
        helpers[i] = director:spawn_bnpc(HELPER) or HELPER
        director:hold_bnpc(helpers[i])
    end
end

function onSetup(director)
    director:set_sequence(1)
    -- The player down isn't a duty's wipe here (`onPlayerDeath`.)
    director:hold_wipe(true)
    part = 0
    later = {}
    epoch = 0
    dodges = 0
    dodged_at = -100
    struck_back = false
    qte = nil
    qte_asked = false
    gauge = nil
    rampages = 0
    next_helper = 0
    add_fallen = {}
    bring(director)
end

function onCommence(director)
    commenced_at = ticks
    for _, control in ipairs(CONTROL_SELF_DUTY_ACTIONS) do
        director:control_self(control[1], control[2])
    end
    director:command(COMMAND_TEXT_2, { TEXT_START })
    director:command(COMMAND_TEXT_1, { TEXT_START })
end

function pull(director)
    nextPart("open")
    talk(director, 37901)
    director:set_hate(ALLY, BOSS, 1)
    director:actor_use_action(ALLY, 35101, boss)
    -- It turns on the ally (its target from 5 s on in the clear, whoever had hit it more.)
    after(5.0, function(d) d:set_hate(BOSS, ALLY, 100000) end)
    schedule(OPEN)
    after(GATE_AT, gate)
end

-- A helper's warning landed on these (`effects:heard()`): as its status ends they have the moment to dodge.
function onActionLanded(director, layout_id, action_id, players, caster)
    if layout_id ~= HELPER or player_id == nil then
        return
    end
    if WARNINGS[action_id] then
        after(STATUS_WARNED_SECONDS - 0.5, function(d) d:gain_effect(player_id, STATUS_DODGE_NOW, 0, 0) end, true)
    elseif DODGED_ATTACKS[action_id] then
        -- (It hit them: the moment is over.)
        director:lose_effect(player_id, STATUS_DODGE_NOW)
        helperCast(director, ACTION_AFTER_HIT, bossSpot(), nil, player_id)
    end
end

-- One of the helpers' attacks did nothing to a player who was dodging (`effects:evaded_with`.) Two that land
-- together (35051 and 36051) are one dodge.
function onActionEvaded(director, layout_id, action_id, caster, evader)
    if ticks - dodged_at < 4 then
        return
    end
    dodged_at = ticks
    dodges = dodges + 1
    director:lose_effect(evader, STATUS_DODGE_NOW)
    helperCast(director, ACTION_AFTER_HIT, bossSpot(), nil, evader)
    local hint = not struck_back
    after(0.5, function(d)
        d:actor_control(evader, CONTROL_DODGED, { 0 })
        d:gain_effect(evader, STATUS_DODGED, 0, STATUS_DODGED_SECONDS)
        if hint then
            talk(d, TALK_DODGED)
            after(1.5, function(d2) d2:log_message(LOG_DODGED, {}) end, true)
        end
    end, true)
end

-- The player has struck back after a dodge (34515, whose script tells the director): no more hints.
function onPlayerAction(director, actor_id, action_id)
    if action_id == ACTION_STRIKE_BACK then
        struck_back = true
    end
end

-- What the battle put on the player doesn't leave with them.
function clearPlayer(director)
    if player_id == nil then
        return
    end
    for _, status in ipairs({ STATUS_WARNED, STATUS_DODGE_NOW, STATUS_DODGING, STATUS_DODGED, STATUS_QTE_PLAYER,
        STATUS_QTE_RESULT, STATUS_ENEMY_AWAY }) do
        director:lose_effect(player_id, status)
    end
end

-- Out to where the player came in from, the quest as it was.
function leave(director)
    if part == "lost" then
        part = "out"
        director:fail_quest_battle()
    end
end

function onPlayerDeath(director)
    if part == "won" or part == "lost" or part == "out" then
        return
    end
    nextPart("lost")
    later = {}
    clearPlayer(director)
    talk(director, TALK_LOST)
    director:play_scene(LOSS_SCENE, LOSS_SCENE_FLAGS, LOSS_SCENE_PARAMS, LOSS_EVENT_ARG)
    after(LOSS_OUT_AFTER, leave, true)
end

function onSceneFinished(director, scene)
    if scene == LOSS_SCENE then
        leave(director)
    end
end

function won(director)
    nextPart("won")
    later = {}
    clearPlayer(director)
    director:set_targetable(BOSS, false)
    director:set_invulnerable(BOSS, true)
    director:stop_cast(BOSS)
    for _, helper in ipairs(helpers) do
        director:stop_cast(helper)
    end
    director:objective(0)
    director:complete_quest_battle(QUEST_SEQUENCE_AFTER_WIN, false, FINISH_SCENE, FINISH_SCENE_FLAGS, nil, false, nil,
        FINISH_PARAMS)
end

function onActorDeath(director, layout_id, position)
    if part ~= "adds" then
        return
    end
    for _, add in ipairs(ADDS) do
        if add == layout_id then
            adds_left = adds_left - 1
            add_fallen[add] = true
            after(ADD_FADES_AFTER, function(d) d:fade_out_bnpc(add) end, true)
            if adds_left <= 0 then
                afterAdds(director)
            else
                -- The ally goes for another of them.
                for _, other in ipairs(ADDS) do
                    if not add_fallen[other] then
                        director:set_hate(ALLY, other, 1)
                        break
                    end
                end
            end
            return
        end
    end
end

function onUpdate(director, health, player_health, info)
    ticks = ticks + 1
    updating = true
    -- (Where everyone stands first: what's due this update is put where they are now.)
    local him = info ~= nil and observe(health, info) or nil
    runLater(director)
    if him ~= nil then
        watch(director, health, him)
    end
    updating = false
end

function observe(health, info)
    if info.player ~= nil then
        player_id = info.player.id
        player_at = { x = info.player.x, y = info.player.y, z = info.player.z }
    end
    local him, friend = info[BOSS], info[ALLY]
    if friend ~= nil then
        ally_id = friend.id or ALLY
        if friend.x ~= nil then
            ally_at = { x = friend.x, y = friend.y, z = friend.z }
        end
    end
    if him == nil then
        return nil
    end
    if him.x ~= nil then
        boss_at = { x = him.x, y = him.y, z = him.z }
    end
    if him.rotation ~= nil then
        boss_facing = him.rotation
    end
    boss_percent = health[BOSS] or boss_percent
    if him.hp ~= nil and him.max_hp ~= nil and him.max_hp > 0 then
        boss_percent = him.hp * 100 / him.max_hp
    end
    return him
end

function watch(director, health, him)
    local left = health[BOSS]
    -- The pull: it has someone to go for, or has been hit.
    if part == 0 and (him.target ~= nil or (left ~= nil and left < 100)) then
        pull(director)
    end
    -- The gauge while the four stand: 125 more each second, and full, the enemy comes back anyway.
    if part == "adds" and gauge ~= nil and ticks > gauge_since and (ticks - gauge_since) % 2 == 0 then
        setGauge(director, math.min(gauge + GAUGE_STEP, GAUGE_FULL))
        if gauge >= GAUGE_FULL then
            afterAdds(director)
        end
    end
    -- Its health at its floor (1 HP; the simulator's health is a percentage, 0.1 at the least for one still up.)
    local at_floor = (him.hp ~= nil and him.hp <= 1) or (left ~= nil and left <= 0.1)
    if at_floor and part ~= 0 and part ~= "won" and part ~= "lost" and part ~= "out" then
        won(director)
    end
end
