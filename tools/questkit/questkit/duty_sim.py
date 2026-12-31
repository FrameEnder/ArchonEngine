"""Dungeons and trials played headless: a duty's director script run against what the same duty did on retail, as
`battle_sim.py` does quest battles (docs/src/fork/testing.md).

A **duty fixture** (`tools/questkit/duties/<ContentFinderCondition>-<capture>.json`, numbers only) is one retail run
of the duty from a Chronofoil capture (`questkit chronofoil --battle N.V`), in seconds from the duty commencing
(the director's 0x40000001, Kawari's `onCommence`):

* `npcs`: by layout ID, each of its lives (one, or one per attempt when the party wiped): when it appeared (`spawn`,
  null: there from the start), when it first had a target (`pulled`), when its health reached 0 (`death`), its health
  in percent over time (`hp`), its maximum HP and where it stood (`pos`, when it moved);
* `player` and `party`: where the capturing player and the rest of the party (players, Duty Support members) stood
  over time, and the player's health; `players`: which of the party were players (`info` has those as `player2`...
  too, as the server's does);
* `casts`: the NPCs' casts by layout ID;
* `wipes`: when the party wiped and when the duty recommenced (the director's 0x40000005 and 0x40000006);
* `ranges` (written by hand): when the party walked into one of the script's event ranges (`onGimmickRect`), which a
  capture doesn't say: `[[seconds, range ID]]` (Sastasha's cove, as its boss first appeared);
* `bars`: the progress bars of the party's event actions (a door being opened: ActorControlTarget 3 with 1 and the
  EventAction row as it began, 0 as it ended): when, the row, how long;
* `scenes` (fixtures made since 2026-11-17): when the director's own scenes ended after the start, `[[seconds,
  scene]]`: the script hears `onSceneFinished` then (the Porta Decumana's cutscene between its two fights);
* `events`, what the script must do as retail did: the boss music (`bgm`, the director's 0x80000001), objectives done
  (`objective`, 0x80000016), the director's sequences, and `complete` (0x40000003); in fixtures made since 2026-11-11
  also the fight's own timeline: battle talk (`talk`, its text ID), a laid-out NPC's ActionTimelines (`timeline`,
  `[layout, timeline]`: ActorControl 407) and every NPC the run brought out after the start (`appear`, its layout),
  which the script must do through `battle_talk`, `play_action_timeline` and `spawn_bnpc`. Only the kinds a fixture
  has are compared, so older fixtures go on as they were.

The simulator runs the real script in Lua 5.4 as the server does: `onSetup`, `onCommence` at 0, `onUpdate` every half
second with every living NPC's health and details (`info[layout] = { hp, max_hp, x, y, z, target, id }`, `player1`,
`party1`...) from retail's run, `onActorDeath` and `onActorCast` when retail's NPCs fell and cast, `onPartyWipe` and
`onDutyRecommence` at retail's wipes, and at each of retail's progress bars `onGimmickAccessor` for the script's event
objects (its `EOBJ_*` globals) until one answers with that event action, whose `onEventActionCast` follows when the
bar ended. A director call after `director:delay(n)` counts n seconds later, as on the
server. An NPC retail brought out during the run is there once the script brings it out (`spawn_bnpc`, `spawn_boss`),
its life counted from then.

Checked: no Lua error; the script's music, objectives, sequences and completion against retail's, in order, each
within the tolerance. (Not that what it spawns exists: a duty's NPCs are in the game's own layout as well as the
drop-ins, and the game's isn't here.)

`rehearse_wipes` is the check no capture is needed for: in each boss fight, a wipe halfway through the fight and the
fight again must make the script do the second time what it did the first (a script that forgets to reset a flag in
`onPartyWipe` does less, or nothing: the boss that never casts again after a wipe.)

What it doesn't simulate: the server's own part (enmity, who hits whom, the party's NPCs, the wipe's return, packets):
`servers/world/src/server/bundle_tests.rs` has that side, without the game's data.
"""

from __future__ import annotations

import json
import math
from dataclasses import dataclass, field
from pathlib import Path

from . import contract, repo
from .battle_sim import _health_then, _number_after, _position_then

DUTIES = repo.ROOT / "tools" / "questkit" / "duties"
CONTENT_SCRIPTS = repo.SCRIPTS / "content"
TICK = 0.5
TIMER = 0.1  # the server's DIRECTOR_TIMER_MILLISECONDS
DEFAULT_TOLERANCE = 3.0
AFTER_LAST_EVENT = 20.0
SETUP_CLOCK = -1000.0
DONE_SEQUENCES = (0xFE, 0xFF)

# The director's events (ActorControlSelf 109: the director, the event, its arguments.)
DIRECTOR_EVENT = 109
DUTY_COMMENCE, DUTY_COMPLETE, PARTY_WIPE, DUTY_RECOMMENCE = 0x40000001, 0x40000003, 0x40000005, 0x40000006
BGM, OBJECTIVE_DONE = 0x80000001, 0x80000016
EVENT_ACTION_BAR = 3  # ActorControlTarget: 1 and the EventAction row as a progress bar begins, 0 as it ends
ACTION_TIMELINE = 407  # ActorControl: an NPC plays an ActionTimeline (its first parameter)
# The event kinds a fixture can have that come from the fight itself (made since 2026-11-11); compared only where a
# fixture has them.
FIGHT_KINDS = ("talk", "timeline", "appear")
HELPER_BASE = 9020
# One of Duty Support's members' BNpcBases (the Marauder's), for a fixture's party members that weren't players: a
# fixture doesn't keep whose is whose.
DUTY_SUPPORT_BASE = 14646
# A player's summoned pets (the Summoner's and Scholar's: BNpcBases 13498 to 13504): not of the party. A fixture made
# before 2026-11-17 from a Summoner's run has them as members (Castrum Meridianum's ambush came 15 s early in the
# simulator: a pet had run ahead.)
SUMMONED_PETS = frozenset(range(13498, 13505))


# --- making a fixture -----------------------------------------------------------------------------------------------

def _sparse(points: list, step: float = 0.5) -> list:
    """Positions thinned: one kept when it's this far from the last kept."""
    kept: list = []
    for point in points:
        if not kept or sum((a - b) ** 2 for a, b in zip(point[1:], kept[-1][1:])) >= step * step:
            kept.append(point)
    return kept


