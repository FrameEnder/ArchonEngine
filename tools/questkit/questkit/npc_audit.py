"""What each NPC of a duty did on retail, packet by packet, and where Kawari's differ (docs/src/fork/duty-procedure.md).

`questkit duty-sim` checks a duty's director script; nothing checked what the server's NPCs do with it until Bob's
run of The Whorleater (Hard) on 2026-12-10, where Leviathan walked onto the barge, swung every 3 s and two tank bots
took him from each other, though the three retail runs at hand showed none of that. This reads every NPC's packets in
a territory's visits, from retail's Chronofoil captures and from Kawari's own server captures (the harness's
`zone-*.jsonl`, `capture.py`), into facts by BNpcBase (numbers only, `data/npc_facts/<territory>.json`):

* `lives`: how many, and of them how many sent an ActorMove (`moved`) or struck facing more than one way between two
  of the director's ActorSetPos (`turned`);
* `actions`, by action ID: how many, the packets they came in (ActionEffect1, AoeEffect8...), their animation locks,
  whom they were aimed at (`self`, `other`, `ground`), the cast bar shown (ActorCast's time), and `early`: how many
  times the NPC sent an ActorMove inside the action's lock;
* `auto`: its auto-attack (the timeline's, or the action it struck others with most, uncast): seconds between two
  (`every`), from taking the party on (ActorControl 4 `[1]`) to the first (`first`), and from each other action of
  its own to the auto-attack straight after (`after`);
* `controls`, by ActorControl category: how many a life, the parameters seen, and the seconds from its spawn to the
  first (`from_spawn`: an Appear's 0.85 s);
* `set_target`: ActorControl 50 a minute of its fight.

`audit_timelines` holds the repository's timelines up to retail's facts (what `fixed`, `animation_locks` and
`auto_attack` must say), `audit_run` a Kawari server capture up to them (everything above, with retail's own spread
as the allowance); `npc_audit_known.json` lists what's still wrong on purpose, as duty-sim's `known.json` does.
"""

from __future__ import annotations

import gzip
import json
import re
import statistics
import struct
from collections import Counter, defaultdict
from pathlib import Path

from . import repo
from .chronofoil import EFFECTS, Names, Segment, _current_opcodes, open_capture, summarize

FACTS_DIR = Path(__file__).parent / "data" / "npc_facts"
KNOWN_FILE = repo.ROOT / "tools" / "questkit" / "npc_audit_known.json"
CAST_AIMS = repo.ROOT / "resources" / "data" / "cast_aims.json"
TIMELINES = repo.ROOT / "resources" / "timelines"
SPAWN_NPC_BASE = 16 + 48  # SpawnNpc: 16 bytes, then CommonSpawn's base_id 48 bytes in (spawn_npc.rs)
SPAWN_NPC_OWNER = 16 + 68  # its owner_id: a player's pet or chocobo, not the duty's (none: 0xE0000000)
NO_ONE = 0xE0000000
GROUND = 0xE0000000
ENGAGE, SET_TARGET = 4, 50
# Categories that only say a status ticked or changed: too many and too varied to be a fact of the NPC.
NOISY_CONTROLS = {21, 1541, 22, 23, 24, 25}
# A lock or a cast told apart from another by more than this is another.
LOCK_SLACK = 0.05
CAST_SLACK = 0.15
# An auto-attack's timing told apart by more than this from retail's (median) is wrong.
AUTO_SLACK = 0.15
FIRST_SLACK = 0.5
# Kawari's defaults where a timeline says nothing (npc_behavior.rs, action.rs.)
DEFAULT_AUTO_EVERY = 3.0
DEFAULT_RUN = 6.0
# ActorMove's speed byte (tenths of a yalm a second), a walk's, and how many runs settle a base's speed.
MOVE_SPEED = 4
WALK_BYTE = 20
# A duty's director (HandlerType InstanceContent) and the scene it plays its cutscenes with.
INSTANCE_CONTENT = 0x8003
CUTSCENE_SCENE = 3
RUNS_SEEN = 8
DEFAULT_AUTO = 870  # resources/timelines/Default.json's auto-attack
# `--run`: how many uses retail's count of those an action landed on needs to be gone by; and a run's swings are short
# when retail's would have been `SWINGS_DUE` or more by then and the run's are under a third of that.
LANDED_USES = 3
SWINGS_DUE = 3
SWINGS_SHORT = 3
# An ActorMove this soon after an action was on its way as the NPC struck; one later, inside the lock, is the NPC
# moving through the lock (an action's `early`).
MOVE_ON_ITS_WAY = 0.3
STANDS_THROUGH_LOCK = 1.0  # action.rs: the least lock an NPC stands through
# A lock this long isn't an animation's but a scene's (quest battle 5061's boss's 29780, 42.6 s as he goes away):
# never written by `--write`, since the server keeps an NPC where it stands through a lock.
LONGEST_WRITTEN_LOCK = 20.0
DEFAULT_AUTO_LOCK = 0.1  # an auto-attack's, or a cast's (ANIMATION_LOCK_AFTER_CAST)
DEFAULT_LOCK = 0.6  # anything else's (ANIMATION_LOCK_TIME)
PLAYER_AUTOS = (7, 8)  # AUTO_ATTACK_ACTIONS


def default_lock(action: int, auto: int | None, cast: bool) -> float:
    """The lock the server gives an NPC's action its timeline doesn't name (action.rs, `animation_lock`.)"""
    return DEFAULT_AUTO_LOCK if action == auto or action in PLAYER_AUTOS or cast else DEFAULT_LOCK


# --- captures ---

