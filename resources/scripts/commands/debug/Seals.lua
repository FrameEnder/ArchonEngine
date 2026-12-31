required_rank = GM_RANK_DEBUG
command_sender = "[seals] "

-- The Storm, Serpent and Flame Seals are items 20 to 22, in the companies' order.
local SEALS_BEFORE_FIRST <const> = 19

function onCommand(player, args, name)
    local amount = tonumber(args[1])
    local company = player.active_grand_company

    if amount == nil or company == 0 then
        printf(player, "Usage: !seals <amount>, once you're in a Grand Company.")
        return
    end
    player:modify_currency(SEALS_BEFORE_FIRST + company, math.floor(amount))
    printf(player, "Added %s company seals.", math.floor(amount))
end
