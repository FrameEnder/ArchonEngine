# Zodiark

Zodiark (`FrameEnder/Zodiark`, Flask, currently **2.39.0** on `main`, which `UI-Redesign` was
merged into on 2026-11-14, and on `Windows`; it was Kawari Web until 2.26.0 and ArchonEngine ControlPanel until 2.39.0) runs beside the server in its own container. Its README is the user guide
(setup, pages, service, forges, builds); this page is about **how its features work** and how they depend on the fork.
Code: `kawari_core/` (logic, no Flask) and `kawari_web/` (blueprints, templates). The repository, the Python packages
(`kawari_web`, `kawari_core`), the container and the systemd unit keep their `kawari-web` names, so nothing installed
has to move.

## The Windows branch (2026-11-14)

`Windows` is the same Zodiark on Windows, still in Podman, kept feature for feature with `main`: every change on
`main` is merged into it in the same session (both branches' `CLAUDE.md` say so; the Windows one says how). Podman for
Windows runs containers in a Linux VM (`podman machine`, WSL2), so everything in a container is shared and unchanged:
Zodiark's image, the game server, the source build, kawari-questdump. What runs outside a container differs:

* **`run.ps1`** (for `run.sh`): starts the machine, finds its API socket with `podman info`'s RemoteSocket (rootless
  `/run/user/1000/podman/podman.sock`, rootful `/run/podman/podman.sock`) and mounts it, builds for uid 1000 (the
  machine's user), keep-id only on a rootless machine, and passes the data folder as the machine sees it:
  `KAWARI_HOST_DATA_DIR=/mnt/c/Users/<you>/.kawari`.
* **Paths** (`kawari_web/winpaths.py`): the API resolves bind mounts in the machine, which doesn't know `C:\...`; the CLI
  would translate them, the API doesn't. `machine_path` turns `C:\x` into `/mnt/c/x` for every mount source
  (`podman_api.container_spec`, so the server's game folder from Setup, the build's and questdump's mounts), for
  settings.conf's `DATA_DIR` and for `KAWARI_HOST_DATA_DIR`.
* **`install-service.ps1`** (for `install-service.sh` and the Quadlet unit): a log-on scheduled task starts the machine
  and the container; `podman-restart` enabled in the machine brings back every `unless-stopped` container (Zodiark
  and the game server); `-Firewall` adds Windows Firewall rules for Zodiark's port and 21058-21063.
* **`diagnose.ps1`** (for `diagnose.sh`), the pages' Linux instructions given in PowerShell (Overview, Setup's game
  path), `os.getuid` and `AF_UNIX` guarded for Python run on Windows itself.

Checked with Flask's test client (a Windows game path and data folder from settings.conf reach the server's container
spec as `/mnt/c/...`; the pages render). Not run on Windows yet; the PowerShell scripts were reviewed, not executed.

## What it touches on the server