class KawariCapture:
    """A Kawari server capture (`capture.py`'s JSON lines, or a list of the harness's records) read as a Chronofoil
    capture, so the same readers see both."""

    def __init__(self, path: str | Path):
        self.path = Path(path)
        self.id = self.path.stem
        self.game_version = _current_opcodes()[0]
        self.writer, self.start, self.end, self.censored, self.finished = "kawari", None, None, False, True

    def _records(self):
        opener = gzip.open if self.path.suffix == ".gz" else open
        with opener(self.path, "rt", encoding="utf-8", errors="replace") as handle:
            text = handle.read()
        if text.lstrip().startswith("["):
            yield from json.loads(text)
            return
        for line in text.splitlines():
            line = line.strip()
            if line:
                try:
                    yield json.loads(line)
                except json.JSONDecodeError:
                    continue

    def segments(self, protocols=("zone", "chat")):
        for record in self._records():
            hexed = record.get("hex") or ""
            if record.get("dir") not in ("in", "out") or not hexed or "…" in hexed:
                continue
            raw = bytes.fromhex(hexed)
            if len(raw) < 16:
                continue
            opcode, = struct.unpack_from("<H", raw, 2)
            yield Segment(record.get("t", 0) / 1000, "zone", record["dir"], record.get("src") or 0,
                          record.get("dst") or 0, opcode, raw)


def open_any(path: str | Path):
    """A Chronofoil capture (.cfcap or its folder) or a Kawari server capture (.jsonl, .json, .gz)."""
    path = Path(path)
    if path.suffix in (".jsonl", ".json", ".gz"):
        return KawariCapture(path)
    return open_capture(path)


def _rotation(raw: int) -> float:
    return round(raw / 65535 * 6.283185 - 3.141593, 2)


# --- facts ---

def _new_base() -> dict:
    return {"lives": 0, "moved": 0, "turned": 0, "actions": {}, "controls": {}, "auto": None,
            "set_target": [], "speeds": {}, "_lives": []}


def read_visits(capture, tables: dict, territory: int, autos: dict[int, int] | None = None) -> dict[int, dict]:
    """Facts by BNpcBase from every visit of `territory` in one capture (raw lists; `merge` makes them a file's.)
    `autos`: each base's auto-attack where its timeline says (else the action it struck others with most.)"""
    names = Names(tables, capture.game_version)
    visits = [v for v in summarize(capture, tables).visits if v.territory == territory]
    bases: dict[int, dict] = defaultdict(_new_base)
    for visit in visits:
        _read_visit(capture, names, visit, bases)
    if autos is None:
        autos = autos_of(bases)
    for base, facts in bases.items():
        _finish(facts, autos.get(base))
    return dict(bases)


def read_scenes(capture, tables: dict, territory: int) -> list[list[int]]:
    """The cutscenes a duty's director played after its opening in one capture (scene 3's parameters: the Cutscene row
    first), each once."""
    names = Names(tables, capture.game_version)
    scenes = []
    visits = [v for v in summarize(capture, tables).visits if v.territory == territory]
    for position, segment in enumerate(capture.segments(protocols=("zone",))):
        if segment.dir != "out" or not any(v.first <= position <= v.last for v in visits) \
                or not (names.name(segment) or "").startswith("EventScene") or len(segment.data) < 44:
            continue
        handler, scene, _flags, _unk, count = struct.unpack_from("<5I", segment.data, 8)
        if handler >> 16 == INSTANCE_CONTENT and scene == CUTSCENE_SCENE:
            shown = list(struct.unpack_from(f"<{min(count, 5)}I", segment.data, 28))
            if shown not in scenes:
                scenes.append(shown)
    return scenes


def audit_scenes(scenes: list[list[int]], script_text: str) -> list[str]:
    """Cutscenes retail played that the duty's script never names (The Akh Afah Amphitheatre (Hard)'s closing one was
    written down as 520 for retail's 642: Bob's mark of 2026-12-25, "this cutscene is not the right one".)"""
    return [f"cutscene {shown[0]}: retail played it {shown}, the script never does"
            for shown in scenes if not re.search(rf"\b{shown[0]}\b", script_text)]


def _read_visit(capture, names: Names, visit, bases: dict) -> None:
    base_of: dict[int, int] = {}
    life: dict[int, dict] = {}
    for position, segment in enumerate(capture.segments(protocols=("zone",))):
        if position < visit.first or position > visit.last or segment.dir != "out":
            continue
        name, data, src = names.name(segment), segment.data, segment.src
        if name == "SpawnNpc" and len(data) >= SPAWN_NPC_OWNER + 4:
            if struct.unpack_from("<I", data, SPAWN_NPC_OWNER)[0] not in (NO_ONE, 0):
                continue  # someone's pet or chocobo
            base_of[src] = struct.unpack_from("<I", data, SPAWN_NPC_BASE)[0]
            life[src] = {"base": base_of[src], "spawn": segment.t, "moves": 0, "facings": set(), "turned": False,
                         "events": [], "controls": [], "engage": None, "targets": 0, "last": segment.t,
                         "early": [], "locked": None, "landed": []}
            bases[base_of[src]]["_lives"].append(life[src])
            continue
        me = life.get(src)
        if me is None:
            continue
        me["last"] = segment.t
        if name == "ActorMove":
            me["moves"] += 1
            if len(data) > MOVE_SPEED:
                speeds = bases[me["base"]]["speeds"]
                speeds[str(data[MOVE_SPEED])] = speeds.get(str(data[MOVE_SPEED]), 0) + 1
            # A move inside the lock of the action it last used (not one already on its way as it struck.)
            if me["locked"] is not None:
                action, at, lock = me["locked"]
                if MOVE_ON_ITS_WAY < segment.t - at < lock - LOCK_SLACK:
                    me["early"].append(action)
                me["locked"] = None
        elif name == "ActorSetPos" and len(data) >= 2:
            # The director put it: a facing of its own from here.
            if len(me["facings"]) > 1:
                me["turned"] = True
            me["facings"] = set()
        elif name in ("ActorControl", "ActorControlSelf", "ActorControlTarget") and len(data) >= 20:
            category, = struct.unpack_from("<H", data, 0)
            params = list(struct.unpack_from("<IIII", data, 4))
            if category in NOISY_CONTROLS:
                continue
            me["controls"].append((segment.t, category, params[:2]))
            if category == ENGAGE and params[0] == 1 and me["engage"] is None:
                me["engage"] = segment.t
            if category == SET_TARGET:
                me["targets"] += 1
        elif name == "ActorCast" and len(data) >= 12:
            action, = struct.unpack_from("<I", data, 4)
            cast, = struct.unpack_from("<f", data, 8)
            me["events"].append((segment.t, "cast", action, round(cast, 2), None, None))
        elif name in EFFECTS and len(data) >= 28:
            target, = struct.unpack_from("<I", data, 0)
            action, = struct.unpack_from("<I", data, 8)
            lock, = struct.unpack_from("<f", data, 16)
            facing = _rotation(struct.unpack_from("<H", data, 26)[0])
            aim = "self" if target == src else "ground" if target == GROUND else "other"
            me["events"].append((segment.t, name, action, round(lock, 2), aim, facing))
            me["locked"] = (action, segment.t, lock)
            # How many it landed on (the packet's count of targets; none when all it names is its user.)
            landed = data[33] if len(data) > 33 else 0
            me["landed"].append((action, 0 if landed == 1 and aim == "self" and name == "ActionEffect1" else landed))
            me["facings"].add(facing)
    for me in life.values():
        if len(me["facings"]) > 1:
            me["turned"] = True


