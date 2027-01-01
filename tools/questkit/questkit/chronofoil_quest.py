"""What a quest did on retail, read from Chronofoil captures: every talk, scene (flags, parameters, how the client
answered it), quest update, notice, and what else the server did while the quest's event was open (zone changes,
aetheryte and unlock packets).

Chronofoil keeps every packet, so it sees what Kawari Recorder's quest log can't: talks that change nothing (agreeing
to a quest battle), the scene numbers and flags, whether the client answered a scene as a yield or a return, and the
packets around them. The packet layouts are Kawari's (core/src/ipc/zone):

* StartTalkEvent (client): actor u64, handler u32 @8. For event NPCs and objects the client spawned itself the actor
  is their layout ID.
* EventStart: actor u64, handler u32 @8, event type u8 @12 (1 talk, 15 entering a zone), flags u8 @13, argument u32
  @16.
* EventScene2/4/8/16/32/64/128/255: actor u64, handler u32 @8, scene u16 @12, flags u32 @16, u32 @20, parameter
  count u8 @24, parameters u32 from @28.
* EventReturnHandler* / EventYieldHandler* (client): handler u32, scene u16 @4, error code (or yield ID) u8 @6,
  result count u8 @7, results i32 from @8.
* EventResume* (server, the answer to a yield the scene goes on after): handler u32, scene u16 @4, resume ID u8 @6,
  parameter count u8 @7, parameters u32 from @8 (the Grand Companies' enlistment: 230, [1].)
* EventNotice*: handler u32, notice u8 @4, argument count u8 @5, arguments u32 from @8.
* EventLogMessage*: handler u32, LogMessage u32 @4, parameter count u8 @8, parameters u32 from @12. An item an event
  gives is LogMessage 750 [item] with handler 0 (the open event's: `obtain_item`); the quest's own lines carry its
  handler (1082's LOGMESSAGE0 after each piece, captures d1c46dff and 898dd0b9.)
* Mount (from and to the player, u16 mount), ActorControl 930 PlayDismountAnimation from the player: a mount the
  event puts them on or takes them off (Every Little Thing She Does Is Magitek's reaper, captures da424662 and
  d1c46dff.)
* AcceptQuest / FinishQuest: quest u16. UpdateQuest: quest u16 @4, sequence u8 @6, variables @14..20.
* PrepareZoning: territory u16 @4. ActorControlSelf: category u32, then u32 parameters (509 LearnTeleport: aetheryte;
  41 ToggleUnlock: UnlockLink).

Captures carry other players and chat; only these numbers come out of them.
"""

from __future__ import annotations

import math
import struct
from dataclasses import dataclass, field

from .chronofoil import Names

QUEST_HANDLER_BASE = 0x10000
EVENT_TALK = 1
EVENT_ENTER_TERRITORY = 15
LEARN_TELEPORT = 509
TOGGLE_UNLOCK = 41
PLAY_DISMOUNT = 930  # ActorControl PlayDismountAnimation
LOG_MESSAGE_ITEM_OBTAINED = 750  # EventLogMessage: an item an event gave (Kawari's obtain_event_item)
UNLOCK_MINION = 271  # a minion given (Companion): Midgardsormr by The Rising Chorus (a65853e2)
UNLOCK_INSTANCE_CONTENT = 131  # a duty unlocked (InstanceContent), e.g. Sastasha by It's Probably Pirates
# A zone change this soon after the quest's event finished still belongs to it (joining a quest battle: EventFinish,
# then PrepareZoning 0.1 s later.)
AFTER_FINISH = 1.0
# A quest change this soon after a battle NPC's death is that kill's (retail sends the update with the death's
# ActorControl Defeated, the same moment: Bob's Chronofoil captures of 2026-11-05, That Weight's five sprites.)
KILL_WINDOW = 0.5
# Battle NPCs brought out this soon after a kill's quest change, with no event open, are the quest's next wave (The
# Gift of Eternity's ENEMY6 and 7, 0.26 s after the second kill of sequence 2: Bob's Chronofoil capture b38956c9.)
KILL_SPAWN_WINDOW = 1.0
DEFEATED = 6  # ActorControl category
EVENT_ACTION = 3  # ActorControl category: a progress bar starts (1, the EventAction row)
SCENE_REJECTED = 140  # ActorControlSelf: the answer to a scene of an event already ended
HAND_IN = 2005  # the trade window's container
SPAWN_NPC_COMMON = 16  # SpawnNpc's own fields before CommonSpawn (BNpcBase, BNpcName, layout ID at + 48)


@dataclass
class Event:
    t: float
    zone: int | None
    kind: str  # talk, start, scene, answer, accept, update, notice, item, log, trade, mount, dismount, finish_quest, finish, zone, aetheryte, unlock
    data: dict = field(default_factory=dict)


