"""Runs a fork quest script outside the server, the way the world server runs it, to test it against what retail does.

What it copies from the server (servers/world/src/events/lua.rs, lua/player.rs, zone_connection/quest.rs):
* every event gets a new Lua state: the scene flags, Global.lua, the Quest sheet's parameters, the script, then
  EVENT_ID and BASE_ID;
* the script works on a copy of the player's quests: sequence and variable changes show up in the copy straight
  away, but accepting a quest doesn't until the event's tasks have run;
* the tasks a callback queued (scenes, sequence and variable changes, notices...) run in order once it returns, and
  accepting a quest starts it at sequence 255 until the script sets one;
* the client's side is played automatically: every scene returns [1, 0] (accepted / handed over / the first
  reward) with error code 0 unless the step gives other results (a list, or {"results": [...], "error": n} for a
  scene that answers through its error code, like The Gridanian Envoy's gangplanks; "yield": true sends it to
  onYield, as the client does for some scenes, where the script handles the two apart; a yield the script answers
  with `resume_event` (or `name_companion`, which the server resumes with 1) gets the scene's "after" answer next,
  and the resume's parameters must be retail's "resume"; "yield_id" is the yield's ID, 0 if not given),
  and an event action's progress
  bar always completes. The error code is the script's `player.scene_error_code`, as on the server. A fixture made
  from Chronofoil gives every scene retail's own answer instead (its "scenes" list);
* every scene the script plays (number, flags, parameters) and what it does outside the quest (zone changes, quest
  battles, aetherytes, unlocks: "effects") is kept, for replay to compare with retail.

Needs lupa (pip install lupa) for Lua 5.4, which the server uses too.
"""

from __future__ import annotations

import copy
import json
from pathlib import Path
from dataclasses import dataclass, field

from . import contract, repo

try:
    from lupa.lua54 import LuaRuntime
except ImportError:  # pragma: no cover - reported by the commands that need it
    LuaRuntime = None

DEFAULT_RESULTS = [1, 0]
MAX_CALLBACKS = 64


class HarnessError(Exception):
    pass


@dataclass
class Quest:
    """A quest as the server keeps it."""

    sequence: int
    variables: list[int] = field(default_factory=lambda: [0] * 6)

    def hex(self) -> str:
        return bytes(self.variables).hex()


@dataclass
class World:
    """Everything the harness keeps between events for one player."""

    quests: dict[int, Quest] = field(default_factory=dict)
    completed: set[int] = field(default_factory=set)
    spawned: list[int] = field(default_factory=list)
    aetherytes: set[int] = field(default_factory=set)
    battle: tuple | None = None  # (quest battle, territory) while one is joined
    mounted: int = 0  # the Mount a script put the player on (`player:mount`), 0 when off
    log: list[str] = field(default_factory=list)


class Task:
    def __init__(self, kind: str, *args):
        self.kind = kind
        self.args = args

    def __repr__(self):
        return f"{self.kind}{self.args}"


def _values(table) -> list:
    if table is None:
        return []
    try:
        values = [table[i] for i in range(1, len(table) + 1)]
    except TypeError:
        return list(table.values())
    if not values and hasattr(table, "items"):
        # A table with names (a position's x, y and z): its entries, not its (empty) list.
        keyed = {str(k): v for k, v in table.items()}
        if keyed:
            return keyed
    return values


# The calls that take what a trade handed over (a fixture's "trade_taken"): each sends retail's NpcTradeTaken.
TRADES = {"take_handed_in_items": "bags", "npc_trade_taken": "key"}
MOVES = ("change_territory", "change_territory_pop_range", "move_to_pop_range")
# A yield the client makes to be taken off whatever they ride before the scene goes on; the server answers it (Bob's and
# Connor's Chronofoil captures: 5 of 5 mounted got PlayDismountAnimation then EventResume, the one on foot the resume.)
DISMOUNT_YIELD = 232
QUEST_TRAVEL = repo.ROOT / "resources" / "data" / "quest_travel.json"


QUEST_SIDE_TALKS = repo.ROOT / "resources" / "data" / "quest_side_talks.json"


def _quest_travel() -> dict:
    return json.loads(QUEST_TRAVEL.read_text()) if QUEST_TRAVEL.exists() else {}


