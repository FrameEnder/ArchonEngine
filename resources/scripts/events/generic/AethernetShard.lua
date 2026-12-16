-- Generic aetheryte, use this for all of the aethernet shards

-- Scenes
SCENE_00000                 = 00000 -- does nothing
SCENE_00001                 = 00001 -- does nothing
SCENE_SHOW_MENU             = 00002 -- aetheryte menu
SCENE_HAVE_AETHERNET_ACCESS = 00003 -- "you have aethernet access" message and vfx
SCENE_00100                 = 00000 -- "According to the message engraved in the base, special permission is required to use this aetheryte." (Eulmore-specific)
SCENE_00200                 = 00200 -- "The aetheryte has ceased functioning." (Eulmore-specific)

function aetheryteId()
    return EVENT_ID & 0xFFFF
end

-- EventAction "Attuning": the attunement animation with a 5 second progress bar (Sapphire's ACTION_ATTUNE.)
EVENT_ACTION_ATTUNE = 19

function onTalk(target, player)
    if not player:has_aetheryte(aetheryteId()) then
        -- Attune first, the rest happens once the progress bar finishes (see onEventActionCast.)
        player:event_action(EVENT_ACTION_ATTUNE)
        return
    end

    player:play_scene(SCENE_SHOW_MENU, HIDE_HOTBAR, {0})
end

function onEventActionCast(player)
    -- The city's last shard (the aethernet's other destinations come with it) plays the scene with {2, 2}: Ul'dah's
    -- shard 42 with the gates and the airship landing, 45, 46 and 93 (Bob's Chronofoil capture 7a4214b7,
    -- 2026-11-17; shards 43 and 48 before it had {1, 1}.)
    local last = player:completes_aethernet(aetheryteId())
    player:unlock_aetheryte(1, aetheryteId())
    -- "You have aethernet access" and its effect, then the event ends. Flags and params as retail sent them (Bob's
    -- Chronofoil capture of 2026-10-18, an aethernet shard in Limsa Lominsa: scene 3, 0x2001, {1, 1}.)
    local kind = last and 2 or 1
    player:play_scene(SCENE_HAVE_AETHERNET_ACCESS, HIDE_HOTBAR | NO_DEFAULT_CAMERA, {kind, kind})
end

function onReturn(scene, results, player)
    local AETHERNET_MENU_CANCEL = 0
    local destination = results[1]

    if scene == SCENE_SHOW_MENU then
        if destination ~= AETHERNET_MENU_CANCEL then
            player:finish_event() -- Need to finish the event here, because warping does not return to this callback (the game will crash or softlock otherwise)

            local builder = WarpBuilder()
            builder:with_vfx(112)
            builder:with_type(WARP_TYPE_TOWN_TRANSLATE)
            builder:with_visibility(PLAYER_VISIBILITY_FADE_OUT)
            builder:with_flags(PREPARE_ZONING_FLAG_UNK2)
            builder:to_aetheryte(destination)

            player:warp(builder)
            return
        end
    --elseif scene == HAVE_AETHERNET_ACCESS then
        -- TODO: attunement logic
    end

    player:finish_event()
end