| Data | Read/write | Used by |
|---|---|---|
| `login.db` | read/write | accounts (one account for the site and the game launcher), password changes |
| `world.db` | read; writes only for logged-out characters (and `mail`, and the `marketboard_*` settings) | profiles, Progress, Quest Lab character setup, Shop gil and delivery, Marketboard prices |
| `config.yaml` | read/write | Dashboard config editor, Diagnostics toggling `world.packet_capture` |
| The active server image | runs throwaway containers | `kawari-questdump` (Quest Lab, Progress index, Shop item list) |
| `<data>/quest-dumps/` | written by questdump | `quest-index.json`, `item-index.json`, `marketboard-categories.json`, `class-index.json`, `action-index.json`, per-quest dumps |
| `<data>/data/glamours.txt` | read/write | Bot glamours (the party bots' list; the server reads it from `/kawari/data`) |
| `<data>/data/drop-rates.json` | read/write | Drop rates (items, gil and EXP; the server reads it from `/kawari/data`) |
| `<data>/data/events.json` | read/write | Events (which are on or scheduled; the server reads it from `/kawari/data`) |
| `<data>/data/world-bots.json` | read/write | World bots (on or off, how many where; the server reads it from `/kawari/data`) |
| `<data>/captures/` | read | Diagnostics bundles |
| The web app's own SQLite db | read/write | feed, notifications, settings, shop tables |

The rule from [Saving](saving.md#editing-a-character-from-outside) applies: the server saves a logged-in character
over the database, so direct edits only happen while the character is logged out. Mail is safe at any time.

Moving a logged-out character (`dbtools.teleport_character`: `volatile.zone_id` and `position`) also sets
`volatile.query` to `"Public"` since 2.37.1, where the database has the column: the server logs a character into the
instance its saved query names ([Upstream Merges](upstream.md)), and one last saved in an inn room would otherwise come
into a private copy of the zone it was moved to.

## Pages (summary)

Home, How to Connect, Feed (called Community in the top bar from 2.19.0) and profiles (character tile boards, private by default), Notifications, Settings,
**Shop**, and the admin **Dashboard**: server control, config editor, database health/migrations, backups, accounts,
Auracite import/inspect/export (extended backups from 2.22.0), branding, Quest Lab, Progress, Marketboard, Bot glamours (2.21.0), Drop rates (2.27.0, redone 2.32.0), Events (2.33.0 to 2.33.2), World bots (2.28.0), Diagnostics, Battle replay (2.25.0), Updates (which fork/forge/commit the server is
built from), container logs.

## Auracite backups (2.22.0)

`kawari_core/auracite.py`; routes in `kawari_web/dashboard.py` (`/characters/import`, `/characters/inspect`,
`/characters/<id>/export`) and the Character sync API (`kawari_web/syncapi.py`).

* **Import** (Dashboard → Database) applies a backup to an existing character, section by section, after a snapshot.
  From 2.22.0 it refuses a character who is logged in on a running server (the world server would save over it), as
  the sync API already did.
* **Extended backups** from Auracite (Kawari): crystals, key items, the saddlebag and the glamour dresser, plates and
  armoire go with *Inventory*; quests in progress, completed levequests and legacy quests, map markers and the
  gathering log with *Quest progress*; the chocobo companion is a new section, *Chocobo companion* (allowed for
  Character sync, not on by default). Sections the client hadn't loaded are left alone. The whole `kawari_extended`
  object is then stored in world.db's `auracite_extended` table (`store_extended`; skipped on a database without it).
  See [Auracite Backups](auracite.md) for the member-by-member mapping.
* **The saddlebag on an older character** (2.22.3): `Dump.inventory` makes the two saddlebag pages (35 slots,
  kinds `SaddleBag1`/`SaddleBag2`) when the stored inventory has none, then fills them. Before, it filled only pages
  already there, and an inventory saved before the world server had a saddlebag has no `saddlebag` key, so the
  backup's saddlebag was dropped without a word (Lira Ormont, bundle 20261026-095541: her backup held 15 stacks).
  Characters imported before 2.22.3 get it by importing the backup again, logged out.
* **An empty saddlebag doesn't empty a full one** (2.22.4): a backup without `saddlebag_seen_at` (Auracite (Kawari)
  before 1.8.1.3002) whose saddlebag pages hold nothing leaves the server's saddlebag as it is when that holds
  items, with the note "saddlebag kept". Those plugins read the saddlebag whenever the client said it was loaded,
  and the client says so with nothing in it until the saddlebag has been opened that session: Lira Ormont's backup
  d9b52e55 (2026-10-24 21:05 UTC) has `saddlebag_loaded: true` and two empty pages, 40 minutes after 06ffbf5d held
  15 stacks, and importing it emptied her saddlebag (bundle 20261026-144730). A backup with `saddlebag_seen_at` is
  taken as it stands, empty or not.
* **Blank inventories** (2.22.3, `chardata._blank_inventory`, used for new characters from another character's
  shape): the saddlebag's pages are emptied and the glamour dresser, plates and armoire cleared (both were copied
  from the other character), and the bags' pages keep their `kind`. The bundled `inventory_template.json` now has
  the bags' kinds and the saddlebag; without the kinds the world server couldn't read it as it stood (it now fills
  in what a saved inventory lacks, [Saving](saving.md#reading-a-saved-inventory)).
* **The adventurer plate** (2.22.1): an extended backup's `adventurer_plate` goes with *Grand Company, title and
  mentor status* into the volatile row's plate, its save time and the portrait, and the export writes it back.
* **Inspect only** shows a backup's summary and, for an extended one, each section: in the backup or not, loaded or
  not, imported or only kept (`Dump.extended_report`), without writing anything.
* **Export** adds `kawari_extended`: the stored object (`stored_extended`) with Kawari's own data written over the
  members it keeps, so exporting and importing again changes nothing and the rest survives.

Character snapshots don't include the `auracite_extended` row (it isn't one of `chardata.CHARACTER_TABLES`, whose rows
character creation fills from column defaults); a restore leaves it as it is.

## Shop (2.12.0)

`kawari_core/shop.py`, `kawari_web/shop.py` (blueprint at `/shop`), templates in `templates/shop/`.

**Listings.** Table `shop_listing` (category, name, description, contents, `price_gil`, `price_coins`, `sell_gil`,
`sell_coins`, `visible`, `retail_price`, patch, notes, position). Seeded once from `kawari_core/data/shop_seed.json`:
829 listings in 16 categories, the Online Store's catalogue gathered from public sources (Console Games Wiki, Square
Enix's Tales of Adventure guide, Eorzean Tavern), every price 1. After that the database is the source of truth; admins
can reset it to the seed.

**Contents and item linking.** `contents` is `[{"name", "qty", "item_id"?, "alt": [...]}]`. Contents are matched
against `item-index.json` (`kawari-questdump items`, run from Shop → Manage → *Read the item list from the game*):
case-insensitive by name, alternative names tried longest first (costume pieces carry their set prefix variants), and
`Name #12345` pins an ID when several items share a name. A listing whose items aren't all found isn't **ready** and
can't be bought; Manage shows a link report. 162 costume sets came without their pieces and need contents entered.

**Gil.** Taken from the character picked at the top of the shop: world.db `inventory.contents` →
`currency.gil.quantity`, in one `BEGIN IMMEDIATE` transaction together with the mail. Refused while the character is
online.

**Play coins** (name configurable, `shop_coin_name`). Per web account in `shop_wallet` (balance, `minutes_counted`,
`carry`, `earned_total`). Earned from the summed `time_played_minutes` of every character on the account at
`shop_coins_per_hour` (25): on each visit, new minutes × rate + carry is divided by 60, the remainder carried so no
playtime is lost to rounding. Playtime going down (a deleted character) is never taken back.
`shop_count_past_playtime` (on by default) credits playtime from before the wallet existed. Admin adjustments and
purchases are logged in `shop_coin_log`. Coins are deducted, then the mail is written, then the coin deduction is
committed, so a failed delivery costs nothing. Works while online (it's not character data).

**Delivery** as retail does: a **reward letter** (`mail.kind = 1`, `LetterType::Reward`) from sender `-1` (u64::MAX,
which the client shows as the World), with up to **5 items** attached (six slots, the last kept for gil), condition
30000, quantities split by stack size. The text is `shop_letter` with `{site}` and `{listing}`, stored as a JSON list
of UTF-8 bytes (≤ 600). Kawari finds a letter by (recipient, sender, timestamp), so each letter gets a unique second.
The server reads `mail` whenever a mailbox opens, so it works for logged-in characters.

**Admin**: edit/add/delete listings, bulk prices per category, rename/rate the coins, adjust balances, enable or
disable either currency, show/hide retail prices, change the letter, reseed. Buyers get a "shop" notification and a
purchase history.

What retail store items *do* (Tales of Adventure boosts, Fantasia, etc.) is not implemented on the server: they arrive
as items; whether using them works depends on the server's support for that item.

## Storage limits (2.16.0)

Every update and build switch backs up both databases (`~/.kawari/backups/*.tar.gz`) and snapshots every character
(`~/.kawari/characters/<content id>/*.json`); every edit, Probe sync and Auracite import snapshots that character
first. Nothing removed them, so each update left a little more on disk. `kawari_web/retention.py` caps them:

* **Backups**: the newest 20 by default (setting `keep_backups`), pruned whenever one is made. Backups that a build
  still on disk would restore when switched back to (its `leave_backup` in `versions.json`) are never pruned, nor
  the one just restored from.
* **Snapshots**: the newest 30 per character by default (`keep_snapshots`), pruned whenever that character gets one;
  the update's "Snapshot every character" step prunes every character.
* **Builds**: installs end with "Remove old builds", the existing Prune (unpinned builds beyond Builds to keep, and
  their image tags).
* 0 keeps everything. The limits, the space used and "Save and apply" are on Dashboard → Database (Storage limits);
  backups and a character's snapshots have checkboxes and **Delete ticked**.

Kawari Probe's diagnostics snapshots were already capped (200). Packet captures (`data/captures`) still are only
cleared by hand (Diagnostics).

## Look and admin layout (2.19.0)

The redesign (branch `UI-Redesign` of Zodiark's repository, not yet merged) starts with the parts every page shares:

* `static/style.css` is rewritten around design tokens: a dark slate theme, the light theme kept, status shown as
  coloured dots and callouts. Every class the templates already used is restyled, so pages that haven't been redone
  yet still work and pick up the new look.
* Fonts: Sora (headings), IBM Plex Sans (text), IBM Plex Mono (IDs, ports, logs), bundled as woff2 in
  `static/fonts` with their SIL Open Font License files. Nothing is fetched from outside, so the container still
  works offline.
* Icons are inline SVG (`templates/_icons.html`), replacing the emoji bell.
* `--on-accent`: `app.py`'s `on_accent()` picks dark or white text for anything painted in the Branding accent,
  whichever has more contrast. The default accent was `#5aa9f0` then (`#b170c2` since 2.26.0, see Branding below).
* Admin pages extend `templates/dashboard/_layout.html`: a sidebar (`dashboard/_nav.html`) grouped Server, Build &
  config, Game data, Content and Community, and a header with the page's group and title (pages can override the
  `page_title` and `page_actions` blocks). The page for an endpoint is looked up in the layout's table. Shop
  management and the listing editor use it too. *Announcements* links to the Overview's announce card for now.

The pages themselves are redone in later commits on the same branch, from the design canvas Bob approved.

2.19.1 fixed a 500 on Quest Progress: the layout kept its page lookup in a variable named `page`, which hid the
page number Quest Progress passes. The layout's variables are `_adm_*` now.

## Branding: the Zodiark name, logo and favicon (2.26.0, the logo's shadow 2.26.1)

Kawari Web became ArchonEngine ControlPanel in 2.26.0, and that became Zodiark in 2.39.0 (Bob, 2027-01-01, so it's told from the
server, ArchonEngine). What a visitor sees by default:

* **Name**: `webdb.BRANDING_DEFAULTS["site_name"]` is "Zodiark" (the page titles, the top bar, the
  admin sidebar, the Home page's heading); the footer says "Powered by ArchonEngine" and How to connect "an
  ArchonEngine server". The panel's own messages (its start-up banner, the diagnostics repository's first README,
  Quest Lab's "Made by", the Auracite exporter it writes into a backup's metadata) use the name too.
* **Logo**: ArchonEngine's mark, Bob's image (2026-11-06) traced into one SVG path: `static/logo/mark.svg` (viewBox
  327 × 425, `#361B3D`, two outlines, 169 points). Traced with scikit-image (`find_contours` at half alpha,
  `approximate_polygon` at 0.35 px); rendered in Chromium it covers the image's pixels with an IoU of 0.977.
  `_icons.html`'s `brand_mark()` puts the same path inline wherever no logo is uploaded (top bar, admin sidebar,
  sign-in and register), filled with `--logo`, the mark's own `#361b3d` on both themes (Bob: the colour matters).
  Its contrast comes from a shadow in the theme's opposite colour, `--logo-shadow` (2.26.1): white (90%) on the dark
  theme, where the purple alone is about 1.3:1 against the ground, black (45%) on the light one; `.brand-mark`'s
  `filter` is a 1 px halo and a 1 px offset drop shadow, in CSS pixels whatever the mark's size. (2.26.0 drew it in
  a light tint, `#cfacd7`, on the dark theme instead.) It's sized by height (`aspect-ratio: 327 / 425`), as it's
  taller than wide.
