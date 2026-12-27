"""questkit battle-sim: runs a quest battle's director script against what happened in the same battle on retail.

A **battle fixture** (tools/questkit/battles/<quest battle>.json) is made from a retail run (a Chronofoil capture's
battle, `questkit chronofoil --battle N.V`, or a Kawari Recorder battle file) and holds only numbers:

    {
      "quest_battle": 37, "source": "...",
      "npcs": {"4077147": {"spawn": null, "death": 140.9, "hp": [[0, 100], [42.0, 74.3], ...]}, ...},
      "scenes": {"6": 0.3},                       # how long the client took over each of the director's scenes
      "events": [[0.0, "sequence", 2], [5.1, "talk", 114], [48.0, "spawn", 4077151], ..., [140.9, "won"]],
      "tolerance": 2.0
    }

Times are seconds from the fight starting (the director's scene 60000, which is when Kawari calls `onCommence`).
A battle whose director played scenes of its own between the opening and the fight (The Lominsan Way's scene 2, 16 s
of battle talk before scene 60000) has them in `lead_in` (`{"2": 16.04}`, how long the client took over each): Kawari
calls `onCommence` as the opening ends, so the simulator does so when retail's first of them began (`lead_in_from`;
without it, as long before 0 as they took together), and the script plays them from there (`onSceneFinished` starts the fight); what retail did meanwhile (its sequence, battle talk) comes at negative
times.
`spawn` is when the NPC appeared (null: it was there when the fight started), `death` when its health reached 0 (when
Kawari calls `onActorDeath`; retail's Defeated comes about 2 s later), `hp` its health in percent over time. The events are retail's director sequence changes, battle talk (by text ID), the NPCs that
arrived during the fight, and "won" ("Duty Complete", the director's scene 60001).

The simulator runs the real script with content/lib/Battle.lua in Lua 5.4: `onSetup`, `onCommence` at 0, then
`onUpdate` every half second, as the server does. An NPC spawned outside `onUpdate` (in `onCommence`, `onActorDeath`
or `onSceneFinished`) isn't in the next update's health yet: the server spawns it only after that update (its
director tasks run after `onUpdate`), so a script reading `health[npc]` for it then sees nil. Each NPC the script spawns follows retail's health curve and falls
when it fell on retail, counted from when the script spawned it (so a wave the script brings in late also falls late),
and the script hears `onActorDeath` for it. A director scene the script plays finishes after as long as the client
took on retail (`onSceneFinished`). Then the script's sequences, battle talk, spawns and win are matched to retail's,
in order, each within `tolerance` seconds. It also checks that everything the script spawns is in a drop-in layer.

Positions: a fixture can hold retail's (`positions`: `{"player": [[t, x, y, z], ...], "<layout>": [...]}`, an NPC's
times counted like its health), which the script sees in `info` as the server gives them, for steps that wait for the
player to come close (Victory in Peril's second pair and cutscene). Without them everyone stands at the origin, so
"nearest" choices are arbitrary and anything waiting for the player to come close happens at once.

Casts: a fixture can hold the NPCs' casts (`casts`: `[[t, layout, action], ...]`, from retail's ActorCast, timed like
their health), which the script hears as `onActorCast(director, layout, action, 0)`, as the server calls it when an
NPC begins an action (the magitek vanguard's Drill Cannons move battles 46-48 on). One aimed at a spot has it after the
action (`[t, layout, action, x, y, z]`; the script hears it, as the server's does: what The Crimson Duelist's hound leaves
where its Slabber was aimed). Instant actions are in `instants` (`[[t, layout, action], ...]`, fixtures made since
2026-12-27, auto-attacks left out), heard the same way: Beroald's Shield Bash, which his next attack follows (157).

Gauge: a fixture can hold the player's job gauge (`gauge`: `[[t, {"white_mana": 53, ...}], ...]`), which the script sees
as `info.player.gauge` (The Crimson Duelist's lines on the Red Mage's mana.)

Placed: a fixture can hold where retail's NPCs without a layout ID (a director's helpers) cast from (`placed`:
`[[t, action, x, z], ...]`, from their ActorCasts), which the script is held to: an `actor_use_action` of that action
within the tolerance, by an NPC it put within `PLACED_WITHIN` yalms of there (`warp_bnpc`) beforehand, or aimed there
(`aim_action`: a charge's lane, the Path Infernal's duty's) (casts on
someone else are left out: their position is the target's). A fixture made
with them has the player's and the NPCs' positions too, so a script choosing by where the player stands (Cape
Westwind's rows, nearest first) chooses as retail's did.

Landed: a fixture can hold the NPCs' actions that landed on the player (`landed`: `[[t, layout, action, players], ...]`,
from retail's ActionEffects with the player among the targets and not missed; auto-attacks left out), which the script
hears as `onActionLanded(director, layout, action, players)` half a second later, as the server's does when the result
lands (the clay golems' breath, quest battles 15, 18 and 29: dodged, their director stays where it is.) And those
that landed on NPCs with a layout ID (`landed_npcs`: `[[t, layout, action, [layouts]], ...]`, misses and auto-attacks
left out), heard as `onActionLandedOnNpcs(director, layout, action, layouts, 0)` (Chasing Shadows' 863 on Yda and
Papalymo.)

Object talks: a fixture can hold when the player talked to an event object the director brought out (`object_talks`:
`[[t, base, bar], ...]`, from retail's StartTalkEvent on it, and how long the event action that followed took), which
the script hears as `onObjectTalk(director, 1, 2, base)` if it has spawned that object by then (`spawn_eobj`); an
`event_action` it answers with ends `bar` seconds later (`onEventActionCast(director, 1, 2)`), as the server's does (In
the Eyes of Gods and Men's rosary, quest battle 60.)

Evaded: a fixture can hold when one of the NPCs' attacks did nothing to the player because they had dodged it
(`evaded`: `[t, …]`, from retail's ActorControl 1543 `[0]` from the player, the Path Infernal's duty's), which the
script hears as `onActionEvaded(director, 0, 0, 0, player)` 0.4 s sooner, as the server's does half a second after
the attack (`EffectsBuilder::evaded_with`; retail's control came 0.9 s after it.)

Player actions: a fixture can hold the player's own actions whose scripts tell the director (`player_actions`:
`[[t, action], ...]`, those with `effects:heard()`), which the script hears as `onPlayerAction(director, player,
action)`: the Path Infernal's duty's 34515, whose first use ends its hints.

Client: a fixture can hold what the client asked of the director itself (`client`: `[[t, "gimmick", base]`, a talk
with one of its event objects; `[t, "walk_in", argument]`, the end of a walk it was sent on; `[t, "trigger", id,
argument]`, a director trigger the server has no name for: a quick time event's result), which the script hears as
`onGimmickAccessor(director, player, base, {})`, `onWalkInFinished(director, player, argument)` and
`onDirectorTrigger(director, player, id, argument, 0, 0)`, each no sooner than retail's and, for a talk, once the script
has let the object be used (`eobj_control(base, 106, { 0 })`) and for a walk's end once it has sent the player on one
(`walk_in_event`); one the script isn't ready for holds the ones after it back.

Unscripted: a fixture can name events of its run that its script isn't held to (`unscripted`: `{"yell": [16239, …]}`),
with the reason in its `source`: the Path Infernal's duty's ally's own lines with his attacks, thirty NpcYells after no
one action of his every time.

`random` (`[2, 1, …]`) is what `math.random` gives the script's first rolls, in order: retail's choices, where a run
shows them (which of two sets of helper casts came first.)

Pools: NPCs retail brought out at random from a few, over and over (quest battle 86's bombs: one of three layouts each
time), are listed in `pools` (`[[4317589, 4317648, 4317650]]`). A spawn of any of a pool matches a retail spawn of any
other of it, the script can have several out at once, and they fall when the script has them fall (their retail deaths
aren't used.)

What it doesn't simulate: enmity and who hits whom (the health curves are retail's whatever the script's targeting does), and losing. The player's health
follows retail's curve when the fixture has one (`player`, for lines said as the player's health drops), full otherwise.
"""