def _finish(facts: dict, auto: int | None) -> None:
    lives = facts.pop("_lives")
    facts["lives"] += len(lives)
    actions = facts["actions"]
    for me in lives:
        facts["moved"] += me["moves"] > 0
        facts["turned"] += me["turned"]
        for _, kind, action, value, aim, _ in me["events"]:
            entry = actions.setdefault(str(action), {"count": 0, "packets": [], "locks": [], "aims": [], "casts": []})
            if kind == "cast":
                entry["casts"].append(value)
                continue
            entry["count"] += 1
            entry["packets"].append(kind)
            entry["locks"].append(value)
            entry["aims"].append(aim)
        for action in me["early"]:
            actions[str(action)]["early"] = actions[str(action)].get("early", 0) + 1
        for action, landed in me["landed"]:
            actions[str(action)].setdefault("landed", []).append(landed)
        seen = Counter(category for _, category, _ in me["controls"])
        for category, count in seen.items():
            entry = facts["controls"].setdefault(str(category), {"per_life": [], "params": [], "from_spawn": []})
            entry["per_life"].append(count)
            first = next(t for t, c, _ in me["controls"] if c == category)
            entry["from_spawn"].append(round(first - me["spawn"], 2))
            for _, c, params in me["controls"]:
                if c == category and params not in entry["params"] and len(entry["params"]) < 12:
                    entry["params"].append(params)
        fought = (me["last"] - me["engage"]) if me["engage"] else 0
        if fought > 10:
            facts["set_target"].append(round(me["targets"] / (fought / 60), 1))
    if auto == 0:
        auto = None  # its timeline says it has none
    elif auto is None:
        others = Counter(a for me in lives for _, kind, a, _, aim, _ in me["events"]
                         if kind != "cast" and aim == "other"
                         and not any(e[1] == "cast" and e[2] == a for e in me["events"]))
        auto = others.most_common(1)[0][0] if others else None
    if auto is not None:
        facts["auto"] = _auto_facts(lives, auto, facts["auto"])


def _auto_facts(lives: list, auto: int, before: dict | None) -> dict:
    out = before or {"action": auto, "every": [], "first": [], "after": {}}
    for me in lives:
        effects = [(t, a) for t, kind, a, *_ in me["events"] if kind != "cast"]
        swings = [t for t, a in effects if a == auto]
        if me["engage"] is not None and swings and swings[0] >= me["engage"]:
            out["first"].append(round(swings[0] - me["engage"], 2))
        for (t, a), (t2, a2) in zip(effects, effects[1:]):
            if a2 != auto:
                continue
            gap = round(t2 - t, 2)
            if a == auto:
                out["every"].append(gap)
            else:
                out["after"].setdefault(str(a), []).append(gap)
    return out


def merge(into: dict, more: dict) -> dict:
    """Two captures' facts (by base, as `read_visits` gives) as one."""
    for base, facts in more.items():
        have = into.setdefault(str(base), {"lives": 0, "moved": 0, "turned": 0, "actions": {}, "controls": {},
                                           "auto": None, "set_target": []})
        for key in ("lives", "moved", "turned"):
            have[key] += facts[key]
        have["set_target"] += facts["set_target"]
        for speed, count in facts.get("speeds", {}).items():
            speeds = have.setdefault("speeds", {})
            speeds[speed] = speeds.get(speed, 0) + count
        for action, entry in facts["actions"].items():
            mine = have["actions"].setdefault(action, {"count": 0, "packets": [], "locks": [], "aims": [], "casts": []})
            mine["count"] += entry["count"]
            for key in ("packets", "locks", "aims", "casts"):
                mine[key] += entry[key]
            if entry.get("early"):
                mine["early"] = mine.get("early", 0) + entry["early"]
            if entry.get("landed"):
                mine["landed"] = mine.get("landed", []) + entry["landed"]
        for category, entry in facts["controls"].items():
            mine = have["controls"].setdefault(category, {"per_life": [], "params": [], "from_spawn": []})
            mine["per_life"] += entry["per_life"]
            mine["from_spawn"] += entry["from_spawn"]
            mine["params"] += [p for p in entry["params"] if p not in mine["params"]][:12]
        if facts["auto"]:
            if have["auto"] is None:
                have["auto"] = {"action": facts["auto"]["action"], "every": [], "first": [], "after": {}}
            have["auto"]["every"] += facts["auto"]["every"]
            have["auto"]["first"] += facts["auto"]["first"]
            for action, gaps in facts["auto"]["after"].items():
                have["auto"]["after"].setdefault(action, []).extend(gaps)
    return into


