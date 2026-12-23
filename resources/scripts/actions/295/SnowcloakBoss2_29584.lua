-- Updrift: Snowcloak's second boss's (BNpcBase 14711) 3.7 s cast on everyone: 446 to the player, and up into the air
-- where they stand (an effect of kind 62 with GimmickJump row 64 and 173: `effects:toss`), all four each time. From
-- Bob's Chronofoil capture 44b21690 (2026-12-23, visit 0.4: Snowcloak, territory 1062, one run with Duty Support). Its
-- area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 100
local TOSS_GIMMICK_JUMP = 64
local TOSS_VALUE = 173

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))
    effects:toss(TOSS_GIMMICK_JUMP, TOSS_VALUE)

    return effects
end