def _quest_side_talks() -> dict:
    return json.loads(QUEST_SIDE_TALKS.read_text()) if QUEST_SIDE_TALKS.exists() else {}


def _lua_value(lua, value):
    """A JSON value as the server's `to_value` makes it: lists as sequences, objects as tables with string keys."""
    if isinstance(value, list):
        return lua.table_from([_lua_value(lua, v) for v in value])
    if isinstance(value, dict):
        return lua.table_from({k: _lua_value(lua, v) for k, v in value.items()})
    return value


def _plain(value):
    """A Lua value as JSON's: a table as a dict, numbers rounded as the scripts write them."""
    if hasattr(value, "items"):
        return {str(k): _plain(v) for k, v in value.items()}
    if isinstance(value, float):
        return round(value, 3)
    return value


def _effect(task: Task, territory: int | None = None) -> dict | None:
    """What a task does outside the quest, in a fixture's "effects" terms: a zone change (to a quest battle too), an
    aetheryte attuned, an unlock, a mount the player is put on or taken off. `territory` is where the step happens (its fixture's `territory`): moving the player
    to a pop range there (`move_to_pop_range`) is retail's PrepareZoning to the same territory."""
    if task.kind == "call" and task.args and task.args[0] == "move_to_pop_range" and territory is not None:
        return {"zone": int(territory)}
    if task.kind == "call" and task.args and task.args[0] == "dismount":
        return {"dismount": 1}
    if task.kind == "join_battle":
        return {"zone": int(task.args[1])}
    if task.kind == "aetheryte":
        return {"aetheryte": int(task.args[0])}
    if task.kind == "call" and len(task.args) >= 2:
        name, first = task.args[0], task.args[1]
        if name in ("change_territory", "change_territory_pop_range"):
            return {"zone": int(first)}
        if name == "unlock":
            return {"unlock": int(first)}
        if name == "mount":
            return {"mount": int(first)}
        if name == "unlock_content":
            return {"content": int(first)}
        if name == "unlock_minion":
            return {"minion": int(first)}
    return None