def facts_file(territory: int) -> Path:
    return FACTS_DIR / f"{territory}.json"


def save_facts(territory: int, facts: dict, sources: list[str], scenes: list[list[int]] | None = None) -> Path:
    FACTS_DIR.mkdir(parents=True, exist_ok=True)
    path = facts_file(territory)
    kept = {"territory": territory, "sources": sources, "bases": facts}
    if scenes:
        kept["scenes"] = sorted(scenes)
    path.write_text(json.dumps(kept, sort_keys=True, separators=(",", ":")) + "\n")
    return path


def load_facts(territory: int) -> dict | None:
    path = facts_file(territory)
    return json.loads(path.read_text()) if path.exists() else None


# --- the audits ---

def _median(values):
    return statistics.median(values) if values else None


def _mode(values):
    return Counter(values).most_common(1)[0][0] if values else None


def _steady(values, slack, share=0.9):
    """A value retail kept (all but one in ten, or `share`, within `slack` of the median), or None."""
    if len(values) < 3:
        return None
    middle = statistics.median(values)
    near = sum(abs(v - middle) <= slack for v in values)
    return round(middle, 2) if near >= share * len(values) else None


def run_speed(speeds: dict | None) -> float | None:
    """How fast an NPC runs (yalms a second), by its ActorMoves' speed bytes (tenths; 20 is a walk): nine in ten of
    them, `RUNS_SEEN` at least, or None."""
    runs = {int(byte): count for byte, count in (speeds or {}).items() if int(byte) not in (0, WALK_BYTE)}
    if sum(runs.values()) < RUNS_SEEN:
        return None
    byte, count = max(runs.items(), key=lambda kv: kv[1])
    return byte / 10 if count >= 0.9 * sum(runs.values()) else None


def moved_through(entry: dict) -> bool:
    """Whether retail's NPC mostly moved inside this action's lock, where Kawari's stands through it: an action it
    cast on itself (`action.rs`, `stand_through_lock`). Not one at no one: a leap's own ActorMove is inside its lock
    every time (Porta Decumana's rows' 29018, 600 of 600), and the director puts Kawari's. On 2026-12-11 no action
    in any capture did: the most was one use in three (quest battle 63's boss's 1286.)"""
    lock = _steady(entry["locks"], LOCK_SLACK)
    early = entry.get("early", 0)
    return set(entry["aims"]) == {"self"} and bool(entry["casts"]) and lock is not None \
        and lock >= STANDS_THROUGH_LOCK and early >= 2 and early * 2 >= entry["count"]


def clocks_gap(gap: float, lock: float | None, every: float) -> bool:
    """Whether a wait from an action to the next swing is the clock's: no longer than the action's lock and one
    swing's wait. A longer one is a phase of the fight (the boss away, a scene), which its director times."""
    return gap <= (lock or 0.0) + every + AUTO_SLACK * 2


def timelines_by_base() -> dict[int, tuple[Path, dict]]:
    found = {}
    for path in sorted(TIMELINES.glob("*_*.json")):
        try:
            base = int(path.stem.rsplit("_", 1)[1])
            found[base] = (path, json.loads(path.read_text()))
        except (ValueError, json.JSONDecodeError):
            continue
    return found


def autos_of(bases) -> dict[int, int]:
    """Each base's auto-attack by its timeline, where it has one."""
    timelines = timelines_by_base()
    return {int(b): timelines[int(b)][1].get("autoattack_action_id") or 0 for b in bases if int(b) in timelines}


def _named_actions(timeline: dict) -> set[int]:
    # (What it uses: not the actions it only has a lock, an amount or a swing's wait for. Before 2026-12-11 a lock
    # written by `--write` made an action nobody used look used.)
    told = ("comment", "animation_locks", "recorded_amounts", "auto_attack", "damage_to_players")
    text = json.dumps({k: v for k, v in timeline.items() if k not in told})
    return {int(n) for n in re.findall(r"\b\d{2,6}\b", text)}


