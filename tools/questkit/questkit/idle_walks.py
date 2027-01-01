"""How a territory's enemies walk about while nobody bothers them, from retail captures.

Two ways, told apart by what they did in every capture given (2026-12-31: the seven first dungeons, Snowcloak, the
Keeper of the Lake and the open world):

* **They wander**: a walk to a spot near home, 20 to 30 s of standing, another. All the spots one ever stood at, in any
  capture, lie in a circle of 6 yalms (5.8 to 6.0 for nearly every dungeon enemy seen at 20 spots or more; of 12 for
  some of the Keeper of the Lake's: 10.8 to 11.5), so its middle is their home. Where a capture saw one first is only
  somewhere in it.
* **They go round a path**, without a stop, always the same one: each time round is as long as the last to half a yalm,
  in every run. Seen from one time round on, the path is known.

`write` puts it into the drop-in that has them: `wanders`, `patrol` with a `server_path` of its own, and a wanderer's
home where enough spots give it (`questkit idle-walks`.) Numbers only.
"""
from __future__ import annotations

import json
import math
import re
import struct
from pathlib import Path

from .chronofoil import Names, summarize
from .chronofoil_dropin import BUSY, COMMON, _packed, _spawn

WALKS = 20  # ActorMove's speed at a walk
STEP_GAP = 1.6  # ActorMoves of one walk come 0.3 to 1.2 s apart
SHORTEST_WALK = 0.5
WANDERS = (6.0, 12.0)  # yalms from home: nearly all, and the Keeper of the Lake's further ones
FURTHER_FROM = 7.5  # a circle this wide or wider is one of the further ones' (a stray spot or two makes 7 of a 6)
FEWEST_SPOTS = 4  # to say one wanders
ENOUGH_SPOTS = 20  # and to say where its home is
HOME_FITS = 0.6  # how much less wide than that, or more, the circle round enough spots may be to give its home
TRACK_STEP = 0.5  # a path is held up to itself every half yalm
SHORTEST_PATH = 6.0
SEEN_AGAIN = 8.0  # yalms of the path walked a second time
PATHS_FROM = 99_000_000  # a patrol's path: this, the territory times a hundred, its number


def read(capture, tables: dict, territory: int) -> dict[int, list[dict]]:
    """Each sighting of a laid-out NPC of the territory till its first fight: `at`, and its walks as (t, x, y, z)."""
    names = Names(tables, capture.game_version)
    visits = [visit for visit in summarize(capture, tables).visits if visit.territory == territory]
    seen: dict[int, list[dict]] = {}
    if not visits:
        return seen
    live: dict[int, dict] = {}
    current = None
    for position, segment in enumerate(capture.segments(protocols=("zone",))):
        visit = next((v for v in visits if v.first <= position <= v.last), None)
        if visit is not current:
            live, current = {}, visit
        if visit is None or segment.dir != "out":
            continue
        name, data = names.name(segment), segment.data
        if name == "SpawnNpc" and len(data) > COMMON + 508:
            spawn = _spawn(data)
            if spawn["layout"]:
                me = {"at": tuple(spawn["position"]), "walks": [], "fought": False}
                live[segment.src] = me
                seen.setdefault(spawn["layout"], []).append(me)
            continue
        me = live.get(segment.src)
        if me is None or me["fought"]:
            continue
        if name == "ActorMove":
            if data[4] != WALKS:
                me["fought"] = True
                continue
            step = (segment.t, *(_packed(value) for value in struct.unpack_from("<HHH", data, 6)))
            if me["walks"] and step[0] - me["walks"][-1][-1][0] <= STEP_GAP:
                me["walks"][-1].append(step)
            else:
                me["walks"].append([step])
        elif name in BUSY:
            me["fought"] = True
    return seen


def _flat(a, b) -> float:
    return math.dist((a[0], a[2]), (b[0], b[2]))