from __future__ import annotations

import json
import struct
from dataclasses import dataclass, field
from pathlib import Path

from . import contract, repo

BATTLES = repo.ROOT / "tools" / "questkit" / "battles"
QUEST_BATTLE_SCRIPTS = repo.SCRIPTS / "content" / "questbattle"
DROPINS = repo.ROOT / "resources" / "dropins"
LATE_FROM = 1.0  # (`lateness`)
TICK = 0.5
TIMER = 0.1  # the server's DIRECTOR_TIMER_MILLISECONDS
SCENE_COMMENCE = 60000
CONTROL_DIRECTOR = 109
CUTSCENE_SCENE = 3
DUTY_COMMENCE = 0x40000001
CONTROL_SET_STATUS = 2  # ActorControl category: the actor's status (2: dead)
STATUS_DEAD = 2
SCENE_COMPLETE = 60001
# Events only some fixtures have: "lost" (a made-up fixture's), and what a Chronofoil run has that a Recorder file
# doesn't: "yell" (NpcYell), "weather" (a WeatherId that's forced) and "warp" (PrepareZoning, then ActorSetPos on
# you). Escape from Castrum Centri's battle had none of the three in its script and passed (Bob's mark of
# 2026-11-14: its cutscene ended on a loading screen that never lifted.)
OPTIONAL_KINDS = ("lost", "yell", "weather", "warp")
# INVISIBLE of a spawn's display flags (`common_spawn.rs`): such an NPC is there and unseen until it's brought into
# view (`director:appear_bnpc`).
INVISIBLE = 0x20
LOST_SEQUENCE = 0xFE
SPAWNED_IDS = 0x40010000  # what `spawn_bnpc` gives a script here counts from this, as the server's actor IDs
DONE_SEQUENCES = (LOST_SEQUENCE, 0xFF)  # set by the server once a battle is over, not by the script
DEFAULT_TOLERANCE = 2.0
AFTER_LAST_EVENT = 30.0  # how long to keep simulating after retail's last event
AUTO_ATTACKS = {870, 871, 872, 873}  # not told to a director as landing
NO_TARGET = 0xE0000000  # an ActorCast's target when it's aimed at no one
PLACED_WITHIN = 1.0  # yalms: how near retail's spot a helper's cast must be put (`placed`)
POSITION_STEP = 0.5  # yalms: a fixture's positions keep a point where someone had moved this far
LANDS_AFTER = 0.5  # the server's EFFECT_RESULT_AFTER: when it tells the director an action landed
SETUP_CLOCK = -1000.0  # onSetup's time: before the opening, never compared


# --- making a fixture from a retail run -----------------------------------------------------------------------------

def _director_events(run: dict, kind: str) -> list[tuple[float, str]]:
    return [(e["S"], e["Text"]) for e in run.get("Events", []) if e.get("Kind") == kind]


def _talk_events(run: dict) -> list[tuple[float, str]]:
    """The battle talks: the run's own "battle talk" events (a Chronofoil battle has them), or, in a Kawari Recorder
    battle file (2.7 logs no such event), its DirectorPopupMessage packets (by its game version's opcode), read as
    chronofoil_battle does."""
    talks = _director_events(run, "battle talk")
    if talks or not run.get("Packets"):
        return talks
    opcodes = repo.server_opcodes("DirectorPopupMessage", run.get("GameVersion"))
    for packet in run["Packets"]:
        data = bytes.fromhex(packet.get("Hex", ""))
        if packet.get("Op") not in opcodes or len(data) < 28:
            continue
        npc_name, text, duration, icon = struct.unpack_from("<IIII", data, 12)
        talks.append((packet["S"], f"text {text} name {npc_name} icon {icon} {duration} ms"))
    return sorted(talks)


def _number_after(text: str, word: str) -> int | None:
    parts = text.split()
    try:
        return int(parts[parts.index(word) + 1], 0)
    except (ValueError, IndexError):
        return None


CONTROL_SET_BATTLE = 4
CONTROL_EVADED = 1543  # from a player whom an attack did nothing to: they had dodged (the Path Infernal's duty)
CONTROL_EOBJ_STATE = 106
# The server tells the director of an evaded attack half a second after it (`EFFECT_RESULT_AFTER`); retail's control
# came 0.9 s after it.
EVADED_HEARD_BEFORE = 0.4
# What stands in for the player who pulled an NPC (`info[layout].target`.)
PLAYER_ID = 0x10000001