def audit_timelines(territory: int, facts: dict | None = None, script: str | None = None) -> list[str]:
    """Where the timelines of a territory's NPCs say other than retail did (`facts`: its facts file's.)"""
    facts = facts or load_facts(territory)
    if facts is None:
        return []
    timelines = timelines_by_base()
    script_text = Path(script).read_text() if script else scripts_text()
    findings = audit_scenes(facts.get("scenes", []), script_text)
    duty = duty_script(territory, script)
    if duty is not None:
        findings += audit_controls(facts, duty) + audit_helpers(facts, duty)
    for base, f in sorted(facts["bases"].items(), key=lambda kv: int(kv[0])):
        if int(base) not in timelines:
            # (Default.json swings 870 every 3 s: one that did only that needs none, nor what its script has it do.)
            more = sorted(a for a in map(int, f["actions"])
                          if a != DEFAULT_AUTO and not names_action(a, script_text))
            if more:
                findings.append(f"{base}: no timeline, though retail's used {more}")
            continue
        path, timeline = timelines[int(base)]
        who = f"{base} ({path.stem})"
        fixed = timeline.get("fixed", False)
        if f["lives"] >= 2 and f["moved"] == 0 and f["turned"] == 0 and not fixed \
                and not moves_elsewhere(int(base)):
            findings.append(f"{who}: never moved or turned in {f['lives']} lives: `fixed` should say so")
        if fixed and (f["moved"] or f["turned"]):
            findings.append(f"{who}: `fixed`, but retail's moved in {f['moved']} and turned in {f['turned']} lives")
        runs, ours = run_speed(f.get("speeds")), timeline.get("run_speed", DEFAULT_RUN)
        if runs is not None and abs(runs - ours) > 0.05:
            findings.append(f"{who}: runs at {runs:g} yalms a second on retail, {ours:g} here (`run_speed`)")
        locks = {int(k): v for k, v in (timeline.get("animation_locks") or {}).items()}
        auto = timeline.get("autoattack_action_id") or (f["auto"] or {}).get("action")
        named = _named_actions(timeline)
        for action, entry in sorted(f["actions"].items(), key=lambda kv: int(kv[0])):
            action = int(action)
            lock = _steady(entry["locks"], LOCK_SLACK)
            if lock is not None:
                ours = locks.get(action, default_lock(action, auto, bool(entry["casts"])))
                if abs(ours - lock) > LOCK_SLACK:
                    findings.append(f"{who}: {action}'s lock is {lock} on retail ({len(entry['locks'])} of them), "
                                    f"{ours} here (`animation_locks`)")
            if moved_through(entry) and action in locks:
                findings.append(f"{who}: moved inside {action}'s lock on retail ({entry['early']} of "
                                f"{entry['count']} uses); Kawari's stands through it (`stand_through_lock`)")
            if action not in named and not names_action(action, script_text):
                findings.append(f"{who}: retail's used {action} {entry['count']} times (cast {len(entry['casts'])}); "
                                f"neither its timeline nor the script does")
        a = f["auto"]
        every = _steady(a["every"], AUTO_SLACK * 2, share=0.75) if a and len(a["every"]) >= 5 else None
        if every is not None:
            clock = timeline.get("auto_attack") or {}
            ours = clock.get("every", DEFAULT_AUTO_EVERY)
            if abs(every - ours) > AUTO_SLACK:
                findings.append(f"{who}: swings every {every:.2f} s on retail (median of {len(a['every'])}), "
                                f"{ours} here (`auto_attack.every`)")
            first = _steady(a["first"], FIRST_SLACK)
            ours_first = clock.get("first", clock.get("every"))
            if first is not None and clock and (ours_first is None or abs(ours_first - first) > FIRST_SLACK):
                findings.append(f"{who}: first swing {first} s after the pull on retail, {ours_first} here "
                                f"(`auto_attack.first`)")
            after = {int(k): v for k, v in (clock.get("after") or {}).items()}
            for action, gaps in a["after"].items():
                steady = _steady(gaps, AUTO_SLACK)
                if steady is None or abs(steady - (after.get(int(action), every))) <= AUTO_SLACK * 2:
                    continue
                if int(action) in after and abs(after[int(action)] - steady) <= AUTO_SLACK:
                    continue
                used = f["actions"].get(action)
                if int(action) not in after and not clocks_gap(steady, used and _steady(used["locks"], LOCK_SLACK),
                                                               every):
                    findings.append(f"{who}: no swing for {steady} s after its {action} on retail ({len(gaps)} of "
                                    f"them): a phase its director times, not written to the clock")
                    continue
                findings.append(f"{who}: swings {steady} s after its {action} on retail ({len(gaps)} of them), "
                                f"{after.get(int(action), 'the clock')} here (`auto_attack.after`)")
    return findings


# Each duty's script, by its territory (the server finds it by the duty's ShortCode, which is in the game's sheets.)
DUTY_SCRIPTS = {
    281: "cfc_72", 292: "cfc_59", 293: "cfc_60", 294: "cfc_61", 374: "cfc_77", 377: "cfc_79", 1036: "s1d1_re",
    1037: "f1d1_re", 1038: "w1d1_re", 1039: "f1r1_re", 1040: "f1d2_re", 1041: "s1d2_re", 1042: "r1d1_re",
    1043: "w1d4_re", 1044: "w1d5_re", 1045: "w1fa_re", 1046: "s1fa_re", 1047: "r1fa_re", 1048: "w1d5_battle",
    1049: "questbattle/5060", 1052: "questbattle/5061", 1062: "cfc_27", 1063: "cfc_32",
    1067: "cfc_66",
}
# ActorControls no script has to name: the server's own as an NPC fights, dies, appears or has a cast broken (1522), or
# from a call of the director's with a name of its own (15 and 21 statuses, 48 and 49 `set_model_scale`, 407 a timeline,
# 1509 a Machinist's Wildfire going off.)
ENGINE_CONTROLS = {0, 2, 4, 6, 13, 14, 15, 20, 36, 39, 48, 49, 50, 54, 73, 106, 239, 407, 417, 607, 1509, 1522, 1540}
DISPLAY_UNSEEN = 0x8 | 0x400  # a spawn's display flags: no name and not to be targeted, and (the second) not drawn
DROPINS = repo.ROOT / "resources" / "dropins"


def duty_script(territory: int, script: str | None = None) -> str | None:
    """The text of a duty's script (`script`, or `DUTY_SCRIPTS`'s) with the framework it's written on."""
    if script is None:
        if territory not in DUTY_SCRIPTS:
            return None
        script = repo.SCRIPTS / "content" / f"{DUTY_SCRIPTS[territory]}.lua"
    return Path(script).read_text() + (repo.SCRIPTS / "content" / "lib" / "Dungeon.lua").read_text()