class FakePlayer:
    """What a script's `player` is: reads come from the copy, writes become tasks."""

    def __init__(self, harness: "Harness"):
        self._h = harness
        self.position = harness.lua.table_from({"x": 0.0, "y": 0.0, "z": 0.0})
        self.rotation = 0.0
        self.scene_error_code = 0

    # Reads, from the copy -----------------------------------------------------------------------------------------
    def get_quest_sequence(self, quest):
        q = self._h.copy.quests.get(self._h.quest_number(quest))
        return None if q is None else q.sequence

    def get_quest_var(self, quest, index):
        q = self._h.copy.quests.get(self._h.quest_number(quest))
        if q is None or not 0 <= index < 6:
            return 0
        return q.variables[index]

    def has_quest(self, quest):
        # The server takes the quest's number (a u16), not its event ID: has_quest(EVENT_ID) is an error there, which
        # left the Mini Cactpot broker's talk stuck (Bob's bundle 20261030-010939.)
        if not 0 <= quest <= 0xFFFF:
            raise ValueError(f"has_quest({quest}): the server takes a quest number (0-65535), not an event ID")
        number = self._h.quest_number(quest)
        return number in self._h.copy.quests or number in self._h.copy.completed

    def has_aetheryte(self, aetheryte):
        return aetheryte in self._h.copy.aetherytes

    # Writes, as tasks ---------------------------------------------------------------------------------------------
    def set_quest_var(self, quest, index, value):
        if not 0 <= value <= 255:
            raise HarnessError(f"set_quest_var({index}, {value}): a variable is one byte")
        q = self._h.copy.quests.get(self._h.quest_number(quest))
        if q is not None and 0 <= index < 6:
            q.variables[index] = value
        self._h.tasks.append(Task("var", self._h.quest_number(quest), index, value))

    def quest_sequence(self, quest, sequence):
        q = self._h.copy.quests.get(self._h.quest_number(quest))
        if q is not None:
            q.sequence = sequence
        self._h.tasks.append(Task("sequence", self._h.quest_number(quest), sequence))

    def accept_quest(self, quest, sequence=None):
        self._h.tasks.append(Task("accept", self._h.quest_number(quest)))

    def finish_quest(self, quest, item=None):
        self._h.tasks.append(Task("finish", self._h.quest_number(quest), item or 0))

    def cancel_quest(self, quest):
        self._h.tasks.append(Task("cancel", self._h.quest_number(quest)))

    def play_scene(self, scene, flags=0, params=None):
        self._h.tasks.append(Task("scene", int(scene), int(flags), _values(params)))

    def finish_event(self):
        self._h.tasks.append(Task("finish_event"))

    def event_unanswered(self):
        """As the server's: whether the script has only ended the event so far; the end is taken back when so."""
        unanswered = all(task.kind == "finish_event" for task in self._h.tasks)
        if unanswered:
            del self._h.tasks[:]
        return unanswered

    def event_action(self, action):
        self._h.tasks.append(Task("event_action", action))

    def event_notice(self, handler, notice, args=None):
        values = _values(args)
        if len(values) > 4:
            raise HarnessError(f"event_notice with {len(values)} arguments: the server refuses more than 4")
        if int(handler) != repo.QUEST_HANDLER_BASE + self._h.quest:
            # Another event's notice (the aetheryte's, while attuning inside a quest): not the quest's progress.
            self._h.tasks.append(Task("other_notice", int(handler), int(notice), [int(v) for v in values]))
            return
        self._h.tasks.append(Task("notice", int(notice), [int(v) for v in values]))

    def spawn_quest_bnpc(self, layout):
        self._h.tasks.append(Task("spawn", layout))

    # A quest's effect on the player (the server's `LuaPlayer::quest_effect`, kept between events.)
    def start_quest_effect(self, quest, mount=None):
        self._h.quest_effect = int(quest)

    def end_quest_effect(self, quest):
        if self._h.quest_effect == int(quest):
            self._h.quest_effect = None

    def has_quest_effect(self, quest):
        return self._h.quest_effect == int(quest)

    # A quest's escort (the server's `LuaPlayer::quest_escort`, kept between events): out from `spawn_quest_escort`
    # until it falls (a kill of its layout) or is sent away; each ambush once for each escort.
    def spawn_quest_escort(self, layout, lines=None):
        self._h.escort = (int(layout), set())
        self._h.tasks.append(Task("spawn", layout))

    def escort_out(self):
        return self._h.escort is not None

    def escort_within(self, yalms):
        # (A replay's escort is by the player whenever it's out.)
        return self._h.escort is not None

    def escort_ambush(self, ambush):
        if self._h.escort is None or int(ambush) in self._h.escort[1]:
            return False
        self._h.escort[1].add(int(ambush))
        return True

    def dismiss_quest_escort(self):
        self._h.escort = None
        self._h.tasks.append(Task("call", "dismiss_quest_escort", ()))

    def join_quest_battle(self, battle, territory):
        self._h.tasks.append(Task("join_battle", battle, territory))

    def unlock_aetheryte(self, on, aetheryte):
        self._h.tasks.append(Task("aetheryte", aetheryte))

    def __getattr__(self, name):
        if name.startswith("_"):
            raise AttributeError(name)

        # Anything else the server offers: recorded, does nothing here.
        def call(*args):
            if args and args[0] is self:
                args = args[1:]
            self._h.tasks.append(Task("call", name, *[_values(a) if hasattr(a, "values") else a for a in args]))
            return None

        return call


class FakeGameData:
    """What a script's `GAME_DATA` is: only what the fixture knows of the game's data (its "game"), nothing else."""

    def __init__(self, harness: "Harness"):
        self._h = harness

    def emote_spelled_by(self, *args):
        """The emote a quest text's capitals spell (`GameData::emote_spelled_by`): the fixture's
        "game": {"emote_spelled_by": {key: emote}}, nil for a line it doesn't give (as for one that spells none)."""
        return self._h.game.get("emote_spelled_by", {}).get(str(args[-1]))

    def __getattr__(self, name):
        if name.startswith("_"):
            raise AttributeError(name)
        raise HarnessError(f"GAME_DATA:{name} isn't simulated")