* **Favicon**: `/favicon.ico` is the branding's emoji if one is set, else the uploaded logo, else
  `static/logo/favicon.svg` (the mark on a square viewBox, `#361B3D` with two `feDropShadow`s, black, and white
  under its `prefers-color-scheme: dark` rule), sent with `no-cache` so a change shows at once. `base.html` lists `static/logo/favicon-32.png` first, with
  its size, so browsers that can use the SVG take it, and an `apple-touch-icon` (180 px; the uploaded logo if there
  is one). The PNGs (the mark with the light theme's black shadow on a light `#f4f5f8` tile, so they show on dark
  tab bars too) were rendered from `mark.svg` in Chromium. The favicon is reachable before the first account exists (first-run setup lets it through).
  The default emoji is now empty; the Branding page's field says so.
* **Accent**: `#b170c2`, the mark's hue (288°) light enough for buttons on both themes (5.4:1 on the dark ground).

A panel already set up has its branding stored (the Branding page saves every field), so `webdb.init()` runs
`_migrate_branding` once for each change of the defaults (`OLD_BRANDING_DEFAULTS`): a stored name "Kawari", globe emoji or
`#5aa9f0` accent, Kawari Web's defaults (2), or the name "ArchonEngine ControlPanel" (3, since 2.39.0), becomes today's
default, and `branding_defaults` in the `setting` table records how far it ran; anything else saved is kept,
and setting one of the old values again afterwards sticks. Checked with Flask's test client (an emoji, an uploaded
logo, a logo whose file is gone, a restart after "Kawari" was set again) and screenshots of Home on both themes, the
admin Overview, Branding and sign-in, the 390 px phone header and the favicon in light and dark browsers.

The plugins and the Glamour Collector were renamed with it each time where they show the name: for Zodiark, Kawari Probe 0.7.5
and Kawari Recorder 2.7.2 (messages, the *Send to Zodiark* section; their config keys `KawariWebUrl` and
`KawariWebToken` are unchanged, so settings carry over) and the Glamour Collector 1.2.2 (its popup's section, *Send to
Zodiark* and *Load from Zodiark*, short enough for the popup's buttons). The world server's `!mark` reply
names it too.

## Player pages, announcements and shop pictures (2.20.0)

* **Player pages** rebuilt to the design: Home, How to connect, sign in/register, first run, errors, Community (the
  feed), posts, Notifications (`?kind=` filter), Settings, Profile. The styles are all in `static/style.css`, one
  section per area.
* **Character pop-up.** Profile shows each character as a slim card; **Full stats** opens every stat
  (`stats.character_detail`, which now also returns jobs grouped by role, every currency and the top classes). It's
  a `:target` overlay, so it works without JavaScript; with JavaScript it's driven by a class instead, because
  Chrome keeps `:target` matched after `history.replaceState`.
* **In game** (Home's players, Profile, Community's *Who's online*, the server's player count) is believed only
  while the container is known to run: `stats.server_up()`. `volatile.is_online` stays set after a crash, and
  without Podman there's no way to tell, so then nobody shows as in game.
* **Announcements** (Dashboard → Announcements) are recorded in the web app's `announcement` table (title, body,
  sender, delivered, accounts), since the notifications themselves can be cleared per account.