def audit_controls(facts: dict, script_text: str) -> list[str]:
    """ActorControls retail's director had an NPC send that the duty's script never names. The Bowl of Embers (Hard)'s
    doubles were put, named and cast their Crimson Cyclones without the 414 `[1]` that shows them: Bob saw Ifrit leap
    and nothing come (his mark of 2026-12-31), and nothing had said the category was in the captures."""
    findings = []
    for base, f in sorted(facts["bases"].items(), key=lambda kv: int(kv[0])):
        for category, entry in sorted(f["controls"].items(), key=lambda kv: int(kv[0])):
            named = re.search(rf"\b\w*CONTROL\w* = {category}\b|\w+_control\([^)]*?, {category}, |"
                              rf"\"control\", \w+, {category}, ", script_text)
            if int(category) not in ENGINE_CONTROLS and not named:
                findings.append(f"{base}: retail's sent ActorControl {category} {entry['params'][:3]}; the script "
                                f"never names it")
    return findings


def audit_helpers(facts: dict, script_text: str) -> list[str]:
    """A director's helpers that the drop-ins make enemies to be hit: spawned unseen, and on retail never in a fight nor
    felled. The party's area actions fell on Ifrit's Sear helper (the Bowl of Embers (Hard), Bob's run of 2026-12-31):
    it drew their tank's fire, died, and there was no Sear for the rest of the fight. (`hostile: false`, and held.)"""
    findings = []
    for path in sorted(DROPINS.glob("*.json")):
        for layer in json.loads(path.read_text()).get("layers", []):
            for obj in layer.get("objects", []):
                data, layout = obj.get("data", {}), obj.get("layout_id")
                entry = facts["bases"].get(str(data.get("base_id")))
                if data.get("type") != "battle_npc" or not data.get("hostile") or entry is None:
                    continue
                unseen = data.get("display_flags", 0) & DISPLAY_UNSEEN
                fought = {"4", "6", "14", "54"} & set(entry["controls"])
                if (unseen == DISPLAY_UNSEEN or unseen and not fought) and re.search(rf"\b{layout}\b", script_text):
                    findings.append(f"{data['base_id']}: layout {layout} is a helper, never fought on retail, but "
                                    f"`hostile` in {path.name}")
    return findings


def steady_aims(facts: dict) -> dict[int, str]:
    """Each action's aim where retail's was always the same (`self`, `ground`, `other`)."""
    aims: dict[int, set] = defaultdict(set)
    for f in facts["bases"].values():
        for action, entry in f["actions"].items():
            aims[int(action)] |= set(entry["aims"])
    return {action: next(iter(kinds)) for action, kinds in aims.items() if len(kinds) == 1}


def audit_aims(facts: dict) -> list[str]:
    """Actions `resources/data/cast_aims.json` (`npc_behavior::retail_cast_aim`, `action::animation_shown_on`)
    doesn't aim as retail did: on the NPC itself (`self`), on no one at a spot (`none`), or at its target (neither.)"""
    table = json.loads(CAST_AIMS.read_text())
    listed = {**{a: "self" for a in table["self"]}, **{a: "ground" for a in table["none"]}}
    findings = []
    for action, aim in sorted(steady_aims(facts).items()):
        ours = listed.get(action, "other")
        if aim != ours:
            findings.append(f"{action}: aimed at {aim} on retail, {ours} by cast_aims.json")
    return findings


def write_aims(facts: dict) -> int:
    """Puts each of the territory's steadily aimed actions in `cast_aims.json` as retail aimed it; how many changed."""
    table = json.loads(CAST_AIMS.read_text())
    changed = 0
    for action, aim in sorted(steady_aims(facts).items()):
        want = {"self": "self", "ground": "none"}.get(aim)
        for key in ("self", "none"):
            if key == want and action not in table[key]:
                table[key].append(action)
                changed += 1
            elif key != want and action in table[key]:
                table[key].remove(action)
                changed += 1
    for key in ("self", "none"):
        table[key].sort()
    CAST_AIMS.write_text(json.dumps(table, separators=(",", ":")) + "\n")
    return changed


