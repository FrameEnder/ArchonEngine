"""Duty entrances in Chronofoil captures, checked against what the server knows of them.

A duty's players come in at its entrance circle: an EObj bound to the spot they stand on, which retail's server
hides with ActorControl 106 [7] at DutyCommence and shows again after a wipe. Kawari finds the circle by its EObj ID
(`ENTRANCE_CIRCLE_IDS` in core/src/common/game.rs) and turns players the way retail did by territory
(resources/data/entrance_facing.json). A duty whose circle isn't in the list comes in at a random pop range of the
whole duty, and its circle never hides: the Stone Vigil (Bob's bundle 20261107-205303), then Castrum Meridianum
(Bob's mark of 2026-11-19, "the starting spawn point isn't even slightly set-up") with five runs of it in hand.
Then its EObj ID wasn't enough: 2007457 is the Porta Decumana's circle and Castrum Meridianum's way to its last hall,
and Kawari hid that in its circle's place (Bob's mark the same night, "stuck in circular barrier"). So the circles are
recorded by territory and layout ID (resources/data/entrance_circles.json), which the server reads first.

`observe` reads every duty entry out of a capture: the territory and ContentFinderCondition, where retail put the
player (ZoneInit's position), which way the client said it faced in its first position update, and the circle (the
first object with a bound layout that retail hid with ActorControl 106 [7] in the duty, unless it had brought it out
itself with 106 [0] first: a gimmick). `check` says where the
server doesn't know the circle (by layout ID) or the facing. The observations are numbers only, kept in
`tools/questkit/questkit/data/entrances.json` so the test suite runs the check without the captures
(`questkit chronofoil <captures> --layers --save` adds a capture's).

And where its party stood as they came in (`party`): retail gives each player a spot of their own by the circle, a few
spots a duty, the same ones in every run whoever takes which (the Navel (Hard)'s eight in two runs, two of them in a
third with two players; the Navel's four are four of those.) The client's layout hasn't them: a pop range there has its
twenty places all at nought. So `spots` puts them together from every run into `resources/data/entrance_spots.json`,
which `--save` writes, those the smallest party had first. Until 2027-01-01 the Duty Finder's bots came in 2.5 yalms
behind the player instead (Bob's mark that day: "player bots still being found dead when spawning into this trial".)

Layouts (Kawari's, core/src/ipc/zone): ZoneInit territory u16 @2, ContentFinderCondition u16 @6, position 3 × f32
@104. SpawnObject base u32 @4, actor u32 @8, layout u32 @12, bound layout u32 @24, position 3 × f32 @52.
ActorControl category u16 @0, first parameter u32 @4 (the object is the segment's source actor).
UpdatePositionHandler(Instance) rotation f32 @0. SpawnPlayer: 32 bytes, then CommonSpawn, whose rotation is u16 @98
(of a whole turn) and position 3 × f32 @496.
"""

from __future__ import annotations

import json
import math
import re
import struct
from pathlib import Path

from . import repo
from .chronofoil import Names

OBSERVATIONS = Path(__file__).resolve().parent / "data" / "entrances.json"
GAME_RS = repo.ROOT / "core" / "src" / "common" / "game.rs"
ENTRANCE_FACING = repo.ROOT / "resources" / "data" / "entrance_facing.json"
ENTRANCE_CIRCLES = repo.ROOT / "resources" / "data" / "entrance_circles.json"
ENTRANCE_SPOTS = repo.ROOT / "resources" / "data" / "entrance_spots.json"
HIDE = (106, 7)
# An object retail brought out mid-duty (ActorControl 106 [0]) and put away again is a gimmick, not the circle: the
# Path Infernal's duty's quick time event's prompt (EObj 2013511, layout 10145856: out 152 s in, away 1.2 s later as the
# player took it), which this took for territory 1166's circle until 2026-12-06.
SHOW = (106, 0)
# The first position update counts as the entrance's facing only this soon after the zone loaded (as
# entrance_facing.json's were taken), before the player could have turned.
FACING_WITHIN = 3.0
# A duty entry is read this long: retail hid the slowest circle 108 s in (a guildhest's.)
DUTY_WINDOW = 600.0
# A party is there with the player's own spawn or a second after it, not yet moved, turned the way the player is, each
# on a spot of their own (territory 1359's others were all at one spot, elsewhere.)
PARTY_WITHIN = 1.5
PARTY_NEAR = 10.0
SAME_SPOT = 0.01
PLAYER_COMMON = 32
# The circle stands by where players come in (2.8 to 6.3 yalms in the captures.)
CIRCLE_WITHIN = 15.0


