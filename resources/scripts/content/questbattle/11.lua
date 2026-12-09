-- Quest battle: Chasing Shadows, for the quest of the same name (ManFst005_00445)
-- It takes place in a copy of the Central Shroud, so its BNpcs live in the fst_f1 drop-in (layer QB_ManFst005_001.)
-- Their layout IDs, health, when each wave arrives and who goes after whom come from Sapphire's script for this battle;
-- the start position and facing from retail (below).
--
-- The enemies only auto-attack, as on retail, but for the elm's Acorn Armageddon (ACTION_BIND, below).

-- Where retail puts the player and which way they face: their SpawnPlayer in Bob's Chronofoil capture (2026-10-14).
START_POSITION = { x = 322.29, y = -1.29, z = -320.7 }
START_ROTATION = -3.137

BNPC_BOSS = 3802315
BNPC_IDA = 3802271
BNPC_PAPALYMO = 3802272

-- The battle's outline (content/lib/Battle.lua). Yda, a pugilist, is there for the boss: up close, and once it's down
-- she finishes what's left, the toughest first. Papalymo, a thaumaturge, is the support: he takes the adds from range
-- (oldest first), stays near you, and heals you when you're low. Neither knows your class, so that's their job
-- whatever you play. The boss and the "B" enemies go after them, the "A" enemies after you.
BATTLE = Battle.new()
-- Roles: both are DPS by class. Yda (a pugilist) plays the tank: she takes the toughest enemy, the boss, on up close
-- (with no tank's tools, she doesn't pull enemies off others.) Papalymo (a thaumaturge) plays a ranged sub-DPS with
-- some support: the adds from range, staying near Yda and you, healing you when you're low.
BATTLE:ally(BNPC_IDA, { role = "tank", class_role = "dps", protect = false, focus = { "boss", "adds" }, order = "highest_hp" })
-- 10 yalms is his timeline's casting distance; how near he keeps to Yda and you is a guess until a recording shows it.
PAPALYMO_RANGE = 10
PAPALYMO_STAYS_WITHIN = 15
INITIAL_ENEMIES = { a = {}, b = { 4094218, 4094220 } }
-- What arrives as the boss's health drops to 75% and 45%, and 15 s after that. Sapphire has 50% for the second wave;
-- Bob's Chronofoil capture (2026-10-14, questkit battle-sim) shows it coming as the boss went from 45.8% to 43.7%. The
-- third came at about 25% in the first two captures and went by it until 2026-12-09, when his capture 06fceab1 (a
-- lancer) had the boss at 36.4% then: in all three it was 15.0 to 15.1 s after the second (as Underneath the
-- Sultantree's last pair.)
WAVES = {
    { health = 75, a = { 4094238, 4094239 }, b = { 4094232, 4094233 } },
    { health = 45, a = { 4094240, 4094471 }, b = { 4094474, 4094475 } },
    { after = 30, a = { 4094472, 4094473 }, b = {} },
}

-- The quest moves to this sequence when the battle is won.
QUEST_SEQUENCE_AFTER_WIN = 2
-- The director's sequence, as retail moves it along: 1 before the opening cutscene (the client's script shows the duty
-- objective for it), 2 the moment the fight starts (scene 60000, Kawari's onCommence; the Recorder's "8.5 seconds in"
-- was from entering, Bob's Chronofoil capture of 2026-10-14 shows), 3, 4 and 5 as each wave arrives, and 6 once it's
-- won. Losing sets it to 0xFE (the client shows "Duty Failed"), and the six seconds before sending the player
-- out are what Sapphire's quest battles do.
SEQUENCE_START = 1
SEQUENCE_FIGHTING = 2
SEQUENCE_FIRST_WAVE = 3
SEQUENCE_WON = 6
-- "Duty Complete" (sequence 6 and the win) comes 2 s after the last of them falls, as on retail: 2.0 to 2.1 s in
-- every capture of this battle and of Spirithold Broken's, Leia's Legacy's, Way Down in the Hole's and Underneath the
-- Sultantree's (Bob's Chronofoil captures, the last 18cc0a29 of 2026-12-09.)
WON_DELAY_UPDATES = 4
SEQUENCE_FAILED = 0xFE
-- How many updates (half a second each) to wait after the player falls before sending them out.
FAIL_DELAY_UPDATES = 12