def fixture_from_run(run: dict, quest_battle: int, source: str = "", with_positions: bool = False) -> dict:
    """A battle fixture from a battle run (`questkit chronofoil --battle`, or a Recorder battle file)."""
    # (The Recorder writes scene numbers signed: 60000 is -5536.)
    scenes = [(t, (_number_after(text, "scene") or 0) & 0xFFFF) for t, text in _director_events(run, "scene")]
    ends = [(t, (_number_after(text, "scene") or 0) & 0xFFFF) for t, text in _director_events(run, "scene end")]
    commence = next((t for t, n in scenes if n == SCENE_COMMENCE), None)
    if commence is None:
        # A quest's solo duty that is an InstanceContent (Cape Westwind, 5060) begins as a duty does: the director's
        # DutyCommence (ActorControlSelf 109 [director, 0x40000001, seconds]), no scene 60000.
        commence = next((control["S"] for control in run.get("Controls", [])
                         if control.get("Category") == CONTROL_DIRECTOR
                         and (control.get("Params") or [0, 0])[1] == DUTY_COMMENCE), None)
    if commence is None:
        raise ValueError("the run has no scene 60000 or DutyCommence (the fight starting); a Chronofoil battle "
                         "has one")

    def rel(t):
        return round(t - commence, 2)

    # The director's own scenes between the opening (the first scene) and the fight: how long each took.
    lead_in = {}
    for t, n in scenes[1:]:
        if t >= commence or n in (SCENE_COMMENCE, SCENE_COMPLETE):
            continue
        end = next((e for e, m in ends if m == n and e >= t), None)
        if end is not None:
            lead_in[str(n)] = round(end - t, 2)
    lead_in_start = next((t for t, n in scenes[1:] if str(n) in lead_in), None)

    actors = {k: a for k, a in run.get("Actors", {}).items() if a.get("Kind") == "battle npc" and a.get("LayoutId")}
    curves: dict[str, list] = {k: [] for k in actors}

    def percent(hp, max_hp):
        # A few HP left isn't 0 (In the Eyes of Gods and Men's boss stood at 1 of 9150 for 3 s, Bob's Chronofoil capture
        # 3c56e09f: rounded, it fell then.)
        # More than 1 HP isn't 0.1 % either, which is the floor the simulator takes for 1 HP: Cape Westwind's boss at
        # 32 of 24609 was still casting 2 s before he was at 1 (Bob's Chronofoil capture 667a68c5.)
        return max(round(100 * hp / max_hp, 1), 0.1 if hp == 1 else 0.2) if hp > 0 else 0.0

    for sample in run.get("Samples", []):
        key = str(sample.get("Id"))
        if key in curves and "Hp" in sample and actors[key].get("MaxHp"):
            pct = percent(sample["Hp"], actors[key]["MaxHp"])
            if not curves[key] or curves[key][-1][1] != pct:
                curves[key].append([rel(sample["S"]), pct])
    for action in run.get("Actions", []):  # each hit says its target's HP too
        for target in action.get("Targets", []):
            key = str(target.get("Id"))
            if key in curves and "Hp" in target and target.get("MaxHp"):
                curves[key].append([rel(action["S"]), percent(target["Hp"], target["MaxHp"])])

    # An ActorControl 2 with 2 (its status: dead) is when it fell, even when the killing blow's own HP never came: the
    # boss of Notorious Biggs stood at 25 HP (0.2 %) until it, 2.1 s before Defeated (Bob's Chronofoil capture
    # da424662 of 2026-11-12); a curve that stopped above 0 put its death at Defeated, 2 s late.
    for control in run.get("Controls", []):
        key = str(control.get("Id"))
        if key in curves and control.get("Category") == CONTROL_SET_STATUS and \
                (control.get("Params") or [None])[0] == STATUS_DEAD:
            curves[key].append([rel(control["S"]), 0.0])

    you = next((k for k, a in run.get("Actors", {}).items() if a.get("Kind") == "you" and a.get("MaxHp")), None)
    player: list = []
    if you is not None:
        max_hp = run["Actors"][you]["MaxHp"]
        # By time only, keeping the order of samples at the same moment (a hit's health comes after the one before.)
        points = sorted(([rel(s["S"]), round(100 * s["Hp"] / max_hp, 1)] for s in run.get("Samples", [])
                         if str(s.get("Id")) == you and "Hp" in s), key=lambda p: p[0])
        points = [p for p in points if p[0] >= 0] or points[-1:]
        for point in points:
            if not player or point[1] != player[-1][1]:
                player.append(point)

    npcs, events = {}, []
    # By when each was seen: a layout ID retail spawned twice (Trial by Wind's 4248510) is the first one's NPC, and the
    # second only a spawn event.
    for key, actor in sorted(actors.items(), key=lambda item: item[1]["Seen"]):
        curve = sorted(curves[key])
        before = [p for p in curve if p[0] < 0]
        curve = before[-1:] + [p for p in curve if p[0] >= 0]  # only how it stood when the fight started
        compact = []
        for point in curve:  # keep it small: only where the health changes
            if not compact or point[1] != compact[-1][1]:
                compact.append(point)
        spawn = rel(actor["Seen"])
        # When its health reached 0, which is when Kawari calls onActorDeath; retail's Defeated actor control comes
        # about 2 s later, after the death animation.
        death = rel(actor["Died"]) if "Died" in actor else None
        zero = next((p[0] for p in compact if p[1] <= 0), None)
        if zero is not None and (death is None or zero < death):
            death = zero
        if str(actor["LayoutId"]) in npcs:
            if spawn > 1.0:
                events.append([spawn, "spawn", actor["LayoutId"]])
            elif npcs[str(actor["LayoutId"])]["spawn"] is None:
                # Several of one layout ID there from the start (The Ultimate Weapon's last battle's four of base
                # 14697): how many, so a script bringing all of them out isn't taken to bring too many.
                first = npcs[str(actor["LayoutId"])]
                first["count"] = first.get("count", 1) + 1
            continue
        npcs[str(actor["LayoutId"])] = {
            "spawn": spawn if spawn > 1.0 else None,
            "death": death,
            "hp": compact,
        }
        # Its HP, so a script that looks at the number (Cape Westwind's boss stops at 1 HP, which a percentage can't
        # tell from 246) sees it; fixtures from before 2026-11-17 have none and give the percentage of 100.
        if actor.get("MaxHp"):
            npcs[str(actor["LayoutId"])]["max_hp"] = actor["MaxHp"]
        if spawn > 1.0:
            events.append([spawn, "spawn", actor["LayoutId"]])

    last_sequence = None
    sequences = _director_events(run, "sequence")
    for n, (t, text) in enumerate(sequences):
        sequence = _number_after(text, "sequence")
        # One set before the fight and replaced by the time it starts is the script's onSetup (Trial by Wind's
        # sequence 1, 0.4 s before scene 60000 and sequence 2.)
        # One set with a lead-in scene is the script's, at its time (The Lominsan Way's sequence 2.)
        in_lead_in = lead_in_start is not None and lead_in_start - 0.2 <= t < commence - 1.0
        replaced = t < commence and any(t < later <= commence for later, _ in sequences[n + 1:])
        if not in_lead_in and (t < commence - 1.0 or replaced) or sequence in DONE_SEQUENCES \
                or sequence == last_sequence:
            last_sequence = sequence if t >= commence - 1.0 else last_sequence
            continue
        last_sequence = sequence
        events.append([rel(t) if in_lead_in else max(rel(t), 0.0), "sequence", sequence])
    for t, text in _talk_events(run):
        events.append([rel(t), "talk", _number_after(text, "text")])
    won = next((t for t, n in scenes if n == SCENE_COMPLETE), None)
    if won is not None:
        events.append([rel(won), "won"])
    # What a Chronofoil run also has (`OPTIONAL_KINDS`): the NPCs' yells, the weather the battle forces, and you
    # being put somewhere else in the instance. Before the battle is won only: leaving has its own.
    for t, text in _director_events(run, "npc chat"):
        if _number_after(text, "NpcYell") is not None and rel(t) >= 0.0:
            events.append([rel(t), "yell", _number_after(text, "NpcYell")])
    for t, text in _director_events(run, "weather"):
        if _number_after(text, "forced") and rel(t) >= 0.0 and (won is None or t < won):
            events.append([rel(t), "weather", _number_after(text, "weather")])
    for t, _ in _director_events(run, "warp"):
        if rel(t) >= 0.0 and (won is None or t < won):
            events.append([rel(t), "warp"])
    events.sort(key=lambda event: event[0])

    # The NPCs' casts (ActorCast: "action N ..."), by layout ID.
    casts = []
    for event in run.get("Events", []):
        if event.get("Kind") != "cast":
            continue
        actor = actors.get(str(event.get("Id")))
        action = _number_after(event.get("Text", ""), "action")
        if actor is None or not actor.get("LayoutId") or action is None or rel(event["S"]) < 0:
            continue
        cast = [rel(event["S"]), actor["LayoutId"], action]
        text = event.get("Text", "")
        if _number_after(text, "on") == NO_TARGET and " at " in text:
            cast += [round(float(v), 2) for v in text.split(" at ", 1)[1].split(" facing", 1)[0].split(",")]
        casts.append(cast)
    # And their actions with no cast bar, which the server tells the script of too.
    instants = []
    began: dict[tuple, float] = {(layout, action): t for t, layout, action, *_ in casts}
    for action in run.get("Actions", []):
        actor = actors.get(str(action.get("Source")))
        if actor is None or rel(action["S"]) < 0 or action.get("Action") in AUTO_ATTACKS \
                or (actor["LayoutId"], action.get("Action")) in began:
            continue
        instants.append([rel(action["S"]), actor["LayoutId"], action["Action"]])

    # The NPCs' actions that landed on the player (an ActionEffect with the player among its targets and something
    # other than a miss on them), by layout ID.
    you = {k for k, a in run.get("Actors", {}).items() if a.get("Kind") == "you"}
    landed = []
    landed_npcs = []
    for action in run.get("Actions", []):
        actor = actors.get(str(action.get("Source")))
        if actor is None or rel(action["S"]) < 0:
            continue
        hit = sum(1 for target in action.get("Targets") or []
                  if str(target.get("Id")) in you and any(e and e[0] not in (0, 1) for e in target.get("Effects") or []))
        if hit and action.get("Action") not in AUTO_ATTACKS:
            landed.append([rel(action["S"]), actor["LayoutId"], action["Action"], hit])
        on_npcs = [actors[str(target.get("Id"))]["LayoutId"] for target in action.get("Targets") or []
                   if str(target.get("Id")) in actors and actors[str(target.get("Id"))].get("LayoutId")
                   and str(target.get("Id")) not in you
                   and any(e and e[0] not in (0, 1) for e in target.get("Effects") or [])]
        if on_npcs and action.get("Action") not in AUTO_ATTACKS:
            landed_npcs.append([rel(action["S"]), actor["LayoutId"], action["Action"], on_npcs])

    # Where the NPCs without a layout ID (a director's helpers) cast from, and with them where the player and the
    # NPCs stood (a script that places its helpers by where the player is: Cape Westwind's rows.)
    placed = []
    for event in run.get("Events", []):
        actor = run.get("Actors", {}).get(str(event.get("Id")))
        text = event.get("Text", "")
        if event.get("Kind") != "cast" or actor is None or actor.get("Kind") != "battle npc" or actor.get("LayoutId") \
                or " at " not in text or rel(event["S"]) < 0:
            continue
        action = _number_after(text, "action")
        # One cast on someone else says where they stand, not the helper (Cape Westwind's 28880, on the player from
        # 10 yalms off, was taken for a helper put on the player's spot.)
        on = _number_after(text, "on")
        if on not in (None, NO_TARGET, event.get("Id")):
            continue
        try:
            x, _, z = (float(v) for v in text.split(" at ", 1)[1].split(" facing", 1)[0].split(","))
        except ValueError:
            continue
        if action is not None:
            placed.append([rel(event["S"]), action, round(x, 2), round(z, 2)])
    positions: dict[str, list] = {}
    if placed or with_positions:
        whose = {k: str(a["LayoutId"]) for k, a in actors.items()}
        for key in you:
            whose[key] = "player"
        for sample in sorted((s for s in run.get("Samples", []) if "P" in s), key=lambda s: s["S"]):
            name = whose.get(str(sample.get("Id")))
            if name is None:
                continue
            path = positions.setdefault(name, [])
            x, y, z = (round(v, 2) for v in sample["P"])
            if not path or abs(path[-1][1] - x) + abs(path[-1][3] - z) >= POSITION_STEP:
                path.append([rel(sample["S"]), x, y, z])

    durations = {}
    for t, n in scenes:
        if n in (SCENE_COMMENCE, SCENE_COMPLETE) or t < commence:
            continue
        end = next((e for e, m in ends if m == n and e >= t), None)
        if end is not None:
            durations[str(n)] = round(end - t, 2)
    events.sort(key=lambda e: (e[0], e[1]))
    fixture = {"quest_battle": quest_battle, "source": source, "tolerance": DEFAULT_TOLERANCE, "npcs": npcs,
               "scenes": durations, "events": events}
    if lead_in:
        fixture["lead_in"] = lead_in
        fixture["lead_in_from"] = rel(lead_in_start)
    if player:
        fixture["player"] = player
    if casts:
        fixture["casts"] = casts
    if instants:
        fixture["instants"] = instants
    if landed:
        fixture["landed"] = landed
    if landed_npcs:
        fixture["landed_npcs"] = landed_npcs
    if placed:
        fixture["placed"] = placed
    if positions:
        fixture["positions"] = positions
    # The player's dodges (ActorControl 1543 `[0]` from them: an attack that did nothing to one who had dodged.)
    evaded = [rel(control["S"]) for control in run.get("Controls", [])
              if str(control.get("Id")) in you and control.get("Category") == CONTROL_EVADED
              and (control.get("Params") or [1])[0] == 0 and rel(control["S"]) >= 0]
    if evaded:
        fixture["evaded"] = evaded
    # The player's own actions the director hears of (their scripts' `effects:heard()`.)
    heard = heard_actions()
    used = [[rel(action["S"]), action["Action"]] for action in run.get("Actions", [])
            if str(action.get("Source")) in you and action.get("Action") in heard and rel(action["S"]) >= 0]
    if used:
        fixture["player_actions"] = used
    # What the client asked of the director (`chronofoil_battle`'s "client" events.)
    client = []
    for event in run.get("Events", []):
        text = event.get("Text", "")
        if event.get("Kind") != "client" or rel(event["S"]) < 0:
            continue
        if text.startswith("talk object"):
            client.append([rel(event["S"]), "gimmick", _number_after(text, "object")])
        elif text.startswith("walk in finished"):
            client.append([rel(event["S"]), "walk_in", _number_after(text, "finished")])
        elif text.startswith("director trigger"):
            client.append([rel(event["S"]), "trigger", _number_after(text, "trigger"),
                           _number_after(text, "argument")])
    if client:
        fixture["client"] = client
    # When each NPC took the fight up (ActorControl 4, SetBattle `[1]`): a script that waits for its boss to have
    # someone to go for (`info[layout].target`) sees it then, which can be before anything has hit it (The Ultimate
    # Weapon's last battle's boss, 5.4 s before the first hit in one run.)
    pulled = {}
    for control in run.get("Controls", []):
        actor = actors.get(str(control.get("Id"))) or actors.get(control.get("Id"))
        if actor and control.get("Category") == CONTROL_SET_BATTLE and (control.get("Params") or [0])[0] == 1 \
                and control["S"] >= commence:
            pulled.setdefault(str(actor["LayoutId"]), rel(control["S"]))
    if pulled:
        fixture["pulled"] = pulled
    return fixture