def track(walk: list[tuple]) -> list[tuple]:
    """A walk's spots (x, y, z) every half yalm of its way."""
    points = [step[1:] for step in walk]
    out, left = [points[0]], TRACK_STEP
    for a, b in zip(points, points[1:]):
        length, at = _flat(a, b), 0.0
        while length - at >= left:
            at += left
            out.append(tuple(a[i] + at / length * (b[i] - a[i]) for i in range(3)))
            left = TRACK_STEP
        left -= length - at
    return out


def time_round(spots: list[tuple]) -> int | None:
    """How many spots of a track go once round, if it comes back on itself and goes the same way again."""
    again = int(SEEN_AGAIN / TRACK_STEP)
    for length in range(int(SHORTEST_PATH / TRACK_STEP), len(spots) - again):
        apart = [_flat(spots[i], spots[i + length]) for i in range(min(len(spots) - length, length))]
        if len(apart) >= min(again, length) and max(apart) < 1.6 and sum(apart) / len(apart) < 0.9:
            return length
    return None


def corners(spots: list[tuple], within: float = 0.6) -> list[tuple]:
    """The points a line through which is never further than `within` from these."""
    if len(spots) < 3:
        return list(spots)
    a, b = spots[0], spots[-1]
    length, furthest, at = _flat(a, b), 0.0, 0
    for i, spot in enumerate(spots[1:-1], 1):
        part = 0.0
        if length > 1e-6:
            part = ((spot[0] - a[0]) * (b[0] - a[0]) + (spot[2] - a[2]) * (b[2] - a[2])) / length ** 2
        part = max(0.0, min(1.0, part))
        off = math.hypot(spot[0] - a[0] - part * (b[0] - a[0]), spot[2] - a[2] - part * (b[2] - a[2]))
        if off > furthest:
            furthest, at = off, i
    if furthest <= within:
        return [a, b]
    return corners(spots[:at + 1], within)[:-1] + corners(spots[at:], within)


def path_of(sightings: list[dict]) -> list[tuple] | None:
    """The path one goes round, from the longest look at it that saw it come round again; None if none did."""
    best = None
    for sighting in sightings:
        for walk in sighting["walks"]:
            spots = track(walk)
            length = time_round(spots)
            if length is not None and (best is None or len(spots) > best[0]):
                best = (len(spots), spots[:length + 1])
    # (Its end is its beginning again.)
    return corners(best[1])[:-1] if best else None


def spots_of(sightings: list[dict]) -> list[tuple]:
    """Where one was seen to stand: first, and at the end of each walk."""
    return [spot for sighting in sightings if sighting["walks"]
            for spot in (sighting["at"], *(walk[-1][1:] for walk in sighting["walks"]))]


def home_of(spots: list[tuple]) -> tuple[tuple, float] | None:
    """The middle of the smallest circle round these spots, at the height of the spot nearest it, and its radius."""
    if not spots:
        return None
    x, z = (sum(spot[i] for spot in spots) / len(spots) for i in (0, 2))
    for turn in range(4000):
        far = max(spots, key=lambda spot: math.hypot(spot[0] - x, spot[2] - z))
        x += (far[0] - x) / (turn + 2)
        z += (far[2] - z) / (turn + 2)
    off = [math.hypot(spot[0] - x, spot[2] - z) for spot in spots]
    return (x, spots[off.index(min(off))][1], z), max(off)


def sent(walks: list[list[tuple]]) -> bool:
    """Whether the walks of one seen more than once all ended at one spot: sent there by its duty, not wandering."""
    ends = [walk[-1][1:] for walk in walks]
    return len(ends) > 1 and all(_flat(ends[0], end) < 1.0 for end in ends)


