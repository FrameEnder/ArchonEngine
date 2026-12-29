-- Presence Of Mind (Lv. 30)
-- Casts, recasts and auto-attacks are 20% quicker while active: its effect says so (-20, 457 of 457 on retail), and the
-- server's `modifiers::haste` does it.
DURATION = 15.0
SACRED_SIGHT_STACKS = 3
SACRED_SIGHT_DURATION = 30.0

function doAction(player, in_combo)
    effects = EffectsBuilder()
    effects:gain_effect_self(EFFECT_PRESENCE_OF_MIND, 0, DURATION, -20)

    -- "Enhanced Presence of Mind" grants Sacred Sight, which enables Glare IV
    if player:has_trait(TRAIT_ENHANCED_PRESENCE_OF_MIND) then
        effects:gain_effect_self(EFFECT_SACRED_SIGHT, SACRED_SIGHT_STACKS, SACRED_SIGHT_DURATION)
    end

    return effects
end
