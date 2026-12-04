-- Quest: You Have Selected Regicide
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Connor's Chronofoil capture af05916c (2026-11-07/09) (fixture tools/questkit/fixtures/1190.json):
-- Sequence 0:
--   ACTOR0 (E-Sumi-Yan): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Kuplo Kopp): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   walking into EVENTRANGE0: scene 3 (SET_BASE | INVIS_ENPC | INVIS_AETHERYTE | HIDE_HOTBAR, a yield) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   ACTOR6 (Kuplo Kopp): scene 8 (HIDE_HOTBAR) -> sequence 4, notices [[2, []]], unlock 565
-- Sequence 4:
--   walking into EVENTRANGE1: scene 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   walking into EVENTRANGE2: scene 12 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   walking into EVENTRANGE3: scene 13 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   walking into EVENTRANGE4: scene 14 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   walking into EVENTRANGE5: scene 15 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   EOBJECT0 (barrier threshold): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 5, notices [[3, []]]
-- Sequence 5:
--   ACTOR7 (Kuplo Kopp): scene 20 (HIDE_HOTBAR) -> sequence 6, notices [[4, []]]
-- Sequence 6:
--   EOBJECT2 (barrier threshold): scene 23 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (19), 24 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), 25 (SET_BASE | INVIS_ENPC | INVIS_AETHERYTE | HIDE_HOTBAR) -> sequence 7, notices [[5, []]], content 20011
-- Sequence 7:
--   clearing INSTANCEDUNGEON0 -> sequence 8
-- Sequence 8:
--   entering the zone: scene 32 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[7, []]]
-- Sequence 255:
--   ACTOR9 (Pukni Pakk): scene 35 (HIDE_HOTBAR, a yield) -> completed

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- Which step of the quest this event is (the sequence notes above), the scene after a progress bar, and the reward
-- the player picked (the scenes after it show it.)
step = nil
after_bar = nil
chosen = 0

-- By hand (2026-12-03, Bob's marks: "hostile presences should attacked guarded entity first", "I shouldn't be able to
-- re-activate the same hostile presence spot in the same run", "I was able to activate hostile presences even though
-- I was not escorting Kuplo Kopp"): Kuplo Kopp walking with you (ENEMY0) is an escort (`player:spawn_quest_escort`,
-- server/escort.rs: he follows, never fights, and whatever a range brings out goes for him first.) What he says and
-- does, from Bob's Chronofoil capture a6893e03 and Connor's af05916c: NpcYell rows along the way (the first as he
-- sets off), with you far off, as he's ambushed and in turn while something is after him, and the ActionTimelines
-- before those last two.
ESCORT = {
    follow = { 1937, 1939, 1938 },
    far = 1940,
    ambushed = 1941,
    fight = { 1942, 1943, 1944 },
    ambushed_timeline = 768,
    fight_timeline = 954,
}

-- How near the threshold's talk wants him (a guess: twice what he goes on beyond, so he's by you or on his last steps.)
ESCORT_NEAR = 8.0