def heard_actions() -> set[int]:
    """The actions whose scripts tell the director (`effects:heard()`), by the number their file names end with."""
    found = set()
    for path in (repo.SCRIPTS / "actions").glob("*/*.lua"):
        number = path.stem.rsplit("_", 1)[-1]
        if number.isdigit() and "effects:heard()" in path.read_text():
            found.add(int(number))
    return found


def save(fixture: dict, path: Path | None = None) -> Path:
    path = path or BATTLES / f"{fixture['quest_battle']}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    npcs = ",\n".join(f'    "{k}": {json.dumps(v)}' for k, v in fixture["npcs"].items())
    events = ",\n".join(f"    {json.dumps(e)}" for e in fixture["events"])
    head = {k: v for k, v in fixture.items()
            if k not in ("npcs", "events", "positions", "casts", "instants", "gauge", "landed", "landed_npcs", "placed")}
    text = json.dumps(head, indent=2)[:-2] + f',\n  "npcs": {{\n{npcs}\n  }},\n  "events": [\n{events}\n  ]'
    if fixture.get("positions"):
        positions = ",\n".join(f'    "{k}": {json.dumps(v)}' for k, v in fixture["positions"].items())
        text += f',\n  "positions": {{\n{positions}\n  }}'
    if fixture.get("casts"):
        casts = ",\n".join(f"    {json.dumps(c)}" for c in fixture["casts"])
        text += f',\n  "casts": [\n{casts}\n  ]'
    for name in ("instants", "gauge"):
        if fixture.get(name):
            rows = ",\n".join(f"    {json.dumps(c)}" for c in fixture[name])
            text += f',\n  "{name}": [\n{rows}\n  ]'
    if fixture.get("landed"):
        landed = ",\n".join(f"    {json.dumps(c)}" for c in fixture["landed"])
        text += f',\n  "landed": [\n{landed}\n  ]'
    if fixture.get("landed_npcs"):
        landed = ",\n".join(f"    {json.dumps(c)}" for c in fixture["landed_npcs"])
        text += f',\n  "landed_npcs": [\n{landed}\n  ]'
    if fixture.get("placed"):
        placed = ",\n".join(f"    {json.dumps(c)}" for c in fixture["placed"])
        text += f',\n  "placed": [\n{placed}\n  ]'
    text += "\n}\n"
    json.loads(text)
    path.write_text(text)
    return path


# --- simulating -------------------------------------------------------------------------------------------------------

def _health_at(curve: list, t: float) -> float:
    if not curve or t <= curve[0][0]:
        return curve[0][1] if curve and t >= 0 else 100.0
    for (a, x), (b, y) in zip(curve, curve[1:]):
        if a <= t <= b:
            return x + (y - x) * (t - a) / (b - a) if b > a else y
    return curve[-1][1]


def _health_then(curve: list, t: float) -> float:
    """The last health seen at or before t: a player's health jumps (a hit, a potion), so it isn't interpolated."""
    value = 100.0
    for at, pct in curve:
        if at > t:
            break
        value = pct
    return value


def _position_then(path: list | None, t: float) -> tuple[float, float, float]:
    """Where someone was at t: their last recorded position (the origin without any.)"""
    position = (0.0, 0.0, 0.0)
    for at, x, y, z in path or []:
        if at > t:
            break
        position = (x, y, z)
    return position


