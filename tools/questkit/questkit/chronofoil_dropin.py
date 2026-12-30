"""A zone's open-world battle NPCs from Chronofoil captures, as a Kawari drop-in (resources/dropins/).

Every SpawnNpc of a battle NPC while the player is in the territory gives its layout ID, BNpcBase and BNpcName, level,
maximum HP, character flags (0x2 = hostile), links and display flags, where it stood and which way it faced. Flying
around a zone on retail with Chronofoil running sees nearly all of its spawn points. Left out: FATE monsters (their
FATE spawns them), NPCs owned by someone (pets, chocobos), spawns without a layout ID or turned from an event NPC
(quest NPCs), and anything in `exclude_bases`. Monsters wander, so each one goes where it was seen nearest the average
of its sightings. A base in `one_spot` (e.g. a hunt mark that moves between spawn points) keeps only its first spot.

An NPC riding something keeps its Mount (`mount`). Humanoids (ModelChara 0) keep how retail drew them (`appearance`: class, weapons, gear, customize). Guards (character
data flags 0x4) keep that flag and their Behavior row (`character_data_flags`, `behavior`). Each
sighting also records whether the NPC moved while it was idle (an ActorMove more than `MOVED` yalms from where it
appeared, while it wasn't fighting: no target, cast or action of its own), and for how long it was seen: a spot is
`stationary` when it was seen idle for `IDLE_SECONDS` or more without moving and never seen idle and moving, and so
are the unseen (or briefly seen) spots of a kind that never moved in two or more such sightings. One that was already
walking as it came into view and didn't set off again (within `UNDERWAY` seconds) says nothing: it may be on its way back
from a fight, as the two guards of the Shroud were that were ever seen walking. Guards always stand: 871 sightings, none
of which set off from its post but to fight. `restate` writes `stationary` anew in the drop-ins there are
(`questkit chronofoil <captures> --stationary`.)

`gathering_points`/`build_gathering` do the same for gathering points (SpawnObject of kind 6, which the client's
layouts don't have): every position of every point, with retail's spawn arguments (`spawn_args`: integrity, the
point's phase slot, which of its positions this is, how many it has.)

Captures carry other players and chat, so the drop-in only has numbers.
"""

from __future__ import annotations

import json
import math
import re
import struct
from pathlib import Path

from .chronofoil import Names

COMMON = 16  # where CommonSpawn starts in SpawnNpc (after gimmick, event NPC, flags, icon, scaling, links...)
BATTLE_NPC = 2
NO_OWNER = (0, 0xE0000000)
GUARD = 0x4  # character data flags of a friendly battle NPC with a talk (city guards)
MOVED = 1.0  # yalms from where it appeared
IDLE_SECONDS = 60
UNDERWAY = 3.0  # seconds: a move this soon after it appeared, or after its last, goes on with a walk begun before
# Packets that mean the NPC (their sender) was busy fighting, not wandering.
BUSY = ("ActorControlTarget", "ActorCast", "ActionEffect1", "AoeEffect8", "AoeEffect16", "AoeEffect24", "AoeEffect32")


def _packed(value: int) -> float:
    return value / 65535 * 2000 - 1000  # read_packed_position


def _appearance(data: bytes) -> dict | None:
    """A humanoid's looks and class as CommonSpawn has them (the drop-in's `appearance`): ClassJob, the two weapons,
    the ten gear slots and the 26 customize bytes."""
    c = COMMON
    if len(data) < c + 620:
        return None
    return {
        "class_job": data[c + 119],
        "main_weapon": list(data[c + 16:c + 24]),
        "sec_weapon": list(data[c + 24:c + 32]),
        "models": list(data[c + 508:c + 548]),
        "look": list(data[c + 594:c + 620]),
    }


def _spawn(data: bytes) -> dict:
    c = COMMON
    quantized = struct.unpack_from("<H", data, c + 98)[0]
    return {
        "layout": struct.unpack_from("<I", data, c + 56)[0],
        "base": struct.unpack_from("<I", data, c + 48)[0],
        "name": struct.unpack_from("<I", data, c + 52)[0],
        "owner": struct.unpack_from("<I", data, c + 68)[0],
        "max_hp": struct.unpack_from("<I", data, c + 76)[0],
        "display": struct.unpack_from("<I", data, c + 84)[0],
        "fate": struct.unpack_from("<H", data, c + 88)[0],
        "behavior": struct.unpack_from("<H", data, c + 94)[0],
        "rotation": quantized / 65535 * 2 * math.pi - math.pi,  # read_quantized_rotation
        "kind": data[c + 113],
        "level": data[c + 118],
        "position": list(struct.unpack_from("<fff", data, c + 496)),
        "event_npc": struct.unpack_from("<I", data, 4)[0],
        "flags": data[8],
        "model_chara": struct.unpack_from("<H", data, c + 96)[0],
        "mount": struct.unpack_from("<H", data, c + 100)[0],
        "appearance": _appearance(data),
        "max_links": data[11],
        "link_family": data[12],
        "link_range": data[13],
    }


