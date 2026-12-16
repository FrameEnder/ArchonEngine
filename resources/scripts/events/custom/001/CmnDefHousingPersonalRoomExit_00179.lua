-- Generic room exit shared by all FC private chambers

-- Scenes
SCENE_MENU = 00000 -- Menu

function onTalk(target, player)
    player:play_scene(SCENE_MENU, HIDE_HOTBAR, {0})
end

function onReturn(scene, results, player)
    local LEAVE_CHAMBERS <const> = 2
    if results[1] == LEAVE_CHAMBERS then
        -- Fork: upstream's bare `return` here (2026-12-10) doesn't compile with statements after it, which left the
        -- script unloaded; the same early return, written so that it loads.
        do return end
        player:finish_event()
        player:go_to_old_location(WARP_TYPE_NORMAL)
    end
    
    player:finish_event()
end

function onYield(scene, yield_id, results, player)
    player:resume_event(SCENE_MENU, yield_id, {0})
end