def observe(capture, tables: dict) -> list[dict]:
    """Each duty entry in a capture: where retail put the player, which way they faced, and the circle it hid."""
    names = Names(tables, capture.game_version)
    entries: list[dict] = []
    current = None
    objects: dict[int, tuple] = {}
    brought_out: set[int] = set()

    def finish():
        if current is not None:
            current["party"] = _party(current["position"], current.pop("_seen"))
            entries.append(current)

    for segment in capture.segments(protocols=("zone",)):
        name = names.name(segment)
        d = segment.data
        if segment.dir == "out" and name == "ZoneInit" and len(d) >= 116:
            finish()
            territory, cfc = struct.unpack_from("<H", d, 2)[0], struct.unpack_from("<H", d, 6)[0]
            current = None
            objects = {}
            brought_out = set()
            if cfc:
                current = {
                    "capture": capture.id[:8],
                    "territory": territory,
                    "content_finder_condition": cfc,
                    "position": [round(v, 3) for v in struct.unpack_from("<3f", d, 104)],
                    "facing": None,
                    "circle": None,
                    "_t": segment.t,
                    "_seen": {},
                }
            continue
        if current is None or segment.t - current["_t"] > DUTY_WINDOW:
            continue
        if segment.dir == "out" and name == "SpawnObject" and len(d) >= 64:
            base, actor, layout = struct.unpack_from("<III", d, 4)
            bound = struct.unpack_from("<I", d, 24)[0]
            objects[actor] = (base, layout, bound, struct.unpack_from("<3f", d, 52))
        elif (segment.dir == "out" and name == "SpawnPlayer" and len(d) >= PLAYER_COMMON + 508
              and segment.t - current["_t"] <= PARTY_WITHIN):
            turned = struct.unpack_from("<H", d, PLAYER_COMMON + 98)[0] / 65535 * 2 * math.pi
            where = [round(v, 3) for v in struct.unpack_from("<3f", d, PLAYER_COMMON + 496)]
            current["_seen"].setdefault(segment.src, (where, turned))
        elif (segment.dir == "out" and name == "ActorControl" and len(d) >= 8
              and segment.src in objects and struct.unpack_from("<HxxI", d, 0) == SHOW):
            brought_out.add(segment.src)
        elif (segment.dir == "out" and name == "ActorControl" and len(d) >= 8 and current["circle"] is None
              and segment.src in objects and segment.src not in brought_out
              and struct.unpack_from("<HxxI", d, 0) == HIDE):
            base, layout, bound, where = objects[segment.src]
            if bound and math.dist(where, current["position"]) <= CIRCLE_WITHIN:
                current["circle"] = {"base": base, "layout": layout, "bound": bound,
                                     "hidden_after": round(segment.t - current["_t"], 1)}
        elif (segment.dir == "in" and name in ("UpdatePositionHandler", "UpdatePositionHandlerInstance")
              and current["facing"] is None and len(d) >= 4):
            current["facing"] = (round(struct.unpack_from("<f", d, 0)[0], 4)
                                 if segment.t - current["_t"] <= FACING_WITHIN else "late")
    finish()
    for entry in entries:
        del entry["_t"]
        if entry["facing"] == "late":
            entry["facing"] = None
    return entries


def _party(mine: list[float], seen: dict[int, tuple]) -> list[list[float]]:
    """The spots of a party that came in together, the player's own among them; none for a player alone."""
    me = next((turned for where, turned in seen.values() if math.dist(where, mine) < SAME_SPOT), None)
    if me is None:
        return []
    beside = [where for where, turned in seen.values()
              if math.dist(where, mine) <= PARTY_NEAR and abs(math.remainder(turned - me, 2 * math.pi)) < 0.02]
    own = [where for where in beside if sum(math.dist(where, other) < SAME_SPOT for other in beside) == 1]
    return sorted(own) if len(own) > 1 else []


def spots(observations: list[dict]) -> dict[int, list[list[float]]]:
    """Each duty's spots from every run of it: those the smallest party had first, as retail filled them. Only a duty
    with an entrance circle: without one (Blunderville, the Rival Wings), whoever was there had come in before."""
    found: dict[int, list[list[float]]] = {}
    circled = {seen["territory"] for seen in observations if seen.get("circle")} | set(known_circle_layouts())
    for seen in sorted(observations, key=lambda seen: len(seen.get("party") or [])):
        if seen["territory"] not in circled:
            continue
        for spot in seen.get("party") or []:
            known = found.setdefault(seen["territory"], [])
            if all(math.dist(spot, other) >= SAME_SPOT for other in known):
                known.append(spot)
    return dict(sorted(found.items()))


def known_spots() -> dict[int, list[list[float]]]:
    """entrance_spots.json: where a party stands as it comes into each territory."""
    return {int(territory): places
            for territory, places in json.loads(ENTRANCE_SPOTS.read_text())["territories"].items()}