-- Papalymo heals the player with Cure when they drop below this much health (in percent), at most every few seconds,
-- and says nothing as he does. Retail's one heal (Bob's capture c0a12d38 of 2026-10-14, a conjurer at 77 % of his
-- health; read again 2026-12-09) came with no line; 18cc0a29's archer never went below 85 % and wasn't healed. It was
-- below 50 % with a line in /say (PAPALYMO_BATTLETALK_04) until then.
ACTION_CURE = 120
HEAL_BELOW_HEALTH = 80
HEAL_COOLDOWN_UPDATES = 8

-- Ida and Papalymo's battle chatter, in the battle talk window (DirectorPopupMessage): who says it (their BNpcName and
-- portrait in this battle) and the content's text ID, from Bob's Chronofoil capture of retail (2026-10-14). When and in
-- what order is from Kawari Recorder's recording of retail, and the capture agrees: the first lines 5 seconds after
-- the fight starts, the first wave's 10 seconds after it arrives, each pair 5 seconds apart.
SPEAKER_PAPALYMO = { layout = BNPC_PAPALYMO, name = 1376, icon = 0x11dcc }
SPEAKER_IDA = { layout = BNPC_IDA, name = 1375, icon = 0x11dc4 }
LINES_START = { { SPEAKER_PAPALYMO, 126 }, { SPEAKER_IDA, 130 } }
LINES_START_DELAY = 10
LINES_WAVE = {
    [1] = { { SPEAKER_IDA, 131 }, { SPEAKER_PAPALYMO, 127 } },
}
LINES_WAVE_DELAY = 19
-- The first time the boss's 863 lands on each of them (it binds Yda and Papalymo), Papalymo yells "Curses! Not now!"
-- (NpcYell 118, a speech bubble) and Yda NpcYell 117, 2 s after it: Papalymo 1.3 s after in Bob's capture of
-- 2026-10-14 (c0a12d38) and 3.2 s in 18cc0a29 (2026-12-09, where the first 863 had landed on no one); Yda 2.8, 2.0 and
-- 1.6 s (06fceab1, 2026-12-09, where it never caught Papalymo, who never shouted.) Until 2026-12-09 they came 7 s after
-- the last wave, where the first capture's first 863 happened to fall.
ACTION_BIND = 863
-- The elm uses it 6 s after the last wave arrives (5.7 and 6.7 s in the two captures) and every 17.5 s after (17.4 and
-- 17.5), on Yda, its target; it catches whoever stands by her (both times Yda and Papalymo.)
BIND_AFTER_LAST_WAVE = 12
BIND_EVERY = 35
YELL_BOUND = { [BNPC_PAPALYMO] = 118, [BNPC_IDA] = 117 }
YELL_BOUND_DELAY = 4
-- Papalymo says this as the boss drops to 10 % (8.9 % in the first capture's sample after it was 11 %, 9.9 % in
-- 18cc0a29's); it went by the last wave's falling until 2026-12-09, which came 4.7 and 6 s before it.
LINE_BOSS_LOW = { { SPEAKER_PAPALYMO, 128 } }
BOSS_LOW_HEALTH = 10
-- How many updates apart lines said together are.
LINE_GAP_UPDATES = 10

-- Set once the battle is won or lost.
local over = false
-- Counts down after the player falls, see onUpdate.
local fail_in = nil
local won_in = nil
local bind_in = nil
local next_wave = 1

-- Papalymo's role, with his heal. He's described after Yda's so the tank is
-- known when he's placed.
BATTLE:ally(BNPC_PAPALYMO, {
    role = "dps",
    class_role = "dps",
    split = false,
    focus = { "adds", "boss" },
    order = "oldest",
    range = PAPALYMO_RANGE,
    keep_near = { anchors = { BNPC_IDA, Battle.PLAYER }, within = PAPALYMO_STAYS_WITHIN },
    heals = { {
        action = ACTION_CURE,
        targets = { Battle.PLAYER },
        below = HEAL_BELOW_HEALTH,
        every = HEAL_COOLDOWN_UPDATES / 2,
    } },
})
BATTLE:enemy(BNPC_BOSS, { group = "boss", attacks = BNPC_IDA })

-- The "A" enemies go after the player, the "B" ones after Papalymo.
function enemies(wave)
    local ids = {}
    for _, id in ipairs(wave.a) do
        BATTLE:enemy(id, { group = "adds" })
        table.insert(ids, id)
    end
    for _, id in ipairs(wave.b) do
        BATTLE:enemy(id, { group = "adds", attacks = BNPC_PAPALYMO })
        table.insert(ids, id)
    end
    return ids
end

-- Battle talk lines ({ speaker, text ID }) one after another (LINE_GAP_UPDATES apart), the first after `delay` updates.
function lines(list, delay)
    local steps = {}
    for n, line in ipairs(list) do
        local gap = n == 1 and (delay or 0) or LINE_GAP_UPDATES
        table.insert(steps, { gap, "talk", line[1], line[2] })
    end
    return steps
end

-- Each wave as the boss's health drops to it (or so long after the one before): its enemies, the director's
-- sequence, the lines.
local wave_in = nil
local next_timed_wave = nil
function waveArrives(director, n)
    if over then
        return
    end
    local wave = WAVES[n]
    BATTLE:spawn(director, enemies(wave))
    director:set_sequence(SEQUENCE_FIRST_WAVE + n - 1)
    if LINES_WAVE[n] ~= nil then
        BATTLE:steps(lines(LINES_WAVE[n], LINES_WAVE_DELAY))
    end
    local following = WAVES[n + 1]
    if following == nil then
        bind_in = BIND_AFTER_LAST_WAVE
    elseif following.after ~= nil then
        wave_in = following.after
        next_timed_wave = n + 1
    end
end
for n, wave in ipairs(WAVES) do
    if wave.health ~= nil then
        BATTLE:onHealth(BNPC_BOSS, wave.health, function(director)
            waveArrives(director, n)
        end)
    end
end
BATTLE:onHealth(BNPC_BOSS, BOSS_LOW_HEALTH, function()
    if not over then
        BATTLE:steps(lines(LINE_BOSS_LOW))
    end
end)

local shouted = {}
local yells_due = {}
function onActionLandedOnNpcs(director, layout_id, action_id, npcs, caster)
    if over or layout_id ~= BNPC_BOSS or action_id ~= ACTION_BIND then
        return
    end
    for _, npc in ipairs(npcs) do
        if YELL_BOUND[npc] ~= nil and not shouted[npc] then
            shouted[npc] = true
            table.insert(yells_due, { YELL_BOUND_DELAY, npc, YELL_BOUND[npc] })
        end
    end
end

function onSetup(director)
    director:set_sequence(SEQUENCE_START)
end

function onCommence(director)
    director:set_sequence(SEQUENCE_FIGHTING)
    BATTLE:spawn(director, { BNPC_IDA, BNPC_PAPALYMO })
    BATTLE:spawn(director, { BNPC_BOSS })
    BATTLE:spawn(director, enemies(INITIAL_ENEMIES))
    BATTLE:steps(lines(LINES_START, LINES_START_DELAY))
end

-- health: the health (in percent) of every living NPC, by layout ID
-- player_health: the player's health in percent (nil if they're not here)
-- info: everyone's real numbers and position (see Battle:update)
function onUpdate(director, health, player_health, info)
    if fail_in ~= nil then
        fail_in = fail_in - 1
        if fail_in <= 0 then
            fail_in = nil
            director:fail_quest_battle()
        end
        return
    end
    if won_in ~= nil then
        won_in = won_in - 1
        if won_in <= 0 then
            won_in = nil
            director:set_sequence(SEQUENCE_WON)
            director:complete_quest_battle(QUEST_SEQUENCE_AFTER_WIN)
        end
        return
    end
    if over then
        return
    end
    if wave_in ~= nil then
        wave_in = wave_in - 1
        if wave_in <= 0 then
            wave_in = nil
            waveArrives(director, next_timed_wave)
        end
    end
    local still_due = {}
    for _, due in ipairs(yells_due) do
        due[1] = due[1] - 1
        if due[1] <= 0 then
            director:yell(due[2], due[3])
        else
            table.insert(still_due, due)
        end
    end
    yells_due = still_due
    if bind_in ~= nil then
        bind_in = bind_in - 1
        if bind_in <= 0 and BATTLE.alive[BNPC_BOSS] ~= nil then
            director:use_action(BNPC_BOSS, ACTION_BIND, BNPC_IDA)
            bind_in = BIND_EVERY
        end
    end
    BATTLE:update(director, health, player_health, info)
end

function onActorDeath(director, layout_id, position)
    if over then
        return
    end
    BATTLE:died(director, layout_id)
    if BATTLE:enemiesLeft() == 0 and BATTLE.alive[BNPC_BOSS] == nil then
        over = true
        BATTLE:clearSteps()
        won_in = WON_DELAY_UPDATES
    end
end

-- Losing sends you back to where you entered, still on the same step of the quest, so you can try again.
function onPlayerDeath(director)
    if over then
        return
    end
    over = true
    BATTLE:clearSteps()
    director:set_sequence(SEQUENCE_FAILED)
    fail_in = FAIL_DELAY_UPDATES
end