def fixture_from_run(run: dict, script: str, source: str = "", unlaid: dict[int, int] | None = None) -> dict:
    """A duty fixture from a battle run of a duty visit (`questkit chronofoil --battle N.V`). `unlaid`: the script's
    IDs for NPCs retail gave no layout ID, by BNpcBase."""
    actors = run.get("Actors", {})
    you = next((k for k, a in actors.items() if a.get("Kind") == "you"), None)
    director = [(c["S"], c["Params"]) for c in run.get("Controls", [])
                if c.get("Category") == DIRECTOR_EVENT and str(c.get("Id")) == you]
    commence = next((t for t, p in director if p[1] == DUTY_COMMENCE), None)
    if commence is None:
        raise ValueError("the run has no DutyCommence (the director's 0x40000001): not a duty's visit from its start")

    def rel(t: float) -> float:
        return round(t - commence, 2)

    positions: dict[str, list] = {}
    health: dict[str, list] = {}
    targets: dict[str, list] = {}
    for sample in run.get("Samples", []):
        key = str(sample.get("Id"))
        if "P" in sample:
            positions.setdefault(key, []).append([rel(sample["S"]), *[round(v, 1) for v in sample["P"]]])
        if "Hp" in sample:
            health.setdefault(key, []).append([rel(sample["S"]), sample["Hp"]])
        if "T" in sample:
            targets.setdefault(key, []).append([rel(sample["S"]), sample["T"]])
    for action in run.get("Actions", []):  # each hit says its target's HP too
        for target in action.get("Targets", []):
            if "Hp" in target:
                health.setdefault(str(target["Id"]), []).append([rel(action["S"]), target["Hp"]])

    def percent(hp: int, max_hp: int) -> float:
        # To a hundredth: a tenth hid a line crossed by a hair (the Porta Decumana's 36 % at 35.98 %, which a fixture
        # had as 36.0 until the next hit 5 s later: Bob's run of 2026-11-18.)
        # (Down, not to the nearest: the Howling Eye (Hard)'s Garuda went at 115904 of 231819, 49.998 %.)
        return max(10000 * hp // max_hp / 100, 0.01) if hp > 0 else 0.0

    npcs: dict[str, list] = {}
    events: list = []
    for key, actor in sorted(actors.items(), key=lambda item: item[1].get("Seen", 0)):
        # One with no layout ID (a boss's part the script spawns under an ID of its own) is kept under the script's ID
        # for it, when `unlaid` says so by its BNpcBase (the Navel's Heart of the Mountain.)
        layout = actor.get("LayoutId") or (unlaid or {}).get(actor.get("BaseId"))
        if actor.get("Kind") != "battle npc" or not layout or not actor.get("MaxHp"):
            continue
        curve: list = []
        # (By their time alone: two hits in the same instant stay in the order they came. Sorted by their health too, the
        # Howling Eye (Hard)'s Garuda was at 49.63 and then at 50.02 till her next hit 4 s later, and vanished late.)
        for t, hp in sorted(health.get(key, []), key=lambda p: p[0]):
            pct = percent(hp, actor["MaxHp"])
            # Kept small: a point when the health has moved a fifth of a percent (and as it reaches 0.) A whole
            # percent hid what a boss decided by: Isgebind flies below 85 %, and was at 84.8 % in one pull and
            # 85.04 % in another when it looked (Bob's capture 216f28eb, 2026-11-17.)
            # (And as it goes past a whole percent, what `onUpdate` is told: two players took five minutes over the
            # Bowl of Embers (Hard), and its Ifrit's 70 % came 2 s late, 2026-12-30.)
            if (not curve or abs(curve[-1][1] - pct) >= 0.2 or (pct <= 0 < curve[-1][1])
                    or int(pct) != int(curve[-1][1])):
                curve.append([t, pct])
        spawn = rel(actor["Seen"])
        death = rel(actor["Died"]) if "Died" in actor else None
        zero = next((p[0] for p in curve if p[1] <= 0), None)
        if zero is not None and (death is None or zero < death):
            death = zero
        pulled = next((t for t, target in sorted(targets.get(key, [])) if target), None)
        path = sorted(positions.get(key, [])) or [[spawn, *[round(v, 1) for v in actor["Position"]]]]
        # `Seen` is its latest appearance to the capturing player (one that left their sight and came back into it
        # has a new one): it was there from its first position.
        spawn = min(spawn, path[0][0])
        # Where it went, for one that fought a while (a boss a script may place things by); where it stood, for the rest.
        long_fight = pulled is not None and (death if death is not None else rel(actor.get("LastSeen", 0))) - pulled >= 20
        life = {"spawn": spawn if spawn > 1.0 else None, "pulled": pulled, "death": death, "hp": curve,
                "max_hp": actor["MaxHp"], "base": actor.get("BaseId", 0),
                "pos": _sparse(path, 2.0) if long_fight else path[:1],
                "gone": rel(actor["LastSeen"]) if "LastSeen" in actor else None}
        npcs.setdefault(str(layout), []).append(life)

    party = {}
    others = [k for k, a in sorted(actors.items(), key=lambda item: item[1].get("Seen", 0))
              if k != you and (a.get("Kind") == "player"
                               or (a.get("Kind") == "battle npc" and not a.get("LayoutId") and a.get("Battalion") == 0
                                   and a.get("BaseId") not in SUMMONED_PETS
                                   and a.get("MaxHp", 0) > 1 and len(positions.get(k, [])) > 20))]
    players = []
    for index, key in enumerate(others[:7], 1):
        party[f"party{index}"] = _sparse(sorted(positions.get(key, [])), 2.0)
        if actors[key].get("Kind") == "player":
            players.append(f"party{index}")

    player_health: list = []
    if you is not None and actors[you].get("MaxHp"):
        for t, hp in sorted(health.get(you, []), key=lambda p: p[0]):
            pct = round(100 * hp / actors[you]["MaxHp"], 1)
            if not player_health or player_health[-1][1] != pct:
                player_health.append([t, pct])

    wipes = []
    for t, params in director:
        if params[1] == PARTY_WIPE:
            wipes.append([rel(t), None])
        elif params[1] == DUTY_RECOMMENCE and wipes and wipes[-1][1] is None:
            wipes[-1][1] = rel(t)
        elif params[1] == BGM and t >= commence:
            events.append([rel(t), "bgm", params[2]])
        elif params[1] == OBJECTIVE_DONE:
            events.append([rel(t), "objective", params[2]])
        elif params[1] == DUTY_COMPLETE:
            events.append([rel(t), "complete"])
    for event in run.get("Events", []):
        if event.get("Kind") == "battle talk" and event["S"] >= commence:
            text = _number_after(event.get("Text", ""), "text")
            if text is not None:
                events.append([rel(event["S"]), "talk", text])
    for control in run.get("Controls", []):
        actor = actors.get(str(control.get("Id")))
        if (control.get("Category") == ACTION_TIMELINE and control["S"] >= commence and actor
                and actor.get("Kind") == "battle npc" and actor.get("LayoutId")):
            events.append([rel(control["S"]), "timeline", [actor["LayoutId"], control["Params"][0]]])
    for layout, lives in npcs.items():
        for life in lives:
            if life["spawn"] is not None and life["spawn"] >= 0:
                events.append([life["spawn"], "appear", int(layout)])
    last = None
    for event in run.get("Events", []):
        if event.get("Kind") == "sequence":
            sequence = _number_after(event["Text"], "sequence")
            if event["S"] > commence and sequence not in DONE_SEQUENCES and sequence != last:
                events.append([rel(event["S"]), "sequence", sequence])
            last = sequence

    casts = []
    for event in run.get("Events", []):
        if event.get("Kind") != "cast":
            continue
        actor = actors.get(str(event.get("Id")))
        action = _number_after(event.get("Text", ""), "action")
        if actor and actor.get("LayoutId") and action is not None and rel(event["S"]) >= 0:
            casts.append([rel(event["S"]), actor["LayoutId"], action])

    # The enemies' own actions their director hears of though they land on nobody it knows (`effects:heard()`), as they
    # land: Snowcloak's harriers' Dragon's Blood, which turns them (2026-12-23.)
    heard_actions = _heard_actions()
    heard = []
    for action in run.get("Actions", []):
        actor = actors.get(str(action.get("Source")))
        if (actor and actor.get("Kind") == "battle npc" and actor.get("LayoutId")
                and action.get("Action") in heard_actions and rel(action["S"]) >= 0):
            heard.append([rel(action["S"]), actor["LayoutId"], action["Action"]])

    # The party's event actions' progress bars (anyone's: whoever opened the door.)
    bars: list = []
    open_bars: dict = {}
    for control in run.get("Controls", []):
        if control.get("Category") != EVENT_ACTION_BAR or control.get("Packet") != "ActorControlTarget":
            continue
        began, action = control["Params"][0], control["Params"][1]
        key = (control["Id"], action)
        if began == 1 and control["S"] >= commence:
            open_bars[key] = control["S"]
        elif began == 0 and key in open_bars:
            start = open_bars.pop(key)
            bars.append([rel(start), action, round(control["S"] - start, 2)])

    # The ends of the director's own scenes after the start (a cutscene halfway through: the Porta Decumana's.)
    scenes = []
    for event in run.get("Events", []):
        if event.get("Kind") == "scene end" and event["S"] > commence:
            scene = _number_after(event.get("Text", ""), "scene")
            if scene is not None:
                scenes.append([rel(event["S"]), scene])

    events.sort(key=lambda e: (e[0], e[1]))
    fixture = _fixture(run, script, source, npcs, positions, you, player_health, party, players, casts, wipes, bars,
                       events)
    if scenes:
        fixture["scenes"] = scenes
    if heard:
        fixture["heard"] = heard
    return fixture


def _heard_actions() -> set[int]:
    """The actions whose script asks for its landing to be heard (`effects:heard()`.)"""
    found = set()
    for path in (CONTENT_SCRIPTS.parent / "actions").glob("*/*_*.lua"):
        if "effects:heard()" in path.read_text(encoding="utf-8"):
            found.add(int(path.stem.rsplit("_", 1)[1]))
    return found


def _fixture(run, script, source, npcs, positions, you, player_health, party, players, casts, wipes, bars, events):
    return {"duty": run.get("ContentFinderCondition", 0), "script": script, "source": source or run.get("Source", ""),
            "tolerance": DEFAULT_TOLERANCE, "npcs": npcs,
            "player": {"pos": _sparse(sorted(positions.get(you, [])), 1.5), "hp": player_health},
            "party": party, "players": players, "casts": casts, "wipes": wipes, "bars": sorted(bars), "events": events}


def save(fixture: dict, path: Path) -> Path:
    """One life, one position path a line: readable diffs, small files."""
    path.parent.mkdir(parents=True, exist_ok=True)
    lines = ["{"]
    for key in ("duty", "script", "source", "wipe_restarts", "picks", "tolerance", "tolerances", "once", "ranges", "held"):
        if key in fixture:
            lines.append(f' {json.dumps(key)}: {json.dumps(fixture[key])},')
    lines.append(' "npcs": {')
    rows = [f'  {json.dumps(layout)}: [' + ", ".join(json.dumps(life, separators=(",", ":")) for life in lives) + "]"
            for layout, lives in fixture["npcs"].items()]
    lines.append(",\n".join(rows))
    lines.append(" },")
    for key in ("player", "party", "players", "casts", "wipes", "bars", "scenes", "heard"):
        if key not in fixture:
            continue
        lines.append(f' {json.dumps(key)}: {json.dumps(fixture[key], separators=(",", ":"))},')
    lines.append(' "events": [')
    lines.append(",\n".join("  " + json.dumps(event) for event in fixture["events"]))
    lines += [" ]", "}"]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return path


# --- running the script ---------------------------------------------------------------------------------------------

@dataclass
class SimResult:
    name: str
    script: Path | None
    ok: bool = False
    problems: list[str] = field(default_factory=list)
    matched: list[tuple] = field(default_factory=list)  # (kind, value, retail time, script time)
    calls: list[tuple] = field(default_factory=list)  # (time, name, args)
    error: str | None = None


class Stage:
    """The script in a Lua runtime with a director that records what it's told."""

    def __init__(self, script: Path):
        from lupa.lua54 import LuaRuntime

        self.lua = LuaRuntime(unpack_returned_tuples=True)
        self.lua.execute("math.randomseed(1)")  # a script's random choices the same every run
        self.clock = SETUP_CLOCK
        self.delay = 0.0
        self.calls: list[tuple] = []
        self.next_actor = 900000
        self.actor_layouts: dict[int, int] = {}
        self.lua.globals().LOG = self._log
        # The script's clock is the run's (a script that times things by `os.time()`: the Bowl of Embers'.)
        self.lua.globals().NOW = lambda: self.clock
        self.lua.execute("os.time = function() return math.floor(NOW() + 100000) end "
                         "os.clock = function() return NOW() + 100000 end")
        # Global.lua's helpers, as the server gives every script (it reads constants the server defines, ALL_CAPS: 0
        # while it loads.)
        self.lua.execute('setmetatable(_G, {__index = function(_, k) if type(k) == "string" '
                         'and k:match("^[A-Z][A-Z_0-9]*$") then return 0 end end})')
        self.lua.execute((repo.SCRIPTS / "Global.lua").read_text(encoding="utf-8"))
        self.lua.execute("setmetatable(_G, nil)")
        self.lua.execute((repo.SCRIPTS / "content" / "lib" / "Battle.lua").read_text(encoding="utf-8"))
        # The dungeon framework, as the server loads it before every duty's script.
        self.lua.execute((repo.SCRIPTS / "content" / "lib" / "Dungeon.lua").read_text(encoding="utf-8"))
        # (`director:now()` is the clock here, as the server's is its own: what `onTimer` is called with.)
        self.director = self.lua.eval("""setmetatable({}, { __index = function(_, name)
            if name == "now" then
                return function() return NOW() end
            end
            return function(_, ...) return LOG(name, ...) end
        end })""")
        self.lua.execute(Path(script).read_text(encoding="utf-8"))
        self.g = self.lua.globals()
        contract.watch(self.lua, script, "duty", Path(script).name, lambda: self.clock, lambda: self.calls)

    def pin(self, name: str, answers: list):
        """A global function of the script's answers with these, in turn, before its own."""
        own = self.lua.globals()[name]
        if own is None:
            raise ValueError(f"the script has no function {name} to pin")
        left = list(answers)

        def answer(*args):
            if not left:
                return own(*args)
            value = left.pop(0)
            return self.lua.table_from(value) if isinstance(value, list) else value

        self.lua.globals()[name] = answer

    def _log(self, name, *args):
        if name == "delay":
            self.delay = float(args[0] or 0) if args else 0.0
            return None
        args = [dict(a.items()) if hasattr(a, "items") else a for a in args]
        if name == "play_action_timeline" and args and args[0] in self.actor_layouts:
            # Retail's ActionTimelines are a fixture's by layout: one of several NPCs of the same layout (the
            # Praetorium's five of 9055067), which the script can only tell apart by actor ID, counts as its layout.
            args[0] = self.actor_layouts[args[0]]
        self.calls.append((round(self.clock + self.delay, 2), name, args))
        if name in ("spawn_bnpc", "spawn_tethered_bnpc", "spawn_bnpc_part"):
            # The server gives back the new actor's ID (of a boss or an event object, nothing; until 2026-12-23 the
            # stand-in gave theirs too.)
            self.next_actor += 1
            if args and isinstance(args[0], (int, float)):
                self.actor_layouts[self.next_actor] = int(args[0])
            return self.next_actor
        return None

    def call(self, hook: str, *args) -> bool:
        """A hook of the script's, if it has it; each starts with no delay, as the server's director does."""
        function = self.g[hook]
        if function is None:
            return False
        self.delay = 0.0
        function(self.director, *args)
        self.delay = 0.0
        return True


# (A tethered one is spawned as any: the Praetorium's Death Claws, Tam-Tara's shields.)
SPAWNS = ("spawn_bnpc", "spawn_boss", "spawn_bnpc_part", "spawn_tethered_bnpc")


def _points(pct: float, max_hp: int) -> int:
    """A fixture's health in percent as points. Its lowest for someone alive, 0.01 %, is 1 HP: an NPC that doesn't
    fall is held there (the Praetorium's last boss and its four, whose scripts wait for exactly that.)"""
    if 0 < pct <= 0.01:
        return 1
    return round(pct * max_hp / 100)


class World:
    """Retail's run, as the script is shown it."""

    def __init__(self, fixture: dict, stage: Stage, scripted: set[int] | None = None):
        self.fixture = fixture
        self.stage = stage
        # The layouts the script itself brings out (`scripted_layouts`): there once it has, not when retail had them.
        self.scripted = scripted or set()
        self.lives = {int(layout): lives for layout, lives in fixture["npcs"].items()}
        # Each layout's life in play and how far the script's clock is from retail's for it (it spawned it later.)
        self.life: dict[int, dict] = {}
        self.offset: dict[int, float] = {}
        self.dead: set[tuple] = set()
        self.casts_heard: set[tuple] = set()
        self.seen_calls = 0
        self.problems: list[str] = []
        self.shift = 0.0  # a rehearsal's: retail's clock is this far behind the script's
        self.spawned: set[int] = set()  # the layouts the script has brought out
        self.rehearsing: tuple | None = None  # a rehearsal's second go: the boss's layout and its life
        # A rehearsal's wipe until its second go: every NPC is home, whole and after nobody, as the server sends them
        # (`wipe.rs`); without it a boss beside the one rehearsed went on as retail's was then, hurt and fighting, and
        # a script that waits for its boss to be home before a new pull (content/lib/Dungeon.lua) never saw it.
        self.home_until: float | None = None
        self.home_boss: tuple | None = None  # the boss rehearsed and its life: home in those updates too

    def follow_calls(self) -> None:
        for t, name, args in self.stage.calls[self.seen_calls:]:
            if name == "despawn_bnpc" and args and isinstance(args[0], (int, float)) and int(args[0]) in self.life:
                # One the script brought out and takes away again is gone: it doesn't fall later.
                del self.life[int(args[0])]
                del self.offset[int(args[0])]
            if name in SPAWNS and args and isinstance(args[0], (int, float)) and int(args[0]) in self.lives:
                layout = int(args[0])
                self.spawned.add(layout)
                later = [life for life in self.lives[layout] if life["spawn"] is not None]
                if not later or layout not in self.scripted:
                    continue  # there from the start on retail: its lives follow retail's clock
                if self.rehearsing is not None and layout == self.rehearsing[0]:
                    # A rehearsal's second go: the boss the script brings back is retail's of the first go, its fight
                    # beginning where the first did.
                    self.life[layout], self.offset[layout] = self.rehearsing[1], self.shift
                    continue
                from_start = [life for life in self.lives[layout] if life["spawn"] is None]
                if from_start and t <= 0.0 and self.rehearsing is None:
                    # Brought out as the duty begins (`onSetup`) and there from the start on retail too, back after
                    # each wipe (The Whorleater (Hard)'s Leviathan, 2026-12-09): its first life, on retail's clock.
                    # Until then it was matched to the life nearest the start of those retail brought out later,
                    # the fourth pull's, and fought it from the first.
                    self.life[layout], self.offset[layout] = from_start[0], 0.0
                    continue
                # The life nearest in time to when the script brings it out.
                life = min(later, key=lambda l: abs(l["spawn"] + self.shift - t))
                self.life[layout] = life
                self.offset[layout] = max(t, 0.0) - life["spawn"]
        self.seen_calls = len(self.stage.calls)

    def _life_now(self, layout: int, then: float) -> dict:
        """Of an NPC the script brought out: the life it's in at retail's `then`. Retail brought some back itself
        (a boss gone back to its room when the player fell, with no wipe: the Stone Vigil's last, Duty Support),
        which the script's one spawn stands for."""
        lives = self.lives[layout]
        first = lives.index(self.life[layout])
        later = [life for life in lives[first:] if life["spawn"] is not None and life["spawn"] <= then]
        return later[-1] if later else self.life[layout]

    def present(self, t: float) -> dict[int, tuple[dict, float]]:
        """The NPCs alive at t (the script's clock): each layout's life and retail's time for it."""
        out = {}
        for layout, lives in self.lives.items():
            if layout in self.life:
                then = t - self.offset[layout]
                life = self._life_now(layout, then)
                if life["spawn"] is not None and then < life["spawn"]:
                    continue
            elif layout in self.scripted:
                continue  # the script hasn't brought it out
            else:
                # Retail's own: there from when the capturing player first saw it (or the start.)
                then = t - self.shift
                started = [l for l in lives if l["spawn"] is None or l["spawn"] <= then]
                if not started:
                    continue
                life = started[-1]
            if life["death"] is not None and then >= life["death"]:
                continue
            if life["death"] is None and life.get("gone") is not None and then > life["gone"] + 1.0:
                continue
            out[layout] = (life, then)
        return out

    def twins(self, layout: int, life: dict) -> tuple[list, list]:
        """The lives brought out of a layout with this one, and the script's actor IDs for them, in the same order."""
        twins = [other for other in self.lives[layout] if other["spawn"] == life["spawn"]]
        return twins, [actor for actor, of in self.stage.actor_layouts.items() if of == layout][-len(twins):]

    def actor_of(self, layout: int, life: dict) -> int:
        """The actor ID the script has for a life (its layout if it never got one), as the server gives a death's."""
        twins, actors = self.twins(layout, life)
        return next((actor for actor, twin in zip(actors, twins) if twin is life), layout)

    def tick_home(self, t: float) -> None:
        """An update while everyone is home after a wipe: each NPC there, whole and after nobody, and nothing else."""
        stage, lua = self.stage, self.stage.lua
        health, info = {}, {}
        present = self.present(t)
        if self.home_boss is not None and self.home_boss[0] not in present:
            # The boss rehearsed stays in its room (the server sends it home; it isn't brought out again): the stretch
            # to replay may begin as it appeared (Sastasha's Chopper, pulled within a second of coming), which left it
            # gone till its second go, after someone at once.
            layout, life = self.home_boss
            present[layout] = (life, life.get("spawn") or 0.0)
        for layout, (life, then) in present.items():
            health[layout] = 100
            x, y, z = _position_then(life["pos"], life.get("spawn") or then)
            info[layout] = lua.table_from({"hp": life["max_hp"], "max_hp": life["max_hp"], "x": x, "y": y, "z": z,
                                           "id": layout})
        stage.call("onUpdate", lua.table_from(health), 100, lua.table_from(info))
        self.follow_calls()

    def tick(self, t: float) -> None:
        """One half second: deaths and casts retail had by now, then `onUpdate`."""
        stage, lua = self.stage, self.stage.lua
        stage.clock = t
        for layout, lives in self.lives.items():
            candidates = lives[lives.index(self.life[layout]):] if layout in self.life else lives
            for life in candidates:
                key = (layout, id(life))
                if life["death"] is None or key in self.dead:
                    continue
                then = t - (self.offset[layout] if layout in self.life else self.shift)
                if layout not in self.life and layout in self.scripted:
                    continue  # the script hasn't brought it out
                if then >= life["death"]:
                    self.dead.add(key)
                    x, y, z = _position_then(life["pos"], life["death"])
                    stage.call("onActorDeath", layout, lua.table_from({"x": x, "y": y, "z": z}),
                               self.actor_of(layout, life))
                    self.follow_calls()
        present = self.present(t)
        # One that goes at the health its director holds it at instead of dying (the Howling Eye (Hard)'s sisters): 1 HP
        # and gone from retail's run a moment later.
        if stage.g["onHealthFloor"] is not None:
            held = {int(args[0]) for _, name, args in stage.calls
                    if name == "set_health_floor" and args and isinstance(args[0], (int, float))}
            for layout, (life, then) in list(present.items()):
                if (layout in held and (layout, id(life)) not in self.dead and life["hp"]
                        and _points(_health_then(life["hp"], then), life["max_hp"]) <= 1):
                    self.dead.add((layout, id(life)))
                    stage.call("onHealthFloor", layout, self.actor_of(layout, life))
                    self.follow_calls()
            present = self.present(t)
        for cast in self.fixture.get("casts", []):
            at, layout, action = cast
            if layout not in present or (at, layout, action) in self.casts_heard:
                continue
            life, then = present[layout]
            if then >= at and at >= (life["spawn"] or -1e9):
                self.casts_heard.add((at, layout, action))
                x, y, z = _position_then(life["pos"], at)
                stage.call("onActorCast", layout, action, layout, x, y, z)
                self.follow_calls()
        # What landed that the script hears of, half a second after it did (the server's `EFFECT_RESULT_AFTER`.)
        for landed in self.fixture.get("heard", []):
            at, layout, action = landed
            if layout not in present or (at, layout, action, "landed") in self.casts_heard:
                continue
            life, then = present[layout]
            if then >= at + 0.5 and at >= (life["spawn"] or -1e9):
                self.casts_heard.add((at, layout, action, "landed"))
                if stage.g["onActionLandedOnNpcs"] is not None:
                    stage.call("onActionLandedOnNpcs", layout, action, lua.table_from([layout]), layout)
                    self.follow_calls()
        health, info = {}, {}
        for layout, (life, then) in self.present(t).items():
            # Held between its points (one a percent): an NPC's health moves only when it's hit, and a boss not yet
            # pulled is whole (a script may wait for that: the Howling Eye's new Garuda after a wipe.)
            pct = _health_then(life["hp"], then) if life["hp"] else 100.0
            home = self.home_until is not None and t < self.home_until
            if home:
                pct = 100.0
            # In whole percent, as the server gives it (`health_points * 100 / max_health_points`): a script's "at
            # 40 %" is 40.0-40.99 there (the Howling Eye's Garuda vanished at 40.2-40.4 %.)
            health[layout] = int(pct)
            x, y, z = _position_then(life["pos"], then)
            entry = {"hp": _points(pct, life["max_hp"]), "max_hp": life["max_hp"], "x": x, "y": y, "z": z,
                     "id": layout}
            if life["pulled"] is not None and then >= life["pulled"] and not home:
                entry["target"] = "player"
                entry["target_id"] = 1
            # (Stunned in retail's run, `"held": [[layout, from, to], ...]`: put in by hand.)
            entry["held"] = any(who == layout and start <= then < end for who, start, end in self.fixture.get("held", []))
            info[layout] = lua.table_from(entry)
        # Several of one layout brought out together (the Praetorium's four of 9055068) are each there by actor ID
        # too, as on the server (`info["actor" .. id]`): the script's spawns in order, retail's lives in the
        # fixture's, each for as long as retail's run has it.
        for layout, life in self.life.items():
            twins, actors = self.twins(layout, life)
            if len(twins) < 2:
                continue
            then = t - self.offset[layout]
            for actor, twin in zip(actors, twins):
                if twin["death"] is not None and then >= twin["death"]:
                    continue
                twin_pct = _health_then(twin["hp"], then) if twin["hp"] else 100.0
                tx, ty, tz = _position_then(twin["pos"], then)
                info[f"actor{actor}"] = lua.table_from({
                    "hp": _points(twin_pct, twin["max_hp"]), "max_hp": twin["max_hp"],
                    "x": tx, "y": ty, "z": tz, "id": actor})
        retail_t = t - self.shift
        player = self.fixture["player"]
        player_pct = _health_then(player["hp"], retail_t) if player.get("hp") else 100.0
        x, y, z = _position_then(player["pos"], retail_t)
        me = {"hp": player_pct, "max_hp": 100, "x": x, "y": y, "z": z, "id": 1}
        info["player"] = lua.table_from(me)
        info["player1"] = lua.table_from(me)
        for index, (key, path) in enumerate(sorted(self.fixture.get("party", {}).items()), 2):
            x, y, z = _position_then(path, retail_t)
            # Duty Support's members have a BNpcBase and players none, as on the server (`Dungeon`'s `duty_support`.)
            base = 0 if key in self.fixture.get("players", ()) else DUTY_SUPPORT_BASE
            info[key] = lua.table_from({"hp": 100, "max_hp": 100, "x": x, "y": y, "z": z, "id": index,
                                        "base_id": base})
            # A member who was a player (a Duty Finder run) is one to the script too, as on the server.
            if key in self.fixture.get("players", ()):
                info[f"player{index}"] = info[key]
        stage.call("onUpdate", lua.table_from(health), player_pct, lua.table_from(info))
        self.follow_calls()


class Driver:
    """A run played to the script: its wipes, its progress bars and its half seconds, in order."""

    def __init__(self, fixture: dict, script: Path, scripted: set[int] | None = None):
        self.fixture = fixture
        self.stage = Stage(script)
        # What a script's own pick gave in this run (`"picks": {"roundsOrder": [["king", 9135958, 9135959]]}`: the
        # global function's name, and what it returns each time it's asked, in order; its own answer after that.)
        # Thornmarch (Hard)'s three rounds came in three orders in four runs.
        for name, answers in fixture.get("picks", {}).items():
            self.stage.pin(name, answers)
        self.world = World(fixture, self.stage, scripted)
        self.wipes = [list(w) for w in fixture.get("wipes", [])]
        self.bars = [list(b) for b in fixture.get("bars", [])]
        self.bars_due: list[tuple[float, int]] = []
        self.ranges = [list(r) for r in fixture.get("ranges", [])]
        self.scenes = [list(s) for s in fixture.get("scenes", [])]
        self.t = 0.0
        self.stage.clock = SETUP_CLOCK
        self.stage.call("onSetup")
        self.stage.clock = 0.0
        self.stage.call("onCommence")
        self.world.follow_calls()

    def event_objects(self) -> list[int]:
        """The script's event objects: its `EOBJ_*` globals."""
        return sorted({int(value) for name, value in self.stage.g.items()
                       if isinstance(name, str) and name.startswith("EOBJ") and isinstance(value, (int, float))})

    def step(self, t: float) -> None:
        stage, world = self.stage, self.world
        retail_t = t - world.shift
        for wipe in self.wipes:
            # The script's own reset comes as everyone is sent back, 3.1 s after the wipe (`wipe.rs`.)
            if wipe[0] is not None and retail_t >= wipe[0] + 3.1:
                wipe[0] = None
                stage.clock = t
                stage.call("onPartyWipe")
                world.follow_calls()
            if wipe[0] is None and wipe[1] is not None and retail_t >= wipe[1]:
                wipe[1] = None
                stage.clock = t
                stage.call("onDutyRecommence")
                world.follow_calls()
        for bar in [b for b in self.bars if b[0] <= retail_t]:
            self.bars.remove(bar)
            stage.clock = t
            for eobj in self.event_objects():
                functional = stage.g["isGimmickFunctional"]
                if functional is not None and not functional(eobj):
                    continue
                before = len(stage.calls)
                stage.call("onGimmickAccessor", 1, eobj, None)
                if any(name == "event_action" and args and args[0] == bar[1] for _, name, args in stage.calls[before:]):
                    self.bars_due.append((t + bar[2], eobj))
                    break
            world.follow_calls()
        for entered in [r for r in self.ranges if r[0] <= retail_t]:
            self.ranges.remove(entered)
            stage.clock = t
            stage.call("onGimmickRect", entered[1])
            world.follow_calls()
        # The director's own scenes' ends, as retail's player finished them (`onSceneFinished`.)
        for ended in [s for s in self.scenes if s[0] <= retail_t]:
            self.scenes.remove(ended)
            stage.clock = t
            stage.call("onSceneFinished", ended[1])
            world.follow_calls()
        for due in [d for d in self.bars_due if d[0] <= t]:
            self.bars_due.remove(due)
            stage.clock = t
            stage.call("onEventActionCast", 1, due[1])
            world.follow_calls()
        world.tick(t)
        self.t = t

    def run(self, start: float, until: float) -> None:
        t = start
        while t < until:
            self.step(t)
            # The director's timer between updates (`onTimer`, every TIMER; the server's `director_timer_tick`.)
            for part in range(1, round(TICK / TIMER)):
                self.stage.clock = round(t + part * TIMER, 2)
                if self.stage.call("onTimer", self.stage.clock):
                    self.world.follow_calls()
            t = round(t + TICK, 2)


def script_of(fixture: dict) -> Path:
    """A fixture's script: a file of `resources/scripts/content/` (or a path, for a test's own.)"""
    return CONTENT_SCRIPTS / fixture["script"]


def script_events(calls: list[tuple]) -> list[list]:
    events = []
    for t, name, args in calls:
        if t <= SETUP_CLOCK / 2:
            # Nothing of a duty's setup is an event, but what it brings out is known to be there from the start.
            if name in SPAWNS and args and isinstance(args[0], (int, float)):
                events.append([t, "appear", int(args[0])])
            continue
        if name == "set_bgm" and args:
            events.append([t, "bgm", int(args[0])])
        elif name == "objective" and args:
            events.append([t, "objective", int(args[0])])
        elif name == "set_sequence" and args and args[0] not in DONE_SEQUENCES:
            events.append([t, "sequence", int(args[0])])
        elif name == "complete_duty":
            events.append([t, "complete"])
        elif name == "battle_talk" and len(args) > 2:
            events.append([t, "talk", int(args[2])])
        elif name == "play_action_timeline" and len(args) > 1:
            events.append([t, "timeline", [int(args[0]), int(args[1])]])
        elif name in SPAWNS and args and isinstance(args[0], (int, float)):
            events.append([t, "appear", int(args[0])])
    return events


_DROPIN_KINDS = None


def _dropin_kinds() -> tuple[set[int], set[int]]:
    """The drop-ins' battle NPCs by layout ID: those out from the start (not `nonpop`), and the helpers (BNpcBase
    9020) with the event NPCs: a retail run lists battle NPCs only, so neither has a spawn there to match (the
    Praetorium's armour below, 1043118, which the script brings out in cutscene 392.)"""
    global _DROPIN_KINDS
    if _DROPIN_KINDS is None:
        pops, helpers = set(), set()
        for path in sorted((repo.ROOT / "resources" / "dropins").glob("*.json")):
            for layer in json.loads(path.read_text()).get("layers", []):
                for obj in layer.get("objects", []):
                    data = obj.get("data", {})
                    if data.get("base_id") == HELPER_BASE or data.get("type") == "event_npc":
                        helpers.add(obj.get("layout_id"))
                    elif not data.get("nonpop"):
                        pops.add(obj.get("layout_id"))
        _DROPIN_KINDS = (pops, helpers)
    return _DROPIN_KINDS


def compare(fixture: dict, calls: list[tuple], result: SimResult) -> list[str]:
    """Retail's events against the script's: the same kind and value, in order, each within the tolerance."""
    tolerance = fixture.get("tolerance", DEFAULT_TOLERANCE)
    kinds = {event[1] for event in fixture["events"]}
    mine = [event for event in script_events(calls) if event[1] not in FIGHT_KINDS or event[1] in kinds]
    # An NPC "appearing" is only the fight's doing when the script brings it out. One the drop-in has out from the
    # start (not `nonpop`) appears on retail as the party comes near enough to be sent it (the Stone Vigil's 37 of
    # trash and its first two bosses, in every one of seven runs): not an event. And a helper (BNpcBase 9020) the
    # script brings out has no layout ID on retail, so a run doesn't list it (the fork's stand under made-up ones.)
    pops, helpers = _dropin_kinds()
    scripted = {event[2] for event in mine if event[1] == "appear"}
    mine = [event for event in mine if not (event[1] == "appear" and event[2] in helpers
                                            and str(event[2]) not in fixture.get("npcs", {}))]
    # And one the script has out from the duty's setup is there from the start as well: retail's shows when the party
    # nears it (the Stone Vigil's whirlwind helpers, sent with their boss.)
    at_setup = {event[2] for event in mine if event[1] == "appear" and event[0] < 0}
    mine = [event for event in mine if not (event[1] == "appear" and event[2] in at_setup)]
    used = [False] * len(mine)
    problems = []
    # (Not whom either brings out within a second of the end of retail's, nor their timelines: it wasn't given the time.
    # The Navel (Hard)'s Titan fell 0.18 s after his boulders were called, the first of them due 0.06 s later.)
    ended = max((event[0] for event in fixture["events"] if event[1] == "complete"), default=None)
    for event in fixture["events"]:
        t, kind = event[0], event[1]
        value = event[2] if len(event) > 2 else None
        if kind == "appear" and (value in at_setup or (value in pops and value not in scripted)):
            continue
        label = f"{kind} {value}" if value is not None else kind
        found = next((i for i, other in enumerate(mine) if not used[i] and other[1] == kind
                      and (other[2] if len(other) > 2 else None) == value), None)
        if found is None and kind in ("appear", "timeline") and ended is not None and ended - t <= 1.0:
            continue
        if found is None:
            problems.append(f"{label} at {t:.1f} s on retail: the script never did it")
            continue
        used[found] = True
        result.matched.append((kind, value, t, mine[found][0]))
        if abs(mine[found][0] - t) > fixture.get("tolerances", {}).get(label, tolerance):
            problems.append(f"{label}: {mine[found][0]:.1f} s, retail {t:.1f} s")
    for i, other in enumerate(mine):
        if not used[i] and ended is not None and abs(other[0] - ended) <= 1.0 and other[1] == "appear":
            continue
        if not used[i]:
            label = f"{other[1]} {other[2]}" if len(other) > 2 else other[1]
            problems.append(f"{label} at {other[0]:.1f} s: retail didn't")
    return problems


# How much later than it was told a helper's cast may begin, in seconds.
CAST_LATE = 0.3
CAST_AFTER_BAR = 0.28  # an action lands this long after its cast bar's time (2.7 shown, 2.98 to the hit)
_ACTION_TIMES: dict[int, tuple[float, float]] = {}


def action_times() -> dict[int, tuple[float, float]]:
    """Each NPC action's cast bar and animation lock on retail (`data/npc_facts`, every territory's), in seconds."""
    if not _ACTION_TIMES:
        from .npc_audit import FACTS_DIR

        for path in sorted(FACTS_DIR.glob("*.json")):
            for base in json.loads(path.read_text())["bases"].values():
                for action, entry in base["actions"].items():
                    cast, lock = _ACTION_TIMES.get(int(action), (0.0, 0.0))
                    _ACTION_TIMES[int(action)] = (max([cast, *entry["casts"][:1]]), max([lock, *entry["locks"][:1]]))
    return _ACTION_TIMES


def helper_layouts() -> set[int]:
    """The drop-ins' battle NPCs that aren't enemies to be hit: a director's helpers."""
    layouts = set()
    for path in (repo.ROOT / "resources" / "dropins").glob("*.json"):
        for layer in json.loads(path.read_text()).get("layers", []):
            for obj in layer.get("objects", []):
                data = obj.get("data", {})
                if data.get("type") == "battle_npc" and not data.get("hostile"):
                    layouts.add(obj.get("layout_id"))
    return layouts


def late_casts(calls: list[tuple], layouts: dict[int, int], helpers: set[int] | None = None) -> list[str]:
    """Casts a helper (`layouts`: whose layout each spawned actor is) is told to begin before its last action's lock is
    over: the server has it wait that out (`npc_use_action`), so they come late. Three of the Bowl of Embers (Hard)'s eight plumes came 0.9 s after the other
    five in Bob's run of 2026-12-31, from the helpers of the Eruptions before; retail's took others."""
    times, ready, late = action_times(), {}, []
    helpers = helper_layouts() if helpers is None else helpers
    for t, name, args in sorted(calls, key=lambda call: call[0]):
        if name != "actor_use_action" or len(args) < 2 or layouts.get(args[0]) not in helpers:
            continue
        cast, lock = times.get(args[1], (0.0, 0.1))
        free = ready.get(args[0], t)
        if cast and free - t > CAST_LATE:
            late.append(f"cast {args[1]} at {t:.1f} s: its helper is still at its last action for {free - t:.1f} s")
        begins = max(t, free) if cast else t
        ready[args[0]] = begins + (cast + CAST_AFTER_BAR if cast else 0.0) + lock
    return late


def simulate(fixture: dict, name: str = "") -> SimResult:
    script = script_of(fixture)
    result = SimResult(name or f"duty {fixture['duty']}", script)
    try:
        import lupa.lua54  # noqa: F401
    except ImportError:
        result.error = "duty-sim needs lupa: pip install lupa"
        return result
    if not script.exists():
        result.error = f"no script {script}"
        return result
    end = max([e[0] for e in fixture["events"]] or [0]) + AFTER_LAST_EVENT
    driver = None
    try:
        driver = Driver(fixture, script, scripted_layouts(fixture, script, end))
        result.calls = driver.stage.calls
        driver.run(0.0, end + TICK)
    except Exception as error:  # Lua errors
        at = f" at {driver.stage.clock:.1f} s" if driver else ""
        result.error = f"script error{at}: {str(error).strip().splitlines()[0]}"
        return result
    result.problems = driver.world.problems + compare(fixture, driver.stage.calls, result) \
        + late_casts(driver.stage.calls, driver.stage.actor_layouts)
    result.ok = not result.problems
    return result


def scripted_layouts(fixture: dict, script: Path, end: float) -> set[int]:
    """The layouts the script brings out itself (`spawn_bnpc`, `spawn_boss`): found by a first run in which every NPC
    is there when retail had it. In the real run those are there only once the script has brought them out."""
    driver = Driver(fixture, script)
    driver.run(0.0, end + TICK)
    return {layout for layout in driver.world.spawned
            if any(life["spawn"] is not None for life in driver.world.lives.get(layout, []))}


# --- a wipe in every boss fight -------------------------------------------------------------------------------------

def _fights(fixture: dict) -> list[tuple[int, float, float]]:
    """The boss fights of a run without a wipe in them: (layout, pulled, fell), the bosses being the NPCs whose fall
    retail's music or an objective followed."""
    marks = [e[0] for e in fixture["events"] if e[1] in ("objective", "complete") or e[1] == "bgm"]
    fights = []
    for layout, lives in fixture["npcs"].items():
        for life in lives:
            if life["pulled"] is None or life["death"] is None or life["death"] - life["pulled"] < 20:
                continue
            if not any(abs(mark - life["death"]) <= 3.0 for mark in marks):
                continue
            if any(w[0] is not None and life["pulled"] <= w[0] <= life["death"] for w in fixture.get("wipes", [])):
                continue
            fights.append((int(layout), life["pulled"], life["death"]))
    return sorted(fights, key=lambda f: f[1])


# What a script rightly tells the director once a duty, wipe or no wipe: the lines said and the shortcut opened on
# first coming to a room, and the fight's music, which a wipe leaves playing (content/lib/Dungeon.lua's `music`.)
ONCE = {"set_bgm", "party_npc_yell", "yell", "log_message", "update_shortcut", "update_shortcut_spot", "battle_talk"}


def _calls_by_name(calls: list[tuple]) -> dict[str, int]:
    counts: dict[str, int] = {}
    for _, name, _ in calls:
        counts[name] = counts.get(name, 0) + 1
    return counts


def rehearse_wipes(fixture: dict, name: str = "") -> SimResult:
    """In each boss fight retail got through in one go: the fight to its middle, a wipe, and the same stretch again.
    Every kind of thing the script told the director the first time it must tell it again the second (a flag
    `onPartyWipe` forgets to reset shows as a kind of call that never comes again: the boss that stops casting after
    a wipe.) Kinds, not each call: a script that picks at random, or keeps its helpers out across attempts, differs
    in the particulars. A fixture's `once` lists the kinds a script rightly does once a duty (`{"<layout>":
    ["spawn_bnpc"]}`)."""
    script = script_of(fixture)
    result = SimResult(name or f"duty {fixture['duty']}", script)
    try:
        import lupa.lua54  # noqa: F401
    except ImportError:
        result.error = "duty-sim needs lupa: pip install lupa"
        return result
    try:
        scripted = scripted_layouts(fixture, script, max([e[0] for e in fixture["events"]] or [0]))
    except Exception as error:  # Lua errors
        result.error = f"script error: {str(error).strip().splitlines()[0]}"
        return result
    # A duty a wipe sends back to its very beginning (`wipe_restarts`: Thornmarch (Hard), whose king comes only once
    # the seven have fallen again) has no stretch of a boss's fight to play again from its pull: its script's own test
    # rehearses the wipe (`ThornmarchHardTest`).
    fights = [] if fixture.get("wipe_restarts") else _fights(fixture)
    for layout, pulled, fell in fights:
        # Its music started again with a track it had at its pull: pulled more than once on retail, its first go isn't a
        # whole fight. A fight that changes its music as it goes doesn't (the Jade Stoa's 522, 1 and 523, one pull.)
        before = {e[2] for e in fixture["events"] if e[1] == "bgm" and e[2] and e[0] <= pulled + 1.0}
        if len(fixture["npcs"][str(layout)]) > 1 or any(
                e[1] == "bgm" and e[2] and pulled + 1.0 < e[0] < fell and e[2] in before for e in fixture["events"]):
            continue
        middle = round((pulled + (fell - pulled) / 2) * 2) / 2
        lead = max(0.0, round((pulled - 5.0) * 2) / 2)
        # Not from before the boss was there: what a script does once as its room is entered (the boss, its helpers,
        # its scene) isn't the fight's, and a party that pulls within seconds of it has it inside those five (Duty
        # Support pulled Isgebind 2.0 to 2.4 s after it appeared, six runs of seven: Bob's capture 216f28eb.)
        spawned = fixture["npcs"][str(layout)][0].get("spawn")
        if spawned is not None and spawned + 1.0 > lead:
            lead = min(math.ceil((spawned + 1.0) * 2) / 2, math.floor(pulled * 2) / 2)
        driver = None
        try:
            driver = Driver(fixture, script, scripted)
            stage, world = driver.stage, driver.world
            driver.run(0.0, lead)
            before = len(stage.calls)
            driver.run(lead, middle)
            first = _calls_by_name(stage.calls[before:])
            # The wipe: the script's reset as everyone goes back, the recommencement 7.2 s later (`wipe.rs`), and
            # the same stretch of retail's run again from 15 s after the wipe.
            # (A script without `onPartyWipe` keeps nothing of a fight, or this shows what it kept.)
            again = middle + 15.0
            there = world.present(middle)
            if layout in there:
                world.home_boss = (layout, there[layout][0])
            world.shift = again - lead
            if layout in world.life:
                world.rehearsing = (layout, world.life[layout])
                world.offset[layout] = world.shift
            world.home_until = again
            stage.clock = middle + 3.0
            stage.call("onPartyWipe")
            world.follow_calls()
            stage.clock = middle + 10.0
            # (What the script does again counts from its recommencement: on the director's clock a step it times
            # from there can land in the updates before the stretch is played again, the second arena's barrier of
            # the Porta Decumana 5.9 s after its boss is brought back.)
            recommenced = len(stage.calls)
            stage.call("onDutyRecommence")
            world.follow_calls()
            # The updates up to the second go, everyone home (`home_until`): a boss is seen whole and after nobody.
            # Only the script's own updates: retail's casts and deaths of then were had already.
            t = middle + 10.5
            while t < again:
                stage.clock = t
                world.tick_home(t)
                t = round(t + TICK, 2)
            world.casts_heard = {cast for cast in world.casts_heard if cast[0] < lead}
            # (Those who fell in the stretch the script brings out fall in it again: until 2026-12-30 the Navel (Hard)'s
            # gaol, broken in the first go, never broke in the second.)
            fell_then = {(layout_, id(life)) for layout_ in world.scripted for life in world.lives.get(layout_, [])
                         if life["death"] is not None and lead <= life["death"] < middle}
            world.dead -= fell_then
            driver.bars = [list(bar) for bar in fixture.get("bars", []) if lead <= bar[0] < middle]
            driver.run(again, again + (middle - lead))
            second = _calls_by_name(stage.calls[recommenced:])
        except Exception as error:  # Lua errors
            at = f" at {driver.stage.clock:.1f} s" if driver else ""
            result.problems.append(f"boss {layout}: script error{at}: {str(error).strip().splitlines()[0]}")
            continue
        result.matched.append(("fight", layout, sum(first.values()), sum(second.values())))
        once = ONCE | set(fixture.get("once", {}).get(str(layout), []))
        for kind, count in sorted(first.items()):
            if kind in once or second.get(kind, 0) > 0:
                continue
            result.problems.append(f"boss {layout}: {kind} ({count} times to the middle of the fight) never comes "
                                   f"again after a wipe")
    result.ok = not result.problems and result.error is None
    return result


# --- all of them ----------------------------------------------------------------------------------------------------

def all_fixtures() -> list[Path]:
    return sorted(DUTIES.glob("*.json"), key=lambda p: (int(p.stem.split("-")[0]) if p.stem.split("-")[0].isdigit()
                                                         else 0, p.stem))


KNOWN = DUTIES / "known.json"


def run_all(duties: list[int] | None = None, folder: Path | None = None) -> list[tuple[SimResult, SimResult]]:
    """Each fixture's run against retail, and its wipes rehearsed."""
    results = []
    for path in (sorted(folder.glob("*.json")) if folder else all_fixtures()):
        if path.name == KNOWN.name:
            continue
        fixture = json.loads(path.read_text(encoding="utf-8"))
        if duties and fixture["duty"] not in duties:
            continue
        results.append((simulate(fixture, path.stem), rehearse_wipes(fixture, path.stem)))
    return results


def problems_of(run: SimResult, wipes: SimResult) -> list[str]:
    return ([run.error] if run.error else []) + run.problems + ([wipes.error] if wipes.error and not run.error else []) \
        + wipes.problems


def against_known(results: list[tuple[SimResult, SimResult]], known: dict[str, list[str]]) -> tuple[list[str], int]:
    """What changed against the problems already written down (`duties/known.json`, by fixture): the new ones, and
    the ones written down that no longer happen (to be taken off the list, so it stays what's true.) With how many
    known ones stand."""
    changes, standing = [], 0
    for run, wipes in results:
        found, listed = problems_of(run, wipes), known.get(run.name, [])
        standing += sum(1 for problem in found if problem in listed)
        changes += [f"{run.name}: new: {problem}" for problem in found if problem not in listed]
        changes += [f"{run.name}: no longer happens (take it off duties/known.json): {problem}"
                    for problem in listed if problem not in found]
    return changes, standing


def load_known() -> dict[str, list[str]]:
    return json.loads(KNOWN.read_text(encoding="utf-8")) if KNOWN.exists() else {}


def save_known(results: list[tuple[SimResult, SimResult]]) -> int:
    known = {run.name: problems_of(run, wipes) for run, wipes in results if problems_of(run, wipes)}
    KNOWN.write_text(json.dumps(known, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    return sum(len(problems) for problems in known.values())


def format_results(results: list[tuple[SimResult, SimResult]], verbose: bool = False,
                   known: dict[str, list[str]] | None = None) -> str:
    known = known or {}
    lines = []
    clean = 0
    for run, wipes in results:
        found, listed = problems_of(run, wipes), known.get(run.name, [])
        clean += not found
        script = run.script.name if run.script else "?"
        if run.error:
            lines.append(f"{'known' if run.error in listed else 'FAIL '} {run.name} ({script}): {run.error}")
            continue
        status = "ok   " if not found else ("known" if all(problem in listed for problem in found) else "FAIL ")
        lines.append(f"{status} {run.name} ({script}): {len(run.matched)} events matched retail, "
                     f"{len(wipes.matched)} boss fights rehearsed with a wipe"
                     + ("" if not found else f", {len(found)} problems"))
        for problem in found:
            lines.append(f"       {'(known) ' if problem in listed else ''}{problem}")
        if verbose:
            for kind, value, retail, mine in run.matched:
                label = f"{kind} {value}" if value is not None else kind
                lines.append(f"       {label:20} retail {retail:7.1f} s   script {mine:7.1f} s   ({mine - retail:+.1f})")
            for _, layout, first, second in wipes.matched:
                lines.append(f"       boss {layout}: {first} director calls to the middle of the fight, {second} again "
                             f"after a wipe")
    changes, standing = against_known(results, known)
    lines.append(f"{clean} of {len(results)} duty runs match retail and reset at a wipe; {standing} known problems"
                 + (f"; {len(changes)} changes" if changes else ""))
    return "\n".join(lines)