def save_spots(observations: list[dict]):
    rows = ",\n".join(f'  "{territory}": {json.dumps(places)}' for territory, places in spots(observations).items())
    comment = ("Where a party stands as it comes into each duty, by territory: retail's spots by the entrance "
               "circle, the same in every run (from questkit/data/entrances.json's parties; `questkit chronofoil "
               "<captures> --layers --save` writes it.) Those the smallest party had come first. "
               "The client's layout hasn't them.")
    ENTRANCE_SPOTS.write_text('{\n "comment": ' + json.dumps(comment)
                              + ',\n "territories": {\n' + rows + "\n }\n}\n")


def known_circles() -> set[int]:
    """`ENTRANCE_CIRCLE_IDS` as the server has it."""
    text = GAME_RS.read_text()
    found = re.search(r"pub const ENTRANCE_CIRCLE_IDS: \[u32; \d+\] = \[(.*?)\];", text, re.S)
    if not found:
        raise ValueError(f"ENTRANCE_CIRCLE_IDS isn't in {GAME_RS}")
    body = re.sub(r"//[^\n]*", "", found.group(1))
    return {int(number) for number in re.findall(r"\d+", body)}


def known_circle_layouts() -> dict[int, int]:
    """entrance_circles.json: each territory's circle by layout ID."""
    return {int(territory): layout
            for territory, layout in json.loads(ENTRANCE_CIRCLES.read_text())["territories"].items()}


def known_facings() -> dict[int, float]:
    return {int(territory): facing
            for territory, facing in json.loads(ENTRANCE_FACING.read_text())["territories"].items()}


def check(observations: list[dict]) -> list[str]:
    """Where retail hid a circle the server doesn't know, or turned players a way it doesn't know or knows otherwise."""
    layouts = known_circle_layouts()
    facings = known_facings()
    places = known_spots()
    problems = []
    for seen in observations:
        where = (f"capture {seen['capture']}, territory {seen['territory']} "
                 f"(ContentFinderCondition {seen['content_finder_condition']})")
        circle = seen.get("circle")
        if circle and layouts.get(seen["territory"]) != circle["layout"]:
            ours = layouts.get(seen["territory"])
            problems.append(f"{where}: retail's entrance circle is EObj {circle['base']} (layout {circle['layout']}, "
                            f"hidden {circle['hidden_after']} s in; players at {seen['position']}); "
                            + ("entrance_circles.json hasn't the territory, so the server goes by the EObj IDs "
                               "(ENTRANCE_CIRCLE_IDS) and may take another object or none (a random pop range)"
                               if ours is None else f"entrance_circles.json says layout {ours}"))
        ours = places.get(seen["territory"], [])
        unknown = [spot for spot in seen.get("party") or []
                   if all(math.dist(spot, other) >= SAME_SPOT for other in ours)]
        if unknown and (circle or seen["territory"] in layouts):
            problems.append(f"{where}: the party stood at {unknown}; entrance_spots.json hasn't them")
        facing = seen.get("facing")
        if facing is not None:
            ours = facings.get(seen["territory"])
            if ours is None:
                problems.append(f"{where}: retail turned players to {facing}; entrance_facing.json has no entry")
            elif abs(ours - facing) > 0.001:
                problems.append(f"{where}: retail turned players to {facing}; entrance_facing.json says {ours}")
    return problems


def load() -> list[dict]:
    if not OBSERVATIONS.exists():
        return []
    return json.loads(OBSERVATIONS.read_text())["observations"]


def merge(old: list[dict], new: list[dict]) -> list[dict]:
    """The kept observations with a capture's read again: its old ones replaced."""
    captures = {seen["capture"] for seen in new}
    kept = [seen for seen in old if seen["capture"] not in captures]
    return sorted(kept + new, key=lambda seen: (seen["territory"], seen["capture"]))


def save(observations: list[dict]):
    OBSERVATIONS.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps({
        "comment": "Every duty entry in the Chronofoil captures read so far: where retail put the player, the "
                   "facing in the client's first position update (null when it came more than 3 s in), and the "
                   "entrance circle retail hid with ActorControl 106 [7], the spots of the party it came in with "
                   "(numbers only; `questkit chronofoil <captures> --layers --save` adds a capture's). "
                   "The test suite checks resources/data/entrance_circles.json has each circle, "
                   "resources/data/entrance_facing.json each facing and "
                   "resources/data/entrance_spots.json each party's spots.",
        "observations": observations,
    }, indent=1)
    OBSERVATIONS.write_text(text + "\n")


def report(observations: list[dict]) -> str:
    lines = []
    for seen in observations:
        circle = seen.get("circle")
        lines.append(f"{seen['capture']}  territory {seen['territory']:>4}  CFC {seen['content_finder_condition']:>5}  "
                     f"at {seen['position']}  facing {seen.get('facing')}  "
                     f"circle {circle['base'] if circle else '-'}")
    return "\n".join(lines)