def dropin_invisible() -> set[int]:
    """The drop-in battle NPCs that spawn unseen (INVISIBLE in the display flags retail spawned them with.)"""
    layouts = set()
    for path in DROPINS.glob("*.json"):
        try:
            data = json.loads(path.read_text())
        except json.JSONDecodeError:
            continue
        for layer in data.get("layers", []):
            for obj in layer.get("objects", []):
                if obj.get("data", {}).get("display_flags", 0) & INVISIBLE:
                    layouts.add(obj.get("layout_id"))
    return layouts


def dropin_layouts() -> set[int]:
    layouts = set()
    for path in DROPINS.glob("*.json"):
        try:
            data = json.loads(path.read_text())
        except json.JSONDecodeError:
            continue
        for layer in data.get("layers", []):
            for obj in layer.get("objects", []):
                layouts.add(obj.get("layout_id"))
    return layouts


@dataclass
class SimResult:
    quest_battle: int
    script: Path | None
    ok: bool = False
    problems: list[str] = field(default_factory=list)
    matched: list[tuple] = field(default_factory=list)  # (kind, value, retail time, script time)
    calls: list[tuple] = field(default_factory=list)  # (time, name, args)
    error: str | None = None


def simulate(fixture: dict, script: Path | None = None) -> SimResult:
    try:
        from lupa.lua54 import LuaRuntime
    except ImportError:
        return SimResult(fixture["quest_battle"], script, error="battle-sim needs lupa: pip install lupa")
    number = fixture["quest_battle"]
    script = script or QUEST_BATTLE_SCRIPTS / f"{number}.lua"
    result = SimResult(number, script)
    if not Path(script).exists():
        result.error = f"no script {script}"
        return result

    lua = LuaRuntime(unpack_returned_tuples=True)
    clock = [0.0]
    calls = result.calls

    layout_of: dict[int, int] = {}  # the actor IDs `spawn_bnpc` gave the script -> their layouts

    def log(name, *args):
        # (One of several from a layout, named by its actor ID, is its layout's to what's checked here.)
        args = [layout_of.get(a, a) if at == 0 and isinstance(a, int) else a for at, a in enumerate(args)]
        calls.append((clock[0], name, [dict(a.items()) if hasattr(a, "items") else a for a in args]))
        if name == "spawn_bnpc" and args:
            actor_id = SPAWNED_IDS + len(calls)
            layout_of[actor_id] = args[0]
            return actor_id
        return None

    lua.globals().LOG = log
    lua.execute((repo.SCRIPTS / "content" / "lib" / "Battle.lua").read_text())
    # (`director:now()` is the clock here, as the server's is its own: what `onTimer` is called with.)
    lua.globals().NOW = lambda: clock[0]
    director = lua.eval("""setmetatable({}, { __index = function(_, name)
        if name == "now" then
            return function() return NOW() end
        end
        return function(_, ...) return LOG(name, ...) end
    end })""")
    # What the script's first rolls give (`"random": [n, …]`: what retail drew, in the order the script asks), so a
    # run where retail's choice shows (The Ultimate Weapon's two sets of 29756 in either order) is replayed as it
    # went; past them, and without them, the rolls are the Lua state's own.
    rolls = list(fixture.get("random", []))
    lua_random = lua.globals().math.random
    lua.globals().math.random = lambda *args: rolls.pop(0) if rolls else lua_random(*args)
    try:
        lua.execute(Path(script).read_text())
    except Exception as error:  # Lua errors
        result.error = f"script error: {error}"
        return result
    g = lua.globals()
    contract.watch(lua, script, "battle", str(number), lambda: clock[0], lambda: calls)

    npcs = {int(k): v for k, v in fixture["npcs"].items()}
    positions = fixture.get("positions", {})
    spawned: dict[int, float] = {}  # layout -> when the script spawned it
    alive: set[int] = set()
    dead: set[int] = set()
    scenes_due: list[tuple[float, int]] = []
    seen_calls = 0
    # Spawned outside onUpdate: not in the next update's health yet (the server spawns them after that update.)
    not_yet: set[int] = set()
    end = max([e[0] for e in fixture["events"]] or [0]) + AFTER_LAST_EVENT
    # Kawari's onCommence comes as the opening ends: before the director's lead-in scenes, if retail had any.
    lead_in = fixture.get("lead_in", {})
    pooled = pool_of(fixture)
    # When retail's first lead-in scene began (`lead_in_from`), else as long before the fight as they took together
    # (fixtures made before 2026-11-08: The Lominsan Way's fight came as its scene 2 ended.)
    start = round(fixture.get("lead_in_from", -sum(lead_in.values())) * 2) / 2
    known = dropin_layouts()
    standing, _ = retail_line_up(fixture)  # the event NPCs retail had there, which a fixture's NPCs don't list
    cast_heard: set[tuple] = set()
    landed_heard: set[tuple] = set()
    eobjs: set[int] = set()  # the event objects the script brought out (spawn_eobj), by base
    talks_due = [list(talk) for talk in fixture.get("object_talks", [])]
    evades_due = list(fixture.get("evaded", []))
    used_due = [list(use) for use in fixture.get("player_actions", [])]
    client_due = [list(asked) for asked in fixture.get("client", [])]
    usable: set[int] = set()  # event objects the script has let be used (eobj_control 106 [0])
    walks = [0]  # walks the script has sent the player on, not yet ended
    bars_due: list[float] = []  # when the event actions the script started on an object talk end

    def lateness(layout: int, info: dict) -> float:
        """How much later than retail the script brought an NPC out, by which its health and its fall come later too.
        Under a second is the simulator's own half-second steps, not the script's doing: retail's clock then, or two
        falls a moment apart change places (Fool Me Twice, 63, 2026-12-27.)"""
        late = spawned[layout] - (info.get("spawn") or 0.0)
        return late if abs(late) >= LATE_FROM else 0.0

    def follow_calls(outside_update: bool = True):
        nonlocal seen_calls
        for t, name, args in calls[seen_calls:]:
            if name == "spawn_bnpc" and args and (args[0] not in spawned or int(args[0]) in pooled):
                layout = int(args[0])
                # Brought out before the fight (a lead-in): its health follows retail's from the fight's start.
                spawned[layout] = max(t, 0.0)
                alive.add(layout)
                if outside_update:
                    not_yet.add(layout)
                if layout == 0:
                    # A director's helper (BNpcBase 9020, no layout ID: Cape Westwind's twelve), which a run's NPCs
                    # don't list: nothing to match.
                    pass
                elif layout not in known:
                    result.problems.append(f"spawns {layout}, which no drop-in has")
                elif layout not in npcs and layout not in standing and not any(
                        other in npcs for other, root in pooled.items() if layout in pooled and root == pooled[layout]):
                    # (One of a pool counts as retail's when another of it is: retail drew one at random each time,
                    # Austerities of Wind's plumes.)
                    result.problems.append(f"spawns {layout} at {t:.1f} s, which retail never had")
            elif name == "despawn_bnpc" and args:
                alive.discard(int(args[0]))
            elif name == "spawn_eobj" and args:
                eobjs.add(int(args[0]))
            elif name == "eobj_control" and len(args) >= 3 and int(args[1]) == CONTROL_EOBJ_STATE:
                state = list(args[2].values())[:1] if isinstance(args[2], dict) else []
                (usable.add if state == [0] else usable.discard)(int(args[0]))
            elif name == "walk_in_event":
                walks[0] += 1
            elif name == "play_cutscene":
                # A duty's cutscene is the director's scene 3 (Cape Westwind's before its last part.)
                scenes_due.append((t + fixture.get("scenes", {}).get(str(CUTSCENE_SCENE), 1.0), CUTSCENE_SCENE))
            elif name == "play_scene" and args:
                scene = int(args[0])
                took = lead_in.get(str(scene)) if t < 0 else None
                scenes_due.append((t + (took or fixture.get("scenes", {}).get(str(scene), 1.0)), scene))
        seen_calls = len(calls)

    try:
        # Before the opening cutscene (onSetup): not compared, retail's sequence 1 comes then too.
        clock[0] = SETUP_CLOCK
        if g.onSetup is not None:
            g.onSetup(director)
        clock[0] = start
        g.onCommence(director)
        follow_calls()
        t = start
        player_fell = [False]
        while t <= end:
            clock[0] = t
            for due in [d for d in scenes_due if d[0] <= t]:
                scenes_due.remove(due)
                if g.onSceneFinished is not None:
                    g.onSceneFinished(director, due[1])
            follow_calls()
            # Casts, by retail's clock counted from when the script spawned the caster.
            for cast in fixture.get("casts", []) + fixture.get("instants", []):
                at, layout, action, *aimed = cast
                if layout not in alive or (at, layout, action) in cast_heard:
                    continue
                info = npcs.get(layout) or {}
                if t >= at + lateness(layout, info):
                    cast_heard.add((at, layout, action))
                    if g.onActorCast is not None:
                        g.onActorCast(director, layout, action, 0, *aimed)
                    follow_calls()
            # What landed on the player, half a second after the action as the server tells the director.
            for hit in fixture.get("landed", []):
                at, layout, action, players = hit
                if layout not in alive or (at, layout, action) in landed_heard:
                    continue
                info = npcs.get(layout) or {}
                if t >= at + LANDS_AFTER + lateness(layout, info):
                    landed_heard.add((at, layout, action))
                    if g.onActionLanded is not None:
                        g.onActionLanded(director, layout, action, players)
                    follow_calls()
            for hit in fixture.get("landed_npcs", []):
                at, layout, action, on = hit
                if layout not in alive or ("npcs", at, layout, action) in landed_heard:
                    continue
                info = npcs.get(layout) or {}
                if t >= at + LANDS_AFTER + lateness(layout, info):
                    landed_heard.add(("npcs", at, layout, action))
                    if g.onActionLandedOnNpcs is not None:
                        g.onActionLandedOnNpcs(director, layout, action, lua.table(*on), 0)
                    follow_calls()
            # The player's own actions the director hears of.
            for due in [d for d in used_due if d[0] <= t]:
                used_due.remove(due)
                if g.onPlayerAction is not None:
                    g.onPlayerAction(director, PLAYER_ID, due[1])
                follow_calls()
            # The player's dodges, and what the client asked of the director, in retail's order.
            for due in [d for d in evades_due if d - EVADED_HEARD_BEFORE <= t]:
                evades_due.remove(due)
                if g.onActionEvaded is not None:
                    g.onActionEvaded(director, 0, 0, 0, PLAYER_ID)
                follow_calls()
            while client_due and client_due[0][0] <= t:
                kind, value = client_due[0][1], client_due[0][2]
                if kind == "gimmick" and value in usable:
                    if g.onGimmickAccessor is not None:
                        g.onGimmickAccessor(director, PLAYER_ID, value, lua.table_from([]))
                elif kind == "walk_in" and walks[0] > 0:
                    walks[0] -= 1
                    if g.onWalkInFinished is not None:
                        g.onWalkInFinished(director, PLAYER_ID, value)
                elif kind == "trigger":
                    if g.onDirectorTrigger is not None:
                        g.onDirectorTrigger(director, PLAYER_ID, value, client_due[0][3], 0, 0)
                else:
                    break
                client_due.pop(0)
                follow_calls()
            # The player talking to an object the script brought out, and the event action it answered with.
            for talk in [d for d in talks_due if d[0] <= t and d[1] in eobjs]:
                talks_due.remove(talk)
                before = len(calls)
                if g.onObjectTalk is not None:
                    g.onObjectTalk(director, 1, 2, talk[1])
                if any(name == "event_action" for _, name, _ in calls[before:]):
                    bars_due.append(t + talk[2])
                follow_calls()
            for due in [d for d in bars_due if d <= t]:
                bars_due.remove(due)
                if g.onEventActionCast is not None:
                    g.onEventActionCast(director, 1, 2)
                follow_calls()
            # Deaths, by retail's clock counted from when the script spawned each one.
            # (In the order they fell, each at its own time on the director's clock, as the server's are: what waits for
            # the next look at who's down, Battle:atNextLook, goes by it.)
            falls = []
            for layout in sorted(alive):
                info = npcs.get(layout)
                if info is None or info.get("death") is None or layout in pooled:
                    continue
                falls.append((info["death"] + lateness(layout, info), layout))
            for fell, layout in sorted(fall for fall in falls if t >= fall[0]):
                if layout not in alive:
                    continue
                alive.discard(layout)
                dead.add(layout)
                clock[0] = max(fell, t - TICK + TIMER) if t > 0 else t
                if g.onActorDeath is not None:
                    g.onActorDeath(director, layout, None)
                follow_calls()
                clock[0] = t
            health, info_table = {}, {}
            for layout in alive - not_yet:
                spec = npcs.get(layout)
                offset = lateness(layout, spec or {})
                # `"npc_health": "held"`: an NPC's health only changes when it's hit, so it holds between samples
                # (a run where the player stopped attacking for a while); otherwise it's interpolated.
                at = _health_then if fixture.get("npc_health") == "held" else _health_at
                pct = at(spec["hp"], t - offset) if spec else 100.0
                health[layout] = max(pct, 0.1)
                x, y, z = _position_then(positions.get(str(layout)), t - offset)
                max_hp = (spec or {}).get("max_hp")
                if max_hp:
                    # A health of 0.1 % or less is the floor the fixture keeps (1 HP of a boss that doesn't fall.)
                    hp = 1 if 0 < pct <= 0.1 else round(pct * max_hp / 100)
                else:
                    hp, max_hp = pct, 100
                entry = {"hp": hp, "max_hp": max_hp, "x": x, "y": y, "z": z}
                pulled = (fixture.get("pulled") or {}).get(str(layout))
                if pulled is not None and t - offset >= pulled:
                    entry["target"] = PLAYER_ID
                info_table[layout] = lua.table_from(entry)
            player_pct = _health_then(fixture["player"], t) if fixture.get("player") else 100.0
            # The player falling, as the server tells the director (a lost run: Like Mother, Like Daughter's kept
            # spawning after retail's run had ended.)
            if player_pct <= 0 and not player_fell[0]:
                player_fell[0] = True
                if g.onPlayerDeath is not None:
                    g.onPlayerDeath(director)
                follow_calls()
            x, y, z = _position_then(positions.get("player"), t)
            # (With an ID, as the server's has: a script that gives the player a status needs one.)
            info_table["player"] = lua.table_from({"id": PLAYER_ID, "hp": player_pct, "max_hp": 100, "x": x, "y": y,
                                                   "z": z})
            gauge = [values for at, values in fixture.get("gauge", []) if at <= t]
            if gauge:
                info_table["player"]["gauge"] = lua.table_from(gauge[-1])
            g.onUpdate(director, lua.table_from(health), player_pct, lua.table_from(info_table))
            not_yet.clear()
            follow_calls(outside_update=False)
            # The director's timer between updates (`onTimer`, every TIMER; the server's `director_timer_tick`.)
            if g.onTimer is not None:
                for step in range(1, round(TICK / TIMER)):
                    clock[0] = round(t + step * TIMER, 2)
                    g.onTimer(director, clock[0])
                    follow_calls()
            t = round(t + TICK, 2)
    except Exception as error:  # Lua errors
        result.error = f"script error at {clock[0]:.1f} s: {str(error).strip().splitlines()[0]}"
        return result

    result.problems += spawn_problems(fixture, calls)
    result.problems += line_up_problems(fixture, calls)
    result.problems += compare(fixture, calls, result)
    result.problems += placed_problems(fixture, calls)
    result.problems += point_problems(calls)
    result.ok = not result.problems
    return result