* **Shop pictures.** A listing's thumbnail is its cover upload, else the game icon of its first linked item
  (`item-index.json`'s `icon`). **Fetch item icons** runs `kawari-questdump extract ui/icon/<folder>/<id>_hr1.tex
  ui/icon/<folder>/<id>.tex …` (missing paths are skipped, so both are asked for), then
  `kawari_core/icons.py` turns each `.tex` into `<data>/web/item-icons/<id>.png`, preferring the high-resolution
  copy. It reads the 80-byte header (format at 4, width/height at 8 and 10, the first surface's offset at 28) and
  decodes BC1/BC2/BC3/BC5/BC7 with Pillow's BCn decoder and the uncompressed 8888, 8888X, 4444, 5551, L8 and A8
  formats itself. Uploaded preview images (up to 8 a listing) are in `shop_listing_image`; deleting a listing or
  resetting the shop deletes their files.

## Client compatibility (2.20.1)

Overview compares the client's `.ver` files (`ffxivgame.ver`, `boot/ffxivboot.ver`, `sqpack/exN/exN.ver`) with the
active build's supported versions (`SUPPORTED_GAME_VERSION` and friends, the *Supports* Updates shows), the same way the
patch server does (`versions.compare_client`). Zodiark's container mounts only the data folder, so the
game folder usually isn't visible to it: `kawari_web/clientver.py` then starts a short-lived container from the server's
image with the install's folder (the game path's parent, so `boot/` is included) mounted read-only at `/client`, and
`/bin/sh` prints each `.ver` file. The answer is cached for ten minutes (one minute after a failure); **Check again**
clears it. Without the Podman API socket or a server image it says so instead.

## Phones (2.18.1, changed in 2.19.0)

The profile's character pop-up fills the screen on a phone; every rebuilt page works at 390 px without sideways
scrolling.


From 2.19.0 the top bar's two-row phone layout starts under 760 px, and the dashboard's sidebar folds behind a
**Menu** button under 900 px (a checkbox, so no JavaScript); the scrolling section row below is gone with the tabs.


Under 700 px wide the top bar is two short rows: the brand with the bell and account menus, then the site menu
scrolling sideways (it used to wrap into three rows); the bell and account menus open across the screen under the bar;
the dashboard's section menu is one scrolling row, scrolled to the current section (`static/app.js`). `static/style.css`
holds both, in `@media (max-width: 700px)` blocks at its end.

## Dependency mirrors (2.18.0)

Building from source fetches Kawari's git dependencies from GitHub (`Cargo.toml`):

| Repository | What it is for the server |
|---|---|
| `redstrate/physis` | Reads the game's files: the SqPack archives, Excel sheets, the zones' layouts (LGB/LVB: NPCs, event objects, map ranges), navmesh tiles, character customize data and save data. Kawari's `CustomizeData`, race and tribe types and layout reading come from it. |
| `redstrate/Icarus` | Generated, typed bindings for every Excel sheet (`QuestSheet`, `ActionSheet`, `TerritoryTypeSheet`…), one branch per game patch (`ver/2026.09.01.0000.0000` now), on top of physis. `gamedata.rs` and `kawari-questdump` read all game data through it; only the sheets listed in the workspace's `features` are compiled. |
| `redstrate/recastnavigation-rs-sys` | Rust bindings to Recast/Detour: building navmeshes from zone geometry (`generate_navmesh`) and path-finding for monsters and NPCs. |
| `recastnavigation/recastnavigation` | The C++ Recast/Detour library itself, a git submodule of the bindings. |

Updates → Dependency mirrors (`kawari_web/mirrors.py`) maps any of them to a mirror ("original mirror" per line). The
builder sets each as `git config --global url.<mirror>.insteadOf <original>` and exports
`CARGO_NET_GIT_FETCH_WITH_CLI=true`, so cargo's fetches and the submodule go through git and its rewrites;
`Cargo.toml` and `Cargo.lock` are untouched. A mirror has to have the locked commits (and for Icarus the patch's
branch) and be readable without signing in. Oodle isn't fetched by the build (it's uploaded in Setup).

## Quest Lab (Dashboard → Quests)

Runs `kawari-questdump` for chains, single quests, raw files and the index; shows each quest's variables, objectives,
listeners and rewards beside the fork script and the client listing; **script check** (variables the Quest sheet
doesn't have, scenes the client script doesn't contain, `-- NOTE: unverified` markers); copyable `//gm quest`
commands; **Set up a character** (logged out, snapshot first: completes prerequisites, taking one branch of "any one
of" — the quest's own city — raises the class to the quest level, leaves the quest ready, at a sequence, completed or
never started); a zip bundle of dumps, scripts and `Global.lua` with a manifest. Dumps stay private.

**Stored data** (2.30.0, `questlab.py`'s `STORED`, `stored_data`, `/quests/clear`): each kind of extracted data under
`<data>/quest-dumps/` with its files and size and its own *Clear*: the dumped quests (each folder with a `quest.json`,
and `index.txt`), `extracted/` (Any game file, Scripts that mention), `client-scripts/` (Script Check), `quest-index.json`
(search, Progress, prerequisites) and `item-index.json` (Marketboard, Shop); *Clear all extracted data* takes them all.
Refused while a Quest Lab job runs. Before, the extracted files went only with *Delete dumps* and every dump.

### Test this quest (2.13.0)

`kawari_web/questtest.py`, the *Test this quest* card on each quest's page:

* **Start the test**: runs the same character setup as *Set up a character* (`prepare_character`, logged out,
  snapshot first; ready to accept or in progress at a sequence), turns packet capture on through `set_capture` if it
  was off (config.yaml `world.packet_capture` and the capture folder; the server only reads it at startup, so it can
  restart the server), and saves the session in the web app's settings (`diag_quest_test`: quest, name, character,
  content_id, where it started, start time, whether capture was already on).
* While it runs, the quest page shows it with a note box, and Diagnostics shows a banner. Only one test at a time.
* **Finish the test and send it**: `build_bundle(..., quest_test=...)` with a window covering the test (+2 minutes),
  the chosen character, the note prefixed `Quest test <id> <name>`, and `quest_test` in `meta.json` and the README.
  Committed to kawari-diagnostics like any bundle. Optionally turns capture back off (only if the test turned it on).
* **Cancel without sending** drops the session.

`questkit triage` reads `quest_test` and filters its timeline to that quest; `questkit compare` checks the bundle's
capture against a retail recording.


**Script Check** (2.23.0, `kawari_web/questlab.py` `script_check`, `kawari_core/clientcheck.py`): Quest Lab's check for
the scripts that aren't quests. *Dump and check* runs `kawari-questdump scripts custom` and `scripts opening` (the
second may fail without stopping the job) with `--server /kawari/resources/scripts` in Quest Lab's throwaway container
(the image keeps the build, resources included, in `/kawari`), into `<data>/quest-dumps/client-scripts/`, emptied first.
The page checks the active build's `resources/scripts` against it with `kawari_core/clientcheck.py`, a copy of the
fork's `tools/questkit/questkit/clientcheck.py` taking the scripts folder as an argument (keep the two the same), and
shows the scripts that need a look, those worth reading, those without a client script and those that agree; the
report (`/dashboard/quests/script-check/report.md`) and a bundle (`.../bundle`: the report, `client-scripts/`, the
server's scripts under `fork-scripts/`) download from it. It needs a build whose `kawari-questdump` has `scripts`
(fork commit `cf9c620`; the page reads the binary's usage text to tell). Named Script Check because Overview's
`client_check` endpoint already re-reads the client's version.

**Scripts that mention** (2.24.0, the Run kawari-questdump card): `kawari-questdump search <text>…` in the same
throwaway container, into `<data>/quest-dumps/extracted/` beside the extracted files, for client scripts whose names
aren't known (quest battles': Bob's 2026-10-27 extract of `ClsCnj002Btl.luab` and `ClsCnj003Btl.luab`, names guessed
from a pattern, found nothing). The button is off until the active build's binary has `search` in its usage text.
`/dashboard/quests/extracted.zip` downloads every extracted file in one zip.
## Quest progress (Dashboard → Progress)

Every quest from A Realm Reborn to Dawntrail from the quest index (format 2), Main Scenario when in ScenarioTree,
side quests by journal section. **Implemented** = the active build has
`resources/scripts/events/quest/<id/100>/<script>.lua`; **verified** = its header says it was checked against retail
(`kawari_core/progress.py`'s `header_status`): a "checked/verified … against …" sentence, however many comment lines it
runs over, naming a capture, a recording or a Kawari Recorder export, or the older "recording"/"recorded on retail";
"unverified" anywhere in the header makes it Implemented. Before 2.24.2 only the word "recording" counted, and the
fork's headers say "Chronofoil capture": 21 of the 178 quest scripts showed as verified, 176 do now (39, never checked,
and 3018, whose capture has only its offer, don't). The build has only `resources/`, so the questkit fixtures can't be
the test. Totals per expansion and a filterable list linking to Quest Lab.

**Misc Content** (2.17.0, `kawari_core/content_progress.py`, the second tab): every duty and open-world zone from
`content-index.json` (`kawari-questdump content`, built from the tab), per expansion. Dungeons, Trials, Raids,
Ultimate Raids, Deep Dungeons, V&C Dungeons and Guildhests (ContentType 2, 4, 5, 28, 21, 30, 3) get their own groups,
the rest share "Other duties". A duty is **scripted** when the active build has `resources/scripts/content/<short
code>.lua` (what `server/mod.rs` loads when the duty starts) and **has spawns** when a drop-in whose `appends` LGB is
in the duty territory's level folder (TerritoryType `Bg` without its last part) has battle NPCs, nonpop ones included
since directors spawn them; done = both, started = one. A zone has spawns the same way, counting each map once and
leaving out quest battle layers (`QB_*`); PvP maps listed as open world (a `Bg` under `/pvp/`: Wolves' Den Pier) have no monsters and aren't listed (2.22.2). It measures what the build has, not how complete a script is.

## Marketboard (Dashboard → Marketboard)

2.15.0. Sets the prices of the server's marketboard ([Marketboard](marketboard.md)): `kawari_core/marketboard.py`
(prices, the tables) and `kawari_web/marketboard.py` (the pages).

* **Laid out like the board**: the four tabs from ItemSearchCategory.Category, each tab's categories (by the sheet's
  Order), each category's items, 100 to a page. The item list is `item-index.json`, which since this version also has
  each item's search category, rarity, equip and item level and whether it can be HQ, and
  `marketboard-categories.json` (ID, name, tab, order); both written by `kawari-questdump items`. An item list from
  before (no `search_category`) asks to be read again.
* **Edits** go straight to `world.db`: a tab's rates (every value, blank = built-in), a category's (blank = the tab's;
  all blank or *Use the tab's rates* deletes its row), items' own NQ/HQ prices (a form per page; blank removes them),
  and the listing settings. These tables are only read by the server, so writing them while it runs is safe.
* **Shows** each item's level (by the rates' level source), rarity, computed NQ/HQ prices (greyed in the boxes),
  its own prices, and how many have sold; a name search across every category; the latest sales.
* The prices are computed with the same formula as the server (`price`); checked against the server's test examples.
  Without the tables (a server from before the marketboard) the page says to update and start the server once.

## Bot glamours (Dashboard → Bot glamours)

2.21.0, on `UI-Redesign`. The party bots' glamour list ([Party bots → Glamours](party-bots.md#glamours)) and the API
the Glamour Collector extension uses ([Tools](tools.md#glamour-collector-toolsglamour-collector)):
`kawari_web/glamours.py`.

* **The list** is `glamours.txt` in `settings.db_dir`, the host folder mounted at `/kawari/data` (the world server
  reads it from `$KAWARI_DATA`). It's written beside the old one and renamed over it, so the server never reads half
  a file; the one it replaces goes to `<web>/glamour-backups/glamours-<date>-<time>.txt` (the newest 20), which the
  page can restore. The server notices the new modification time, so no restart.
* **The class list** is `class-index.json` in the quest dumps folder, written by `kawari-questdump classes` (the
  page's *Read the class list from the game*, as a job like the other questdump steps): every ClassJob row with a Role
  (`id`, `name`, `name_english`, `abbreviation`, `role`, `parent`, `primary_stat`), in UIPriority order. The API groups
  it by role as Eorzea Collection does: Tanks (Role 1), Healers (4), Melee DPS (2), Physical Ranged DPS (3 with
  PrimaryStat 2, dexterity) and Caster DPS (3 otherwise), each class by its English name.
* **The API** takes the Companion sync token (Settings → Character sync), and only an administrator's (403
  otherwise), since the list changes what every bot wears:

| Call | Answer |
|---|---|
| `GET /api/glamours/ping` | `accepts: "glamours/1"`, whether the class list is there, the list's counts (`glamours`, `male`, `female`, `any`, `classes`) and modification time |
| `GET /api/glamours/classes` | `roles`, `groups` (`[{name, classes: [names]}]`) and `classes` (`[{id, name, abbreviation, group, parent}]`); 404 before the class list is read |
| `GET /api/glamours` | `text` (the file) and its counts |
| `POST /api/glamours` | `{"text": "..."}` (or the text as the body, up to 2 MB) replaces the list; refused (400) without a single `==` header |

The extension reaches Zodiark wherever the browser can, on the LAN or over Tailscale: it asks Chrome
for that address (an optional host permission), which also spares the API any CORS headers. Checked with Flask's test
client (no token 401, a non-admin's 403, a list written with its backup) and with the extension in Chromium against a
test server (connect, the dropdown from the class list, send, load).

## Drop rates (Dashboard → Drop rates, 2.32.0)

`kawari_core/droprates.py` (the file's format and rule), `kawari_web/droprates.py`,
`templates/dashboard/drop_rates.html`. Redone in 2.32.0 (Bob, 2026-11-15: every content, every expansion, every
category of item, and gil and EXP); 2.27.0's page set only each dungeon's and trial's mounts and minions. What the
rates do is the server's ([Coffers and Loot](loot.md#the-owners-rates-2026-11-15)); it needs a fork build of
2026-11-15 on.

* **The file** is `drop-rates.json` (format 2) in `settings.db_dir` (the container's `/kawari/data`), written beside
  the old one and renamed over it, so the server never reads half a file; the server notices the new modification
  time, so no restart. A format 1 file is read and saved as format 2. Rates are whole percents, 0 to 1000 (0 to 100
  for mounts and minions); a blank or nonsense one is left out.
* **Gil and EXP**: a row for everything and one for each source the server has (`GIL_SOURCES`, `EXP_SOURCES`, the
  server's own lists).
* **Items, broadly**: rows for everywhere, each expansion, each kind of duty (ContentType) in the content index and
  the open world; columns for all items, each group of item categories, and mounts and minions.
* **Items, by category**: rules of a place (any of the scopes, down to one duty or zone), an ItemUICategory and a
  rate; clearing the rate removes the rule.
* **Items, each duty and zone**: every duty and open-world zone of `content-index.json` (`kawari-questdump content`)
  by expansion, the duties by kind, with the same columns (zones without mounts and minions); a filter by name and
  "only those with a rate of their own". A duty without a script and a zone without enemies are greyed: a rate set
  there applies once they drop something.
* **A blank box** shows what it comes to as its placeholder, worked out as the server does (`droprates.chain`,
  `effective`).
* **The categories** are `item-categories.json` (`kawari-questdump items`, from this version: every ItemUICategory's
  `id`, `name`, `major`, `minor`); the page has a button that runs it when the file isn't there (disabled when the
  active build's questdump doesn't know the file), and has only the *All items* column until then. The groups' names
  are the page's own words for OrderMajor 1 to 7 (`GROUP_LABELS`: Arms, Tools, Armor, Accessories, Medicines & meals,
  Materials, Other), **not checked against the game's sheet**; what each group holds is listed under the tables from
  the game, so a wrong label shows.
* **A save** writes every rate on the page, and keeps what the page couldn't show (`_unshown`: a place the content
  index doesn't have, a group the categories don't have, the rules by category while the categories aren't read.)
  Blank boxes aren't sent (the page's script disables them), which keeps the form small with every duty and zone on
  it.
* The table's class is `ratetable`: the stylesheet's `.rates` is a grid of its own (the Marketboard's), and using it
  on a table broke the layout.

Checked with Flask's view on a made-up index (two expansions, a dungeon, a trial, two zones) and categories: the page
rendered and looked at in Chromium; a form saved as format 2 with the right placeholders after; a format 1 file read;
what the page can't show kept. Not used against the running server.

## Events (Dashboard → Events, 2.33.2)

`kawari_core/events.py` (the file and the rule), `kawari_web/events.py`, `templates/dashboard/events.html`. Turns the
seasonal and special events the fork has built on, off, or on for a time ([Events](events.md): an event is a festival
the server puts in every ZoneInit while it's on.)

* **What's listed** is the active build's `resources/events/fork_events.json` (2.33.1; 2.33.0 read
  `resources/data/fork_events.json`, which no build has: a build's files leave `resources/data` out, so the page
  said the build had no events, Bob's screenshots of 2026-11-15). An event's name is its `label` there, its quests'
  names come from `quest-index.json` and its duties' from `content-index.json` (numbers when those haven't been
  made). A build without the file (`f9e4b0f` or older) lists nothing and says to build again.
* **A list to pick from** (2.33.2; Bob, 2026-11-15: "I should be able to choose an event to enable it looks all or
  nothing right now": with one event built, 2.33.0's three radio buttons and a Save read as one switch for
  everything). One row an event with a **tick** beside its name (`pick|key`), the heading counting how many are built
  and chosen, and a line saying a later event is another row. Beside a ticked event, *Runs* (`when|key`) is "until I
  untick it" (`mode: on`) or "between dates" (`scheduled`), which shows the two date boxes. An unticked event is left
  out of the file. Bob chose this over listing all 156 of the game's festivals or switching an event's parts.
* **Each event**: Off, On, or Scheduled with a start and an end (datetime boxes, **UTC**; the page says what time it
  is in UTC); what it's doing now (On, Off, "Starts …", "Ended …", "On until …"); when retail ran it, with a button
  that fills the boxes with retail's dates. A schedule whose end isn't after its start isn't saved (it would never be
  on) and the page says so.
* **The file** is `events.json` in `settings.db_dir` (the container's `/kawari/data`), written beside the old one and
  renamed over it: `{"format": 1, "events": {"<key>": {"mode": "on" | "scheduled", "start": seconds, "end":
  seconds}}}`; an event that's off isn't in it. An event the page doesn't list (another build's) keeps its setting.
  The server reads it again when it changes and watches the schedule itself: no restart.

Checked with Flask's view against a copy of this repository's `resources` without its `data` folder, as a build has it: the page rendered and
looked at in Chromium; on, off, scheduled, a schedule with only a start or only an end, an end before its start, and
nonsense dates saved as above. Not used against the running server.

## World bots (Dashboard → World bots, 2.28.0)

On `UI-Redesign`: `kawari_web/worldbots.py`, `templates/dashboard/world_bots.html`. The settings of the server's
players about the world ([World Bots](world-bots.md#settings)): on or off, whether they travel, how many at every big
aetheryte, how many at each marketboard (a range), and each town's own number round its big aetheryte.

* **The file** is `world-bots.json` in `settings.db_dir` (`/kawari/data`), written beside the old one and renamed over
  it; the server reads it again within 3 s, no restart. The page starts from the server's defaults (off; 30, 10 and
  20 for territories 129, 130 and 132; 1 at every other; 5-10 per board; travel on.)
* **The towns** come from `content-index.json`'s `towns` (`kawari-questdump content` from 2026-11-11, Content →
  Duties & zones builds it): name, region and territory, each with a box (blank is "every other" big aetheryte's
  number), and a filter by name. Without them the cities are listed by territory ID, and one can be added by ID.
  Counts are whole numbers, at most 200 a city, 20 per other aetheryte, 50 per board; nonsense is left out (a count)
  or the default (the others).

Checked with Flask's test client (without an index: the defaults, the note; with three towns: 129's 30 in its box,
132 listed by ID; a save of 40, 25, 5 and a new 628 at 12, 2 per aetheryte and a board range typed backwards, 9 to
4, written as 4-9; "abc" and 999 saved as 1 and 200, the boxes unticked as off.)

**Chat** (2.29.0): two boxes, one line a message, saved as `chat` `{"say": [...], "shout": [...]}` (blank lines left
out, trimmed, at most 200 lines of 400 characters, as the server takes them: [World Bots](world-bots.md#chat)). The
server doesn't make a new population for a change to them alone. Checked with Flask's test client: two say lines
typed with a blank line and spaces between, one shout, saved as `["Hello there", "Anyone for Sastasha?"]` and
`["WTS materia"]`, and shown again in the boxes.

## Battle replay (Dashboard → Battle replay, 2.25.0)

A retail fight and a Kawari one side by side on a top-down map, on one clock (`kawari_web/replay.py`,
`kawari_core/battle_replay.py`, `templates/dashboard/replay.html`). Made so a fight that goes wrong on Kawari can be
*seen* next to retail's instead of read out of two packet listings: where everyone stood and faced, each cast's area as
the client draws it, who hit whom for how much, knockbacks, deaths and the player's `!mark`s.

* **Sources**: either side is a battle run (Kawari Recorder's, from Diagnostics' battles, or one uploaded here: `questkit
  chronofoil --battle N.V --out run.json.gz` makes one from a Chronofoil capture; kept in `<web>/diag/replay-uploads`,
  the newest 100, numbers only) or one zone visit of a Kawari packet capture (`<data>/captures/*.jsonl`, cut at each
  ZoneInit; the visit with the most hits is picked first). Two retail runs or two Kawari tries can be compared too.
  `?a=<source>&b=<source>` in the address picks them (`upload:<file>`, `battle:<file>`, `capture:<file>:<visit>`),
  so a comparison can be linked.
* **Reading a capture**: from Kawari's `decoded` text, packet by packet: SpawnNpc/SpawnPlayer (kind, BNpcBase, BNpcName,
  layout, battalion, level, HP, position, facing), ActorMove and ActorSetPos, the player's own UpdatePositionHandler(
  Instance), HP from UpdateHpMpTp and EffectResult(Basic) (the packet's own actor's), ActorCast (action, target, cast
  time, where and which way), CancelCast, ActionEffect1/AoeEffectN (each target's damage, heal, miss and Knockback
  row), Kill, DeleteActor, DirectorVars (the director's sequence) and the `!mark` notes. A battle run is read from its
  Actors, Samples (`P`, `R`, `Hp`), Actions (effect kinds 3/5/6 damage, 4 heal, 1 miss, 31 knockback) and Events
  (casts from their text). One replay format for both (format 1, described in `battle_replay.py`).
* **Areas**: from `action-index.json` (*Read the action list from the game*, `kawari-questdump actions`), shaped as the
  world server's `ActionInfo::area_shape` (CastType 2/5/7 circles, 3/13 cones with the omen's `fanNNN` angle, 4/8/12
  lines and rectangles EffectRange long and XAxisModifier wide, 10 donuts with the omen's `sircle_AABB` hole, 11
  crosses), drawn at the caster (its position at the cast's start, its cast's facing), its target (followed until the
  cast ends) or the spot aimed at (CastType 7), filling as the cast goes, gone when it ends or is cancelled. An instant
  area (no cast before it) flashes at its source as it hits. Without the index, casts are dots with their action IDs.
* **Hits**: a line from the source to each target, red for damage, green for heals, with the amount; a knockback is an
  arrow away from the source, the Knockback row's distance long.
* **The clock**: play (¼× to 8×), the scrubber, arrow keys (shift: 5 s), space. Each side has its own 0 s ("This side's
  0 s is its N s"), set by hand or to its first hostile hit or first cast, so retail's and Kawari's fights line up
  however long the zone-in took. Under each map, a strip of that side's casts, hits, deaths, director steps and marks
  (click to jump), and a log of everything within 12 s, the moment's rows highlighted (click one to go to it).
* **The map**: framed on where the hits happened (*Frame everyone* for every position seen), one view for both sides
  when they're the same zone (*Same map*), drag to pan, wheel to zoom, a 5-yalm grid (25 at a distance). Hovering an
  actor shows its kind, BNpcBase, layout, BNpcName ID, battalion, HP and position. Sides are from battalions: yours and
  your battalion's are allies, every other battalion an enemy (Lominsan Way's 1771 is battalion 5, hostile to both).
* Actors show by numbers (BNpcBase and level), since there's no BNpcName list read from the game yet; the actions are
  named.
* Checked against Bob's bundle 20261104-204423 (The Lominsan Way's quest battle: Rive's line at the player, the hit and
  its knockback) and the retail run of Ul'dah's Most Wanted (Chronofoil a763f0a0), in a test Zodiark
  with an action index built from exported sheets; not yet on Bob's server with its own game install.

## Diagnostics (Dashboard → Diagnostics)

**Downloading a bundle** (2.30.0, `diagnostics.py`'s `bundle_zip`, `keep_bundle`, `/diagnostics/download`): *Download
bundle* builds what *Send diagnostics* sends (`build_bundle`, the same window, characters and note) as one zip, its
files under the bundle's folder name (`20261114-084500-note/README.md`; `latest.txt` left out, captures stored as
gzipped), with no repository or token needed: for troubleshooting by hand, or by someone without the repository. Each
bundle built, sent or downloaded, is kept in `<web>/diag/bundles` (the newest 20, `KEEP_BUNDLES`) and listed under
**Bundles** to download again (`/diagnostics/bundle/<name>`) or delete. The page says what a bundle holds (characters'
names and saved state, the server log, what the captures recorded, chat included) before it's shared.

**Marks** (2.25.0): the bundle's README lists every `!mark` in its captures (time, file, line, what was seen), under the
packet captures ([Recorder and diagnostics](recorder-and-diagnostics.md#mark)).

**The quest summary** (2.24.1): `characters.json`'s `quest_summary.completed_ids` reads the completed quests in the
server's bit order (quest N is bit `0x80 >> (N % 8)` of byte `N // 8`, the world server's
`QuestBitmaskTransformation`). Before, it read `1 << bit` and listed the wrong quests (Bob's bundle 20261028-220355
named 682 and 685 by chance, but not 343, 511 or 513, which he had done).

**Who the bundle is about** (2.22.5): the README lists the chosen characters with whoever the window's captures were
played by first (the content ID in each capture's PlayerSetup), marked "played in this window", and
`characters.json` has `played_in_window`; before, they were in the database's order, so Bob's bundles read as Lira
Ormont's while he played Y'kolia Vhuh.

Commits one bundle to the private `kawari-diagnostics` repository (fine-grained token, Contents read/write): recent
server log, packet captures (toggle here), chosen characters' saved quest state and position, Kawari Probe snapshots
(`POST /api/diag/snapshot` with the character-sync token), build and redacted config.
**Battles** (2.14.0): Kawari Recorder posts each retail battle to `POST /api/diag/battle?file=<name>&label=<label>`
(the same token; the body is the battle's `.json.gz`, read by the route itself up to 64 MB since the app limits
requests to 8 MB). It's kept in `<web>/diag/battles` (with `index.json`) and filed in the diagnostics repository's
`battles/` in a background thread; the page's Battles card lists them with *File now* for a failed or early one, and a
bundle's README names the battles received in its window. `/api/diag/ping` answers `accepts: diag-snapshot/1
diag-battle/1`. Can also point
`filesystem.navimesh_path` at `<data>/navimesh` so navmeshes survive rebuilds. Bundle format:
[Recorder and diagnostics](recorder-and-diagnostics.md).

## The name (2.39.0)

Everywhere the panel names itself it's Zodiark, and its harness gives its version as `zodiark` (`controlpanel` before). What
installs depend on keeps its name: the packages, the service, the container and the image (`kawari-web`), and this page's file.
On Windows the scheduled task and the firewall rule are "Zodiark", and `install-service.ps1` removes the ones of the old name.

## A throwaway container's volume (2.38.3)

The server's image declares a volume for its database's folder (`core.build_containerfile`), which the server's own container
mounts `<data>` over. The throwaway ones (`podman_api.run_once`: kawari-questdump for Quest Lab, the Shop, the harness's sheets,
layouts and quest dumps) don't, so each got an anonymous volume, empty, and it stayed when the container was deleted. Each holds one
of Podman's 2048 locks; on 2027-01-01 they ran out on Bob's server ("allocating lock for new volume: allocation failed; exceeded
num_locks (2048)"), and nothing more could be created. The container is deleted with its anonymous volumes now (`v=true`). The README
("exceeded num_locks") has the command that clears those already there, only empty ones nothing uses.

## Empty journal slots (2.38.2)

Since 2026-12-13 the server keeps a journal slot it emptied as quest 0 in `quest.active` while other quests sit after
it ([Quests](quests.md), "Journal slots stay put"). `questlab.active_quests`, the bundles' `quest_summary` (which
gains each quest's `slot`) and the Auracite export leave those out.

## An install whose image wasn't built (2.38.1)

Bob's two runs of The Whorleater (Hard) on 2026-12-11 (harness captures `zone-1797020172-ClientId6` and
`zone-1797021353-ClientId2`) showed none of `1a75e63`'s or `c1776d8`'s changes: the head walked and turned, the
helpers took the head's name before each cast (ActorControl 417, 98 [2550], 417: `Dungeon:castsFor`, which
`cfc_72.lua` stopped calling in `1a75e63`), the locks were the defaults. The status page called `c1776d858` the
active build, installed 20:34 UTC, and the server had started at 20:34:56; the Updates page's Version history gave
its Image as "files only": no `kawari:c1776d858` existed. The install's image step had failed, and gone on as if it
hadn't:

* Podman's build API (`POST /libpod/build`, as Docker's) answers 200 before it builds anything, and a build that
  fails part way says so only in its stream, as an `error`/`errorDetail` line. `podman_api.build` looked at the
  status alone, so the step returned "built", untagged.
* `tag_image(<short>, latest)` failed (there was no `<short>`), and its result wasn't looked at: `:latest` stayed
  `0f066cb0e`'s image.
* The build was marked active and the container recreated from `:latest`: the server ran `0f066cb0e`.

Since 2.38.1 `build` fails on an error line in the stream or when no image carries the tag afterwards;
`tag_latest` (the update, switch and setup image steps) raises unless `:latest` is then the build's image; the
Installed card on Updates warns when the active build has no image; and the harness's status says whether the
container runs the active build's image. A session reads `server.runs_active_build` before reading a run: false
means the run is of another build than `build` names. (Why the image build failed that day isn't known: the job's
log isn't kept past Zodiark's restart.)

## The harness (`/dashboard/harness`, 2.31.0)

Bob, 2026-11-14: "we should work on building an API or harness of some kind for Claude". A Claude session has no
route to the server (it runs in Anthropic's cloud; the server is on Bob's network), but it can open pages in Bob's
Chrome, which is on that network: `http://192.168.1.5:7301` answers there. The harness is what it reads through
that: the server's state as JSON, as it is now, without a bundle being made, pushed and pulled.

`kawari_web/harness.py`, on the dashboard's blueprint, every route `@auth.admin_required`:

| Route | Gives | From |
|---|---|---|
| `/dashboard/harness` | the list of routes and their parameters | — |
| `/dashboard/harness/status` | the container's state and start time, the image it runs (`server.image`, `image_id`) and whether that is the active build's (`server.runs_active_build`, `active_build_image`; 2.38.1), the active build, capture on or off and its files, who's online, whether a job runs | `podman().inspect`, `podman().image_id`, `diagnostics._build_info`, `capture_status`, `dbtools.characters` |
| `/dashboard/harness/log?lines=&grep=&since=` | the server's log: `lines` is how far back to read (400 by default, 20,000 at most), `grep` a regular expression, `since` a time of day (`HH:MM[:SS]`, UTC as the log's); the newest 2,000 matches | `diagnostics._server_log` |
| `/dashboard/harness/log/problems` | the lines that say something went wrong, counted by kind (`PROBLEMS`: panic, restarted, stuck, unstuck, out_of_step, dropped, error; the lines [Stability](stability.md) says to look for) | the same |
| `/dashboard/harness/captures` | the capture files, newest first | the server's capture folder |
| `/dashboard/harness/captures/<file>?lines=&name=&dir=&from=&to=` | a capture's last records (200 by default), by packet name or note text (a regular expression) and direction, read from the file's last 8 MB; with `from`/`to` (ms, as the records' `t`; 2.36.0) the first that match in that time, from the whole file | `tail_jsonl`, `range_jsonl` |
| `/dashboard/harness/characters`, `/characters/<content id>` | the characters; one's rows and quest summary as a bundle's `characters.json` | `diagnostics._character_state` |
| `/dashboard/harness/config` | the server's config with secrets removed | `diagnostics._sanitised_config` |
| `/dashboard/harness/bundles` | the kept bundles | `diagnostics.kept_bundles` |
| `/dashboard/harness/sheets` (2.34.0) | every Excel sheet of the game install (root.exl), kept 10 minutes | `kawari-questdump sheets` |
| `/dashboard/harness/layout/<territory>?object=&layer=&kind=` (2.35.0) | a territory's layout: each layer's header (active by default, its filter) and objects, up to 2,000 | `kawari-questdump layout` |
| `/dashboard/harness/sheet/<name>?rows=&where=` (2.34.0) | a sheet's rows, columns named as EXDSchema names them (`#index` where it has none), up to 500: `rows` IDs and ranges, `where` `COLUMN=VALUE` | `kawari-questdump sheet` |
| `/dashboard/harness/quest/<id>?listing=&refresh=` (2.38.0) | a quest's dump: `quest.json` (params, listeners, todos, rewards) and the client script's listing (cut at 400,000 characters), from Quest Lab's store; `dumped_now` says whether it was dumped for this answer. `listing=0` leaves the listing out, `refresh=1` dumps it again | the store (`questlab._root()`), else `kawari-questdump dump <id> --listing` into it |
| `/dashboard/harness/quests?ids=&after=&count=&listing=&refresh=` (2.38.0) | the dumps stored (ID, script, name, level); `ids` (up to 40) gives them whole, dumping in one run those that aren't (`not_found` for IDs the tool wrote nothing for); `after=ID&count=N` the N quests after ID in its journal genre; `listing=1` adds the listings | the store, else `kawari-questdump dump` / `chain` into it |
| `/dashboard/harness/navmesh?find=`, `/dashboard/harness/navmesh/<path>` (2.37.0) | the navmeshes and collision files kawari-navimesh made (`.nvm`, `.nvm.col`), by part of their path, up to 200; one of them as it is (`send_file`, only from inside the folder). For reproducing a bot's walk against the zone's real collision (the Praetorium's rubble, 2026-11-26). Made from Square Enix's data: never committed | the data dir's `navimesh/` (`_navmesh_dir`) |

What it holds to:

* **It only reads.** Every route is a GET that changes nothing. A restart, a build, a deploy and sending a bundle
  stay on the dashboard's pages behind their forms and CSRF token: a session asks Bob before pressing one.
* **The dashboard's sign-in is the only way in**: Bob signs in in the browser the session uses. There's no token
  (one would have to be handed to the session and typed by it, which it doesn't do, and would sit in a URL).
* **Capped**: lines read and returned, a line's length (4,000), a capture's tail (8 MB), a pattern's length (200).

**The game's data** (2.34.0, Bob, 2026-11-25: "if we extend the API harness ... you could browse the client data in
its entirety", while Gaius stood in the Praetorium's first boss's arena with retail's packets and Kawari's the same
and only the sheets left to look at). The two `sheet` routes run the active build's `kawari-questdump` in a
throwaway container from the server's image with the game install mounted read-only (`questlab._tool_spec`, as Quest
Lab runs it), writing into a folder of the dumps that's removed once read (`_read_game_data`). A build without the
`sheet` command says so (build the fork again). What comes back is Square Enix's data: for reading in the browser,
never for a commit. Not checked against Bob's server before it's deployed.

How a session uses it: open `http://192.168.1.5:7301/dashboard/harness/status` in Bob's Chrome and read the page's
text. A redirect to the sign-in page means Bob isn't signed in there. The Diagnostics page links to it.

**Bringing several dumps over** (2026-12-15: seven quests' listings, 127,000 characters of base64). The page fetches
them, gzips the JSON (`CompressionStream`) and writes it as base64 into the page's body in pieces of about 30,000
characters, each read as the page's text (a longer read is refused.) Mark a piece's ends with something base64
can't hold (`<` and `>` would do), and cut the pieces by offset: that day's markers were `Q1S` and `Q1E`, taking
them off with a pattern took nine three-character runs of the data with them, and the gzip no longer opened. The
page was asked where the pattern matched (nine offsets) and they were put back.

Checked with Flask's test client against a made-up data folder (signed out: redirected; not an administrator: 403;
each route; a bad pattern, a capture name with a path in it, a POST) and the two pure parts (`problems_in`,
`filter_lines`) against log lines from Bob's bundles and this change's new messages. First read from Bob's server the same
day (2.31.0, signed in in his Chrome): `status`, `log/problems`, `log?grep=` and a capture's records (fetched from the
page with the browser's JavaScript and summarised there, since a whole capture is too long to read as text) found why
the first build with frames never loaded in (`networking.md`).

