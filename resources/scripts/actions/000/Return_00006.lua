function doAction(player, in_combo)
    -- The fork's (kept over upstream's WarpBuilder of 2026-12): warp type 7, and what PrepareZoning hides by where
    -- the home point is (0x02 within a zone, 0x0A to another, as retail; `server/zone.rs`, `warp_appearance`.)
    -- Upstream's builder sets 0x0A either way.
    player:return_to_homepoint()

    return EffectsBuilder()
end