def sightings(captures, tables: dict, territory: int) -> dict[int, list[dict]]:
    """Every battle NPC SpawnNpc in the territory, by layout ID, each with how long it was seen (`seconds`), whether it
    moved while idle (`moved`), whether it set off while it was watched (`set_out`) and whether it fought (`busy`)."""
    return sightings_by_zone(captures, tables, {territory}).get(territory, {})


def sightings_by_zone(captures, tables: dict, territories: set[int]) -> dict[int, dict[int, list[dict]]]:
    """`sightings` of several territories, in one reading of the captures."""
    by_zone: dict[int, dict[int, list[dict]]] = {}
    for capture in captures:
        names = Names(tables, capture.game_version)
        zone = None
        live: dict[int, dict] = {}  # actor ID -> its sighting

        def end_all(t):
            for sighting in live.values():
                sighting["seconds"] = t - sighting["since"]
            live.clear()

        last_t = 0.0
        for segment in capture.segments(protocols=("zone",)):
            last_t = segment.t
            if segment.dir != "out":
                continue
            name = names.name(segment)
            data = segment.data
            if name in ("InitZone", "ZoneInit"):
                end_all(segment.t)
                zone = struct.unpack_from("<H", data, 2)[0]
            elif name == "SpawnNpc" and zone in territories and len(data) > COMMON + 508:
                spawn = _spawn(data)
                if spawn["kind"] == BATTLE_NPC:
                    spawn.update(since=segment.t, seconds=0.0, moved=False, busy=False, last=segment.t, set_out=False)
                    by_zone.setdefault(zone, {}).setdefault(spawn["layout"], []).append(spawn)
                    if segment.src in live:
                        live[segment.src]["seconds"] = segment.t - live[segment.src]["since"]
                    live[segment.src] = spawn
            elif name == "DeleteActor" and len(data) >= 8:
                # The actor's ID is in the packet (spawn index, 3 empty, actor ID), not its sender.
                actor = struct.unpack_from("<I", data, 4)[0]
                if actor in live:
                    live[actor]["seconds"] = segment.t - live[actor]["since"]
                    del live[actor]
            elif segment.src in live:
                sighting = live[segment.src]
                if name == "ActorMove" and len(data) >= 12:
                    x, _, z = (_packed(v) for v in struct.unpack_from("<HHH", data, 6))
                    start = sighting["position"]
                    if math.hypot(x - start[0], z - start[2]) > 0.3:
                        sighting.setdefault("first_step", segment.t - sighting["since"])
                    if not sighting["busy"]:
                        sighting["set_out"] = sighting["set_out"] or segment.t - sighting["last"] > UNDERWAY
                        sighting["last"] = segment.t
                        if math.hypot(x - start[0], z - start[2]) > MOVED:
                            sighting["moved"] = True
                elif name in BUSY:
                    sighting["busy"] = True
        end_all(last_t)
    return by_zone


def _idle(sighting: dict) -> bool:
    """Seen idle long enough to tell whether it wanders."""
    if sighting["busy"]:
        return False
    if sighting["moved"]:
        return sighting.get("set_out", True)
    return sighting["seconds"] >= IDLE_SECONDS


def stationary_spots(seen: dict[int, list[dict]]) -> set[int]:
    """The layout IDs that stand still (see the module's description.)"""
    still, wanders = set(), set()
    kinds: dict[int, list[bool]] = {}
    for layout, sightings in seen.items():
        idle = [s for s in sightings if _idle(s)]
        if any(s["moved"] for s in idle):
            wanders.add(layout)
        elif idle:
            still.add(layout)
        for s in idle:
            kinds.setdefault(s["base"], []).append(s["moved"])
        if any(s["flags"] & GUARD for s in sightings):
            still.add(layout)
            wanders.discard(layout)
    never_moving = {base for base, moved in kinds.items() if len(moved) >= 2 and not any(moved)}
    for layout, sightings in seen.items():
        if layout not in wanders and layout not in still and sightings[-1]["base"] in never_moving:
            still.add(layout)
    return still


