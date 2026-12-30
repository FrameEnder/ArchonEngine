"""How a zone's FATEs take turns, from retail (`questkit chronofoil <captures> --fates`).

A zone's FATEs are in groups, each with a place for one FATE at a time (a few have more): when one ends, another of its
group begins some time within the next eight minutes or so, never the same one unless the group has no other. The Fate
sheet doesn't say which FATEs share a group, but the captures do: two of one group are never there together, however long
the zone is watched. `groups` puts together those that never were, the pairs that should have been together longest
first (the share of the time each was there, multiplied), and keeps a group of one place when it was hardly ever empty for
longer than `LONGEST_GAP`. Those left share one group with as many places as were ever taken at once.

Only numbers come out: `resources/data/fate_groups.json`, which the server's `fate_schedule.rs` reads.
"""

from __future__ import annotations

import collections
import itertools
import json
import struct

from . import repo
from .chronofoil import Names

TABLE = repo.ROOT / "resources" / "data" / "fate_groups.json"

# ActorControls: a FATE's state, its context (told of each one there at zone-in), its start NPC (it waits for a player.)
INIT, CONTEXT, START_NPC = 2353, 2356, 2359
APPEARS, WAITS, RUNS, ENDED = 1, 3, 4, 10
# A zone watched less than this (seconds) says too little of its groups.
WATCHED_ENOUGH = 3600
# A group of one place was never empty longer than this between two of its FATEs, but for one time in ten.
LONGEST_GAP = 11 * 60
# ... and one of its FATEs was there at least this share of the time.
TAKEN_AT_LEAST = 0.5
# FATEs there together for less than this aren't taken to have overlapped (an end and a beginning in one moment.)
OVERLAP = 2.0


def whole(cap):
    """A capture's zone segments up to where it breaks off, if it does (the client crashed, or it was still running.)"""
    try:
        yield from cap.segments(protocols=("zone",))
    except (EOFError, ValueError, struct.error) as error:
        print(f"{getattr(cap, 'path', 'a capture')} breaks off: {error}")


def visits(cap, names) -> list[dict]:
    """A capture's stays in zones with FATEs: the territory, when it began and ended, when each FATE was there
    ([since, until, whether its end was seen]), the time limits its FATEs were given, how long each that no start NPC
    keeps waiting was in state 3 before its 4 (`prologues`), and byte 13 of its FateStatus (`own`.)"""
    out: list[dict] = []
    here: dict | None = None
    there: dict[int, float] = {}
    waits: dict[int, float] = {}

    def leave():
        if here is not None:
            for fate, since in there.items():
                here["fates"].setdefault(fate, []).append([since, here["until"], False])
            if here["fates"]:
                out.append(here)
        there.clear()
        waits.clear()

    for segment in whole(cap):
        if segment.dir != "out":
            continue
        name = names.name(segment)
        if name in ("InitZone", "ZoneInit"):
            leave()
            here = {"territory": struct.unpack_from("<H", segment.data, 2)[0], "since": segment.t, "until": segment.t,
                    "fates": {}, "limits": {}, "prologues": {}, "own": {}}
            continue
        if here is None:
            continue
        here["until"] = segment.t
        if name == "UnkFate":
            fate, _, _, _, limit, _ = struct.unpack_from("<6I", segment.data, 0)
            here["limits"].setdefault(fate & 0xFFFF, limit)
        elif name == "FateStatus":
            here["own"][struct.unpack_from("<H", segment.data, 0)[0]] = segment.data[13]
        elif name in ("ActorControl", "ActorControlSelf"):
            category = struct.unpack_from("<H", segment.data, 0)[0]
            if category not in (INIT, CONTEXT, START_NPC):
                continue
            fate, state = struct.unpack_from("<2I", segment.data, 4)
            if category == START_NPC:
                waits.pop(fate, None)
            elif name == "ActorControl" and category == INIT and state == WAITS:
                waits[fate] = segment.t
            elif name == "ActorControl" and category == INIT and state == RUNS and fate in waits:
                here["prologues"].setdefault(fate, []).append(segment.t - waits.pop(fate))
            elif category == CONTEXT:
                there.setdefault(fate, here["since"] if segment.t - here["since"] < 3 else segment.t)
            elif name == "ActorControl" and state == APPEARS:
                there.setdefault(fate, segment.t)
            elif name == "ActorControl" and state == ENDED and fate in there:
                here["fates"].setdefault(fate, []).append([there.pop(fate), segment.t, True])
    leave()
    return out


def together(stays: list[dict]) -> set[tuple[int, int]]:
    """The pairs of FATEs that were there at the same time."""
    out = set()
    for stay in stays:
        for (a, mine), (b, others) in itertools.combinations(stay["fates"].items(), 2):
            if sum(max(0.0, min(e, y) - max(s, x)) for s, e, _ in mine for x, y, _ in others) > OVERLAP:
                out |= {(a, b), (b, a)}
    return out