def _u32s(data: bytes, offset: int, count: int, signed=False) -> list[int]:
    count = max(0, min(count, (len(data) - offset) // 4))
    return list(struct.unpack_from(("<%di" if signed else "<%dI") % count, data, offset)) if count else []


def quest_events(captures, tables: dict, quests=None) -> dict[int, list[Event]]:
    """Each quest's events, in order, across the captures. `quests`: only these quest numbers."""
    wanted = None if quests is None else {QUEST_HANDLER_BASE + q for q in quests}
    flows: dict[int, list[Event]] = {}

    for capture in captures:
        names = Names(tables, capture.game_version)
        zone = None
        open_events: list[int] = []  # quest handlers with an open event, newest last
        finished: dict[int, float] = {}  # handler -> when its event last finished
        battle_npcs: dict[int, tuple[int, int, int]] = {}  # actor -> (BNpcBase, layout ID, BNpcName), from its SpawnNpc
        last_death: tuple[float, int, int, int] | None = None  # (when, base, layout, name) of the latest battle NPC's death
        last_kill: tuple[float, int] | None = None  # (when, handler) of the latest quest change by a kill
        moving: Event | None = None  # the quest's zone change waiting for its ZoneInit (or ActorSetPos)
        arriving: Event | None = None  # one that arrived, waiting for the client's rotation
        handing = False  # something from the bags put in the trade window since the event began

        def add(handler: int, t: float, kind: str, **data) -> Event | None:
            if handler < QUEST_HANDLER_BASE or handler >= QUEST_HANDLER_BASE + 0x10000:
                return None
            if wanted is not None and handler not in wanted:
                return None
            event = Event(t, zone, kind, data)
            flows.setdefault(handler - QUEST_HANDLER_BASE, []).append(event)
            return event

        def current(t: float) -> int | None:
            """The quest whose event is open (or just finished), for packets that don't name one."""
            if open_events:
                return open_events[-1]
            recent = [(when, h) for h, when in finished.items() if t - when <= AFTER_FINISH]
            return max(recent)[1] if recent else None

        for segment in capture.segments(protocols=("zone",)):
            name = names.name(segment)
            d = segment.data
            t = segment.t
            try:
                if segment.dir == "out" and name in ("ZoneInit", "InitZone"):
                    zone = struct.unpack_from("<H", d, 2)[0]
                    open_events.clear()
                    if moving is not None and len(d) >= 116:
                        # Where the quest's zone change put the player: ZoneInit's pop range (at 12) and position (at
                        # 104); the rotation is the client's first position update's.
                        moving.data["pop_range"] = struct.unpack_from("<I", d, 12)[0]
                        moving.data["arrival"] = [round(v, 2) for v in struct.unpack_from("<fff", d, 104)]
                        arriving = moving
                    moving = None
                elif name == "ActorSetPos" and segment.dir == "out" and segment.src == segment.dst \
                        and moving is not None and len(d) >= 20:
                    # Moved within the zone (PrepareZoning to the same territory): retail's ActorSetPos, the quantized
                    # rotation at 0 and the position at 8. The player's own: an NPC's can come between the two (a FATE
                    # enemy's went back 0.1 s before Bob's move in quest 4779, capture 2e60b331.)
                    rotation = struct.unpack_from("<H", d, 0)[0] / 65535 * 2 * math.pi - math.pi
                    moving.data["arrival"] = [round(v, 2) for v in struct.unpack_from("<fff", d, 8)] + \
                        [round(rotation, 3)]
                    moving = None
                elif name == "UpdatePositionHandler" and segment.dir == "in" and arriving is not None \
                        and len(d) >= 4:
                    arriving.data["arrival"].append(round(struct.unpack_from("<f", d, 0)[0], 3))
                    arriving = None
                elif name == "StartTalkEvent" and segment.dir == "in":
                    actor, handler = struct.unpack_from("<II", d, 0)[0], struct.unpack_from("<I", d, 8)[0]
                    add(handler, t, "talk", actor=actor)
                    handing = False
                elif name == "ItemOperation" and segment.dir == "in" and len(d) >= 36:
                    handing = handing or struct.unpack_from("<I", d, 32)[0] == HAND_IN
                elif name == "NpcTradeTaken" and segment.dir == "out" and open_events:
                    # What a trade handed over is taken: something from the bags, or the quest's own key items.
                    add(open_events[-1], t, "trade", taken="bags" if handing else "key")
                    handing = False
                elif name == "EventStart":
                    handler = struct.unpack_from("<I", d, 8)[0]
                    if QUEST_HANDLER_BASE <= handler < QUEST_HANDLER_BASE + 0x10000:
                        if handler in open_events:
                            open_events.remove(handler)
                        open_events.append(handler)
                    actor = struct.unpack_from("<I", d, 0)[0]
                    # On a battle NPC (a key item's target): its BNpcBase, its actor ID being this run's alone.
                    extra = {"base": battle_npcs[actor][0]} if actor in battle_npcs else {}
                    add(handler, t, "start", actor=actor, type=d[12], flags=d[13],
                        arg=struct.unpack_from("<I", d, 16)[0], **extra)
                elif name.startswith("EventScene") and len(d) >= 28:
                    handler = struct.unpack_from("<I", d, 8)[0]
                    add(handler, t, "scene", scene=struct.unpack_from("<H", d, 12)[0],
                        flags=struct.unpack_from("<I", d, 16)[0], params=_u32s(d, 28, d[24]))
                elif name.startswith(("EventReturnHandler", "EventYieldHandler")) and segment.dir == "in":
                    handler = struct.unpack_from("<I", d, 0)[0]
                    add(handler, t, "answer", scene=struct.unpack_from("<H", d, 4)[0],
                        yielded=name.startswith("EventYield"), code=d[6], results=_u32s(d, 8, d[7], signed=True))
                elif name.startswith("EventResume") and segment.dir == "out" and len(d) >= 8:
                    handler = struct.unpack_from("<I", d, 0)[0]
                    add(handler, t, "resume", scene=struct.unpack_from("<H", d, 4)[0], id=d[6],
                        params=_u32s(d, 8, d[7]))
                elif name.startswith("EventNotice"):
                    handler = struct.unpack_from("<I", d, 0)[0]
                    add(handler, t, "notice", notice=d[4], args=_u32s(d, 8, d[5]))
                elif name.startswith("EventLogMessage") and segment.dir == "out" and len(d) >= 12:
                    handler, message = struct.unpack_from("<II", d, 0)
                    params = _u32s(d, 12, d[8])
                    if handler == 0 and message == LOG_MESSAGE_ITEM_OBTAINED and params and open_events:
                        add(open_events[-1], t, "item", item=params[0], quantity=params[1] if len(params) > 1 else 1)
                    else:
                        add(handler, t, "log", message=message, params=params)
                elif name == "QuestActiveList" and segment.dir == "out":
                    # A quest already under way as the capture begins (accepted in an earlier session): where it
                    # stood, for the fixture's `from`. Without it the first step recorded read as the quest's offer:
                    # Beauty Is Only Scalp Deep (1210) was transcribed with its second NPC accepting it and its
                    # issuer answering nothing (Bob, 2026-12-15). 30 of 16 bytes: quest u16, sequence u8, the six
                    # variables at 10.
                    for i in range(0, min(len(d), 30 * 16) - 15, 16):
                        active, sequence = struct.unpack_from("<HB", d, i)
                        if active and sequence and not flows.get(active):
                            add(QUEST_HANDLER_BASE + active, t, "active", sequence=sequence,
                                vars=d[i + 10:i + 16].hex())
                elif name == "AcceptQuest" and any(d[4:8]):
                    pass  # the main scenario quest underway, told at login or as another was done: nothing's taken
                elif name == "AcceptQuest":
                    add(QUEST_HANDLER_BASE + struct.unpack_from("<H", d, 0)[0], t, "accept")
                elif name == "FinishQuest":
                    add(QUEST_HANDLER_BASE + struct.unpack_from("<H", d, 0)[0], t, "finish_quest")
                elif name == "UpdateQuest":
                    extra = {}
                    # Changed by a kill: the battle NPC that died just before (an open-world monster counted by its
                    # BNpcBase, or one the quest spawned.)
                    if last_death is not None and 0 <= t - last_death[0] <= KILL_WINDOW:
                        extra["killed"] = [last_death[1], last_death[2]]
                        extra["killed_name"] = last_death[3]
                        last_kill = (t, QUEST_HANDLER_BASE + struct.unpack_from("<H", d, 4)[0])
                    add(QUEST_HANDLER_BASE + struct.unpack_from("<H", d, 4)[0], t, "update", sequence=d[6],
                        vars=d[14:20].hex(), **extra)
                elif name == "SpawnNpc" and segment.dir == "out" and len(d) >= SPAWN_NPC_COMMON + 60:
                    base, npc_name, layout = struct.unpack_from("<III", d, SPAWN_NPC_COMMON + 48)
                    battle_npcs[segment.src] = (base, layout, npc_name)
                    # Brought out while a quest's event is open (or just after): the quest may have spawned it.
                    handler = current(t)
                    if handler is not None:
                        add(handler, t, "spawn", base=base, layout=layout)
                    elif last_kill is not None and 0 <= t - last_kill[0] <= KILL_SPAWN_WINDOW:
                        # Or just after a kill counted: the next wave.
                        add(last_kill[1], t, "spawn", base=base, layout=layout, after_kill=True)
                elif name in ("ActorControl", "ActorControlSelf") and segment.dir == "out" and len(d) >= 2 \
                        and struct.unpack_from("<H", d, 0)[0] == DEFEATED and segment.src in battle_npcs:
                    last_death = (t, *battle_npcs[segment.src])
                elif name == "EventFinish":
                    handler = struct.unpack_from("<I", d, 0)[0]
                    add(handler, t, "finish")
                    if handler in open_events:
                        open_events.remove(handler)
                        finished[handler] = t
                elif name == "PrepareZoning" and segment.dir == "out":
                    handler = current(t)
                    if handler is not None:
                        moving = add(handler, t, "zone", territory=struct.unpack_from("<H", d, 4)[0] & 0x7FFF)
                elif name == "Mount" and segment.dir == "out" and open_events and segment.src == segment.dst \
                        and len(d) >= 2 and struct.unpack_from("<H", d, 0)[0]:
                    # The player put on a mount by the event (1005's reaper: the Mount packet as scene 9 ends.)
                    add(open_events[-1], t, "mount", mount=struct.unpack_from("<H", d, 0)[0])
                elif name == "ActorControl" and segment.dir == "out" and open_events and segment.src == segment.dst \
                        and len(d) >= 4 and struct.unpack_from("<H", d, 0)[0] == PLAY_DISMOUNT:
                    # And taken off (PlayDismountAnimation from the player: 1005's reaper at scene 27's yield.)
                    add(open_events[-1], t, "dismount", dismount=1)
                elif name in ("ActorControl", "ActorControlSelf", "ActorControlTarget") and segment.dir == "out" \
                        and open_events and struct.unpack_from("<II", d, 0) == (EVENT_ACTION, 1):
                    # A progress bar (ActorControlTarget 3 EventAction: 1, the EventAction row) during the event.
                    add(open_events[-1], t, "bar", action=struct.unpack_from("<I", d, 8)[0])
                elif name == "ActorControlSelf" and segment.dir == "out" and len(d) >= 16 \
                        and struct.unpack_from("<I", d, 0)[0] == SCENE_REJECTED:
                    # The client's answer to a scene of an event the server had already ended (a hit on the player
                    # mid-scene): ActorControlSelf 140 [handler, scene, 1] (Bob's Chronofoil captures 18cc0a29 and
                    # 06fceab1, 2026-12-09.)
                    handler, scene = struct.unpack_from("<II", d, 4)
                    add(handler, t, "rejected", scene=scene)
                elif name == "ActorControlSelf" and segment.dir == "out" and open_events:
                    category, first = struct.unpack_from("<II", d, 0)
                    if category == LEARN_TELEPORT:
                        add(open_events[-1], t, "aetheryte", aetheryte=first)
                    elif category == TOGGLE_UNLOCK:
                        add(open_events[-1], t, "unlock", unlock=first)
                    elif category == UNLOCK_INSTANCE_CONTENT:
                        add(open_events[-1], t, "content", content=first)
                    elif category == UNLOCK_MINION and len(d) >= 12 and struct.unpack_from("<I", d, 8)[0] == 1:
                        add(open_events[-1], t, "minion", minion=first)
            except struct.error:
                continue
    return flows


def object_bases(captures, tables: dict) -> dict[int, int]:
    """Entity and layout IDs to BNpcBase / EObj base IDs, from the server's spawns in the captures (objects the server
    spawns itself; event NPCs the client spawns come from Kawari Recorder's world.json instead.)"""
    bases: dict[int, int] = {}
    for capture in captures:
        names = Names(tables, capture.game_version)
        for segment in capture.segments(protocols=("zone",)):
            if segment.dir != "out":
                continue
            name = names.name(segment)
            d = segment.data
            try:
                if name == "SpawnObject" and len(d) >= 24:
                    # SpawnObject: spawn index u8, kind u8, flags, u8, base ID u32 @4, entity ID u32 @8, layout ID @12
                    base, entity, layout = struct.unpack_from("<III", d, 4)
                    bases.setdefault(entity, base)
                    if layout:
                        bases.setdefault(layout, base)
            except struct.error:
                continue
    return bases


def describe(events: list[Event]) -> str:
    """A readable list of a quest's events (questkit chronofoil --quest)."""
    lines = []
    t0 = events[0].t if events else 0
    for e in events:
        d = dict(e.data)
        if "flags" in d and e.kind == "scene":
            d["flags"] = hex(d["flags"])
        detail = " ".join(f"{k} {v}" for k, v in d.items())
        lines.append(f"{e.t - t0:9.2f}  z{e.zone}  {e.kind:12} {detail}")
    return "\n".join(lines)
