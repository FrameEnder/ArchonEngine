-- Potions thrown at an enemy (ItemAction 841): weak ones work up to level 20, plain ones 35, potent ones 50, each
-- with the status and duration its own description gives (Data[0], 314 to 324, isn't a Status row.) What the Poison
-- does each tick isn't in the client's data, nor recorded: it's only the status here. `arg` is the item.
FIRST_POTION = 4574
-- { status, seconds }: Poison, Blind, Silence, Sleep, Paralysis, in the items' order.
STATUS_POTIONS = { { 18, 15 }, { 15, 12 }, { 7, 1 }, { 3, 20 }, { 17, 10 } }
HIGHEST_LEVEL = { 20, 35, 50 }

function doAction(player, arg)
    local effects = EffectsBuilder()
    local index = arg - FIRST_POTION
    local potion = STATUS_POTIONS[index % #STATUS_POTIONS + 1]
    local highest = HIGHEST_LEVEL[index // #STATUS_POTIONS + 1]
    if highest ~= nil and player.target_level <= highest then
        effects:gain_effect(potion[1], 0, potion[2])
    end

    return effects
end
