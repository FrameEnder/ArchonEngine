-- Coming back below a quest's level: loaded by the server after a quest's own script, its side talks and its travel, with
-- QUEST_END = { actor = who it ends with (the Quest sheet's TargetEnd), level = the level it asks (ClassJobLevel) }.
--
-- Retail doesn't take a quest's end from a class below its level: Dashing through the Starlight (5464, level 15) as a
-- level 4 Beastmaster played scene 0x8001 (flags NO_DEFAULT_CAMERA | HIDE_HOTBAR), a scene of the client's own that no quest
-- script has, and finished the event with nothing changed; 16 s and a gear set later, at 53, the quest's own scenes came
-- (Bob's Chronofoil capture 1e72789c, 2026-12-29.) Seen once; but none of the 457 other quests finished in Bob's and
-- Connor's captures was below its level. The steps before the last aren't held to it (that character did them at 4.)

local script_onTalk = onTalk
local script_onReturn = onReturn

SCENE_BELOW_LEVEL = 0x8001

local turned_away = false

function onTalk(target, player)
    turned_away = BASE_ID == QUEST_END.actor and player.level < QUEST_END.level
        and player:get_quest_sequence(EVENT_ID) == 255
    if turned_away then
        player:play_scene(SCENE_BELOW_LEVEL, NO_DEFAULT_CAMERA | HIDE_HOTBAR, {})
        return
    end
    if script_onTalk ~= nil then
        script_onTalk(target, player)
    else
        player:finish_event()
    end
end

function onReturn(scene, results, player)
    if turned_away then
        turned_away = false
        player:finish_event()
        return
    end
    if script_onReturn ~= nil then
        script_onReturn(scene, results, player)
    end
end