def gaps(stays: list[dict], group: list[int]) -> list[float]:
    """How long the group was empty between one of its FATEs and the next, each time that was seen whole."""
    out = []
    for stay in stays:
        runs = sorted(run for fate in group for run in stay["fates"].get(fate, []))
        out += [b[0] - a[1] for a, b in zip(runs, runs[1:]) if a[2]]
    return sorted(out)


def at_once(stays: list[dict], fates: list[int]) -> int:
    """The most of these FATEs there at one moment."""
    most = 0
    for stay in stays:
        moments = sorted(m for fate in fates for since, until, _ in stay["fates"].get(fate, [])
                         for m in ((since, 1), (until, -1)))
        now = 0
        for _, change in moments:
            now += change
            most = max(most, now)
    return most


def groups(stays: list[dict]) -> list[dict]:
    """A zone's groups: [{places, fates}]."""
    watched = sum(stay["until"] - stay["since"] for stay in stays)
    share: collections.Counter = collections.Counter()
    for stay in stays:
        for fate, runs in stay["fates"].items():
            share[fate] += sum(until - since for since, until, _ in runs) / watched
    met = together(stays)
    found = [[fate] for fate in sorted(share)]
    while True:
        joins = [(sum(share[x] * share[y] for x in a for y in b), -i, -j)
                 for (i, a), (j, b) in itertools.combinations(enumerate(found), 2)
                 if not any((x, y) in met for x in a for y in b)]
        if not joins:
            break
        _, i, j = max(joins)
        found[-i] += found.pop(-j)
    out, left = [], []
    for group in found:
        empty = gaps(stays, group)
        late = sum(gap > LONGEST_GAP for gap in empty)
        if sum(share[f] for f in group) >= TAKEN_AT_LEAST and late * 10 <= len(empty):
            out.append({"places": 1, "fates": sorted(group)})
        else:
            left += group
    if left:
        out.append({"places": max(1, at_once(stays, left)), "fates": sorted(left)})
    return sorted(out, key=lambda group: group["fates"])


def table(stays: list[dict]) -> dict:
    """fate_groups.json, but for its comment."""
    by_zone: dict[int, list[dict]] = {}
    limits: dict[int, collections.Counter] = {}
    for stay in stays:
        by_zone.setdefault(stay["territory"], []).append(stay)
        for fate, limit in stay["limits"].items():
            limits.setdefault(fate, collections.Counter())[limit] += 1
    zones = {}
    for territory, theirs in sorted(by_zone.items()):
        watched = sum(stay["until"] - stay["since"] for stay in theirs)
        if watched >= WATCHED_ENOUGH:
            zones[territory] = {"watched_minutes": round(watched / 60), "groups": groups(theirs)}
    prologues: dict[int, list[float]] = {}
    own: dict[int, int] = {}
    for stay in stays:
        own.update({fate: byte for fate, byte in stay["own"].items() if byte})
        for fate, seen in stay["prologues"].items():
            prologues.setdefault(fate, []).extend(seen)
    usual = {fate: seen.most_common(1)[0][0] for fate, seen in limits.items()}
    # (A limit of a minute or less is a FATE being ended early, not its own.)
    return {"zones": zones, "time_limits": {f: s for f, s in sorted(usual.items()) if s not in (900,) and s > 60},
            "prologues": {f: [round(min(seen), 1), round(max(seen), 1)] for f, seen in sorted(prologues.items())},
            "own": dict(sorted(own.items()))}


def text(made: dict, comment: str) -> str:
    """The table as it is kept: a line for each group."""
    lines = ["{", f'    "comment": {json.dumps(comment)},', '    "time_limits": {'
             + ", ".join(f'"{fate}": {limit}' for fate, limit in made["time_limits"].items()) + "},",
             '    "prologues": {' + ", ".join(f'"{fate}": {json.dumps(seen)}' for fate, seen in made["prologues"].items()) + "},",
             '    "own": {' + ", ".join(f'"{fate}": {byte}' for fate, byte in made["own"].items()) + "},", '    "zones": {']
    for n, (territory, zone) in enumerate(made["zones"].items()):
        lines.append(f'        "{territory}": {{')
        lines.append(f'            "watched_minutes": {zone["watched_minutes"]},')
        lines.append('            "groups": [')
        for m, group in enumerate(zone["groups"]):
            lines.append(f'                {json.dumps(group)}' + ("," if m + 1 < len(zone["groups"]) else ""))
        lines.append("            ]")
        lines.append("        }" + ("," if n + 1 < len(made["zones"]) else ""))
    return "\n".join([*lines, "    }", "}", ""])


def read(captures, tables: dict) -> dict:
    """The table from these captures (all of them: it is written anew, not added to.)"""
    stays = []
    for capture in captures:
        stays += visits(capture, Names(tables, capture.game_version))
    return table(stays)


def write(made: dict) -> None:
    """Puts the table in its place, under the comment it has."""
    comment = json.loads(TABLE.read_text(encoding="utf-8"))["comment"]
    TABLE.write_text(text(made, comment), encoding="utf-8")