def pool_of(fixture: dict) -> dict[int, int]:
    """Each pooled layout's pool, by its first layout (see `pools`.)"""
    pools = {}
    for pool in fixture.get("pools", []):
        for layout in pool:
            pools[int(layout)] = int(pool[0])
    return pools


RETAIL_SPAWNS = repo.ROOT / "tools" / "questkit" / "retail_spawns.json"
EVENT_NPC = 3
EVENT_OBJECT = 7


def retail_line_up(fixture: dict, registry: dict | None = None) -> tuple[dict[int, int], dict[int, int]]:
    """What every retail run of this battle's territory had that a fixture made from one run's battle NPCs doesn't
    say (`retail_spawns.json`, from every capture): the event NPCs standing there (layout -> ENpcBase), and the battle
    NPCs that never moved or acted (layout -> how many runs). Only those seen in as many runs as the fixture's own
    NPCs, so someone who is there in some runs only isn't asked for.

    Every Little Thing She Does Is Magitek (quest battle 64) passed with neither: its two event NPCs had no one
    standing for them, and its reaper, which retail never moved, walked up to the boss as a tank (Bob's mark of
    2026-11-14)."""
    if registry is None:
        registry = json.loads(RETAIL_SPAWNS.read_text()) if RETAIL_SPAWNS.exists() else {}
    mine = set(fixture.get("npcs", {}))
    zone = max(registry.values(), key=lambda spots: len(mine & set(spots)), default={})
    runs = max((zone[layout]["visits"] for layout in mine & set(zone)), default=0)
    if not runs:
        return {}, {}
    standing = {int(layout): entry["base"] for layout, entry in zone.items()
                if entry.get("kind") == EVENT_NPC and entry["visits"] >= runs}
    still = {int(layout): entry["visits"] for layout, entry in zone.items()
             if entry.get("kind") != EVENT_NPC and entry["visits"] >= runs
             and entry.get("moved") is False and entry.get("acted") is False}
    return standing, still


