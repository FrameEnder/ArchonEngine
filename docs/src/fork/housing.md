# Housing

Plots, estate halls, apartments and wards are upstream Kawari's (merged on 2026-12-16, [Upstream Merges](upstream.md));
getting to a district and building a hall are in [Travel](travel.md#residential-districts). This page is what the fork
adds.

## Furnishings are kept

Upstream moves a furnishing out of the player's bags into a house inventory (`HousingInventory`: the garden's placed
items 25001 and storeroom 27000, an interior's eight placed-items containers and eight storeroom ones, 50 slots each)
and shows it, but kept that inventory in the session alone: at the next login the furnishing was gone from the plot
and from the game (Bob's mark of 2026-12-16, a garden furnishing bought an hour before). The `house_exterior` and
`house_interior` tables had `inventory` and `storeroom` columns nothing wrote.

| What | Where |
|---|---|
| A house's furnishings saved | `inventory`: the placed-items containers and where each furnishing stands (`StoredFurnishings`: `pages`, `placed` of container, slot, position, rotation), as JSON. `storeroom`: the storeroom's containers. `WorldDatabase::set_house_furnishings`, `find_house_furnishings` |
| Whose house | `ZoneConnection::furnishing_house`: in a ward, the player's own plot there (the garden); indoors, the house or apartment the instance is of, if they own it. Anywhere else, and at anyone else's house, nothing can be placed, moved or taken (upstream let anyone) |
| Taken up | At every zone change (`load_house_furnishings`, before the ward's or the interior's lists go out): the house's saved furnishings, or none |
| Saved | After each change, at once: a furnishing placed or put in the storeroom (`PlaceFurniture`), moved or turned (`TranslateFurniture`), taken back to the bags or the storeroom (`MoveHousingItemToInventory`). `main.rs` |
| Shown to everyone in the ward | FurnitureList, 15 lists of 100 for the division: `find_furniture_in_ward`. Each plot has a block of entries of its own, the plots in order, 40 entries for a small plot, 60 for a medium one, 80 for a large one (`garden_block`), a furnishing at its slot in its plot's block. Retail's lists name no house (all ones) |
| Shown indoors | FurnitureList, 6 lists of 100, a furnishing at its slot counted through the interior's containers (50 to each): `find_house_furniture` |

The entry's number is the furnishing's row in HousingYardObject or HousingFurniture, its low 12 bits
(`get_furniture_item_id`), the same as the packet that places one.

**From retail** (Bob's Chronofoil capture b7cee495, the Lavender Beds' first lists): the 15 lists are 2,416 bytes each
with house `ffffffffffffffff`, estate type 255 and 0 for outdoors. The furnishings of the plots whose entrances were in
sight began at entries 480, 520, 700, 740 and 800 for the tenth, eleventh, fifteenth, sixteenth and seventeenth plots
(told by where they stood), every plot's began at a multiple of 20, and no plot's ran past 80; 18 small, 9 medium and
3 large plots come to the 1,500. The plots' sizes weren't read from the sheet (no game data in a session.)

Also upstream's and put right: the garden's storeroom was given the placed items' container number, so a furnishing
put there was told to the client, and looked for, among the placed ones.

Tests: `a_house_s_furnishings_outlast_the_session`, `a_ward_s_garden_furnishings_lie_plot_by_plot`
(`server/bundle_tests.rs`).
