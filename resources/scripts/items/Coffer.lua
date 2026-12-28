-- Coffers (ItemAction's actions 4647 and 29153): what each holds is in `resources/data/coffers.json`, read by the
-- server (`servers/world/src/coffers.rs`), which gives it 1.65 s after the use, as retail does
-- (`player:open_coffer`.)
function doAction(player, item_id)
    player:open_coffer(item_id)
    return EffectsBuilder()
end
