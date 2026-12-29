"""When an action's results land after its ActionEffect, from Chronofoil captures (`resources/data/action_landings.json`.)

Retail sends whoever an action did something to an EffectResult (with the statuses it gave) or EffectResultBasic (their
health) naming the ActionEffect's global sequence, a time after it that is the action's own: Fight or Flight's 0.62 s
every time, Disembowel's 1.65 s, Raise's 0.58 s. On its user it can come sooner than on others (Medica 1.02 and 1.29 s).
A quest's event for an action on an event NPC (EventStart of type ActionResult, the action its argument) comes at the same
time, and is all there is for an action only ever used so (Sleigh Bells Ring's 48515.) Numbers only: action IDs and seconds.
"""

from __future__ import annotations

import json
import re
import statistics
import struct
from collections import defaultdict
from pathlib import Path

from .npc_audit import open_any
from .repo import ROOT

LANDINGS = "resources/data/action_landings.json"
# A result later than this isn't the action's (a global sequence used again after a zone change.)
LONGEST = 15.0
# EventStart's type of a quest's event for an action on an event NPC.
ACTION_RESULT = 18
COMMENT = ("How long after its ActionEffect an action lands on retail (its EffectResult or EffectResultBasic), in seconds: "
           "[on whoever used it, on anyone else], the median of every use in Bob's Chronofoil captures (`questkit "
           "landings`.) One seen on only one of the two has its time for both.")


def observe(capture, names) -> dict[tuple[int, bool, bool], list[float]]:
    """Every result's delay in a capture, by (action, used by a player, on its user)."""
    effects: dict[int, tuple[float, int, int]] = {}
    seen: set[tuple[int, int, str]] = set()
    events: dict[int, list[float]] = defaultdict(list)
    delays: dict[tuple[int, bool, bool], list[float]] = defaultdict(list)
    for segment in capture.segments(protocols=("zone",)):
        if segment.dir != "out":
            continue
        name = names.name(segment)
        if name == "ActionEffect1" or name.startswith("AoeEffect"):
            data = bytes(segment.data)
            if len(data) < 32 or data[31] != 1:
                continue
            action, sequence = struct.unpack_from("<II", data, 8)
            effects[sequence] = (segment.t, action, segment.src)
        elif name in ("EffectResult", "EffectResultBasic") and len(segment.data) >= 12:
            sequence = struct.unpack_from("<I", bytes(segment.data), 4)[0]
            if sequence not in effects or (sequence, segment.src, name) in seen:
                continue
            seen.add((sequence, segment.src, name))
            at, action, source = effects[sequence]
            if 0 <= segment.t - at <= LONGEST:
                delays[action, source >> 28 == 1, segment.src == source].append(segment.t - at)
        elif name == "EventStart" and len(segment.data) >= 20 and segment.data[12] == ACTION_RESULT:
            action = struct.unpack_from("<I", bytes(segment.data), 16)[0]
            own = [at for at, used, source in effects.values() if used == action and source == segment.src]
            if own and 0 <= segment.t - own[-1] <= LONGEST:
                events[action].append(segment.t - own[-1])
    for action, seen_at in events.items():
        if not any(key[0] == action for key in delays):
            delays[action, True, False] = seen_at
    return delays


def table(delays: dict[tuple[int, bool, bool], list[float]]) -> dict[int, list[float]]:
    """[on its user, on others] by action: a player's uses where there are any, else an NPC's."""
    found = {}
    for action in sorted({key[0] for key in delays}):
        player = any((action, True, own) in delays for own in (True, False))
        both = [round(statistics.median(delays[action, player, own]), 2) if (action, player, own) in delays else None
                for own in (True, False)]
        known = next(value for value in both if value is not None)
        found[action] = [known if value is None else value for value in both]
    return found


def usual(found: dict[int, list[float]]) -> list[float]:
    """The medians over the actions, for one no capture has."""
    return [round(statistics.median(both[own] for both in found.values()), 2) for own in (0, 1)]


def write(found: dict[int, list[float]]) -> Path:
    path = ROOT / LANDINGS
    actions = ",\n".join(f'    "{action}": [{own:g}, {other:g}]' for action, (own, other) in found.items())
    path.write_text("{\n" + f'  "comment": {json.dumps(COMMENT)},\n  "usual": {json.dumps(usual(found))},\n'
                    + '  "actions": {\n' + actions + "\n  }\n}\n", encoding="utf-8")
    return path


def distinct(paths: list[Path]) -> list[Path]:
    """The captures in these files and folders, each once (the same one under two names counts once.)"""
    found: dict[str, Path] = {}
    for path in paths:
        for capture in sorted(path.rglob("*.cfcap")) if path.is_dir() else [path]:
            ids = re.findall(r"[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}|[0-9a-f]{8}", capture.name)
            found.setdefault((ids[-1] if ids else capture.name)[:8], capture)
    return list(found.values())


def read(paths: list[Path]) -> dict[int, list[float]]:
    from .chronofoil import Names, load_opcodes
    tables = load_opcodes()
    delays: dict[tuple[int, bool, bool], list[float]] = defaultdict(list)
    for path in distinct(paths):
        capture = open_any(path)
        for key, values in observe(capture, Names(tables, capture.game_version)).items():
            delays[key] += values
    return table(delays)
