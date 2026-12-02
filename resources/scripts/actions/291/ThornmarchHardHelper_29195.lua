-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): a helper's 29195, which Boss Mod has as the towers'
-- answer to one nobody stood in, on everyone (github.com/awgil/ffxiv_bossmod, RealmReborn/Trial/T08ThornmarchH).
-- Never seen on retail (Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run, eight players at level
-- 50): all four towers were stood in), so its damage is a guess: the moogles' own 29211 (`Helper_9020.json`).

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end