-- A range's ambush comes only with the escort out, and once for each escort: retail started and finished the
-- range's event with nothing in it when Bob walked in after his escort had fallen (range 1) and into one he'd
-- already sprung (range 6), and played it again for the next escort.
function ambush(player, range, scene, as_step)
    if not player:escort_ambush(range) then
        player:finish_event()
        return
    end
    step = as_step
    play(player, scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
end

function play(player, scene, flags, params)
    current_scene = scene
    player:play_scene(scene, flags, params or {})
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR6 then
        step = 4
        play(player, 8, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR6 then
        -- By hand (2026-12-02): Kuplo Kopp again, when the one walking with you is lost. Bob's Chronofoil capture
        -- a6893e03: his escort (ENEMY0) fell to the first ambush, LogMessage 3703 said so, and talking to ACTOR6
        -- played scene 17 and brought the escort out again 1.7 s on; the ranges' ambushes came again as he walked
        -- into them. (With the escort still out the talk is the same line and brings out nobody new: sceneFinished.)
        step = 100
        play(player, 17, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == EOBJECT0 then
        -- Only with him by you (Bob's mark of 2026-12-04: "you shouldn't be able to interact with this unless kuplo
        -- kopp is nearby"). Retail's without him wasn't tried: he was 2.8 yalms from Bob and 1.6 from Connor, who
        -- had run 49 yalms ahead and talked as he caught up. How near is a guess: ESCORT_NEAR.
        if not player:escort_within(ESCORT_NEAR) then
            player:finish_event()
            return
        end
        step = 10
        play(player, 9, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR7 then
        step = 11
        play(player, 20, HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == EOBJECT2 then
        step = 12
        play(player, 23, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR9 then
        step = 15
        play(player, 35, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- By hand (2026-12-02): the escort (ENEMY0) falling is told to the one it walked with (the server credits a quest's
-- NPC's owner with its defeat): retail's event LogMessage 3703 with its Defeated (Bob's capture a6893e03.)
function onBNpcKill(base_id, layout_id, player)
    if layout_id == ENEMY0 and player:get_quest_sequence(EVENT_ID) == 4 then
        player:event_log_message(EVENT_ID, LOGMESSAGE0, {})
    end
end

function onEnterTrigger(player, arg)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 2 and arg == EVENTRANGE0 then
        step = 3
        play(player, 3, SET_BASE | INVIS_ENPC | INVIS_AETHERYTE | HIDE_HOTBAR)
        return
    elseif sequence == 4 and arg == EVENTRANGE1 then
        ambush(player, arg, 11, 5)
        return
    elseif sequence == 4 and arg == EVENTRANGE2 then
        ambush(player, arg, 12, 6)
        return
    elseif sequence == 4 and arg == EVENTRANGE3 then
        ambush(player, arg, 13, 7)
        return
    elseif sequence == 4 and arg == EVENTRANGE4 then
        ambush(player, arg, 14, 8)
        return
    elseif sequence == 4 and arg == EVENTRANGE5 then
        ambush(player, arg, 15, 9)
        return
    elseif sequence == 4 and arg == EVENTRANGE6 then
        -- By hand (2026-12-02): the seventh range, which Connor's run never walked into (Bob's capture a6893e03:
        -- scene 16, then ENEMY11, ENEMY13 and ENEMY12 in that order.)
        ambush(player, arg, 16, 101)
        return
    end
    player:finish_event()
end

function onEnterTerritory(player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 8 then
        step = 14
        play(player, 32, SET_BASE | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onDutyCleared(content_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 7 and content_id == INSTANCEDUNGEON0 then
        -- Out of the duty at POPRANGE0 in 152 wherever it was queued from, as retail (ZoneInit's pop range and
        -- position, rotation the client's first; Connor's Chronofoil capture af05916c.)
        player:set_duty_exit(TERRITORYTYPE0, { x = -315.55, y = 11.92, z = -34.56 }, 1.435)
        player:quest_sequence(EVENT_ID, 8)
    end
end

function onEventActionCast(player)
    if after_bar ~= nil then
        local scene = after_bar
        after_bar = nil
        play(player, scene.scene, scene.flags)
        return
    end
    player:finish_event()
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    if step == 1 and scene == 0 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 1, HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 3 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 100 and scene == 17 then
        if not player:escort_out() then
            player:spawn_quest_escort(ENEMY0, ESCORT)
        end
    elseif step == 4 and scene == 8 then
        player:spawn_quest_escort(ENEMY0, ESCORT)
        player:unlock(565)
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 5 and scene == 11 then
        player:spawn_quest_bnpc(ENEMY1)
    elseif step == 6 and scene == 12 then
        player:spawn_quest_bnpc(ENEMY4)
        player:spawn_quest_bnpc(ENEMY3)
        player:spawn_quest_bnpc(ENEMY2)
    elseif step == 7 and scene == 13 then
        player:spawn_quest_bnpc(ENEMY5)
    elseif step == 8 and scene == 14 then
        player:spawn_quest_bnpc(ENEMY7)
        player:spawn_quest_bnpc(ENEMY6)
    elseif step == 101 and scene == 16 then
        player:spawn_quest_bnpc(ENEMY11)
        player:spawn_quest_bnpc(ENEMY13)
        player:spawn_quest_bnpc(ENEMY12)
    elseif step == 9 and scene == 15 then
        player:spawn_quest_bnpc(ENEMY10)
        player:spawn_quest_bnpc(ENEMY9)
        player:spawn_quest_bnpc(ENEMY8)
    elseif step == 10 and scene == 9 then
        -- He's where he was going: he fades with the new sequence and is gone 1.1 s on (server/escort.rs.)
        player:dismiss_quest_escort()
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 11 and scene == 20 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 6)
    elseif step == 12 and scene == 23 then
        after_bar = { scene = 24, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SYMPATHY)
        return
    elseif step == 12 and scene == 24 then
        play(player, 25, SET_BASE | INVIS_ENPC | INVIS_AETHERYTE | HIDE_HOTBAR)
        return
    elseif step == 12 and scene == 25 then
        player:unlock_content(INSTANCEDUNGEON0)
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 7)
    elseif step == 14 and scene == 32 then
        player:event_notice(EVENT_ID, 7, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 15 and scene == 35 then
        if results[1] ~= 1 then
            -- The reward window closed: the quest stays open.
            if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
                player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
            end
            player:finish_event()
            return
        end
        chosen = results[2] or 0
        player:finish_event()
        player:finish_quest(EVENT_ID, chosen)
        return
    end

    player:finish_event()
end

function onYield(scene, id, results, player)
    sceneFinished(scene, results, player)
end

function onReturn(scene, results, player)
    sceneFinished(scene, results, player)
end