def _layer(name: str, territory: int | None, objects: list) -> dict:
    """A drop-in layer for the territory it was recorded in (`"territories"`): the level's other territories share
    the LGB and would get it too."""
    layer: dict = {"name": name}
    if territory:
        layer["territories"] = [territory]
    layer["objects"] = objects
    return layer


def _data(spawn: dict, stationary: bool) -> dict:
    """A drop-in object's data for this spawn."""
    data = {
        "base_id": spawn["base"], "gimmick_id": 0, "hostile": bool(spawn["flags"] & 2),
        "hp": spawn["max_hp"], "level": spawn["level"], "link_family": spawn["link_family"],
        "link_range": spawn["link_range"], "max_links": spawn["max_links"], "name_id": spawn["name"],
        "nonpop": False, "type": "battle_npc",
    }
    if stationary:
        data["stationary"] = True
    if spawn["flags"] & GUARD:
        data["character_data_flags"] = GUARD
        data["behavior"] = spawn["behavior"]
    # As retail spawned them, INVISIBLE (0x20) and all: a script brings those into view as retail did
    # (`director:appear_bnpc`, ActorControl 36 and 54; the Copperbell Mines' ambushing gigas.)
    if spawn["display"]:
        data["display_flags"] = spawn["display"]
    # What it rides (CommonSpawn's current_mount): Fool Me Twice's boss on a Magitek Reaper (Mount 14) stood
    # on foot until 2026-11-14, its layer written without it (Bob's bundle 20261114-015635).
    if spawn.get("mount"):
        data["mount"] = spawn["mount"]
    # A humanoid (ModelChara 0) as retail drew it: its BNpcBase's customize and gear can differ (Trial by
    # Wind's conjurer, base 1661, came out a Miqo'te from them; retail's was a Hyur.)
    if spawn.get("model_chara") == 0 and spawn.get("appearance"):
        data["appearance"] = spawn["appearance"]
    return data


def _object(data: dict, layout: int, position, rotation: float) -> dict:
    return {"data": data, "layout_id": layout,
            "position": {axis: round(position[i], 3) for i, axis in enumerate("xyz")},
            "rotation": round(rotation, 4)}


# CommonSpawn's display flag of an NPC that comes as it's seen; one that was there already as the player came near is
# spawned without it (of 1,306 FATE NPCs with it most set off 5.0 to 5.8 s after, those without at any time.)
COMES = 0x40000


def fate_layer(seen: dict[int, list[dict]], fate: int, territory: int) -> tuple[dict, dict]:
    """A FATE's NPCs as a drop-in layer, one object for each layout and BNpcBase, where they came (the middle of the times
    one was seen to come), and how far from there each came at most. They come when the FATE's script brings them
    (`nonpop`)."""
    kinds: dict[tuple[int, int], list[dict]] = {}
    for layout, sightings in seen.items():
        for spawn in sightings:
            if spawn["fate"] == fate:
                kinds.setdefault((layout, spawn["base"]), []).append(spawn)
    objects, spread = [], {}
    for (layout, base), sightings in sorted(kinds.items()):
        came = [s for s in sightings if s["display"] & COMES]
        still = not any("first_step" in s for s in sightings)
        came = came or sightings
        middle = [sum(s["position"][i] for s in came) / len(came) for i in range(3)]
        nearest = min(came, key=lambda s: math.dist(s["position"], middle))
        data = _data(nearest, still)
        data["nonpop"] = True
        data["behavior"] = nearest["behavior"]
        objects.append(_object(data, layout, middle if len(came) > 2 else nearest["position"], nearest["rotation"]))
        spread[(layout, base)] = (len(came), max(math.dist(s["position"], middle) for s in came))
    return _layer(f"FATE_{fate:05}", territory, objects), spread


def build(seen: dict[int, list[dict]], appends: str, layer: str = "BNPCS_RETAIL", exclude_bases=(),
          one_spot=(), territory: int | None = None) -> tuple[dict, dict]:
    """The drop-in, and how many spawn points were left out for each reason."""
    objects, skipped, placed = [], {}, set()
    still = stationary_spots(seen)

    def skip(reason):
        skipped[reason] = skipped.get(reason, 0) + 1

    for layout in sorted(seen):
        all_seen = seen[layout]
        last = all_seen[-1]
        if last["owner"] not in NO_OWNER:
            skip("owned by someone")
        elif layout == 0:
            skip("no layout ID")
        elif last["fate"]:
            skip("FATE")
        elif last["event_npc"]:
            skip("event NPC")
        elif last["base"] in exclude_bases:
            skip("excluded")
        elif last["base"] in one_spot and last["base"] in placed:
            skip("another spot of a one-spot NPC")
        else:
            placed.add(last["base"])
            mx = sum(s["position"][0] for s in all_seen) / len(all_seen)
            mz = sum(s["position"][2] for s in all_seen) / len(all_seen)
            best = min(all_seen, key=lambda s: (s["position"][0] - mx) ** 2 + (s["position"][2] - mz) ** 2)
            objects.append(_object(_data(last, layout in still), layout, best["position"], best["rotation"]))
    return {"appends": appends, "layers": [_layer(layer, territory, objects)]}, skipped