def settle(seen: dict[int, list[dict]]) -> tuple[dict[int, tuple[float, tuple | None]], dict[int, list[tuple]]]:
    """Who wanders (how far, and their home where it's known) and who goes round what."""
    wander, paths = {}, {}
    for layout, sightings in seen.items():
        path = path_of(sightings)
        if path is not None:
            paths[layout] = path
            continue
        walked = [walk for sighting in sightings
                  for start, walk in zip([sighting["at"], *(w[-1][1:] for w in sighting["walks"])], sighting["walks"])
                  if _flat(start, walk[-1][1:]) > SHORTEST_WALK]
        if not walked or sent(walked):
            continue
        spots = spots_of(sightings)
        if len(spots) < FEWEST_SPOTS:
            continue
        home = home_of(spots)
        yalms = WANDERS[home[1] >= FURTHER_FROM]
        fits = len(spots) >= ENOUGH_SPOTS and yalms - (yalms / 6.0) * HOME_FITS <= home[1] <= yalms + HOME_FITS
        wander[layout] = (yalms, home[0] if fits else None)
    return wander, paths


def write(text: str, territory: int, wander: dict, paths: dict, open_world: bool = False) -> tuple[str, dict]:
    """A drop-in's text with these in it, everything else as it was: what changed is counted. Those it has already said
    about (`wanders`, `patrol`, or `stationary`) are left. The open world's wander without being told."""
    done = {"wanders": 0, "homes": 0, "patrols": 0}
    parts = re.split(r'(?=\n {16}\{\n)', text)
    for index, part in enumerate(parts):
        found = re.search(r'"layout_id": (\d+)', part)
        if not found or '"type": "battle_npc"' not in part or re.search(r'"(wanders|patrol)":', part) \
                or '"stationary": true' in part:
            continue
        layout = int(found[1])
        indent = re.search(r'\n( *)"type": "battle_npc"', part)[1]

        def says(line: str) -> str:
            return part.replace(f'{indent}"type": "battle_npc"', f'{indent}{line},\n{indent}"type": "battle_npc"', 1)

        if layout in paths:
            home = tuple(float(re.search(rf'"{axis}": (-?[\d.e-]+)', part)[1]) for axis in "xyz")
            path = paths[layout]
            first = min(range(len(path)), key=lambda i: _flat(path[i], home))
            done["patrols"] += 1
            number = PATHS_FROM + territory * 100 + done["patrols"]
            # (Its path goes just before it, in its layer.)
            parts[index] = _path_object(number, path[first:] + path[:first]) + "," + says(f'"patrol": {number}')
        elif layout in wander:
            yalms, home = wander[layout]
            if not open_world:
                done["wanders"] += 1
                part = says(f'"wanders": {yalms}')
            has = tuple(float(re.search(rf'"{axis}": (-?[\d.e-]+)', part)[1]) for axis in "xyz")
            # (One put further off than it ever strays is somewhere for a reason of its own.)
            if home is not None and _flat(has, home) <= yalms + HOME_FITS and not (open_world and yalms > WANDERS[0]):
                done["homes"] += 1
                for axis, value in zip("xyz", home):
                    part = re.sub(rf'"{axis}": -?[\d.e-]+', f'"{axis}": {round(value, 3)}', part, count=1)
            parts[index] = part
    text = "".join(parts)
    json.loads(text)
    return text, done


def _path_object(number: int, path: list[tuple]) -> str:
    points = ",".join(f"""
                                {{
                                    "position": [{", ".join(str(round(value, 1)) for value in spot)}],
                                    "point_id": {i},
                                    "select": false
                                }}""" for i, spot in enumerate(path, 1))
    return f"""
                {{
                    "layout_id": {number},
                    "position": {{
                        "x": 0.0,
                        "y": 0.0,
                        "z": 0.0
                    }},
                    "rotation": 0.0,
                    "data": {{
                        "type": "server_path",
                        "parent_data": {{
                            "control_points": [{points}
                            ]
                        }}
                    }}
                }}"""


def dropins(folder: Path, territory: int) -> list[Path]:
    """The drop-ins with this territory's battle NPCs."""
    out = []
    for path in sorted(folder.glob("*.json")):
        layers = json.loads(path.read_text(encoding="utf-8")).get("layers", [])
        if any(territory in layer.get("territories", []) for layer in layers):
            if '"battle_npc"' in path.read_text(encoding="utf-8"):
                out.append(path)
    return out
