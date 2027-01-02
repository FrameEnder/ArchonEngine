# FrameEnder/Kawari

Bob's fork of Kawari (an FFXIV server emulator). Companion projects: Zodiark
(`FrameEnder/Zodiark`, ArchonEngine ControlPanel before 2.39.0, Kawari Web before 2.26.0) and the private `FrameEnder/kawari-diagnostics` (bundles,
recordings' analyses, the Dalamud plugins).

## The running server

Zodiark's harness (`/dashboard/harness`, 2.31.0 on) is the server's state as JSON: status, the log
(filtered), the log's problem lines, the captures, a character's quest state, and (2.38.0) quest dumps
(`/dashboard/harness/quest/<id>`: read those there instead of asking Bob for them). A session reads it through Bob's
Chrome (`http://192.168.1.5:7301/dashboard/harness`, once he's signed in there) instead of waiting for a bundle. It
only reads; ask Bob before pressing anything on the dashboard that changes the server
(`docs/src/fork/kawari-web.md`, "The harness").

## Read first

The fork's documentation is `docs/src/fork/` (an mdbook section, start at `overview.md`). It describes every fork
feature and mechanic, where it lives, how it was verified, and what's missing.

## Keep the documentation current

**Every change updates `docs/src/fork/` in the same commit:**

* the page for the feature it touches, or a new page added to `docs/src/SUMMARY.md` under "FrameEnder fork";
* `changelog.md`: an entry under today's date (write `—` for the commit's own hash; fill in the previous one's);
* `known-issues.md`: add what was found, remove what was fixed;
* `quests.md`'s table when a quest is added or re-verified.

New facts learned while debugging (packet layouts, client behaviour, retail numbers) go in the relevant page even
when no code changes.

## Rules

* Square Enix's files never go in git: `.luab` scripts, quest dumps (`quest-dumps/` is ignored), sheets,
  `ffxiv_dx11.exe`, recordings with game text.
* Don't hardcode game text; read names and text from game data at runtime. Recorded numbers are fine, with a comment
  saying where they came from.
* Fork opcodes go in `resources/data/fork_opcodes.yml`, never upstream's `opcodes.yml`.
* Minimal, focused changes; list every changed file when reporting.
* Play mechanics out as retail did: when something is missing (a packet, an ActorControl, a timing), build it the way
  retail does, as a reusable piece later content can use, not a workaround in one script (`overview.md`). Build it
  then and there: when the captures or recordings at hand show how retail does it, it isn't a known issue to note for
  later (`known-issues.md` is for what can't be built yet: no retail data, or Bob's call). Retail's scene 60000 at a
  quest battle's start was put there instead of built on 2026-11-11, and Bob had to ask.
* Work on `test-pending` (since 2026-11-03; `Latest-Quest` before); merge to `master` only with Bob's OK. Palace of
  the Dead work goes on `Deep-Dungeon`.
* Don't run `cargo fmt` on the workspace (it reformats upstream files); `rustfmt --check --edition 2024` the files
  you changed.
* A fix from one of Bob's bundles gets a test that would have caught it (`docs/src/fork/testing.md`): the server's side
  in `servers/world/src/server/bundle_tests.rs`, a script's as a fixture (`replay`, `battle-sim`, `duty-sim`). A duty
  script change keeps `questkit duty-sim` passing (`--update-known` only for what's really still wrong).
* New Chronofoil captures are read with `python3 tools/questkit chronofoil <captures> --layers --save` when they
  come in: it fails where `resources/data/layer_filters.json` doesn't give a key retail named (The Black Wolf's
  Ultimatum's sat in two captures for three days, 2026-11-15), and keeps the keys for the tests.
* Dungeons, trials and quest battles follow `docs/src/fork/duty-procedure.md`: every retail capture of the territory
  read with `python3 tools/questkit npc-audit <territory> <captures…>`, the timelines settled from its facts
  (`--write --aims`), each fact built or listed in `known-issues.md`, the audit clean before Bob plays, and every run
  of his read with `npc-audit <territory> --run <the harness's capture>` before his notes. duty-sim passing says
  nothing of the server's NPCs.
* Quest scripts follow the pattern in `docs/src/fork/quests.md` and are checked against the client's script and a
  retail recording (simulate with lupa before Bob tests).