def restate(text: str, seen: dict[int, list[dict]]) -> tuple[str, int, int]:
    """A drop-in's text with `stationary` as these sightings have it, and how many spots gained and lost it. Those not in
    the sightings, or seen too briefly to tell, keep what they have. Everything else in the text stays as it is."""
    seen = {layout: own for layout, sightings in seen.items()
            if layout and (own := [s for s in sightings
                                   if s["owner"] in NO_OWNER and not s["fate"] and not s["event_npc"]])}
    still = stationary_spots(seen)
    known = {layout for layout, sightings in seen.items() if any(map(_idle, sightings))} | still
    gained = lost = 0
    objects = list(re.finditer(r'"data": \{\n(?:(?!"data": \{).)*?"layout_id": (\d+)', text, re.S))
    for found in reversed(objects):
        layout, part = int(found.group(1)), found.group(0)
        if layout not in known or '"type": "battle_npc"' not in part:
            continue
        has = re.search(r'\n *"stationary": (true|false),?', part)
        stands = has is not None and has.group(1) == "true"
        if (layout in still) == stands:
            continue
        if stands:
            new = part.replace(has.group(0), "", 1)
            new = re.sub(r",(\n *\})", r"\1", new)
            lost += 1
        else:
            if has:
                part = part.replace(has.group(0), "", 1)
            indent = re.search(r'\n( *)"type": "battle_npc"', part).group(1)
            new = part.replace(f'{indent}"type": "battle_npc"', f'{indent}"stationary": true,\n{indent}"type": "battle_npc"', 1)
            gained += 1
        text = text[:found.start()] + new + text[found.end():]
    return text, gained, lost


def field_dropins(folder: str | Path) -> dict[Path, set[int]]:
    """The open world's drop-ins of battle NPCs and their territories (a duty's, `_re_`, never wander.)"""
    found = {}
    for path in sorted(Path(folder).glob("*_planmap.json")):
        layers = json.loads(path.read_text())["layers"]
        territories = {territory for layer in layers for territory in layer.get("territories") or ()}
        if territories and "_re_" not in path.name:
            found[path] = territories
    return found


def write(dropin: dict, out: str | Path) -> None:
    Path(out).write_text(json.dumps(dropin, indent=4) + "\n")


GATHERING_POINT = 6  # ObjectKind


def gathering_points(captures, tables: dict, territory: int) -> dict[int, dict]:
    """Every gathering point SpawnObject in the territory, by layout ID (the last sighting of each)."""
    seen: dict[int, dict] = {}
    for capture in captures:
        names = Names(tables, capture.game_version)
        zone = None
        for segment in capture.segments(protocols=("zone",)):
            if segment.dir != "out":
                continue
            name = names.name(segment)
            data = segment.data
            if name in ("InitZone", "ZoneInit"):
                zone = struct.unpack_from("<H", data, 2)[0]
            elif name == "SpawnObject" and zone == territory and len(data) >= 64 and data[1] == GATHERING_POINT:
                base, _, layout = struct.unpack_from("<III", data, 4)
                seen[layout] = {
                    "base": base,
                    "args1": struct.unpack_from("<I", data, 44)[0],
                    "position": list(struct.unpack_from("<fff", data, 52)),
                }
    return seen


def build_gathering(seen: dict[int, dict], appends: str, layer: str = "GATHERING_RETAIL",
                    territory: int | None = None) -> tuple[dict, dict]:
    """The drop-in, and how many points were left out for each reason. Points sent with no integrity (levequest
    points, a spearfishing spot) only appear for their leve or quest, so they're left out."""
    objects, skipped = [], {}
    for layout in sorted(seen):
        point = seen[layout]
        if point["args1"] & 0xFF == 0:
            skipped["no integrity (leve or quest)"] = skipped.get("no integrity (leve or quest)", 0) + 1
            continue
        objects.append({
            "data": {"base_id": point["base"], "spawn_args": point["args1"], "type": "gathering_point"},
            "layout_id": layout,
            "position": {axis: round(point["position"][i], 3) for i, axis in enumerate("xyz")},
            "rotation": 0.0,
        })
    return {"appends": appends, "layers": [_layer(layer, territory, objects)]}, skipped