def audit_run(territory: int, run_facts: dict, facts: dict | None = None) -> list[str]:
    """Where a Kawari run's NPCs (`read_visits` of a server capture) did other than retail's did."""
    facts = facts or load_facts(territory)
    findings = []
    for base, ours in sorted(run_facts.items(), key=lambda kv: int(kv[0])):
        theirs = facts["bases"].get(str(base))
        if theirs is None:
            findings.append(f"{base}: Kawari's brought it out; retail's never did")
            continue
        if ours["moved"] and not theirs["moved"]:
            findings.append(f"{base}: moved in {ours['moved']} of {ours['lives']} lives; never on retail")
        if ours["turned"] and not theirs["turned"]:
            findings.append(f"{base}: turned in {ours['turned']} lives; never on retail")
        runs, mine = run_speed(theirs.get("speeds")), run_speed(ours.get("speeds"))
        if runs is not None and mine is not None and abs(runs - mine) > 0.05:
            findings.append(f"{base}: ran at {mine:g} yalms a second, retail's at {runs:g}")
        for action, entry in ours["actions"].items():
            retail = theirs["actions"].get(action)
            if retail is None:
                findings.append(f"{base}: used {action} {entry['count']} times; retail's never did")
                continue
            lock, mine = _mode(retail["locks"]), _mode(entry["locks"])
            if lock is not None and mine is not None and abs(lock - mine) > LOCK_SLACK:
                findings.append(f"{base}: {action}'s lock {mine}, retail's {lock}")
            if set(entry["aims"]) - set(retail["aims"]):
                findings.append(f"{base}: {action} aimed at {sorted(set(entry['aims']))}, retail's "
                                f"{sorted(set(retail['aims']))}")
            if retail["casts"] and entry["casts"] \
                    and abs(_median(retail["casts"]) - _median(entry["casts"])) > CAST_SLACK:
                findings.append(f"{base}: {action}'s cast bar {_median(entry['casts'])} s, retail's "
                                f"{_median(retail['casts'])}")
            if bool(retail["casts"]) != bool(entry["casts"]):
                findings.append(f"{base}: {action} {'with' if entry['casts'] else 'without'} a cast bar; retail's "
                                f"{'with' if retail['casts'] else 'without'}")
            # How many each use landed on: outside all retail's did (three uses or more to go by.)
            theirs_landed, ours_landed = retail.get("landed") or [], entry.get("landed") or []
            if len(theirs_landed) >= LANDED_USES and ours_landed:
                low, high = min(theirs_landed), max(theirs_landed)
                off = sorted(n for n in ours_landed if not low <= n <= high)
                if off:
                    span = lambda a, b: str(a) if a == b else f"{a} to {b}"  # noqa: E731
                    findings.append(f"{base}: {action} landed on {span(off[0], off[-1])} ({len(off)} of "
                                    f"{len(ours_landed)} uses); retail's on {span(low, high)} "
                                    f"({len(theirs_landed)} uses)")
        for action, entry in theirs["actions"].items():
            if action not in ours["actions"] and ours["lives"]:
                findings.append(f"{base}: never used {action} (retail's {entry['count']} times)")
        for category, entry in ours["controls"].items():
            retail = theirs["controls"].get(category)
            if retail is None:
                findings.append(f"{base}: sent ActorControl {category} {entry['params'][:3]}; retail's never did")
                continue
            if max(entry["per_life"]) > 2 * max(retail["per_life"]) + 1:
                findings.append(f"{base}: ActorControl {category} up to {max(entry['per_life'])} a life, retail's "
                                f"{max(retail['per_life'])}")
            spawn, mine = _median(retail["from_spawn"]), _median(entry["from_spawn"])
            if category in ("36", "54") and spawn is not None and abs(spawn - mine) > 0.3:
                findings.append(f"{base}: ActorControl {category} {mine} s after its spawn, retail's {spawn}")
        for category in theirs["controls"]:
            if category not in ours["controls"] and ours["lives"]:
                findings.append(f"{base}: never sent ActorControl {category} (retail's "
                                f"{theirs['controls'][category]['params'][:2]})")
        if ours["set_target"] and theirs["set_target"] and max(ours["set_target"]) > 2 * max(theirs["set_target"]) + 1:
            findings.append(f"{base}: {max(ours['set_target'])} SetTargets a minute, retail's at most "
                            f"{max(theirs['set_target'])}")
        # Its swings against the rest of what it did: far fewer than retail's would have been by then.
        swing = theirs["auto"] and str(theirs["auto"]["action"])
        if swing and swing in theirs["actions"]:
            their_swings = theirs["actions"][swing]["count"]
            their_rest = sum(e["count"] for a, e in theirs["actions"].items() if a != swing)
            our_swings = ours["actions"].get(swing, {"count": 0})["count"]
            our_rest = sum(e["count"] for a, e in ours["actions"].items() if a != swing)
            due = our_rest * their_swings / their_rest if their_rest else 0
            if due >= SWINGS_DUE and our_swings * SWINGS_SHORT < due:
                findings.append(f"{base}: swung ({swing}) {our_swings} times beside {our_rest} other actions; retail's "
                                f"{their_swings} beside {their_rest} (about {round(due)} by then)")
        a, b = ours["auto"], theirs["auto"]
        if a and b and a["every"] and b["every"]:
            low, high = min(b["every"]) - AUTO_SLACK, max(b["every"]) + AUTO_SLACK
            off = [g for g in a["every"] if not low <= g <= high]
            if len(off) > len(a["every"]) / 10:
                findings.append(f"{base}: {len(off)} of {len(a['every'])} swings {_median(off)} s apart (median), "
                                f"retail's {min(b['every'])} to {max(b['every'])}")
            if a["first"] and b["first"] and abs(_median(a["first"]) - _median(b["first"])) > FIRST_SLACK:
                findings.append(f"{base}: first swing {_median(a['first'])} s after the pull, retail's "
                                f"{_median(b['first'])}")
    return findings


def known(territory: int) -> list[str]:
    if not KNOWN_FILE.exists():
        return []
    return json.loads(KNOWN_FILE.read_text()).get(str(territory), [])


def report(findings: list[str], territory: int) -> tuple[list[str], list[str]]:
    """The findings not in `npc_audit_known.json`, and the known ones no longer found."""
    listed = known(territory)
    return [f for f in findings if f not in listed], [f for f in listed if f not in findings]

def moves_elsewhere(base: int) -> bool:
    """Whether retail's `base` moved or turned in any territory's facts."""
    for path in FACTS_DIR.glob("*.json"):
        f = json.loads(path.read_text())["bases"].get(str(base))
        if f and (f["moved"] or f["turned"]):
            return True
    return False


_SCRIPTS_TEXT: str | None = None


def names_action(action: int | str, text: str) -> bool:
    """Whether a script's text has an action's number, not as part of a coordinate: The Crimson Duelist's `-474.81` was
    taken for the 474 no script uses (2026-12-27.)"""
    return re.search(rf"(?<![\w.-]){action}(?![\w]|\.\d)", text) is not None


def scripts_text() -> str:
    """Every script of the repository, for an action a director or event uses (when no one script is given.)"""
    global _SCRIPTS_TEXT
    if _SCRIPTS_TEXT is None:
        _SCRIPTS_TEXT = "\n".join(p.read_text(errors="replace") for p in repo.SCRIPTS.rglob("*.lua"))
        # (And what the unseen launchers rain: `launcher.rs` reads it from here.)
        launchers = repo.ROOT / "resources" / "data" / "launchers.json"
        if launchers.exists():
            _SCRIPTS_TEXT += "\n" + launchers.read_text()
    return _SCRIPTS_TEXT