class Harness:
    """One player and one quest script."""

    def __init__(self, script_path, quest: int, params: dict[str, int], world: World | None = None):
        if LuaRuntime is None:
            raise HarnessError("questkit's replay needs lupa: pip install lupa")
        self.script_path = script_path
        self.quest = quest
        self.params = params
        # The step's progress bar is broken off (a fixture's `"interrupted": true`: moving, a hit or paralysis on
        # retail), so the server ends the event instead of calling onEventActionCast.
        self.interrupt_bar = False
        # The server ended the event while its scene was showing (a fixture's `"ended": true`: a hit on the player
        # mid-scene on retail), so the scene with no answer in the fixture is the last thing that happens.
        self.event_ended = False
        self.world = world or World()
        self._flags = repo.scene_flags()
        self._global = (repo.SCRIPTS / "Global.lua").read_text()
        self._source = Path(script_path).read_text()
        self.lua = None
        self.copy = World()
        self.tasks: list[Task] = []
        # The quest whose effect the player is under (`start_quest_effect`.)
        self.quest_effect: int | None = None
        self.escort: tuple[int, set] | None = None
        # The enemies ranges brought out that still stand: layout ID to range (the server's `LuaPlayer::quest_bnpcs_out`.)
        self.bnpcs_out: dict[int, int] = {}
        self.territory: int | None = None  # where the current step happens, when its fixture says
        # What the fixture knows of the game's data, for `GAME_DATA` (its "game").
        self.game: dict = {}
        # The numbers `math.random` gives in the current step, in order (the step's "random": what retail rolled).
        # A script that rolls without them fails: its replay would differ from run to run.
        self.random: list[int] = []

    def quest_number(self, value) -> int:
        value = int(value)
        return value - repo.QUEST_HANDLER_BASE if value >= repo.QUEST_HANDLER_BASE else value

    # One event ------------------------------------------------------------------------------------------------------
    def _new_state(self, base_id: int | None):
        lua = LuaRuntime(unpack_returned_tuples=True)
        globals_ = lua.globals()
        for name, value in self._flags.items():
            globals_[name] = value
        lua.execute(self._global)
        for name, value in self.params.items():
            globals_[name] = value
        lua.execute(self._source)
        globals_.EVENT_ID = repo.QUEST_HANDLER_BASE + self.quest
        # As the server does (`events/lua.rs`): the quest's side talks, played by SideTalk.lua when its script is
        # silent, then the quest's rides, answered by Travel.lua before either.
        side = _quest_side_talks().get(str(self.quest))
        if side:
            globals_.QUEST_SIDE_TALKS = _lua_value(lua, side)
            lua.execute((repo.QUEST_SCRIPTS / "SideTalk.lua").read_text())
        travel = _quest_travel().get(str(self.quest))
        if travel:
            globals_.QUEST_TRAVEL = _lua_value(lua, travel)
            lua.execute((repo.QUEST_SCRIPTS / "Travel.lua").read_text())
        if base_id is not None:
            globals_.BASE_ID = base_id
        globals_.GAME_DATA = FakeGameData(self)
        globals_.math.random = self._random
        self.lua = lua
        self.player = FakePlayer(self)
        contract.watch(lua, self.script_path, "quest", str(self.quest), lambda: 0.0, lambda: self.tasks,
                       self._contract_state,
                       {**self.params, "EVENT_ID": globals_.EVENT_ID, **({} if base_id is None else {"BASE_ID": base_id})})
        return globals_

    def _contract_state(self) -> dict:
        """What the server's own `LuaPlayer` is told before a hook (`contract.py`.)"""
        return {"quests": {str(number): [quest.sequence, list(quest.variables)]
                           for number, quest in self.copy.quests.items()},
                "completed": sorted(self.copy.completed), "error": int(self.player.scene_error_code or 0),
                "aetherytes": sorted(self.copy.aetherytes),
                "escort": [self.escort[0], sorted(self.escort[1])] if self.escort else None}

    def _random(self, *args):
        if not self.random:
            raise HarnessError("the script rolled a random number: the step needs \"random\": [what retail rolled]")
        return self.random.pop(0)

    def _call(self, name: str, *args) -> list[Task]:
        """Calls one of the script's callbacks with a fresh copy of the player, then runs what it queued."""
        function = self.lua.globals()[name]
        if function is None:
            raise HarnessError(f"the script has no {name}")
        self.copy = copy.deepcopy(self.world)
        self.tasks = []
        function(*args)
        tasks = self.tasks
        self._apply(tasks)
        return tasks

    def _apply(self, tasks: list[Task]):
        world = self.world
        for task in tasks:
            kind = task.kind
            if kind == "accept":
                world.quests[task.args[0]] = Quest(0xFF)
                world.log.append(f"accept {task.args[0]}")
            elif kind == "sequence":
                quest = world.quests.get(task.args[0])
                if quest is None:
                    raise HarnessError(f"quest_sequence({task.args[1]}) on a quest that isn't active")
                quest.sequence = task.args[1]
            elif kind == "var":
                quest = world.quests.get(task.args[0])
                if quest is None:
                    raise HarnessError(f"set_quest_var on a quest that isn't active")
                quest.variables[task.args[1]] = task.args[2]
            elif kind == "finish":
                world.quests.pop(task.args[0], None)
                world.completed.add(task.args[0])
                world.log.append(f"finish {task.args[0]} item {task.args[1]}")
            elif kind == "cancel":
                world.quests.pop(task.args[0], None)
            elif kind == "spawn":
                world.spawned.append(task.args[0])
            elif kind == "aetheryte":
                world.aetherytes.add(task.args[0])
            elif kind == "join_battle":
                world.battle = (task.args[0], task.args[1])
            elif kind == "call" and task.args and task.args[0] == "mount":
                world.mounted = int(task.args[1])
            elif kind == "call" and task.args and task.args[0] == "dismount":
                world.mounted = 0

    def _drive(self, first: list[Task], results: dict, trace: list) -> dict:
        """Plays the client's side of an event until the script finishes it."""
        outcome = {"notices": [], "scenes": [], "played": [], "effects": [], "finished": False, "calls": [],
                   "spawned": []}
        pending = list(first)
        callbacks = 0
        # A fixture's "scenes" (what retail played, in order): each scene takes the client's answer from the first
        # unused entry with its number.
        unused = list(results) if isinstance(results, list) else None
        nested = False
        # The scene entry last answered with a yield, which the script may resume (`resume_event`.)
        yielded_entry = None
        while True:
            scene = None
            action = False
            resumed = None
            for task in pending:
                trace.append(repr(task))
                if task.kind == "notice":
                    outcome["notices"].append([task.args[0], task.args[1]])
                elif task.kind == "scene":
                    scene = task.args[0]
                    outcome["scenes"].append(scene)
                    # A scene after start_event is the nested event's (the cities' openings), not the quest's.
                    if not nested:
                        outcome["played"].append({"scene": scene, "flags": task.args[1], "params": task.args[2]})
                elif task.kind == "event_action":
                    action = True
                elif task.kind == "finish_event":
                    outcome["finished"] = True
                elif task.kind == "spawn":
                    outcome["spawned"].append(task.args[0])
                elif task.kind in ("call", "join_battle"):
                    outcome["calls"].append(task.kind if task.kind != "call" else task.args[0])
                    # The items it gives and the quest's log lines, in order (a fixture's "items" and "logs".)
                    # Where the player was moved, as the script called it (`questkit travel` reads these.)
                    if task.kind == "call" and task.args[0] in MOVES:
                        outcome.setdefault("moves", []).append([task.args[0]] + [_plain(a) for a in task.args[1:]])
                    if task.kind == "call" and task.args[0] in TRADES:
                        outcome["trade_taken"] = "twice" if "trade_taken" in outcome else TRADES[task.args[0]]
                    if task.kind == "call" and task.args[0] == "obtain_item":
                        outcome.setdefault("items", []).append([task.args[1], task.args[2]])
                    elif task.kind == "call" and task.args[0] == "event_log_message":
                        outcome.setdefault("logs", []).append([task.args[2], list(task.args[3] or [])])
                    if task.kind == "call" and task.args[0] == "resume_event":
                        resumed = task.args
                    elif task.kind == "call" and task.args[0] == "name_companion":
                        # The server takes the name and resumes the yield with 1 (`ZoneConnection::name_companion`.)
                        resumed = (task.args[0], task.args[1], task.args[2], [1])
                    nested = nested or (task.kind == "call" and task.args[0] == "start_event")
                effect = _effect(task, self.territory)
                if effect is not None:
                    outcome["effects"].append(effect)
            if outcome["finished"] and (scene is not None or action):
                raise HarnessError("the script played something after finishing the event")
            callbacks += 1
            if callbacks > MAX_CALLBACKS:
                raise HarnessError("the event never ends (more than 64 callbacks)")
            if resumed is not None and scene is None:
                # The yield answered: the scene goes on, and the client answers it again.
                entry = yielded_entry if isinstance(yielded_entry, dict) else {}
                wanted = entry.get("resume")
                given = list(resumed[3]) if len(resumed) > 3 and resumed[3] is not None else []
                if wanted is not None and list(wanted) != given:
                    raise HarnessError(f"resumed scene {resumed[1]} with {given}, retail with {wanted}")
                after = entry.get("after", {"results": DEFAULT_RESULTS})
                yielded_entry = None
                self.player.scene_error_code = after.get("error", 0)
                table = self.lua.table(*after.get("results", DEFAULT_RESULTS))
                if self.lua.globals().onReturn is not None and not after.get("yield", False):
                    pending = self._call("onReturn", resumed[1], table, self.player)
                else:
                    pending = self._call("onYield", resumed[1], 0, table, self.player)
                callbacks += 1
                continue
            if scene is not None:
                if unused is not None:
                    entry = next((e for e in unused if e.get("scene") == scene), None)
                    if entry is not None:
                        unused.remove(entry)
                    if self.event_ended and isinstance(entry, dict) and "results" not in entry:
                        outcome["finished"] = True
                        outcome["ended"] = True
                        return outcome
                    values = entry if entry is not None else DEFAULT_RESULTS
                else:
                    values = results.get(str(scene), results.get(scene, DEFAULT_RESULTS))
                error = 0
                yielded = False
                yield_id = 0
                if isinstance(values, dict):
                    error = values.get("error", 0)
                    yielded = values.get("yield", False)
                    yield_id = values.get("yield_id", 0)
                    values = values.get("results", DEFAULT_RESULTS)
                self.player.scene_error_code = error
                table = self.lua.table(*values)
                if yielded and yield_id == DISMOUNT_YIELD:
                    # The server's, not the script's (`events/lua.rs`): off the mount if riding, then the scene
                    # resumed with nothing, as retail answered every yield 232.
                    if self.world.mounted:
                        self.world.mounted = 0
                        outcome["effects"].append({"dismount": 1})
                    yielded_from = entry if unused is not None and isinstance(entry, dict) else {}
                    after = yielded_from.get("after", {"results": DEFAULT_RESULTS})
                    self.player.scene_error_code = after.get("error", 0)
                    table = self.lua.table(*after.get("results", DEFAULT_RESULTS))
                    if self.lua.globals().onReturn is not None and not after.get("yield", False):
                        pending = self._call("onReturn", scene, table, self.player)
                    else:
                        pending = self._call("onYield", scene, 0, table, self.player)
                    callbacks += 1
                    continue
                if self.lua.globals().onReturn is not None and not yielded:
                    pending = self._call("onReturn", scene, table, self.player)
                else:
                    yielded_entry = entry if unused is not None else None
                    pending = self._call("onYield", scene, yield_id, table, self.player)
                continue
            if action:
                if self.interrupt_bar:
                    # The server calls the script's onEventActionInterrupted, if it has one, and sends what it plays
                    # (retail's "...NO" scene) without waiting for an answer, then ends the event (Bob's Chronofoil
                    # capture 18cc0a29: ActorControlSelf 138, the scene, EventFinish together, the client never
                    # answering.)
                    if self.lua.globals().onEventActionInterrupted is not None:
                        for task in self._call("onEventActionInterrupted", self.player):
                            trace.append(repr(task))
                            if task.kind == "scene":
                                outcome["scenes"].append(task.args[0])
                                outcome["played"].append({"scene": task.args[0], "flags": task.args[1],
                                                          "params": task.args[2]})
                            elif task.kind == "notice":
                                outcome["notices"].append([task.args[0], task.args[1]])
                            elif task.kind in ("sequence", "var", "event_action", "accept", "finish"):
                                raise HarnessError("onEventActionInterrupted can only play a scene")
                    outcome["finished"] = True
                    outcome["interrupted"] = True
                    return outcome
                pending = self._call("onEventActionCast", self.player)
                continue
            return outcome

    # Steps ------------------------------------------------------------------------------------------------------------
    def talk(self, base_id: int, results: dict | None = None, trace: list | None = None,
             layout: int | None = None) -> dict:
        """Talking to an NPC or object. `layout` is its layout ID, the script's `target.object_id` (the cities'
        opening quests tell their NPCs apart by it.)"""
        self._new_state(base_id)
        trace = trace if trace is not None else []
        target = self.lua.table_from({"object_id": layout}) if layout is not None else None
        first = self._call("onTalk", target, self.player)
        return self._drive(first, results or {}, trace)

    def event_item(self, item_id: int, base_id: int, results: dict | None = None, trace: list | None = None,
                   layout: int | None = None, worked: bool = True) -> dict:
        """A key item used on an NPC or object (the server's EventItem event, `onEventItem(item, target, player,
        worked)`). `worked`: whether it did anything (`event_item_effects.json`'s `works_below`)."""
        self._new_state(base_id)
        trace = trace if trace is not None else []
        if self.lua.globals().onEventItem is None:
            raise HarnessError("the script has no onEventItem for the key item's use")
        target = self.lua.table_from({"object_id": layout}) if layout is not None else None
        first = self._call("onEventItem", item_id, target, self.player, worked)
        return self._drive(first, results or {}, trace)

    def emote(self, emote: int, base_id: int, results: dict | None = None, trace: list | None = None,
              layout: int | None = None) -> dict:
        """An emote on an NPC or object the quest listens to (the server's Emote event, `onEmote(emote, target,
        player)`.)"""
        self._new_state(base_id)
        trace = trace if trace is not None else []
        if self.lua.globals().onEmote is None:
            raise HarnessError("the script has no onEmote for the emote")
        target = self.lua.table_from({"object_id": layout}) if layout is not None else None
        first = self._call("onEmote", emote, target, self.player)
        return self._drive(first, results or {}, trace)

    def action(self, action: int, base_id: int, results: dict | None = None, trace: list | None = None,
               layout: int | None = None) -> dict:
        """An action used on an NPC or object the quest listens to for actions (the server's ActionResult event,
        `onActionResult(action, target, player)`.)"""
        self._new_state(base_id)
        trace = trace if trace is not None else []
        if self.lua.globals().onActionResult is None:
            raise HarnessError("the script has no onActionResult for the action")
        target = self.lua.table_from({"object_id": layout}) if layout is not None else None
        # (The server asks first, before the event starts: `EventHandler::takes_action`.)
        asks = self.lua.globals().isActionTarget
        if asks is not None and not asks(action, self.player):
            raise HarnessError(f"isActionTarget says {base_id} isn't for action {action} now")
        first = self._call("onActionResult", action, target, self.player)
        return self._drive(first, results or {}, trace)

    def enter_range(self, arg: int, results: dict | None = None, trace: list | None = None) -> dict:
        self._new_state(None)
        trace = trace if trace is not None else []
        # The server's rule (`events/lua.rs`, `on_enter_trigger`): a range walked into again while what it brought
        # out still stands ends at once and the script isn't asked (retail: quest 53, captures afa76146, 2eedad55.)
        if int(arg) in self.bnpcs_out.values():
            trace.append("finish_event() -- the server's: the range's enemies are still out")
            return {"notices": [], "scenes": [], "played": [], "effects": [], "finished": True, "calls": [],
                    "spawned": []}
        outcome = self._drive(first := self._call("onEnterTrigger", self.player, arg), results or {}, trace)
        for layout in outcome.get("spawned", []):
            self.bnpcs_out.setdefault(int(layout), int(arg))
        return outcome

    def enter_territory(self, results: dict | None = None, trace: list | None = None) -> dict:
        self._new_state(None)
        trace = trace if trace is not None else []
        first = self._call("onEnterTerritory", self.player)
        return self._drive(first, results or {}, trace)

    def kill(self, base_id: int, layout_id: int, trace: list | None = None) -> dict:
        self._new_state(None)
        trace = trace if trace is not None else []
        if self.escort is not None and self.escort[0] == int(layout_id):
            self.escort = None
        if self.lua.globals().onBNpcKill is None:
            self.bnpcs_out.pop(int(layout_id), None)
            return {"notices": [], "scenes": [], "played": [], "effects": [], "finished": True, "calls": [],
                    "spawned": [], "no_handler": True}
        range_of = self.bnpcs_out.pop(int(layout_id), None)
        first = self._call("onBNpcKill", base_id, layout_id, self.player)
        outcome = self._drive(first, {}, trace)
        outcome["finished"] = True  # kills aren't events
        if range_of is not None:  # what its fall brings out is its range's too
            for layout in outcome.get("spawned", []):
                self.bnpcs_out.setdefault(int(layout), range_of)
        return outcome

    def duty_cleared(self, content_id: int, trace: list | None = None) -> dict:
        """Leaving a duty the player cleared (its InstanceContent ID): the server calls `onDutyCleared`."""
        self._new_state(None)
        trace = trace if trace is not None else []
        if self.lua.globals().onDutyCleared is None:
            raise HarnessError("the script has no onDutyCleared for the cleared duty")
        first = self._call("onDutyCleared", content_id, self.player)
        outcome = self._drive(first, {}, trace)
        outcome["finished"] = True  # leaving a duty isn't the quest's event
        return outcome

    def leve_completed(self, leve: int, trace: list | None = None) -> dict:
        """A levequest the player completed (its Leve row): the server calls `onLeveCompleted` (retail moved Leves of
        Hawthorne, 221, to its last sequence in the packets that ended Bob's Leve 573, capture b9af1bb2)."""
        self._new_state(None)
        trace = trace if trace is not None else []
        if self.lua.globals().onLeveCompleted is None:
            raise HarnessError("the script has no onLeveCompleted for the completed leve")
        first = self._call("onLeveCompleted", leve, self.player)
        outcome = self._drive(first, {}, trace)
        outcome["finished"] = True  # a leve isn't the quest's event
        return outcome

    def fate_completed(self, fate: int, trace: list | None = None) -> dict:
        """A FATE completed with the player among those who fought in it (its Fate row): the server calls
        `onFateCompleted` (retail moved The Rise and Fall of Gentlemen, 1204, on with FATE 555's state 7, ahead of
        the FATE's rewards: Bob's capture 76e7c0c8)."""
        self._new_state(None)
        trace = trace if trace is not None else []
        if self.lua.globals().onFateCompleted is None:
            raise HarnessError("the script has no onFateCompleted for the completed FATE")
        first = self._call("onFateCompleted", fate, self.player)
        outcome = self._drive(first, {}, trace)
        outcome["finished"] = True  # a FATE isn't the quest's event
        return outcome

    def battle_won(self, sequence: int) -> dict:
        """What a quest battle's director does when it's won: the quest moves to its sequence."""
        if self.world.battle is None:
            raise HarnessError("battle_won without joining a quest battle first")
        quest = self.world.quests.get(self.quest)
        if quest is None:
            raise HarnessError("battle_won for a quest that isn't active")
        quest.sequence = sequence
        # What the battle's script sets with the sequence (`complete_quest_battle`'s variables), if it says.
        variables, quest_log = self._battle_script()
        for index, value in variables.items():
            quest.variables[index] = value
        self.world.battle = None
        return {"notices": [], "scenes": [], "played": [], "effects": [], "finished": True, "calls": [],
                "spawned": [], "logs": [[quest_log, []]] if quest_log is not None else []}

    def _battle_script(self) -> tuple[dict[int, int], int | None]:
        """The quest battle script's QUEST_VARS_AFTER_WIN (variable index to value) and QUEST_LOG (the quest's log line
        at the win, `complete_quest_battle`'s `quest_log`), read by running it with content/lib/Battle.lua as
        battle-sim does."""
        number = self.params.get("QUESTBATTLE0")
        script = repo.SCRIPTS / "content" / "questbattle" / f"{number}.lua"
        if number is None or not script.exists():
            return {}, None
        lua = LuaRuntime(unpack_returned_tuples=True)
        lua.globals().LOG = lambda *args: None
        lua.execute((repo.SCRIPTS / "content" / "lib" / "Battle.lua").read_text())
        lua.execute(script.read_text())
        table = lua.globals().QUEST_VARS_AFTER_WIN
        quest_log = lua.globals().QUEST_LOG
        return ({int(k): int(v) for k, v in table.items()} if table is not None else {},
                int(quest_log) if quest_log is not None else None)

    def state(self) -> dict:
        quest = self.world.quests.get(self.quest)
        if quest is None:
            return {"completed": self.quest in self.world.completed}
        return {"sequence": quest.sequence, "vars": quest.hex()}
