-- Elixirs (ItemAction 849): HP and MP, worked out in Items.lua. `arg` is the HP in its low 16 bits, the MP in its high.
function doAction(player, arg)
    local effects = EffectsBuilder()
    effects:heal(arg % 65536)
    effects:restore_mp(arg // 65536)

    return effects
end