def line_up_problems(fixture: dict, calls: list[tuple], registry: dict | None = None,
                     invisible: set[int] | None = None) -> list[str]:
    """The script against `retail_line_up`: every event NPC brought out, every battle NPC that never moved or acted
    held (`director:hold_bnpc`, which a role's `still = true` does) and not let go."""
    standing, still = retail_line_up(fixture, registry)
    out = {int(args[0]) for _, name, args in calls if name == "spawn_bnpc" and args}
    held: set[int] = set()
    for _, name, args in calls:
        if name == "hold_bnpc" and args and args[0] is not None:
            if len(args) > 1 and args[1] is False:
                held.discard(int(args[0]))
            else:
                held.add(int(args[0]))
    problems = []
    # Someone who only comes later (the registry's `late`: as a cutscene ends, say) isn't asked of a run that may not
    # have got there: one that was lost.
    registry = registry if registry is not None else (
        json.loads(RETAIL_SPAWNS.read_text()) if RETAIL_SPAWNS.exists() else {})
    late = {int(layout) for spots in registry.values() for layout, entry in spots.items() if entry.get("late")}
    won = any(event[1] == "won" for event in fixture.get("events", []))
    for layout, base in sorted(standing.items()):
        if layout not in out and (won or layout not in late):
            problems.append(f"retail had event NPC {layout} (ENpcBase {base}) standing there in every run: the "
                            "script never brings it out")
    for layout, runs in sorted(still.items()):
        if layout in out and layout not in held:
            problems.append(f"retail's {layout} never moved or acted ({runs} runs): the script doesn't hold it "
                            "(director:hold_bnpc, or `still = true` in its role)")
    # An NPC that spawns unseen (its drop-in's display flags) has to be brought into view: Escape from Castrum
    # Centri's three field generators never were, so nothing could bring the vanguards' shields down.
    unseen = dropin_invisible() if invisible is None else invisible
    shown = {int(args[0]) for _, name, args in calls if name == "appear_bnpc" and args}
    for layout in sorted(unseen & out - shown):
        problems.append(f"{layout} spawns unseen (INVISIBLE in its drop-in's display flags) and the script never "
                        "brings it into view (director:appear_bnpc)")
    # The battle's own event objects (the registry's kind 7), brought out as retail's SpawnObject had them: with
    # their event state and second argument. Escape from Castrum Centri's two by the bound Scions weren't at all
    # (Bob's mark of 2026-11-14.)
    mine = set(fixture.get("npcs", {}))
    zone = max(registry.values(), key=lambda spots: len(mine & set(spots)), default={})
    runs = max((zone[layout]["visits"] for layout in mine & set(zone)), default=0)
    brought = {int(args[0]): list(args[1:]) for _, name, args in calls if name == "spawn_eobj" and args}
    for layout, entry in sorted(zone.items()):
        if entry.get("kind") != EVENT_OBJECT or not runs:
            continue
        if entry.get("late"):
            # One that comes during the battle: asked for as retail's, if the script brings it out.
            if entry["base"] not in brought:
                continue
        elif entry["visits"] < runs:
            continue
        args = brought.get(entry["base"])
        if args is None:
            problems.append(f"retail had event object {layout} (EObj {entry['base']}) there in every run: the script "
                            "never brings it out (director:spawn_eobj)")
            continue
        args2 = args[1] if len(args) > 1 else None
        state = args[2] if len(args) > 2 else None
        if (args2 or 0) != entry["args2"] or (state or 0) != entry["state"]:
            problems.append(f"retail's event object {layout} (EObj {entry['base']}) came with event state "
                            f"{entry['state']} and second argument {entry['args2']}: the script's spawn_eobj gives "
                            f"{state} and {args2}")
    return problems


def point_problems(calls: list[tuple]) -> list[str]:
    """Ways given to `sweep_bnpc_path` that the server can't read: it takes each point by place (`{ x, y, z }`), not by
    name. The Crimson Duelist's went through here and failed on the server (`contract_tests`, 2026-12-27.)"""
    problems = []
    for t, name, args in calls:
        if name != "sweep_bnpc_path" or len(args) < 2:
            continue
        way = args[1]
        points = list(way.values()) if isinstance(way, dict) else []
        if not points or any(point[at] is None for point in points for at in (1, 2, 3)):
            problems.append(f"sweep_bnpc_path of {args[0]} at {t:.1f} s: its points aren't {{ x, y, z }} by place")
    return problems


def spawn_problems(fixture: dict, calls: list[tuple]) -> list[str]:
    """Who the script brings out against retail's line-up: everyone retail had from the start (the timed events only
    cover later arrivals), and nobody more often than retail (Like Mother, Like Daughter's first wave, written the wrong
    way round, brought the three conjurers out a second time as enemies and never the 1683s, and passed: Bob's bundle
    20261101-221536.)"""
    problems = []
    pooled = pool_of(fixture)  # a pool's spawns are counted together, under its first layout
    script_count: dict[int, int] = {}
    # onSetup's spawns count too: they're out before the opening cutscene, as retail's first line-up (The Rematch's 39,
    # quest battle 23, fighting in the background from the start.)
    for t, name, args in calls:
        if name == "spawn_bnpc" and args and t >= SETUP_CLOCK:
            layout = pooled.get(int(args[0]), int(args[0]))
            script_count[layout] = script_count.get(layout, 0) + 1
    retail_count: dict[int, int] = {}
    for layout, info in fixture["npcs"].items():
        if info.get("spawn") is None:
            retail_count[int(layout)] = info.get("count", 1)
    for event in fixture["events"]:
        if event[1] == "spawn":
            layout = pooled.get(event[2], event[2])
            retail_count[layout] = retail_count.get(layout, 0) + 1
    for layout in sorted(retail_count):
        if fixture["npcs"].get(str(layout), {}).get("spawn", 0) is None and layout not in script_count:
            problems.append(f"retail had {layout} from the start: the script never brings it out")
    for layout, count in sorted(script_count.items()):
        if layout in retail_count and count > retail_count[layout]:
            problems.append(f"brings {layout} out {count} times, retail {retail_count[layout]}")
    return problems