def _set_key(text: str, key: str, value) -> str:
    """`text` (a timeline's JSON) with its top-level `key` set to `value`, the rest of the file as it was written (its
    own layout: some keep their timepoints on one line each.)"""
    decoder = json.JSONDecoder()
    indent = "    " if "\n    \"" in text[:400] else "  "
    rendered = json.dumps(value, indent=len(indent), ensure_ascii=False).replace("\n", "\n" + indent)
    depth, i, in_string = 0, 0, False
    while i < len(text):
        c = text[i]
        if in_string:
            if c == "\\":
                i += 2
                continue
            if c == '"':
                in_string = False
        elif c == '"':
            if depth == 1:
                name, end = decoder.raw_decode(text, i)
                colon = text.index(":", end)
                if name == key:
                    start = colon + 1
                    while text[start] in " \t\n":
                        start += 1
                    _, value_end = decoder.raw_decode(text, start)
                    return text[:start] + rendered + text[value_end:]
                # Skip this key's value whole.
                start = colon + 1
                while text[start] in " \t\n":
                    start += 1
                _, i = decoder.raw_decode(text, start)
                continue
            in_string = True
        elif c in "{[":
            depth += 1
        elif c in "}]":
            depth -= 1
        i += 1
    close = text.rstrip().rindex("}")
    body = text[:close].rstrip()
    return body + f",\n{indent}{json.dumps(key)}: {rendered}\n" + text[close:]


def write_timelines(territory: int, facts: dict | None = None) -> list[str]:
    """Puts what retail's facts settle into the territory's timelines (`animation_locks` for every action with a
    steady lock, `fixed` for what never moved or turned in two lives or more, `run_speed`, `auto_attack` where retail's swings
    weren't Kawari's 3 s, with `first` and `after` where retail's were steady); returns what it changed. A value
    already within the allowance of retail's stays as it is. What it can't settle (a lock that varied, a clock seen
    fewer than three times) stays for `audit_timelines` to report."""
    facts = facts or load_facts(territory)
    timelines = timelines_by_base()
    changed = []
    for base, f in sorted(facts["bases"].items(), key=lambda kv: int(kv[0])):
        if int(base) not in timelines:
            continue
        path, timeline = timelines[int(base)]
        text = path.read_text()
        auto = timeline.get("autoattack_action_id")
        locks = {str(k): v for k, v in (timeline.get("animation_locks") or {}).items()}
        new_locks = dict(locks)
        for action, entry in f["actions"].items():
            lock = _steady(entry["locks"], LOCK_SLACK)
            if lock is None:
                continue
            have = new_locks.get(action, default_lock(int(action), auto, bool(entry["casts"])))
            if abs(lock - have) > LOCK_SLACK and lock <= LONGEST_WRITTEN_LOCK:
                new_locks[action] = lock
        if new_locks != locks:
            text = _set_key(text, "animation_locks", dict(sorted(new_locks.items(), key=lambda kv: int(kv[0]))))
        # (Not one that moved or turned anywhere else retail was seen: a base can serve more than one duty.)
        if f["lives"] >= 2 and f["moved"] == 0 and f["turned"] == 0 and not timeline.get("fixed") \
                and not moves_elsewhere(int(base)):
            text = _set_key(text, "fixed", True)
        runs = run_speed(f.get("speeds"))
        if runs is not None and abs(runs - timeline.get("run_speed", DEFAULT_RUN)) > 0.05:
            text = _set_key(text, "run_speed", runs)
        a = f["auto"]
        # (Only a clock retail kept, most swings within 0.3 s of the median: a boss's specials between them move some,
        # swings at all sorts of gaps were held up by something else.)
        every = _steady(a["every"], AUTO_SLACK * 2, share=0.75) if a and len(a["every"]) >= 5 and auto else None
        if every is not None:
            clock = dict(timeline.get("auto_attack") or {})
            afters = {action: _steady(gaps, AUTO_SLACK) for action, gaps in a["after"].items()}
            put_off = any(v is not None and abs(v - every) > AUTO_SLACK * 2 for v in afters.values())
            if clock or put_off or abs(every - DEFAULT_AUTO_EVERY) > AUTO_SLACK:
                new = dict(clock)
                # (A clock always says how often: the default's 3 s when retail's was that.)
                if "every" not in new or abs(new["every"] - every) > AUTO_SLACK:
                    new["every"] = every
                first = _steady(a["first"], FIRST_SLACK)
                if first is not None and abs(new.get("first", new["every"]) - first) > FIRST_SLACK:
                    new["first"] = first
                after = {str(k): v for k, v in (new.get("after") or {}).items()}
                for action, gaps in a["after"].items():
                    steady = _steady(gaps, AUTO_SLACK)
                    used = f["actions"].get(action)
                    if steady is not None and action not in after \
                            and not clocks_gap(steady, used and _steady(used["locks"], LOCK_SLACK), new["every"]):
                        continue  # a phase, not the clock: the audit says so
                    if steady is not None and abs(steady - after.get(action, new["every"])) > AUTO_SLACK * 2:
                        after[action] = steady
                if after:
                    new["after"] = dict(sorted(after.items(), key=lambda kv: int(kv[0])))
                # (Not a clock that says nothing but the default's 3 s: a put-off that was a phase isn't the clock's.)
                bare = not clock and set(new) == {"every"} and abs(new["every"] - DEFAULT_AUTO_EVERY) <= AUTO_SLACK
                if new != clock and not bare:
                    text = _set_key(text, "auto_attack", new)
        if text != path.read_text():
            json.loads(text)
            path.write_text(text)
            changed.append(path.name)
    return changed
