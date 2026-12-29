-- The Starlight Celebration crier (ENpcs 1058464 to 1058466: Old Gridania, Ul'dah and Limsa Lominsa's upper decks, on the
-- festival's layers): what's on and where, his client script's own scene 0. Nobody spoke to him in Bob's captures of the
-- event (0b3334f2 and 1e72789c, 2026-12-29), and his script hasn't been read, so this is a guess: scene 0 with HIDE_HOTBAR,
-- as nearly every custom talk of retail's begins, and nothing for the server to do with its answer.

function onTalk(target, player)
    player:play_scene(0, HIDE_HOTBAR, {})
end

function onReturn(scene, results, player)
    player:finish_event()
end
