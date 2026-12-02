-- Generic handler for Warps (lifts, doors, ferries, airship ticketers): a yes/no, then the warp.
--
-- As retail played them (Bob's Chronofoil captures cc62ad94 and deaf7e28; the Warp and WarpCondition sheets, read
-- through `player:warp_info`):
-- * When the player meets the warp's WarpCondition (its quests, class level and fare) and it has a
--   ConditionSuccessEvent, that DefaultTalk plays first, nested (EventStart type 7, its scene 0, flags 0x2000), then
--   the question (Aleport's ferry, warp 37; the lift to Chocobo Square, warp 105).
-- * When the player doesn't meet it, the ConditionFailEvent plays instead of the question, and nothing else happens:
--   the client itself refuses the question then (error code 50, Bob's bundle 20261029-154412: the Ul'dah ticketers,
--   warps 29 and 30, with too little gil; the Gold Saucer's, warp 108, before It Could Happen to You). Retail's fail
--   talk wasn't captured; it's played the way the success talk is.
-- * Yes (results[1] == 1) on a warp with a StartCutscene (the airships) plays scene 1000 (retail's flags 0x482402, warp
--   31: the cutscene of the flight), then warps. The fare (WarpCondition's Gil) is taken as the warp goes (retail's
--   gil slot update came with PrepareZoning: Aleport's 40 gil, Limsa Lominsa to Ul'dah's 120.)
-- * Yes on a residential ferry skipper's warp (upstream Kawari's: one that goes to a housing ward, or is in one, going
--   out or to another) opens the housing menu, the HousingExitRange event nested with the warp's territory, which
--   warps itself or says to leave by this warp.

CONTINUES_AFTER_NESTED = true

SCENE_QUESTION = 0
SCENE_TRIP = 1000

TRIP_FLAGS = 0x482402

warp = nil
refused = false

function talk(player, default_talk)
    player:start_event(default_talk, EVENT_TYPE_NEST, 0)
    player:play_scene(0, HIDE_HOTBAR, {})
end

function onTalk(target, player)
    warp = player:warp_info(EVENT_ID)
    refused = false
    if not warp.met and warp.fail_event ~= 0 then
        refused = true
        talk(player, warp.fail_event)
        return
    end
    if warp.met and warp.success_event ~= 0 then
        talk(player, warp.success_event)
        return
    end
    player:play_scene(SCENE_QUESTION, HIDE_HOTBAR, {0})
end

function go(player)
    if warp ~= nil and warp.gil > 0 then
        player:modify_currency(CURRENCY_GIL, -warp.gil)
    end
    -- The event ends after the warp's PrepareZoning, as retail's (ActorControlSelf 147 with the warp between them:
    -- the Wolves' Den ferry, warp 131131, Bob's Chronofoil capture 7a4214b7; `ZoneConnection::warp_prepared`.)
    player:warp(EVENT_ID)
end

function onReturn(scene, results, player)
    if scene == SCENE_QUESTION and results[1] == 1 then
        -- This should use a residental menu if:
        -- * You are going *to* a ward, for Ferry Skippers goig in (to a ward)
        -- * You are *in* a ward already, for Ferry Skippers going out (into the world) or going to another housing territory
        local target_territory = GAME_DATA:get_warp_territory_type(EVENT_ID)
        if internal_housing_row(target_territory) ~= nil or internal_housing_row(player.zone.id) ~= nil then
            -- open the housing menu
            player:start_event(HOUSING_EXIT_RANGE, EVENT_TYPE_NEST, 0)
            player:play_scene(0, HIDE_HOTBAR | NO_DEFAULT_CAMERA, {target_territory})
            return
        end
        if warp ~= nil and warp.cutscene ~= 0 then
            player:play_scene(SCENE_TRIP, TRIP_FLAGS, {})
            return
        end
        go(player)
        return
    end

    if scene == SCENE_TRIP then
        go(player)
        return
    end

    player:finish_event()
end

function onNestedEventFinished(handler, results, player)
    if handler == HANDLER_TYPE_EXIT_RANGE then
        if results[1] == 1 then
            -- ExitRange told us to warp out of the residental district (the event ends after the warp's
            -- PrepareZoning, `go`.)
            go(player)
        else
            player:finish_event()
        end
        return
    end

    -- The WarpCondition's talk is over: nothing more when it refused, the question otherwise.
    if refused then
        player:finish_event()
    else
        player:play_scene(SCENE_QUESTION, HIDE_HOTBAR, {0})
    end
end