def script_placed(calls: list[tuple]) -> list[list]:
    """The actions the script had an NPC use from where it had just put it: `[t, action, x, z]`."""
    at: dict = {}
    aimed: dict = {}
    placed = []
    for t, name, args in calls:
        if name == "warp_bnpc" and len(args) >= 4:
            at[args[0]] = (float(args[1]), float(args[3]))
        elif name == "aim_action" and len(args) >= 5:
            # A cast aimed at a point (a charge's lane, a leap) is placed there, as retail's ActorCast names it.
            aimed[(args[0], int(args[1]))] = (float(args[2]), float(args[4]))
        elif name == "actor_use_action" and len(args) >= 2 and args[0] in at:
            placed.append([t, int(args[1]), *aimed.get((args[0], int(args[1])), at[args[0]])])
    return placed


def placed_problems(fixture: dict, calls: list[tuple]) -> list[str]:
    """Holds the script to where retail's helpers cast from (`placed`): each of retail's, in order, to one of the
    script's of that action within the tolerance and `PLACED_WITHIN` yalms; and nothing of those actions besides."""
    if not fixture.get("placed"):
        return []
    tolerance = fixture.get("tolerance", DEFAULT_TOLERANCE)
    actions = {entry[1] for entry in fixture["placed"]}
    mine = [entry for entry in script_placed(calls) if entry[1] in actions]
    used = [False] * len(mine)
    problems = []
    for t, action, x, z in fixture["placed"]:
        near = [i for i, other in enumerate(mine)
                if not used[i] and other[1] == action and abs(other[0] - t) <= tolerance]
        found = next((i for i in near if abs(mine[i][2] - x) <= PLACED_WITHIN and abs(mine[i][3] - z) <= PLACED_WITHIN),
                     None)
        if found is not None:
            used[found] = True
        elif near:
            other = mine[near[0]]
            used[near[0]] = True
            problems.append(f"action {action} at {t:.1f} s: retail's from ({x:.1f}, {z:.1f}), the script's from "
                            f"({other[2]:.1f}, {other[3]:.1f})")
        else:
            problems.append(f"action {action} from ({x:.1f}, {z:.1f}) at {t:.1f} s on retail: the script never did it")
    for i, other in enumerate(mine):
        if not used[i]:
            problems.append(f"action {other[1]} from ({other[2]:.1f}, {other[3]:.1f}) at {other[0]:.1f} s: retail "
                            "didn't")
    return problems


def script_events(calls: list[tuple]) -> list[list]:
    events = []
    for t, name, args in calls:
        if t <= SETUP_CLOCK:
            continue
        if name == "set_sequence" and args and args[0] not in DONE_SEQUENCES:
            events.append([t, "sequence", int(args[0])])
        elif name == "set_sequence" and args and args[0] == LOST_SEQUENCE \
                and not any(e[1] == "lost" for e in events):
            # The script losing the battle ("Duty Failed"): held to a fixture that has a "lost" event (`compare`.)
            events.append([t, "lost"])
        elif name == "battle_talk" and len(args) >= 3:
            events.append([t, "talk", int(args[2])])
        elif name == "spawn_bnpc" and args:
            events.append([t, "spawn", int(args[0])])
        elif name == "complete_quest_battle" and not (len(args) >= 6 and args[5] is False):
            # "won" is "Duty Complete" (scene 60001), which a battle won without the fanfare doesn't play.
            events.append([t, "won"])
        elif name == "yell" and len(args) >= 2:
            events.append([t, "yell", int(args[1])])
        elif name == "set_weather" and len(args) >= 3 and args[2]:
            events.append([t, "weather", int(args[0])])
        elif name == "warp_players":
            events.append([t, "warp"])
    return events


def compare(fixture: dict, calls: list[tuple], result: SimResult) -> list[str]:
    """Matches retail's events to the script's: the same kind and value, in order, within the tolerance."""
    tolerance = fixture.get("tolerance", DEFAULT_TOLERANCE)
    pooled = pool_of(fixture)
    # A pool's spawns are one kind of event (see `pools`.)
    # (The event NPCs standing by aren't in a fixture's events: `line_up_problems` holds the script to them.)
    standing, _ = retail_line_up(fixture)
    mine = [[e[0], e[1], pooled.get(e[2], e[2])] if e[1] == "spawn" else e for e in script_events(calls)
            if not (e[1] == "spawn" and e[2] in standing)]
    initial = {int(k) for k, v in fixture["npcs"].items() if v.get("spawn") is None}
    mine = [e for e in mine if not (e[1] == "spawn" and e[2] in initial and e[0] <= 0.0)]
    # Kinds a fixture has only when its run could tell (`OPTIONAL_KINDS`): the script is held to each where the
    # fixture has any of it. (When the script lost it: a retail run's own end isn't one of its events, so the
    # fixtures made from lost runs don't say.)
    for kind in OPTIONAL_KINDS:
        if not any(event[1] == kind for event in fixture["events"]):
            mine = [e for e in mine if e[1] != kind]
    # What a fixture says its script isn't held to (`unscripted`: `{kind: [values]}`): retail's and the script's of
    # those are both left out.
    unscripted = {(kind, value) for kind, values in fixture.get("unscripted", {}).items() for value in values}
    mine = [e for e in mine if (e[1], e[2] if len(e) > 2 else None) not in unscripted]
    used = [False] * len(mine)
    problems = []
    for event in fixture["events"]:
        if (event[1], event[2] if len(event) > 2 else None) in unscripted:
            continue
        t, kind = event[0], event[1]
        value = event[2] if len(event) > 2 else None
        if kind == "spawn":
            value = pooled.get(value, value)
        found = None
        for i, other in enumerate(mine):
            if not used[i] and other[1] == kind and (other[2] if len(other) > 2 else None) == value:
                found = i
                break
        label = f"{kind} {value}" if value is not None else kind
        if found is None:
            problems.append(f"{label} at {t:.1f} s on retail: the script never did it")
            continue
        used[found] = True
        result.matched.append((kind, value, t, mine[found][0]))
        # A fixture can allow one event more slack (`tolerances`, by label) where the runs disagree.
        if abs(mine[found][0] - t) > fixture.get("tolerances", {}).get(label, tolerance):
            problems.append(f"{label}: {mine[found][0]:.1f} s, retail {t:.1f} s")
    for i, other in enumerate(mine):
        if not used[i]:
            label = f"{other[1]} {other[2]}" if len(other) > 2 else other[1]
            problems.append(f"{label} at {other[0]:.1f} s: retail didn't")
    return problems


def all_fixtures() -> list[Path]:
    return sorted(BATTLES.glob("*.json"), key=lambda p: int(p.stem) if p.stem.isdigit() else 0)


def run_all(numbers: list[int] | None = None) -> list[SimResult]:
    results = []
    for path in all_fixtures():
        fixture = json.loads(path.read_text())
        if numbers and fixture["quest_battle"] not in numbers:
            continue
        results.append(simulate(fixture))
    return results


def format_results(results: list[SimResult], verbose: bool = False) -> str:
    lines = []
    for result in results:
        if result.error:
            lines.append(f"FAIL quest battle {result.quest_battle}: {result.error}")
            continue
        status = "ok  " if result.ok else "FAIL"
        lines.append(f"{status} quest battle {result.quest_battle}: {len(result.matched)} events matched retail"
                     + ("" if result.ok else f", {len(result.problems)} problems"))
        for problem in result.problems:
            lines.append(f"       {problem}")
        if verbose:
            for kind, value, retail, mine in result.matched:
                label = f"{kind} {value}" if value is not None else kind
                lines.append(f"       {label:20} retail {retail:7.1f} s   script {mine:7.1f} s   ({mine - retail:+.1f})")
    passed = sum(1 for r in results if r.ok)
    lines.append(f"{passed} of {len(results)} quest battles match retail")
    return "\n".join(lines)
