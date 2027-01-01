"""Tests for questkit, on made-up data only (no game files): python3 -m unittest discover tools/questkit/tests"""

import copy
import gzip
import itertools
import json
import math
import struct
import sys
import tempfile
import unittest
import unittest.mock
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from questkit import battle, battle_sim, capture, chronofoil, chronofoil_battle, chronofoil_quest, compare, duty_sim, duty_sources, fixtures, ledger, ledger_facts, lint, public_sources, recording, replay, rotation_sim, scaffold, transcribe, triage  # noqa: E402
from questkit import autoduty, fishing_data, questionable, repo  # noqa: E402
from questkit import contract  # noqa: E402
from questkit import chronofoil_layers  # noqa: E402
from questkit import chronofoil_entrances  # noqa: E402
from questkit import triggers  # noqa: E402
from questkit.bundle import Bundle  # noqa: E402

QUEST = 9999
HANDLER = 0x10000 + QUEST

# A small quest in the fork's pattern: ACTOR0 offers it, ACTOR1 moves it on with a notice, two objects are searched in
# any order (UI8AL counts, BitFlag8 each, notice [count, 2]), then ACTOR0 gives the reward.
SCRIPT = """
SCENE_OFFER = 0
SCENE_ACTOR1 = 1
SCENE_REWARD = 5
OBJECTS = { [EOBJECT0] = { scene = 2, flag = 1 }, [EOBJECT1] = { scene = 3, flag = 2 } }
current_scene = nil
searching = nil
function play(player, scene, flags) current_scene = scene; player:play_scene(scene, flags, {}) end
function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, SCENE_OFFER, HIDE_HOTBAR)
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        play(player, SCENE_ACTOR1, HIDE_HOTBAR)
    elseif sequence == 2 and OBJECTS[BASE_ID] ~= nil
            and (player:get_quest_var(EVENT_ID, 5) & (0x80 >> (OBJECTS[BASE_ID].flag - 1))) == 0 then
        searching = OBJECTS[BASE_ID]
        player:event_action(EVENT_ACTION_SEARCH)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, SCENE_REWARD, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end
function onEventActionCast(player) play(player, searching.scene, 0) end
function sceneFinished(scene, results, player)
    if scene ~= current_scene then return end
    current_scene = nil
    if scene == SCENE_OFFER and results[1] == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif scene == SCENE_ACTOR1 then
        player:event_notice(EVENT_ID, 0)
        player:quest_sequence(EVENT_ID, 2)
    elseif searching ~= nil and scene == searching.scene then
        local count = (player:get_quest_var(EVENT_ID, 0) & 0x0F) + 1
        player:event_notice(EVENT_ID, 1, { count, 2 })
        if count >= 2 then
            for byte = 0, 5 do player:set_quest_var(EVENT_ID, byte, 0) end
            player:quest_sequence(EVENT_ID, 255)
        else
            player:set_quest_var(EVENT_ID, 0, count)
            player:set_quest_var(EVENT_ID, 5, player:get_quest_var(EVENT_ID, 5) | (0x80 >> (searching.flag - 1)))
        end
    elseif scene == SCENE_REWARD and results[1] == 1 then
        player:finish_quest(EVENT_ID, results[2])
    end
    player:finish_event()
end
function onYield(scene, id, results, player) sceneFinished(scene, results, player) end
function onReturn(scene, results, player) sceneFinished(scene, results, player) end
"""

PARAMS = {"ACTOR0": 1001, "ACTOR1": 1002, "EOBJECT0": 2001, "EOBJECT1": 2002, "EVENT_ACTION_SEARCH": 1}

# What "retail" did, as the Recorder writes it.
T0 = "2026-10-14T20:00:00.0000000Z"


def at(seconds: float) -> str:
    return f"2026-10-14T20:{int(seconds) // 60:02}:{seconds % 60:09.6f}Z".replace(" ", "0") + ""


def event(seconds, kind, sequence, variables, base=0, layout=0, kind_target="EventNpc"):
    return {"Time": at(seconds), "Kind": kind, "Sequence": sequence, "Variables": variables, "TerritoryId": 148,
            "Target": "someone", "TargetBaseId": base, "TargetLayoutId": layout, "TargetKind": kind_target,
            "TargetSecondsAgo": 0.2}


RETAIL_EVENTS = [
    event(1, "accepted", 1, "000000000000", 1001, 1),
    event(10, "sequence", 2, "000000000000", 1002, 2),
    event(20, "variables", 2, "010000000080", 2001, 3, "EventObj"),
    event(30, "sequence", 255, "000000000000", 2002, 4, "EventObj"),
    event(40, "completed", 255, "000000000000", 1001, 1),
]


def notice_hex(notice, args):
    data = HANDLER.to_bytes(4, "little") + bytes([notice, len(args), 0, 0])
    for value in args:
        data += value.to_bytes(4, "little")
    return data.ljust(48, b"\0").hex()


RETAIL_PACKETS = [
    {"Time": at(0.5), "Opcode": 769, "Handler": f"quest {QUEST}", "Hex": "00" * 48},
    {"Time": at(9.9), "Opcode": 386, "Handler": f"quest {QUEST}", "Hex": notice_hex(0, [])},
    {"Time": at(19.9), "Opcode": 386, "Handler": f"quest {QUEST}", "Hex": notice_hex(1, [1, 2])},
    {"Time": at(29.9), "Opcode": 386, "Handler": f"quest {QUEST}", "Hex": notice_hex(1, [2, 2])},
    {"Time": at(45), "Opcode": 769, "Handler": f"quest {QUEST}", "Hex": "00" * 48},
]

LISTING = """; scenes: X:OnScene00000
== X:OnScene00000  [function 0.0.0, 3 params, 0 upvalues, stack 7, 28 instructions]
   methods  TurnTo, QuestOffer, Talk, QuestAccepted
   fields   TEXT_SUBTST001_09999_ALPHA_000_1
== X:OnScene00001  [function 0.0.1, 3 params, 0 upvalues, stack 7, 20 instructions]
   methods  TurnTo, Talk
   fields   TEXT_SUBTST001_09999_BETA_000_1
== X:OnScene00002  [function 0.0.2, 3 params, 0 upvalues, stack 3, 1 instructions]
== X:OnScene00003  [function 0.0.3, 3 params, 0 upvalues, stack 3, 1 instructions]
== X:OnScene00004  [function 0.0.4, 3 params, 0 upvalues, stack 3, 1 instructions]
== X:OnScene00005  [function 0.0.5, 3 params, 0 upvalues, stack 9, 36 instructions]
   methods  Talk, QuestReward, QuestCompleted
   fields   TEXT_SUBTST001_09999_ALPHA_000_2
== X:GetEventItems  [function 0.0.6, 2 params, 0 upvalues, stack 9, 3 instructions]
"""


class QuestionableTest(unittest.TestCase):
    """`questkit questionable`: a quest script against a Questionable path, made up here (Questionable's files hold
    game text and stay out of git)."""

    def path(self, folder: Path) -> Path:
        steps = {
            "QuestSequence": [
                {"Sequence": 0, "Steps": [{"DataId": 1000001, "InteractionType": "AcceptQuest", "TerritoryId": 1,
                                           "Position": {"X": 1, "Y": 2, "Z": 3}}]},
                {"Sequence": 1, "Steps": [
                    {"DataId": 1000009, "InteractionType": "AcceptQuest", "PickUpQuestId": 9},
                    {"DataId": 2000002, "InteractionType": "UseItem", "ItemId": 2000500,
                     "CompletionQuestVariablesFlags": [None, None, None, None, None, 128], "$": "QW: 16 0 0 0 0 128"},
                    {"InteractionType": "UseItem", "ItemId": 4868},
                    {"DataId": 2000003, "InteractionType": "Interact", "TargetTerritoryId": 2}]},
                {"Sequence": 3, "Steps": [{"DataId": 1000004, "InteractionType": "Interact"}]},
                {"Sequence": 255, "Steps": [{"DataId": 1000001, "InteractionType": "CompleteQuest"}]},
            ]
        }
        (folder / "QuestPaths" / "x").mkdir(parents=True)
        (folder / "QuestPaths" / "x" / "4000_Made Up.json").write_text("\ufeff" + json.dumps(steps), encoding="utf-8")
        return folder

    def test_finds_what_the_script_leaves_out(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = self.path(Path(tmp))
            paths = questionable.read_paths(folder)
            self.assertEqual(paths[4000].sequences, [0, 1, 3, 255])
            script = folder / "Made_04000.lua"
            script.write_text("-- Sequence 0: ACTOR0 offers it.\n-- Sequences 1, 2: EOBJECT0 with ITEM0.\n"
                              "-- Sequence 255: ACTOR0.\n\nfunction onTalk() return ACTOR0, EOBJECT0, ITEM0 end\n")
            dumps = folder / "dumps" / "Made_04000"
            dumps.mkdir(parents=True)
            (dumps / "quest.json").write_text(json.dumps({"params": [
                {"name": "ACTOR0", "value": 1000001}, {"name": "ACTOR1", "value": 1000004},
                {"name": "EOBJECT0", "value": 2000002}, {"name": "ITEM0", "value": 2000500}]}))
            findings, targets = questionable.check_quest(4000, script, paths[4000], folder / "dumps")
        self.assertTrue(targets)
        kinds = sorted((f.kind, f.detail.split(":")[0]) for f in findings)
        # ACTOR1 in sequence 3 is never used, and sequence 3 isn't in the header; the other quest's NPC, the door,
        # and the item used on nothing aren't this quest's.
        self.assertEqual(kinds, [("sequence", "Questionable goes through sequence 3; the script's header doesn't "
                                              "speak of it (it does of [0, 1, 2, 255])"),
                                 ("target unused", "sequence 3")])

    def test_header_sequences(self):
        text = "-- Sequences 1, 3, 5: soil.\n-- Sequences 2-4: talk.\n-- Sequence 255: reward.\nx = 1\n-- Sequence 9\n"
        self.assertEqual(questionable.header_sequences(text), {1, 2, 3, 4, 5, 255})

    def test_hints_keep_numbers_only(self):
        with tempfile.TemporaryDirectory() as tmp:
            hints = questionable.retail_hints(self.path(Path(tmp)), 4000)
        self.assertIn("sequence 1: UseItem 2000002 (item 2000500; variables after [None, None, None, None, None, 128]; "
                      "QW: 16 0 0 0 0 128)", hints)
        self.assertIn("sequence 0: AcceptQuest 1000001 at (1.0, 2.0, 3.0) in 1", hints)


class AutoDutyTest(unittest.TestCase):
    """`questkit autoduty`: a made-up path in AutoDuty's format (AutoDuty is unlicensed and stays out of git)."""

    def write(self, folder: Path) -> Path:
        actions = [
            {"Tag": "None", "Name": "Interactable", "Position": {"X": 1.0, "Y": 2.0, "Z": 3.0},
             "Arguments": ["2000250"], "Note": ""},
            {"Tag": "None", "Name": "ConditionAction", "Position": {"X": 0.0, "Y": 0.0, "Z": 0.0},
             "Arguments": ["ItemCount;2000512;<;1&ModifyIndex;7"], "Note": ""},
            {"Tag": "None", "Name": "Interactable", "Position": {"X": 4.0, "Y": 5.0, "Z": 6.0},
             "Arguments": ["2000227"], "Note": ""},
            {"Tag": "None", "Name": "Boss", "Position": {"X": 7.0, "Y": 8.0, "Z": 9.0}, "Arguments": ["<-31,24,63>"]},
            {"Tag": "Treasure", "Name": "TreasureCoffer", "Position": {"X": 10.0, "Y": 0.0, "Z": 0.0},
             "Arguments": [""]},
        ]
        paths = folder / "AutoDuty" / "Paths"
        paths.mkdir(parents=True)
        (paths / "(4321) Made Up.json").write_text("\ufeff" + json.dumps({"Actions": actions, "Meta": {}}),
                                                  encoding="utf-8")
        (paths / "(4321) 「Tank W2W」 Made Up.json").write_text(json.dumps({"actions": [], "meta": {}}))
        return folder

    def test_reads_a_route(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = self.write(Path(tmp))
            path = autoduty.read_paths(folder)[4321][0]
            self.assertEqual(path.file, "(4321) Made Up.json", "the main path before the variants")
            self.assertEqual(path.eobjs, [2000250, 2000227])
            self.assertEqual(path.key_items, [2000512])
            draft = autoduty.draft(folder, 4321)
        self.assertIn("* object 2000250 at (1.0, 2.0, 3.0)", draft)
        self.assertIn("* needs key item 2000512 here", draft)
        self.assertIn("* boss 1 fought at (7.0, 8.0, 9.0), arena <-31,24,63>", draft)
        self.assertIn("* treasure coffer at (10.0, 0.0, 0.0)", draft)

    def test_every_dungeon_in_the_table(self):
        """The check finds the fork's duty scripts in dungeons.md's table, each one that exists."""
        duties = autoduty.fork_duties()
        self.assertEqual(duties[1036].name, "s1d1_re.lua")
        self.assertIn(1041, duties)
        self.assertIn(1042, duties)
        for script in duties.values():
            self.assertTrue(script.exists(), script)


class FishingDataTest(unittest.TestCase):
    """`questkit fishing`: AutoHook's fish data, made up here, into fishing.json's shape."""

    def test_extract(self):
        with tempfile.TemporaryDirectory() as tmp:
            data = Path(tmp) / "AutoHook" / "Data" / "FishData"
            data.mkdir(parents=True)
            (data / "spot_pools.json").write_text(json.dumps({"Spots": {"7": {
                "Catches": [[2586, 4927, 0, 0, 10], [2586, -1, 0, 0, 3], [2586, 4925, 1, 0, 50], [2586, 9999, 0, 0, 1]],
                "BiteTimes": [[2586, 4927, 5, 1, 10, 8, 20, 1]]}}}))
            (data / "fish_list.json").write_text(json.dumps([
                {"ItemId": 4927, "BiteType": 36, "HookType": 4179, "InitialBait": 2586, "Mooches": [],
                 "Predators": [{"ItemId": 1, "Quantity": 2}], "Weathers": [2], "WeathersFrom": [], "Spawn": 18.5,
                 "Duration": 9, "MinGathering": None, "Snagging": False, "IsSpearFish": False},
                {"ItemId": 5000, "BiteType": 0, "HookType": 0, "IsSpearFish": True}]))
            (data / "fish_tracker.json").write_text(json.dumps({"Fish": {"4927": {"FishEyes": True,
                                                                                  "IntuitionSeconds": 300}}}))
            out = Path(tmp) / "fishing.json"
            made = fishing_data.build(tmp, out)
            result = json.loads(out.read_text())
        self.assertEqual(made, {"spots": 1, "fish": 1})
        # No lures, nothing caught once; the bite times' minimum, tenth, median, ninetieth and maximum.
        self.assertEqual(result["spots"]["7"]["2586"], [[4927, 10, [5.0, 5.0, 10.0, 10.0, 20.0]], [-1, 3, None]])
        self.assertEqual(result["fish"]["4927"], {"tug": 36, "hookset": 4179, "bait": 2586, "predators": [[1, 2]],
                                                  "weathers": [2], "minutes": [1110, 210], "fish_eyes": True,
                                                  "intuition": 300})


class Fixtures(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        rec = self.dir / "rec"
        rec.mkdir()
        (rec / "quests.json").write_text(json.dumps(
            {"Version": 1, "Quests": {str(QUEST): {"Name": "Test", "Events": RETAIL_EVENTS}}}))
        (rec / "packets.json").write_text(json.dumps(
            {"Version": 1, "GameVersion": "2026.10.06.0000.0000", "Timeline": RETAIL_PACKETS}))
        self.recordings = recording.Recordings.open([rec])
        dumps = self.dir / "dumps" / "SubTst001_09999"
        dumps.mkdir(parents=True)
        self.dump = {"quest_id": QUEST, "event_id": HANDLER, "script": "SubTst001_09999", "name": "Test",
                     "params": [{"name": k, "value": v, "label": {"ACTOR0": "Alpha", "ACTOR1": "Beta"}.get(k, "")}
                                for k, v in PARAMS.items()]}
        (dumps / "quest.json").write_text(json.dumps(self.dump))
        (dumps / "SubTst001_09999.txt").write_text(LISTING)
        self.dumps = self.dir / "dumps"
        self.script = self.dir / "SubTst001_09999.lua"
        self.script.write_text(SCRIPT)

    def test_time_and_notice(self):
        self.assertAlmostEqual(recording.parse_time("2026-10-14T20:00:00.1234567Z") % 60, 0.123456, places=5)
        self.assertEqual(recording.parse_notice(bytes.fromhex(notice_hex(1, [3, 4]))), (HANDLER, 1, [3, 4]))

    def test_notices_from_recording(self):
        notices, covered = self.recordings.notices(QUEST)
        self.assertTrue(covered)
        self.assertEqual([n.as_list() for n in notices], [[0, []], [1, [1, 2]], [1, [2, 2]]])

    def test_notices_under_a_stale_game_version(self):
        # A Recorder export whose packets.json kept an older GameVersion than its packets (Bob's of 2026-11-12 said
        # 2026.10.06 with 7.58's notices, 633): the version whose opcodes fit its quest packets wins.
        rec = self.dir / "stale"
        rec.mkdir()
        (rec / "quests.json").write_text(json.dumps(
            {"Version": 1, "Quests": {str(QUEST): {"Name": "Test", "Events": RETAIL_EVENTS}}}))
        packets = [dict(p, Opcode=633) if p["Opcode"] == 386 else p for p in RETAIL_PACKETS]
        (rec / "packets.json").write_text(json.dumps(
            {"Version": 1, "GameVersion": "2026.10.06.0000.0000", "Timeline": packets}))
        notices, covered = recording.Recordings.open([rec]).notices(QUEST)
        self.assertTrue(covered)
        self.assertEqual([n.as_list() for n in notices], [[0, []], [1, [1, 2]], [1, [2, 2]]])

    def test_build_and_replay(self):
        fixture = fixtures.build(QUEST, self.recordings, self.dump)
        self.assertEqual([("talk" in s, s["expect"].get("sequence")) for s in fixture["steps"]],
                         [(True, 1), (True, 2), (True, 2), (True, 255), (True, None)])
        self.assertEqual(fixture["steps"][1]["expect"]["notices"], [[0, []]])
        result = replay.run(fixture, self.script)
        self.assertTrue(result.ok, replay.format_results([result]))

    def test_battle_steps(self):
        # A quest battle: the director wins it in TERRITORYTYPE0 (while the player hits something), then coming back
        # to the zone plays a scene that moves the quest on.
        events = [
            event(1, "accepted", 1, "000000000000", 1001, 1),
            dict(event(20, "sequence", 2, "000000000000", 933, 4077147, "BattleNpc"), TerritoryId=270),
            dict(event(40, "sequence", 255, "000000000000"), TerritoryId=141, TargetSecondsAgo=None),
            event(60, "completed", 255, "000000000000", 1001, 1),
        ]
        rec = self.dir / "battle"
        rec.mkdir()
        (rec / "quests.json").write_text(json.dumps(
            {"Version": 1, "Quests": {str(QUEST): {"Name": "Test", "Events": events}}}))
        dump = dict(self.dump, params=self.dump["params"] + [{"name": "QUESTBATTLE0", "value": 37},
                                                             {"name": "TERRITORYTYPE0", "value": 270}])
        fixture = fixtures.build(QUEST, recording.Recordings.open([rec]), dump)
        self.assertEqual([s.get("battle_won") or s.get("enter_territory") or s.get("talk") for s in fixture["steps"]],
                         [1001, 2, 141, 1001])

    def test_layout_and_yield(self):
        # The script reads the talked-to object's layout ID, and the scene comes back as a yield (onYield, not
        # onReturn, even though the script has both.)
        script = self.dir / "layout.lua"
        script.write_text(SCRIPT.replace(
            "function onYield(scene, id, results, player) sceneFinished(scene, results, player) end",
            "function onYield(scene, id, results, player) if target_layout == 77 then "
            "sceneFinished(scene, results, player) end end").replace(
            "function onTalk(target, player)", "function onTalk(target, player)\n    target_layout = target.object_id"
        ).replace(
            "function onReturn(scene, results, player) sceneFinished(scene, results, player) end",
            "function onReturn(scene, results, player) player:finish_event() end"))
        fixture = fixtures.build(QUEST, self.recordings, self.dump)
        fixture["steps"] = fixture["steps"][:1]
        fixture["steps"][0]["layout"] = 77
        fixture["steps"][0]["results"] = {"0": {"results": [1, 0], "yield": True}}
        result = replay.run(fixture, script)
        self.assertTrue(result.ok, replay.format_results([result]))
        fixture["steps"][0]["layout"] = 78
        self.assertFalse(replay.run(fixture, script).ok)

    def test_replay_catches_differences(self):
        fixture = fixtures.build(QUEST, self.recordings, self.dump)
        fixture["steps"][2]["expect"]["vars"] = "020000000080"
        result = replay.run(fixture, self.script)
        self.assertFalse(result.ok)
        self.assertIn("vars 01 00 00 00 00 80, retail 02 00 00 00 00 80", result.steps[-1].problems[0])

    def test_interrupted_search(self):
        # A search broken off (moving, a hit, paralysis): the bar starts, the server ends the event, nothing else.
        fixture = fixtures.build(QUEST, self.recordings, self.dump)
        search = fixture["steps"][2]
        broken = {"talk": search["talk"], "layout": search.get("layout"), "scenes": [], "interrupted": True,
                  "expect": dict(fixture["steps"][1]["expect"], notices=[])}
        fixture["steps"].insert(2, broken)
        result = replay.run(fixture, self.script)
        self.assertTrue(result.ok, replay.format_results([result]))
        del broken["interrupted"]
        self.assertFalse(replay.run(fixture, self.script).ok)

    def test_replay_catches_unfinished_events(self):
        broken = self.dir / "broken.lua"
        broken.write_text(SCRIPT.replace("    player:finish_event()\nend\nfunction onYield",
                                         "end\nfunction onYield"))
        fixture = fixtures.build(QUEST, self.recordings, self.dump)
        result = replay.run(fixture, broken)
        self.assertFalse(result.ok)
        self.assertIn("never finished", result.steps[-1].problems[0])

    def test_dumps_round_trip(self):
        fixture = fixtures.build(QUEST, self.recordings, self.dump)
        text = fixtures.dumps(fixture)
        self.assertEqual(json.loads(text), fixture)
        self.assertIn('"notices": [[1, [1, 2]]]', text)

    def test_scaffold_draft_replays(self):
        fixture = fixtures.build(QUEST, self.recordings, self.dump)
        text, draft = scaffold.scaffold(QUEST, self.dumps, fixture)
        self.assertEqual(len(draft.groups), 1)
        self.assertIn("UI8AL counts them", text)
        out = self.dir / "draft.lua"
        out.write_text(text)
        result = replay.run(fixture, out)
        self.assertTrue(result.ok, replay.format_results([result]) + "\n" + text)


def packet(t, direction, name, decoded="", data=b"", src=5):
    header = bytes(16)
    return {"t": int(t * 1000), "dir": direction, "src": src, "dst": src, "kind": "Ipc", "name": name,
            "size": 16 + len(data), "hex": (header + data).hex(), "decoded": decoded}


def update(t, sequence, variables):
    values = ", ".join(str(b) for b in bytes.fromhex(variables))
    return packet(t, "out", "UpdateQuest", f"UpdateQuest {{ index: 0, quest: ActiveQuest {{ id: {QUEST}, sequence: "
                  f"{sequence}, flags: 0, accept_class_job: 0, bitflags: [{values}] }} }}")


def handler(name):
    return f"handler_id: HandlerId {{ type: QUEST, id: {QUEST} }}"


class ReplaySpawnOrderTest(unittest.TestCase):
    """Bob's captures of 2026-12-14, three runs of Shock and Awe (3883): its first wave's three SpawnNpcs came in the
    same instant, as 4841642, 4841641, 4841640 in two runs (and Connor's) and 4841641, 4841640, 4841642 in the third."""

    def test_a_wave_matches_in_any_order_but_not_with_another_enemy(self):
        fixture = fixtures.load(repo.FIXTURES / "3883-d185f891.json")
        wave = next(step for step in fixture["steps"] if len(step.get("spawns") or []) == 3)
        self.assertEqual(wave["spawns"], [4841641, 4841640, 4841642])
        result = replay.run(fixture)
        self.assertTrue(result.ok, replay.format_results([result]))
        wave["spawns"] = [4841641, 4841640, 4841643]
        result = replay.run(fixture)
        self.assertFalse(result.ok)
        self.assertIn("spawned", result.steps[-1].problems[0])


class FateStepTest(unittest.TestCase):
    """Bob's capture 76e7c0c8 (2026-12-19): The Rise and Fall of Gentlemen (1204) moved on as FATE 555 was completed
    with him in it, its key item (UI8BH), its notice and sequence 3 in the instant of the FATE's state 7. A fixture
    names that step by its FATE (`{"fate": 555}`), and the script hears of it as the server tells it
    (`onFateCompleted(fate_id, player)`)."""

    def test_a_completed_fate_moves_the_quest_on(self):
        fixture = fixtures.load(repo.FIXTURES / "1204.json")
        step = next(step for step in fixture["steps"] if "fate" in step)
        self.assertEqual(step["fate"], fixture["params"]["FATE0"])
        self.assertEqual(step["expect"], {"sequence": 3, "vars": "001000000000", "notices": [[1, [26151]]]})
        result = replay.run(fixture)
        self.assertTrue(result.ok, replay.format_results([result]))
        self.assertEqual(replay.describe(step), "fate 555")

    def test_another_fate_leaves_it_where_it_is(self):
        fixture = fixtures.load(repo.FIXTURES / "1204.json")
        step = next(step for step in fixture["steps"] if "fate" in step)
        step["fate"] = 554
        result = replay.run(fixture)
        self.assertFalse(result.ok)

    def test_the_wrong_answers_end_the_last_talk(self):
        # Scene 8's question: any answer but the right one ends the scene itself (error code 50), twice in the capture.
        fixture = fixtures.load(repo.FIXTURES / "1204.json")
        wrong = [step for step in fixture["steps"] if any(scene.get("error") == 50 for scene in step.get("scenes", []))]
        self.assertEqual(len(wrong), 2)
        for step in wrong:
            self.assertEqual(step["expect"]["sequence"], 255)
            self.assertNotIn("completed", step["expect"])


class LayerFilterWarpTest(unittest.TestCase):
    """Bob's three captures of quests 1453 to 1460 (2026-12-15): each ActorSetPos in the Rising Stones as a quest moved
    on was the layer filter's (warp type 18, where the client last said it stood: twelve of twelve), which the server
    does by itself. The scripts transcribed from one run sent the player to that run's spot instead."""

    def test_the_scripts_leave_the_layer_filters_warp_to_the_server(self):
        for script in ("GaiUse312_01453", "GaiUse315_01456", "GaiUse316_01457", "GaiUse319_01460"):
            text = (repo.ROOT / "resources/scripts/events/quest/014" / f"{script}.lua").read_text()
            self.assertNotIn("change_territory(351", text, script)

    def test_an_entry_for_a_quests_completion_waits_for_it(self):
        # 100184 comes as 1453 is finished, not while it's open at 255: replay has the warp at its last step.
        for name in ("1453.json", "1453-7e2f73f6.json", "1453-77411363.json"):
            fixture = fixtures.load(repo.FIXTURES / name)
            self.assertEqual(fixture["steps"][-1]["effects"], [{"zone": 351}], name)
            result = replay.run(fixture)
            self.assertTrue(result.ok, replay.format_results([result]))


class FixtureFromTheMiddleTest(unittest.TestCase):
    """Bob, 2026-12-15: "when I try to talk to S'dhodjbi to initiate it, I can't". Beauty Is Only Scalp Deep (1210) was
    accepted in one capture (7a4214b7) and played in the next (dba9b575), whose login listed it at sequence 1. The
    fixture made from the second had no `from`, so its first talk read as the offer and the script had the second NPC
    accept the quest and the issuer answer nothing."""

    def test_a_quest_under_way_at_login_starts_the_fixture_there(self):
        from questkit.chronofoil_quest import Event
        events = [Event(0.0, 128, "active", {"sequence": 1, "vars": "000000000000"}),
                  Event(5.0, 128, "talk", {"actor": 7}), Event(5.1, 128, "start", {"actor": 7, "type": 1}),
                  Event(5.1, 128, "scene", {"scene": 2, "flags": 0x2000, "params": []}),
                  Event(6.0, 128, "answer", {"scene": 2, "yielded": False, "code": 0, "results": [0, 0]}),
                  Event(6.1, 128, "update", {"sequence": 2, "vars": "000000000000"}), Event(6.1, 128, "finish", {})]
        fixture = fixtures.build_from_chronofoil(1210, events, {"script": "x", "params": []}, {7: 1005516})
        self.assertEqual(fixture["from"], {"sequence": 1, "vars": "000000000000"})
        self.assertEqual(len(fixture["steps"]), 1)

    def test_a_kill_just_after_a_range_walked_into_again_is_the_kill_s(self):
        # Bob's Chronofoil capture afa76146 (2026-12-16, quest 53): the range walked into again while its enemies
        # stood (EventStart and EventFinish at once, no scene), and the first of them fell 0.4 s later. The fall was
        # filed as the range's doing.
        Event = chronofoil_quest.Event
        events = [Event(1.0, 156, "active", {"sequence": 3, "vars": "000000000000"}),
                  Event(2.0, 156, "start", {"actor": 269213187, "type": 10, "flags": 0, "arg": 5045803}),
                  Event(2.0, 156, "finish", {}),
                  Event(2.4, 156, "update", {"sequence": 3, "vars": "010000000000", "killed": [63, 5045807]})]
        dump = {"script": "x", "params": [{"name": "EVENTRANGE0", "value": 5045803},
                                          {"name": "ENEMY2", "value": 5045807}]}
        steps = fixtures.build_from_chronofoil(53, events, dump, {})["steps"]
        self.assertEqual([("range" in s, s.get("kill")) for s in steps], [(True, None), (False, [63, 5045807])])
        self.assertEqual(steps[0]["expect"]["vars"], "000000000000")

    def test_retail_s_runs_of_53_walk_into_ranges_again_and_fell_them_in_other_orders(self):
        # The same two captures: four ranges walked into again with the enemies out (nothing played: the server's
        # rule, `events/lua.rs`, which the harness keeps as `bnpcs_out`), and the areas' enemies in three orders.
        again = 0
        for name in ("53-afa76146.json", "53-2eedad55.json"):
            fixture = fixtures.load(repo.FIXTURES / name)
            again += sum(1 for step in fixture["steps"] if "range" in step and not step.get("scenes"))
            result = replay.run(fixture)
            self.assertTrue(result.ok, replay.format_results([result]))
        self.assertEqual(again, 4)

    def test_its_issuer_offers_it_and_the_second_npc_doesnt(self):
        offer = fixtures.load(repo.FIXTURES / "1210-7a4214b7.json")
        self.assertEqual(offer["steps"][0]["talk"], offer["params"]["ACTOR0"])
        result = replay.run(offer)
        self.assertTrue(result.ok, replay.format_results([result]))
        rest = fixtures.load(repo.FIXTURES / "1210.json")
        self.assertEqual(rest["from"]["sequence"], 1)
        text = (repo.ROOT / "resources/scripts/events/quest/012/SubCts801_01210.lua").read_text()
        self.assertIn("sequence == nil and BASE_ID == ACTOR0", text)


class DumpLayoutBasesTest(unittest.TestCase):
    def test_todo_locations_are_their_listeners(self):
        # Sylphic Studies' todo 0 at 2339560 is Ysabel Hawthorne (1000615), listening until todo 0; todo 1 has two
        # locations and one listener, so it's left alone.
        with tempfile.TemporaryDirectory() as tmp:
            quest = Path(tmp) / "GaiUsa003_00709"
            quest.mkdir()
            (quest / "quest.json").write_text(json.dumps({
                "todos": [{"index": 0, "locations": [2339560]}, {"index": 1, "locations": [1, 2]}],
                "listeners": [{"listener": 1000615, "despawn_sequence": 0},
                              {"listener": 1000616, "despawn_sequence": 1}],
            }))
            self.assertEqual(fixtures.dump_layout_bases(Path(tmp)), {2339560: 1000615})

    def test_a_range_listener_is_not_who(self):
        # Courage of Stone's todo 0 lists 3785247 twice; beside the Stone of Courage (2000966) listens 5000000 for the
        # event range 3785532 (condition type 3), which was taken as the stone (Bob's capture 06fceab1, 2026-12-09).
        with tempfile.TemporaryDirectory() as tmp:
            quest = Path(tmp) / "ClsLnc002_00035"
            quest.mkdir()
            (quest / "quest.json").write_text(json.dumps({
                "todos": [{"index": 0, "locations": [3785247, 3785247]}],
                "listeners": [{"listener": 5000000, "despawn_sequence": 0, "condition_type": 3,
                               "condition_value": 3785532},
                              {"listener": 2000966, "despawn_sequence": 0, "condition_type": 0}],
            }))
            self.assertEqual(fixtures.dump_layout_bases(Path(tmp)), {3785247: 2000966})

    def test_the_fixtures_made_before_name_them(self):
        # Axe in the Stone's rocks and nest, and the rogues' doorman, whom no packet and no dump names.
        bases = fixtures.fixture_layout_bases()
        self.assertEqual([bases[layout] for layout in (4013497, 4013503, 3629570, 5013509)],
                         [2001481, 2001483, 2000284, 1009944])
        with tempfile.TemporaryDirectory() as tmp:
            for name, talk in (("1", 10), ("2", 11)):
                (Path(tmp) / f"{name}.json").write_text(json.dumps(
                    {"steps": [{"talk": talk, "layout": 5}, {"action": [31, 20], "layout": 6}]}))
            self.assertEqual(fixtures.fixture_layout_bases(Path(tmp)), {6: 20})


class QuestEnemiesInDropInsTest(unittest.TestCase):
    """Every enemy a quest's fixture saw retail bring out (`spawns`) is in a drop-in, or the server can't spawn it
    (Monumental Hopes' three revenants, Bob's bundle 20261111-190723: "isn't in this zone's drop-ins")."""

    # Quests whose enemies aren't added yet (each listed in known-issues.md); none since 2026-11-11.
    NOT_YET: set[int] = set()

    def test_every_spawned_enemy_has_a_drop_in(self):
        root = Path(__file__).resolve().parents[3]
        laid_out = set()
        for path in (root / "resources" / "dropins").glob("*.json"):
            for layer in json.loads(path.read_text())["layers"]:
                laid_out.update(obj["layout_id"] for obj in layer["objects"])
        missing = {}
        for path in sorted((root / "tools" / "questkit" / "fixtures").glob("*.json")):
            fixture = json.loads(path.read_text())
            if not isinstance(fixture, dict) or fixture.get("quest") in self.NOT_YET:
                continue
            for step in fixture.get("steps", []):
                gone = [layout for layout in step.get("spawns") or [] if layout not in laid_out]
                if gone:
                    missing.setdefault(path.name, []).extend(gone)
        self.assertEqual(missing, {})


class InZoneMoveTest(unittest.TestCase):
    """Moving the player to a pop range in the zone they're in is retail's PrepareZoning to that same territory: replay
    counts it as a zone change there when the step says where it happens (Coming to Limsa Lominsa's lift.)"""

    def test_move_to_pop_range(self):
        from questkit.harness import Task, _effect
        task = Task("call", "move_to_pop_range", 4127803, True)
        self.assertEqual(_effect(task, 181), {"zone": 181})
        self.assertIsNone(_effect(task, None))


class BattleSimRecorderTalkTest(unittest.TestCase):
    """A Kawari Recorder battle file (2.7) logs no "battle talk" events: battle-sim reads its DirectorPopupMessage
    packets (236 on 7.58) instead, as Tactical Planning's K'lyhia's talks (Bob's run of 2026-11-12)."""

    def test_talks_from_packets(self):
        data = bytes.fromhex("7d7601400000000032000680d505000056000000a00f0000") + bytes(16)
        run = {"GameVersion": "2026.11.03.0000.0000",
               "Packets": [{"S": 7.693, "Op": 236, "Actor": 1, "Hex": data.hex()},
                           {"S": 8.0, "Op": 735, "Actor": 1, "Hex": data.hex()}]}
        talks = battle_sim._talk_events(run)
        self.assertEqual(len(talks), 1)
        self.assertEqual(battle_sim._number_after(talks[0][1], "text"), 86)
        self.assertEqual(battle_sim._number_after(talks[0][1], "name"), 1493)


class BattleSimSpawnTest(unittest.TestCase):
    """battle-sim checks the opening line-up too: everyone retail had from the start must be brought out, and nobody
    more often than retail (Like Mother, Like Daughter's first wave, written the wrong way round.)"""

    def test_line_up(self):
        fixture = {"npcs": {"1": {"spawn": None}, "2": {"spawn": None}, "3": {"spawn": 40.0}},
                   "events": [[40.0, "spawn", 3], [75.0, "spawn", 3]]}
        right = [(0.0, "spawn_bnpc", (1,)), (0.0, "spawn_bnpc", (2,)), (40.0, "spawn_bnpc", (3,)),
                 (75.0, "spawn_bnpc", (3,))]
        self.assertEqual(battle_sim.spawn_problems(fixture, right), [])
        wrong = [(0.0, "spawn_bnpc", (1,)), (0.0, "spawn_bnpc", (1,))]
        self.assertEqual(battle_sim.spawn_problems(fixture, wrong),
                         ["retail had 2 from the start: the script never brings it out", "brings 1 out 2 times, retail 1"])

    def test_on_setup_spawns_count(self):
        # Spawned in onSetup, before the opening cutscene (The Rematch's line-up): there from the start too.
        fixture = {"npcs": {"1": {"spawn": None}}, "events": []}
        self.assertEqual(battle_sim.spawn_problems(fixture, [(battle_sim.SETUP_CLOCK, "spawn_bnpc", (1,))]), [])

    def test_pools(self):
        # Quest battle 86's bombs: one of three layouts at random each time; any of a pool matches any other.
        fixture = {"npcs": {"7": {"spawn": 10.0}, "8": {"spawn": 20.0}}, "pools": [[7, 8, 9]],
                   "events": [[10.0, "spawn", 7], [20.0, "spawn", 8], [30.0, "spawn", 7]]}
        calls = [(10.0, "spawn_bnpc", (9,)), (20.0, "spawn_bnpc", (9,)), (30.5, "spawn_bnpc", (8,))]
        self.assertEqual(battle_sim.spawn_problems(fixture, calls), [])
        self.assertEqual(battle_sim.compare(fixture, calls, battle_sim.SimResult(86, None)), [])
        too_many = calls + [(40.0, "spawn_bnpc", (7,))]
        self.assertEqual(battle_sim.spawn_problems(fixture, too_many), ["brings 7 out 4 times, retail 3"])


class LintLayerTerritoryTest(unittest.TestCase):
    """Bob's mark of 2026-11-14: Mor Dhona's enemies (recorded in territory 156) stood in Castrum Centri as Escape
    from Castrum Centri has it (335, the same level), where retail has no battle NPC."""

    def test_a_retail_layer_of_battle_npcs_names_its_territory(self):
        npc = {"layout_id": 4296110, "data": {"type": "battle_npc", "base_id": 63}}
        node = {"layout_id": 1, "data": {"type": "gathering_point", "base_id": 30001}}
        dropins = {
            "lak.json": {"layers": [{"name": "BNPCS_RETAIL", "objects": [npc]},
                                    {"name": "QB_ManFst407_001", "objects": [npc]}]},
            "ok.json": {"layers": [{"name": "BNPCS_RETAIL", "territories": [156], "objects": [npc]},
                                   {"name": "GATHERING_RETAIL", "objects": [node]}]},
        }
        problems = lint.unplaced_layers(dropins)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("lak.json layer BNPCS_RETAIL", problems[0])

    def test_the_drop_in_maker_names_the_territory(self):
        from questkit import chronofoil_dropin
        dropin, _ = chronofoil_dropin.build({}, "bg/x/level/planmap.lgb", territory=156)
        self.assertEqual(dropin["layers"][0]["territories"], [156])
        self.assertEqual(list(dropin["layers"][0])[:2], ["name", "territories"])


class BattleSimLineUpTest(unittest.TestCase):
    """Every Little Thing She Does Is Magitek (quest battle 64), Bob's mark of 2026-11-14: retail's reaper never moved
    or acted in three runs and two event NPCs stood beside it; the script had the reaper as a tank and no one standing
    for the two, and passed."""

    REGISTRY = {"309": {
        "4277127": {"base": 1958, "visits": 3, "moved": True, "acted": True},
        "4277157": {"base": 1877, "visits": 3, "moved": False, "acted": False},
        "4277249": {"kind": 3, "base": 1007075, "visits": 3},
        "4277250": {"kind": 3, "base": 1007076, "visits": 3, "late": True},
        "4277999": {"kind": 3, "base": 1007099, "visits": 1},  # in one run only: not asked for
    }}
    FIXTURE = {"npcs": {"4277127": {}, "4277157": {}}, "events": [[60.0, "won"]]}

    def test_event_npcs_and_still_npcs(self):
        start = battle_sim.SETUP_CLOCK
        calls = [(start, "spawn_bnpc", (4277127,)), (start, "spawn_bnpc", (4277157,))]
        problems = battle_sim.line_up_problems(self.FIXTURE, calls, self.REGISTRY)
        self.assertEqual(len(problems), 3, problems)
        self.assertIn("event NPC 4277249 (ENpcBase 1007075)", problems[0])
        self.assertIn("event NPC 4277250", problems[1])
        self.assertIn("4277157 never moved or acted (3 runs)", problems[2])
        calls += [(start, "hold_bnpc", (4277157,)), (start, "spawn_bnpc", (4277249,)),
                  (40.0, "spawn_bnpc", (4277250,))]
        self.assertEqual(battle_sim.line_up_problems(self.FIXTURE, calls, self.REGISTRY), [])
        # Let go again, it isn't held.
        self.assertEqual(len(battle_sim.line_up_problems(
            self.FIXTURE, calls + [(5.0, "hold_bnpc", (4277157, False))], self.REGISTRY)), 1)

    def test_someone_who_comes_later_isn_t_asked_of_a_lost_run(self):
        lost = dict(self.FIXTURE, events=[])
        calls = [(0.0, "spawn_bnpc", (4277157,)), (0.0, "hold_bnpc", (4277157,)), (0.0, "spawn_bnpc", (4277249,))]
        self.assertEqual(battle_sim.line_up_problems(lost, calls, self.REGISTRY), [])
        self.assertEqual(len(battle_sim.line_up_problems(self.FIXTURE, calls, self.REGISTRY)), 1)

    def test_a_battle_s_own_event_objects(self):
        # Escape from Castrum Centri's battle (65), Bob's mark of 2026-11-14 ("missing effects behind captives"):
        # retail had two event objects of the battle's by the bound Scions in all five runs, each with event state 1
        # and its own layout ID as the second argument; the script brought neither out and passed. One that comes
        # during a battle (In the Eyes of Gods and Men's rosary) is held to the same state and argument.
        registry = {"305": {
            "4278226": {"base": 2172, "visits": 5, "moved": True, "acted": True},
            "4307829": {"kind": 7, "base": 2002427, "state": 1, "args2": 4307829, "visits": 5},
            "4285063": {"kind": 7, "base": 2002279, "state": 1, "args2": 4285063, "late": True, "visits": 4},
        }}
        fixture = {"npcs": {"4278226": {}}, "events": [[60.0, "won"]]}
        start = battle_sim.SETUP_CLOCK
        calls = [(start, "spawn_bnpc", (4278226,))]
        problems = battle_sim.line_up_problems(fixture, calls, registry)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("event object 4307829 (EObj 2002427)", problems[0])
        calls.append((start, "spawn_eobj", (2002427, None, 4307829, 1)))
        self.assertEqual(battle_sim.line_up_problems(fixture, calls, registry), [])
        problems = battle_sim.line_up_problems(fixture, calls + [(9.0, "spawn_eobj", (2002279, None))], registry)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("event state 1 and second argument 4285063", problems[0])

    def test_an_unseen_npc_is_brought_into_view(self):
        # Escape from Castrum Centri's field generators (Bob's mark of 2026-11-14): their drop-in has retail's
        # display flags, INVISIBLE among them, and the script spawned them and never brought them into view.
        fixture = {"npcs": {"4286888": {}}, "events": [[60.0, "won"]]}
        calls = [(5.0, "spawn_bnpc", (4286888,)), (5.0, "hold_bnpc", (4286888,))]
        problems = battle_sim.line_up_problems(fixture, calls, {}, invisible={4286888})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("spawns unseen", problems[0])
        calls.append((5.0, "appear_bnpc", (4286888, 142, 0.8)))
        self.assertEqual(battle_sim.line_up_problems(fixture, calls, {}, invisible={4286888}), [])
        self.assertIn(4286888, battle_sim.dropin_invisible())

    def test_yells_weather_and_warps_where_a_fixture_has_them(self):
        # The same battle: its cutscene ended on a loading screen that never lifted (retail warps the player as it
        # ends), and it had neither retail's yells nor the weather forced with the cutscene. A fixture from a
        # Chronofoil run has the three; one without them (a Recorder file) doesn't hold a script to them.
        result = battle_sim.SimResult(65, None)
        calls = [(1.0, "set_sequence", (2,)), (9.0, "yell", (4278277, 1693)),
                 (37.0, "set_weather", (2, 20, True)), (40.5, "warp_players", (-486.64, -3.22, -262.44, 0.689))]
        chronofoil = {"npcs": {}, "events": [[1.0, "sequence", 2], [8.08, "yell", 1693], [36.21, "weather", 2],
                                             [41.18, "warp"]]}
        self.assertEqual(battle_sim.compare(chronofoil, calls, result), [])
        problems = battle_sim.compare(chronofoil, calls[:1], result)
        self.assertEqual([p.split(" at ")[0] for p in problems], ["yell 1693", "weather 2", "warp"])
        recorder = {"npcs": {}, "events": [[1.0, "sequence", 2]]}
        self.assertEqual(battle_sim.compare(recorder, calls, result), [])
        # A weather that isn't forced is the zone's own, and not an event.
        self.assertEqual(battle_sim.script_events([(5.0, "set_weather", (3, 20, False))]), [])

    def test_still_role_holds(self):
        # The framework's `still = true`: held as it comes out, never sent after anyone.
        script = repo.ROOT / "resources" / "scripts" / "content" / "questbattle" / "64.lua"
        text = script.read_text()
        self.assertIn("BATTLE:ally(BNPC_WORN, { still = true })", text)
        fixture = json.loads((repo.ROOT / "tools" / "questkit" / "battles" / "64.json").read_text())
        result = battle_sim.simulate(fixture)
        self.assertTrue(result.ok, result.problems)


class BattleSimPlayerTest(unittest.TestCase):
    """battle-sim gives a script the player's health as retail's last seen value (it jumps, so no interpolating), and
    a fixture can give one event more slack than the rest."""

    def test_player_health_and_tolerances(self):
        curve = [[0.0, 100.0], [93.89, 13.2], [94.15, 100.0]]
        self.assertEqual(battle_sim._health_then(curve, 94.0), 13.2)
        self.assertEqual(battle_sim._health_then(curve, 94.2), 100.0)
        fixture = {"tolerance": 2.0, "tolerances": {"talk 86": 4.5}, "npcs": {},
                   "events": [[80.9, "talk", 86], [10.0, "talk", 82]]}
        calls = [(77.0, "battle_talk", [1, 2, 86, 3]), (13.0, "battle_talk", [1, 2, 82, 3])]
        problems = battle_sim.compare(fixture, calls, battle_sim.SimResult(1, None))
        self.assertEqual(problems, ["talk 82: 13.0 s, retail 10.0 s"])

    def test_positions(self):
        """Positions are the last one recorded at or before the time, the origin before any (or without any.)"""
        path = [[1.0, 10.0, 2.0, 30.0], [3.0, 11.0, 2.0, 31.0]]
        self.assertEqual(battle_sim._position_then(path, 0.5), (0.0, 0.0, 0.0))
        self.assertEqual(battle_sim._position_then(path, 2.9), (10.0, 2.0, 30.0))
        self.assertEqual(battle_sim._position_then(path, 3.0), (11.0, 2.0, 31.0))
        self.assertEqual(battle_sim._position_then(None, 5.0), (0.0, 0.0, 0.0))

    def test_placed(self):
        """A fixture's `placed` holds the script to where retail's helpers cast from: Cape Westwind's row was the one
        nearest the player (the first for Bob's Paladin, capture 178b0de0 of 2026-11-18), and the script's was always
        the second."""
        fixture = {"tolerance": 2.0, "placed": [[10.0, 28865, -698.45, -819.61], [11.0, 28865, -692.16, -816.56]]}
        right = [(10.5, "warp_bnpc", [0, -698.45, 66.18, -819.61, 3.14]), (10.5, "actor_use_action", [0, 28865]),
                 (11.5, "warp_bnpc", [0, -692.16, 65.42, -816.56, 3.14]), (11.5, "actor_use_action", [0, 28865])]
        self.assertEqual(battle_sim.placed_problems(fixture, right), [])
        wrong = [(10.5, "warp_bnpc", [0, -702.39, 66.33, -811.52, 3.14]), (10.5, "actor_use_action", [0, 28865]),
                 (11.5, "warp_bnpc", [0, -692.16, 65.42, -816.56, 3.14]), (11.5, "actor_use_action", [0, 28865]),
                 (30.0, "actor_use_action", [0, 28865]),
                 # Another action than retail's helpers used isn't the fixture's to judge.
                 (30.0, "actor_use_action", [0, 28867, 5])]
        self.assertEqual(battle_sim.placed_problems(fixture, wrong), [
            "action 28865 at 10.0 s: retail's from (-698.5, -819.6), the script's from (-702.4, -811.5)",
            "action 28865 from (-692.2, -816.6) at 30.0 s: retail didn't"])
        self.assertEqual(battle_sim.placed_problems(fixture, []), [
            "action 28865 from (-698.5, -819.6) at 10.0 s on retail: the script never did it",
            "action 28865 from (-692.2, -816.6) at 11.0 s on retail: the script never did it"])
        self.assertEqual(battle_sim.placed_problems({"tolerance": 2.0}, wrong), [])

    def test_an_aimed_cast_is_placed_where_its_aimed(self):
        """The Path Infernal's duty's charge: its helper stands where the enemy did and its ActorCast names the wall
        (Bob's Chronofoil capture d9454551: 35038 cast "at" (14.11, -14.15) from (-7.0, -5.5)). A script that aims
        it there (`aim_action`) is the one that matches."""
        fixture = {"tolerance": 2.0, "placed": [[86.5, 35038, 14.11, -14.15]]}
        aimed = [(86.5, "warp_bnpc", [0, -6.97, 0.02, -5.45, 1.9]),
                 (86.5, "aim_action", [0, 35038, 14.12, 0.0, -14.12]), (86.5, "actor_use_action", [0, 35038])]
        self.assertEqual(battle_sim.placed_problems(fixture, aimed), [])
        unaimed = [aimed[0], aimed[2]]
        self.assertEqual(battle_sim.placed_problems(fixture, unaimed), [
            "action 35038 at 86.5 s: retail's from (14.1, -14.2), the script's from (-7.0, -5.5)"])
        # An aim for another action isn't this cast's.
        other = [aimed[0], (86.5, "aim_action", [0, 35039, 14.12, 0.0, -14.12]), aimed[2]]
        self.assertEqual(len(battle_sim.placed_problems(fixture, other)), 1)

    def test_what_a_fixture_keeps_of_the_player_and_the_client(self):
        """The Path Infernal's duty (Bob, 2026-12-06): the script answers the player's dodges, their own 34515 and the
        client's side of two quick time events, none of which a fixture had. A run gives them (`evaded`,
        `player_actions`, `client`), and `unscripted` leaves out what the script isn't held to."""
        run = {"Actors": {"1": {"Kind": "battle npc", "LayoutId": 77, "MaxHp": 1000, "Seen": 0.0},
                          "9": {"Kind": "you", "MaxHp": 100, "Seen": 0.0}},
               "Controls": [{"S": 5.0, "Id": 0, "Category": battle_sim.CONTROL_DIRECTOR,
                             "Params": [1, battle_sim.DUTY_COMMENCE, 0]},
                            {"S": 14.0, "Id": 9, "Category": battle_sim.CONTROL_EVADED, "Params": [0, 0, 0, 0]},
                            # (`[3]` is a quick time event's, not a dodge; and another's isn't the player's.)
                            {"S": 15.0, "Id": 9, "Category": battle_sim.CONTROL_EVADED, "Params": [3, 0, 0, 0]},
                            {"S": 16.0, "Id": 1, "Category": battle_sim.CONTROL_EVADED, "Params": [0, 0, 0, 0]}],
               "Samples": [], "Actions": [
                   {"S": 20.0, "Source": 9, "Action": 34515, "Targets": []},
                   {"S": 21.0, "Source": 9, "Action": 132, "Targets": []}],
               "Events": [{"S": 30.0, "Kind": "client", "Id": 0, "Text": "talk object 2013511 handler 0x000F0459"},
                          {"S": 30.5, "Kind": "client", "Id": 0, "Text": "walk in finished 1"},
                          {"S": 38.5, "Kind": "client", "Id": 0,
                           "Text": "director trigger 2147483650 argument 0"}]}
        fixture = battle_sim.fixture_from_run(run, 5066)
        self.assertEqual(fixture["evaded"], [9.0])
        self.assertEqual(fixture["player_actions"], [[15.0, 34515]])
        self.assertEqual(fixture["client"], [[25.0, "gimmick", 2013511], [25.5, "walk_in", 1],
                                             [33.5, "trigger", 2147483650, 0]])
        self.assertIn(34515, battle_sim.heard_actions())
        self.assertNotIn(34790, battle_sim.heard_actions())
        # `unscripted`: retail's and the script's of those are both left out.
        fixture = {"npcs": {}, "events": [[1.0, "yell", 16239], [2.0, "yell", 16240]],
                   "unscripted": {"yell": [16239]}}
        result = battle_sim.SimResult(5066, None)
        self.assertEqual(battle_sim.compare(fixture, [(2.0, "yell", [1, 16240])], result), [])
        self.assertEqual(battle_sim.compare(fixture, [(1.0, "yell", [1, 16239]), (2.0, "yell", [1, 16240])], result),
                         [])
        self.assertEqual(len(battle_sim.compare(dict(fixture, unscripted={}), [(2.0, "yell", [1, 16240])], result)),
                         1)

    def test_the_path_infernals_duty_against_its_five_runs(self):
        """Bob, 2026-12-06: "do the duty with 5 passes". The script against every run of the capture (d9454551): the
        clear, and the four the player fell in, one of them past the gate with the enemy at 69.7 %."""
        runs = {path.name: json.loads(path.read_text()) for path in battle_sim.BATTLES.glob("5066*.json")}
        self.assertEqual(len(runs), 5)
        results = {name: battle_sim.simulate(fixture) for name, fixture in runs.items()}
        for name, result in results.items():
            self.assertIsNone(result.error, name)
            self.assertEqual(result.problems, [], name)

        def talks(name, text):
            return [t for t, call, args in results[name].calls if call == "battle_talk" and args[2] == text]

        # The hint comes with each dodge until 34515 has been used: twice in the clear, once in the others.
        self.assertEqual(len(talks("5066.json", 37914)), 2)
        for name in runs:
            if name != "5066.json":
                self.assertEqual(len(talks(name, 37914)), 1, name)
                self.assertEqual(len(talks(name, 37915)), 1, name)  # the player fell
        clear = results["5066.json"].calls
        # The charge goes to the wall's point of twenty-four nearest the line through the player: 135 and -75
        # degrees in the clear.
        aims = [(round(args[2], 1), round(args[4], 1)) for _, call, args in clear
                if call == "aim_action" and args[1] == 35037]
        self.assertEqual(aims, [(14.1, -14.1), (-19.3, 5.2)])
        # Both quick time events wait for the client: QTEActivate, the input, and the end as it answers.
        commands = [(round(t, 1), args[0]) for t, call, args in clear
                    if call == "command" and args[0] in (0x80000008, 0x8000000A, 0x80000009)]
        self.assertEqual([command for _, command in commands],
                         [0x80000008, 0x8000000A, 0x80000009, 0x80000008, 0x8000000A, 0x80000009])
        answers = [asked[0] for asked in runs["5066.json"]["client"] if asked[1] == "trigger"]
        self.assertAlmostEqual(commands[2][0], answers[0], delta=0.6)
        self.assertAlmostEqual(commands[5][0], answers[1], delta=0.6)
        # The first's object is usable only until it's taken, and the player is walked to their place.
        states = [list(args[2].values()) for _, call, args in clear if call == "eobj_control"]
        self.assertEqual(states, [[0], [7]])
        self.assertEqual(len([1 for _, call, _ in clear if call == "walk_in_event"]), 1)
        # Won at the enemy's floor, into the quest's sequence 2, 408 s in.
        won = [(t, args[0]) for t, call, args in clear if call == "complete_quest_battle"]
        self.assertEqual(len(won), 1)
        self.assertEqual(won[0][1], 2)
        self.assertAlmostEqual(won[0][0], 407.8, delta=1.0)
        # The run that was above 65 % at the gate did the three more first: its leap east 29.5 s later.
        gated = [t for t, call, args in results["5066-d9454551-12.json"].calls
                 if call == "aim_action" and args[1] == 35053]
        ungated = [t for t, call, args in clear if call == "aim_action" and args[1] == 35053]
        pulled = {name: min(talks(name, 37901)) for name in runs}
        self.assertAlmostEqual(ungated[0] - pulled["5066.json"], 98.0, delta=1.0)
        self.assertAlmostEqual(gated[0] - pulled["5066-d9454551-12.json"], 127.5, delta=1.0)

    def test_cape_westwinds_push_waits_for_the_line_behind_the_spots(self):
        """Below 15 % as a round's 28868 began, retail's boss still cast the 28870 that comes 5.2 s behind it and
        leapt as that one's lock ended (306.95 s into Bob's Chronofoil capture 178b0de0, visit 0.6); the script's
        clock gave way as soon as 28868's own lock was over, six seconds early. And each of the first part's talks
        comes once."""
        fixture = json.loads((battle_sim.BATTLES / "5060-178b0de0-6.json").read_text())
        result = battle_sim.simulate(fixture)
        self.assertIsNone(result.error)
        pushes = [t for t, name, args in result.calls if name == "restart_timeline" and args[1] == 33425]
        self.assertEqual(len(pushes), 1)
        self.assertAlmostEqual(pushes[0], 306.95, delta=0.6)
        talks = [args[2] for _, name, args in result.calls if name == "battle_talk"]
        for text in (33403, 33402, 33424, 33427):
            self.assertEqual(talks.count(text), 1, text)

    def test_cape_westwinds_marks_of_the_second_test(self):
        """Bob's marks of 2026-11-18 on the script: "he used his ground effect during the stage transition" (28874
        went on after the four fell: the boss's clock stops and his cast with it as the last falls), and "third stage
        chain doesn't work" (the helper that draws the player in stands 2.5 yalms in front of him, not on the
        player.) His leap carries where it lands (the leap itself has no cast, so the simulator never hears of it.)"""
        fixture = json.loads((battle_sim.BATTLES / "5060-178b0de0-6.json").read_text())
        result = battle_sim.simulate(fixture)
        self.assertIsNone(result.error)
        calls = result.calls
        last_fell = max(npc["death"] for layout, npc in fixture["npcs"].items() if layout != "9082104")
        second_part = next(t for t, name, args in calls if name == "battle_talk" and args[2] == 33410)
        stopped = [t for t, name, args in calls if name == "restart_timeline" and args[1] == 13811
                   and last_fell - 3.0 <= t < second_part]
        self.assertEqual(len(stopped), 1)
        self.assertLess(abs(stopped[0] - last_fell), 3.0)
        self.assertTrue(any(name == "stop_cast" and t == stopped[0] for t, name, args in calls))
        pull = next(i for i, (t, name, args) in enumerate(calls)
                    if name == "actor_use_action" and args[1] == 28880)
        warp = calls[pull - 1]
        self.assertEqual((warp[1], warp[2][1:4]), ("warp_bnpc", [-686.75, 64.86, -813.9]))
        self.assertIn(("aim_action", [9082104, 28872, -689.02, 65.08, -815.03]),
                      [(name, args) for t, name, args in calls])

    def test_cape_westwinds_shield_shows(self):
        """Bob, 2026-11-18: "check the shield vfx, cause it was not working". Retail's 28866 gives the boss 680 with
        param 1 and 2195 with param 394 for 7 s in its own ActionEffect (his Chronofoil capture 178b0de0); the
        director gave both with param 0, and the second's param is the shield."""
        from lupa.lua54 import LuaRuntime
        lua = LuaRuntime(unpack_returned_tuples=True)
        given = []
        lua.globals().GIVEN = lambda *args: given.append(tuple(args))
        lua.execute("""function EffectsBuilder()
            return { gain_effect_self = function(_, status, param, duration) GIVEN(status, param, duration) end }
        end""")
        lua.execute((repo.SCRIPTS / "actions" / "288" / "CapeWestwindBoss_28866.lua").read_text())
        lua.globals().doAction(None, False)
        self.assertEqual(given, [(680, 1, 7.0), (2195, 394, 7.0)])
        director = (repo.SCRIPTS / "content" / "questbattle" / "5060.lua").read_text()
        self.assertNotIn("gain_effect(boss, STATUS_STANCE", director)

    def test_cape_westwinds_burning_ground(self):
        """Bob, 2026-11-18: "the AOE damage circle effect ... casts the burns enfeeblement on the person standing
        inside". Retail (his Chronofoil capture 178b0de0, from talk 33414): 3008's first stack on the boss and 2194 on
        the player at 7.7 s, the ground's object at 8.0 s, 1541 for about 150 every 3 s; the script gave 2194 to
        anyone, with no tick and no object, and 3008's first stack at 9.5 s. Off the ground, no status."""
        fixture = json.loads((battle_sim.BATTLES / "5060-178b0de0-6.json").read_text())
        began = next(event[0] for event in fixture["events"] if event[1:] == ["talk", 33414])

        def last_part(fixture):
            result = battle_sim.simulate(fixture)
            self.assertIsNone(result.error)
            return [(round(t - began, 1), name, args) for t, name, args in result.calls if t >= began - 1.0]

        calls = last_part(fixture)
        stacks = [(t, args[2]) for t, name, args in calls if name == "gain_effect" and args[1] == 3008]
        self.assertEqual([stack for _, stack in stacks], [1, 2, 3, 4, 5])
        for (t, _), retail in zip(stacks, (7.7, 22.5, 35.7, 48.9, 62.0)):
            self.assertAlmostEqual(t, retail, delta=1.0)
        burns = [(t, args[2:]) for t, name, args in calls if name == "gain_effect" and args[1] == 2194]
        self.assertEqual([args for _, args in burns], [[0, 0, 150]])
        self.assertAlmostEqual(burns[0][0], 7.7, delta=1.0)
        ground = [(t, args) for t, name, args in calls if name == "spawn_eobj"]
        self.assertEqual(len(ground), 1)
        self.assertAlmostEqual(ground[0][0], 8.0, delta=1.0)
        self.assertEqual(ground[0][1][0], 2012827)
        self.assertEqual(ground[0][1][2:], [0x00500003, 0, 5])
        self.assertTrue(any(name == "eobj_control" and args == [2012827, 106, {1: 7}] for _, name, args in calls))
        # "boss is using melee when he shouldn't": his auto-attacks are stopped while the four are out and from the
        # cutscene on, and let go for the second part between.
        result = battle_sim.simulate(fixture)
        holds = [(name, args[1] if name == "hold_attacks" else args[2]) for t, name, args in result.calls
                 if name == "hold_attacks" or (name == "battle_talk" and args[2] in (33404, 33410, 33414))]
        self.assertEqual(holds, [("hold_attacks", True), ("battle_talk", 33404), ("battle_talk", 33410),
                                 ("hold_attacks", False), ("hold_attacks", True), ("battle_talk", 33414)])
        # Someone who isn't standing on it (20 yalms off for the whole part) isn't burned.
        away = json.loads(json.dumps(fixture))
        away["positions"]["player"] = [point if point[0] < began else [point[0], -670.0, 63.5, -800.0]
                                       for point in away["positions"]["player"]]
        self.assertFalse([1 for _, name, args in last_part(away) if name == "gain_effect" and args[1] == 2194])

    def test_the_last_battles_lightning_is_left_and_goes_off_when_walked_into(self):
        """Bob, 2026-11-28: "even simple floor attacks are not being displayed like Dark Thunder". Retail (his
        Chronofoil captures 9ba7d981, 6320ae56 and 50e72631): seven objects of EObj 2012984 4.7 s after the helpers'
        29329 begin, gone together 19.6 s after (24.6 the second time), and the one a player walked into alone, with a
        helper's 29330 from its spot. The script had no objects, and 29330 from all seven spots at 7.7 s."""
        fixture = json.loads((battle_sim.BATTLES / "5061-6320ae56.json").read_text())

        def lightning(fixture):
            result = battle_sim.simulate(fixture)
            self.assertIsNone(result.error)
            calls = result.calls
            first = next(t for t, name, args in calls if name == "actor_use_action" and args[1:] == [29329])
            return [(round(t - first, 1), name, args) for t, name, args in calls
                    if (name in ("spawn_eobj", "eobj_control", "delete_eobj") and args[0] == 2012984)
                    or (name == "actor_use_action" and args[1:] == [29330])]

        calls = lightning(fixture)
        spawned = [(t, args) for t, name, args in calls if name == "spawn_eobj"]
        self.assertEqual(len(spawned), 14)
        self.assertEqual({t for t, _ in spawned[:7]}, {4.7})
        self.assertEqual(sorted(args[2] >> 16 for _, args in spawned[:7]), list(range(0x50, 0x57)))
        self.assertTrue(all(args[2] & 0xFFFF == 3 and args[3:] == [0, 5, 1.571] for _, args in spawned))
        gone = [t for t, name, args in calls if name == "eobj_control"]
        self.assertEqual(gone[:7], [19.6] * 7)
        self.assertEqual(len([1 for _, name, _ in calls if name == "delete_eobj"]), 14)
        self.assertFalse([1 for _, name, _ in calls if name == "actor_use_action"])
        # Standing on one of the spots: that one goes off as it comes, alone.
        on_it = json.loads(json.dumps(fixture))
        on_it["positions"]["player"] = [[point[0], -694.0, -185.53, 484.0] for point in on_it["positions"]["player"]]
        calls = lightning(on_it)
        sprung = [(t, args) for t, name, args in calls if name == "actor_use_action"]
        self.assertTrue(4.7 <= sprung[0][0] <= 5.2, sprung[:1])
        first_controls = [(t, args[3]) for t, name, args in calls if name == "eobj_control" and t < 19.0]
        self.assertEqual([(t, (at["x"], at["z"])) for t, at in first_controls], [(sprung[0][0], (-694.0, 484.0))])
        self.assertEqual(len([1 for t, name, _ in calls if name == "eobj_control" and t == 19.6]), 6)

    def test_the_last_battles_player_goes_through_its_middle_as_retail(self):
        """Bob, 2026-11-28: "lahabrea cutscene broken not displaying at all how it should", "warrior of light not
        displayed at all how they was in retail", "chain vfx still showing around me unlike retail". Retail's player
        (three runs): ActionTimeline 8548 and the chains' status 1614 off before the blow that fells them, 2397 as
        they lie, up at 301.75 with 418 and 2056, 2999 off at 312.3. The script had them up at 312.3 and nothing
        else."""
        fixture = json.loads((battle_sim.BATTLES / "5061-9ba7d981.json").read_text())
        result = battle_sim.simulate(fixture)
        self.assertIsNone(result.error)
        pulled = next(t for t, name, args in result.calls if name == "actor_use_action" and args[1:] == [29329]) - 16.3
        player = battle_sim.PLAYER_ID
        seen = {}
        for t, name, args in result.calls:
            key = None
            if name == "actor_control" and args[0] == player:
                key = ("control", args[1], args[2][1])
            elif name in ("gain_effect", "lose_effect") and args[0] == player:
                key = (name, args[1])
            elif name in ("revive_players",) or (name == "log_message" and args[0] in (9344, 10079, 10080)):
                key = (name, args[0] if args else None)
            if key is not None:
                seen.setdefault(key, []).append(round(t - pulled, 1))
        want = {("control", 263, 1): 221.3, ("control", 240, 0): 228.2, ("control", 407, 8548): 246.95,
                ("lose_effect", 1614): 247.3, ("gain_effect", 2526): 248.0, ("gain_effect", 2397): 271.9,
                ("lose_effect", 2397): 300.7, ("log_message", 9344): 301.75, ("gain_effect", 418): 301.75,
                ("control", 1529, 77): 301.75, ("gain_effect", 2056): 301.75, ("control", 263, 0): 312.3}
        for key, at in want.items():
            self.assertIn(key, seen)
            self.assertAlmostEqual(seen[key][0], at, delta=0.6, msg=str(key))
        self.assertAlmostEqual(seen[("revive_players", None)][0], 301.75, delta=0.6)
        self.assertEqual(len(seen[("log_message", 10079)]), 2)
        self.assertEqual(len(seen[("log_message", 10080)]), 2)

    def test_the_last_battles_boss_is_held_through_its_middle_and_its_second_part_goes_round(self):
        """Bob, 2026-11-29: "the lil cutscene here does not have lahabrea where he should", "I was getting attacked
        during it", "the second phase of the fight doesn't have a scripted timeline ... he's just attacking without
        reason", "the ending cutscene couldn't be more wrong". Retail's boss stood still and did nothing of his own
        from 167 to 316 s; its second part's casts from 493.7 s were those from 328.1 s again; its closing scene had
        two parameters."""
        fixture = json.loads((battle_sim.BATTLES / "5061-9ba7d981.json").read_text())
        script = (battle_sim.repo.ROOT / "resources/scripts/content/questbattle/5061.lua").read_text()
        self.assertIn("FINISH_SCENE_PARAMS = { 0, 165 }", script)
        self.assertIn("nil, FINISH_SCENE_PARAMS)", script)
        result = battle_sim.simulate(fixture)
        self.assertIsNone(result.error)
        calls = result.calls
        pulled = next(t for t, name, args in calls if name == "actor_use_action" and args[1:] == [29329]) - 16.3
        held = [(round(t - pulled, 1), args[1:]) for t, name, args in calls if name == "hold_bnpc" and args[0] == 9161273]
        self.assertEqual([args for _, args in held], [[], [False]])
        self.assertAlmostEqual(held[0][0], 175.8, delta=0.8)
        self.assertAlmostEqual(held[1][0], 312.7, delta=0.6)
        engaged = [round(t - pulled, 1) for t, name, args in calls if name == "engage_bnpc"]
        self.assertAlmostEqual(engaged[0], 315.9, delta=0.6)

        # Left to run on, the stretch from 357.1 to 520.6 s comes again.
        longer = json.loads(json.dumps(fixture))
        for key in ("duration", "ends", "won_at", "boss_dead_at"):
            if isinstance(longer.get(key), (int, float)):
                longer[key] = longer[key] + 200
        result = battle_sim.simulate(longer)
        restarts = [(round(t - pulled, 1), args) for t, name, args in result.calls if name == "restart_timeline"]
        again = [entry for entry in restarts if len(entry[1]) == 3 and entry[1][2] > 40]
        if result.calls[-1][0] - pulled > 525:
            self.assertTrue(again)
            self.assertAlmostEqual(again[0][0], 520.85, delta=0.6)
            self.assertAlmostEqual(again[0][1][2], 44.65, delta=0.01)

    def test_heart_of_the_forests_guards_heal_below_65(self):
        """Bob, 2026-11-18: "the balance of this battle seemed a tad different then in retail". Retail's three guards
        never healed the one who prays above 64 % (three runs, his Chronofoil capture 667a68c5: the first Cure 30.6
        to 33.4 s after sequence 2); the script's Cured from 100 %, from the first second. They Stoneskin from the
        start, as retail's did (4.1 s in.)"""
        for name in ("76", "76-lost-20", "76-lost-22"):
            fixture = json.loads((battle_sim.BATTLES / f"{name}.json").read_text())
            result = battle_sim.simulate(fixture)
            self.assertIsNone(result.error)
            began = next(event[0] for event in fixture["events"] if event[1:] == ["sequence", 2])
            used = [(t - began, args[1]) for t, call, args in result.calls
                    if call == "use_action" and len(args) > 1 and args[1] in (120, 135, 129)]
            first_heal = min(t for t, action in used if action in (120, 135))
            self.assertGreater(first_heal, 27.0, name)
            self.assertLess(first_heal, 40.0, name)
            self.assertLess(min(t for t, action in used if action == 129), 5.0, name)

    def test_placed_from_a_run(self):
        """A run's helpers (battle NPCs with no layout ID) give `placed` and everyone's positions; a few HP isn't the
        floor's 0.1 %."""
        run = {"Actors": {"1": {"Kind": "battle npc", "LayoutId": 77, "MaxHp": 24609, "Seen": 0.0},
                          "2": {"Kind": "battle npc", "LayoutId": 0, "MaxHp": 44, "Seen": 0.0},
                          "9": {"Kind": "you", "MaxHp": 100, "Seen": 0.0}},
               "Controls": [{"S": 5.0, "Id": 0, "Category": battle_sim.CONTROL_DIRECTOR,
                             "Params": [1, battle_sim.DUTY_COMMENCE, 0]}],
               "Samples": [{"S": 6.0, "Id": 9, "Hp": 100, "P": [1.0, 2.0, 3.0]},
                           {"S": 6.2, "Id": 9, "Hp": 100, "P": [1.1, 2.0, 3.0]},
                           {"S": 7.0, "Id": 9, "Hp": 100, "P": [4.0, 2.0, 3.0]},
                           {"S": 6.0, "Id": 1, "Hp": 32, "P": [5.0, 6.0, 7.0]},
                           {"S": 8.0, "Id": 1, "Hp": 1, "P": [5.0, 6.0, 7.0]}],
               "Events": [{"S": 9.0, "Kind": "cast", "Id": 2,
                           "Text": "action 28865 spell 28865 type 1 on 3758096384 3.70s at -698.45, 66.18, -819.61 "
                                   "facing -3.142 omen delay 0 interruptible False"},
                          # One cast on the player says where the player stands, not the helper: left out.
                          {"S": 9.5, "Kind": "cast", "Id": 2,
                           "Text": "action 28880 spell 28880 type 1 on 9 0.20s at -680.02, 63.87, -810.64 "
                                   "facing -2.024 omen delay 0 interruptible False"}]}
        fixture = battle_sim.fixture_from_run(run, 5060)
        self.assertEqual(fixture["placed"], [[4.0, 28865, -698.45, -819.61]])
        self.assertEqual(fixture["positions"]["player"], [[1.0, 1.0, 2.0, 3.0], [2.0, 4.0, 2.0, 3.0]])
        self.assertEqual(fixture["positions"]["77"], [[1.0, 5.0, 6.0, 7.0]])
        self.assertEqual(fixture["npcs"]["77"]["hp"], [[1.0, 0.2], [3.0, 0.1]])


class CaptureTools(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        base = recording.parse_time(at(0))
        lines = [
            packet(base + 0.0, "out", "PlayerSetup"),
            packet(base + 1.0, "out", "AcceptQuest", f"AcceptQuest {{ quest_id: {QUEST} }}"),
            update(base + 1.0, 255, "000000000000"),
            update(base + 1.05, 1, "000000000000"),
            packet(base + 10, "out", "EventNotice2", "", bytes.fromhex(notice_hex(0, []))[:12]),
            update(base + 10, 2, "000000000000"),
            update(base + 20, 2, "010000000000"),
            update(base + 20, 2, "010000000040"),  # flag 2 first: another order than retail
            packet(base + 20, "out", "EventNotice2", "", bytes.fromhex(notice_hex(1, [1, 2]))[:16]),
            packet(base + 50, "in", "StartTalkEvent", f"StartTalkEvent {{ actor_id: ObjectTypeId {{ object_id: "
                   f"ObjectId (77), object_type: EObjOrNpc }}, {handler('')} }}"),
            packet(base + 50, "out", "EventStart", f"EventStart(EventStart {{ {handler('')}, event_type: Talk }})"),
            packet(base + 50, "out", "EventScene2", f"EventScene2(EventScene {{ {handler('')}, scene: 5 }})"),
            packet(base + 60, "in", "Unknown", "Unknown { unk: [] }", bytes(72)),
        ]
        lines.append({"t": int((base + 61) * 1000), "dir": "note",
                      "text": "MARK the boss went the other way | zone 148 at (1.00, 2.00, 3.00) facing 0.000 | quests none"})
        captures = self.dir / "bundle" / "captures"
        captures.mkdir(parents=True)
        with gzip.open(captures / "zone-1-ClientId1.jsonl.gz", "wt") as out:
            for line in lines:
                out.write(json.dumps(line) + "\n")
        bundle = self.dir / "bundle"
        (bundle / "meta.json").write_text(json.dumps({"created": "2026-10-14T20:02:00+0000", "note": "stuck",
                                                      "build": {"short": "abc"}, "files": {}}))
        (bundle / "characters.json").write_text(json.dumps([{
            "character": {"name": "Tester", "actor_id": 5}, "volatile": {"zone_id": 148, "position": {}},
            "quest_summary": {"active": [{"id": QUEST, "sequence": 2, "variables": [1, 0, 0, 0, 0, 0x40]}]}}]))
        snapshots = bundle / "snapshots"
        snapshots.mkdir()
        (snapshots / "a.json").write_text(json.dumps({"character": "Tester", "client_time": "x", "conditions": [],
                                                      "quests": [{"id": QUEST, "sequence": 2,
                                                                  "variables_hex": "010000000000"}]}))
        (snapshots / "b.json").write_text(json.dumps({"character": "Tester", "client_time": "w", "label": "stuck: frozen",
                                                      "quests": [], "stuck": {
                                                          "conditions": ["Casting"], "animation_lock": 0.5,
                                                          "pending_item_moves": [],
                                                          "events": ["12:00:00.000 LogMessage 572"],
                                                          "hooks": {"actions refused": "ok", "log messages": "failed: x"}}}))
        (bundle / "server.log").write_text(
            "2026-10-14T20:01:00.000000Z  WARN kawari_world::server: Unknown Zone packet Unknown(856) recieved\n"
            "2026-10-14T20:01:01.000000Z ERROR kawari_world: Error while calling onTalk: attempt to index nil\n")
        self.bundle = Bundle(bundle)
        rec = self.dir / "rec"
        rec.mkdir()
        (rec / "quests.json").write_text(json.dumps(
            {"Version": 1, "Quests": {str(QUEST): {"Name": "Test", "Events": RETAIL_EVENTS}}}))
        (rec / "packets.json").write_text(json.dumps(
            {"Version": 1, "GameVersion": "2026.10.06.0000.0000", "Timeline": RETAIL_PACKETS}))
        self.recordings = recording.Recordings.open([rec])

    def test_triage(self):
        report = triage.triage(self.bundle)
        self.assertIn("> stuck", report)
        self.assertIn("**differ**", report)  # server UI8F 0x40, client 0x00
        self.assertIn("quest 9999, started", report)  # the event left open
        # (EventReturnHandler16 was the fork's 72-byte opcode until upstream took it, 2026-12.)
        self.assertIn("opcode 0 (72 bytes, the size of EventResume16", report)
        self.assertIn("Lua errors", report)
        self.assertIn("**Marks**", report)
        self.assertIn("the boss went the other way | zone 148", report)
        self.assertIn("What the client said was stopping the player", report)
        self.assertIn("`12:00:00.000 LogMessage 572`", report)
        self.assertIn("Hooks that failed", report)

    def test_compare(self):
        packets = self.bundle.packets()
        same, text = compare.compare(packets, self.recordings)
        self.assertIn("another order", text)
        self.assertIn("the capture ends before this", text)
        self.assertTrue(same, text)  # only an order difference, and the capture stops early

    def test_quest_states(self):
        states = [s for s in capture.quest_states(self.bundle.packets()) if s.kind == "update"]
        self.assertEqual(states[-1].variables.hex(), "010000000040")


def _battle_run():
    """A made-up quest battle: you and a guard (battalion 0) against a boss; two adds join at 10 s; the guard turns
    on the newest add, then the next once it dies; a healer heals the hurt guard; a statue never acts."""
    you, guard, healer, boss, add1, add2, statue = 1, 2, 3, 10, 11, 12, 13
    def actor(kind, name, layout, battalion, seen, hp=1000, died=None, pos=(0, 0, 0)):
        a = {"Kind": kind, "Name": name, "LayoutId": layout, "Battalion": battalion, "Level": 20, "MaxHp": hp,
             "Seen": seen, "LastSeen": 60.0, "Position": list(pos)}
        if died is not None:
            a["Died"] = died
        return a
    actors = {
        you: actor("you", "", 0, 0, 0.0),
        guard: actor("battle npc", "Guard", 100, 0, 0.0),
        healer: actor("battle npc", "Healer", 101, 0, 0.0),
        boss: actor("battle npc", "Boss", 200, 4, 0.0, pos=(10, 0, 0)),
        add1: actor("battle npc", "Add", 201, 4, 10.0, hp=300, died=20.0, pos=(5, 0, 0)),
        add2: actor("battle npc", "Add", 202, 4, 10.5, hp=300, pos=(20, 0, 0)),
        statue: actor("battle npc", "Statue", 300, 4, 0.0, pos=(50, 0, 0)),
    }
    samples = [{"S": 0.0, "Id": i, "Hp": a["MaxHp"], "P": a["Position"], "T": 0} for i, a in actors.items()]
    samples += [
        {"S": 1.0, "Id": guard, "T": boss},
        {"S": 11.0, "Id": guard, "T": add2},       # the newest add (add2 appeared at 10.5)
        {"S": 15.0, "Id": guard, "Hp": 400},
        {"S": 19.0, "Id": add1, "Hp": 0},
        {"S": 20.0, "Id": add1, "Dead": True},
        {"S": 30.0, "Id": add2, "Hp": 0, "Dead": True},
        {"S": 30.5, "Id": guard, "T": add1},       # add1 is already dead here: picked anyway (tests the "dead" path)
        {"S": 31.0, "Id": guard, "T": boss},
    ]
    actions = [
        {"S": 16.0, "Source": healer, "Action": 120, "Type": 1, "SourceHp": 1000,
         "Targets": [{"Id": guard, "Hp": 400, "MaxHp": 1000, "Effects": [[4, 300, 0, 0, 0, 0, 0]]}]},
        {"S": 12.0, "Source": guard, "Action": 7, "Type": 1, "SourceHp": 400,
         "Targets": [{"Id": add2, "Hp": 300, "MaxHp": 300, "Effects": [[3, 50, 0, 0, 0, 0, 0]]}]},
        {"S": 15.0, "Source": guard, "Action": 7, "Type": 1, "SourceHp": 400,
         "Targets": [{"Id": add2, "Hp": 250, "MaxHp": 300, "Effects": [[3, 50, 0, 0, 0, 0, 0]]}]},
    ]
    events = [{"S": 9.5, "Kind": "sequence", "Id": 0, "Text": "0x80030001 sequence 2"},
              {"S": 25.0, "Kind": "mark", "Id": 0, "Text": "guard stuck"}]
    layers = [{"File": "planmap.lgb", "LayerId": 7, "Name": "QB_TEST_001", "Objects": [
        {"Type": "BattleNPC", "Id": 201, "Name": "INIT_POP_2ND_01", "Transform": {},
         "Data": {"ParentData": {"MoveAi": 3}, "NormalAI": 42, "ServerPathId": 0}}]}]
    return {"Zone": "Test Zone", "Content": "Test Battle", "TerritoryId": 1, "ContentFinderCondition": 2,
            "Actors": {str(k): v for k, v in actors.items()}, "Samples": samples, "Actions": actions,
            "Events": events, "Controls": [], "Layers": layers}


class BattleReportTest(unittest.TestCase):
    def setUp(self):
        self.run = _battle_run()
        self.battle = battle.Battle(self.run)

    def test_waves_and_layout(self):
        waves = self.battle.waves()
        self.assertEqual([sorted(w) for _t, w in waves], [[2, 3, 10, 13], [11, 12]])
        info = self.battle.layout_info(201)
        self.assertEqual(info["layer"], "QB_TEST_001")
        self.assertEqual(info["NormalAI"], 42)
        self.assertEqual(info["MoveAi"], 3)

    def test_switch_reasons(self):
        reasons = self.battle.switch_reasons(2, 11.0, 10, 12)
        self.assertIn("newest enemy", reasons)
        self.assertIn("new one had just appeared", reasons)
        self.assertNotIn("old target dead or gone", reasons)
        reasons = self.battle.switch_reasons(2, 31.0, 11, 10)
        self.assertIn("old target dead or gone", reasons)

    def test_report(self):
        text = battle.report(self.run)
        self.assertIn("**2 appear**", text)
        self.assertIn("mark: guard stuck", text)
        self.assertIn("newest enemy: 1/", text)
        self.assertIn("healed targets were at 40–40% HP", text)
        self.assertIn("the most hurt of its side 1/1 times", text)
        self.assertIn("## Never acted", text)
        self.assertIn("Statue [300]", text.split("## Never acted")[1])
        self.assertIn("NormalAI 42", text)


class BattleFilesTest(unittest.TestCase):
    """Recorder 2.5 saves each battle to battles/<start>-<territory>-<what>.json.gz, with labels in index.json."""

    def _write(self, folder: Path):
        folder.mkdir(parents=True, exist_ok=True)
        first, second = _battle_run(), _battle_run()
        first["Start"], second["Start"] = "2026-10-17T01:00:00Z", "2026-10-17T02:00:00Z"
        # In the second run the guard goes for the boss instead of the newest add.
        second["Samples"] = [x if not (x["Id"] == 2 and x["S"] == 11.0) else {"S": 11.0, "Id": 2, "T": 11}
                             for x in second["Samples"]]
        names = ["20261017-010000-1-test-battle.json.gz", "20261017-020000-1-test-battle.json.gz"]
        for name, run in zip(names, (first, second)):
            (folder / name).write_bytes(gzip.compress(json.dumps(run).encode()))
        (folder / "index.json").write_text(json.dumps({"Battles": [{"File": names[1], "Label": "boss first"}]}))
        return names

    def test_folder_zip_and_labels(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "battles"
            names = self._write(folder)
            runs = battle.load_runs([folder])
            self.assertEqual(len(runs), 2)
            self.assertEqual(runs[1]["_label"], "boss first")
            # An unpacked export (battles/ inside) and a zip of it read the same.
            self.assertEqual(len(battle.load_runs([Path(tmp)])), 2)
            archive = Path(tmp) / "export.zip"
            with zipfile.ZipFile(archive, "w") as z:
                for name in names + ["index.json"]:
                    z.write(folder / name, f"battles/{name}")
            runs = battle.load_runs([archive])
            self.assertEqual([r.get("_label", "") for r in runs], ["", "boss first"])
            # A single file, and 2.4's battles.json.
            self.assertEqual(len(battle.load_runs([folder / names[0]])), 1)
            legacy = Path(tmp) / "battles.json"
            legacy.write_text(json.dumps({"Runs": [_battle_run(), _battle_run()]}))
            self.assertEqual(len(battle.load_runs([legacy])), 2)

    def test_across_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            self._write(folder)
            text = battle.across(battle.load_runs([folder]))
            self.assertIn("# Across 2 runs: Test Zone Test Battle", text)
            guard = text.split("## Guard [100]")[1].split("## ")[0]
            self.assertIn("newest enemy: 1/", guard)
            self.assertIn("In 2/2 runs", guard)
            statue = text.split("## Statue [300]")[1].split("## ")[0]
            self.assertIn("never acted in 2", statue)
            self.assertIn("(boss first)", text)


class BattleRecorder26Test(unittest.TestCase):
    """What Recorder 2.6 adds: setup, hook health, action names, enmity, tethers, event objects, actor controls."""

    def test_new_sections(self):
        run = _battle_run()
        run["Setup"] = {"JobName": "CNJ", "Level": 16, "SyncedLevel": 0, "LevelSynced": False, "ItemLevel": 18,
                        "Hp": 900, "MaxHp": 900, "Statuses": [[42, 0, 0]], "Party": [[6, 16, 1]], "ExplorerMode": False}
        run["Hooks"] = {"Casts": "ok, seen 4", "Map effects": "FAILED: its signature wasn't found in the game"}
        run["ActionInfo"] = {"120": {"Name": "Cure", "CastType": 1}}
        run["Enmity"] = [{"S": 1.0, "Yours": [], "Haters": [[10, 100]]}, {"S": 12.0, "Yours": [], "Haters": [[12, 100], [10, 80]]}]
        run["Samples"] = run["Samples"] + [{"S": 5.0, "Id": 10, "Tethers": [[17, 2]]}, {"S": 8.0, "Id": 10, "Tethers": []}]
        run["Events"] = run["Events"] + [{"S": 21.0, "Kind": "auto mark", "Id": 10, "Text": "Boss below 50%"},
                                         {"S": 22.0, "Kind": "object", "Id": 0, "Text": "Barrier shown, not targetable, state 1"}]
        run["Controls"] = [{"S": 1.0, "Id": 10, "Category": 0, "Args": [1, 1, 0, 0, 0, 0, 0, 0], "Target": 0}]
        text = battle.report(run)
        self.assertIn("Missing from this recording", text)
        self.assertIn("Map effects", text)
        self.assertIn("CNJ level 16", text)
        self.assertIn("action 120 (Cure)", text)
        self.assertIn("tether: Boss [200] → Guard [100] (Channeling 17)", text)
        self.assertIn("tether gone: Boss [200]", text)
        self.assertIn("auto mark: Boss below 50%", text)
        self.assertIn("object: Barrier shown", text)
        self.assertIn("## Your enmity", text)
        self.assertIn("Add [202], Boss [200]", text)
        self.assertIn("0 ToggleWeapon: 1", text)

    def test_telegraphs(self):
        run = _battle_run()
        run["ActionInfo"] = {"740": {"Name": "Sweep", "CastType": 3, "EffectRange": 8, "Omen": 2, "Cast100ms": 30}}
        run["Events"] = run["Events"] + [
            {"S": 12.0, "Kind": "cast", "Id": 10, "Text": "action 740 spell 740 type 1 on 1 3s at 1, 2, 3 facing 0.5 omen delay 0 interruptible False"},
            {"S": 32.0, "Kind": "cast", "Id": 10, "Text": "action 740 spell 740 type 1 on 1 3s at 1, 2, 3 facing 0.5 omen delay 0 interruptible False"}]
        text = battle.report(run)
        self.assertIn("## Telegraphs", text)
        self.assertIn("Boss [200]: 740 (Sweep), cone 8 y, omen 2, 3.0 s cast, 2× every 20.0 s", text)


class ClassProfileTest(unittest.TestCase):
    """An NPC lancer and an NPC thaumaturge, read against their class mechanics (Recorder 2.7's ActionInfo)."""

    INFO = {
        "75": {"Name": "True Thrust", "CooldownGroup": 58, "Recast100ms": 25, "ActionCombo": 0, "ClassJob": 4, "ClassJobLevel": 1},
        "78": {"Name": "Vorpal Thrust", "CooldownGroup": 58, "Recast100ms": 25, "ActionCombo": 75, "ClassJob": 4, "ClassJobLevel": 4},
        "83": {"Name": "Life Surge", "CooldownGroup": 3, "Recast100ms": 450, "ClassJob": 4, "ClassJobLevel": 6, "StatusGainSelf": 116},
        "82": {"Name": "Leg Sweep", "CooldownGroup": 4, "Recast100ms": 200, "ClassJob": 4, "ClassJobLevel": 10},
        "871": {"Name": "attack", "ActionCategory": 1},
        "144": {"Name": "Thunder", "CooldownGroup": 58, "Recast100ms": 25, "ClassJob": 7, "ClassJobLevel": 6},
        "142": {"Name": "Blizzard", "CooldownGroup": 58, "Recast100ms": 25, "ClassJob": 7, "ClassJobLevel": 1},
    }

    def _run(self):
        run = _battle_run()
        run["ActionInfo"] = self.INFO
        run["ClassKits"] = {"4": {"Abbreviation": "LNC", "Actions": {
            "75": self.INFO["75"], "78": self.INFO["78"], "83": self.INFO["83"], "82": self.INFO["82"],
            "79": {"Name": "Piercing Talon", "CooldownGroup": 58, "ClassJob": 4, "ClassJobLevel": 15},
            "84": {"Name": "Full Thrust", "CooldownGroup": 58, "ActionCombo": 78, "ClassJob": 4, "ClassJobLevel": 26}}}}
        lancer, thaum, boss = 2, 3, 10
        def act(t, who, action, target=boss):
            return {"S": t, "Source": who, "Action": action, "Type": 1, "SourceHp": 1000,
                    "Targets": [{"Id": target, "Hp": 900, "MaxHp": 1000, "Effects": [[3, 50, 0, 0, 0, 0, 0]]}]}
        actions = []
        # The lancer: True Thrust, Life Surge woven, Vorpal Thrust, every 4 s; Leg Sweep every 20 s; autos.
        t = 0.0
        for n in range(15):
            actions.append(act(t, lancer, 75 if n % 2 == 0 else 78))
            if n % 2 == 0 and n % 12 == 0:
                actions.append(act(t + 1, lancer, 83))
            if n % 5 == 1:
                actions.append(act(t + 1.5, lancer, 82))
            actions.append(act(t + 0.5, lancer, 871))
            t += 4.0
        # The thaumaturge: Thunder on the boss every 18 s, Blizzard between, every 3 s.
        for n in range(20):
            t = n * 3.0
            actions.append(act(t, thaum, 144 if n % 6 == 0 else 142))
        run["Actions"] = sorted(actions, key=lambda x: x["S"])
        run["Actors"]["2"]["Level"] = 20
        return run

    def test_lancer(self):
        b = battle.Battle(self._run())
        profile = battle.class_profile(b, 2)
        self.assertEqual(profile["class"], "LNC")
        self.assertEqual(profile["auto_attacks"], [871])
        text = "\n".join(profile["facts"])
        self.assertIn("every 4.0 s", text)
        self.assertIn("Combo: 78 (Vorpal Thrust) follows 75 (True Thrust) in 7/7 uses.", text)
        self.assertIn("82 (Leg Sweep): on cooldown (every 20.0 s", text)
        self.assertIn("Piercing Talon", text)  # in its kit at level 20, never used
        self.assertNotIn("Full Thrust", text)  # level 26: not yet
        rotation = profile["rotation"]
        self.assertEqual(rotation["pace"], 4.0)
        order = [e["action"] for e in rotation["actions"]]
        self.assertLess(order.index(78), order.index(75))  # the finisher before the starter
        surge = next(e for e in rotation["actions"] if e["action"] == 83)
        self.assertEqual(surge.get("then"), 78)

    def test_thaumaturge_refresh(self):
        b = battle.Battle(self._run())
        profile = battle.class_profile(b, 3)
        thunder = next(e for e in profile["rotation"]["actions"] if e["action"] == 144)
        self.assertEqual(thunder.get("refresh"), 18.0)
        self.assertEqual(profile["rotation"]["actions"][0]["action"], 144)

    def test_report_has_rotation_block(self):
        text = battle.report(self._run())
        self.assertIn("fights as **LNC**", text)
        self.assertIn('"rotation"', text)


class OutlineTest(unittest.TestCase):
    """A made-up Chasing Shadows: Yda on the boss up close, Papalymo on the adds (oldest first) from range, near you,
    healing you. The outline should find exactly that."""

    def _run(self):
        you, yda, papa, boss, add1, add2, add3, add4 = 1, 2, 3, 10, 11, 12, 13, 14
        def actor(kind, name, layout, battalion, seen, hp, pos, died=None):
            a = {"Kind": kind, "Name": name, "LayoutId": layout, "Battalion": battalion, "Level": 20, "MaxHp": hp,
                 "Seen": seen, "LastSeen": 120.0, "Position": list(pos)}
            if died is not None:
                a["Died"] = died
            return a
        actors = {
            you: actor("you", "", 0, 0, 0, 900, (0, 0, 0)),
            yda: actor("battle npc", "Yda", 3802271, 0, 0, 5000, (8, 0, 0)),
            papa: actor("battle npc", "Papalymo", 3802272, 0, 0, 4000, (-2, 0, 4)),
            boss: actor("battle npc", "Boss", 3802315, 4, 0, 20000, (10, 0, 0)),
            add1: actor("battle npc", "Add", 4094218, 4, 0, 800, (-14, 0, 2), died=40.0),
            add2: actor("battle npc", "Add", 4094238, 4, 30, 800, (-16, 0, 6), died=70.0),
            add3: actor("battle npc", "Add", 4094239, 4, 31, 800, (-12, 0, 9), died=90.0),
            add4: actor("battle npc", "Add", 4094240, 4, 32, 800, (-18, 0, 1), died=100.0),
        }
        samples = [{"S": a["Seen"], "Id": i, "Hp": a["MaxHp"], "P": a["Position"], "T": 0} for i, a in actors.items()]
        samples += [{"S": 0.5, "Id": yda, "T": boss}, {"S": 0.5, "Id": papa, "T": add1},
                    {"S": 40.5, "Id": papa, "T": add2}, {"S": 70.5, "Id": papa, "T": add3},
                    {"S": 90.5, "Id": papa, "T": add4}, {"S": 100.5, "Id": papa, "T": boss}]
        for i in (add1, add2, add3, add4):
            samples.append({"S": actors[i]["Died"], "Id": i, "Hp": 0, "Dead": True})
        samples.append({"S": 60.0, "Id": boss, "Hp": 14000})  # Yda wearing it down
        actions = []
        def act(t, who, action, target, kind=3, hp=500, max_hp=800):
            actions.append({"S": t, "Source": who, "Action": action, "Type": 1, "SourceHp": 1,
                            "Targets": [{"Id": target, "Hp": hp, "MaxHp": max_hp, "Effects": [[kind, 50, 0, 0, 0, 0, 0]]}]})
        for k in range(30):
            act(1 + k * 3, yda, 53, boss)
            t = 1.5 + k * 3
            target = add1 if t < 40 else add2 if t < 70 else add3 if t < 90 else add4 if t < 100 else boss
            act(t, papa, 142, target)
        for t in (20.0, 50.0):
            act(t, papa, 120, you, kind=4, hp=360, max_hp=900)
        events = [{"S": 8.5, "Kind": "sequence", "Id": 0, "Text": "0x80030001 sequence 2"},
                  {"S": 30.0, "Kind": "sequence", "Id": 0, "Text": "0x80030001 sequence 3"}]
        return {"Zone": "Central Shroud", "Content": "", "TerritoryId": 1, "Actors": {str(k): v for k, v in actors.items()},
                "Samples": samples, "Actions": actions, "Events": events, "Controls": [], "Layers": []}

    def test_roles(self):
        b = battle.Battle(self._run())
        start, end, name = battle.phases(b)[-1]
        self.assertEqual(name, "sequence 3")
        yda = battle.ally_outline(b, 2, start, end)["role"]
        self.assertEqual(yda.get("focus"), ["boss", "adds"])
        self.assertEqual(yda.get("range"), 3)
        papa = battle.ally_outline(b, 3, start, end)
        self.assertEqual(papa["role"].get("focus"), ["adds", "boss"])
        self.assertEqual(papa["role"].get("order"), "oldest")
        self.assertGreaterEqual(papa["role"].get("range"), 8)
        self.assertIn("keep_near", papa["role"])
        # Papalymo heals now and then but mostly attacks: still a DPS, with some support.
        outlined = battle.ally_outline(b, 3, 0, 120)
        self.assertEqual(outlined["role"]["role"], "dps")
        self.assertIn("a DPS with some support (it heals, but mostly attacks)", outlined["facts"])
        self.assertEqual(yda.get("role"), "dps")
        heals = battle.ally_outline(b, 3, 0, 120)["role"]["heals"]
        self.assertEqual(heals[0]["targets"], ["player"])
        self.assertEqual(heals[0]["action"], 120)

    def test_outline_in_report(self):
        text = battle.report(self._run())
        self.assertIn("## The director's outline (draft)", text)
        self.assertIn("BATTLE:ally(3802271", text)
        self.assertIn('"change", "sequence 3"', text)


class DungeonFrameworkTest(unittest.TestCase):
    """content/lib/Dungeon.lua, run in Lua: a pack whose fall opens the way, a step, a boss room and a wipe."""

    BOSS, ADD, PACK1, PACK2 = 301, 302, 401, 402

    def setUp(self):
        try:
            from lupa import LuaRuntime
        except ImportError:
            self.skipTest("lupa isn't installed")
        from questkit import repo
        self.lua = LuaRuntime(unpack_returned_tuples=True)
        self.lua.execute((repo.SCRIPTS / "content" / "lib" / "Dungeon.lua").read_text())
        self.calls = []

        def log(name, *args):
            self.calls.append((name, [dict(a.items()) if hasattr(a, "items") else a for a in args]))
        self.lua.globals().LOG = log
        self.director = self.lua.eval("""setmetatable({}, { __index = function(_, name)
            return function(_, ...) LOG(name, ...) end
        end })""")
        self.lua.execute("""
            D = Dungeon.new()
            D:pack({ layouts = { 401, 402 }, effects = { { 1, 2, 1 } }, spawns = { 301, 302 } })
            D:step({ name = "room", where = function(m) return Dungeon.within(m, { x = 0, z = 0 }, 20) end,
                run = function(d) d:objective(0, 1) end })
            D:boss({ id = 1, layout = 301, wall = 9001, line = 9002, place = 7, middle = { x = 0, y = 0, z = 0 },
                room = { members = { 301, 302 }, radius = 24 }, helpers = { layout = 0, count = 2 },
                talker = { name = 5, pull = 100, at = { { 2.0, 101 } } },
                waves = { action = 50, after = 1.0, list = { { 501, 502 } } },
                on_death = function(d) d:objective(1, 2) end })
        """)
        self.d = self.lua.globals().D

    def update(self, info, health=None, n=1):
        for _ in range(n):
            self.d.update(self.d, self.director, self.lua.table_from(health or {}), 100,
                          self.lua.table_from({k: self.lua.table_from(v) for k, v in info.items()}))

    def names(self):
        return [name for name, _ in self.calls]

    def test_a_duty_goes_its_way(self):
        d, director = self.d, self.director
        d.setup(d, director)
        self.assertIn(("boss_room", [301, 9001, 9002, 7, {}, None]), self.calls)
        self.assertIn("keep_in_room", self.names())
        self.assertIn(("hide_eobj", [9001]), self.calls)
        self.assertIn(("show_eobj", [9002]), self.calls)
        # The pack falls: its map effect, and its boss comes.
        d.died(d, director, self.PACK1)
        self.assertNotIn("map_effect", self.names())
        d.died(d, director, self.PACK2)
        self.assertIn(("map_effect", [1, 2, 1]), self.calls)
        self.assertIn(("spawn_bnpc", [301]), self.calls)
        # Someone in the room: the step, once.
        self.update({"player": {"x": 5, "z": 5, "id": 1}, 301: {"x": 0, "z": 0}}, n=2)
        self.assertEqual(self.names().count("objective"), 1)
        # Pulled: its talk, then its timed one; a wave with its cast.
        self.update({"player": {"x": 5, "z": 5, "id": 1}, 301: {"x": 0, "z": 0, "target": 1}}, {301: 90})
        self.assertEqual(d.fight, 1)
        self.assertIn(("battle_talk", [301, 5, 100, 0, 6000]), self.calls)
        d.cast(d, director, self.BOSS, 50, 0, 0, 0, 0)
        self.update({"player": {"x": 5, "z": 5, "id": 1}, 301: {"x": 0, "z": 0, "target": 1}}, {301: 90}, n=4)
        self.assertIn(("spawn_bnpc", [501]), self.calls)
        self.assertIn(("battle_talk", [301, 5, 101, 0, 6000]), self.calls)
        # A wipe: the wave goes, and it isn't pulled again till it's home and whole.
        d.wipe(d, director)
        self.assertIn(("despawn_bnpc", [501]), self.calls)
        self.assertIsNone(d.fight)
        self.update({"player": {"x": 5, "z": 5, "id": 1}, 301: {"x": 0, "z": 0, "target": 1}}, {301: 60})
        self.assertIsNone(d.fight)
        self.update({"player": {"x": 30, "z": 30, "id": 1}, 301: {"x": 0, "z": 0}}, {301: 100})
        self.update({"player": {"x": 5, "z": 5, "id": 1}, 301: {"x": 0, "z": 0, "target": 1}}, {301: 99})
        self.assertEqual(d.fight, 1)
        # Its fall: the fight over, its helpers gone, its own end.
        d.died(d, director, self.BOSS)
        self.assertIsNone(d.fight)
        self.assertIn(("objective", [1, 2]), self.calls)

    def test_a_group_is_one_boss(self):
        # Haukke Manor's pair: pulled with either, fallen with the last (and where it fell), pulled again after a wipe
        # by the one still standing.
        d, director = self.d, self.director
        self.lua.execute("""
            fell = nil
            D:boss({ id = 2, layout = 601, group = { 601, 602 }, wall = 9003, line = 9004, place = 8,
                on_death = function(_, layout, position) fell = { layout, position.x } end })
        """)
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 602: {"x": 0, "z": 0, "target": 1}, 601: {"x": 0, "z": 0}})
        self.assertEqual(d.fight, 2)
        d.died(d, director, 601, self.lua.table_from({"x": 3, "y": 0, "z": 0}))
        self.assertEqual(d.fight, 2)
        d.wipe(d, director)
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 602: {"x": 0, "z": 0}})
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 602: {"x": 0, "z": 0, "target": 1}}, {602: 90})
        self.assertEqual(d.fight, 2)
        d.died(d, director, 602, self.lua.table_from({"x": 5, "y": 0, "z": 0}))
        self.assertIsNone(d.fight)
        self.assertEqual(list(self.lua.globals().fell.values()), [602, 5])

    def test_a_fight_ended_without_a_death_is_over(self):
        # Sastasha's captains run off hurt (`fell` with no death): still there, hurt and after someone, but not
        # pulled again.
        d, director = self.d, self.director
        self.lua.execute("D:boss({ id = 2, layout = 701, wall = 9005, line = 9006, place = 9, comes_later = true })")
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 701: {"x": 0, "z": 0, "target": 1}}, {701: 60})
        self.assertEqual(d.fight, 2)
        d.fell(d, director, d.bossById(d, 2), 701)
        self.assertIsNone(d.fight)
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 701: {"x": 0, "z": 0, "target": 1}}, {701: 45})
        self.assertIsNone(d.fight)

    def test_a_pack_pulls_its_room_before_the_boss_comes(self):
        # The Tam-Tara Deepcroft's rooms: the pack's pull is the room's fight, the boss called by the pack's fall;
        # after a wipe the room isn't pulled again until its pack is home and after nobody.
        d, director = self.d, self.director
        self.lua.execute("D:boss({ id = 3, layout = 801, wall = 9007, line = 9008, place = 10, "
                         "pulled_by = { 811, 812 } })")
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 811: {"x": 0, "z": 0}, 812: {"x": 0, "z": 0}})
        self.assertIsNone(d.fight)
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 811: {"x": 0, "z": 0, "target": 1}, 812: {"x": 0, "z": 0}})
        self.assertEqual(d.fight, 3)
        d.wipe(d, director)
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 811: {"x": 0, "z": 0, "target": 1}})
        self.assertIsNone(d.fight)
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 811: {"x": 0, "z": 0}})
        self.update({"player": {"x": 1, "z": 1, "id": 1}, 811: {"x": 0, "z": 0, "target": 1}})
        self.assertEqual(d.fight, 3)

    def test_every_player_is_of_the_party(self):
        # A Duty Finder run's other players set things off too ("player" is one of "player1", "player2"...), and
        # the clock in seconds runs what's due at an update's start.
        d = self.d
        self.lua.execute("fired = {} D:inSeconds(1.0, function(_, health, info) fired[#fired + 1] = D.clock end)")
        self.update({"player": {"x": 1, "z": 1, "id": 1}, "player1": {"x": 1, "z": 1, "id": 1},
                     "player2": {"x": 50, "z": 50, "id": 2}, "party1": {"x": 3, "z": 3, "id": 9}}, n=2)
        party = sorted((m.id, m.player) for m in d.party.values())
        self.assertEqual(party, [(1, True), (2, True), (9, False)])
        self.assertEqual(list(self.lua.globals().fired.values()), [1.0])


class FrameworkScriptTest(unittest.TestCase):
    """A duty script on the dungeon framework run in Lua, for what `duty-sim` can't play; spawns return actor IDs."""

    SCRIPT = None

    def setUp(self):
        try:
            from lupa import LuaRuntime
        except ImportError:
            self.skipTest("lupa isn't installed")
        from questkit import repo
        self.lua = LuaRuntime(unpack_returned_tuples=True)
        self.lua.execute((repo.SCRIPTS / "content" / "lib" / "Dungeon.lua").read_text())
        self.lua.execute((repo.SCRIPTS / "content" / self.SCRIPT).read_text())
        self.calls = []

        def log(name, *args):
            self.calls.append((name, list(args)))
        self.lua.globals().LOG = log
        # Spawns return an actor ID, as the server's do.
        self.director = self.lua.eval("""setmetatable({ next_id = 1000 }, { __index = function(self, name)
            return function(d, ...)
                LOG(name, ...)
                if name == "spawn_bnpc" or name == "spawn_bnpc_part" or name == "spawn_tethered_bnpc" then
                    d.next_id = d.next_id + 1
                    return d.next_id
                end
            end
        end })""")
        g = self.lua.globals()
        g.onSetup(self.director)

    def update(self, info, health=None):
        # (Only the living among the NPCs, as on the server (`director_tick`): a script that waited for one listed with
        # no health passed here and never saw it there, Bob's run of the Akh Afah Amphitheatre (Hard) of 2026-12-25.)
        info = {key: it for key, it in info.items() if it.get("hp", 1) > 0 or str(key).startswith(("player", "party"))}
        g = self.lua.globals()
        g.onUpdate(self.director, self.lua.table_from(health or {}), 100,
                   self.lua.table_from({k: self.lua.table_from(v) for k, v in info.items()}))

    def named(self, name):
        return [args for n, args in self.calls if n == name]


class SnowcloakTest(FrameworkScriptTest):
    """Snowcloak (`cfc_27.lua`), the rules its three runs gave (Bob's Chronofoil captures 44b21690, ae9f13ce and 7cf9b2be
    of 2026-12-23): what follows from what, not one run's picks."""

    SCRIPT = "cfc_27.lua"

    def with_members(self, *classes):
        party = [self.lua.table_from({"player": True, "class_job": 24, "id": 1, "x": 0, "z": 0})]
        party += [self.lua.table_from({"player": False, "class_job": c, "id": 10 + c, "x": 0, "z": 0}) for c in classes]
        self.lua.globals().D.party = self.lua.table_from(party)

    def test_who_speaks_goes_by_who_came(self):
        lua = self.lua.globals()
        lines = {line.name: line.says for line in lua.LINES.values()}
        lines["falls1"], lines["falls2"], lines["wind"] = lua.LINE_BOSS1_FALLS, lua.LINE_BOSS2_FALLS, lua.LINE_WIND
        # Marauder 3, Lancer 4, Conjurer 6, Thaumaturge 7: the sets of a healer, a tank and a damage dealer.
        retail = {
            (3, 4, 7): {"line_start": [15001], "line_wolves": [15003, 15005], "line_boss1": [15007, 15008],
                        "falls1": [15009], "line_wall": [15013, 15011], "wind": [15014, 15015],
                        "line_boss2": [15017], "falls2": [15020], "line_cave": [15023, 15025],
                        "line_harriers": [15027, 15028], "line_boss3": [15029]},
            (4, 6, 7): {"line_start": [15000], "line_wolves": [15004], "line_boss1": [15007, 15008],
                        "falls1": [15009, 15010], "line_wall": [15012], "wind": [15014, 15015],
                        "line_boss2": [15017, 15018], "falls2": [15019], "line_cave": [15024],
                        "line_harriers": [15027, 15028], "line_boss3": [15029, 15031]},
            (3, 6, 7): {"line_start": [15000, 15002], "line_wolves": [15003], "line_boss1": [15006],
                        "falls1": [15009, 15010], "line_wall": [15013, 15011], "wind": [15014],
                        "line_boss2": [15016], "falls2": [15019, 15022], "line_cave": [15023],
                        "line_harriers": [15026], "line_boss3": [15029, 15031]},
        }
        # (`party_npc_yell` drops a line nobody of the role is there to say.)
        roles = {"tank": 3, "melee": 4, "healer": 6, "ranged": 7}
        for members, expected in retail.items():
            self.with_members(*members)
            for name, ids in expected.items():
                self.calls.clear()
                lua.D.says(lua.D, self.director, lines[name])
                heard = [args[1] for args in self.named("party_npc_yell") if roles[args[0]] in members]
                self.assertEqual(sorted(heard), sorted(ids), (members, name))

    def test_each_six_snowballs_are_the_next_round(self):
        lua = self.lua.globals()
        for _ in range(8):
            lua.large_start = None
            first, _ = lua.sixLarge()
            second, spots = lua.sixLarge()
            first, second = list(first.values()), list(second.values())
            self.assertIn(first, [[2, 5], [3, 6]])
            self.assertEqual(second, {2: [3, 6], 3: [4, 1]}[first[0]])
            # Nobody's spot is within a large one's 15 yalms.
            balls = [lua.SIX_BALLS[n] for n in second]
            for role in ("tank", "melee", "ranged", "healer"):
                for ball in balls:
                    x, z = spots[role][1], spots[role][2]
                    self.assertGreater(math.hypot(x - ball.x, z - ball.z), 15.0, (second, role))

    def test_the_shards_come_in_turn_and_shelter_who_hides(self):
        lua = self.lua.globals()
        for _ in range(8):
            lua.shard_round = 0
            sets = [lua.nextShards() for _ in range(3)]
            self.assertEqual({sets[0], sets[1]}, {1, 2})
            self.assertEqual(sets[2], 2)
        middle = lua.BOSS3_MIDDLE
        for which in (1, 2):
            for safe in (1, 2, 3, 4):
                shard = lua.SHARD_SETS[which][safe]
                for role, spot in lua.behind(which, safe).items():
                    # Past the shard, within its 2.5 yalms of the line from him.
                    dx, dz = spot[1] - middle.x, spot[2] - middle.z
                    far = math.hypot(dx, dz)
                    sx, sz = shard[1] - middle.x, shard[2] - middle.z
                    self.assertGreater(far, math.hypot(sx, sz), (which, safe, role))
                    self.assertLess(abs(dx * sz - dz * sx) / far, 2.5, (which, safe, role))

    def test_a_wind_told_to_drop_as_it_blows_keeps_its_beat(self):
        lua = self.lua.globals()
        for blows, stopped in ((True, False), (False, True)):
            lua.winds[3] = self.lua.table_from({"blows": blows})
            self.calls.clear()
            lua.dropWind(self.director, 3)
            self.assertEqual([list(args[1].values()) for args in self.named("eobj_timeline")], [[1, 2]])
            self.assertEqual(bool(lua.winds[3].stopped), stopped)


class HardTrialTest(FrameworkScriptTest):
    """What the three hard trials of 2026-12-30 have in common in the tests: a party of eight round a boss."""

    BOSS = None
    # (Two tanks, two healers, two melee, two ranged: `Dungeon:isA`.)
    CLASSES = [19, 21, 24, 28, 20, 22, 25, 27]

    def setUp(self):
        super().setUp()
        self.down = set()
        self.hp = 100.0
        self.at = {i: (6.0 * math.sin(i), 6.0 * math.cos(i)) for i in range(1, 9)}
        self.boss_at = (0.5, 0.5)
        self.fighting = 1  # (whom it's after)
        self.held = False

    def tick(self, seconds, hp=None):
        self.hp = self.hp if hp is None else hp
        for _ in range(int(seconds * 2)):
            info = {("player" if i == 1 else f"party{i}"): {"x": x, "y": 0.0, "z": z, "id": i, "class_job": job,
                                                            "hp": 5000}
                    for (i, (x, z)), job in zip(self.at.items(), self.CLASSES) if i not in self.down}
            info[self.BOSS] = {"hp": self.hp * 1000, "max_hp": 100000, "x": self.boss_at[0], "y": 0.0,
                               "z": self.boss_at[1], "rotation": 0.0, "held": self.held}
            if self.fighting:
                info[self.BOSS].update({"target": "player", "target_id": self.fighting})
            self.update(info, {self.BOSS: self.hp})

    def pull(self):
        self.tick(0.5)
        self.tick(0.5, 99.0)
        self.calls.clear()

    def used(self, *actions):
        return [args[1] for args in self.named("actor_use_action") if not actions or args[1] in actions]

    def dies(self, layout, actor=0, x=0.0, z=0.0):
        self.lua.globals().onActorDeath(self.director, layout, self.lua.table_from({"x": x, "y": 0, "z": z}), actor)

    def spots(self, action):
        """Where a helper's action was aimed."""
        return [(round(args[2], 1), round(args[4], 1)) for args in self.named("aim_action") if args[1] == action]

    def wipe_and_again(self):
        """A wipe, and the boss home and whole till it's pulled again."""
        self.lua.globals().onPartyWipe(self.director)
        self.calls.clear()
        self.fighting = None
        self.tick(5.0, 100.0)
        self.assertEqual(self.used(), [])
        self.fighting = 1
        self.tick(0.5, 99.0)


class IfritHardTest(HardTrialTest):
    """The Bowl of Embers (Hard) (`cfc_59.lua`), what `duty-sim`'s four runs of it (Bob's Chronofoil captures f7428381,
    c7913fc7 and 1fe61bf6) don't tell: whom an Eruption is for, where his doubles come from, the nails, a stun, the wipe."""

    SCRIPT = "cfc_59.lua"
    BOSS = 3292760

    def test_his_loops_go_round(self):
        self.pull()
        self.tick(90.0)
        self.assertEqual(self.used()[:10], [1353, 1354, 1353, 1353, 1353] * 2)
        self.calls.clear()
        self.tick(6.0, 88.0)
        self.tick(160.0)
        order = self.used(1353, 1354, 1355, 457)
        round_ = [1355, 1353, 457, 1355, 1353, 1355, 1353, 457, 1355, 1353, 1354]
        self.assertEqual(order[:24], [1353, 1354] + round_ * 2)
        self.assertNotIn(1356, self.used())

    def test_the_second_part_begins_below_90(self):
        """Not at 90, and at 89.9: an Incinerate 1.15 s after, a Vulcan Burst 4.8 s after that (c7913fc7.)"""
        for hp, order in ((90.0, [1353]), (89.9, [1353, 1354, 1355])):
            self.setUp()
            self.pull()
            self.tick(14.0)
            self.calls.clear()
            self.tick(11.0, hp)
            self.assertEqual(self.used(1353, 1354, 1355), order)

    def test_a_chain_of_eruptions_goes_on_under_the_nails_line(self):
        """c7913fc7: his line 2602 4.3 s into three Eruptions, the third still to land, and 1398 once they had."""
        self.pull()
        self.tick(12.0, 65.0)
        while 1355 not in self.used():
            self.tick(0.5)
        self.tick(1.0, 49.0)
        self.assertIn(2602, [args[2] for args in self.named("battle_talk")])
        self.assertLess(len(self.spots(1358)), 3)
        self.tick(4.0)
        self.assertEqual(len(self.spots(1358)), 3)
        self.assertNotIn(1398, [args[1] for args in self.named("play_action_timeline")])
        self.tick(4.0)
        self.assertIn(1398, [args[1] for args in self.named("play_action_timeline")])

    def test_hellfire_waits_for_his_lock(self):
        """c7913fc7's last nail fell 1.16 s into an Incinerate: his line at once, away 1.7 s later."""
        self.pull()
        self.tick(8.0, 45.0)
        while self.used()[-1:] != [1353]:
            self.tick(0.5)
        for nail in list(self.lua.globals().NAILS.values()):
            self.dies(nail)
        self.assertEqual(self.named("battle_talk")[-1][2], 2603)
        self.tick(1.5)
        self.assertNotIn(140, [args[1] for args in self.named("play_action_timeline")])
        self.tick(2.0)
        self.assertIn(140, [args[1] for args in self.named("play_action_timeline")])

    def test_eruptions_follow_healers_and_ranged(self):
        self.pull()
        self.tick(6.0, 88.0)
        self.tick(12.0)
        self.assertEqual(len(self.spots(1358)), 1)
        self.calls.clear()
        self.tick(20.0, 60.0)
        # Three in a row where the same one is.
        places = {(round(x, 1), round(z, 1)) for i, (x, z) in self.at.items() if i in (3, 4, 7, 8)}
        self.assertEqual(len(self.spots(1358)), 3)
        self.assertEqual(len(set(self.spots(1358))), 1)
        self.assertTrue(set(self.spots(1358)) <= places)

    def test_the_nails_fall_and_hellfire_comes(self):
        self.pull()
        self.tick(8.0, 45.0)
        nails = list(self.lua.globals().NAILS.values())
        self.assertEqual([args[0] for args in self.named("focus_bnpc")], [nails[0]])
        for i, nail in enumerate(nails):
            self.assertNotIn(1357, self.used())
            self.dies(nail)
            self.assertEqual(self.named("focus_bnpc")[-1][0], (nails + [self.BOSS])[i + 1])
        self.tick(11.0)
        self.assertEqual(self.used(1357), [1357])
        # (Twenty times as hard only with one left standing.)
        self.assertEqual([args[1:] for args in self.named("scale_action")], [[]])
        self.assertEqual([args[2] for args in self.named("battle_talk")], [2602, 2603, 2604])
        self.calls.clear()
        self.tick(69.0)
        self.assertEqual(self.used(1353, 1354, 1355, 1356, 457),
                         [1353, 1354, 1355, 457, 457, 457, 1356, 1356, 1355, 1356, 1353])
        self.assertEqual(len(self.spots(1358)), 18)
        self.assertEqual(len(self.spots(1359)), 8 + 4 + 11)
        self.assertGreater(len(self.used(452)), 12)

    def test_the_doubles_are_shown_and_he_is_not(self):
        """Bob's mark of 2026-12-31: he leapt and nothing came. The doubles are spawned hidden; 414 `[1]` with 415 `[0]`
        shows each, 414 `[0]` hides it 7.33 s after its cast began, and he's hidden meanwhile (five times on retail.)"""
        self.pull()
        self.tick(8.0, 45.0)
        for nail in list(self.lua.globals().NAILS.values()):
            self.dies(nail)
        self.calls.clear()
        self.tick(48.0)
        doubles = [it.layout for it in self.lua.globals().DOUBLES.values()]
        shown = [(args[0], args[1], args[2][1]) for args in self.named("bnpc_control") if args[1] in (414, 415)]
        self.assertEqual(shown, [(self.BOSS, 414, 0)]
                         + [(double, *what) for double in doubles for what in ((414, 1), (415, 0))]
                         + [(double, 414, 0) for double in doubles] + [(self.BOSS, 414, 1), (self.BOSS, 415, 0)])
        names = [(n, args[0]) for n, args in self.calls if args]
        for double in doubles:
            self.assertLess(names.index(("warp_bnpc", double)), names.index(("bnpc_control", double)))

    def test_a_helper_still_at_an_eruption_casts_no_plume(self):
        """Three of the eight plumes came a second after the rest in Bob's run of 2026-12-31: told to the helpers of the
        three Eruptions before. Retail's took others (c7913fc7: all but the seventeenth.)"""
        self.pull()
        self.tick(12.0, 65.0)
        self.tick(30.0)
        order = [(args[0], args[1]) for args in self.named("actor_use_action") if args[1] in (1358, 1359)]
        first = [action for _, action in order].index(1359)
        last_eruption = order[first - 1][0]
        plumes = [who for who, action in order[first:first + 8]]
        self.assertEqual(len(set(plumes)), 8)
        self.assertNotIn(last_eruption, plumes)
        sear = {args[0] for args in self.named("actor_use_action") if args[1] == 452}
        self.assertFalse(sear & {who for who, _ in order})

    def test_his_doubles_come_one_after_another_round_the_edge(self):
        for first in range(1, 9):
            self.setUp()
            self.lua.globals().firstPoint = lambda first=first: first
            self.pull()
            self.tick(8.0, 45.0)
            for nail in list(self.lua.globals().NAILS.values()):
                self.dies(nail)
            self.calls.clear()
            self.tick(40.0)
            doubles = [it.layout for it in self.lua.globals().DOUBLES.values()]
            at = [args for args in self.named("warp_bnpc") if args[0] in doubles]
            self.assertEqual(len(at), 3)
            angles = []
            for _, x, _, z, facing in at:
                self.assertAlmostEqual(math.hypot(x, z), 21.0)
                self.assertAlmostEqual(math.sin(facing), -x / 21.0)
                angles.append(math.degrees(math.atan2(x, z)))
            # (Clockwise as one looks down on it: east, southeast, south.)
            for one, after in zip(angles, angles[1:]):
                self.assertAlmostEqual((one - after) % 360, 45.0)

    def test_a_stunned_boss_waits(self):
        """5 s stunned on his way to Hellfire, all the rest 5 s later (1fe61bf6.)"""
        landed = []
        for stunned in (0.0, 5.0):
            self.setUp()
            self.pull()
            self.tick(8.0, 45.0)
            for nail in list(self.lua.globals().NAILS.values()):
                self.dies(nail)
            self.held = True
            self.tick(stunned)
            self.held = False
            took = 0.0
            while 1357 not in self.used():
                self.tick(0.5)
                took += 0.5
                self.assertLess(took, 20.0)
            landed.append(took + stunned)
        self.assertAlmostEqual(landed[1] - landed[0], 5.0, delta=0.5)

    def test_a_nail_left_standing_is_the_end(self):
        self.pull()
        self.tick(8.0, 45.0)
        for nail in list(self.lua.globals().NAILS.values())[:3]:
            self.dies(nail)
        self.tick(48.0)
        self.assertNotIn(1357, self.used())
        self.tick(10.0)
        self.assertIn(1357, self.used())
        self.assertEqual([args[1:] for args in self.named("scale_action")], [[10.7]])

    def test_a_wipe_starts_it_all_again(self):
        self.pull()
        self.tick(8.0, 45.0)
        self.wipe_and_again()
        self.assertEqual([args[2] for args in self.named("battle_talk")], [2600])
        self.tick(9.0)
        self.assertEqual(self.used(), [1353, 1354])


class TitanHardTest(HardTrialTest):
    """The Navel (Hard) (`cfc_60.lua`), what `duty-sim`'s two runs of it (Bob's Chronofoil captures 4e6e5a6c and 1fe61bf6)
    don't tell: the boulders' ways round, the Heart left whole, whom the gaols kill, the floor, the wipe."""

    SCRIPT = "cfc_60.lua"
    BOSS = 4145873
    GAOL, HEART = 4256192, 99293001

    def leaps(self, *healths):
        for hp in healths:
            self.tick(9.0, hp)

    def floors(self):
        return [args[2] for args in self.named("floor")]

    def test_the_floor_goes_in_with_each_geocrush(self):
        self.pull()
        self.leaps(89.0, 79.0, 59.0)
        self.assertEqual(self.floors(), [23.0, 20.0, 15.0])
        self.assertEqual([args[0] for args in self.named("set_bgm")], [158, 159, 160])
        self.assertEqual(self.used(1365), [1365] * 3)
        # The bots stand inside what'll be left, as far out as it goes.
        for args, floor in zip(self.named("party_spots"), (23.0, 20.0, 15.0)):
            for spot in args[3].values():
                self.assertAlmostEqual(math.hypot(spot[1], spot[2]), floor - 1.5)

    def test_the_second_part_goes_round(self):
        self.pull()
        self.leaps(89.0, 79.0)
        self.calls.clear()
        self.tick(130.0)
        self.assertEqual(self.used(1360, 1361, 1362, 1364, 645)[:21],
                         [1364, 1362, 1360, 1364, 1362, 645, 1360, 1361, 1361, 1361, 1364,
                          1362, 1360, 1364, 1362, 645, 1360, 1361, 1361, 1361, 1364])
        self.assertEqual(len(self.used(1051)), 18)
        self.assertEqual(len(self.used(1052)), 18)
        self.assertEqual(len(self.named("fade_out_bnpc")), 18)
        self.assertEqual(self.lua.eval("next(boulders) == nil"), True)

    def test_the_heart_broken_or_not(self):
        for broken in (True, False):
            self.setUp()
            self.pull()
            self.leaps(89.0, 79.0, 59.0)
            self.tick(3.0)
            self.assertEqual(len(self.named("spawn_bnpc_part")), 1)
            self.assertIn(328, [args[1] for args in self.named("gain_effect")])
            self.assertNotIn(1366, self.used())
            if broken:
                self.tick(20.0)
                self.dies(self.HEART)
                self.tick(18.0)
            else:
                self.tick(76.0)
            self.assertEqual(self.used(1366), [1366])
            factors = [args[1:] for args in self.named("scale_action")]
            self.assertEqual(factors, [[]] if broken else [[20.0], []])
            self.assertEqual(self.named("set_bgm")[-1], [156])
            self.assertIn(328, [args[1] for args in self.named("lose_effect")])

    def test_the_last_part_goes_round(self):
        self.pull()
        self.leaps(89.0, 79.0, 59.0)
        self.tick(3.0)
        self.dies(self.HEART)
        self.tick(16.0)
        self.calls.clear()
        self.tick(265.0)
        self.assertEqual(self.used(1361).count(1361), 4 + 4 * 3 + 5)
        self.assertEqual(len(self.used(1364)), 8)
        self.assertEqual(len(self.used(645)), 4)
        # Five under those he isn't fighting, each time.
        self.assertEqual(len(self.spots(1363)) % 5, 0)
        self.assertEqual(len(self.used(1051)), 9 * 4)

    def test_a_gaol_holds_one_till_it_breaks(self):
        self.pull()
        self.leaps(89.0, 79.0, 59.0)
        self.tick(14.0)
        thrown = [args[2] for args in self.named("actor_use_action") if args[1] == 645]
        self.assertEqual(len(thrown), 1)
        self.assertNotEqual(thrown[0], 1)  # (not his target)
        self.assertEqual({tuple(args[:2]) for args in self.named("gain_effect") if args[0] == thrown[0]},
                         {(thrown[0], 292), (thrown[0], 62)})
        gaol = self.named("focus_bnpc")[-1][0]
        self.assertNotIn(1477, self.used())
        x, z = self.at[thrown[0]]
        self.dies(self.GAOL, gaol, x, z)
        self.assertEqual([args for args in self.named("lose_effect") if args[0] == thrown[0]], [[thrown[0], 292]])
        # The Heart again.
        self.assertEqual(self.named("focus_bnpc")[-1][0], self.lua.globals().heart)
        self.tick(12.0)
        self.assertNotIn(1477, self.used())

    def test_the_gaols_kill_once_nobody_is_left_outside(self):
        """A gaol stood 58.7 s and did nothing while the other of the two was free; both gaoled, both gaols cast (1fe61bf6.)"""
        self.CLASSES = [19, 40]
        self.at = {1: (5.0, 0.0), 2: (0.0, 5.0)}
        self.pull()
        self.leaps(89.0, 79.0, 59.0)
        self.tick(28.0)
        self.assertEqual([args[2] for args in self.named("actor_use_action") if args[1] == 645], [2])
        self.assertNotIn(1477, self.used())
        self.tick(14.0)
        # (Whom he's fighting, there being no one else.)
        self.assertEqual([args[2] for args in self.named("actor_use_action") if args[1] == 645], [2, 1])
        self.tick(4.0)
        self.assertEqual({args[2] for args in self.named("actor_use_action") if args[1] == 1477}, {1, 2})
        self.assertEqual(self.named("kill_bnpc"), [])
        self.tick(17.0)
        self.assertEqual(len(self.named("kill_bnpc")), 2)
        self.assertEqual(len(self.lua.globals().gaols), 0)

    def test_a_gaol_goes_with_whoever_it_holds(self):
        self.pull()
        self.leaps(89.0, 79.0, 59.0)
        self.tick(14.0)
        self.down.add([args[2] for args in self.named("actor_use_action") if args[1] == 645][0])
        self.tick(1.0)
        self.assertEqual(len(self.lua.globals().gaols), 0)
        self.assertNotIn(1477, self.used())

    def test_the_boulders_ways_round(self):
        lua = self.lua.globals()

        def groups(which):
            return [(row[1], row[2], list(row[3].values())) for row in which().values()]
        for ring in (lua.RING_14, lua.RING_12):
            ring = list(ring.values())
            for first in range(1, 9):
                lua.firstPoint = lambda first=first: first
                clock = groups(lua.CLOCK if ring == list(lua.RING_14.values()) else lua.CLOCK_IN)
                self.assertEqual([it[2][0] for it in clock], ring[first - 1:] + ring[:first - 1] + [lua.CENTRE])
        seen = set()
        for which in range(1, 5):
            lua.whichLine = lambda which=which: which
            line = groups(lua.LINE)
            self.assertEqual([it[0] for it in line], [0.0, 0.98, 1.96])
            self.assertEqual(len({layout for it in line for layout in it[2]}), 9)
            self.assertIn(lua.CENTRE, line[0][2])
            seen.add(tuple(map(tuple, (it[2] for it in line))))
        self.assertEqual(len(seen), 4)
        # (Retail's: north to south, then the east, then the west; west to east, then the north, then the south.)
        starts = {(line[0], line[1][1]) for line in seen}
        self.assertIn(((4317336, 4256219, 4317359), 4317357), starts)
        self.assertIn(((4317357, 4256219, 4317361), 4317336), starts)

    def test_a_wipe_makes_the_floor_whole(self):
        self.pull()
        self.leaps(89.0, 79.0, 59.0)
        self.tick(14.0)
        self.lua.globals().onPartyWipe(self.director)
        self.assertEqual(self.floors()[-1], 26.4)
        self.assertEqual(self.named("set_bgm")[-1], [0])
        self.assertEqual([args for args in self.named("set_data")][-2:], [[0, 0x20], [1, 0]])
        self.setUp()
        self.pull()
        self.leaps(89.0)
        self.wipe_and_again()
        self.tick(12.0)
        self.assertEqual(self.used(), [1360, 1364])


class GarudaHardTest(HardTrialTest):
    """The Howling Eye (Hard) (`cfc_61.lua`), what `duty-sim`'s three runs of it (Bob's Chronofoil captures f7428381,
    c7913fc7 and 1fe61bf6) don't tell: Aerial Blast by the monoliths left, whom the plumes and the bots go for, her sisters one by one,
    the rounds after the second, the wipe."""

    SCRIPT = "cfc_61.lua"
    BOSS = 4261623
    CHIRADA, SUPARNA = 4261632, 4261631

    def to_the_blast(self):
        self.pull()
        self.tick(10.0, 45.0)

    def to_her_sisters(self):
        self.to_the_blast()
        self.tick(47.0)

    def beaten(self, layout):
        self.lua.globals().onHealthFloor(self.director, layout, 0)

    def suparna_red_first(self):
        self.lua.execute("local r = math.random; math.random = function(n) if n == 2 then return 2 end; "
                         "return n and r(n) or r() end")

    def test_aerial_blast_is_harder_the_fewer_monoliths_stand(self):
        for fallen, factor in ((0, 1.0), (1, 1.8), (3, 3.39), (4, 4.2)):
            self.setUp()
            self.pull()
            for monolith in list(self.lua.globals().MONOLITHS.values())[:fallen]:
                self.lua.globals().onHealthFloor(self.director, monolith.layout, 0)
            self.tick(3.0)
            self.calls.clear()
            self.tick(10.0, 45.0)
            self.assertEqual(self.used(1385), [1385])
            self.assertEqual([args[1:] for args in self.named("scale_action")], [[factor]])
            self.tick(4.0)
            crumbled = [args for args in self.named("play_action_timeline") if args[1] == 1715]
            self.assertEqual(len(crumbled), 4 - fallen)

    def test_she_goes_below_90_and_the_first_plumes_come_from_where_she_is(self):
        """c7913fc7: 86.8 % as she went, 0.96 s after the lock her 90th fell in; her plumes out of (-0.24, -16.86)."""
        self.pull()
        self.tick(5.0, 90.0)
        self.assertNotIn(1415, [args[1] for args in self.named("play_action_timeline")])
        self.tick(5.0, 89.0)
        self.assertIn(1415, [args[1] for args in self.named("play_action_timeline")])
        self.boss_at = (-0.24, -16.86)
        self.calls.clear()
        self.tick(14.0)
        razor = self.lua.globals().RAZOR_PLUME
        out = {(round(args[1], 2), round(args[3], 2)) for args in self.named("spawn_bnpc") if args[0] == razor}
        self.assertEqual(out, {(-0.24, -16.86)})

    def test_the_plumes_go_for_the_monoliths_and_the_bots_for_the_plumes(self):
        self.pull()
        self.tick(24.0, 84.0)
        plumes = self.named("fixate_bnpc")
        rocks = {monolith.layout for monolith in self.lua.globals().MONOLITHS.values()}
        self.assertEqual(len(plumes), 6)
        self.assertTrue({args[1] for args in plumes} <= rocks)
        # Nothing else is theirs to go for (Bob's marks of 2026-12-31), and each stands first.
        self.assertEqual(self.named("set_hate"), [])
        self.assertEqual(self.named("stand_till_hit"), [[args[0], 4.9] for args in plumes])
        self.assertEqual(self.named("focus_bnpc")[-1][0], plumes[0][0])
        for args in plumes:
            self.dies(4261625, args[0])
        self.assertEqual(self.named("focus_bnpc")[-1][0], self.BOSS)

    def test_a_plume_whose_monolith_is_gone_turns_to_the_party(self):
        self.pull()
        self.lua.execute("math.random = function(n) return n and 1 or 0.0 end")
        self.tick(24.0, 84.0)
        first = 4261604
        after = [args[0] for args in self.named("fixate_bnpc") if args[1] == first]
        self.assertEqual(len(after), 6)
        self.lua.globals().onHealthFloor(self.director, first, 0)
        self.tick(1.5)
        self.assertEqual(self.named("set_hate"), [])
        self.tick(1.5)
        self.assertEqual([[args[0], args[2]] for args in self.named("set_hate")], [[id, 1] for id in after])

    def test_her_tank_leaves_her_at_the_north_till_the_plumes_are_on_their_way(self):
        """Bob's run of 2026-12-31: brought back to the middle, she let the first six out among the party. Retail's stood
        at the north till 4.6 s after the last two (f7428381.)"""
        self.pull()
        self.boss_at = (0.0, -21.7)
        self.fighting = 2  # a bot
        self.tick(3.0, 84.0)
        while not self.used(1390):
            self.tick(0.5)
        self.calls.clear()
        self.tick(18.5)
        self.assertEqual(len([args for args in self.named("spawn_bnpc") if args[0] == 4261625]), 6)
        self.assertEqual(self.named("member_position"), [])
        self.tick(3.0)
        self.assertTrue(self.named("member_position"))

    def test_either_sisters_is_the_red_one_first_and_the_others_next(self):
        firsts = set()
        for pick in (1, 2):
            self.setUp()
            self.lua.execute(f"local r = math.random; math.random = function(n) if n == 2 then return {pick} end; "
                             "return n and r(n) or r() end")
            self.to_her_sisters()
            seen = []
            for _ in range(3):
                while 35 not in [args[1] for args in self.named("bnpc_control")]:
                    self.tick(0.5)
                ties = {list(args[2].values())[1]: args[0] for args in self.named("bnpc_control") if args[1] == 35}
                seen.append(ties[11])
                for layout in (self.CHIRADA, self.SUPARNA):
                    self.beaten(layout)
                self.calls.clear()
            self.assertEqual(len(set(seen[:2])), 2)
            self.assertEqual(seen[0], seen[2])
            firsts.add(seen[0])
        self.assertEqual(firsts, {self.CHIRADA, self.SUPARNA})

    def test_a_sister_beaten_takes_what_she_gave_with_her(self):
        self.suparna_red_first()
        self.to_her_sisters()
        gained = {args[1]: args[4] if len(args) > 4 else None for args in self.named("gain_effect")}
        self.assertEqual(gained, {290: None, 279: -2510})
        self.assertEqual([args[1] for args in self.named("set_health_floor")], [1, 1])
        self.beaten(self.CHIRADA)
        self.assertEqual([args[1] for args in self.named("lose_effect")], [279])
        self.beaten(self.CHIRADA)
        self.beaten(self.SUPARNA)
        self.assertEqual([args[1] for args in self.named("lose_effect")], [279, 290])
        self.tick(2.0)
        self.assertEqual({args[0] for args in self.named("fade_out_bnpc")}, {self.CHIRADA, self.SUPARNA})
        self.assertNotIn(1384, self.used())

    def test_only_a_sister_left_standing_shrieks(self):
        self.suparna_red_first()
        self.to_her_sisters()
        self.beaten(self.CHIRADA)
        self.tick(35.0)
        self.assertNotIn(1384, self.used())
        self.tick(15.0)
        self.assertEqual(self.used(1384), [1384])
        self.assertEqual([args[1] for args in self.named("lose_effect")], [279, 290])
        self.tick(5.0)
        self.assertEqual([args[0] for args in self.named("despawn_bnpc")][-2:], [self.CHIRADA, self.SUPARNA])

    def test_every_round_after_the_first_is_the_second(self):
        """The whirlwinds end 82 s after they came, her sisters beaten or not; then pairs of them, seven razor plumes and a
        satin one, the Eye, and her sisters from the east and west with each other's tethers, over and over (guessed: she
        fell in the second's.)"""
        self.to_her_sisters()
        for layout in (self.CHIRADA, self.SUPARNA):
            self.beaten(layout)
        self.assertEqual(self.spots(1386)[:4], [(0.0, -14.9), (12.7, 8.2), (-12.9, 8.2), (0.0, -0.1)])
        for _ in range(2):
            self.calls.clear()
            while 2120 not in [args[0] for args in self.named("log_message")]:
                self.tick(0.5)
            self.calls.clear()
            self.tick(60.5)
            self.assertEqual(len(self.used(1386)), 18)
            spawned = [args[0] for args in self.named("spawn_bnpc")]
            self.assertEqual((spawned.count(4261629), spawned.count(4261625)), (1, 7))
            self.assertIn(1387, self.used())
            self.assertEqual({args[0]: args[1] for args in self.named("spawn_bnpc")
                              if args[0] in (self.CHIRADA, self.SUPARNA)}, {self.CHIRADA: 21.41, self.SUPARNA: -21.26})
            ties = {args[0]: list(args[2].values())[1] for args in self.named("bnpc_control") if args[1] == 35}
            self.assertEqual((set(ties), set(ties.values())), ({self.CHIRADA, self.SUPARNA}, {11, 4}))
            for layout in (self.CHIRADA, self.SUPARNA):
                self.beaten(layout)
            self.tick(45.0)
            self.assertEqual(len(self.used(1387)), 14)

    def test_a_beaten_sisters_line_goes(self):
        """Retail's ActorControl 47 from her as what she gave Garuda goes (four sisters, three runs)."""
        self.to_her_sisters()
        while 35 not in [args[1] for args in self.named("bnpc_control")]:
            self.tick(0.5)
        self.assertNotIn(47, [args[1] for args in self.named("bnpc_control")])
        self.beaten(self.CHIRADA)
        self.assertEqual([args[0] for args in self.named("bnpc_control") if args[1] == 47], [self.CHIRADA])

    def test_a_monolith_goes_through_its_three_states(self):
        self.pull()
        rock = 4261604
        shown = []
        for percent in (100, 64, 36, 34, 34):
            self.update({self.BOSS: {"hp": 99000, "max_hp": 100000, "x": 0.5, "y": 0.0, "z": 0.5, "target_id": 1,
                                     "target": "player"}}, {self.BOSS: 99, rock: percent})
            shown.append([list(args[2].values())[2] for args in self.named("bnpc_control") if args[0] == rock])
        self.lua.globals().onHealthFloor(self.director, rock, 0)
        shown.append([list(args[2].values())[2] for args in self.named("bnpc_control") if args[0] == rock])
        self.assertEqual(shown, [[], [118], [118], [118, 116], [118, 116], [118, 116, 112]])
        self.assertEqual(len(self.lua.globals().standingMonoliths()), 3)

    def test_a_wipe_brings_the_monoliths_back(self):
        self.to_her_sisters()
        self.lua.globals().onPartyWipe(self.director)
        self.assertEqual(len(self.lua.globals().standingMonoliths()), 4)
        self.setUp()
        self.to_her_sisters()
        self.wipe_and_again()
        self.tick(10.0)
        self.assertEqual(self.used(), [1379, 1380])


class AkhAfahHardTest(FrameworkScriptTest):
    """The Akh Afah Amphitheatre (Hard) (`cfc_79.lua`), what `duty-sim` can't play (Bob's Chronofoil captures
    d47efb6a, 0053823a and 6064cd09 of 2026-12-24 and The Scrub's guide): that her health moves her on, each weapon
    first, whom the marks go to, a soldier left standing, the ice round the edge, the ring's order and the bots' spots,
    and the round again."""

    SCRIPT = "cfc_79.lua"
    SHIVA, SOLDIER, PRISON = 4738615, 4738618, 99377001
    PARTY = {"player": (0.0, 5.0, 1), "party2": (0.0, -5.0, 2), "party3": (4.0, 5.0, 3), "party4": (-4.0, 5.0, 4),
             "party5": (2.0, 7.0, 5), "party6": (-2.0, 7.0, 6)}

    def setUp(self):
        super().setUp()
        self.at = {key: [x, z] for key, (x, z, _) in self.PARTY.items()}
        self.down = set()
        self.hp = 100.0
        self.her = (0.0, 0.0)

    def tick(self, seconds, hp=None):
        self.hp = hp = self.hp if hp is None else hp
        for _ in range(int(seconds * 2)):
            info = {key: {"x": self.at[key][0], "y": 0.0, "z": self.at[key][1], "id": actor, "hp": 5000,
                          "class_job": 19 if actor == 2 else 6}
                    for key, (_, _, actor) in self.PARTY.items()}
            info[self.SHIVA] = {"hp": hp * 1000, "max_hp": 100000, "x": self.her[0], "y": 0.0, "z": self.her[1],
                                "target": 2, "target_id": 2}
            for soldier in self.lua.globals().soldiers.values():
                info[f"actor{soldier.id}"] = {"hp": 0 if soldier.id in self.down else 13411}
            self.update(info, {self.SHIVA: hp})

    def used(self):
        return [args[1] for args in self.named("actor_use_action")]

    def pull(self, first):
        """A pull with `first` her first weapon, and the same whenever it's either."""
        self.lua.globals().either = lambda: first
        self.tick(0.5)
        self.tick(0.5, 94.0)

    def fell(self, count=4):
        for soldier in list(self.lua.globals().soldiers.values())[:count]:
            self.down.add(soldier.id)
            self.lua.globals().onActorDeath(self.director, self.SOLDIER, self.lua.table_from({"x": 0, "y": 0, "z": 0}),
                                            soldier.id)

    def until(self, action, hp):
        for _ in range(100):
            if action in self.used():
                return
            self.tick(0.5, hp)
        self.fail(f"no {action} at {hp} %")

    def test_each_weapon_comes_once_before_the_soldiers(self):
        for first, order in (("staff", [2453, 2455, 3199, 2451, 2454, 2452]),
                             ("sword", [2451, 2454, 2452, 2453, 2455, 3199])):
            self.setUp()
            self.pull(first)
            for action, hp in ((order[2], 84.0), (2462, 78.0), (order[3], 74.0), (order[5], 64.0)):
                self.until(action, hp)
            self.tick(1.5)
            hers = [action for action in self.used() if action not in (2456, 2462)]
            self.assertEqual(hers, order)
            self.assertEqual(self.used().count(2462), 5)
            # Four marked, never her tank, each with a helper's circle of its own.
            marked = [args[2] for args in self.named("actor_use_action") if args[1] == 2456]
            self.assertEqual(len(set(marked)), 4)
            self.assertNotIn(2, marked)
            self.assertEqual(sorted(args[0] for args in self.named("actor_control") if args[1] == 34), sorted(marked))
            self.assertEqual([args[1] for args in self.named("lose_effect")], [527, 526] if first == "staff" else
                             [526, 527])

    def test_her_health_moves_her_on(self):
        """A slow party: three auto-attacks past 95 %, the weapon's moves over and over past 85 %; a quick one: no
        circles (capture 0053823a.) Each line once a pull."""
        self.lua.globals().either = lambda: "staff"
        self.tick(30.0)
        self.assertEqual(self.used(), [])
        self.tick(60.0, 90.0)
        self.assertEqual(self.used().count(2453), 1)
        self.assertGreaterEqual(self.used().count(2455), 2)
        self.assertGreaterEqual(self.used().count(2460), 1)
        self.assertNotIn(3199, self.used())
        self.tick(20.0, 74.0)
        self.assertIn(2451, self.used())
        self.assertNotIn(2462, self.used())
        self.assertNotIn(2297, [args[1] for args in self.named("yell")])
        self.tick(50.0, 64.0)
        self.fell()
        self.tick(80.0, 39.0)
        yells = [args[1] for args in self.named("yell")]
        self.assertIn(2297, yells)
        self.assertEqual(len(yells), len(set(yells)))

    def test_the_bots_keep_out_of_the_five_circles(self):
        for turned in (0, 45):
            self.setUp()
            self.lua.execute(f"local r = math.random; math.random = function(n) if n == 2 then return "
                             f"{1 if turned == 0 else 2} end; return n and r(n) or r() end")
            self.pull("staff")
            self.tick(12.0, 84.0)
            self.tick(8.5, 80.0)
            spots = {args[0]: (args[1], args[2]) for args in self.named("member_position")}
            self.assertEqual(set(spots), {2, 3, 4, 5, 6})
            circles = [list(circle.values())[1:] for circle in self.lua.globals().circleSpots(turned).values()]
            self.assertAlmostEqual(math.hypot(*circles[1]), 15.0)
            for x, z in spots.values():
                for cx, cz in circles:
                    self.assertGreater(math.hypot(x - cx, z - cz), 10.6)
            # Her tank no further out than it must be: she's after them.
            self.assertAlmostEqual(math.hypot(*spots[2]), 12.0)

    def test_a_soldier_left_standing_is_the_end(self):
        for fallen in (4, 3):
            self.setUp()
            self.to_the_soldiers()
            self.assertEqual(self.lua.globals().soldiers_left, 4)
            self.assertEqual(len(self.named("join_fight")), 4)
            self.fell(fallen)
            self.tick(55.0, 39.0)
            # (Each crystal goes with its own soldier.)
            gone = [args[0] for args in self.named("eobj_timeline") if list(args[1].values()) == [1, 2]]
            self.assertEqual(gone, [2004351, 2004350, 2004349, 2004240][:fallen])
            self.assertIn(2466, self.used())
            self.assertIn(2442, self.used())
            factors = [args[1] if len(args) > 1 else None for args in self.named("scale_action")]
            self.assertEqual(factors, [None] if fallen == 4 else [100.0, None])

    def test_a_soldiers_crystal_goes_as_it_falls_and_the_bots_go_on(self):
        """Bob's run of 2026-12-25: no crystal ever went and the bots stayed on the first (whose death was never seen),
        so the last soldier stood as she vanished."""
        self.to_the_soldiers()
        ids = [soldier.id for soldier in self.lua.globals().soldiers.values()]
        crystals = [2004351, 2004350, 2004349, 2004240]
        self.assertEqual(self.named("focus_bnpc"), [[ids[0]]])
        # The second falls first: its own crystal, and the bots stay on the one they're on.
        for fell, gone, focus in ((1, [1], 0), (0, [1, 0], 2), (2, [1, 0, 2], 3), (3, [1, 0, 2, 3], None)):
            self.calls.clear() if fell == 1 else None
            self.down.add(ids[fell])
            self.lua.globals().onActorDeath(self.director, self.SOLDIER,
                                            self.lua.table_from({"x": 0, "y": 0, "z": 0}), ids[fell])
            self.assertEqual([args[0] for args in self.named("eobj_timeline") if list(args[1].values()) == [1, 2]],
                             [crystals[i] for i in gone])
            if focus is not None:
                self.assertEqual(self.named("focus_bnpc")[-1], [ids[focus]])
            self.tick(1.0)
        self.assertEqual(self.lua.globals().soldiers_left, 0)

    def test_she_calls_her_soldiers_from_the_middle(self):
        """Three pulls of three; in Bob's run of 2026-12-25 she did it 12.5 yalms out, where she'd followed her tank."""
        self.pull("sword")
        self.tick(18.0, 74.0)
        self.her = (-9.4, 8.3)
        self.calls.clear()
        for _ in range(100):
            if any(args[1] == 3211 for args in self.named("play_action_timeline")):
                break
            self.tick(0.5, 64.0)
        order = [(name, args) for name, args in self.calls if name in ("sweep_bnpc", "move_bnpc") or
                 name == "play_action_timeline" and args[1] == 3211]
        self.assertEqual([name for name, _ in order], ["sweep_bnpc", "move_bnpc", "play_action_timeline"])
        self.assertEqual(order[0][1][:5], [self.SHIVA, 0.0, 0.0, 0.0, 12.0])
        self.assertEqual(order[1][1][:5], [self.SHIVA, 0.0, 0.0, 0.0, 0.0])
        self.assertTrue(any(args[0] == self.SHIVA and args[1] >= 5.75 for args in self.named("busy_bnpc")))
        self.assertIn([2, 0.0, -4.5, 5.75], self.named("member_position"))

    def test_her_tank_brings_her_back(self):
        """Off after her tank, a bot, she's brought back past the middle; retail's never strayed over 6.4 yalms."""
        self.pull("staff")
        self.her = (0.0, 6.0)
        self.tick(2.0, 90.0)
        self.assertEqual([args for args in self.named("member_position") if args[0] == 2], [])
        self.her = (0.0, 10.0)
        self.tick(0.5)
        self.assertEqual(self.named("member_position")[-1][:3], [2, 0.0, -4.5])
        self.her = (0.0, 3.0)
        self.calls.clear()
        self.tick(2.0)
        self.assertEqual([args for args in self.named("member_position") if args[0] == 2], [])

    def test_she_comes_back_to_her_tank_after_the_freeze(self):
        self.to_the_soldiers()
        self.fell()
        self.at["party2"] = [1.6, -5.0]
        self.until(2442, 39.0)
        self.tick(6.0)
        back = [args for args in self.named("warp_bnpc") if args[0] == self.SHIVA][-1]
        self.assertEqual([back[1], back[3], len(back)], [1.6, -5.0, 5])

    def to_the_soldiers(self):
        self.pull("sword")
        self.tick(18.0, 74.0)
        self.tick(24.0, 64.0)

    def to_the_last_part(self):
        self.to_the_soldiers()
        self.fell()
        self.until(2442, 39.0)
        self.tick(3.5)
        self.assertTrue(self.lua.globals().edge_ice)

    def test_the_edge_holds_whoever_touches_it_once_it_is_ice(self):
        self.to_the_soldiers()
        self.at["player"] = [0.0, 19.6]
        self.tick(2.0)
        self.assertEqual([args for args in self.named("gain_effect") if args[1] == 487], [])
        self.at["player"] = [0.0, 5.0]
        self.setUp()
        self.to_the_last_part()
        self.calls.clear()
        self.at["player"] = [0.0, 19.6]
        self.at["party3"] = [18.0, 0.0]
        self.tick(0.5)
        self.assertEqual([args[:2] for args in self.named("gain_effect")], [[1, 487]])
        # A bot too near is turned back.
        self.assertEqual([args[:3] for args in self.named("member_position") if args[0] == 3][-1], [3, 14.0, 0.0])
        self.tick(2.0)
        self.assertEqual([args[0] for args in self.named("spawn_bnpc")], [self.PRISON])
        self.assertEqual(len([args for args in self.named("gain_effect") if args[1] == 487]), 1)
        self.assertEqual(self.named("lose_effect"), [args for args in self.named("lose_effect") if args[1] != 487])
        self.at["player"] = [0.0, 17.0]
        self.lua.globals().onActorDeath(self.director, self.PRISON, self.lua.table_from({"x": 0, "y": 0, "z": 19.6}))
        self.assertIn([1, 487], [args[:2] for args in self.named("lose_effect")])

    def test_the_ring_goes_round_and_it_all_comes_again(self):
        self.to_the_last_part()
        self.calls.clear()
        self.tick(20.0)
        warps = [args for args in self.named("warp_bnpc") if args[0] != self.SHIVA]
        ring = [(args[1], args[3]) for args in warps][-9:]
        self.assertEqual(ring[-1], (0.0, 0.0))
        angles = [math.degrees(math.atan2(x, z)) for x, z in ring[:-1]]
        for before, after in zip(angles, angles[1:]):
            self.assertAlmostEqual((before - after) % 360, 45.0, places=3)
        # The bots: where the eighth lands till the first has, then where the first did.
        spots = [tuple(args[0].tank.values()) for args in self.named("party_positions") if args and args[0]][-2:]
        # (Her tank's: the same way, three yalms nearer.)
        for spot, circle in zip(spots, (ring[7], ring[0])):
            self.assertAlmostEqual(spot[0], circle[0] * 0.8)
            self.assertAlmostEqual(spot[1], circle[1] * 0.8)
        self.assertEqual(self.used().count(2461), 1)
        # The weapon she didn't have with the soldiers.
        self.tick(35.0)
        self.assertIn(2453, self.used())
        self.assertIn(2460, self.used())
        self.assertNotIn(2451, self.used())
        self.assertEqual(self.used().count(2461), 2)

    def test_a_wipe_puts_the_floor_back(self):
        self.to_the_last_part()
        self.calls.clear()
        self.lua.globals().onPartyWipe(self.director)
        back = {args[0]: list(args[1].values()) for args in self.named("eobj_timeline")}
        self.assertEqual(set(back.values().__iter__().__next__()), {1, 2})
        self.assertEqual(set(back), {2004351, 2004350, 2004349, 2004240, 2004238, 2004239})
        self.assertFalse(self.lua.globals().edge_ice)
        self.assertEqual(self.named("set_bgm"), [[230]])
        self.assertEqual([args[0] for args in self.named("spawn_bnpc")].count(self.SHIVA), 1)


class StrikingTreeHardTest(FrameworkScriptTest):
    """The Striking Tree (Hard) (`cfc_77.lua`), what `duty-sim` can't play (Bob's Chronofoil capture a36714ff of
    2026-12-15): the storm's helpers and orbs, the orbs' three, the pair's Causality and what ends or moves it, and
    his judgment after he reached half his health with an arbiter standing."""

    SCRIPT = "cfc_77.lua"
    RAMUH, ARBITER, ORB = 4712010, 4712011, 2004106
    # (Ten yalms out at the quarter turns: 3 yalms and more from every spot an orb can lie on.)
    PARTY = {"player": (0.0, 10.0, 1), "party2": (10.0, 0.0, 2), "party3": (0.0, -10.0, 3), "party4": (-10.0, 0.0, 4)}

    def setUp(self):
        super().setUp()
        self.at = {key: [x, z] for key, (x, z, _) in self.PARTY.items()}
        self.down = set()
        self.arbiters = []

    def tick(self, seconds, hp=100.0):
        for _ in range(int(seconds * 2)):
            info = {key: {"x": self.at[key][0], "y": 75.0, "z": self.at[key][1], "id": actor,
                          "hp": 0 if actor in self.down else 5000, "class_job": 19 if actor == 2 else 6}
                    for key, (_, _, actor) in self.PARTY.items()}
            info[self.RAMUH] = {"hp": hp * 1000, "max_hp": 100000, "x": 0.0, "y": 75.0, "z": 0.0, "target": 1}
            for actor in self.arbiters:
                info[f"actor{actor}"] = {"hp": 21669}
            self.update(info, {self.RAMUH: hp})

    def cast(self, action, target=None):
        self.lua.globals().onActorCast(self.director, self.RAMUH, action, 1001, 0.0, 75.0, 0.0, target)

    def test_the_storm_marks_three_strikes_two_spots_and_leaves_orbs_to_take(self):
        self.tick(1.0)
        self.assertEqual(len(self.named("hit_ends")), 1)
        self.calls.clear()
        self.cast(2276)
        used = self.named("actor_use_action")
        on = [args for args in used if args[1] == 2278]
        ground = [args for args in used if args[1] == 2277]
        # The eighth, ninth and twelfth helper on three of the party, the tenth and eleventh on the ground.
        self.assertEqual([args[0] for args in on], [1009, 1010, 1013])
        self.assertEqual(len({args[2] for args in on}), 3)
        self.assertEqual([args[0] for args in ground], [1011, 1012])
        self.assertEqual(len([args for args in self.named("actor_control") if args[1] == 34]), 3)
        aims = self.named("aim_action")
        self.assertEqual(len(aims), 2)
        for aim in aims:
            self.assertIn(round(math.hypot(aim[2], aim[4])), (7, 13, 17))
        self.assertEqual(self.named("spawn_eobj"), [])
        self.tick(5.0)
        orbs = self.named("spawn_eobj")
        self.assertEqual([args[0] for args in orbs], [self.ORB, self.ORB])
        self.assertEqual(sorted(args[2] for args in orbs), [0x00500003, 0x00510003])
        self.assertEqual({args[4] for args in orbs}, {5})

        # Someone walks over one: hidden, Electroconductivity 1 for 10 s, the object gone 3.25 s after.
        spot = orbs[0][1]
        self.calls.clear()
        self.at["party2"] = [spot.x, spot.z]
        self.tick(0.5)
        self.assertEqual([args[:2] for args in self.named("eobj_control")], [[self.ORB, 106]])
        self.assertEqual(self.named("gain_effect"), [[2, 512, 1, 10.0]])
        self.assertEqual(self.named("delete_eobj"), [])
        self.at["party2"] = [10.0, 0.0]
        self.tick(4.0)
        self.assertEqual(len(self.named("delete_eobj")), 1)

    def orbs_for(self, count):
        """`count` orbs on the ground, by storms with the party out of their reach; where they lie."""
        g = self.lua.globals()
        for _ in range((count + 1) // 2):
            self.cast(2276)
            self.tick(5.0)
        return [(orb.at.x, orb.at.z) for orb in g.orbs.values()][:count]

    def test_causality_costs_600_an_action_until_one_of_the_two_has_three_orbs(self):
        self.tick(1.0)
        spots = self.orbs_for(3)
        self.assertEqual(len(spots), 3)
        self.calls.clear()
        self.cast(2281)
        self.tick(3.0)
        tolls = self.named("action_toll")
        self.assertEqual([args[1:] for args in tolls], [[514, 600], [514, 600]])
        first, second = tolls[0][0], tolls[1][0]
        self.assertNotEqual(first, second)
        self.assertEqual([args for args in self.named("actor_control") if args[1] == 35][0][0], first)
        tie = [args for args in self.named("actor_control") if args[1] == 35][0][2]
        self.assertEqual(list(tie.values()), [0, 21, second, 15])
        self.assertEqual([args[:2] for args in self.named("gain_effect")], [[first, 514], [second, 514]])

        # The first of them takes three orbs, each within 10 s of the last: 1, 2, then Surge Protection, and both
        # are free of it.
        key = next(k for k, (_, _, actor) in self.PARTY.items() if actor == first)
        self.calls.clear()
        for spot in spots:
            self.at[key] = list(spot)
            self.tick(1.0)
        gains = [args for args in self.named("gain_effect") if args[0] == first]
        self.assertEqual(gains, [[first, 512, 1, 10.0], [first, 512, 2, 10.0], [first, 517, 0, 55.0]])
        self.assertEqual(sorted(args[0] for args in self.named("lose_effect") if args[1] == 514), sorted([first, second]))
        self.assertEqual([args[0] for args in self.named("actor_control") if args[1] == 47], [first])
        self.assertEqual(sorted(args for args in self.named("action_toll")),
                         sorted([[first, 514, 0], [second, 514, 0]]))

    def test_one_bot_of_a_pair_goes_for_the_orbs_and_not_the_tank(self):
        """The guide: one of the two takes the three orbs. Two bots after the same orbs left each short of three."""
        for _ in range(12):
            self.setUp()
            self.tick(1.0)
            self.assertEqual(len(self.orbs_for(3)), 3)
            self.calls.clear()
            self.cast(2281)
            self.tick(3.0)
            pair = [args[0] for args in self.named("action_toll")]
            sent = {args[0] for args in self.named("member_position")}
            bots = [actor for actor in pair if actor != 1]
            self.assertEqual(len(sent), 1, (pair, sent))
            self.assertIn(sent.pop(), [actor for actor in bots if actor != 2] or bots)

    def test_a_runner_waits_for_three_orbs_and_the_rest_keep_off_them(self):
        """Bob's run of 2026-12-22: a pair's runner took the two orbs of each storm as they came, its two ran out
        after ten seconds (19 tied in four pulls, two pairs freed by an orb; all eight tied at once.) Retail's
        party left the orbs lying: three to nine untaken at each 2281."""
        self.tick(1.0)
        self.assertEqual(len(self.orbs_for(2)), 2)
        # Each orb is ground for the party's members to keep off, as it lands.
        fenced = self.named("hazard")
        self.assertEqual(len(fenced), 2)
        self.assertEqual({args[4] for args in fenced}, {2.5})
        self.calls.clear()
        self.cast(2281)
        self.tick(8.0)
        # Tied, with two orbs lying: nobody is sent for them.
        self.assertEqual(len(self.named("action_toll")), 2)
        self.assertEqual(self.named("member_position"), [])
        self.assertEqual(self.named("clear_hazard"), [])

        # The next storm's two make four: the runner is sent for the nearest, which is no longer ground to keep off.
        self.calls.clear()
        self.assertEqual(len(self.orbs_for(4)), 4)
        self.tick(1.0)
        sent = self.named("member_position")
        self.assertTrue(sent)
        self.assertEqual(len({args[0] for args in sent}), 1)
        # (A nearer one landing meanwhile is gone for instead, and the first is ground to keep off again.)
        opened = [args[0] for args in self.named("clear_hazard")]
        closed = [args[0] for args in self.named("hazard")]
        self.assertEqual(sorted(set(opened) - {opened[-1]}), sorted(set(opened) & set(closed) - {opened[-1]}))
        lying = {0x00770000 + orb.number: orb for orb in self.lua.globals().orbs.values()}
        orb = lying[opened[-1]]
        self.assertEqual([sent[-1][1], sent[-1][2]], [orb.at.x, orb.at.z])
        # The runner takes its three, one after the other, each sent for in its turn: both are free.
        runner = sent[-1][0]
        key = next(k for k, (_, _, actor) in self.PARTY.items() if actor == runner)
        for _ in range(3):
            to = self.named("member_position")[-1]
            self.at[key] = [to[1], to[2]]
            self.tick(1.0)
        self.assertIn([runner, 517, 0, 55.0], self.named("gain_effect"))
        self.assertEqual(len([args for args in self.named("lose_effect") if args[1] == 514]), 2)
        self.assertEqual(len(self.lua.globals().pairs_tied), 0)

    def test_two_pairs_runners_dont_go_for_the_same_orbs(self):
        self.tick(1.0)
        self.assertEqual(len(self.orbs_for(4)), 4)
        self.cast(2281)
        self.tick(3.0)
        self.cast(2281)
        self.calls.clear()
        self.tick(3.0)
        # Four orbs, two pairs: three for the first pair's runner, one left, so the second pair's waits.
        self.assertEqual(len(self.lua.globals().pairs_tied), 2)
        self.assertEqual(len({args[0] for args in self.named("member_position")}), 1)

    def test_one_of_the_pair_fallen_another_takes_their_place(self):
        self.tick(1.0)
        self.cast(2281)
        self.tick(3.0)
        first, second = [args[0] for args in self.named("action_toll")]
        self.calls.clear()
        self.down.add(second)
        self.tick(1.0)
        self.assertEqual([args[0] for args in self.named("actor_control") if args[1] == 47], [first])
        gained = [args for args in self.named("gain_effect") if args[1] == 514]
        self.assertEqual(len(gained), 1)
        other = gained[0][0]
        self.assertNotIn(other, (first, second))
        ties = [args for args in self.named("actor_control") if args[1] == 35]
        self.assertEqual((ties[0][0], list(ties[0][2].values())[2]), (first, other))
        self.assertIn([other, 514, 600], self.named("action_toll"))

    def rounds_to_the_arbiters(self):
        self.tick(1.0)
        self.tick(1.0, hp=84.0)
        self.assertIn([self.RAMUH, 85], self.named("restart_timeline"))
        self.tick(1.0, hp=59.0)
        self.assertIn([self.RAMUH, 6201], self.named("restart_timeline"))
        self.tick(1.0, hp=59.0)
        spawned = [args for args in self.named("spawn_bnpc") if args[0] == self.ARBITER]
        self.assertEqual(len(spawned), 3)
        self.arbiters = [1014, 1015, 1016]

    def fall(self):
        g = self.lua.globals()
        self.arbiters = []
        for _ in range(3):
            g.onActorDeath(self.director, self.ARBITER, None)

    def test_his_judgment_after_the_arbiters_fell_in_time(self):
        self.rounds_to_the_arbiters()
        self.tick(6.0, hp=55.0)
        bolts = [args for args in self.named("actor_use_action") if args[1] == 2282]
        self.assertEqual(sorted(args[0] for args in bolts), [1014, 1015, 1016])
        self.tick(6.0, hp=55.0)
        on_him = [args for args in self.named("actor_use_action") if args[1] == 2283]
        self.assertEqual({args[2] for args in on_him}, {1001})
        self.assertEqual(self.named("set_invulnerable"), [])
        self.fall()
        self.tick(0.5, hp=52.0)
        self.assertIn([6205], [args[2:3] for args in self.named("battle_talk")])
        self.assertEqual([args for args in self.named("scale_action") if args[0] == 2279][-1], [2279, 1])
        self.assertIn([self.RAMUH, 6205], self.named("restart_timeline"))
        self.cast(2279)
        self.tick(14.0, hp=46.0)
        self.assertIn([self.RAMUH, 6202], self.named("restart_timeline"))
        self.tick(1.0, hp=29.0)
        self.assertIn([self.RAMUH, 6203], self.named("restart_timeline"))
        self.tick(1.0, hp=29.0)
        self.assertEqual(len([args for args in self.named("spawn_bnpc") if args[0] == self.ARBITER]), 4)

    def test_at_half_his_health_with_an_arbiter_standing_he_cant_be_hurt(self):
        self.rounds_to_the_arbiters()
        self.tick(1.0, hp=49.8)
        self.assertEqual(self.named("set_invulnerable"), [[self.RAMUH, True]])
        shielded = [args[0] for args in self.named("gain_effect") if args[1] == 775]
        self.assertEqual(len(shielded), 13)
        self.fall()
        self.tick(0.5, hp=49.8)
        self.cast(2279)
        self.tick(6.5, hp=49.8)
        self.assertEqual(self.named("set_invulnerable")[-1], [self.RAMUH, False])
        self.assertEqual(len([args for args in self.named("lose_effect") if args[1] == 775]), 13)

    def judgment_after(self, seconds):
        self.rounds_to_the_arbiters()
        self.tick(seconds, hp=55.0)
        self.fall()
        self.tick(3.0, hp=55.0)
        return [args for args in self.named("scale_action") if args[0] == 2279][-1][1]

    def sentenced(self):
        return [args for args in self.named("actor_use_action") if args[1] == 2614]

    # Retail's four pulls: five and eight 2283 landed on him and no 2614, 997; nine and one 2614 (3.15 s after the
    # ninth), 1616; fifteen and two (the second after the thirteenth), 32752, with everyone down. Here three arbiters
    # land theirs 13.7 s after they came and every 11.7 s after: six by 36 s, nine by 45, fifteen by 66.

    def test_his_judgment_with_fewer_than_nine_sentences(self):
        self.assertEqual(self.judgment_after(36.0), 1)
        self.assertEqual(self.sentenced(), [])

    def test_the_ninth_sentence_brings_his_helpers_2614_and_a_harder_judgment(self):
        self.assertAlmostEqual(self.judgment_after(45.0), 1616 / 997, places=4)
        # (The eleventh of his twelve helpers, on him.)
        self.assertEqual(self.sentenced(), [[1012, 2614, 1001]])

    def test_the_thirteenth_brings_another_and_fells_everyone(self):
        self.assertAlmostEqual(self.judgment_after(66.0), 32752 / 997, places=4)
        self.assertEqual(len(self.sentenced()), 2)

    def test_the_arbiters_stand_on_one_of_retails_two_sets_of_spots(self):
        self.rounds_to_the_arbiters()
        spots = sorted((args[1], args[3]) for args in self.named("spawn_bnpc") if args[0] == self.ARBITER)
        self.assertIn(spots, (sorted([(15.48, 9.03), (0.76, -16.38), (-13.94, 8.98)]),
                              sorted([(14.12, 7.82), (-0.57, -17.62), (-15.29, 7.75)])))

    def test_the_arbiter_at_30_percent_only_casts_2282(self):
        self.rounds_to_the_arbiters()
        self.fall()
        self.tick(0.5, hp=52.0)
        self.cast(2279)
        self.tick(14.0, hp=46.0)
        self.tick(1.5, hp=29.0)
        last = [args for args in self.named("spawn_bnpc") if args[0] == self.ARBITER][3]
        self.assertIn((last[1], last[3]), ((-15.29, 7.75), (-0.57, -17.62), (-14.86, 9.14)))
        self.arbiters = [1017]
        self.calls.clear()
        self.tick(32.0, hp=29.0)
        casts = [args[1] for args in self.named("actor_use_action") if args[0] == 1017]
        self.assertEqual(casts, [2282, 2282, 2282])

    def test_an_orb_under_surge_protection_is_static_condensation(self):
        self.tick(1.0)
        spots = self.orbs_for(4)
        self.assertEqual(len(spots), 4)
        self.calls.clear()
        for spot in spots:
            self.at["party3"] = list(spot)
            self.tick(1.0)
        self.assertEqual(self.named("gain_effect"),
                         [[3, 512, 1, 10.0], [3, 512, 2, 10.0], [3, 517, 0, 55.0], [3, 513, 1, 55.0]])

    def test_his_fall_hides_the_orbs_and_cuts_his_helpers_casts(self):
        self.tick(1.0)
        self.orbs_for(2)
        self.cast(2280, 2)
        self.tick(4.0)
        self.calls.clear()
        g = self.lua.globals()
        g.onActorDeath(self.director, self.RAMUH, None)
        self.assertEqual(len([args for args in self.named("stop_cast") if args[1] == 541]), 12)
        self.assertEqual([args[:2] for args in self.named("eobj_control")], [[self.ORB, 106]])
        self.assertEqual([args[0] for args in self.named("delete_eobj")], [self.ORB])
        self.assertIn([2, 66], self.named("lose_effect"))
        self.assertEqual(self.named("play_cutscene")[0][0], 562)

    def test_a_wipe_takes_the_orbs_and_brings_him_back(self):
        self.tick(1.0)
        self.orbs_for(2)
        self.calls.clear()
        g = self.lua.globals()
        g.onPartyWipe(self.director)
        self.assertEqual([args[0] for args in self.named("delete_eobj")], [self.ORB])
        self.assertEqual(len(self.named("release_bnpc")), 12)
        self.assertEqual([args[0] for args in self.named("spawn_bnpc")], [self.RAMUH] + [4724036] * 12)
        self.assertEqual(len(g.orbs), 0)


class ThornmarchHardTest(FrameworkScriptTest):
    """Thornmarch (Hard) (`cfc_66.lua`), what `duty-sim` can't play: the towers by who stands in them, and a wipe, which
    sends the trial back to its first moogle (so `duty-sim` has no stretch to rehearse: the fixture's
    `wipe_restarts`)."""

    SCRIPT = "cfc_66.lua"
    WAVES = [[9135959], [9135958, 9135956], [9135957, 9135954], [9135955, 9135953]]

    def tick(self, seconds, where=(0.0, 14.0)):
        for _ in range(int(seconds * 2)):
            self.update({"player": {"x": where[0], "y": 0.0, "z": where[1], "id": 1}})

    def begin(self):
        g = self.lua.globals()
        g.onCommence(self.director)
        self.tick(3.0)

    def fell(self, waves):
        g = self.lua.globals()
        for wave in waves:
            for layout in wave:
                g.onActorDeath(self.director, layout, None)
            self.tick(1.0)

    def test_the_first_goes_for_the_party_two_seconds_in(self):
        self.begin()
        self.assertEqual([args[2] for args in self.named("battle_talk")], [33804])
        self.assertEqual([args[0] for args in self.named("set_hate")], [9135959])
        # Each of the seven lies where it falls; the other six are held and untargetable till their wave.
        self.assertEqual(len(self.named("lie_fallen")), 7)
        self.assertEqual(len(self.named("hold_bnpc")), 6 + 12)

    def test_a_wave_comes_as_the_one_before_has_all_fallen(self):
        self.begin()
        g = self.lua.globals()
        g.onActorDeath(self.director, 9135959, None)
        self.assertEqual(self.named("command"), [[0x80000002, self.named("command")[0][1]]])
        self.assertEqual(list(self.named("command")[0][1].values()), [1])
        self.tick(1.0)
        # Each goes for whoever is nearest it, not for whom the fallen one was after.
        self.assertEqual(sorted(args[0] for args in self.named("set_hate")), [9135956, 9135958, 9135959])
        self.assertEqual(self.named("join_fight"), [])
        # One of two fallen: no wave yet.
        g.onActorDeath(self.director, 9135956, None)
        self.assertEqual(len(self.named("command")), 1)
        g.onActorDeath(self.director, 9135958, None)
        self.assertEqual(len(self.named("command")), 2)

    def towers(self, where):
        self.begin()
        self.fell(self.WAVES[:3])
        self.calls.clear()
        self.lua.globals().onActorCast(self.director, 9135955, 29193, 0, 0, 0, 0)
        self.assertEqual([args[2] for args in self.named("battle_talk")], [33809])
        self.tick(4.5, where)
        return [tuple(args[:3]) for args in self.named("map_effect")]

    def test_a_tower_shows_who_stands_in_it(self):
        # North of the middle, in the first tower (map effect 8.)
        effects = self.towers((0.0, -9.0))
        self.assertEqual(effects[:8], [(0, 1, 4), (8, 2, 1), (1, 1, 4), (9, 2, 1), (2, 1, 4), (10, 2, 1), (3, 1, 4),
                                       (11, 2, 1)])
        self.assertEqual(effects[8:], [(8, 32, 16)])
        self.tick(2.0, (1.0, 1.0))
        self.assertEqual(tuple(self.named("map_effect")[-1][:3]), (8, 64, 1))
        self.tick(1.0, (9.0, 1.0))
        self.assertEqual(tuple(self.named("map_effect")[-1][:3]), (9, 32, 16))
        self.calls.clear()
        self.tick(6.0, (9.0, 1.0))
        # Gone, then a helper from each: 29194 where someone stood, 29195 from the three empty ones.
        self.assertEqual([tuple(args[:3]) for args in self.named("map_effect")],
                         [(8, 8, 4), (9, 8, 4), (10, 8, 4), (11, 8, 4)])
        self.assertEqual([args[1] for args in self.named("actor_use_action")], [29195, 29194, 29195, 29195])

    def test_the_towers_go_with_the_one_that_called_them(self):
        # Connor's capture af05916c: it fell 5.1 s after they came, and nothing landed.
        self.towers((1.0, 1.0))
        self.calls.clear()
        self.lua.globals().onActorDeath(self.director, 9135955, None)
        self.assertEqual([tuple(args[:3]) for args in self.named("map_effect")],
                         [(0, 2, 4), (8, 8, 4), (1, 2, 4), (9, 8, 4), (2, 2, 4), (10, 8, 4), (3, 2, 4), (11, 8, 4)])
        self.tick(6.0, (1.0, 1.0))
        self.assertEqual(self.named("actor_use_action"), [])

    def test_the_third_wave_s_heals_itself_once_under_a_fifth(self):
        self.begin()
        self.fell(self.WAVES[:2])
        self.calls.clear()
        where = {"player": {"x": 0.0, "y": 0.0, "z": 14.0, "id": 1}}
        self.update(where, health={9135957: 21})
        self.assertEqual(self.named("actor_use_action"), [])
        self.update(where, health={9135957: 19})
        self.update(where, health={9135957: 12})
        self.assertEqual([args[1] for args in self.named("actor_use_action")], [29212])
        self.assertEqual(self.named("yell"), [[9135957, 13786]])

    def test_the_third_wave_s_heals_its_other_under_a_fifth_too(self):
        # 29212 is a cast on one of its wave: itself in Connor's run, 14625 in Boss Mod's ("can heal the moogle it
        # casts on", The Scrub's guide.) Once for each.
        self.begin()
        self.fell(self.WAVES[:2])
        self.calls.clear()
        where = {"player": {"x": 0.0, "y": 0.0, "z": 14.0, "id": 1}}
        self.update(where, health={9135957: 60, 9135954: 19})
        self.update(where, health={9135957: 60, 9135954: 15})
        heals = [args for args in self.named("actor_use_action") if args[1] == 29212]
        self.assertEqual(len(heals), 1)
        # (From 14622, on 14625: their actor IDs, the third and the sixth spawned.)
        self.assertNotEqual(heals[0][0], heals[0][2])
        self.update(where, health={9135957: 19, 9135954: 15})
        heals = [args for args in self.named("actor_use_action") if args[1] == 29212]
        self.assertEqual(len(heals), 2)
        self.assertEqual(heals[1][0], heals[1][2])
        # Not once 14622 itself has fallen.
        self.lua.globals().onActorDeath(self.director, 9135957, None)
        self.update(where, health={9135954: 10})
        self.assertEqual(len([args for args in self.named("actor_use_action") if args[1] == 29212]), 2)

    def test_the_pool_poisons_whoever_is_in_it_while_it_s_there(self):
        # Bob's run: status 3082 for 15 s from no one, 457 to 501 every 3 s, to the two within 8 yalms of its middle
        # 3 s and more after it came; nobody before that or after it was hidden (both runs.)
        self.king(0.0)
        came = hidden = None
        gains = []
        for tick in range(150):
            # The player in the middle throughout, the other 14 yalms off.
            self.calls.clear()
            self.update({"player": {"x": 1.0, "y": 0.0, "z": 1.0, "id": 1, "hp": 100},
                         "party1": {"x": 2.0, "y": 0.0, "z": 14.0, "id": 2, "hp": 100},
                         9135952: {"x": 0.0, "y": 0.0, "z": 0.0, "id": 77, "hp": 100, "target_id": 1}})
            names = [name for name, _ in self.calls]
            if "spawn_eobj" in names:
                came = tick / 2
            if "hide_eobj" in names:
                hidden = tick / 2
            gains += [(tick / 2, list(args)) for args in self.named("gain_effect")]
        self.assertIsNotNone(came)
        self.assertTrue(gains)
        self.assertEqual({tuple(args) for _, args in gains}, {(1, 3082, 0, 15.0, 470)})
        self.assertGreaterEqual(min(t for t, _ in gains), came + 3.0)
        self.assertLessEqual(max(t for t, _ in gains), hidden)

    def test_after_the_third_call_come_what_the_guide_names(self):
        # Never seen on retail (the king fell first): the towers for 16 s with three volleys of comets, 14622's three
        # from the middle with the inner first, then a stack, a line at someone, a hit on his target and 29210 twice.
        self.king(120.0)
        self.calls.clear()
        order = []
        towers = {}
        for tick in range(230):
            self.calls.clear()
            self.king_update()
            for args in self.named("actor_use_action"):
                order.append((tick / 2, args[1]))
                if args[1] == 29208:
                    self.line_at = args[2]
            for args in self.named("map_effect"):
                if args[0] == 8:
                    towers.setdefault((args[1], args[2]), tick / 2)
        actions = [action for _, action in order]
        self.assertEqual([a for a in actions if a in (29190, 29193, 29198, 29200, 29203, 29208, 29209)][:7],
                         [29190, 29193, 29198, 29200, 29203, 29208, 29209])
        self.assertEqual(actions.count(29199), 3 * 2)
        self.assertEqual([a for a in actions if a in (29201, 29202, 29619)], [29201, 29202, 29619])
        # 29210 twice, and the first call again.
        self.assertEqual(actions[actions.index(29209) + 1:][:3], [29210, 29210, 29188])
        # The towers stand 16 s with their king (8 in their wave.)
        self.assertAlmostEqual(towers[(8, 4)] - towers[(2, 1)], 16.0, delta=0.6)
        # The line names one of the party, the hit his target.
        self.assertIn(self.line_at, (1, 2))

    def test_the_bots_are_told_of_the_pool_from_its_cast_until_it_s_hidden(self):
        # Bob, 2026-12-05: "the bots aren't told to leave the puddle". From 29207's beginning (a player sees its
        # marker) until it's hidden, 8 yalms round where 14626 stood.
        self.king(0.0)
        told = cast = None
        for tick in range(150):
            self.calls.clear()
            self.king_update()
            if 29207 in [args[1] for args in self.named("actor_use_action")]:
                cast = tick
            if self.named("hazard"):
                told = (tick, list(self.named("hazard")[0]))
        self.assertIsNotNone(told)
        self.assertEqual(told[0], cast)
        key, x, y, z, radius, seconds = told[1]
        self.assertEqual((key, radius), (2002791, 8.0))
        self.assertAlmostEqual(seconds, 5.8 + 14.83)
        # A wipe takes it away.
        self.calls.clear()
        self.lua.globals().clear(self.director)
        self.assertEqual(self.named("clear_hazard"), [[2002791]])

    def test_the_comets_bots_take_them_to_the_wall_between_the_towers(self):
        # Bob, 2026-12-05: "dodge the tracking AoEs". Each of the two is sent to one end of a run by the wall between
        # two towers, off to the other as the first comet is placed, and back to its tower after the last lands;
        # neither end, nor the run between, within a comet (6) and a body of a tower's outer half.
        self.king(120.0)
        sent = {}
        spots = None
        for tick in range(230):
            self.calls.clear()
            self.king_update()
            for args in self.named("member_position"):
                sent.setdefault(args[0], []).append(list(args[1:]))
            for args in self.named("party_positions"):
                if args and args[0] is not None and len(args) > 1 and abs(args[1] - 16.3) < 0.01:
                    spots = args
        self.assertEqual(sorted(sent), [1, 2])
        towers = [(0.0, -12.5), (0.0, 12.5), (12.5, 0.0), (-12.5, 0.0)]
        for member, rows in sent.items():
            self.assertEqual(len(rows), 3)
            self.assertEqual(rows[-1], [])  # called off: its tower's spot again
            (x1, z1, _), (x2, z2, _) = rows[0], rows[1]
            for step in range(11):
                x, z = x1 + (x2 - x1) * step / 10, z1 + (z2 - z1) * step / 10
                self.assertLess(math.hypot(x, z), 20.0)
                for tx, tz in towers:
                    self.assertGreater(math.hypot(x - tx, z - tz), 6.0 + 0.5 + 0.5)
            # The run is long enough that each comet lands behind it.
            self.assertGreater(math.hypot(x2 - x1, z2 - z1), 15.0)
        # Their own spots at this call: the towers' outer halves, out of the first ring (10 yalms round the middle),
        # for every bot, the Duty Finder's too (Bob's capture of 2026-12-05: none went.)
        self.assertIsNotNone(spots)
        self.assertEqual(spots[2], True)
        roles = ("tank", "healer", "melee", "ranged")
        self.assertEqual(sorted(tuple(spots[0][role][i] for i in (1, 2)) for role in roles), sorted(towers))

    def test_the_comets_are_marked_and_come_a_second_apart(self):
        # Bob's mark of 2026-12-05: "the AOE tracking marker doesn't seem to be on any bot or player, it should drop
        # 3 AOE's delayed by a second that follow a player/bot dropping where they stood when it was activated".
        self.king(120.0)
        marked = []
        comets = []
        called = None
        for tick in range(230):
            self.calls.clear()
            self.king_update()
            for args in self.named("actor_use_action"):
                if args[1] == 29198:
                    called = tick / 2
                if args[1] == 29199:
                    comets.append(tick / 2)
            for args in self.named("actor_control"):
                if args[1] == 34 and list(args[2].values())[0] == 197:
                    marked.append((tick / 2, args[0]))
        self.assertIsNotNone(called)
        # Both marked as his cast begins.
        self.assertEqual(sorted(who for _, who in marked), [1, 2])
        self.assertTrue(all(at == called for at, _ in marked))
        times = sorted(set(comets))
        self.assertEqual(len(comets), 6)
        self.assertEqual(len(times), 3)
        self.assertAlmostEqual(times[1] - times[0], 1.0, delta=0.5)
        self.assertAlmostEqual(times[2] - times[1], 1.0, delta=0.5)

    def test_the_king_comes_once_the_seven_have_fallen(self):
        self.begin()
        self.fell(self.WAVES)
        self.assertEqual(self.named("set_bgm"), [[1]])
        self.tick(9.0)
        self.assertEqual(len(self.named("raise_bnpc")), 7)
        self.assertNotIn(9135952, [args[0] for args in self.named("spawn_bnpc")])
        self.tick(10.0)
        self.assertIn(9135952, [args[0] for args in self.named("spawn_bnpc")])
        self.assertEqual(self.named("set_bgm"), [[1], [179]])

    def test_a_wipe_sends_it_back_to_the_first_moogle(self):
        self.begin()
        self.fell(self.WAVES)
        self.tick(40.0)
        self.assertEqual(self.lua.globals().part, "king")
        g = self.lua.globals()
        self.calls.clear()
        g.onPartyWipe(self.director)
        self.assertEqual(g.part, "wait")
        spawned = [args[0] for args in self.named("spawn_bnpc")]
        self.assertEqual(spawned[:7], [9135959, 9135958, 9135957, 9135956, 9135955, 9135954, 9135953])
        self.assertNotIn(9135952, spawned)
        self.assertIn([9135952], self.named("despawn_bnpc"))
        # Nothing of the king's clock comes after it.
        self.tick(30.0)
        self.assertEqual(self.named("actor_use_action"), [])
        self.assertEqual(self.named("battle_talk"), [])
        g.onDutyRecommence(self.director)
        self.tick(3.0)
        self.assertEqual([args[2] for args in self.named("battle_talk")], [33804])
        g.onActorDeath(self.director, 9135959, None)
        self.assertEqual(list(self.named("command")[0][1].values()), [1])

    def test_nobody_says_the_lines_retail_gave_no_speaker(self):
        # Both runs' DirectorPopupMessages: speaker 0 for 33804, 33809, 33806 and the three calls; 14620 for 33805, the
        # king for 33803 and 33807.
        self.begin()
        self.fell(self.WAVES[:3])
        self.lua.globals().onActorCast(self.director, 9135955, 29193, 0, 0, 0, 0)
        self.fell(self.WAVES[3:])
        self.tick(50.0)
        speakers = {args[2]: args[0] for args in self.named("battle_talk")}
        self.assertEqual(speakers, {33804: 0, 33809: 0, 33805: 9135959, 33806: 0, 33803: 9135952, 33807: 9135952,
                                    33800: 0})

    def test_all_nineteen_are_in_the_fight_as_it_begins(self):
        # ToggleWeapon [1, 1] and SetBattle [1] on the six unseen and the twelve helpers (the first one's are the
        # server's.)
        self.begin()
        controls = self.named("bnpc_control")
        self.assertEqual(len([c for c in controls if c[1] == 0]), 18)
        self.assertEqual(len([c for c in controls if c[1] == 4]), 18)

    def king(self, seconds, info=None):
        self.begin()
        self.fell(self.WAVES)
        self.tick(19.0)
        self.calls.clear()
        for _ in range(int(seconds * 2)):
            self.king_update(info)

    def king_update(self, info=None):
        self.update({"player": {"x": 0.0, "y": 0.0, "z": 14.0, "id": 1, "hp": 100},
                     "party1": {"x": 2.0, "y": 0.0, "z": 14.0, "id": 2, "hp": 100},
                     9135952: dict({"x": 0.0, "y": 0.0, "z": 0.0, "id": 77, "hp": 100, "target_id": 1},
                                   **(info or {}))})

    def test_the_spread_comes_four_seconds_after_its_call_under_its_moogle_s_name(self):
        self.begin()
        self.fell(self.WAVES[:1])
        self.calls.clear()
        self.lua.globals().onActorCast(self.director, 9135956, 29191, 0, 0, 0, 0)
        self.tick(3.5)
        self.assertEqual(self.named("actor_use_action"), [])
        self.tick(1.0)
        self.assertEqual([args[1] for args in self.named("actor_use_action")], [29192])
        # Let go, named 721, 14623's (its actor ID: the fourth spawned.)
        controls = [(c[1], list(c[2].values())) for c in self.named("bnpc_control")]
        self.assertEqual(controls[0], (417, [0xE0000000]))
        self.assertEqual(controls[1], (98, [721]))
        self.assertEqual(controls[2][0], 417)
        self.assertNotEqual(controls[2][1], [0xE0000000])

    def test_the_tanks_hit_falls_on_the_second_the_king_hates(self):
        # The other tank in both runs, not the one he was hitting; his target when there's no second.
        self.king(120.0, {"second_id": 2})
        tanks = [args for args in self.named("actor_use_action") if args[1] == 29206]
        self.assertEqual([args[2] for args in tanks], [2])
        self.assertIn([2, 34, {1: 259, 2: 2}], [[c[0], c[1], dict(c[2])] for c in self.named("actor_control")])
        self.assertIn((98, [725]), [(c[1], list(c[2].values())) for c in self.named("bnpc_control")])

    def test_the_tanks_hit_falls_on_his_target_alone_with_him(self):
        self.king(120.0)
        self.assertEqual([args[2] for args in self.named("actor_use_action") if args[1] == 29206], [1])

    def test_the_pool_is_hidden_before_it_goes(self):
        # Both runs: there 0.8 s after 29207 lands, hidden (ActorControl 106 [7]) 14.83 s later, deleted at 18.1 s.
        self.king(0.0)
        at = {}
        for tick in range(140):
            self.king_update()
            for name, _ in self.calls:
                if name in ("spawn_eobj", "hide_eobj", "delete_eobj") and name not in at:
                    at[name] = tick / 2
        self.assertEqual(sorted(at), ["delete_eobj", "hide_eobj", "spawn_eobj"])
        self.assertAlmostEqual(at["hide_eobj"] - at["spawn_eobj"], 14.83, delta=0.6)
        self.assertAlmostEqual(at["delete_eobj"] - at["spawn_eobj"], 18.1, delta=0.6)

    def test_the_coffer_comes_as_the_king_falls(self):
        self.assertEqual([args[0] for args in self.named("treasure_loot")], [228])
        self.king(30.0)
        self.lua.globals().onActorDeath(self.director, 9135952, None)
        self.assertEqual(self.named("spawn_treasure"), [[228]])
        self.assertEqual(len(self.named("release_bnpc")), 12)
        self.assertEqual(len(self.named("complete_duty")), 1)


class WhorleaterHardTest(FrameworkScriptTest):
    """The Whorleater (Hard) (`cfc_72.lua`), what `duty-sim` can't play: the converter's power drawn and won back,
    used by a player or, when none does, by a party bot sent to it, the barrier holding off Tidal Wave; and a wipe."""

    SCRIPT = "cfc_72.lua"
    HEAD, GYRE = 4600253, 4600453

    def tick(self, seconds, health=100, bot_at=(3.0, 10.0), extra=None):
        g = self.lua.globals()
        for _ in range(int(seconds * 2)):
            info = {self.HEAD: {"x": 0.0, "z": -19.6, "id": 1001, "target_id": 1},
                    "player1": {"x": 0.0, "y": 0.0, "z": 10.0, "id": 1, "hp": 5000},
                    "party1": {"x": bot_at[0], "y": 0.0, "z": bot_at[1], "id": 2, "hp": 5000}}
            for gyre in (g.gyres or {}).values() if g.gyres else []:
                if gyre not in self.dead:
                    info["actor%d" % gyre] = {"x": 8.0, "z": 13.0, "id": gyre, "hp": 8129}
            info.update(extra or {})
            self.update(info, {self.HEAD: health})

    def setUp(self):
        super().setUp()
        self.dead = set()

    def to_the_gyres(self):
        self.tick(1.0)  # the pull: the head has someone
        self.assertEqual([args[2] for args in self.named("battle_talk")], [5200])
        self.tick(12.0, health=89)  # the first dive, and up again
        self.tick(30.0, health=70)
        self.tick(1.0, health=59)
        self.assertEqual([args[2] for args in self.named("battle_talk")], [5200, 5201])

    def power(self):
        return [args[1] for args in self.named("set_data") if args[0] == 0][-1]

    def gyres_fall(self, then=3.5):
        """All four fall; the converter can be used 3.08 s after the last (`then` waits for it.)"""
        g = self.lua.globals()
        for gyre in list(g.gyres.values()):
            self.dead.add(gyre)
            g.onActorDeath(self.director, self.GYRE, None)
        self.tick(then, health=58)

    def test_the_gyre_spumes_draw_on_the_converter(self):
        self.to_the_gyres()
        self.tick(20.0, health=58)
        # Drawn on (7 a time), the gauge shown with the first draw, power winning 3 back every 3 s.
        draws = [args for args in self.named("actor_use_action") if args[1] == 1870]
        self.assertGreaterEqual(len(draws), 8)
        gauge = [args[2] for args in self.named("eobj_control") if args[0] == 2003496]
        self.assertEqual(list(gauge[0].values()), [4, 2])
        self.assertLess(self.power(), 100)

    def test_a_bot_uses_the_converter_when_no_player_does(self):
        self.to_the_gyres()
        self.tick(6.0, health=58)
        self.calls.clear()
        self.gyres_fall(then=0)
        # Each one's Splash (1871) is its own as it falls (its timeline's `dying_action`, the server's): none from
        # the script's helpers; the converter not yet.
        self.assertEqual([args[1] for args in self.named("actor_use_action")].count(1871), 0)
        self.assertEqual(self.named("log_message"), [])
        self.tick(3.5, health=58)
        ready = [args for args in self.named("eobj_control") if args[0] == 2003498]
        self.assertEqual([list(args[2].values()) for args in ready], [[1]])
        self.assertEqual([args[0] for args in self.named("log_message")], [2247])
        # The bot (no player, nobody's target) sent to it at once.
        self.assertEqual(self.named("member_position")[0][:3], [2, 0.0, 16.6])
        for _ in range(32):
            if self.named("event_action"):
                break
            self.tick(0.5, health=50)
        used = self.named("event_action")
        self.assertEqual([args[:3] for args in used], [[15, 2, 2003498]])
        # As the ultimate begins (the tail's 2704) and not before.
        self.assertIn([4600281, 2704], self.named("play_action_timeline"))
        self.tick(2.0, health=50)  # its bar
        g = self.lua.globals()
        g.onEventActionCast(self.director, 2, 2003498)
        barrier = [list(args[2].values()) for args in self.named("eobj_control") if args[0] == 2003497]
        self.assertEqual(barrier, [[4, 8]])
        self.assertEqual(self.power(), 0)
        # With 30 or more power when it was used, Tidal Wave is a tenth of itself while the barrier is up.
        self.assertEqual(self.named("scale_action")[0], [1872, 0.1])
        self.tick(10.0, health=50)
        self.assertIn([1872], [args[1:2] for args in self.named("actor_use_action")])
        self.assertIn(5202, [args[2] for args in self.named("battle_talk")])

    def test_a_player_at_the_converter_lets_the_bot_go(self):
        self.to_the_gyres()
        self.tick(6.0, health=58)
        self.gyres_fall()
        g = self.lua.globals()
        self.assertTrue(g.isGimmickFunctional(2003498))
        self.calls.clear()
        g.onGimmickAccessor(self.director, 1, 2003498, None)
        self.assertEqual([args[:3] for args in self.named("event_action")], [[15, 1, 2003498]])
        self.assertEqual(self.named("member_position"), [[2]])
        # Nobody else while it's in use.
        self.assertFalse(g.isGimmickFunctional(2003498))
        g.onEventActionCast(self.director, 1, 2003498)
        self.assertFalse(g.isGimmickFunctional(2003498))
        self.tick(12.0, health=50)
        self.assertEqual(self.named("event_action"), [[15, 1, 2003498]])

    def test_a_hydro_shot_leaves_a_puddle_that_gives_dropsy(self):
        self.to_the_gyres()
        g = self.lua.globals()
        self.calls.clear()
        g.onActorCast(self.director, 4600387, 1864, 1050, 3.0, 0.0, 10.0)
        self.assertEqual(self.named("hazard")[0][:6], [30000, 3.0, 0.03, 10.0, 5.0, 4.2 + 32.9])
        self.tick(4.5, health=58)
        puddle = [args for args in self.named("spawn_eobj")]
        self.assertEqual([(args[0], args[2], args[3], args[4]) for args in puddle], [(2003504, 0x00500003, 0, 5)])
        # Stepping in: Dropsy (272) on whoever does, again every 3 s they stay.
        self.calls.clear()
        self.tick(4.0, health=58, extra={"player1": {"x": 3.0, "y": 0.0, "z": 10.0, "id": 1, "hp": 5000}})
        dropsy = [args for args in self.named("gain_effect") if args[1] == 272]
        # (The player and the bot both in it: each at once and 3 s on.)
        self.assertEqual(sorted(args[0] for args in dropsy), [1, 1, 2, 2])
        # A second puddle counts up.
        g.onActorCast(self.director, 4600387, 1864, 1050, -3.0, 0.0, 10.0)
        self.tick(4.5, health=58)
        self.assertEqual([args[2] for args in self.named("spawn_eobj")], [0x00510003])

    def test_waterspout_comes_down_on_the_healers(self):
        g = self.lua.globals()
        self.tick(1.0)
        info = {self.HEAD: {"x": 0.0, "z": -19.6, "id": 1001, "target_id": 1},
                "player1": {"x": 0.0, "y": 0.0, "z": 10.0, "id": 1, "hp": 5000, "class_job": 19},
                "party1": {"x": 3.0, "y": 0.0, "z": 10.0, "id": 2, "hp": 5000, "class_job": 24},
                "party2": {"x": -3.0, "y": 0.0, "z": 10.0, "id": 3, "hp": 5000, "class_job": 25},
                "party3": {"x": 6.0, "y": 0.0, "z": 10.0, "id": 4, "hp": 5000, "class_job": 28}}
        self.update(info, {self.HEAD: 95})
        self.calls.clear()
        g.special(self.director, 1858)
        # The two helpers put on the healers now (the last two spawned, facing 0), their 1859 with his 1858 0.09 s on.
        puts = [args for args in self.named("warp_bnpc")]
        self.assertEqual(sorted((args[1], args[3]) for args in puts), [(3.0, 10.0), (6.0, 10.0)])
        self.assertEqual(self.named("actor_use_action"), [])
        for _ in range(2):  # (the test's clock is its updates: two, asked for between them)
            self.update(info, {self.HEAD: 95})
        targets = [args[2] for args in self.named("actor_use_action") if args[1] == 1859]
        self.assertEqual(sorted(targets), [2, 4])
        self.assertIn(1858, [args[1] for args in self.named("actor_use_action")])
        # Nobody named with them (retail's helpers sent no 417 or name control.)
        self.assertEqual(self.named("bnpc_control"), [])

    def test_his_auto_attacks_fall_round_his_specials(self):
        # Retail's (seven pulls): the last swing 3.1 s before each special, those before it 5.08 apart, none within
        # 3.2 s after one; no room (1876 to 1855, 4.1 s): none, the special in its place.
        g = self.lua.globals()
        self.tick(1.0)
        for gap, first in ((7.2, 4.1), (13.4, 5.22), (8.2, 5.1), (12.0, 3.82), (4.1, 7.3)):
            self.calls.clear()
            g.autosBefore(self.director, gap)
            [(who, seconds)] = [tuple(args[:2]) for args in self.named("auto_attack_in")]
            self.assertEqual(who, g.head)
            self.assertAlmostEqual(seconds, first, places=2)

    def test_the_converter_used_too_soon_brings_his_dive_across_the_barge(self):
        self.to_the_gyres()
        self.tick(6.0, health=58)
        g = self.lua.globals()
        g.committed = True  # (he's held off till the barrier is down, as in pull 2.1c: ready while he was under)
        self.gyres_fall()
        g.onGimmickAccessor(self.director, 1, 2003498, None)
        g.onEventActionCast(self.director, 1, 2003498)
        self.tick(16.0, health=50)
        self.assertFalse(g.barrier)
        g.committed = False
        self.calls.clear()
        g.ultimateWhenItMay(self.director)
        self.tick(20.0, health=50)
        self.assertIn([0x40000007], [args[:1] for args in self.named("command")])
        self.assertIn([4600405], [args[:1] for args in self.named("spawn_bnpc")])
        uses = [args[1] for args in self.named("actor_use_action")]
        self.assertLess(uses.index(1869), uses.index(1861))
        self.assertLess(uses.index(1861), uses.index(1872))
        # Nothing holds Tidal Wave off.
        self.assertEqual(self.named("scale_action"), [])

    def test_the_converter_used_just_before_holds_with_no_dive(self):
        self.to_the_gyres()
        self.tick(6.0, health=58)
        self.gyres_fall()
        g = self.lua.globals()
        g.onGimmickAccessor(self.director, 1, 2003498, None)
        g.onEventActionCast(self.director, 1, 2003498)
        self.tick(20.0, health=50)
        self.assertNotIn([0x40000007], [args[:1] for args in self.named("command")])
        self.assertIn(1872, [args[1] for args in self.named("actor_use_action")])
        self.assertEqual(self.named("scale_action")[0], [1872, 0.1])

    def test_a_wipe_brings_him_back_whole(self):
        self.to_the_gyres()
        g = self.lua.globals()
        self.calls.clear()
        g.onPartyWipe(self.director)
        self.assertIn([4600253], self.named("despawn_bnpc"))
        self.tick(1.0, health=100)
        self.assertIn([4600253], [args[:1] for args in self.named("spawn_bnpc")])
        self.assertEqual([args[0] for args in self.named("set_data")], [0])
        self.assertEqual(self.power(), 100)
        # The next pull: 5200 again.
        self.tick(1.0)
        self.assertEqual([args[2] for args in self.named("battle_talk")], [5200])


class BossWallsOpenAtTheStartTest(unittest.TestCase):
    """Every duty on the dungeon framework opens its bosses' walls as it begins: retail spawned them open (event state
    7) and closed each 15 s into its fight. The Praetorium's stood closed from the start in Kawari, the first boss's
    room sealed before anyone came (Bob's marks of 2026-11-24: "the dungeon is literally impossible to play")."""

    def test_no_boss_wall_starts_closed(self):
        try:
            from lupa import LuaRuntime
        except ImportError:
            self.skipTest("lupa isn't installed")
        from questkit import repo
        checked = []
        for script in sorted((repo.SCRIPTS / "content").glob("*.lua")):
            text = script.read_text()
            if "D:boss(" not in text or "function onSetup" not in text:
                continue
            lua = LuaRuntime(unpack_returned_tuples=True)
            lua.execute((repo.SCRIPTS / "content" / "lib" / "Dungeon.lua").read_text())
            lua.execute(text)
            states = {}

            def log(name, *args):
                if name in ("hide_eobj", "show_eobj") and args:
                    states[args[0]] = name
            lua.globals().LOG = log
            director = lua.eval("""setmetatable({ next_id = 1000 }, { __index = function(self, name)
                return function(d, ...)
                    LOG(name, ...)
                    if name == "spawn_bnpc" or name == "spawn_bnpc_part" or name == "spawn_tethered_bnpc" then
                        d.next_id = d.next_id + 1
                        return d.next_id
                    end
                end
            end })""")
            lua.globals().onSetup(director)
            for boss in lua.globals().D.bosses.values():
                if boss.wall and not boss.wall_shut_at_start:
                    checked.append(script.name)
                    self.assertEqual(states.get(boss.wall), "hide_eobj",
                                     f"{script.name}: boss {boss.id}'s wall {boss.wall} isn't opened at the start")
        self.assertIn("w1d5_re.lua", checked)

    def test_the_praetoriums_way_west_starts_open(self):
        """Bob's mark of 2026-11-26 ("the barrier to the next area did not lift"): retail spawned 2000826 (layout
        9247278) and the 2000789 by the terminal (9058476) open and never touched them (capture 35e30205)."""
        try:
            from lupa import LuaRuntime
        except ImportError:
            self.skipTest("lupa isn't installed")
        from questkit import repo
        lua = LuaRuntime(unpack_returned_tuples=True)
        lua.execute((repo.SCRIPTS / "content" / "lib" / "Dungeon.lua").read_text())
        lua.execute((repo.SCRIPTS / "content" / "w1d5_re.lua").read_text())
        calls = []
        lua.globals().LOG = lambda name, *args: calls.append((name, args[0] if args else None))
        director = lua.eval("""setmetatable({}, { __index = function(self, name)
            return function(d, ...) LOG(name, ...) end
        end })""")
        lua.globals().onSetup(director)
        for layout in (9247278, 9058476):
            self.assertIn(("hide_eobj", layout), calls)
            self.assertNotIn(("show_eobj", layout), calls)
        script = (repo.SCRIPTS / "content" / "w1d5_re.lua").read_text()
        self.assertNotIn("show_eobj(9247278", script)


class PraetoriumLastBossTest(FrameworkScriptTest):
    """The Praetorium's last boss's swords and four come out as retail's did (capture 35e30205): an ActorSetPos to one
    spot (the room's middle; the boss's own spot), 28485 there, and half a second on a jump each to its place; the four
    stay rooted at the corners with no auto-attacks, and the boss leaps to the middle. Bob's marks of 2026-11-26:
    "Phantom Gaius is not acting as they should", "he doesn't spawn the same either"."""

    SCRIPT = "w1d5_re.lua"

    def tick(self, n, boss_at=(-566.16, 212.97)):
        for _ in range(n):
            self.update({"player": {"x": -560, "y": -268, "z": 220, "id": 1},
                         9055066: {"x": boss_at[0], "y": -268, "z": boss_at[1], "hp": 50000, "max_hp": 93255}})

    def test_swords_and_the_four_come_out_as_retails(self):
        g = self.lua.globals()
        g.D.fight = 3
        g.bringLastBoss(self.director)
        phantoms = list(g.phantoms.values())
        swords = list(g.swords.values())
        self.assertEqual((len(phantoms), len(swords)), (4, 5))
        self.tick(1)

        del self.calls[:]
        g.swordsCome(self.director, 4.9)
        warps = [args for args in self.named("warp_bnpc") if args[0] in swords]
        self.assertEqual(len(warps), 5)
        self.assertTrue(all(abs(a[1] + 562) < 0.01 and abs(a[3] - 220) < 0.01 for a in warps), warps)
        self.assertEqual(sorted(a[0] for a in self.named("actor_use_action") if a[1] == 28485), sorted(swords))
        self.assertFalse(self.named("jump_bnpc"))
        # (Called outside an update, as a test does, `D:after` waits one more.)
        self.tick(1)
        self.assertFalse(self.named("jump_bnpc"))
        self.tick(1)
        jumps = [args for args in self.named("jump_bnpc") if args[0] in swords]
        self.assertEqual(len(jumps), 5)
        self.assertTrue(all(abs(a[1] + 576.6) < 0.01 for a in jumps), jumps)

        del self.calls[:]
        g.secondPart(self.director)
        self.tick(11)
        warps = [args for args in self.named("warp_bnpc") if args[0] in phantoms]
        self.assertEqual(len(warps), 4)
        self.assertTrue(all(abs(a[1] + 566.16) < 0.01 and abs(a[3] - 212.97) < 0.01 for a in warps), warps)
        self.assertEqual(sorted(a[0] for a in self.named("actor_use_action") if a[1] == 28485), sorted(phantoms))
        self.assertEqual(sorted(a[0] for a in self.named("root_bnpc")), sorted(phantoms))
        self.assertEqual(sorted(a[0] for a in self.named("hold_attacks") if a[1]), sorted(phantoms))
        self.assertFalse([a for a in self.named("jump_bnpc") if a[0] in phantoms])
        self.tick(1)
        corners = sorted((a[1], a[3]) for a in self.named("jump_bnpc") if a[0] in phantoms)
        self.assertEqual(corners, sorted((x, z) for x, z in ((-554.5, 210.0), (-554.5, 230.0), (-569.5, 210.0), (-569.5, 230.0))))
        self.tick(1)
        boss = [a for a in self.named("jump_bnpc") if a[0] == 9055066]
        self.assertEqual(len(boss), 1)
        self.assertAlmostEqual(boss[0][1], -562.0)
        self.assertAlmostEqual(boss[0][3], 220.0)


class PraetoriumSecondPartEndsTest(FrameworkScriptTest):
    """Bob's mark of 2026-11-26: "the battle is stalled after the death of the phantom gaius's also the party should be
    wiped on the next attack delt after the death of the phantoms if the blade energy is at 100". The four on the
    party's hater list as they come; the part ends after the last of them goes however late (every 10 s after the
    runs' 67.9, 77.9, 87.9), with 28499, or 28500 (the wipe) if the gauge got full; the gauge stops as they're down."""

    SCRIPT = "w1d5_re.lua"

    def run_part(self, floored_at):
        g = self.lua.globals()
        g.D.fight = 3
        g.bringLastBoss(self.director)
        phantoms = list(g.phantoms.values())
        player = {"x": -560, "y": -268, "z": 220, "id": 1}
        boss = {"x": -566, "y": -268, "z": 213, "hp": 9000, "max_hp": 93255}
        self.update({"player": player, 9055066: boss})
        del self.calls[:]
        g.secondPart(self.director)
        gauges = []
        for tick in range(1, int(200 * 2)):
            info = {"player": player, 9055066: boss}
            if tick / 2 >= floored_at:
                for phantom in phantoms:
                    info["actor%d" % phantom] = {"x": -554, "y": -268, "z": 210, "hp": 1, "max_hp": 7715}
            before = len(self.named("command"))
            self.update(info)
            gauges += [args[1] for args in self.named("command")[before:] if args[0] == 0x8000000C]
        return phantoms, gauges

    def test_the_four_are_on_the_party_and_it_ends_after_them(self):
        phantoms, gauges = self.run_part(50.0)
        self.assertEqual(sorted(a[0] for a in self.named("set_hate")), sorted(phantoms))
        self.assertIn(32908, [a[2] for a in self.named("battle_talk")])
        # Let go of its hold after the part (Bob's mark of 2026-11-27: "Gaius did nothing after his final attack").
        self.assertIn([9055066, False], [list(a) for a in self.named("hold_bnpc")])
        used = [a[1] for a in self.named("actor_use_action") if a[0] == 9055066]
        self.assertIn(28499, used)
        self.assertNotIn(28500, used)
        # The gauge stopped as they went down (before its full), and went away after.
        values = [list(v.values())[1] for v in gauges]
        self.assertLess(max(v for v in values if v != 0xFFFFFFFF), 10000)

    def test_late_with_the_gauge_full_its_attack_wipes(self):
        _, gauges = self.run_part(130.0)
        self.assertIn(32908, [a[2] for a in self.named("battle_talk")])
        used = [a[1] for a in self.named("actor_use_action") if a[0] == 9055066]
        self.assertIn(28500, used)
        self.assertNotIn(28499, used)


class PraetoriumFourInTurnTest(FrameworkScriptTest):
    """The party goes for the four one at a time, round the room (`focusNextPhantom`): Bob's bots split over them and
    took 66 to 101 s where retail's party took 53 (Bob's run of 2026-11-27)."""

    SCRIPT = "w1d5_re.lua"

    def test_one_at_a_time_round_the_room(self):
        g = self.lua.globals()
        g.D.fight = 3
        g.bringLastBoss(self.director)
        phantoms = [g.phantoms[i] for i in range(1, 5)]
        player = {"x": -560, "y": -268, "z": 220, "id": 1}
        boss = {"x": -566, "y": -268, "z": 213, "hp": 9000, "max_hp": 93255}
        self.update({"player": player, 9055066: boss})
        del self.calls[:]
        g.secondPart(self.director)
        down = []
        for tick in range(1, 160):
            info = {"player": player, 9055066: boss}
            # One more down every 10 s once they're out.
            for n, index in enumerate((1, 3, 4, 2)):
                if tick >= 20 + 20 * n:
                    down.append(index) if index not in down else None
            for index in down:
                info["actor%d" % phantoms[index - 1]] = {"x": 0, "y": 0, "z": 0, "hp": 1, "max_hp": 7715}
            self.update(info)
        focused = [a[0] for a in self.named("focus_bnpc")]
        self.assertEqual(focused, [phantoms[0], phantoms[2], phantoms[3], phantoms[1]])


class PraetoriumShortcutTest(FrameworkScriptTest):
    """The first boss's door (2000789, layout 9058468) is named by its layout ID: the shortcut by the magitek terminal
    (9058476) has the same EObj ID, and the server took either for it, so the shortcut showed after the first boss's
    pull. Retail spawned the shortcut open and never touched it (capture 35e30205; Bob's marks of 2026-11-26)."""

    SCRIPT = "w1d5_re.lua"

    def test_the_terminals_shortcut_is_never_shown(self):
        g = self.lua.globals()
        self.assertIn(["hide_eobj", [9058476]], [[n, a] for n, a in self.calls])
        script = (__import__("questkit").repo.SCRIPTS / "content" / self.SCRIPT).read_text()
        self.assertNotIn("_eobj(2000789", script)
        self.assertEqual(g.BOSS1_BEHIND, 9058468)
        for name in ("show_eobj", "hide_eobj"):
            self.assertNotIn([2000789], self.named(name))


class CopperbellBossesTest(FrameworkScriptTest):
    """The Copperbell Mines' script on the dungeon framework: each boss brought with its helpers, its round on its
    cast, its helpers let go (or not) as it falls; a rock's blast still comes down after a wipe. `duty-sim` doesn't
    play these: it brings the bosses itself, without helpers."""

    SCRIPT = "w1d1_re.lua"

    def test_each_boss_its_helpers_and_round(self):
        g = self.lua.globals()
        for index, (layout, action, count, released) in enumerate(
                [(9053767, 28543, 3, True), (9040077, 28463, 6, False), (9060676, 28760, 5, True)], start=1):
            del self.calls[:]
            g.spawnBoss(self.director, index)
            self.assertEqual(len(self.named("hold_bnpc")), count)
            self.update({"player": {"x": 0, "y": 0, "z": 0, "id": 1}, layout: {"x": 0, "y": 0, "z": 0, "target": 1}})
            self.assertEqual(g.D.fight, index)
            g.onActorCast(self.director, layout, action, 77, 0, 0, 0)
            self.assertGreaterEqual(len(self.named("warp_bnpc")), count if index != 1 else 3)
            if index == 1:
                # Kottos himself leaps (the caster's actor), three times.
                self.assertEqual([args[0] for args in self.named("jump_bnpc")], [77, 77, 77])
            g.onActorDeath(self.director, layout, self.lua.table_from({"x": 0, "y": 0, "z": 0}))
            self.assertEqual(len(self.named("release_bnpc")), count if released else 0)
            self.assertEqual(len(self.named("despawn_bnpc")), count)

    def test_a_blast_comes_down_through_a_wipe(self):
        g = self.lua.globals()
        g.blast(self.director, 1, g.EOBJ_DETONATOR1)
        g.onPartyWipe(self.director)
        for _ in range(21):
            self.update({"player": {"x": 0, "y": 0, "z": 0, "id": 1}})
        self.assertIn(2790163, [args[0] for args in self.named("show_eobj")])


class CastrumVanguardTest(FrameworkScriptTest):
    """Castrum Meridianum's Magitek Vanguard F-1 on the dungeon framework: each attack holds its timeline until its
    helpers' attacks have landed, so the next can't come with them still down (Bob, 2026-11-22: "I legit saw him cast
    targetted support inside a thermobaric strike"; Kawari's marks were down 0.5 and 1.0 s into its Hypercharge)."""

    SCRIPT = "w1d4_re.lua"
    LAYOUT = 9060849

    def pulled(self):
        g = self.lua.globals()
        g.D.fight = 2
        # Its helpers, as `bringHelpers` gives them.
        g.D.helpers = self.lua.table_from(list(range(5001, 5008)))
        g.D.helpers_of[2] = g.D.helpers

    def held_for(self, action):
        g = self.lua.globals()
        del self.calls[:]
        g.onActorCast(self.director, self.LAYOUT, action, 77, -13.0, 70.1, 31.0)
        holds = [args for name, args in self.calls if name == "hold_timeline"]
        self.assertEqual([args[0] for args in holds], [self.LAYOUT])
        return holds[0][1]

    def test_each_attack_waits_for_its_helpers(self):
        self.pulled()
        # Thermobaric Strike: its 28779 at 4.9 s, a 6.7 s cast, then retail's 0.6 s.
        self.assertGreaterEqual(self.held_for(28778), 4.9 + 6.7)
        # Targeted Support: its marks (2.7 s casts) come as they're due and land before the hold ends.
        g = self.lua.globals()
        held = self.held_for(28783)
        self.assertGreaterEqual(held, g.BOSS2_MARKS_AFTER + 2.7)
        # Hypercharge: its ring and circle, 4.7 s.
        self.assertGreaterEqual(self.held_for(28780), 4.7)


class PraetoriumTest(FrameworkScriptTest):
    """The Praetorium against its five retail runs (Bob's marks of 2026-11-24, "cid is not moving to the terminal like
    he did in retail", and his ask for everything else): Cid's runs and ActorControls, the members' and bosses' lines,
    the second boss's leaps, the launchers' stretches."""

    SCRIPT = "w1d5_re.lua"
    CID = 9168666

    def at(self, x, y, z):
        self.update({"player1": {"x": x, "y": y, "z": z, "id": 11}})

    def test_the_armours_model_is_spawned(self):
        # Retail's SpawnNpcs (Bob's capture 50e72631): the armour's model is ENpc 1042680 (layout 9083081), the
        # others of the LVD_REMAKE_GIMMICK layers 1043117 and 1043118; Kawari never sent them (Bob's marks of
        # 2026-11-25, "megitek armor still not visible").
        root = Path(__file__).resolve().parents[3]
        dropin = json.loads((root / "resources" / "dropins" / "territory_1044.json").read_text())
        npcs = {
            o["layout_id"]: (o["data"]["base_id"], o["data"]["nonpop"])
            for layer in dropin["layers"]
            for o in layer["objects"]
            if o["data"]["type"] == "event_npc"
        }
        self.assertEqual(
            npcs, {9283423: (1043117, False), 9083081: (1042680, False), 9283424: (1043118, True)}
        )

    def test_the_arm_units_come_into_view(self):
        """Bob's mark of 2026-11-26: "the Proto Ultima Arm Unit's are still invisible". Retail spawned each hidden and
        brought it into view 0.58-0.85 s on with ActionTimeline 142 (ActorControl 36 `[1, 142]`, capture 35e30205)."""
        g = self.lua.globals()
        del self.calls[:]
        g.spawnWalker(self.director, g.WALKERS[1])
        self.assertEqual(self.named("appear_bnpc"), [[9082092, 142]])
        del self.calls[:]
        g.onActorDeath(self.director, g.WALKERS[3], self.lua.table_from({"x": 0, "y": 0, "z": 0}))
        for _ in range(2):
            self.at(-36.0, -103.4, 0.0)
        self.assertIn([9082095], self.named("spawn_bnpc"))
        self.assertIn([9082095, 142], self.named("appear_bnpc"))

    def test_the_armour_below_comes_in_cutscene_392(self):
        """Bob's mark of 2026-11-26: "the magitek armor on the ground is visible before the cutscene". Retail spawned
        ENpc 1043118 (layout 9283424) 2.3 s into cutscene 392, as the cermet blast door fell (capture 35e30205)."""
        g = self.lua.globals()
        del self.calls[:]
        g.onActorDeath(self.director, g.WALKER_LAST, self.lua.table_from({"x": 0, "y": 0, "z": 0}))
        self.assertIn([392, {1: 1, 2: 0, 3: 0, 4: 0}],
                      [[a[0], dict(a[1].items())] for a in self.named("play_cutscene")])
        for _ in range(4):
            self.at(-60.0, -104.0, 0.0)
        self.assertNotIn([9283424], self.named("spawn_bnpc"))
        for _ in range(2):
            self.at(-60.0, -104.0, 0.0)
        self.assertIn([9283424], self.named("spawn_bnpc"))

    def test_cid_runs_to_the_terminal_after_talk_32920(self):
        self.at(165.0, 186.1, -5.0)
        self.assertEqual(self.named("party_npc_yell")[0][:2], ["healer", 14395])
        self.assertEqual(self.named("party_npc_yell")[0][3:5], ["melee", 14394])
        self.assertEqual(self.named("battle_talk"), [])
        # Two updates a second: talk 32920 at 1.5 s, Cid off at 1.7 s.
        for _ in range(4):
            self.at(165.0, 186.1, -5.0)
        self.assertEqual([args[2] for args in self.named("battle_talk")], [32920])
        self.assertIn([self.CID], self.named("hold_bnpc"))
        # One run by his seven points, no stop at any (Bob's mark of 2026-11-24: "he stops on each one").
        paths = [args for args in self.named("sweep_bnpc_path") if args[0] == self.CID]
        self.assertEqual(len(paths), 1)
        points = [(round(p[1], 2), round(p[3], 2)) for p in paths[0][1].values()]
        self.assertEqual(len(points), 7)
        self.assertEqual((points[0], points[-1], paths[0][2]), ((170.37, -10.27), (196.83, -4.84), 6.0))
        # 66.7 yalms at 6 a second: there by 11.2 s from his setting off, turned to the terminal, 63 [48].
        for _ in range(23):
            self.at(165.0, 186.1, -5.0)
        self.assertEqual(len([args for args in self.named("sweep_bnpc_path") if args[0] == self.CID]), 1)
        self.assertEqual([args for args in self.named("sweep_bnpc") if args[0] == self.CID], [])
        self.assertIn([self.CID, 196.83, 186.05, -4.84, -0.526], self.named("move_bnpc"))
        controls = [args for args in self.named("bnpc_control") if args[0] == self.CID]
        self.assertEqual([(args[1], list(args[2].values())) for args in controls], [(63, [48])])

    def test_the_first_boss_s_room_is_open_until_his_pull(self):
        """Bob, 2026-11-25: "when I got back from the cutscene the arena chamber seal was active when it shouldn't have
        been". Retail spawned 2000789 and the wall 2000828 open (event state 7); 2000789 closed at the pull (with log
        2012), the wall 15 s later (2013, the server's) and both opened as he fell (captures 9ba7d981, 50e72631,
        6320ae56). 2000789 by its layout ID, 9058468: the shortcut by the terminal shares the EObj ID."""
        hidden = [args[0] for args in self.named("hide_eobj")]
        for eobj in (9058468, 2000828):
            self.assertIn(eobj, hidden)
        self.assertNotIn([9058468], self.named("show_eobj"))
        g = self.lua.globals()
        boss = [b for b in g.D.bosses.values() if b.id == 1][0]
        del self.calls[:]
        boss.on_pull(self.director)
        self.assertIn([9058468], self.named("show_eobj"))
        self.assertNotIn([2000828], self.named("show_eobj"))
        del self.calls[:]
        boss.on_wipe(self.director)
        self.assertIn([9058468], self.named("hide_eobj"))

    def test_prototype_laser_beta_marks_each_of_the_party(self):
        """Bob's mark of 2026-11-25: Prototype Laser Beta "should have 2 indicators a ground aoe, and an overhead
        symbol". Retail, 5.9 s into 28471: the four helpers moved to the room's middle, each cast 28472 at one of the
        party, and Lockon 96 went over each (ActorControl 34 from them; captures 9ba7d981, 50e72631, 6320ae56)."""
        g = self.lua.globals()
        g.D.fight = 1
        boss = [b for b in g.D.bosses.values() if b.id == 1][0]
        g.D.bringBoss(g.D, self.director, boss)
        g.D.helpers = g.D.helpers_of[1]
        self.at(198.0, 76.0, -12.0)
        del self.calls[:]
        boss.on_cast[28471](self.director)
        for _ in range(13):
            self.at(198.0, 76.0, -12.0)
        uses = [args for args in self.named("actor_use_action") if args[1] == 28472]
        self.assertEqual([args[2] for args in uses], [11])
        self.assertIn([11, 34, {1: 96, 2: 11}], [[a[0], a[1], dict(a[2].items())] for a in self.named("actor_control")])
        warps = [args for args in self.named("warp_bnpc") if args[0] == uses[0][0]]
        self.assertEqual([round(v, 2) for v in warps[-1][1:4]], [192.0, 76.0, 0.18])

    def test_each_boss_has_its_floor(self):
        """Bob's mark of 2026-11-25: with no floor the bots ran out through the first boss's walls from his 28474 (on
        everyone). Each boss's floor holds where retail's party stood (its five runs' extremes) and not where Kawari's
        bots went (`dodge::Arena::holds`: half a yalm in from the edge)."""
        def holds(floor, x, z):
            if floor["round"]:
                return ((x - floor["x"]) ** 2 + (z - floor["z"]) ** 2) ** 0.5 <= floor["half_x"] - 0.5
            return abs(x - floor["x"]) <= floor["half_x"] - 0.5 and abs(z - floor["z"]) <= floor["half_z"] - 0.5
        floors = {}
        for boss in self.lua.globals().D.bosses.values():
            arena = boss.arena
            self.assertIsNotNone(arena, boss.id)
            floors[boss.id] = {"x": arena.x, "z": arena.z, "half_x": arena.half_x,
                               "half_z": arena.half_z or arena.half_x, "round": bool(arena["round"])}
        self.assertEqual(sorted(floors), [1, 2, 3])
        for x, z in [(175.4, -9.8), (209.8, 7.8), (192.0, 0.2)]:
            self.assertTrue(holds(floors[1], x, z), (x, z))
        for x, z in [(182.8, 18.8), (182.8, -18.8)]:
            self.assertFalse(holds(floors[1], x, z), (x, z))
        # The second boss's floor ends at his ring (20 yalms: it electrocutes, Bob's mark of 2026-11-26); retail's
        # party went to its edge (20.1 at most but once), so inside it to 19.5.
        for x, z in [(-183.5, 0.0), (-144.5, 0.0), (-164.0, -19.5), (-164.0, 19.5)]:
            self.assertTrue(holds(floors[2], x, z), (x, z))
        for x, z in [(-184.0, 0.0), (-164.0, 20.0)]:
            self.assertFalse(holds(floors[2], x, z), (x, z))
        for x, z in [(-575.0, 202.0), (-552.0, 238.0)]:
            self.assertTrue(holds(floors[3], x, z), (x, z))
        self.assertFalse(holds(floors[3], -576.0, 220.0))

    def test_the_launchers_cast_only_while_their_stretch_is_fought(self):
        launchers = [args for args in self.named("launcher")]
        self.assertEqual(len(launchers), 10)
        self.assertTrue(all(args[1] is False for args in launchers))
        g = self.lua.globals()
        g.D.done.five_dead = True
        del self.calls[:]
        self.at(230.0, 155.0, -60.0)
        self.assertEqual(sorted(args[0] for args in self.named("launcher") if args[1]),
                         [9082875, 9082876, 9082877, 9082878, 9082880])

    def test_the_second_boss_leaps_out_and_back(self):
        g = self.lua.globals()
        g.D.fight = 2
        g.math.random = lambda *_: 3
        g.D.bossById(g.D, 2).on_pull(self.director)
        # Leaps at 45.1, 65.9, 109.4 and 133.2 s, two updates a second.
        for _ in range(280):
            self.update({"player1": {"x": -164.0, "y": -104.2, "z": 10.0, "id": 11}})
        aims = [(round(args[2], 1), round(args[4], 1)) for args in self.named("aim_action") if args[1] == 28475]
        self.assertEqual(aims[:4], [(-164.0, 20.0), (-164.0, 0.0), (-164.0, 20.0), (-164.0, 0.0)])
        # Out to the edge facing the middle (retail aimed all ten 28478s at it) and kept there till it leaps back
        # (20.8 s, then 23.8); back to the middle keeping its facing.
        # (Lua leaves off trailing nils.)
        jumps = [args + [None] * (7 - len(args)) for args in self.named("jump_bnpc") if args[0] == 9054847]
        jumps = [(round(a[1], 1), round(a[3], 1), round(a[4], 2) if a[4] else None, a[6]) for a in jumps]
        self.assertEqual(jumps[:2], [(-164.0, 20.0, 3.14, None), (-164.0, 0.0, None, True)])
        roots = [round(args[1], 1) for args in self.named("root_bnpc") if args[0] == 9054847]
        self.assertEqual(roots[:2], [20.8, 23.8])
        self.assertEqual([args[1:] for args in self.named("bnpc_control") if args[0] == 9054847 and args[1] == 70][0][0],
                         70)
        self.assertEqual(len([1 for args in self.named("bnpc_control") if args[0] == 9054847 and args[1] == 70]), 1)
        self.assertEqual([args[1] for args in self.named("yell") if args[0] == 9054847], [13640])


class PraetoriumClawAndEnrageTest(FrameworkScriptTest):
    """The second boss's Death Claw and the last boss's enrage (2026-11-24, from the five retail runs and Harmony's visual
    guide): the claw comes at one of the four edges tethered to one of the party, stands 4.9 s, walks after them alone
    at 3.0 yalms a second and uses 28480 on them as it gets there; the last boss's 28500 wipes the party if the gauge
    fills with any of the four standing, and the part ends as before when they're all down."""

    SCRIPT = "w1d5_re.lua"
    BOSS2 = 9054847
    BOSS3 = 9055066

    def test_the_claw_goes_for_its_tethered_member_alone(self):
        g = self.lua.globals()
        g.D.fight = 2
        g.math.random = lambda *_: 2
        party = {"player1": {"x": -164.0, "y": -104.2, "z": 0.0, "id": 11},
                 "party1": {"x": -160.0, "y": -104.2, "z": 5.0, "id": 21}}
        self.update(party)
        g.D.bossById(g.D, 2).on_cast[28479](self.director)
        # 3.6 s on (two updates a second.)
        for _ in range(8):
            self.update(party)
        spawns = self.named("spawn_tethered_bnpc")
        self.assertEqual(len(spawns), 1)
        layout, quarry, tether, x, y, z, facing = spawns[0]
        # Edge 2 (south), facing the middle (north), tethered to the second of the party with Channeling 17.
        self.assertEqual((layout, quarry, tether, x, z, round(facing, 2)), (9054848, 21, 17, -164.0, 20.0, 3.14))
        claw = self.director.next_id
        self.assertIn([claw], self.named("hold_bnpc"))
        # It stands 4.9 s (seen an update after its spawn), then walks after them at 3.0, re-aimed each update.
        here = {"x": -164.0, "y": -104.2, "z": 20.0}
        self.update(party)
        for _ in range(8):
            self.update({**party, f"actor{claw}": here})
        self.assertEqual([args for args in self.named("sweep_bnpc") if args[0] == claw], [])
        for _ in range(2):
            self.update({**party, f"actor{claw}": here})
        sweeps = [args for args in self.named("sweep_bnpc") if args[0] == claw]
        self.assertEqual(len(sweeps), 2)
        self.assertEqual(sweeps[-1][4], 3.0)
        # Short of them by its reach, on the way to them.
        self.assertTrue(abs(((sweeps[-1][1] + 160.0) ** 2 + (sweeps[-1][3] - 5.0) ** 2) ** 0.5 - 3.15) < 0.01)
        # There (3.2 yalms off): 28480 on them, once, and no more sweeps after them.
        self.update({**party, f"actor{claw}": {"x": -160.0, "y": -104.2, "z": 8.2}})
        uses = [args for args in self.named("actor_use_action") if args[0] == claw]
        self.assertEqual(uses, [[claw, 28480, 21]])
        count = len([args for args in self.named("sweep_bnpc") if args[0] == claw])
        for _ in range(10):
            self.update({**party, f"actor{claw}": {"x": -160.0, "y": -104.2, "z": 8.2}})
        self.assertEqual(len([args for args in self.named("actor_use_action") if args[0] == claw]), 1)
        self.assertEqual(len([args for args in self.named("sweep_bnpc") if args[0] == claw]), count)
        # The damage dealers go for it (Bob, 2026-11-26: "dps should turn focus to it".)
        self.assertIn([claw], self.named("focus_bnpc"))
        # Still tethered, it stands again (4.9 s from just after it struck) and goes after them again: there still,
        # a second 28480 (Bob, 2026-11-26: "never repeats until dead").
        for _ in range(2):
            self.update({**party, f"actor{claw}": {"x": -160.0, "y": -104.2, "z": 8.2}})
        self.assertEqual([args for args in self.named("actor_use_action") if args[0] == claw],
                         [[claw, 28480, 21], [claw, 28480, 21]])

    def test_the_ring_electrocutes(self):
        """Bob, 2026-11-26: "the continuous circular AOE around the field should be giving an effect electrocution
        when walked into". Retail: Electrocution 3073 out on the ring (20 yalms from the middle), then 3074 for 15 s,
        270 a tick, as they come back (capture 35e30205)."""
        g = self.lua.globals()
        g.D.fight = 2
        out = {"player1": {"x": -143.6, "y": -104.2, "z": 0.0, "id": 11}}
        inside = {"player1": {"x": -150.0, "y": -104.2, "z": 0.0, "id": 11}}
        self.update(inside)
        self.assertEqual(self.named("gain_effect"), [])
        self.update(out)
        self.assertEqual(self.named("gain_effect"), [[11, 3073, 0, 0]])
        self.update(out)
        self.assertEqual(len(self.named("gain_effect")), 1)
        self.update(inside)
        self.assertEqual(self.named("lose_effect"), [[11, 3073]])
        self.assertEqual(self.named("gain_effect")[-1], [11, 3074, 0, 15, 270])
        # Outside the fight, nothing.
        del self.calls[:]
        g.D.fight = None
        self.update(out)
        self.assertEqual(self.named("gain_effect"), [])

    def second_part(self, floored_at=None):
        """The second part from its talk, the four floored at `floored_at` seconds (never if None)."""
        g = self.lua.globals()
        g.D.fight = 3
        g.part2 = False
        g.part2_over = False
        g.part2_ending = False
        self.lua.execute("phantoms = { 501, 502, 503, 504 } floored = {} gone = {}")
        self.lua.execute("D.clock = 0")
        g.secondPart(self.director)
        player = {"player1": {"x": -562.0, "y": -268.0, "z": 220.0, "id": 11}}
        for tick in range(220):
            if floored_at is not None and tick / 2 >= floored_at:
                self.lua.execute("for _, p in ipairs(phantoms) do floored[p] = true end")
            self.update(player)

    def test_the_gauge_full_with_the_four_standing_waits_for_them(self):
        # Full, it stays so; the part ends (with 28500, the wipe) only once the four are down (Bob, 2026-11-26:
        # `PraetoriumSecondPartEndsTest`). Before, 28500 came at the full and the part never ended.
        self.second_part()
        uses = [args[1] for args in self.named("actor_use_action") if args[0] == self.BOSS3]
        self.assertNotIn(28500, uses)
        self.assertNotIn(28499, uses)
        gauge = [args[1] for args in self.named("command") if args[1][1] == 58]
        self.assertEqual(max(n[2] for n in gauge if n[2] != 0xFFFFFFFF), 10000)

    def test_the_four_down_ends_it_as_before(self):
        self.second_part(floored_at=70.0)
        uses = [args[1] for args in self.named("actor_use_action") if args[0] == self.BOSS3]
        self.assertIn(28499, uses)
        self.assertNotIn(28500, uses)


class JadeStoaTest(FrameworkScriptTest):
    """The Jade Stoa (content/cfc_290.lua) against Bob's Chronofoil capture 84700114 (2026-11-24): the seizing and the
    throw, the orbs, the eight circles and the end."""

    SCRIPT = "cfc_290.lua"
    PARTY = {"player1": {"x": 5.0, "y": 0.0, "z": 5.0, "id": 11}, "party1": {"x": -5.0, "y": 0.0, "z": 3.0, "id": 21}}

    def run_for(self, seconds, info=None):
        for _ in range(int(seconds * 2)):
            self.update(info or self.PARTY)

    def test_a_seized_one_is_thrown_to_the_marked_spot(self):
        g = self.lua.globals()
        self.update(self.PARTY)
        g.D.helpers = g.D.helpers_of[1]
        g.math.random = lambda *a: 1 if a else 0.25
        g.seizing(self.director, "cast", True)
        uses = lambda action: [args for args in self.named("actor_use_action") if args[1] == action]
        self.assertEqual(len(uses(10208)), 1)
        who = uses(10208)[0][2]
        self.assertIn(who, (11, 21))
        self.run_for(13.0)
        self.assertEqual([args[2] for args in uses(10209)], [who])
        # The landing: a helper 14 yalms out with marker 62 over it; he dashes (10210 aimed across the middle) and
        # 0.8 s after he's down the seized is thrown there and the helper's 10806 lands round them.
        marked = [args for args in self.named("actor_control") if args[1] == 34 and args[2][1] == 62]
        self.assertEqual(len(marked), 1)
        tosses = self.named("toss_player")
        self.assertEqual(len(tosses), 1)
        self.assertEqual(tosses[0][0], who)
        self.assertAlmostEqual((tosses[0][1] ** 2 + tosses[0][3] ** 2) ** 0.5, 14.0, places=3)
        aims = [args for args in self.named("aim_action") if args[1] == 10210]
        self.assertAlmostEqual((aims[0][2] ** 2 + aims[0][4] ** 2) ** 0.5, 4.0, places=3)
        self.assertEqual([args[0] for args in uses(10806)], [marked[0][0]])
        self.assertIn([who, 201], self.named("lose_effect"))
        self.assertIn([who, 1477], self.named("lose_effect"))
        # The second of a pair seizes someone else, at once, and dashes back across.
        g.seizing(self.director, "now", False)
        self.assertNotEqual(uses(10070)[0][2], who)
        self.run_for(10.0)
        aims = [args for args in self.named("aim_action") if args[1] == 10210]
        self.assertAlmostEqual(aims[1][2], -aims[0][2], places=3)
        self.assertAlmostEqual(aims[1][4], -aims[0][4], places=3)

    def test_the_orbs_spiral_out_and_go_off_on_whoever_they_reach(self):
        g = self.lua.globals()
        self.update(self.PARTY)
        g.math.random = lambda *a: 1
        g.theOrbs(self.director, 2)
        self.run_for(30.0)
        spawns = [args for args in self.named("spawn_bnpc") if args[0] == 7231123]
        self.assertEqual(len(spawns), 22)
        degrees = [round(math.degrees(args[4])) for args in spawns]
        # Two at a time, back to back; the first three sets the same way, then 18 degrees on each.
        self.assertEqual(degrees[:8], [-91, 91, -91, 91, -91, 91, -73, 109])
        sweeps = [args for args in self.named("sweep_bnpc") if args[4] == 2.0]
        self.assertEqual(len(sweeps), 22)
        self.assertIn([self.lua.eval("byakko"), 1480], self.named("lose_effect"))
        # One within 1.5 yalms of the party goes off and falls 2 s on.
        g.orbs = self.lua.table_from([self.lua.table_from({"id": 900, "gone_at": 999, "blown": False})])
        info = dict(self.PARTY, actor900={"x": 5.0, "y": 0.1, "z": 6.2})
        self.update(info)
        self.assertIn([900, 10824], self.named("actor_use_action"))
        self.run_for(3.0, info)
        self.assertIn([900], self.named("kill_bnpc"))

    def test_the_eight_circles_step_out(self):
        g = self.lua.globals()
        self.update(self.PARTY)
        g.D.helpers = g.D.helpers_of[1]
        g.math.random = lambda *a: 1
        g.theCircles(self.director)
        self.run_for(12.0)
        casts = [args for args in self.named("actor_use_action") if args[1] == 10808]
        steps = [args for args in self.named("actor_use_action") if args[1] == 10809]
        self.assertEqual((len(casts), len(steps)), (8, 24))
        warps = [args for args in self.named("warp_bnpc")]
        far = max((args[1] ** 2 + args[3] ** 2) ** 0.5 for args in warps)
        self.assertAlmostEqual(far, 20.0, places=3)

    def test_his_fall_completes_the_duty_and_plays_its_scene(self):
        g = self.lua.globals()
        g.BYAKKO_BOSS.on_death(self.director)
        self.run_for(4.0)
        self.assertEqual(len(self.named("complete_duty")), 1)
        self.assertEqual(self.named("play_cutscene")[0][0], 1734)


class CastrumLiviaTest(FrameworkScriptTest):
    """Castrum Meridianum's last boss through its volleys (Bob's mark of 2026-11-23: "the same leap issue that cape
    westwind's boss had ... her position in some of the area of effect attacks aren't exactly right"). Retail's, four
    runs: its 28788 after 28791 comes down at the first volley's spot (aimed, as Cape Westwind's leap), it's put at
    each next one's with its 7747 and back in the middle after the last, rooted all the while; the last two volleys
    come in either order as the first two do."""

    SCRIPT = "w1d4_re.lua"
    LAYOUT = 9060634

    def run_volleys(self, rolls):
        g = self.lua.globals()
        g.D.fight = 3
        g.D.helpers = self.lua.table_from(list(range(5001, 5051)))
        g.D.helpers_of[3] = g.D.helpers
        it = iter(rolls)
        g.math.random = lambda *_: next(it)
        del self.calls[:]
        g.onActorCast(self.director, self.LAYOUT, 28791, 77, -98.0, 72.0, -33.0)
        for _ in range(40):
            self.update({"player1": {"x": -98.0, "y": 72, "z": -40.0, "id": 11}})

    def test_it_goes_where_the_volleys_come_from(self):
        # 2 1 4 3, as three runs of four.
        self.run_volleys([1, 1])
        aims = [args for args in self.named("aim_action") if args[1] == 28788]
        self.assertEqual([round(aims[0][2], 2), round(aims[0][4], 2)], [-94.29, -13.66])
        warps = [(round(args[1], 2), round(args[3], 2), args[5]) for args in self.named("warp_bnpc")
                 if args[0] == self.LAYOUT]
        self.assertEqual(warps, [(-78.37, -36.82, True), (-81.42, -21.82, True), (-109.18, -16.42, True),
                                 (-98.0, -33.0, True)])
        roots = [args for args in self.named("root_bnpc") if args[0] == self.LAYOUT]
        self.assertGreaterEqual(roots[0][1], 9.6 + 3 * 2.5)

    def test_the_last_two_either_way(self):
        # 1 2 3 4: the first aimed at the first volley's spot.
        self.run_volleys([2, 2])
        aims = [args for args in self.named("aim_action") if args[1] == 28788]
        self.assertEqual([round(aims[0][2], 2), round(aims[0][4], 2)], [-79.09, -36.7])
        warps = [(round(args[1], 2), round(args[3], 2)) for args in self.named("warp_bnpc") if args[0] == self.LAYOUT]
        self.assertEqual(warps[:3], [(-94.18, -13.37), (-109.18, -16.42), (-81.42, -21.82)])


class CastrumCidTest(FrameworkScriptTest):
    """Castrum Meridianum's Cid leads the way (`D:lead`): with talk 33513 he runs to the corner, waits there until the
    party has gone by, runs on to the generator and hits it every 2.05 s, each only shown, until the cutscene (Bob's
    mark of 2026-11-23: "cid is staionary he should move to a specific location wait for us then begin moving to
    target the field generator"; four retail runs)."""

    SCRIPT = "w1d4_re.lua"

    def at(self, x, z):
        self.update({"player1": {"x": x, "y": 69, "z": z, "id": 11}})

    def test_he_leads_waits_and_fights_for_show(self):
        g = self.lua.globals()
        g.D.done.talk_33512 = True
        self.at(5.0, -80.0)
        # His two legs to the corner are one run, no stop between (Bob's mark of 2026-11-24 in the Praetorium.)
        paths = self.named("sweep_bnpc_path")
        self.assertEqual(len(paths), 1)
        self.assertEqual(paths[0][0], 9089788)
        points = [(round(p[1], 1), round(p[3], 1)) for p in paths[0][1].values()]
        self.assertEqual(points, [(-32.0, -96.0), (-51.8, -90.3)])
        self.assertEqual(paths[0][2], 8.0)
        self.assertEqual(self.named("sweep_bnpc"), [])
        self.assertIn([9089788], self.named("hold_bnpc"))
        # 38.6 then 20.6 yalms at 8 a second: at the corner by 7.4 s, turns north, and there waits for the party.
        for _ in range(30):
            self.at(-45.0, -92.0)
        self.assertEqual(len(self.named("sweep_bnpc")), 0)
        self.assertIn([9089788, -51.8, 68.9, -90.3, -0.287], self.named("move_bnpc"))
        # Someone level with him (Bob's mark of 2026-11-23: "he should move much sooner"): 4 s on he runs on, and at
        # the generator takes it as his target and hits it.
        for _ in range(8):
            self.at(-52.0, -88.0)
        self.assertEqual(len(self.named("sweep_bnpc")), 0)
        self.at(-52.0, -88.0)
        self.assertEqual(round(self.named("sweep_bnpc")[0][3], 2), -23.15)
        # 67.2 yalms: there by 8.4 s, then a hit every 2.05 s.
        for _ in range(40):
            self.at(-58.0, -53.0)
        self.assertEqual(self.named("show_attacks"), [[9089788, 9091115]])
        self.assertEqual(self.named("aim_bnpc"), [[9089788, 9091115]])
        hits = [args[1] for args in self.named("use_action") if args[0] == 9089788]
        self.assertEqual(hits[:3], [29159, 29159, 29160])
        self.assertTrue(all(args[2] == 9091115 for args in self.named("use_action") if args[0] == 9089788))
        # The cutscene: no more.
        g.D.done.cutscene_played = True
        count = len(self.named("use_action"))
        for _ in range(10):
            self.at(-58.0, -53.0)
        self.assertEqual(len(self.named("use_action")), count)


class NavelTitanTest(FrameworkScriptTest):
    """The Navel's script on the dungeon framework: Rock Throw gaols whom it's aimed at (the framework's `cast` passes
    the target on), which `duty-sim` never plays (retail's recordings don't give it the cast); Weight of the Land under
    two of the party other than his target."""

    SCRIPT = "s1fa_re.lua"
    PARTY = {"player1": {"x": 5, "y": 0, "z": 5, "id": 11}, "party1": {"x": -5, "y": 0, "z": 5, "id": 12},
             "party2": {"x": 5, "y": 0, "z": -5, "id": 13}}

    def pulled(self):
        info = dict(self.PARTY)
        info[4039257] = {"x": 0, "y": 0, "z": -16, "target": 1, "target_id": 12}
        self.update(info)
        self.assertEqual(self.lua.globals().D.fight, 1)

    def test_rock_throw_gaols_its_target(self):
        g = self.lua.globals()
        self.pulled()
        g.onActorCast(self.director, 4039257, 645, 77, 0, 0, -16, 13)
        for _ in range(9):
            self.update(dict(self.PARTY))
        self.assertIn((13, 292), [(args[0], args[1]) for args in self.named("gain_effect")])
        gaol = [args for args in self.named("spawn_bnpc") if args[0] == 4249552]
        self.assertEqual([tuple(args[1:4]) for args in gaol], [(5, 0, -5)])

    def test_weight_of_the_land_not_on_his_target(self):
        g = self.lua.globals()
        self.pulled()
        del self.calls[:]
        g.onActorCast(self.director, 4039257, 644, 77, 0, 0, -16, None)
        spots = sorted((args[1], args[3]) for args in self.named("warp_bnpc"))
        self.assertEqual(spots, [(5, -5), (5, 5)])


class HowlingEyeGarudaTest(FrameworkScriptTest):
    """The Howling Eye's script on the dungeon framework: as Garuda falls, what's due on the clock goes (`dropTimed`):
    no Feather Rain or plumes after her."""

    SCRIPT = "r1fa_re.lua"

    def test_nothing_of_hers_after_she_falls(self):
        g = self.lua.globals()
        party = {"player1": {"x": 5, "y": 0, "z": 5, "id": 11}}
        self.update({**party, 4246177: {"x": 0, "y": 0, "z": -18, "target": 1}})
        self.assertEqual(g.D.fight, 1)
        # Her 50 % line: she's due to vanish a second on, and her plumes after it.
        g.half(self.director)
        g.onActorDeath(self.director, 4246177, self.lua.table_from({"x": 0, "y": 0, "z": 0}))
        self.assertIn("complete_duty", [n for n, _ in self.calls])
        del self.calls[:]
        for _ in range(30):
            self.update(dict(party))
        self.assertEqual([n for n, _ in self.calls if n in ("set_targetable", "play_action_timeline", "spawn_bnpc")],
                         [])


    def test_the_monoliths_and_plumes_change_as_retails(self):
        """ActorControl 31, in all four runs and never sent here until 2026-12-31: a monolith's 118 as it cracks, what's
        left of 118, 116 and 112 as they crumble; a plume's `[0, 0, 0, 1]` as it swells, back at 0 as it falls."""
        g = self.lua.globals()
        party = {"player1": {"x": 5, "y": 0, "z": 5, "id": 11}}
        garuda = {4246177: {"x": 0, "y": 0, "z": -18, "target": 1}}
        rock = 4246138
        self.update({**party, **garuda}, {4246177: 100, rock: 64})
        g.bringPlume(self.director, 4246290, self.lua.table_from({"x": 0, "y": -2, "z": -18}))
        g.bringPlume(self.director, 4246290, self.lua.table_from({"x": 0, "y": -2, "z": -18}))
        fell, stays = list(g.plumes.values())
        # Each stands, then runs at any of the monoliths, not the nearest (18 of 84 did), whoever hits it.
        self.assertEqual(self.named("stand_till_hit"), [[fell, 4.9], [stays, 4.9]])
        self.assertTrue({args[1] for args in self.named("fixate_bnpc")} <= set(g.MONOLITHS.values()))
        self.assertEqual(self.named("set_hate"), [])
        g.onActorDeath(self.director, 4246290, self.lua.table_from({"x": 0, "y": 0, "z": 0}), fell)
        for _ in range(45):
            self.update({**party, **garuda}, {4246177: 100, rock: 64})
        states = [(args[0], list(args[2].values())) for args in self.named("bnpc_control") if args[1] == 31]
        self.assertEqual(states, [(rock, [0, 0, 118]), (fell, [0, 0, 0, 0]), (stays, [0, 0, 0, 1])])


class SastashaDogsTest(FrameworkScriptTest):
    """The captains' dog in Sastasha, off after each of them, and the two waiting in the cove for Denn (eight retail
    runs, three of them seen there; never brought until 2026-12-31.)"""

    SCRIPT = "s1d1_re.lua"

    def test_the_dog_runs_after_the_captain_and_they_wait_in_the_cove(self):
        g = self.lua.globals()
        party = {"player1": {"x": -187, "y": 8, "z": 240, "id": 11}}
        g.beginSequence2(self.director)
        self.assertIn([4192074], self.named("spawn_bnpc"))
        g.captainLeaves(self.director, g.BNPC_CAPTAIN1)
        g.beginSequence4(self.director)
        self.assertIn([4192083], self.named("spawn_bnpc"))
        g.captainLeaves(self.director, g.BNPC_CAPTAIN2)
        for _ in range(110):
            self.update(dict(party))
        self.assertEqual([args[0] for args in self.named("retreat_bnpc")],
                         [g.BNPC_CAPTAIN1, g.BNPC_CAPTAIN2, 4192074, 4192083])
        for dog in (4192074, 4192083):
            self.assertIn([dog], self.named("despawn_bnpc"))
        self.assertEqual([args[0] for args in self.named("spawn_bnpc")][-2:], [4334190, 4334189])
        self.assertEqual(self.named("yell"), [[4334189, 138]] * 2)
        self.assertEqual(sorted(args[0] for args in self.named("bnpc_control") if args[1] == 37), [4334189, 4334190])
        g.onGimmickRect(self.director, g.EVENT_RANGE_BOSS)
        self.assertIn([4334189], self.named("despawn_bnpc"))
        self.calls.clear()
        for _ in range(60):
            self.update(dict(party))
        self.assertEqual(self.named("yell"), [])


class BattleFrameworkTest(unittest.TestCase):
    """content/lib/Battle.lua's roles, run in Lua: a tank, two DPS and a support against a boss and two adds."""

    TANK, DPS1, DPS2, SUPPORT, BOSS, ADD1, ADD2 = 101, 102, 103, 104, 201, 202, 203

    def setUp(self):
        try:
            from lupa import LuaRuntime
        except ImportError:
            self.skipTest("lupa isn't installed")
        from questkit import repo
        self.lua = LuaRuntime(unpack_returned_tuples=True)
        self.lua.execute((repo.SCRIPTS / "content" / "lib" / "Battle.lua").read_text())
        self.calls = []

        def log(name, *args):
            self.calls.append((name, [dict(a.items()) if hasattr(a, "items") else a for a in args]))
        self.lua.globals().LOG = log
        # The director lives in Lua and logs through one long-lived Python function (lupa mixes up short-lived
        # Python objects passed back and forth.)
        self.director = self.lua.eval("""setmetatable({}, { __index = function(_, name)
            if name == "now" then
                return function() return 0 end
            end
            return function(_, ...) LOG(name, ...) end
        end })""")
        self.lua.execute("""
            B = Battle.new()
            B:ally(101, { role = "tank" })
            B:ally(102, { role = "dps" })
            B:ally(103, { role = "dps", range = 15 })
            B:ally(104, { role = "support", heals = { { action = 120, targets = "party", below = 50, tank_below = 70, every = 2 } },
                buffs = { { action = 7, every = 30 } } })
            B:enemy(201, { group = "boss", attacks = 104 })
            B:enemy(202, { group = "adds" })
            B:enemy(203, { group = "adds" })
        """)
        self.battle = self.lua.globals().B

    def update(self, health, info, n=1):
        for _ in range(n):
            self.battle.update(self.battle, self.director, self.lua.table_from(health), 100,
                               self.lua.table_from({k: self.lua.table_from(v) for k, v in info.items()}))

    def hates(self, who):
        return [args[1] for name, args in self.calls if name == "set_hate" and args[0] == who]

    def test_passive_enemy(self):
        b, d = self.battle, self.director
        self.lua.execute("B:enemy(204, { group = 'boss', passive = true })")
        b.spawn(b, d, self.lua.table_from([204, self.ADD1]))
        # A passive enemy is sent after no one (it waits to be hit); the others go after the player as usual.
        self.assertEqual(self.hates(204), [])
        self.assertEqual(len(self.hates(self.ADD1)), 1)

    def test_roles(self):
        b, d = self.battle, self.director
        b.spawn(b, d, self.lua.table_from([self.TANK, self.DPS1, self.DPS2, self.SUPPORT]))
        b.spawn(b, d, self.lua.table_from([self.BOSS, self.ADD1, self.ADD2]))
        # The tank charges in at once; the others hold back.
        self.assertEqual(self.hates(self.TANK), [self.BOSS])
        self.assertEqual(self.hates(self.DPS1), [])
        health = {self.TANK: 100, self.DPS1: 100, self.DPS2: 100, self.SUPPORT: 100, self.BOSS: 100, self.ADD1: 100, self.ADD2: 100}
        info = {self.BOSS: {"hp": 5000, "target": self.SUPPORT}, self.ADD1: {"hp": 900}, self.ADD2: {"hp": 1200},
                self.TANK: {"hp": 3000}}
        self.update(health, info, 5)
        # Then the DPS split the toughest between them: the boss, then the add with more health.
        self.assertEqual(self.hates(self.DPS1)[-1], self.BOSS)
        self.assertEqual(self.hates(self.DPS2)[-1], self.ADD2)
        # The support takes the adds and stays near the tank.
        # ... near the tank and the player, and behind the enemy the tank is fighting (out of its cones.)
        self.assertIn(("keep_near", [self.SUPPORT, {1: self.TANK, 2: "player"}, 20]), self.calls)
        self.assertIn(("stand_behind", [self.SUPPORT, self.TANK, 6]), self.calls)
        # The tank pulls the boss off the support it was hitting.
        self.assertIn([self.BOSS, self.TANK], [args[:2] for name, args in self.calls if name == "set_hate"])
        # Buffs go to a DPS first.
        buffs = [args for name, args in self.calls if name == "use_action" and args[1] == 7]
        self.assertIn(buffs[0][2], (self.DPS1, self.DPS2))
        # Heals: the tank at 65% before a DPS at 40% (the tank's threshold is higher: it takes the hits.)
        self.calls.clear()
        health.update({self.TANK: 65, self.DPS1: 40})
        self.update(health, info, 1)
        heals = [args for name, args in self.calls if name == "use_action" and args[1] == 120]
        self.assertEqual(heals[0][2], self.TANK)
        self.calls.clear()
        health.update({self.TANK: 90})
        self.update(health, info, 5)
        heals = [args for name, args in self.calls if name == "use_action" and args[1] == 120]
        self.assertEqual(heals[0][2], self.DPS1)

    def test_allies_meet_whoever_comes_for_them(self):
        """Bob's bundle 20261112-195353 (Notorious Biggs): retail's escort and conjurer ran out to the wave's enemies
        that came for them the moment they appeared, the weakest first (four runs); Kawari's stayed on the boss and
        the wave walked 45-54 yalms to them. And the wave stood 4.9 s where it appeared first."""
        b, d = self.battle, self.director
        self.lua.execute("""
            B:ally(105, { focus = { "mine", "boss", "adds" }, order = "lowest_hp" })
            B:enemy(205, { group = "adds", attacks = 105 })
            B:enemy(206, { group = "adds", attacks = 105 })
            B:enemy(207, { group = "adds", attacks = 101 })
        """)
        b.spawn(b, d, self.lua.table_from([105, self.BOSS]))
        self.assertEqual(self.hates(105), [self.BOSS])
        # Spawned before the fight: nobody stands.
        self.assertFalse([args for name, args in self.calls if name == "root_bnpc"])
        health = {105: 100, self.BOSS: 100}
        self.update(health, {self.BOSS: {"hp": 9000}}, 1)
        # The wave: 105 goes for one of the two after it at once (whom they were sent after), not 207 (after the
        # tank), and settles on the one with less health once their health is known.
        self.calls.clear()
        b.spawn(b, d, self.lua.table_from([205, 206, 207]))
        self.assertIn(self.hates(105)[-1], (205, 206))
        self.update(health, {self.BOSS: {"hp": 9000}, 205: {"hp": 1019, "target": 105},
                             206: {"hp": 561, "target": 105}, 207: {"hp": 561, "target": 101}}, 1)
        self.assertEqual(self.hates(105)[-1], 206, "the next update, not RETARGET_EVERY later")
        # ... each of them standing a moment first.
        stood = {args[0]: args[1] for name, args in self.calls if name == "root_bnpc"}
        self.assertEqual(set(stood), {205, 206, 207})
        self.assertAlmostEqual(stood[205], 4.9)
        # Once they're down it's back to the boss.
        b.died(b, d, 206)
        self.assertEqual(self.hates(105)[-1], 205)
        b.died(b, d, 205)
        self.assertEqual(self.hates(105)[-1], self.BOSS)


# --- Chronofoil captures, built by hand (protobuf as Chronofoil writes it) ---

def _pb_varint(value: int) -> bytes:
    out = bytearray()
    while True:
        byte = value & 0x7F
        value >>= 7
        out.append(byte | (0x80 if value else 0))
        if not value:
            return bytes(out)


def _pb(fields) -> bytes:
    out = b""
    for number, value in fields:
        if isinstance(value, int):
            out += _pb_varint(number << 3) + _pb_varint(value)
        else:
            out += _pb_varint(number << 3 | 2) + _pb_varint(len(value)) + value
    return out


def _delimited(message: bytes) -> bytes:
    return _pb_varint(len(message)) + message


def _frame(time_ms: int, direction: int, packets) -> bytes:
    """A game frame: 40-byte header, then IPC packets (opcode, source actor, data)."""
    import struct

    body = b""
    for opcode, src, data in packets:
        ipc = struct.pack("<HHHHII", 0x14, opcode, 0, 0, time_ms // 1000, 0) + data
        body += struct.pack("<IIIHH", 16 + len(ipc), src, 0, 3, 0) + ipc
    header = bytes(16) + struct.pack("<QIHHBBHI", time_ms, 40 + len(body), 1, len(packets), 1, 0, 0, 0)
    frame = header + body
    return _delimited(_pb([(1, _pb([(1, 1), (2, direction)])), (2, frame)]))


def _zone_init(territory: int, content: int) -> bytes:
    import struct

    return struct.pack("<HHHHIIBBH", 1, territory, 0, content, 0, 0, 0, 0, 2 if content else 0) + bytes(136 - 20)


def _capture_parts(capture_id: str, version: str):
    version_info = _delimited(_pb([(1, 1), (6, version.encode()), (7, b"Chronofoil"), (8, b"1.0.4.17")]))
    capture_info = _delimited(_pb([(1, capture_id.encode()), (2, _pb([(1, 1_760_000_000)])),
                                   (3, _pb([(1, 1_760_000_600)])), (4, 0)]))
    t = 1_760_000_000_000
    data = (_frame(t, 1, [(716, 0, _zone_init(132, 0))])
            + _frame(t + 1000, 1, [(769, 7, bytes(32)), (716, 0, _zone_init(1043, 15))])
            + _frame(t + 2000, 1, [(225, 0x8003_0001 & 0xFFFF, (0x8003_0001).to_bytes(4, "little") + bytes(20))])
            + _frame(t + 3000, 2, [(5, 1, bytes(8))]))
    return version_info, capture_info, data


class ChronofoilTest(unittest.TestCase):
    VERSION = "2026.10.06.0000.0000"
    TABLES = {VERSION: {"ServerZoneIpcType": {716: ("ZoneInit", 136, "test"), 769: ("ActorCast", 32, "test"),
                                              225: ("DirectorVars", 24, "test")}}}

    def test_unfinished_capture_folder(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "abcd"
            folder.mkdir()
            version_info, capture_info, data = _capture_parts("abcd", self.VERSION)
            (folder / "VersionInfo").write_bytes(version_info)
            (folder / "CaptureInfo").write_bytes(capture_info)
            (folder / "Data").write_bytes(data + b"\x05\x01")  # a frame cut short, as when the game closes
            captures = chronofoil.find_captures([tmp])
            self.assertEqual(len(captures), 1)
            capture = captures[0]
            self.assertEqual((capture.id, capture.game_version, capture.finished), ("abcd", self.VERSION, False))
            self.assertEqual(capture.duration, 600)
            segments = list(capture.segments())
            self.assertEqual([s.opcode for s in segments], [716, 769, 716, 225, 5])
            self.assertEqual(segments[-1].dir, "in")
            summary = chronofoil.summarize(capture, self.TABLES)
            self.assertEqual([(v.territory, v.content, v.instanced) for v in summary.visits],
                             [(132, 0, False), (1043, 15, True)])
            self.assertEqual(summary.visits[0].counts["ActorCast"], 1)
            self.assertEqual(summary.visits[1].directors, {0x8003_0001})
            report = chronofoil.index_report([summary], {"territory": {1043: "Somewhere"}, "content": {}},
                                             duties_only=True)
            self.assertIn("territory 1043 Somewhere duty 15", report)
            self.assertNotIn("territory 132", report)
            out = Path(tmp) / "visit.jsonl"
            self.assertEqual(chronofoil.export(capture, self.TABLES, summary.visits[1], out), 3)
            packets = capture_module_load(out)
            self.assertEqual([p.name for p in packets], ["ZoneInit", "DirectorVars", "Unknown5"])

    def test_finished_capture_needs_zstd(self):
        try:
            import zstandard
        except ImportError:
            self.skipTest("zstandard not installed")
        with tempfile.TemporaryDirectory() as tmp:
            version_info, capture_info, data = _capture_parts("efgh", self.VERSION)
            path = Path(tmp) / "efgh.cfcap"
            with zipfile.ZipFile(path, "w") as archive:
                archive.writestr("VersionInfo", version_info)
                archive.writestr("CaptureInfo", capture_info)
                archive.writestr("Data", zstandard.ZstdCompressor().compress(data))
            capture, = chronofoil.find_captures([path])
            self.assertTrue(capture.finished)
            self.assertEqual(len(chronofoil.summarize(capture, self.TABLES).visits), 2)

    def test_battle_from_capture(self):
        import struct

        you, ally, boss, scenery = 0x1000_0001, 0x4000_0001, 0x4000_0002, 0x4000_0003
        def spawn_npc(layout, hp, battalion):
            common = bytearray(560)
            struct.pack_into("<III", common, 48, 900, 500, layout)
            struct.pack_into("<II", common, 76, hp, hp)
            common[113], common[117], common[118] = 2, battalion, 15
            struct.pack_into("<fff", common, 496, 1.0, 2.0, 3.0)
            return bytes(16) + bytes(common) + bytes(640 - 16 - 560)
        def set_target(target):
            return struct.pack("<HHIIII", 50, 0, 0, 0, 0, 0) + bytes(4) + struct.pack("<II", target, 0)
        def effect(action, target, amount):
            data = bytearray(124)
            struct.pack_into("<I", data, 8, action)
            data[31], data[33] = 1, 1
            struct.pack_into("<BBBBBBH", data, 42, 3, 0, 0, 0, 0, 0, amount)
            struct.pack_into("<I", data, 112, target)
            return bytes(data)
        def hp(current):
            return struct.pack("<IIIIII", 1, 1, 0, current, 0, 0)
        t = 1_760_000_000_000
        def frame(ms, src, opcode, data):
            return _frame(t + ms, 1, [(opcode, src, data)])
        tables = {self.VERSION: {"ServerZoneIpcType": {716: ("ZoneInit", 136, "t"), 1: ("SpawnNpc", 640, "t"),
                                                       2: ("ActorControlTarget", 32, "t"), 3: ("ActionEffect1", 124, "t"),
                                                       4: ("EffectResultBasic", 24, "t"), 225: ("DirectorVars", 24, "t")}}}
        data = (frame(0, you, 716, _zone_init(1043, 15))
                + frame(100, ally, 1, spawn_npc(11, 1000, 0)) + frame(100, boss, 1, spawn_npc(22, 5000, 4))
                + frame(100, scenery, 1, spawn_npc(33, 90000, 4))
                + frame(2000, 0, 225, (0x8003_0001).to_bytes(4, "little") + bytes([2]) + bytes(19))
                + frame(2100, ally, 2, set_target(boss)) + frame(2500, ally, 3, effect(873, boss, 300))
                + frame(2600, boss, 4, hp(4700)))
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "cap"
            folder.mkdir()
            version_info, capture_info, _ = _capture_parts("cap", self.VERSION)
            (folder / "VersionInfo").write_bytes(version_info)
            (folder / "CaptureInfo").write_bytes(capture_info)
            (folder / "Data").write_bytes(data)
            capture, = chronofoil.find_captures([folder])
            visit, = chronofoil.summarize(capture, tables).visits
            run = chronofoil_battle.run_from_visit(capture, tables, visit)
        actors = {a["LayoutId"]: a for a in run["Actors"].values()}
        self.assertEqual((actors[22]["MaxHp"], actors[22]["Battalion"], actors[22]["BaseId"]), (5000, 4, 900))
        self.assertEqual(actors[11]["Position"], [1.0, 2.0, 3.0])
        self.assertEqual(run["Actions"][0]["Targets"][0]["Effects"][0][:2], [3, 300])
        self.assertIn({"S": 2.1, "Id": ally, "T": boss}, run["Samples"])
        self.assertIn({"S": 2.6, "Id": boss, "Hp": 4700}, run["Samples"])
        self.assertEqual(run["Events"][0]["Text"], "0x80030001 sequence 2")
        b = battle.Battle(run)
        # The ally and the boss it fights are linked to... nobody here is "you", so everyone is in the fight; the
        # boss is engaged (it lost HP) and the scenery isn't.
        self.assertTrue(b.engaged(boss))
        self.assertFalse(b.engaged(scenery))
        self.assertEqual(battle._boss_at(b, ally, 3.0)[0], boss)

    def test_saved_tables_cover_every_version(self):
        tables = chronofoil.load_opcodes()
        for version in ("2026.06.18.0000.0000", "2026.09.01.0000.0000", "2026.09.15.0000.0000",
                        "2026.10.06.0000.0000"):
            names = {name for entries in tables[version].values() for name, _, _ in entries.values()}
            for needed in ("ZoneInit", "ActorCast", "ActionEffect1", "SpawnNpc", "DirectorVars"):
                self.assertIn(needed, names, f"{needed} in {version}")


def capture_module_load(path):
    return capture.load(path)



class DropinTest(unittest.TestCase):
    """questkit chronofoil --dropin: which sightings become spawn points, and where."""

    @staticmethod
    def sighting(layout, base=100, x=0.0, **extra):
        spawn = {"layout": layout, "base": base, "name": 7, "owner": 0xE0000000, "max_hp": 126, "display": 0,
                 "fate": 0, "rotation": 1.5, "kind": 2, "level": 7, "position": [x, 1.0, 0.0], "event_npc": 0,
                 "flags": 1, "max_links": 4, "link_family": 0, "link_range": 20, "behavior": 30246,
                 "seconds": 0.0, "moved": False, "busy": False}
        spawn.update(extra)
        return spawn

    def test_stationary_and_guards(self):
        from questkit import chronofoil_dropin as D
        s = self.sighting
        seen = {
            20: [s(20, seconds=90)],                              # idle a minute and a half, never moved
            21: [s(21, seconds=90), s(21, seconds=5, moved=True)],  # seen walking once: wanders
            22: [s(22, seconds=120, busy=True)],                  # only seen fighting: can't tell
            # A kind that never moved in two long sightings: its briefly seen spot stands still too.
            30: [s(30, base=200, seconds=70)], 31: [s(31, base=200, seconds=80)], 32: [s(32, base=200, seconds=3)],
            # Already walking as it came into view, then stood: on its way back from a fight.
            33: [s(33, seconds=300), s(33, seconds=90, moved=True, set_out=False)],
            40: [s(40, base=791, flags=4, behavior=30053)],      # a guard: stands, however briefly seen
        }
        dropin, _ = D.build(seen, "bg/x/planmap.lgb")
        data = {o["layout_id"]: o["data"] for o in dropin["layers"][0]["objects"]}
        self.assertEqual(sorted(k for k, d in data.items() if d.get("stationary")), [20, 30, 31, 32, 33, 40])
        self.assertEqual((data[40]["character_data_flags"], data[40]["behavior"]), (4, 30053))
        self.assertNotIn("character_data_flags", data[20])

    def test_restate_stationary(self):
        """`--stationary`: a drop-in's text with only which spots stand still changed."""
        from questkit import chronofoil_dropin as D
        s = self.sighting
        spots = {n: [s(n)] for n in (20, 21, 22, 23)}
        dropin, _ = D.build(spots, "bg/x/planmap.lgb")
        objects = dropin["layers"][0]["objects"]
        objects[1]["data"]["stationary"] = True     # last in its data, as the first drop-ins had it
        objects[2]["data"]["stationary"] = True
        before = json.dumps(dropin, indent=4)
        text, gained, lost = D.restate(before, {
            20: [s(20, seconds=90)], 21: [s(21, seconds=90), s(21, moved=True, set_out=True)],
            22: [s(22, seconds=5)],                  # too short to tell: as it was
            23: [s(23, seconds=90, fate=375)],       # a FATE's
        })
        self.assertEqual((gained, lost), (1, 1))
        after = json.loads(text)["layers"][0]["objects"]
        self.assertEqual([o["layout_id"] for o in after if o["data"].get("stationary")], [20, 22])
        for o in after + objects:
            o["data"].pop("stationary", None)
        self.assertEqual(after, objects)
        self.assertEqual(D.restate(text, {20: [s(20, seconds=90)]}), (text, 0, 0))

    def test_build(self):
        from questkit import chronofoil_dropin as D
        s = self.sighting
        seen = {
            # Seen three times as it wandered: placed where it was nearest the average (x = 2).
            10: [s(10, x=0.0), s(10, x=2.0), s(10, x=5.0)],
            11: [s(11, flags=2)],                    # hostile
            12: [s(12, fate=375)],                   # a FATE's
            13: [s(13, owner=0x10000001)],           # someone's chocobo
            14: [s(14, event_npc=4745262)],          # a quest NPC turned battle NPC
            15: [s(15, base=3180)], 16: [s(16, base=3180)],   # a hunt mark's two spots
            17: [s(17, base=999)],                   # excluded
        }
        dropin, skipped = D.build(seen, "bg/x/planmap.lgb", exclude_bases={999}, one_spot={3180})
        objects = {o["layout_id"]: o for o in dropin["layers"][0]["objects"]}
        self.assertEqual(sorted(objects), [10, 11, 15])
        self.assertEqual(objects[10]["position"]["x"], 2.0)
        self.assertEqual(objects[10]["data"]["hp"], 126)
        self.assertFalse(objects[10]["data"]["hostile"])
        self.assertTrue(objects[11]["data"]["hostile"])
        self.assertEqual(dropin["appends"], "bg/x/planmap.lgb")
        self.assertEqual(skipped, {"FATE": 1, "owned by someone": 1, "event NPC": 1,
                                   "another spot of a one-spot NPC": 1, "excluded": 1})

    def test_a_fate_s_layer_is_where_its_npcs_came(self):
        """FATE 487's layout 4283882 brings out three kinds: one object each, where those that came as they were seen
        did (display flag 0x40000), not where one already there stood; the zone's own NPC isn't in it."""
        from questkit import chronofoil_dropin as D

        def spawn(base, x, display, fate=487):
            return {"base": base, "name": 785, "layout": 4283882, "owner": 0xE0000000, "max_hp": 2008, "display": display,
                    "fate": fate, "behavior": 0, "rotation": 1.62, "kind": 2, "level": 44, "position": [x, 222.0, 420.0],
                    "event_npc": 0, "flags": 2, "model_chara": 11, "max_links": 4, "link_family": 0, "link_range": 20,
                    "first_step": 5.2}
        seen = {4283882: [spawn(721, -180.0, 0x4000C), spawn(721, -107.0, 3), spawn(722, -175.0, 0x4000C),
                          spawn(721, 0.0, 0x40000, fate=0)]}
        layer, spread = D.fate_layer(seen, 487, 155)
        self.assertEqual((layer["name"], layer["territories"]), ("FATE_00487", [155]))
        self.assertEqual([(o["data"]["base_id"], o["position"]["x"], o["data"]["nonpop"]) for o in layer["objects"]],
                         [(721, -180.0, True), (722, -175.0, True)])
        self.assertEqual(spread[(4283882, 721)], (1, 0.0))

    def test_reads_spawn_npc(self):
        import struct
        from questkit import chronofoil_dropin as D
        data = bytearray(16 + 600)
        struct.pack_into("<I", data, 4, 0)
        data[8] = 2
        data[11:14] = bytes([4, 0, 20])
        c = 16
        struct.pack_into("<IIII", data, c + 48, 351, 262, 3747899, 0)
        struct.pack_into("<I", data, c + 68, 0xE0000000)
        struct.pack_into("<I", data, c + 76, 44)
        struct.pack_into("<H", data, c + 98, 65535)      # quantized: +pi
        data[c + 113] = 2
        data[c + 118] = 1
        struct.pack_into("<fff", data, c + 496, -213.5, -28.5, 128.0)
        spawn = D._spawn(bytes(data))
        self.assertEqual((spawn["base"], spawn["name"], spawn["layout"], spawn["max_hp"], spawn["level"]),
                         (351, 262, 3747899, 44, 1))
        self.assertAlmostEqual(spawn["rotation"], 3.14159, places=4)
        self.assertEqual(spawn["position"], [-213.5, -28.5, 128.0])
        self.assertEqual((spawn["flags"], spawn["max_links"], spawn["link_range"]), (2, 4, 20))


class FateGroups(unittest.TestCase):
    """Which of a zone's FATEs take turns, from when each was there (Bob's captures of 2026-12-30: Coerthas Central
    Highlands for three hours; `questkit chronofoil --fates`)."""

    @staticmethod
    def stay(**fates):
        runs = {int(fate[1:]): [[a * 60.0, b * 60.0, True] for a, b in when] for fate, when in fates.items()}
        return {"territory": 155, "since": 0.0, "until": 100 * 60.0, "fates": runs, "limits": {}, "prologues": {}, "own": {}}

    def test_two_that_were_never_there_together_share_a_place(self):
        from questkit import chronofoil_fates as fates

        # 498 and 499 as they came that day (minutes), 500 and 508 too; each pair overlaps the other.
        stay = self.stay(f498=[(20.4, 35.4), (57.0, 68.8), (84.8, 99.8)], f499=[(36.8, 51.8), (74.1, 76.7)],
                         f508=[(26.2, 41.2), (62.6, 77.6)], f500=[(16.3, 18.3), (45.6, 60.6), (79.8, 94.8)])
        self.assertEqual(fates.groups([stay]),
                         [{"places": 1, "fates": [498, 499]}, {"places": 1, "fates": [500, 508]}])
        self.assertEqual([round(gap / 60, 1) for gap in fates.gaps([stay], [498, 499])], [1.4, 5.2, 5.3, 8.1])

    def test_the_rest_share_as_many_places_as_were_taken(self):
        from questkit import chronofoil_fates as fates

        # Three seldom there, two of them at once now and then: one group of two places.
        stay = self.stay(f1433=[(0, 15), (60, 75)], f1436=[(10, 25)], f1437=[(30, 45), (70, 85)])
        self.assertEqual(fates.groups([stay]), [{"places": 2, "fates": [1433, 1436, 1437]}])

    def test_the_table_reads_as_written(self):
        import json

        from questkit import chronofoil_fates as fates

        table = json.loads(fates.TABLE.read_text(encoding="utf-8"))
        self.assertEqual(table["time_limits"]["507"], 1800)
        for territory, zone in table["zones"].items():
            named = [fate for group in zone["groups"] for fate in group["fates"]]
            self.assertEqual(len(named), len(set(named)), territory)
            self.assertTrue(all(0 < group["places"] <= len(group["fates"]) for group in zone["groups"]), territory)
        made = {key: table[key] for key in ("zones", "time_limits", "prologues", "own")}
        self.assertEqual(fates.text(made, table["comment"]), fates.TABLE.read_text(encoding="utf-8"))


class RotationRates(unittest.TestCase):
    """Bob's run of Castrum Meridianum, 2026-11-21: "the area of effect data it's far too common". Drafted rotations
    left a rare action without `every`, so it came every free turn: each enemy's rotation is held to how often retail's
    cast the same action in the duty fixtures (`questkit rates`)."""

    def test_most_uses_follow_the_rotation_rules(self):
        from questkit import rotation_rates as rates

        self.assertEqual(rates.most_uses({"action": 1, "every": 17.0, "not_before": 11.0}, 3.0, 50.0), 3)
        self.assertEqual(rates.most_uses({"action": 1, "every": 17.0, "not_before": 11.0}, 3.0, 10.0), 0)
        # No `every`: a turn every other `pace`.
        self.assertEqual(rates.most_uses({"action": 1}, 3.0, 60.0), 11)

    def test_first_uses_leave_out_the_far_late(self):
        from questkit import rotation_rates as rates

        # The Praetorium's 14562 in Bob's 6320ae56: 94 to 117 s where the others were 7 to 35 s in.
        firsts = [12.3, 12.8, 13.0, 14.0, 22.9, 34.5, 94.1, 94.2, 117.3]
        self.assertEqual(rates.usual(firsts), [12.3, 12.8, 13.0, 14.0, 22.9, 34.5])
        self.assertEqual(rates.usual([14.0, 26.0, 42.8]), [14.0, 26.0, 42.8])
        # The rotation's soonest is the earliest it can draw.
        self.assertEqual(rates.waits({"action": 1, "first_uses": [26.0, 14.0]}), 14.0)
        self.assertEqual(rates.waits({"action": 1, "not_before": 43.0}), 43.0)

    def test_a_slot_is_counted_once(self):
        from questkit import rotation_rates as rates

        rotation = {"actions": [{"action": 1}, {"action": 2, "slot": "a"}, {"action": 3, "slot": "a"}]}
        self.assertEqual([(name, [e["action"] for e in entries]) for name, entries in rates.groups(rotation)],
                         [("1", [1]), ("slot a", [2, 3])])

    def test_every_enemy_casts_as_often_as_retails(self):
        from questkit import rotation_rates as rates

        found = rates.compare()
        self.assertTrue(any(rate.timeline.startswith("CastrumMeridianumEnemy_14570") for rate in found))
        problems = [rate for rate in found if rate.problems]
        self.assertEqual(problems, [], rates.report(problems))


class Triggers(unittest.TestCase):
    """Bob, 2026-11-20: events in boss fights are usually set off by the boss's health, "check for this behavior more
    often". `questkit triggers` puts each event's seconds from the pull beside the boss's health across runs."""

    @staticmethod
    def make_run(drop_per_second, wave_at=None, talk_below=None):
        # A boss (BNpcBase 1, 1000 HP) losing health at its party's pace from its pull at 10 s; a cast every 20 s on
        # its clock; a talk when it falls below `talk_below` %; a wave seen at `wave_at` s after the pull.
        samples, events, actions = [], [], [{"S": 10.0, "Source": 5, "Action": 1, "Targets": []}]
        talked = False
        for tenth in range(0, 1200):
            t = 10.0 + tenth / 10
            hp = max(0, 1000 - drop_per_second * (t - 10))
            samples.append({"S": t, "Id": 5, "Hp": hp})
            if talk_below and not talked and hp / 10 < talk_below:
                talked = True
                events.append({"S": t, "Kind": "battle talk", "Id": 0, "Text": "text 77 name 1 icon 0 6000 ms"})
        for k in range(1, 5):
            events.append({"S": 10.0 + 20 * k, "Kind": "cast", "Id": 5, "Text": "action 900 spell 900"})
        actors = {"5": {"Kind": "battle npc", "BaseId": 1, "MaxHp": 1000, "Seen": 0.0, "Died": 130.0, "LayoutId": 9}}
        if wave_at is not None:
            for n in range(3):
                actors[str(100 + n)] = {"Kind": "battle npc", "BaseId": 2, "LayoutId": 50 + n, "Seen": 10.0 + wave_at}
        return {"Actors": actors, "Samples": samples, "Events": events, "Actions": actions}

    def test_the_clock_and_health_told_apart(self):
        with tempfile.TemporaryDirectory() as folder:
            paths = []
            # Three parties, slow to fast: the casts come on the clock, the talk at 70 %.
            for name, pace in (("slow", 3.0), ("middling", 5.0), ("fast", 8.0)):
                path = Path(folder) / f"{name}.json"
                path.write_text(json.dumps(self.make_run(pace, wave_at=45.0, talk_below=70)))
                paths.append(path)
            rows = {row["event"]: row for row in triggers.compare(paths, 1)}
        self.assertEqual(rows["cast 900 #2"]["verdict"], "clock")
        self.assertEqual(rows["cast 900 #2"]["seconds"], [40.0, 40.0, 40.0])
        talk = rows["battle talk text 77 name 1 icon 0 #1"]
        self.assertEqual(talk["verdict"], "health")
        self.assertTrue(all(69.5 <= health <= 70.0 for health in talk["health"]), talk)
        wave = next(row for event, row in rows.items() if event.startswith("wave #1"))
        self.assertEqual(wave["verdict"], "clock")
        self.assertIn("3:", wave["event"])
        self.assertIn("verdict", triggers.report(list(rows.values())))

    def test_one_run_says_nothing(self):
        self.assertEqual(triggers.verdict([10.0], [90.0]), "one run")
        self.assertEqual(triggers.verdict([10.0, 10.5], [90.0, 91.0]), "either (the runs went alike)")


class ThornmarchRounds(unittest.TestCase):
    """Thornmarch (Hard)'s three rounds (the king's 29196 and two of the seven's 29197) came in a different order in
    Bob's captures 9e8505e7 and fbdfa5cc (2026-12-08) than in the two runs the script was written from, where it had
    the one order every time: the fourth run's first moogle was hidden 5.4 s before the script's."""

    def fixture(self, name):
        return json.loads((duty_sim.DUTIES / name).read_text())

    def test_each_run_in_its_own_order(self):
        orders = {name: self.fixture(name)["picks"]["roundsOrder"][0]
                  for name in ("66-a6893e03.json", "66-af05916c.json", "66-9e8505e7.json", "66-fbdfa5cc.json")}
        self.assertEqual(len({tuple(order) for order in orders.values()}), 3)
        late = self.fixture("66-fbdfa5cc.json")
        self.assertTrue(duty_sim.simulate(late).ok)
        # In the order the script used to have, the run doesn't match.
        self.assertFalse(duty_sim.simulate(dict(late, picks={"roundsOrder": [["king", 9135958, 9135959]]})).ok)

    def test_the_bots_are_out_of_each_round_as_it_lands(self):
        king, south_west, south_east = (0.0, -12.0), (-10.39, 6.0), (10.39, 6.0)
        where = {"king": king, 9135958: south_west, 9135959: south_east}
        base = self.fixture("66-fbdfa5cc.json")
        for order in (["king", 9135958, 9135959], ["king", 9135959, 9135958], [9135959, "king", 9135958],
                      [9135958, "king", 9135959], [9135958, 9135959, "king"], [9135959, 9135958, "king"]):
            result = duty_sim.simulate(dict(base, picks={"roundsOrder": [order]}))
            casts = sorted((t, args[1]) for t, name, args in result.calls
                           if name == "actor_use_action" and args[1] in (29196, 29197))
            self.assertEqual(len(casts), 3, order)
            self.assertEqual([action for _, action in casts], [29196 if who == "king" else 29197 for who in order])
            self.assertAlmostEqual(casts[1][0] - casts[0][0], 2.5, delta=0.6)
            self.assertAlmostEqual(casts[2][0] - casts[1][0], 2.5, delta=0.6)
            sent = [(t, dict(args[0])["tank"], args[1]) for t, name, args in result.calls
                    if name == "party_positions" and casts[0][0] - 1 <= t <= casts[2][0] + 10]
            self.assertEqual(len(sent), 2, order)
            for (began, _), who in zip(casts, order):
                lands = began + 8.7
                # Where the bots have been sent by then, with time to have run there (11 yalms.)
                spot = [list(place.values()) for t, place, _ in sent if t <= lands - 2.0][-1]
                self.assertGreaterEqual(math.dist(spot, where[who]), 20.0, (order, who, spot))


class LegacyOfAllag(unittest.TestCase):
    """Quest 1709 (Bob's Chronofoil capture 9e8505e7, 2026-12-08): each of sequences 3 and 5 has two objects in two
    zones, each bringing out an enemy; retail's run did the first of each pair first, and the transcription moved the
    quest on at the second's fall whether or not the first had fallen."""

    def test_the_pairs_work_in_either_order(self):
        fixture = json.loads((repo.FIXTURES / "1709.json").read_text())
        self.assertTrue(replay.run(fixture).ok)
        steps = fixture["steps"]
        first = [i for i, step in enumerate(steps) if step.get("what") == "EOBJECT0" and not step.get("interrupted")]
        second = [i for i, step in enumerate(steps) if step.get("what") == "EOBJECT1"]
        a, b = first[0], second[0]
        self.assertEqual((steps[a + 1]["kill"][1], steps[b + 1]["kill"][1]), (7625695, 7625884))
        swapped = copy.deepcopy(steps)
        # The second object and its enemy first: its own flag (BitFlag8 2) and notice, and the quest stays at 3.
        swapped[a], swapped[a + 1], swapped[b], swapped[b + 1] = (copy.deepcopy(steps[b]), copy.deepcopy(steps[b + 1]),
                                                                    copy.deepcopy(steps[a]), copy.deepcopy(steps[a + 1]))
        swapped[a]["expect"] = dict(steps[a]["expect"])
        swapped[a + 1]["expect"] = {"sequence": 3, "vars": "101100000040", "notices": [[3, [20008]]]}
        swapped[b]["expect"] = {"sequence": 3, "vars": "101100000040", "notices": []}
        swapped[b + 1]["expect"] = {"sequence": 4, "vars": "001100000000", "notices": [[2, [20012]]]}
        result = replay.run(dict(fixture, steps=swapped))
        self.assertTrue(result.ok, [step.problems for step in result.steps if step.problems])


class ArcherQuests(unittest.TestCase):
    """The Archer's class quests (Bob's dumps of 2026-12-09 and his capture 18cc0a29): the transcription fixed the
    order retail's run shot the archery butts and took the kills in; any six butts, and the kills in any order, work."""

    def test_any_six_butts_in_any_order(self):
        fixture = json.loads((repo.FIXTURES / "68.json").read_text())
        params = fixture["params"]
        steps = copy.deepcopy(fixture["steps"])
        shots = [i for i, step in enumerate(steps) if "action" in step]
        self.assertEqual(len(shots), 6)
        # EOBJECT0, 7, 6, 5, 4, 3: two butts retail never shot, in another order.
        names = ["EOBJECT0", "EOBJECT7", "EOBJECT6", "EOBJECT5", "EOBJECT4", "EOBJECT3"]
        flags = 0
        for count, (index, name) in enumerate(zip(shots, names), 1):
            n = int(name[-1])
            step = dict(steps[index], action=[97, params[name]], what=name)
            step["scenes"] = [dict(step["scenes"][0], scene=3 + 3 * n)]
            step.pop("layout", None)
            flags |= 0x80 >> n
            if count < 6:
                step["expect"] = {"sequence": 2, "vars": "%02x00000000%02x" % (count, flags),
                                  "notices": [[1, [count, 6]]]}
            else:
                step["expect"] = {"sequence": 3, "vars": "000000000000", "notices": [[1, [6, 6]]]}
            steps[index] = step
        result = replay.run(dict(fixture, steps=steps))
        self.assertTrue(result.ok, [(step.index, step.problems) for step in result.steps if step.problems])

    def test_the_kills_in_any_order(self):
        fixture = json.loads((repo.FIXTURES / "21.json").read_text())
        steps = copy.deepcopy(fixture["steps"])
        kills = [i for i, step in enumerate(steps) if "kill" in step]
        # ENEMY2's three, then ENEMY0's, then ENEMY1's.
        order = [(47, 3, "0001"), (47, 3, "0002"), (47, 3, "1003"), (37, 1, "1103"), (37, 1, "1203"),
                 (37, 1, "2303"), (49, 2, "2313"), (49, 2, "2323"), (49, 2, None)]
        counts = {}
        for index, (base, notice, variables) in zip(kills, order):
            counts[base] = counts.get(base, 0) + 1
            expect = {"sequence": 2, "vars": variables + "00000000", "notices": [[notice, [counts[base], 3]]]} \
                if variables else {"sequence": 255, "vars": "000000000000", "notices": [[notice, [3, 3]]]}
            steps[index] = {"kill": [base, steps[index]["kill"][1]], "expect": expect}
        result = replay.run(dict(fixture, steps=steps))
        self.assertTrue(result.ok, [(step.index, step.problems) for step in result.steps if step.problems])


class GiftOfEternityAmbushes(unittest.TestCase):
    """The Gift of Eternity (1359): sequence 1's other range, EVENTRANGE0, which neither run took (the client's script,
    Bob's dump of 2026-12-09): scene 2 brings out ENEMY0 and 1, counted in UI8BH."""

    def test_sequence_1s_other_range(self):
        fixture = json.loads((repo.FIXTURES / "1359-b38956c9.json").read_text())
        params = fixture["params"]
        steps = copy.deepcopy(fixture["steps"])
        scene = dict(steps[1]["scenes"][0], scene=2)
        steps[1:4] = [
            {"range": params["EVENTRANGE0"], "scenes": [scene], "spawns": [params["ENEMY1"], params["ENEMY0"]],
             "expect": {"sequence": 1, "vars": "000000000000", "notices": []}},
            {"kill": [2890, params["ENEMY0"]], "expect": {"sequence": 1, "vars": "001000000000", "notices": []}},
            {"kill": [2891, params["ENEMY1"]],
             "expect": {"sequence": 2, "vars": "000000000000", "notices": [[0, [1, 1]]]}},
        ]
        result = replay.run(dict(fixture, steps=steps))
        self.assertTrue(result.ok, [(step.index, step.problems) for step in result.steps if step.problems])


class LancerAndPugilistQuests(unittest.TestCase):
    """The Lancer's and Pugilist's class quests (Bob's dumps of 2026-12-09, captures 06fceab1 and 01779132): retail's
    runs took two of Spear of the Fearless' four nests and Harder than Rock's coins and stones in one order, which the
    transcription had fixed; the other nests, and any order, work."""

    def test_the_other_two_nests(self):
        fixture = json.loads((repo.FIXTURES / "47.json").read_text())
        params = fixture["params"]
        steps = copy.deepcopy(fixture["steps"])
        item = params["ITEM0"]
        # EOBJECT0's yarzons (UI8AL, flag 1), then EOBJECT1's (UI8BH).
        steps[1:7] = [
            {"event_item": [item, params["EOBJECT0"]], "scenes": [dict(steps[1]["scenes"][0], scene=100)],
             "spawns": [params["ENEMY1"], params["ENEMY0"]],
             "expect": {"sequence": 1, "vars": "000002000000", "notices": []}},
            {"kill": [42, params["ENEMY0"]], "expect": {"sequence": 1, "vars": "010002000000", "notices": []}},
            {"kill": [42, params["ENEMY1"]],
             "expect": {"sequence": 1, "vars": "120001000080", "notices": [[0, [1, 2]]]}},
            {"event_item": [item, params["EOBJECT1"]], "scenes": [dict(steps[4]["scenes"][0], scene=98)],
             "spawns": [params["ENEMY3"], params["ENEMY2"]],
             "expect": {"sequence": 1, "vars": "120001000080", "notices": []}},
            {"kill": [42, params["ENEMY3"]], "expect": {"sequence": 1, "vars": "121001000080", "notices": []}},
            {"kill": [42, params["ENEMY2"]],
             "expect": {"sequence": 2, "vars": "000000000000", "notices": [[0, [2, 2]]]}},
        ]
        result = replay.run(dict(fixture, steps=steps))
        self.assertTrue(result.ok, [(step.index, step.problems) for step in result.steps if step.problems])

    def test_the_coins_and_stones_in_another_order(self):
        fixture = json.loads((repo.FIXTURES / "554.json").read_text())
        params = fixture["params"]
        steps = copy.deepcopy(fixture["steps"])
        coins = [i for i, step in enumerate(steps) if step.get("scenes", [{}])[0].get("bar")]
        self.assertEqual(len(coins), 5)
        # The coins' nibbles: EOBJECT0 UI8AL, 1 UI8BH, 2 UI8BL, 3 UI8CH, 4 UI8CL; retail took 4, 2, 3, 0, 1.
        nibbles = [(0, 0), (1, 4), (1, 0), (2, 4), (2, 0)]
        variables, flags = [0] * 6, 0
        for count, (index, n) in enumerate(zip(coins, [1, 0, 3, 2, 4]), 1):
            first, second = steps[coins[0]]["scenes"]
            step = {"talk": params[f"EOBJECT{n}"], "scenes": [dict(first, scene=1 + 2 * n),
                                                                dict(second, scene=2 + 2 * n)]}
            if count < 5:
                byte, shift = nibbles[n]
                variables[byte] |= 1 << shift
                variables[0] = (variables[0] & 0x0F) | (count << 4)
                variables[3] = count << 4
                flags |= 0x80 >> n
                variables[5] = flags
                expect_vars = "".join("%02x" % v for v in variables)
                step["expect"] = {"sequence": 1, "vars": expect_vars, "notices": [[0, [count, 5, 25917]]]}
            else:
                step["expect"] = {"sequence": 2, "vars": "005000000000", "notices": [[0, [5, 5, 25917]]]}
            steps[index] = step
        # The trial stones: EOBJECT8's, then 7's, 6's and 5's (ENEMY3-0; UI8AL, BH, BL, CH and flags 1-4.)
        uses = [i for i, step in enumerate(steps) if "action" in step]
        kills = [i for i, step in enumerate(steps) if "kill" in step]
        expects = ["100010000010", "200110000030", "301110000070", None]
        for count, (use, kill, n) in enumerate(zip(uses, kills, [3, 2, 1, 0]), 1):
            steps[use] = dict(steps[use], action=[53, params[f"EOBJECT{5 + n}"]], spawns=[params[f"ENEMY{n}"]],
                              scenes=[dict(steps[use]["scenes"][0], scene=14 + 2 * n)])
            steps[use].pop("layout", None)
            steps[use]["expect"] = dict(steps[use]["expect"], vars=expects[count - 2] if count > 1 else
                                        "000000000000")
            expect = {"sequence": 3, "vars": expects[count - 1], "notices": [[2, [count, 4]]]} if expects[count - 1] \
                else {"sequence": 255, "vars": "000000000000", "notices": [[2, [4, 4]]]}
            steps[kill] = {"kill": [131, params[f"ENEMY{n}"]], "expect": expect}
        result = replay.run(dict(fixture, steps=steps))
        self.assertTrue(result.ok, [(step.index, step.problems) for step in result.steps if step.problems])


class BrokenOffBars(unittest.TestCase):
    """Bob's Chronofoil capture 18cc0a29 (2026-12-09): a bar broken off by a hit brings the quest's "...NO" scene
    (175's 99 and 93, 129's 8), which the script plays from onEventActionInterrupted, and a hit mid-scene ends the
    event before the client answers (129's first try at ACTOR2: `"ended"`)."""

    def test_the_no_scene_is_checked(self):
        fixture = json.loads((repo.FIXTURES / "175-18cc0a29.json").read_text())
        self.assertTrue(replay.run(fixture).ok)
        wrong = copy.deepcopy(fixture)
        self.assertEqual(wrong["steps"][1]["scenes"][1]["scene"], 99)
        wrong["steps"][1]["scenes"][1]["scene"] = 100
        self.assertFalse(replay.run(wrong).ok)

    def test_an_ended_event_answers_nothing(self):
        fixture = json.loads((repo.FIXTURES / "129-18cc0a29.json").read_text())
        self.assertTrue(fixture["steps"][2]["ended"])
        self.assertTrue(replay.run(fixture).ok)
        answered = copy.deepcopy(fixture)
        del answered["steps"][2]["ended"]
        answered["steps"][2]["scenes"][0]["results"] = [0, 0]
        self.assertFalse(replay.run(answered).ok)  # the script would start the bar


class ChasingShadowsShouts(unittest.TestCase):
    """Bob's Chronofoil captures c0a12d38 and 18cc0a29: Yda and Papalymo shout as the elm's 863 first lands on them
    (`landed_npcs`, `onActionLandedOnNpcs`); in 18cc0a29 the first 863 landed on no one."""

    def test_the_shouts_follow_the_landing(self):
        fixture = json.loads((battle_sim.BATTLES / "11-18cc0a29.json").read_text())
        self.assertEqual([hit[0] for hit in fixture["landed_npcs"] if hit[1] == 3802315 and hit[2] == 863], [115.48])
        self.assertTrue(battle_sim.simulate(fixture).ok)
        unheard = dict(fixture)
        del unheard["landed_npcs"]
        self.assertFalse(battle_sim.simulate(unheard).ok)


class PostMoogleQuests(unittest.TestCase):
    """Bob's Chronofoil capture 7b52c5a7 (2026-12-09). The transcription fixed the order retail's run took through
    the grouped objectives of quests 1482, 36 and 33, and didn't bring out the enemy retail spawned as the wave before
    it fell (36's third, 33's fourth): the fixtures' `spawns` on those kills check that."""

    def _swapped(self, number: int, pairs, expects: dict):
        fixture = json.loads((repo.FIXTURES / f"{number}.json").read_text())
        self.assertTrue(replay.run(fixture).ok)
        steps = copy.deepcopy(fixture["steps"])
        for a, b in pairs:
            steps[a], steps[b] = steps[b], steps[a]
            # In between the variables differ from retail's run; after the pair they're retail's again.
            steps[a]["expect"] = {"sequence": steps[b]["expect"]["sequence"]}
            steps[b]["expect"] = fixture["steps"][b]["expect"]
        for index, expect in expects.items():
            steps[index]["expect"] = expect
        result = replay.run(dict(fixture, steps=steps))
        self.assertTrue(result.ok, [(step.index, step.problems) for step in result.steps if step.problems])

    def test_1482s_objects_work_in_either_order(self):
        # EOBJECT0 before EOBJECT1, EOBJECT2 before EOBJECT3: each object's own BitFlag8, the same counts.
        self._swapped(1482, [(2, 3), (4, 5)], {
            2: {"sequence": 2, "vars": "001100000080", "notices": [[1, [1, 2, 25008]]]},
            4: {"sequence": 2, "vars": "1123000000e0", "notices": [[2, [1, 2, 25008]]]},
        })

    def test_36s_talks_and_first_enemies_work_in_either_order(self):
        fixture = json.loads((repo.FIXTURES / "36.json").read_text())
        steps = fixture["steps"]
        self.assertEqual([steps[i]["kill"][1] for i in (14, 15, 16)], [4999698, 4999699, 4999700])
        self.assertEqual(steps[15]["spawns"], [4999700])
        # ACTOR6 before ACTOR7; the second enemy before the first: the third still comes out at the second kill.
        self._swapped(36, [(2, 3)], {2: {"sequence": 2, "vars": "001210000080", "notices": [[1, [1, 2]]],
                                          "trade_taken": "key"}})
        kills = copy.deepcopy(steps)
        kills[14]["kill"], kills[15]["kill"] = steps[15]["kill"], steps[14]["kill"]
        result = replay.run(dict(fixture, steps=kills))
        self.assertTrue(result.ok, [(step.index, step.problems) for step in result.steps if step.problems])

    def test_33s_first_three_fall_in_any_order_before_the_fourth(self):
        fixture = json.loads((repo.FIXTURES / "33.json").read_text())
        steps = fixture["steps"]
        self.assertEqual(steps[13]["spawns"], [5017742])
        for order in itertools.permutations((5017737, 5017738, 5017739)):
            kills = copy.deepcopy(steps)
            for index, layout in zip((11, 12, 13), order):
                kills[index]["kill"] = [2863, layout]
            result = replay.run(dict(fixture, steps=kills))
            self.assertTrue(result.ok, (order, [(step.index, step.problems) for step in result.steps if step.problems]))


class UldahsSideQuests(unittest.TestCase):
    """Bob's Chronofoil capture 2e60b331 (2026-12-25), sixteen of Ul'dah's side quests: what his run didn't show, by the
    client's checks (IsAcceptEvent, IsAnnounce) and the Quest sheet's listeners."""

    def fixture(self, number: int) -> dict:
        return json.loads((repo.FIXTURES / f"{number}.json").read_text())

    def replays(self, fixture: dict, steps: list) -> None:
        result = replay.run(dict(fixture, steps=steps))
        self.assertTrue(result.ok, [(step.index, step.problems) for step in result.steps if step.problems])

    @staticmethod
    def line(scene: int, expect: dict, **step) -> dict:
        """A talk or an emote that plays a line and changes nothing."""
        after = {key: value for key, value in expect.items() if key != "trade_taken"}
        return dict(step, scenes=[{"scene": scene, "flags": "0x2000", "results": [0, 0]}],
                    expect=dict(after, notices=[]))

    def test_393s_objectives_work_in_either_order(self):
        # The six of the upper streets before the market's two: UI8AH counts the first objective done, and the second
        # one moves the quest on. (Transcribed, the six moved it on whether or not the two had been asked.)
        fixture = self.fixture(393)
        steps = copy.deepcopy(fixture["steps"])
        order = [0] + list(range(3, 9)) + [1, 2, 9]
        steps = [steps[index] for index in order]
        for step, variables in zip(steps[1:7], ("010000000020", "020000000060", "0300000000e0", "0400000000f0",
                                                "0500000000f4", "1600000000fc")):
            step["expect"].update(sequence=1, vars=variables)
        steps[7]["expect"].update(sequence=1, vars="1610000000fe")
        steps[8]["expect"].update(sequence=255, vars="000000000000")
        self.replays(fixture, steps)

    def test_393s_people_have_a_line_once_asked(self):
        fixture = self.fixture(393)
        steps = copy.deepcopy(fixture["steps"])
        # ACTOR7 again in sequence 1; ACTOR8 and ACTOR6 in sequence 255, whose scenes swap places there.
        again = [self.line(14, steps[1]["expect"], talk=1001914)]
        after = [self.line(23, steps[8]["expect"], talk=1003899), self.line(24, steps[8]["expect"], talk=1003902)]
        self.replays(fixture, steps[:2] + again + steps[2:9] + after + steps[9:])

    def test_167s_and_1427s_people_answer_another_emote(self):
        fixture = self.fixture(167)
        steps = copy.deepcopy(fixture["steps"])
        self.assertEqual(steps[2]["emote"], [41, 1007621])
        self.replays(fixture, steps[:2] + [self.line(4, steps[1]["expect"], emote=[5, 1007621])] + steps[2:3]
                     + [self.line(19, steps[2]["expect"], emote=[5, 1001698])] + steps[3:])
        fixture = self.fixture(1427)
        steps = copy.deepcopy(fixture["steps"])
        self.assertEqual(steps[6]["emote"], [11, 1007798])
        self.replays(fixture, steps[:2] + [self.line(5, steps[1]["expect"], talk=1001697)] + steps[2:6]
                     + [self.line(15, steps[5]["expect"], emote=[5, 1007798]),
                        self.line(18, steps[5]["expect"], talk=1007801)] + steps[6:])

    def test_4779_leaves_the_player_where_its_cutscene_was(self):
        # Retail's ActorSetPos: 1.0 from POPRANGE0 (Level 9910589: -421.66, -31.19, 51.08, facing -0.052). The fixture
        # had a FATE enemy's, 100 yalms away, before `quest_events` took only the player's own.
        step = self.fixture(4779)["steps"][1]
        x, _, z, rotation = step["arrivals"][0]
        self.assertLess(math.dist((x, z), (-421.656, 51.078)), 1.01)
        self.assertAlmostEqual(rotation, -0.052, places=3)


class EastShroudSideQuests(unittest.TestCase):
    """Bob's Chronofoil capture c55dbc93 (2026-12-26), thirteen of the East Shroud's side quests: what his run didn't
    show, by the client's checks (IsAcceptEvent, IsTodoChecked, GetEventItems) and the Quest sheet's listeners."""

    fixture = UldahsSideQuests.fixture
    replays = UldahsSideQuests.replays
    line = staticmethod(UldahsSideQuests.line)

    def in_every_order(self, number: int, groups: list[list[int]], states, final: dict) -> None:
        """The fixture's step groups (one for each object) in every order: after each group but the last, the variables
        `states` gives for the groups done; after the last, `final`. A group's first steps change nothing."""
        fixture = self.fixture(number)
        first, last = min(sum(groups, [])), max(sum(groups, []))
        notice = fixture["steps"][last]["expect"]["notices"][0]
        for order in itertools.permutations(range(len(groups))):
            steps = copy.deepcopy(fixture["steps"])
            before = {key: value for key, value in steps[first - 1]["expect"].items() if key != "trade_taken"}
            middle = []
            for done in range(1, len(order) + 1):
                group = [copy.deepcopy(fixture["steps"][index]) for index in groups[order[done - 1]]]
                for step in group[:-1]:
                    step["expect"] = dict(before, notices=[])
                before = dict(before, vars=states(order[:done])) if done < len(order) else final
                taken = {key: value for key, value in group[-1]["expect"].items() if key == "trade_taken"}
                group[-1]["expect"] = dict(before, notices=[[notice[0], [done] + notice[1][1:]]], **taken)
                middle += group
            self.replays(fixture, steps[:first] + middle + steps[last + 1:])

    @staticmethod
    def packed(ah=0, al=0, bh=0, bl=0, ch=0, flags=()) -> str:
        return f"{ah:x}{al:x}{bh:x}{bl:x}{ch:x}00000{sum(0x80 >> flag for flag in flags):02x}"

    def test_the_objects_work_in_any_order(self):
        # Each group is an object's steps, in the order of the script's EOBJECTs.
        def own_counts(held):
            return lambda done: self.packed(ah=len(done), al=int(0 in done), bh=int(1 in done), bl=int(2 in done),
                                            ch=len(done) if held else 0, flags=done)

        self.in_every_order(713, [[5, 6], [3, 4], [1, 2]], own_counts(False),
                            {"sequence": 255, "vars": "000000000000"})
        self.in_every_order(723, [[2], [1], [3]], own_counts(True), {"sequence": 255, "vars": "003000000000"})
        self.in_every_order(970, [[4], [2], [3]], own_counts(True), {"sequence": 255, "vars": "003000000000"})
        # ITEM0 from the first and ITEM1 from the other three.
        self.in_every_order(716, [[3], [4], [1], [2]],
                            lambda done: self.packed(al=len(done), bh=int(0 in done),
                                                     bl=len([one for one in done if one]), flags=done),
                            {"sequence": 2, "vars": "001300000000"})

    def test_722s_objectives_work_in_either_order(self):
        # The two boars before the other thicket's one: UI8AH and the thicket's flag come with its last kill, and the
        # second objective done moves the quest on.
        fixture = self.fixture(722)
        steps = [copy.deepcopy(fixture["steps"][index]) for index in (0, 3, 4, 5, 1, 2, 6)]
        for step, sequence, variables in zip(steps[1:6], (1, 1, 1, 1, 255), (
                "000000000000", "010000000000", "120000000080", "120000000080", "000000000000")):
            step["expect"].update(sequence=sequence, vars=variables)
        self.replays(fixture, steps)

    def test_a_thicket_searched_again_brings_out_who_s_gone(self):
        # One boar fell and the player did (the other left): the count stays, and the thicket still answers.
        fixture = self.fixture(722)
        steps = copy.deepcopy(fixture["steps"])
        again = dict(copy.deepcopy(steps[3]), expect=dict(steps[4]["expect"], notices=[]))
        self.replays(fixture, steps[:5] + [again] + steps[5:])

    def test_745s_bottle_needs_a_weakened_one(self):
        fixture = self.fixture(745)
        steps = fixture["steps"]
        uses = [bool(step.get("refused")) for step in steps if "event_item" in step]
        self.assertEqual(uses, [True, False, True, False, True, False])
        self.assertTrue(all("layout" not in step for step in steps if "event_item" in step))
        # The three that worked, one after another.
        self.replays(fixture, [step for step in steps if not step.get("refused")])

    def test_an_item_used_on_a_battle_npc_names_its_kind(self):
        """The enemy's actor ID is that run's alone: until 745 it was kept as the step's layout, with a todo."""
        def event(kind, **data):
            return chronofoil_quest.Event(1.0, 152, kind, data)

        flow = [event("start", actor=1074153029, type=8, flags=0, arg=2000597, base=2264),
                event("log", message=515, params=[]), event("finish")]
        step, = fixtures.build_from_chronofoil(745, flow, {"script": "GaiUsa403_00745", "params": []}, {})["steps"]
        self.assertEqual(step["event_item"], [2000597, 2264])
        self.assertTrue(step["refused"])
        self.assertNotIn("layout", step)

    def test_720s_and_712s_other_scenes(self):
        fixture = self.fixture(720)
        steps = copy.deepcopy(fixture["steps"])
        out = steps[:1]
        for index, (talk, wrong) in enumerate(((2, 4), (5, 7), (8, 10))):
            state = steps[index]["expect"]
            out += [self.line(talk, state, talk=1006190), self.line(wrong, state, emote=[5, 1006190]),
                    steps[index + 1]]
        self.replays(fixture, out)
        # A talk to one of 712's three opens its own scene, until the meat is there.
        fixture = self.fixture(712)
        steps = copy.deepcopy(fixture["steps"])
        opens = self.line(4, steps[0]["expect"], talk=2000721)
        opens["scenes"][0]["flags"] = "0x2001"
        done = {"talk": 2000720, "scenes": [], "expect": dict(steps[1]["expect"], notices=[])}
        self.replays(fixture, steps[:1] + [opens, steps[1], done] + steps[2:])


class SouthShroudSideQuests(unittest.TestCase):
    """Bob's Chronofoil capture 7f31fa4c (2026-12-26), twenty of the South Shroud's side quests: what his run didn't show,
    by the client's checks (IsAcceptEvent, IsTodoChecked, GetEventItems) and the Quest sheet's listeners."""

    fixture = UldahsSideQuests.fixture
    replays = UldahsSideQuests.replays
    line = staticmethod(UldahsSideQuests.line)

    def in_every_order(self, number: int, groups: list[list[int]], counts: list[tuple[int, bool]], held=None,
                       notices: bool = False, orders: int = 40) -> None:
        """The fixture's step groups, one for each object (EOBJECT0 first) in every order (or `orders` of them, evenly):
        each sets its own count (`counts`: byte, high nibble) and BitFlag8, UI8AH counts them and `held` (a nibble) the
        key items; the last moves the quest on as the fixture's last did. A group's first steps change nothing.
        `notices`: each has a notice of its own; otherwise the n-th done has n."""
        fixture = self.fixture(number)
        first, last = min(sum(groups, [])), max(sum(groups, []))
        final = fixture["steps"][last]["expect"]
        permutations = list(itertools.permutations(range(len(groups))))
        for order in permutations[::max(1, len(permutations) // orders)]:
            steps = copy.deepcopy(fixture["steps"])
            before = {key: value for key, value in steps[first - 1]["expect"].items() if key != "trade_taken"}
            middle = []
            for done in range(1, len(order) + 1):
                group = [copy.deepcopy(fixture["steps"][index]) for index in groups[order[done - 1]]]
                for step in group[:-1]:
                    step["expect"] = dict(before, notices=[])
                own = group[-1]["expect"]["notices"]
                if done < len(order):
                    variables = bytearray(6)
                    for one in order[:done]:
                        byte, high = counts[one]
                        variables[byte] |= 0x10 if high else 1
                        variables[5] |= 0x80 >> one
                    variables[0] |= done << 4
                    if held:
                        variables[held[0]] |= done << (4 if held[1] else 0)
                    before = {"sequence": before["sequence"], "vars": variables.hex()}
                else:
                    before = {"sequence": final["sequence"], "vars": final["vars"]}
                shown = own if notices else [[own[0][0], [done] + own[0][1][1:]]]
                group[-1]["expect"] = dict(before, notices=shown)
                middle += group
            self.replays(fixture, steps[:first] + middle + steps[last + 1:])

    def test_the_objects_work_in_any_order(self):
        al, bh, bl = (0, False), (1, True), (1, False)
        self.in_every_order(766, [[3, 4], [5, 6], [1, 2]], [al, bh, bl])
        self.in_every_order(742, [[1, 2], [3, 4]], [al, bh])
        self.in_every_order(739, [[1], [2]], [al, bh], notices=True)
        self.in_every_order(818, [[1], [2], [3]], [al, bh, bl], held=(2, True))
        # An enemy's fall is the count of 768's second, fourth and sixth.
        self.in_every_order(768, [[3], [4, 5], [6], [7, 8], [2], [9, 10]],
                            [al, (2, True), bh, (2, False), bl, (3, True)], held=(3, False))
        self.in_every_order(731, [[6], [2], [3], [1], [4], [5], [7], [8]],
                            [al, bh, bl, (2, True), (2, False), (3, True), (3, False), (4, True)], held=(4, False))

    def test_732s_cases_and_773s_plants_in_any_order(self):
        # ITEM0's are thrown away one by one (UI8CH, three to begin with); 773's three key items are held in UI8CH, UI8CL
        # and UI8DH.
        for number, own in ((732, {}), (773, {0: (2, 0x10), 1: (2, 1), 2: (3, 0x10)})):
            fixture = self.fixture(number)
            by_object = {step["what"]: step for step in fixture["steps"][1:4]}
            for order in itertools.permutations(range(3)):
                steps = copy.deepcopy(fixture["steps"])
                for done, one in enumerate(order, 1):
                    step = copy.deepcopy(by_object[f"EOBJECT{one}"])
                    notice = [[0, [done, 3]]] if number == 732 else step["expect"]["notices"]
                    if done == 3:
                        step["expect"] = dict(fixture["steps"][3]["expect"], notices=notice)
                    else:
                        variables = bytearray(6)
                        for each in order[:done]:
                            byte, bit = ((0, 1), (1, 0x10), (1, 1))[each]
                            variables[byte] |= bit
                            variables[5] |= 0x80 >> each
                            if own:
                                variables[own[each][0]] |= own[each][1]
                        variables[0] |= done << 4
                        if not own:
                            variables[2] = (3 - done) << 4
                        step["expect"] = {"sequence": 1, "vars": variables.hex(), "notices": notice}
                    steps[done] = step
                self.replays(fixture, steps)

    def test_kinds_fall_in_any_order(self):
        fixture = self.fixture(770)
        own = {84: (0, 1), 87: (1, 0x10), 86: (1, 1)}
        for order in itertools.permutations(fixture["steps"][1:4]):
            steps, variables = copy.deepcopy(fixture["steps"]), bytearray(6)
            for done, step in enumerate(order, 1):
                byte, bit = own[step["kill"][0]]
                variables[byte] |= bit
                variables[0] = (variables[0] & 0xF) | done << 4
                steps[done] = dict(step, expect={"sequence": 1, "vars": variables.hex(),
                                                 "notices": step["expect"]["notices"]})
            steps[3]["expect"].update(sequence=255, vars="000000000000")
            self.replays(fixture, steps)
        # 728's two kedtraps before its four does.
        fixture = self.fixture(728)
        steps = [copy.deepcopy(fixture["steps"][index]) for index in (0, 5, 6, 1, 2, 3, 4, 7, 8, 9, 10)]
        for step, sequence, variables in zip(steps[1:7], (1, 1, 1, 1, 1, 2), (
                "000010000000", "100020000000", "100120000000", "100220000000", "100320000000", "004200000000")):
            step["expect"].update(sequence=sequence, vars=variables)
        self.replays(fixture, steps)

    def test_817s_trader_waits_for_both(self):
        fixture = self.fixture(817)
        steps = copy.deepcopy(fixture["steps"])
        early = self.line(3, steps[2]["expect"], talk=1006284)
        early["scenes"][0]["flags"] = "0x2001"
        again = dict(copy.deepcopy(steps[1]), expect=dict(steps[2]["expect"], notices=[]))
        done = {"range": 4292885, "scenes": [], "expect": dict(steps[3]["expect"], notices=[])}
        after = self.line(11, steps[4]["expect"], talk=1006284)
        self.replays(fixture, steps[:3] + [early, again, steps[3], done, steps[4], after] + steps[5:])

    def test_the_other_scenes(self):
        fixture = self.fixture(1011)
        steps = copy.deepcopy(fixture["steps"])
        self.replays(fixture, steps[:1] + [self.line(5, steps[0]["expect"], talk=1006587),
                                           self.line(4, steps[0]["expect"], emote=[5, 1006587])] + steps[1:])
        # Talking to what a key item is for opens the key items.
        for number, scene, base in ((769, 2, 2002278), (732, 4, 2001943)):
            fixture = self.fixture(number)
            steps = copy.deepcopy(fixture["steps"])
            opens = self.line(scene, steps[0]["expect"], talk=base)
            opens["scenes"][0]["flags"] = "0x2001"
            self.replays(fixture, steps[:1] + [opens] + steps[1:])


class ClassesJoined(unittest.TestCase):
    """Bob's Chronofoil capture 811cb228 (2026-12-26): ten classes joined (So You Want to Be a..., then Way of the...),
    Strangers in the Wood (5490) and Out of the Blue (3192). What his run didn't show, by the client's scripts."""

    fixture = UldahsSideQuests.fixture
    replays = UldahsSideQuests.replays
    line = staticmethod(UldahsSideQuests.line)
    ASKED = (183, 181, 180, 179, 1134, 191, 193, 192, 187, 189)
    JOINED = (344, 131, 132, 310, 1107, 271, 3, 597, 608, 534)

    def test_asked_and_told_no(self):
        # Never accepted, so a no leaves nothing behind: no quest, no variables.
        for number in self.ASKED:
            fixture = self.fixture(number)
            yes = fixture["steps"][0]
            for results in ([0, 0, 0], [0, 0], [2, 0, 0]):
                no = dict(copy.deepcopy(yes), expect={"accepted": False, "notices": []})
                no["scenes"][-1]["results"] = results
                self.replays(fixture, [no, yes])

    def test_the_guildmaster_told_no_and_the_reward_window_closed(self):
        # A no before the window: retail's 344 came back with error code 50 and two zeros, and nothing changed. The
        # window closed comes back as its four values, zeros (414, 680, 840, 960): UI8A 0x11.
        for number in self.JOINED:
            fixture = self.fixture(number)
            steps = copy.deepcopy(fixture["steps"])
            joined, before = steps[-1], steps[-2]["expect"]
            no, cancelled, closed = (copy.deepcopy(joined) for _ in range(3))
            no["scenes"][-1]["results"] = [0, 0]
            no["expect"] = dict(before, notices=[])
            cancelled["scenes"][-1].update(results=[0, 0], error=50)
            cancelled["expect"] = dict(before, notices=[])
            closed["scenes"][-1]["results"] = [0, 0, 0, 0]
            closed["expect"] = dict(before, vars="110000000000", notices=[])
            self.replays(fixture, steps[:-1] + [no, cancelled, closed, joined])

    def test_what_the_others_say(self):
        fixture = self.fixture(5490)
        p, steps = fixture["params"], fixture["steps"]
        said = {0: [(4, "ACTOR0")], 1: [(6, "ACTOR2"), (7, "ACTOR3")], 2: [(10, "ACTOR4"), (11, "ACTOR2")],
                3: [(12, "ACTOR3"), (16, "ACTOR4"), (17, "ACTOR2")], 4: [(19, "ACTOR2"), (20, "ACTOR5")]}
        told = []
        for index, step in enumerate(steps):
            told.append(step)
            told += [self.line(scene, step["expect"], talk=p[actor]) for scene, actor in said.get(index, [])]
            if index == 3:  # another emote than the one it waits for
                told.append(self.line(15, step["expect"], emote=[5, p["ACTOR3"]]))
        self.replays(fixture, told)
        fixture = self.fixture(3192)
        p, steps = fixture["params"], fixture["steps"]
        told = [self.line(scene, steps[-2]["expect"], talk=p[actor])
                for scene, actor in ((10, "ACTOR7"), (11, "ACTOR8"), (12, "ACTOR9"))]
        self.replays(fixture, steps[:-1] + told + steps[-1:])

    def test_transcribed_so(self):
        """What the transcriber got wrong for them: the guildmaster told no and then yes was a quest never completed (344),
        a no was a reward window closed, and a move within the zone went to the one spot retail's draw had given."""
        dump = {"quest_id": QUEST, "script": "SubTst001_09999", "name": "Test",
                "params": [{"name": "ACTOR0", "value": 1001}, {"name": "ACTOR1", "value": 1002},
                           {"name": "POPRANGE0", "value": 501}, {"name": "EVENTACTION0", "value": 68},
                           {"name": "EOBJECT0", "value": 2001}]}
        still = {"sequence": 255, "vars": "000000000000", "notices": []}

        def asked(results, expect, **more):
            return {"talk": 1002, "what": "ACTOR1",
                    "scenes": [dict({"scene": 3, "flags": "0x2000", "results": results}, **more)], "expect": expect}
        fixture = {"quest": QUEST, "script": "SubTst001_09999", "params": {p["name"]: p["value"] for p in dump["params"]},
                   "steps": [
                       {"talk": 1001, "what": "ACTOR0",
                        "scenes": [{"scene": 0, "flags": "0x2000", "results": [1, 0, 0]}],
                        "expect": {"sequence": 1, "vars": "000000000000", "notices": []}},
                       {"talk": 2001, "what": "EOBJECT0", "territory": 148, "scenes": [
                           {"scene": 1, "flags": "0x2000", "results": [0, 0], "bar": 68},
                           {"scene": 2, "flags": "0x2000", "results": [0, 0]}],
                        "effects": [{"zone": 148}], "arrivals": [[1.0, 2.0, 3.0, 0.5]], "expect": still},
                       asked([0, 0], still, error=50),
                       asked([1, 0, 0, 0], {"completed": True, "notices": []})]}
        text = transcribe.Transcript(dump, [("test", fixture)]).write("a made-up capture")
        self.assertIn("player:finish_quest(EVENT_ID, chosen)", text)
        self.assertIn("if #results > 2 and", text)
        self.assertIn("player:move_to_pop_range(POPRANGE0, true)", text)
        self.assertIn("player:event_action(EVENTACTION0)", text)
        self.assertNotIn("change_territory(", text)
        # Two pop ranges and one move: which it is can't be told, so the spot stays.
        dump["params"].append({"name": "POPRANGE1", "value": 502})
        text = transcribe.Transcript(dump, [("test", fixture)]).write("a made-up capture")
        self.assertNotIn("move_to_pop_range", text)
        # Completed at once, never accepted: nothing to mark.
        at_once = dict(fixture, steps=[{"talk": 1001, "what": "ACTOR0", "scenes": [
            {"scene": 0, "flags": "0x2000", "results": [1, 0, 0]}], "expect": {"completed": True, "notices": []}}])
        self.assertNotIn("REWARD_CLOSED", transcribe.Transcript(dump, [("test", at_once)]).write("a made-up capture"))


class SamuraiAndRedMageJoined(unittest.TestCase):
    """Bob's Chronofoil capture 5f05f877 (2026-12-27): Samurai and Red Mage joined (2559, 2576) and their second quests
    with their battles (2560, 2577), the first hunts of the Lancer and the Archer (218, 219) and Blue Leading the Blue
    (3193). What his run didn't show, by the client's scripts and retail's rules."""

    fixture = UldahsSideQuests.fixture
    replays = UldahsSideQuests.replays
    line = staticmethod(UldahsSideQuests.line)

    def test_the_first_hunts_in_any_order(self):
        # (Transcribed, each kill was one step of the one order Bob's went in, and only the first ever counted.)
        for number in (218, 219):
            fixture = self.fixture(number)
            p, steps = fixture["params"], copy.deepcopy(fixture["steps"])
            kinds = {p["ENEMY0"]: 0, p["ENEMY1"]: 1, p["ENEMY2"]: 2}
            for order in ([0, 1, 2] * 3, [2, 2, 2, 1, 1, 1, 0, 0, 0], [1, 0, 0, 2, 0, 1, 2, 2, 1]):
                counts, done, kills = [0, 0, 0], 0, []
                for at, kind in enumerate(order):
                    counts[kind] += 1
                    done += counts[kind] == 3
                    base = next(base for base, which in kinds.items() if which == kind)
                    last = at == len(order) - 1
                    variables = "000000000000" if last else "%02x%02x00000000" % (
                        done << 4 | counts[0], counts[1] << 4 | counts[2])
                    kills.append({"kill": [base, 1], "name": base,
                                  "expect": {"sequence": 255 if last else 1, "vars": variables,
                                             "notices": [[kind, [counts[kind], 3]]]}})
                self.replays(fixture, steps[:1] + kills + steps[-1:])
            # A fourth of a kind counts for nothing.
            three = [dict(kill, expect=dict(kill["expect"])) for kill in kills[:0]]
            for n in (1, 2, 3):
                three.append({"kill": [p["ENEMY0"], 1], "name": p["ENEMY0"], "expect": {
                    "sequence": 1, "vars": "%02x0000000000" % (n if n < 3 else 0x13), "notices": [[0, [n, 3]]]}})
            fourth = {"kill": [p["ENEMY0"], 1], "name": p["ENEMY0"],
                      "expect": {"sequence": 1, "vars": "130000000000", "notices": []}}
            self.replays(fixture, steps[:1] + three + [fourth])

    def test_what_they_say_before_the_spell(self):
        fixture = self.fixture(3193)
        p, steps = fixture["params"], fixture["steps"]
        told = [self.line(scene, steps[0]["expect"], talk=p[actor]) for scene, actor in ((7, "ACTOR0"), (5, "ACTOR2"))]
        self.replays(fixture, steps[:1] + told + steps[1:])

    def test_told_no(self):
        # The battles' own question and Musosai's after his (a scene the client cancels, error code 50), and X'rhun's
        # before the soul crystal: nothing changes, and the same again with a yes goes on.
        for number, index in ((2560, 1), (2560, -2), (2577, 2), (2576, -1), (2559, -1)):
            fixture = self.fixture(number)
            steps = copy.deepcopy(fixture["steps"])
            index %= len(steps)
            no = copy.deepcopy(steps[index])
            no["scenes"] = no["scenes"][:1]
            no["scenes"][0].update(results=[0, 0], error=50)
            for key in [key for key in no if key not in ("talk", "layout", "what", "scenes", "territory")]:
                no.pop(key)
            no["expect"] = dict(steps[index - 1]["expect"], notices=[])
            self.replays(fixture, steps[:index] + [no] + steps[index:])

    def test_several_kinds_transcribed(self):
        fixture = self.fixture(219)
        dump = {"quest_id": 219, "script": fixture["script"], "name": "Test",
                "params": [{"name": k, "value": v} for k, v in fixture["params"].items()]}
        kinds = transcribe.Transcript(dump, [("test", fixture)]).kill_kinds()
        self.assertEqual([(kind["key"], kind["counter"], kind["needed"], kind["notice"]) for kind in kinds[0]["kinds"]],
                         [("ENEMY1", (1, True), 3, 1), ("ENEMY0", (0, False), 3, 0), ("ENEMY2", (1, False), 3, 2)])
        self.assertEqual(kinds[0]["done"], (0, True))
        # One counter for all of them isn't that (21's is `kill_groups`' or its own).
        text = transcribe.Transcript(dump, [("test", fixture)]).write("a made-up capture")
        self.assertIn("[ENEMY1] = { needed = 3, byte = 1, high = true, notice = 1 }", text)
        self.assertNotIn("elseif sequence == 1 and base_id == ENEMY0", text)


class RogueJoined(unittest.TestCase):
    """Bob's Chronofoil capture e0ec7ded (2026-12-27): the Rogue joined (101, 102) and its first hunt (104), the
    Marauder's and the Thaumaturge's (312, 346), and Axe in the Stone (313) and its battle (25) a second time."""

    fixture = UldahsSideQuests.fixture
    replays = UldahsSideQuests.replays
    line = staticmethod(UldahsSideQuests.line)

    def test_the_first_hunts_in_any_order(self):
        # Where each kind is counted (the client's IsTodoChecked): UI8A's low nibble, UI8B's high and low.
        for number, places in ((312, (0, 1, 2)), (346, (0, 1, 2)), (104, (2, 0, 1))):
            fixture = self.fixture(number)
            p, steps = fixture["params"], fixture["steps"]
            for order in ([0, 1, 2] * 3, [2, 2, 2, 1, 1, 1, 0, 0, 0], [1, 0, 0, 2, 0, 1, 2, 2, 1]):
                counts, at_place, done, kills = [0, 0, 0], [0, 0, 0], 0, []
                for at, kind in enumerate(order):
                    counts[kind] += 1
                    at_place[places[kind]] = counts[kind]
                    done += counts[kind] == 3
                    last = at == len(order) - 1
                    base = p[f"ENEMY{kind}"]
                    variables = "%02x%02x00000000" % (done << 4 | at_place[0], at_place[1] << 4 | at_place[2])
                    kills.append({"kill": [base, 1], "name": base, "expect": {
                        "sequence": 255 if last else 1, "vars": "0" * 12 if last else variables,
                        "notices": [[kind, [counts[kind], 3]]]}})
                self.replays(fixture, steps[:1] + kills + steps[-1:])

    def test_told_no(self):
        # The receptionist's first question, his ride in to the guild, and Jacke's reward window closed.
        for number, index, results in ((101, 0, [0, 0]), (102, 1, [0, 0])):
            fixture = self.fixture(number)
            steps = copy.deepcopy(fixture["steps"])
            no = {key: copy.deepcopy(value) for key, value in steps[index].items()
                  if key in ("talk", "layout", "what", "scenes")}
            no["scenes"][0]["results"] = results
            no["expect"] = dict(steps[index - 1]["expect"], notices=[]) if index else {"accepted": False, "notices": []}
            self.replays(fixture, steps[:index] + [no] + steps[index:])

    def test_the_rocks_talked_to(self):
        fixture = self.fixture(313)
        steps = fixture["steps"]
        at = next(i for i, step in enumerate(steps) if step.get("expect", {}).get("sequence") == 3)
        told = [self.line(scene, steps[at]["expect"], talk=base) for scene, base in
                ((16, 1002108), (8, 2001480), (10, 2001481), (12, 2001482))]
        for step in told[1:]:
            step["scenes"][0]["flags"] = "0x2001"
        self.replays(fixture, steps[:at + 1] + told + steps[at + 1:])

    def test_when_enemies_count_as_down(self):
        # 25's win came 0.4 s after the last fall in its second run, as an earlier body went, and 1.8 s after in its
        # first (2 s after the last fall: 1.6 s late); its waves with the 2nd, 5th and 10th Defeated. 45's second wave
        # with the 4th, a 5th at 0 by then; 161's with the 2nd, 5th and 9th; 157's archers' end with their 4th, though
        # a body had gone before with all four at 0.
        from questkit import battle_sim
        for name, sequences in (("25", (4, 5, 6, 7)), ("25-e0ec7ded", (4, 5, 6, 7)), ("45-dags", (3,)), ("45", (3,)),
                                ("161", (3, 4, 5)), ("157-lost", (20, 25)), ("21", (3, 7)), ("35-0cafbf61", (6,)),
                                ("64-da424662", (5,)), ("75", (5,)), ("50", (7,))):
            result = battle_sim.simulate(json.loads((battle_sim.BATTLES / f"{name}.json").read_text()))
            self.assertEqual(result.problems, [], name)
            off = {value: script - retail for kind, value, retail, script in result.matched if kind == "sequence"}
            for sequence in sequences:
                self.assertLess(abs(off[sequence]), 0.2, (name, sequence))

    def test_whom_the_allies_go_for(self):
        # Retail's SetTargets of both runs, in order.
        from questkit import battle_sim
        for name, conjurers in (("25", [4107432, 4107370, 4107372, 4107433, 4107420, 4107435, 4107437, 4107427]),
                                ("25-e0ec7ded", [4107432, 4107370, 4107433, 4107420, 4107419, 4107435, 4107437,
                                                 4107427])):
            result = battle_sim.simulate(json.loads((battle_sim.BATTLES / f"{name}.json").read_text()))
            sent = {who: [args[1] for _, called, args in result.calls if called == "set_hate" and args[0] == who]
                    for who in (4107368, 4107369)}
            self.assertEqual(sent[4107368], conjurers, name)
            self.assertEqual(sent[4107369], [4107434, 4107435, 4107437, 4107427], name)


class CraftersJoined(unittest.TestCase):
    """Bob's Chronofoil capture df31880a (2026-12-27), another character: the Pugilist and the crafters joined, their
    first hand-ins, and quest battles 157 and 161 seen again."""

    fixture = UldahsSideQuests.fixture
    replays = UldahsSideQuests.replays

    def test_the_pugilists_hunt_in_any_order(self):
        fixture = self.fixture(553)
        p, steps = fixture["params"], fixture["steps"]
        for order in ([0, 1, 2] * 3, [2, 2, 2, 1, 1, 1, 0, 0, 0], [1, 0, 0, 2, 0, 1, 2, 2, 1]):
            counts, done, kills = [0, 0, 0], 0, []
            for at, kind in enumerate(order):
                counts[kind] += 1
                done += counts[kind] == 3
                last = at == len(order) - 1
                base = p[f"ENEMY{kind}"]
                variables = "%02x%02x00000000" % (done << 4 | counts[0], counts[1] << 4 | counts[2])
                kills.append({"kill": [base, 1], "name": base, "expect": {
                    "sequence": 255 if last else 1, "vars": "0" * 12 if last else variables,
                    "notices": [[kind, [counts[kind], 3]]]}})
            self.replays(fixture, steps[:1] + kills + steps[-1:])

    def test_what_was_handed_in_is_taken(self):
        # From the bags, as the reward's scene is done with; nothing while the trade or the reward window is closed.
        for number in (205, 209, 292, 274, 577, 208, 1108, 254, 610, 535, 599):
            fixture = self.fixture(number)
            steps = copy.deepcopy(fixture["steps"])
            self.assertEqual(steps[-1]["expect"]["trade_taken"], "bags", number)
            closed = copy.deepcopy(steps[-1])
            closed["scenes"] = closed["scenes"][:1]
            closed["scenes"][0]["results"] = [0, 0]
            closed["expect"] = dict(steps[-2]["expect"], notices=[])
            self.replays(fixture, steps[:-1] + [closed] + steps[-1:])

    def test_a_trade_not_taken_is_found(self):
        # Until 2026-12-27 eight scripts of the 235 with a trade told the client it was taken. Replay says so now,
        # and when a script says it where retail didn't.
        from questkit import replay
        fixture = self.fixture(205)
        self.assertTrue(replay.run(fixture).ok)
        for wrong in ("key", None):
            changed = copy.deepcopy(fixture)
            changed["steps"][-1]["expect"]["trade_taken"] = wrong
            problems = [problem for step in replay.run(changed).steps for problem in step.problems]
            self.assertIn("took a trade's bags items", str(problems))

    def test_the_battles_from_the_other_character(self):
        # 157: Beroald turns on Musosai at a tenth of his health, not after his first 9507 (this run had two); 161: the
        # third wave's end waits for everyone, and the line for 80 of both manas.
        from questkit import battle_sim
        for name, sequences in (("157-df31880a", (25, 26, 27, 28)), ("157", (27, 28)), ("161-df31880a", (3, 4, 5, 8)),
                                ("161", (5, 8)), ("157-60bb0f75", (25, 26, 27, 28)),
                                ("161-60bb0f75", (3, 4, 5, 8)), ("161-60bb0f75-lost", (3, 4))):
            result = battle_sim.simulate(json.loads((battle_sim.BATTLES / f"{name}.json").read_text()))
            self.assertEqual(result.problems, [], name)
            matched = {(kind, value): script - retail for kind, value, retail, script in result.matched}
            for sequence in sequences:
                self.assertLess(abs(matched["sequence", sequence]), 0.6, (name, sequence))
            if name in ("161-df31880a", "161-60bb0f75"):
                self.assertLess(abs(matched["talk", 94]), 0.6)


class ClassBattlesOfTheCrystals(unittest.TestCase):
    """Master Musosai and The Crimson Duelist (quest battles 157 and 161) where Bob's runs of 2026-12-27 (capture
    5f05f877) didn't go, by the rules read from them."""

    def run_with(self, name, change):
        from questkit import battle_sim
        fixture = json.loads((battle_sim.BATTLES / f"{name}.json").read_text())
        change(fixture)
        return battle_sim.simulate(fixture)

    @staticmethod
    def said(result, name, at=0):
        return [(t, args[at]) for t, called, args in result.calls if called == name]

    def talks(self, result):
        return {args[2]: t for t, called, args in result.calls if called == "battle_talk"}

    def test_a_ways_points_are_by_place(self):
        from lupa.lua54 import LuaRuntime
        from questkit.battle_sim import point_problems

        lua = LuaRuntime()
        for way, problems in (("{ { 1, 2, 3 }, { 4, 5, 6, true } }", 0), ("{ { x = 1, y = 2, z = 3 } }", 1), ("{}", 1)):
            calls = [(0.0, "sweep_bnpc_path", [7, dict(lua.eval(way).items()), 6.0])]
            self.assertEqual(len(point_problems(calls)), problems, way)
        self.assertEqual(point_problems(self.run_with("161", lambda fixture: None).calls), [])

    def test_musosais_words_go_by_the_kind_of_iaijutsu(self):
        def tenka_first(fixture):
            fixture["player_actions"] = [[20.0, 7488], [26.0, 7488], [32.0, 7487], [38.0, 7489]]
        result = self.run_with("157", tenka_first)
        talks = self.talks(result)
        self.assertLess(talks[111], talks[112])
        self.assertLess(talks[112], talks[110])
        sequences = [args for _, args in self.said(result, "set_sequence")]
        self.assertEqual(sequences[1:6], [2, 3, 4, 5, 9])

    def test_beroalds_sanguine_blade_waits_for_sixty_percent(self):
        def whole(fixture):
            fixture["npcs"]["6984416"]["hp"] = [[0, 100.0]]
        result = self.run_with("157", whole)
        used = [args[1] for _, called, args in result.calls if called == "use_action" and args[0] == 6984416]
        self.assertIn(9503, used)
        self.assertNotIn(9507, used)
        self.assertNotIn(124, self.talks(result))

    def test_a_sanguine_blade_puts_his_round_off(self):
        # The director stops his timeline's clock for 4.6 s with each 9507 and never with a 9503 (four pulls; until
        # 2026-12-27 it held what came due instead, which moved nothing after it.)
        result = self.run_with("157", lambda fixture: None)
        blades = [t for t, called, args in result.calls if called == "use_action" and args[:2] == [6984416, 9507]]
        delays = [(t, args) for t, args in ((t, args) for t, called, args in result.calls if called == "delay_timeline")]
        self.assertTrue(blades)
        self.assertEqual([args for _, args in delays], [[6984416, 4.6]] * len(blades))
        for blade, (at, _) in zip(blades, delays):
            self.assertLess(abs(at - blade), 1.0)

    def test_xrhuns_words_on_the_mana(self):
        def mana(fixture):
            fixture["gauge"] = [[0.0, {"white_mana": 0, "black_mana": 0}], [12.0, {"white_mana": 40, "black_mana": 9}],
                                [30.0, {"white_mana": 82, "black_mana": 80}],
                                [100.0, {"white_mana": 60, "black_mana": 60}], [130.0, {"white_mana": 10, "black_mana": 45}]]
            fixture["player_actions"] = [[40.0, 7527], [60.0, 7527]]
        talks = self.talks(self.run_with("161", mana))
        self.assertEqual(talks[91], 12.0)
        self.assertEqual(talks[90], 30.0)
        self.assertAlmostEqual(talks[92], 41.0, delta=0.5)
        self.assertEqual(talks[95], 130.0)
        self.assertNotIn(94, talks)
        self.assertNotIn(96, talks)

    def test_the_bend_is_where_the_three_wait(self):
        # You in the valley and never at its bend: they stand, and so does he.
        def stays(fixture):
            fixture["positions"]["player"] = [[0.0, -535.03, -17.41, 52.24]]
        result = self.run_with("161", stays)
        self.assertNotIn(7, [args for _, args in self.said(result, "set_sequence")])
        self.assertFalse([t for t, args in self.said(result, "set_hate") if args == 6794185])

    def test_xrhuns_fall_loses_it(self):
        def falls(fixture):
            fixture["npcs"]["6794090"]["death"] = 30.0
        result = self.run_with("161", falls)
        self.assertIn(97, self.talks(result))
        self.assertIn(0xFE, [args for _, args in self.said(result, "set_sequence")])
        self.assertTrue(any(called == "fail_quest_battle" for _, called, _ in result.calls))


class WayOfTheThaumaturge(unittest.TestCase):
    """Bob's Chronofoil capture ec09c9e2 (2026-12-09): retail's run of 345 mixed its three kinds of enemy, and the
    transcription wrote that one order. The script counts each kind as 253 (Way of the Gladiator) does."""

    def test_the_kinds_fall_in_any_order(self):
        fixture = json.loads((repo.FIXTURES / "345.json").read_text())
        steps = copy.deepcopy(fixture["steps"])
        kills = [index for index, step in enumerate(steps) if "kill" in step]
        self.assertEqual(len(kills), 9)
        # ENEMY2's three first, then ENEMY1's, then ENEMY0's: UI8BL, UI8BH, UI8AL, and UI8AH the kinds done.
        order = [(205, 3, "0001", 3), (205, 3, "0002", 3), (205, 3, "1003", 3),
                 (385, 2, "1013", 2), (385, 2, "1023", 2), (385, 2, "2033", 2),
                 (351, 1, "2133", 1), (351, 1, "2233", 1), (351, 1, None, 1)]
        counts = {}
        for index, (base, notice, variables, _) in zip(kills, order):
            counts[base] = counts.get(base, 0) + 1
            expect = {"sequence": 2, "vars": variables + "00000000", "notices": [[notice, [counts[base], 3]]]} \
                if variables else {"sequence": 255, "vars": "000000000000", "notices": [[notice, [3, 3]]]}
            steps[index] = {"kill": [base, steps[index]["kill"][1]], "expect": expect}
        result = replay.run(dict(fixture, steps=steps))
        self.assertTrue(result.ok, [(step.index, step.problems) for step in result.steps if step.problems])


class DutyEntrances(unittest.TestCase):
    """Bob, 2026-11-19 ("the starting spawn point isn't even slightly set-up"): Castrum Meridianum's entrance circle
    (EObj 2000562) wasn't in ENTRANCE_CIRCLE_IDS, so he came in at a random pop range, with five runs of it in the
    captures. The Stone Vigil's had been the same (2026-11-07); nothing compared the captures with the list."""

    def test_the_server_knows_every_entrance_retail_showed(self):
        observations = chronofoil_entrances.load()
        self.assertTrue(observations, "tools/questkit/questkit/data/entrances.json is empty")
        self.assertEqual(chronofoil_entrances.check(observations), [])
        # The ones that were missed, and where retail put the players.
        # (Alone or with Duty Support: a party of players has spots of its own.)
        castrum = [seen for seen in observations if seen["territory"] == 1043 and not seen["party"]]
        self.assertEqual(len(castrum), 6)
        self.assertTrue(all(seen["circle"]["base"] == 2000562 and seen["position"] == [247.663, 87.15, -94.968]
                            for seen in castrum))
        self.assertTrue(any(seen["territory"] == 1044 and seen["circle"]["base"] == 2000790
                            for seen in observations))

    def test_a_missing_circle_or_facing_is_reported(self):
        seen = {"capture": "made-up", "territory": 1043, "content_finder_condition": 15,
                "position": [247.663, 87.15, -94.968], "facing": -1.5871,
                "circle": {"base": 1999999, "layout": 1, "bound": 2, "hidden_after": 19.9}}
        problems = chronofoil_entrances.check([seen])
        self.assertEqual(len(problems), 1)
        self.assertIn("1999999", problems[0])
        self.assertIn("says layout 9088360", problems[0])
        # Castrum Meridianum's way to its last hall shares its EObj ID with the Porta Decumana's circle (2007457): the
        # layout decides (Bob's mark of 2026-11-19, "stuck in circular barrier").
        wrong = dict(seen, circle={"base": 2007457, "layout": 9090412, "bound": 9084912, "hidden_after": 16.9})
        self.assertIn("says layout 9088360", chronofoil_entrances.check([wrong])[0])
        unknown = dict(seen, territory=9999, facing=None)
        self.assertIn("hasn't the territory", chronofoil_entrances.check([unknown])[0])
        # A facing the table has otherwise, and a territory it hasn't.
        self.assertIn("says -1.5871", chronofoil_entrances.check([dict(seen, circle=None, facing=1.0)])[0])
        self.assertIn("no entry", chronofoil_entrances.check([dict(seen, circle=None, territory=9999)])[0])
        # No circle and no facing seen: nothing to say.
        self.assertEqual(chronofoil_entrances.check([dict(seen, circle=None, facing=None)]), [])

    def test_a_party_stands_on_retails_spots(self):
        """Bob, 2027-01-01 ("player bots still being found dead when spawning into this trial"): retail's spots for the
        party, the same in every run; the Navel's four are four of the Navel (Hard)'s eight."""
        observations = chronofoil_entrances.load()
        spots = chronofoil_entrances.spots(observations)
        self.assertEqual(spots, chronofoil_entrances.known_spots())
        self.assertEqual((len(spots[293]), len(spots[1046])), (8, 4))
        self.assertTrue(all(spot in spots[293] for spot in spots[1046]))
        # Two players had the first two; a party of eight all of them, in both runs.
        self.assertEqual(sorted(len(seen["party"]) for seen in observations if seen["territory"] == 293), [2, 8, 8])
        two = next(seen for seen in observations if seen["territory"] == 293 and len(seen["party"]) == 2)
        self.assertEqual(sorted(spots[293][:2]), two["party"])
        strange = dict(two, party=two["party"] + [[3.0, 0.0, 20.0]])
        self.assertIn("entrance_spots.json hasn't them", chronofoil_entrances.check([strange])[0])

    def test_a_gimmick_brought_out_mid_duty_isnt_the_circle(self):
        """The Path Infernal's duty's first quick time event's prompt (EObj 2013511, layout 10145856) is brought out
        152 s in (ActorControl 106 [0]) and put away as the player takes it (106 [7]): until 2026-12-06 that was read
        as territory 1166's entrance circle, and the server hid it at DutyCommence."""
        infernal = [seen for seen in chronofoil_entrances.load() if seen["territory"] == 1166]
        self.assertEqual(len(infernal), 5)
        self.assertTrue(all(seen["circle"] is None and seen["position"] == [-15.0, 0.0, 0.0] for seen in infernal))
        self.assertNotIn(1166, chronofoil_entrances.known_circle_layouts())
        self.assertEqual(chronofoil_entrances.SHOW, (106, 0))

    def test_the_list_as_the_server_has_it(self):
        circles = chronofoil_entrances.known_circles()
        self.assertIn(2001869, circles)  # the Stone Vigil's, after a comment line
        self.assertIn(2000562, circles)
        self.assertNotIn(4239683, circles)  # a layout ID in a comment isn't one


class LayerKeys(unittest.TestCase):
    """Bob, 2026-11-15: The Black Wolf's Ultimatum (522) didn't move the Waking Sands on. Its key (92221) had been
    in two captures for three days; nothing compared the keys retail named with the table."""

    def test_the_table_gives_every_key_retail_named(self):
        observations = chronofoil_layers.load()
        self.assertTrue(observations, "tools/questkit/questkit/data/layer_keys.json is empty")
        self.assertEqual(chronofoil_layers.check(observations), [])
        # The observation that was missed.
        self.assertTrue(any(seen["territory"] == 212 and seen["key"] == 92221 and seen["after"] == ["update", 522, 255]
                            for seen in observations))

    def test_a_key_the_table_lacks_is_reported(self):
        seen = {"capture": "made-up", "territory": 212, "key": 99999, "where": "ZoneInit", "active": {"522": 255},
                "completed": [509], "after": ["update", 522, 255]}
        problems = chronofoil_layers.check([seen])
        self.assertEqual(len(problems), 1)
        self.assertIn("99999", problems[0])
        self.assertIn("522", problems[0])
        # A key the table has, at a moment the table gives another.
        early = dict(seen, key=92221, active={"522": 1}, completed=[509, 510, 511, 520])
        self.assertIn("the table gives 92220", chronofoil_layers.check([early])[0])
        # A territory the table doesn't have at all.
        self.assertIn("no territory", chronofoil_layers.check([dict(seen, territory=9999)])[0])

    def test_the_table_as_the_server_reads_it(self):
        entries = [{"key": 1}, {"key": 2, "quest": 10}, {"key": 3, "quest": 11, "sequence": 255},
                   {"key": 4, "quest": 12, "completed": True}]
        key = lambda active, completed: chronofoil_layers.table_key(1, active, completed, entries)  # noqa: E731
        self.assertEqual(key({}, []), 1)
        self.assertEqual(key({10: 0}, []), 2)
        self.assertEqual(key({10: 0, 11: 3}, []), 2)
        self.assertEqual(key({11: 255}, [10]), 3)
        self.assertEqual(key({12: 255}, [10, 11]), 3)
        self.assertEqual(key({}, [10, 11, 12]), 4)


class FinishedTogether(unittest.TestCase):
    """Bob's mark of 2026-12-10: the Rising Stones stayed on All Due Respect's (3882) people after it, Minfilia
    without The Sea Rises. Their next key (98267) waits for 1355, which retail finishes with 3882; the layer check
    read retail's completed quests, so it passed while the server never finished 1355."""

    def test_the_server_finishes_what_retail_finished_together(self):
        groups = chronofoil_layers.load_together()
        self.assertTrue(groups, "tools/questkit/questkit/data/finished_together.json is empty")
        self.assertEqual(chronofoil_layers.check_together(groups), [])
        self.assertTrue(any(group["quest"] == 3882 and group["with"] == [1353, 1354, 1355] for group in groups))
        # Shock and Awe and Reap the Whirlwind (Bob's captures of 2026-12-14; Connor's af05916c had them too.)
        self.assertTrue(any(group["quest"] == 3883 and group["with"] == [1444] for group in groups))
        self.assertTrue(any(group["quest"] == 3884 and group["with"] == [1445] for group in groups))
        table = repo.quests_finished_with()
        self.assertEqual((table.get(3883), table.get(3884)), ([1444], [1445]))

    def test_a_set_the_table_lacks_is_reported(self):
        group = {"capture": "made-up", "quest": 3882, "with": [1353, 1354, 1355]}
        self.assertEqual(chronofoil_layers.check_together([group], {}), [
            "capture made-up: retail finished [1353, 1354, 1355] with quest 3882; "
            "resources/data/quests_finished_with.json gives nothing"])
        self.assertEqual(chronofoil_layers.check_together([group], {3882: [1355, 1353, 1354]}), [])
        self.assertEqual(len(chronofoil_layers.check_together([group], {3882: [1355]})), 1)

if __name__ == "__main__":
    unittest.main()


class ChronofoilQuestTest(unittest.TestCase):
    """A quest read out of a (made-up) Chronofoil capture, made into a fixture with scenes and effects, and replayed."""

    VERSION = "2026.10.06.0000.0000"
    TABLES = {VERSION: {
        "ServerZoneIpcType": {716: ("ZoneInit", 136, "t"), 10: ("EventStart", 24, "t"), 11: ("EventScene2", 40, "t"),
                              12: ("AcceptQuest", 8, "t"), 13: ("UpdateQuest", 24, "t"), 14: ("EventFinish", 16, "t"),
                              15: ("PrepareZoning", 16, "t"), 16: ("EventNotice2", 16, "t"),
                              17: ("ActorSetPos", 24, "t")},
        "ClientZoneIpcType": {20: ("StartTalkEvent", 16, "t"), 21: ("EventYieldHandler4", 24, "t"),
                              22: ("EventReturnHandler2", 16, "t")},
    }}
    SCRIPT = """
current_scene = nil
function play(player, scene, flags) current_scene = scene; player:play_scene(scene, flags, {}) end
function onTalk(target, player)
    if player:get_quest_sequence(EVENT_ID) == nil then play(player, 0, HIDE_HOTBAR) else player:finish_event() end
end
function sceneFinished(scene, results, player)
    if scene ~= current_scene then return end
    current_scene = nil
    if scene == 0 and results[1] == 1 then
        play(player, 1, CUTSCENE)
        return
    elseif scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
        player:event_notice(EVENT_ID, 0)
        player:change_territory(130, { x = 0, y = 0, z = 0 }, 0)
    end
    player:finish_event()
end
function onYield(scene, id, results, player) sceneFinished(scene, results, player) end
function onReturn(scene, results, player) sceneFinished(scene, results, player) end
"""

    def capture(self, tmp):
        import struct

        handler = 0x10000 + QUEST
        layout = 3969632
        t = 1_760_000_000_000

        def out(ms, opcode, data):
            return _frame(t + ms, 1, [(opcode, 0, data)])

        def into(ms, opcode, data):
            return _frame(t + ms, 2, [(opcode, 0, data)])

        def scene(number, flags):
            return struct.pack("<QIHHII", layout, handler, number, 0, flags, 0) + bytes(16)

        data = (out(0, 716, _zone_init(182, 0))
                + into(100, 20, struct.pack("<QII", layout, handler, 0))
                + out(150, 10, struct.pack("<QIBBHII", layout, handler, 1, 0, 0, 0, 0))
                + out(160, 11, scene(0, 0x2000))
                + into(2000, 21, struct.pack("<IHBBiii", handler, 0, 0, 3, 1, 0, 0) + bytes(4))
                + out(2100, 11, scene(1, 0xF8402EFB))
                + into(9000, 22, struct.pack("<IHBBii", handler, 1, 0, 2, 0, 0))
                + out(9100, 12, struct.pack("<H", QUEST) + bytes(6))
                + out(9100, 16, struct.pack("<IBBH", handler, 0, 0, 0) + bytes(8))
                + out(9100, 15, struct.pack("<IH", 0, 130) + bytes(10))
                + out(9100, 13, struct.pack("<HHHBB", 0, 0, QUEST, 1, 0) + bytes(6) + bytes([0] * 6) + bytes(4))
                + out(9200, 14, struct.pack("<I", handler) + bytes(12)))
        folder = Path(tmp) / "cap"
        folder.mkdir()
        version_info, capture_info, _ = _capture_parts("cap", self.VERSION)
        (folder / "VersionInfo").write_bytes(version_info)
        (folder / "CaptureInfo").write_bytes(capture_info)
        (folder / "Data").write_bytes(data)
        return chronofoil.find_captures([folder])

    def test_a_move_within_the_zone_is_the_player_s_own(self):
        """Quest 4779's (capture 2e60b331): a FATE enemy's ActorSetPos came between the player's PrepareZoning and
        theirs, and the fixture sent the player where it had gone."""
        def moved(ms, actor, x):
            return _frame(1_760_000_000_000 + ms, 1, [(17, actor, struct.pack("<HBBIfff", 0x8000, 1, 0, 0, x, 2.0, 3.0)
                                                      + bytes(4))])

        with tempfile.TemporaryDirectory() as tmp:
            captures = self.capture(tmp)
            data = Path(tmp) / "cap" / "Data"
            data.write_bytes(data.read_bytes() + moved(9150, 7, 90.0) + moved(9300, 0, 1.0))
            flows = chronofoil_quest.quest_events(captures, self.TABLES, [QUEST])
            zone, = [event for event in flows[QUEST] if event.kind == "zone"]
            self.assertEqual(zone.data["arrival"][:3], [1.0, 2.0, 3.0])

    def test_events_fixture_and_replay(self):
        with tempfile.TemporaryDirectory() as tmp:
            flows = chronofoil_quest.quest_events(self.capture(tmp), self.TABLES, [QUEST])
            kinds = [e.kind for e in flows[QUEST]]
            self.assertEqual(kinds, ["talk", "start", "scene", "answer", "scene", "answer", "accept", "notice", "zone",
                                     "update", "finish"])
            dump = {"script": "SubTst001_09999", "params": [{"name": "ACTOR0", "value": 1001}]}
            fixture = fixtures.build_from_chronofoil(QUEST, flows[QUEST], dump, {3969632: 1001})
            step, = fixture["steps"]
            self.assertEqual((step["talk"], step["layout"], step["what"]), (1001, 3969632, "ACTOR0"))
            self.assertEqual(step["scenes"], [
                {"scene": 0, "flags": "0x2000", "results": [1, 0, 0], "yield": True},
                {"scene": 1, "flags": "0xf8402efb", "results": [0, 0]}])
            self.assertEqual(step["effects"], [{"zone": 130}])
            self.assertEqual(step["expect"], {"sequence": 1, "vars": "000000000000", "notices": [[0, []]]})

            good = Path(tmp) / "good.lua"
            good.write_text(self.SCRIPT.replace("CUTSCENE", "SET_BASE | HIDE_HOTBAR"))
            self.assertTrue(replay.run(fixture, good).ok, replay.format_results([replay.run(fixture, good)]))
            # The wrong flags for the cutscene, or no zone change, fail.
            wrong = Path(tmp) / "wrong.lua"
            wrong.write_text(self.SCRIPT.replace("CUTSCENE", "HIDE_HOTBAR"))
            result = replay.run(fixture, wrong)
            self.assertIn("scenes 0 (0x2000), 1 (0x2000), retail 0 (0x2000), 1 (0xf8402efb)",
                          result.steps[-1].problems[0])
            stays = Path(tmp) / "stays.lua"
            stays.write_text(self.SCRIPT.replace("CUTSCENE", "SET_BASE | HIDE_HOTBAR").replace(
                "player:change_territory(130, { x = 0, y = 0, z = 0 }, 0)", ""))
            result = replay.run(fixture, stays)
            self.assertIn("did nothing outside the quest, retail zone 130", result.steps[-1].problems[0])

    def test_unnamed_steps_come_from_the_old_fixture(self):
        Event = chronofoil_quest.Event
        events = [
            Event(0, 148, "talk", {"actor": 5}), Event(0, 148, "start", {"type": 1, "actor": 5, "flags": 0, "arg": 0}),
            Event(1, 148, "scene", {"scene": 0, "flags": 0x2000, "params": []}),
            Event(2, 148, "answer", {"scene": 0, "yielded": True, "code": 0, "results": [0, 0, 0]}),
            Event(2, 148, "finish", {}),  # the offer declined
            Event(10, 148, "talk", {"actor": 5}), Event(10, 148, "start", {"type": 1, "actor": 5, "flags": 0, "arg": 0}),
            Event(11, 148, "scene", {"scene": 0, "flags": 0x2000, "params": []}),
            Event(12, 148, "answer", {"scene": 0, "yielded": True, "code": 0, "results": [1, 0, 0]}),
            Event(12, 148, "accept", {}), Event(12, 148, "update", {"sequence": 1, "vars": "000000000000"}),
            Event(12, 148, "finish", {}),
            Event(20, 148, "talk", {"actor": 7}), Event(20, 148, "start", {"type": 1, "actor": 7, "flags": 0, "arg": 0}),
            Event(21, 148, "scene", {"scene": 2, "flags": 0x2001, "params": []}),
            Event(23, 148, "finish", {}),  # broken off during the progress bar: nothing happened
            Event(30, 148, "notice", {"notice": 1, "args": [1, 2]}),
            Event(30, 148, "update", {"sequence": 255, "vars": "000000000000"}),  # a kill
        ]
        previous = {"steps": [
            {"talk": 1001, "expect": {"sequence": 1, "vars": "000000000000"}},
            {"kill": [12, 3838969], "expect": {"sequence": 255, "vars": "000000000000"}}]}
        dump = {"script": "X", "params": [{"name": "ACTOR0", "value": 1001}]}
        fixture = fixtures.build_from_chronofoil(QUEST, events, dump, {}, previous=previous)
        steps = fixture["steps"]
        self.assertEqual([s.get("talk") or s.get("kill") for s in steps], [1001, 1001, [12, 3838969]])
        self.assertEqual(steps[0]["expect"], {"accepted": False, "notices": []})
        self.assertEqual(steps[2]["expect"]["notices"], [[1, [1, 2]]])
        self.assertNotIn("todo", json.dumps(steps))

    def test_a_hit_mid_event_and_a_broken_off_bar(self):
        # Bob's Chronofoil capture 18cc0a29 (2026-12-09, Spirithold Broken): a hit ended the event while its scene
        # showed (the server's EventFinish before the client's answer, later in the capture's order only), and a bar
        # broken off by a hit, after which retail played the empty scene (8) that the client never answered.
        Event = chronofoil_quest.Event
        events = [
            Event(0, 148, "talk", {"actor": 5}), Event(0, 148, "start", {"type": 1, "actor": 5, "flags": 0, "arg": 0}),
            Event(0.1, 148, "scene", {"scene": 3, "flags": 0x2001, "params": []}),
            Event(0.4, 148, "answer", {"scene": 3, "yielded": False, "code": 0, "results": [0, 0]}),
            Event(0.2, 148, "finish", {}),
            Event(10, 148, "talk", {"actor": 6}), Event(10, 148, "start", {"type": 1, "actor": 6, "flags": 0, "arg": 0}),
            Event(10.1, 148, "scene", {"scene": 6, "flags": 0x2001, "params": []}),
            Event(10.4, 148, "answer", {"scene": 6, "yielded": False, "code": 0, "results": [0, 0]}),
            Event(10.5, 148, "bar", {"action": 26}),
            Event(11.5, 148, "scene", {"scene": 8, "flags": 0x2001, "params": []}),
            Event(11.5, 148, "finish", {}),
        ]
        dump = {"script": "X", "params": [{"name": "ACTOR2", "value": 1001}, {"name": "ACTOR3", "value": 1002}]}
        fixture = fixtures.build_from_chronofoil(QUEST, events, dump, {5: 1001, 6: 1002})
        first, second = fixture["steps"]
        self.assertTrue(first["ended"])
        self.assertEqual(first["scenes"], [{"scene": 3, "flags": "0x2001"}])
        self.assertTrue(second["interrupted"])
        self.assertEqual(second["scenes"], [{"scene": 6, "flags": "0x2001", "results": [0, 0], "bar": 26},
                                            {"scene": 8, "flags": "0x2001"}])

    def test_a_late_answer_turned_away(self):
        # Bob's Chronofoil capture 06fceab1 (2026-12-09, Surveying the Damage): a hit ended the event while the found
        # scene (96) showed; the client's answer came first in the capture, then the EventFinish, then
        # ActorControlSelf 140 [handler, 96, 1] turning it away. Nothing came of the search.
        Event = chronofoil_quest.Event
        events = [
            Event(0, 148, "talk", {"actor": 5}), Event(0, 148, "start", {"type": 1, "actor": 5, "flags": 0, "arg": 0}),
            Event(0.1, 148, "scene", {"scene": 3, "flags": 0x2001, "params": []}),
            Event(0.4, 148, "answer", {"scene": 3, "yielded": False, "code": 0, "results": [0, 0]}),
            Event(0.5, 148, "bar", {"action": 1}),
            Event(2.4, 148, "scene", {"scene": 96, "flags": 0x2001, "params": []}),
            Event(2.5, 148, "answer", {"scene": 96, "yielded": False, "code": 0, "results": [0, 0]}),
            Event(2.6, 148, "finish", {}),
            Event(2.7, 148, "rejected", {"scene": 96}),
        ]
        dump = {"script": "X", "params": [{"name": "EOBJECT2", "value": 2000148}]}
        fixture = fixtures.build_from_chronofoil(QUEST, events, dump, {5: 2000148})
        step, = fixture["steps"]
        self.assertTrue(step["ended"])
        self.assertEqual(step["scenes"][-1], {"scene": 96, "flags": "0x2001"})

    def test_a_wave_after_a_kill(self):
        # Bob's Chronofoil capture b38956c9 (2026-12-09, A Final Temptation): the second of four kills counted, then
        # 0.26 s later, with no event open, ENEMY2 and 3 come out. They belong to that kill's step, so a script that
        # never brings them out fails its replay (none did: the quest stopped at the first wave.)
        Event = chronofoil_quest.Event
        events = [
            Event(0, 140, "update", {"sequence": 2, "vars": "010000000000", "killed": [2853, 11]}),
            Event(5, 140, "update", {"sequence": 2, "vars": "020000000000", "killed": [2853, 12]}),
            Event(5.26, 140, "spawn", {"base": 2877, "layout": 14, "after_kill": True}),
            Event(5.26, 140, "spawn", {"base": 2877, "layout": 13, "after_kill": True}),
            Event(5.3, 140, "spawn", {"base": 9, "layout": 99, "after_kill": True}),  # not one of the quest's
        ]
        dump = {"script": "X", "params": [{"name": f"ENEMY{n}", "value": 11 + n} for n in range(4)]}
        fixture = fixtures.build_from_chronofoil(QUEST, events, dump, {})
        first, second = fixture["steps"]
        self.assertNotIn("spawns", first)
        self.assertEqual(second["kill"], [2853, 12])
        self.assertEqual(second["spawns"], [14, 13])

    def test_items_and_log_lines_a_step_gives(self):
        # Following in His Footsteps (Bob's Chronofoil captures d1c46dff and 898dd0b9): each prayer gives an armour
        # piece (EventLogMessage 750 [item] with handler 0 while the quest's event is open) and the quest's
        # LOGMESSAGE0; the transcription missed both (Bob's bundle 20261113-092701).
        import struct
        handler = 0x10000 + QUEST
        tables = {self.VERSION: {"ServerZoneIpcType": {10: ("EventStart", 24, "t"), 17: ("EventLogMessage2", 24, "t"),
                                                       14: ("EventFinish", 16, "t")}, "ClientZoneIpcType": {}}}
        t = 1_760_000_000_000

        def out(ms, opcode, data):
            return _frame(t + ms, 1, [(opcode, 0, data)])

        def log(h, message, params):
            return struct.pack("<IIB3x", h, message, len(params)) + struct.pack(f"<{len(params)}I", *params) \
                + bytes(4 * (2 - len(params)) + 4)

        data = (out(0, 10, struct.pack("<QIBBHII", 7, handler, 2, 0, 0, 58, 0))
                + out(100, 17, log(0, 750, [3687])) + out(100, 17, log(handler, 3657, []))
                + out(200, 14, struct.pack("<I", handler) + bytes(12))
                + out(300, 17, log(0, 750, [5])))  # after the event: not the quest's
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "cap"
            folder.mkdir()
            version_info, capture_info, _ = _capture_parts("cap", self.VERSION)
            (folder / "VersionInfo").write_bytes(version_info)
            (folder / "CaptureInfo").write_bytes(capture_info)
            (folder / "Data").write_bytes(data)
            flows = chronofoil_quest.quest_events(chronofoil.find_captures([folder]), tables, [QUEST])
        self.assertEqual([(e.kind, e.data) for e in flows[QUEST] if e.kind in ("item", "log")],
                         [("item", {"item": 3687, "quantity": 1}), ("log", {"message": 3657, "params": []})])

        Event = chronofoil_quest.Event
        events = [Event(0, 138, "start", {"type": 2, "actor": 7, "flags": 0, "arg": 58}),
                  Event(1, 138, "scene", {"scene": 3, "flags": 0x2001, "params": []}),
                  Event(2, 138, "answer", {"scene": 3, "yielded": False, "code": 0, "results": [0, 0]}),
                  Event(2, 138, "item", {"item": 3687, "quantity": 1}),
                  Event(2, 138, "log", {"message": 3657, "params": []}),
                  Event(2, 138, "finish", {})]
        fixture = fixtures.build_from_chronofoil(QUEST, events, {"script": "X", "params": []}, {},
                                                 previous={"steps": [{"emote": [58, 2002396], "layout": 7}]})
        expect = fixture["steps"][0]["expect"]
        self.assertEqual((expect["items"], expect["logs"]), ([[3687, 1]], [[3657, []]]))

        script = """
function onEmote(target, emote, player) player:accept_quest(EVENT_ID); player:play_scene(3, 0x2001, {}) end
function onReturn(scene, results, player)
    GIVE
    player:finish_event()
end
"""
        step = {"emote": [58, 2002396], "layout": 7, "scenes": [{"scene": 3, "flags": "0x2001", "results": [0, 0]}],
                "expect": {"items": [[3687, 1]], "logs": [[3657, []]]}}
        quest = {"quest": QUEST, "script": "X", "params": {}, "steps": [step]}
        with tempfile.TemporaryDirectory() as tmp:
            good, bare = Path(tmp) / "good.lua", Path(tmp) / "bare.lua"
            good.write_text(script.replace("GIVE", "player:obtain_item(3687, 1)\n"
                                           "    player:event_log_message(EVENT_ID, 3657, {})"))
            bare.write_text(script.replace("GIVE", ""))
            self.assertTrue(replay.run(quest, good).ok, replay.format_results([replay.run(quest, good)]))
            result = replay.run(quest, bare)
            self.assertIn("gave items [], retail [[3687, 1]]", result.steps[-1].problems[0])

    def test_an_item_used_on_an_object_and_an_emote(self):
        # Drowning Out the Voices (Bob's Chronofoil capture da424662, 2026-11-12): an item used on an object is
        # EventStart type 8 (the object, the item); the old fixture names the object. Escape from Castrum Centri: an
        # emote on an NPC only the old fixture names stays an emote (it took a talk's base before.)
        Event = chronofoil_quest.Event
        events = [Event(0, 156, "start", {"type": 8, "actor": 4300105, "flags": 0, "arg": 2000766}),
                  Event(1, 156, "scene", {"scene": 9, "flags": 0x2001, "params": []}),
                  Event(2, 156, "answer", {"scene": 9, "yielded": False, "code": 0, "results": [0, 0]}),
                  Event(2, 156, "finish", {}),
                  Event(10, 156, "start", {"type": 2, "actor": 4317487, "flags": 0, "arg": 59}),
                  Event(11, 156, "scene", {"scene": 24, "flags": 0x2001, "params": []}),
                  Event(12, 156, "answer", {"scene": 24, "yielded": False, "code": 0, "results": [0, 0]}),
                  Event(12, 156, "finish", {})]
        previous = {"steps": [{"event_item": [2000766, 2002232], "layout": 4300105, "expect": {}},
                              {"talk": 1006562, "layout": 4273822, "expect": {}},
                              {"emote": [59, 1007611], "layout": 4317487, "expect": {}}]}
        dump = {"script": "X", "params": [{"name": "EOBJECT3", "value": 2002232}]}
        steps = fixtures.build_from_chronofoil(QUEST, events, dump, {}, previous=previous)["steps"]
        self.assertEqual(steps[0]["event_item"], [2000766, 2002232])
        self.assertEqual(steps[0]["what"], "EOBJECT3")
        self.assertEqual(steps[1]["emote"], [59, 1007611])
        self.assertNotIn("talk", steps[1])

        # Without the old fixture, a todo naming the item.
        steps = fixtures.build_from_chronofoil(QUEST, events[:4], dump, {})["steps"]
        self.assertIn("item 2000766 used on actor 4300105", steps[0]["todo"])

    def test_the_old_fixtures_bases_win_over_the_dumps(self):
        # Following the Evidence (911): the dumps' todo paired layout 4293142 with 2002141, the old fixture (checked by
        # hand) says 2002140.
        Event = chronofoil_quest.Event
        events = [Event(0, 155, "talk", {"actor": 4293142}),
                  Event(0, 155, "start", {"type": 1, "actor": 4293142, "flags": 0, "arg": 0}),
                  Event(1, 155, "scene", {"scene": 13, "flags": 0x2001, "params": []}),
                  Event(2, 155, "answer", {"scene": 13, "yielded": False, "code": 0, "results": [0, 0]}),
                  Event(2, 155, "finish", {})]
        previous = {"steps": [{"talk": 2002140, "layout": 4293142, "expect": {}}]}
        dump = {"script": "X", "params": []}
        fixture = fixtures.build_from_chronofoil(QUEST, events, dump, {4293142: 2002141}, previous=previous)
        self.assertEqual(fixture["steps"][0]["talk"], 2002140)


class TranscribeTest(unittest.TestCase):
    """Bars, spawns and moves read from a capture's events, and a script transcribed from the fixture that replays."""

    def events(self):
        Event = chronofoil_quest.Event

        def talk(t, actor):
            return [Event(t, 148, "talk", {"actor": actor}),
                    Event(t, 148, "start", {"type": 1, "actor": actor, "flags": 0, "arg": 0})]

        def scene(t, number, flags, results, yielded=False, code=0):
            return [Event(t, 148, "scene", {"scene": number, "flags": flags, "params": []}),
                    Event(t + 1, 148, "answer", {"scene": number, "yielded": yielded, "code": code,
                                                 "results": results})]

        return (talk(0, 5) + scene(1, 0, 0x2000, [1, 0, 0], True) + scene(3, 1, 0x2000, [0, 0])
                + [Event(4, 148, "accept", {}), Event(4, 148, "update", {"sequence": 1, "vars": "000000000000"}),
                   Event(4, 148, "finish", {})]
                # Talked to in combat: no event at all.
                + [Event(8, 148, "talk", {"actor": 7})]
                # The object: its scene, the bar broken off; then again, the bar done and enemies out.
                + talk(10, 7) + scene(11, 2, 0x2001, [0, 0]) + [Event(13, 148, "bar", {"action": 1}),
                                                                Event(14, 148, "finish", {})]
                + talk(20, 7) + scene(21, 2, 0x2001, [0, 0]) + [Event(23, 148, "bar", {"action": 1})]
                + scene(26, 3, 0x2001, [0, 0])
                + [Event(28, 148, "spawn", {"base": 12, "layout": 4000001}),
                   Event(28, 148, "update", {"sequence": 2, "vars": "000000000000"}), Event(28, 148, "finish", {})]
                + [Event(30, 148, "update", {"sequence": 255, "vars": "000000000000"})]
                # The reward, then a move to a spot of no pop range of the quest's.
                + talk(40, 5) + scene(41, 4, 0xF8402EFB, [1, 5826, 0, 0], True)
                + [Event(43, 148, "finish", {}),
                   Event(43, 148, "zone", {"territory": 148, "arrival": [1.0, 2.0, 3.0, 1.57]}),
                   Event(43, 148, "finish_quest", {})])

    def test_fixture_and_script(self):
        dump = {"quest_id": QUEST, "script": "SubTst001_09999", "name": "Test",
                "params": [{"name": "ACTOR0", "value": 1001}, {"name": "EOBJECT0", "value": 2001},
                           {"name": "ENEMY0", "value": 4000001}, {"name": "EVENT_ACTION_SEARCH", "value": 1}]}
        previous = {"steps": [{"kill": [12, 4000001], "expect": {"sequence": 255, "vars": "000000000000"}}]}
        fixture = fixtures.build_from_chronofoil(QUEST, self.events(), dump, {5: 1001, 7: 2001}, previous=previous)
        steps = fixture["steps"]
        self.assertEqual([s.get("talk") or s.get("kill") for s in steps], [1001, 2001, 2001, [12, 4000001], 1001])
        self.assertTrue(steps[1]["interrupted"])
        self.assertEqual(steps[1]["scenes"][0]["bar"], 1)
        self.assertEqual(steps[2]["spawns"], [4000001])
        self.assertEqual(steps[4]["arrivals"], [[1.0, 2.0, 3.0, 1.57]])
        self.assertEqual(steps[4]["territory"], 148)

        text, draft = transcribe.Transcript(dump, [("test", fixture)]), None
        script = text.write("a made-up capture")
        self.assertIn("player:event_action(EVENT_ACTION_SEARCH)", script)
        self.assertIn("player:spawn_quest_bnpc(ENEMY0)", script)
        self.assertIn("player:change_territory(148, { x = 1.0, y = 2.0, z = 3.0 }, 1.57)", script)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "script.lua"
            path.write_text(script)
            result = replay.run(fixture, path)
            self.assertTrue(result.ok, replay.format_results([result]))

    def test_a_trade_goes_on_only_when_made(self):
        # Coarse Correspondence (24): scene 1 ends in NpcTrade and returns its results only when the trade's made, so
        # the reward (100) follows only on 1, though the client answered scene 1 as a return (Bob's capture 3c7f26fa.)
        listing = ("== SubFst001:OnScene00001  [function 0.0.1, 3 params]\n   methods  TurnTo, Talk, NpcTrade\n"
                   "== SubFst001:OnScene00100  [function 0.0.2, 3 params]\n   methods  Talk, QuestReward\n")
        self.assertEqual(transcribe.trade_scenes(listing), {1})
        dump = {"quest_id": QUEST, "script": "SubTst001_09999", "name": "Test",
                "params": [{"name": "ACTOR0", "value": 1001}]}
        fixture = {"quest": QUEST, "script": "SubTst001_09999", "params": {"ACTOR0": 1001}, "steps": [
            {"talk": 1001, "what": "ACTOR0", "scenes": [{"scene": 0, "flags": "0x2000", "results": [1, 0, 0],
                                                         "yield": True}],
             "expect": {"sequence": 255, "vars": "000000000000", "notices": []}},
            {"talk": 1001, "what": "ACTOR0", "scenes": [
                {"scene": 1, "flags": "0x2000", "results": [1, 2000079, 1, 0, 0, 0]},
                {"scene": 100, "flags": "0x2000", "results": [1, 0, 0, 0], "yield": True}],
             "expect": {"completed": True, "notices": []}}]}
        gated = transcribe.Transcript(dump, [("test", fixture)], listing).write("a made-up capture")
        branch = gated.split("scene == 1 then", 1)[1].split("elseif", 1)[0]
        self.assertIn("if results[1] ~= 1 then", branch)
        # Without the listing the answer itself says so: more than the two numbers every return has.
        branch_of = lambda text: text.split("scene == 1 then", 1)[1].split("elseif", 1)[0]
        ungated = transcribe.Transcript(dump, [("test", fixture)]).write("a made-up capture")
        self.assertIn("if results[1] ~= 1 then", branch_of(ungated))
        fixture["steps"][1]["scenes"][0]["results"] = [0, 0]
        plain = transcribe.Transcript(dump, [("test", fixture)]).write("a made-up capture")
        self.assertNotIn("if results[1] ~= 1 then", branch_of(plain))

    def _offer_and_doorman(self):
        """A quest offered (scene 0), a doorman's yes/no (scene 6, which a No cancels) and a reward (scene 11), answered
        as the client has since 2026-12-16: returns, no yields (78, Bob's captures of 2026-12-23.)"""
        dump = {"quest_id": QUEST, "script": "SubTst001_09999", "name": "Test",
                "params": [{"name": "ACTOR0", "value": 1001}, {"name": "ACTOR1", "value": 1002}]}
        fixture = {"quest": QUEST, "script": "SubTst001_09999", "params": {"ACTOR0": 1001, "ACTOR1": 1002}, "steps": [
            {"talk": 1001, "scenes": [{"scene": 0, "flags": "0x2000", "results": [1, 0, 0]}],
             "expect": {"sequence": 1, "vars": "000000000000", "notices": []}},
            {"talk": 1002, "scenes": [{"scene": 6, "flags": "0x2000", "results": [0, 0]},
                                      {"scene": 7, "flags": "0x2000", "results": [0, 0]}],
             "expect": {"sequence": 255, "vars": "000000000000", "notices": []}},
            {"talk": 1001, "scenes": [{"scene": 11, "flags": "0x2000", "results": [1, 0, 0, 0]}],
             "expect": {"completed": True, "notices": []}}]}
        listing = ("== SubTst001:OnScene00006  [function 0.0.6, 3 params]\n   methods  Talk, YesNo\n"
                   "   fields   DEFAULT_NO, CancelEventScene\n"
                   "== SubTst001:OnScene00007  [function 0.0.7, 3 params]\n   methods  Talk\n")
        return dump, fixture, listing

    def test_a_duty_plays_the_same_twice(self):
        """Snowcloak's contract, two runs: the same hooks doing as much with the same rolls. The party's NPCs came in the
        table's own order, another one each run (red on master, green on upstream-sync, 2026-12-23.)"""
        def play():
            lines = []
            contract.write("duties", lines.append, [27])
            hooks = [json.loads(line) for line in lines]
            return [(line.get("hook"), line.get("at"), line.get("did"), line.get("rolls")) for line in hooks]
        self.assertEqual(play(), play())

    def test_duty_support_s_farewell_is_theirs_alone(self):
        """Snowcloak's and Brayflox's three event NPCs after the clear are Duty Support's members: none for a party of
        bots or players, who have no BNpcBase (Bob's mark of 2026-12-23.)"""
        for duty, farewell in ((27, {9415667, 9415668, 9415669}), (8, {9303244, 9303246, 9303247})):
            fixtures_of = (json.loads(path.read_text()) for path in duty_sim.all_fixtures())
            fixture = next(f for f in fixtures_of if f.get("duty") == duty and f.get("party") and not f.get("players"))
            for players, comes in (([], True), (sorted(fixture["party"]), False)):
                calls = duty_sim.simulate({**fixture, "players": players}).calls
                came = {layout for layout in farewell if f"{layout}" in repr([c for c in calls if "spawn_bnpc" in repr(c)])}
                self.assertEqual(came, farewell if comes else set(), (duty, bool(players)))

    def test_no_is_an_answer(self):
        """The offer turned down, the reward window closed and a scene the client cancelled: the quest stays put. Five
        scripts transcribed on 2026-12-23 took any answer for a yes, and twelve older ones a cancelled scene."""
        dump, fixture, listing = self._offer_and_doorman()
        self.assertEqual(transcribe.cancel_scenes(listing), {6})
        good = transcribe.Transcript(dump, [("test", fixture)], listing).write("a made-up capture")
        guard = good.index("    if player.scene_error_code == SCENE_CANCELLED then")
        deaf = good[:guard] + good[good.index("    if step == 1", guard):]
        deaf = deaf.replace("if results[1] ~= 1 then", "if false then")
        with tempfile.TemporaryDirectory() as tmp, \
                unittest.mock.patch.object(replay, "cancel_scenes", lambda: {QUEST: [6]}):
            path = Path(tmp) / "script.lua"
            path.write_text(good)
            self.assertTrue(replay.run(fixture, path).ok)
            self.assertEqual(replay.rehearse_declines(fixture, path), [])
            self.assertEqual(replay.rehearse_cancels(fixture, path), [])
            path.write_text(deaf)
            self.assertTrue(replay.run(fixture, path).ok)  # what retail's players did doesn't show it
            self.assertEqual(len(replay.rehearse_declines(fixture, path)), 2)
            self.assertEqual(len(replay.rehearse_cancels(fixture, path)), 1)

    def test_a_nibble_that_moves_with_the_count(self):
        """Three objects to search in any order, with what's left to find in UI8BH (3, then 2, then 1): the value goes
        with the count, not with the object retail happened to search at that count. Bob's capture 1277d60a
        (2026-12-02): five quests' scripts gave each object the value his order had given it."""
        dump = {"quest_id": QUEST, "script": "SubTst001_09999", "name": "Test",
                "params": [{"name": "ACTOR0", "value": 1001}, {"name": "EOBJECT0", "value": 2001},
                           {"name": "EOBJECT1", "value": 2002}, {"name": "EOBJECT2", "value": 2003}]}

        def search(base, what, scene, sequence, variables, count):
            return {"talk": base, "what": what, "scenes": [{"scene": scene, "flags": "0x2001", "results": [0, 0]}],
                    "expect": {"sequence": sequence, "vars": variables, "notices": [[0, [count, 3]]]}}
        fixture = {"quest": QUEST, "script": "SubTst001_09999",
                   "params": {"ACTOR0": 1001, "EOBJECT0": 2001, "EOBJECT1": 2002, "EOBJECT2": 2003}, "steps": [
                       {"talk": 1001, "what": "ACTOR0",
                        "scenes": [{"scene": 0, "flags": "0x2000", "results": [1, 0, 0], "yield": True}],
                        "expect": {"sequence": 1, "vars": "003000000000", "notices": []}},
                       search(2002, "EOBJECT1", 2, 1, "012000000040", 1),
                       search(2001, "EOBJECT0", 1, 1, "021000000" + "0c0", 2),
                       search(2003, "EOBJECT2", 3, 255, "000000000000", 3)]}
        text = transcribe.Transcript(dump, [("test", fixture)]).write("a made-up capture")
        self.assertEqual(text.count("setVar(player, 1, true, 3 - count)"), 3, text)
        self.assertNotIn("setVar(player, 1, true, 2)", text)
        self.assertNotIn("setVar(player, 1, true, 1)", text)

    def test_flags(self):
        self.assertEqual(transcribe.flags_lua(0x2001), "NO_DEFAULT_CAMERA | HIDE_HOTBAR")
        self.assertEqual(transcribe.flags_lua(0xF8402EFB), "SET_BASE | HIDE_HOTBAR")
        self.assertEqual(transcribe.flags_lua(0xF8402FFF), "SET_BASE | INVIS_ENPC | INVIS_AETHERYTE | HIDE_HOTBAR")


class BattleSimObjectTalkTest(unittest.TestCase):
    """battle-sim plays the player talking to an object the script brought out (`object_talks`), and the event action
    the script answers with ending `bar` seconds later (In the Eyes of Gods and Men's rosary.)"""

    SCRIPT = """
function onCommence(director)
    director:set_sequence(2)
    director:spawn_eobj(5, { x = 0, y = 0, z = 0 })
end
function onUpdate(director, health, player_health, info) end
function onObjectTalk(director, actor_id, object_id, base_id)
    if base_id == 5 then director:event_action(22, actor_id, object_id) end
end
function onEventActionCast(director, actor_id, target)
    director:finish_gimmick(actor_id)
    director:set_sequence(3)
end
"""

    def test_talk_and_bar(self):
        try:
            import lupa  # noqa: F401
        except ImportError:
            self.skipTest("lupa isn't installed")
        fixture = {"quest_battle": 9998, "tolerance": 1.0, "scenes": {}, "npcs": {},
                   "events": [[0.0, "sequence", 2], [15.0, "sequence", 3]], "object_talks": [[10.0, 5, 5.0]]}
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "9998.lua"
            script.write_text(self.SCRIPT)
            result = battle_sim.simulate(fixture, script)
            self.assertTrue(result.ok, battle_sim.format_results([result], verbose=True))
            # Without the talk, nothing comes of the object.
            result = battle_sim.simulate({**fixture, "object_talks": []}, script)
            self.assertIn("sequence 3 at 15.0 s on retail: the script never did it", result.problems)

    def test_a_few_hp_is_not_dead(self):
        run = {"Events": [{"S": 1.0, "Kind": "scene", "Text": "event 0x8006003C scene 60000"}],
               "Actors": {"7": {"Kind": "battle npc", "LayoutId": 70, "MaxHp": 9150, "Seen": 0.5}},
               "Samples": [{"S": 5.0, "Id": 7, "Hp": 1}, {"S": 8.0, "Id": 7, "Hp": 0}], "Actions": []}
        fixture = battle_sim.fixture_from_run(run, 60)
        self.assertEqual(fixture["npcs"]["70"]["hp"], [[4.0, 0.1], [7.0, 0.0]])
        self.assertEqual(fixture["npcs"]["70"]["death"], 7.0)


class BattleSimTest(unittest.TestCase):
    """A quest battle script against a made-up retail run: a boss, a wave at half health, a line, the win."""

    SCRIPT = """
BATTLE = Battle.new()
BATTLE:ally(11, { role = "tank" })
BATTLE:enemy(22, { group = "boss", attacks = 11 })
BATTLE:enemy(33, { group = "adds" })
BATTLE:onHealth(22, HALF, function(director)
    director:set_sequence(3)
    BATTLE:spawn(director, { 33 })
end)
function onSetup(director) director:set_sequence(1) end
function onCommence(director)
    director:set_sequence(2)
    BATTLE:spawn(director, { 11, 22 })
    BATTLE:steps({ { 10, "talk", { layout = 11, name = 1, icon = 2 }, 100 } })
end
function onUpdate(director, health, player_health, info) BATTLE:update(director, health, player_health, info) end
function onActorDeath(director, layout)
    BATTLE:died(director, layout)
    if BATTLE:enemiesLeft() == 0 and BATTLE.alive[22] == nil then
        director:set_sequence(4)
        director:complete_quest_battle(2)
    end
end
"""
    FIXTURE = {
        "quest_battle": 9999, "tolerance": 1.0, "scenes": {},
        "npcs": {"11": {"spawn": None, "death": None, "hp": [[0, 100]]},
                 "22": {"spawn": None, "death": 60.0, "hp": [[0, 100], [30, 50], [60, 0]]},
                 "33": {"spawn": 30.5, "death": 40.0, "hp": [[30.5, 100], [40, 0]]}},
        "events": [[0.0, "sequence", 2], [5.0, "talk", 100], [30.0, "sequence", 3], [30.5, "spawn", 33],
                   [60.0, "sequence", 4], [60.0, "won"]],
    }

    def run_script(self, half):
        try:
            import lupa  # noqa: F401
        except ImportError:
            self.skipTest("lupa isn't installed")
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "9999.lua"
            script.write_text(self.SCRIPT.replace("HALF", str(half)))
            original = battle_sim.dropin_layouts
            battle_sim.dropin_layouts = lambda: {11, 22, 33}
            try:
                return battle_sim.simulate(self.FIXTURE, script)
            finally:
                battle_sim.dropin_layouts = original

    def test_matches(self):
        result = self.run_script(50)
        self.assertTrue(result.ok, battle_sim.format_results([result], verbose=True))
        self.assertEqual(len(result.matched), 6)

    def test_late_wave(self):
        # At 25% the wave comes 15 s late; the add then falls 15 s late too, but the boss still falls at 60 s.
        result = self.run_script(25)
        self.assertFalse(result.ok)
        self.assertIn("sequence 3: 45.0 s, retail 30.0 s", result.problems)

    def test_spawned_npcs_have_no_health_on_the_next_update(self):
        # The server spawns what onCommence asked for after the first update, so that update has no health for it:
        # a script treating a missing health as 0 (Duty, Honor, Country's Garibald, 2026-10-20) jumps ahead.
        self.SCRIPT = self.SCRIPT.replace(
            "function onUpdate(director, health, player_health, info) BATTLE:update(director, health, player_health, info) end",
            "function onUpdate(director, health, player_health, info)\n"
            "    if not EARLY and (health[22] or 0) <= 50 then EARLY = true; director:set_sequence(3) end\n"
            "    BATTLE:update(director, health, player_health, info)\nend")
        result = self.run_script(50)
        self.assertFalse(result.ok)
        self.assertIn("sequence 3: 0.0 s, retail 30.0 s", result.problems)

    def test_fixture_from_run(self):
        run = {
            "Actors": {"1": {"Kind": "battle npc", "LayoutId": 22, "MaxHp": 1000, "Seen": 1.0, "Died": 62.0},
                       "2": {"Kind": "battle npc", "LayoutId": 33, "MaxHp": 100, "Seen": 40.0, "Died": 52.0}},
            "Samples": [{"S": 10.0, "Id": 1, "Hp": 1000}, {"S": 40.0, "Id": 1, "Hp": 500},
                        {"S": 60.0, "Id": 1, "Hp": 0}, {"S": 50.0, "Id": 2, "Hp": 0}],
            "Actions": [],
            "Events": [{"S": 2.0, "Kind": "sequence", "Text": "0x80060025 sequence 1"},
                       {"S": 10.0, "Kind": "scene", "Text": "event 0x80060025 scene 60000 flags 0x40000"},
                       {"S": 10.0, "Kind": "sequence", "Text": "0x80060025 sequence 2"},
                       {"S": 15.0, "Kind": "battle talk", "Text": "text 100 name 1 icon 2 4000 ms"},
                       {"S": 62.0, "Kind": "scene", "Text": "event 0x80060025 scene 60001 flags 0x40000"},
                       {"S": 63.0, "Kind": "sequence", "Text": "0x80060025 sequence 254"}],
        }
        fixture = battle_sim.fixture_from_run(run, 9999)
        self.assertEqual(fixture["events"], [[0.0, "sequence", 2], [5.0, "talk", 100], [30.0, "spawn", 33],
                                             [52.0, "won"]])
        # Its HP is kept too (since 2026-11-17), so a script reading `info[layout].hp` sees an HP.
        self.assertEqual(fixture["npcs"]["22"], {"spawn": None, "death": 50.0, "hp": [[0.0, 100.0], [30.0, 50.0],
                                                                                    [50.0, 0.0]], "max_hp": 1000})
        self.assertEqual(fixture["npcs"]["33"]["death"], 40.0)  # its health reached 0 before its Defeated

    def test_a_death_from_its_status(self):
        # Notorious Biggs's boss (Bob's Chronofoil capture da424662, 2026-11-12): the killing blow's HP never came, only
        # his status (ActorControl 2 with 2: dead) and Defeated 2.1 s after it. He fell with the status.
        run = {
            "Actors": {"1": {"Kind": "battle npc", "LayoutId": 22, "MaxHp": 1000, "Seen": 1.0, "Died": 62.1}},
            "Samples": [{"S": 10.0, "Id": 1, "Hp": 1000}, {"S": 59.9, "Id": 1, "Hp": 2},
                        {"S": 62.1, "Id": 1, "Hp": 0, "Dead": True}],
            "Actions": [],
            "Controls": [{"S": 60.0, "Id": 1, "Category": 2, "Params": [2, 0, 0, 0], "Packet": "ActorControl"},
                         {"S": 61.0, "Id": 1, "Category": 2, "Params": [1, 0, 0, 0], "Packet": "ActorControl"}],
            "Events": [{"S": 10.0, "Kind": "scene", "Text": "event 0x80060025 scene 60000 flags 0x40000"},
                       {"S": 10.0, "Kind": "sequence", "Text": "0x80060025 sequence 2"}],
        }
        fixture = battle_sim.fixture_from_run(run, 9999)
        self.assertEqual(fixture["npcs"]["22"]["death"], 50.0)

    def test_fixture_onsetup_sequence_and_repeated_layout(self):
        # Trial by Wind: sequence 1 0.4 s before the fight starts (the script's onSetup), and a layout ID spawned a
        # second time while the first is still standing.
        run = {
            "Actors": {"2": {"Kind": "battle npc", "LayoutId": 22, "MaxHp": 30, "Seen": 15.0},
                       "1": {"Kind": "battle npc", "LayoutId": 22, "MaxHp": 30, "Seen": 0.5}},
            "Samples": [],
            "Actions": [],
            "Events": [{"S": 0.7, "Kind": "sequence", "Text": "0x80060036 sequence 1"},
                       {"S": 1.1, "Kind": "scene", "Text": "event 0x80060036 scene 60000 flags 0x40000"},
                       {"S": 1.1, "Kind": "sequence", "Text": "0x80060036 sequence 2"}],
        }
        fixture = battle_sim.fixture_from_run(run, 9999)
        self.assertEqual(fixture["events"], [[0.0, "sequence", 2], [13.9, "spawn", 22]])
        self.assertIsNone(fixture["npcs"]["22"]["spawn"])


class LintTest(unittest.TestCase):
    def test_timeline_actions(self):
        timeline = {"autoattack_action_id": 870, "timepoints": [{"data": {"type": "action", "action_id": 739}},
                                                                {"data": {"type": "invulnerability"}}],
                    "rotation": {"actions": [{"action": 9}]}, "recorded_amounts": {"21": {"npcs": 1}}}
        self.assertEqual(lint.timeline_actions(timeline), {870, 739, 9, 21})

    def test_a_call_the_server_hasn_t_got(self):
        # What an upstream merge renames (`change_territory_house`, gone since) or a script misspells.
        known = lint.server_names(['methods.add_method_mut(\n    "finish_event", |..|', 'fields.add_field_method_get("level", ..)'])
        self.assertEqual(known, {"finish_event", "level"})
        scripts = {"a.lua": "function D:own() end\nD:own() player:finish_event() -- player:nope()\nlocal x = player.level",
                   "b.lua": "player:change_territory_house(1) if player.lvl then end ('x'):rep(2)"}
        self.assertEqual(lint.unknown_calls(scripts, known), [
            "b.lua: player.lvl isn't anything the server has",
            "b.lua: player:change_territory_house isn't anything the server has"])

    def test_quest_battle_npcs_against_retail_spawns(self):
        # Fool Me Twice (quest battle 63): retail's boss rode a Magitek Reaper (Mount 14, Bob's Chronofoil capture
        # da424662); the layer had no mount and Kawari's stood on foot (Bob's bundle 20261114-015635).
        boss = {"base": 1988, "name": 2092, "level": 46, "hp": 6540, "flags": 3, "display": 262146, "mount": 14,
                "model_chara": 0, "visits": 3}
        lancer = {"base": 1990, "name": 1811, "level": 42, "hp": 572, "flags": 3, "display": 262146, "mount": 0,
                  "model_chara": 0, "visits": 3}
        registry = {"308": {"4270036": boss, "4270060": lancer}}
        data = {"base_id": 1988, "name_id": 2092, "level": 46, "hp": 6540, "hostile": True, "type": "battle_npc",
                "character_data_flags": 3, "display_flags": 262146}
        dropins = {"lak_l1f1_planmap.json": {"layers": [{"name": "QB_GaiUsc604_001", "objects": [
            {"layout_id": 4270036, "data": data}]}]}}
        problems = lint.spawn_differences(registry, dropins)
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("4270036 has mount 0, retail spawned it with 14", problems[0])
        self.assertIn("retail spawned battle NPC 4270060", problems[1])

        data["mount"] = 14
        dropins["lak_l1f1_planmap.json"]["layers"][0]["objects"].append(
            {"layout_id": 4270060, "data": dict(data, base_id=1990, name_id=1811, level=42, hp=572, mount=None)})
        self.assertEqual(lint.spawn_differences(registry, dropins), [])
        # Not hostile in the layer, aggressive on retail.
        data["character_data_flags"], data["hostile"] = 0, False
        self.assertIn("has flags 0, retail spawned it with 3", lint.spawn_differences(registry, dropins)[0])

    def test_spawn_fields_read_retail_offsets(self):
        from questkit import chronofoil_spawns
        import struct
        data = bytearray(16 + 620)
        data[8] = 3
        struct.pack_into("<III", data, 16 + 48, 1988, 2092, 4270036)
        struct.pack_into("<I", data, 16 + 76, 6540)
        struct.pack_into("<I", data, 16 + 84, 262146)
        struct.pack_into("<H", data, 16 + 100, 14)
        data[16 + 118] = 46
        self.assertEqual(chronofoil_spawns.spawn_fields(bytes(data)),
                         {"base": 1988, "name": 2092, "level": 46, "hp": 6540, "flags": 3, "display": 262146,
                          "mount": 14, "model_chara": 0})

    def test_repository_is_clean(self):
        report = lint.run()
        self.assertTrue(report.ok, lint.format_report(report))
        self.assertIn(870, lint.scripted_actions())


class MountTest(unittest.TestCase):
    # Every Little Thing She Does Is Magitek (1005): Wedge's scene 9 puts the player on the reaper (Mount 14, retail's
    # Mount packet as it ends); the third event range's scene yields 232 and the server takes them off, then resumes
    # (Bob's Chronofoil captures da424662 and d1c46dff; bundle 20261114-033457).
    SCRIPT = """
function onTalk(target, player) player:play_scene(9, 0x2000, {}) end
function onEnterTrigger(player, arg) player:play_scene(27, 0x2001, {}) end
function onReturn(scene, results, player)
    if scene == 9 then MOUNT_SCRIPT(player) end
    if scene == 27 then player:quest_sequence(EVENT_ID, 8) end
    player:finish_event()
end
function onYield(scene, id, results, player) error("the server answers yield 232, not the script") end
"""

    def run_steps(self, mounts: bool):
        script = self.SCRIPT.replace("MOUNT_SCRIPT(player)", "player:mount(14)" if mounts else "")
        quest = {"quest": QUEST, "script": "X", "params": {}, "from": {"sequence": 4}, "steps": [
            {"talk": 1006559, "scenes": [{"scene": 9, "flags": "0x2000", "results": [0, 0]}],
             "effects": [{"mount": 14}] if mounts else [], "expect": {"sequence": 4}},
            {"range": 4322858, "scenes": [{"scene": 27, "flags": "0x2001", "results": [], "yield": True,
                                           "yield_id": 232, "resume": [], "after": {"results": [0, 0]}}],
             "effects": [{"dismount": 1}] if mounts else [], "expect": {"sequence": 8}}]}
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "x.lua"
            path.write_text(script)
            return replay.run(quest, path)

    def test_mounted_by_the_event_and_off_at_yield_232(self):
        result = self.run_steps(mounts=True)
        self.assertTrue(result.ok, replay.format_results([result]))

    def test_yield_232_on_foot_only_resumes(self):
        result = self.run_steps(mounts=False)
        self.assertTrue(result.ok, replay.format_results([result]))

    def test_a_script_that_never_mounts_is_caught(self):
        script_result = self.run_steps(mounts=False)
        quest_effects = [{"mount": 14}]
        self.assertNotEqual(script_result.steps[0].outcome.get("effects", []), quest_effects)


class TravelTest(unittest.TestCase):
    # Every Little Thing She Does Is Magitek (1005), as kawari-questdump lists the client's script: Slafborn's question
    # is scenes 2, 4 and 8 (and 51), the client accepts him in sequences 0, 1, 3 and 255; Connor's capture e834e436
    # recorded his ride in 3 only, and before the quest was accepted he wouldn't take Bob in (bundle 20261114-024122).
    LISTING = """
== GaiUsc605:OnScene00002  [function 0.0.2, 3 params]
   methods  LookAt, PlayActionTimeline, Talk, YesNo
   fields   ACTION_TIMELINE_EVENT_ADD_TALK, TEXT_GAIUSC605_01005_SLAFBORN_000_005, TEXT_GAIUSC605_01005_Q1_000_000
== GaiUsc605:OnScene00003  [function 0.0.3, 3 params]
   methods  Talk
   fields   TEXT_GAIUSC605_01005_WEDGE_000_010
== GaiUsc605:OnScene00004  [function 0.0.4, 3 params]
   methods  LookAt, PlayActionTimeline, Talk, YesNo
   fields   ACTION_TIMELINE_EVENT_ADD_TALK, TEXT_GAIUSC605_01005_SLAFBORN_000_005, TEXT_GAIUSC605_01005_Q1_000_000
== GaiUsc605:OnScene00008  [function 0.0.8, 3 params]
   methods  LookAt, PlayActionTimeline, Talk, YesNo
   fields   ACTION_TIMELINE_EVENT_ADD_TALK, TEXT_GAIUSC605_01005_SLAFBORN_000_005, TEXT_GAIUSC605_01005_Q1_000_000
== GaiUsc605:IsAcceptEvent  [function 0.1.1, 5 params]
      6  GETTABLE   R7 = R0["SEQ_0"]
      9  GETTABLE   R7 = R0["ACTOR0"]
     30  GETTABLE   R7 = R0["ACTOR1"]
     35  GETTABLE   R7 = R0["SEQ_1"]
     38  GETTABLE   R7 = R0["ACTOR2"]
     59  GETTABLE   R7 = R0["ACTOR1"]
     64  GETTABLE   R7 = R0["SEQ_3"]
     70  GETTABLE   R7 = R0["ACTOR1"]
== GaiUsc605:IsAnnounce  [function 0.1.2, 5 params]
"""

    def test_client_script(self):
        from questkit import travel
        client = travel.read_client_script(self.LISTING)
        self.assertEqual(client.copies(8), [2, 4, 8])
        self.assertTrue(client.asks(8))
        self.assertFalse(client.asks(3))
        self.assertEqual(client.speaker(8), "SLAFBORN")
        self.assertEqual(client.accepted, {0: ["ACTOR0", "ACTOR1"], 1: ["ACTOR2", "ACTOR1"], 3: ["ACTOR1"]})

    def test_recorded_ride_and_its_copies(self):
        from questkit import travel
        fixture = {"steps": [
            {"talk": 1006555, "what": "ACTOR0", "scenes": [{"scene": 0, "flags": "0x2000", "results": [1]}],
             "expect": {"sequence": 1, "vars": "000000000000", "notices": []}},
            {"talk": 1006530, "what": "ACTOR1", "scenes": [{"scene": 8, "flags": "0x2000", "results": [1, 0, 0]}],
             "effects": [{"zone": 156}], "expect": {"sequence": 1, "vars": "000000000000", "notices": []}},
            {"talk": 1006557, "what": "ACTOR2", "scenes": [{"scene": 3, "flags": "0x2000", "results": [0]}],
             "effects": [{"zone": 156}], "expect": {"sequence": 2, "vars": "000000000000", "notices": [[0, []]]}},
        ]}
        rides = travel.recorded_travel(fixture)
        self.assertEqual([(r["actor"], r["sequence"], r["scene"], r["flags"]) for r in rides],
                         [("ACTOR1", 1, 8, 0x2000)])  # a step that moves the quest on isn't a ride
        # The copies to the sequences the script doesn't answer, in order; too few: by numbering.
        self.assertEqual(travel.assign([2, 4], [0, 1]), ({0: 2, 1: 4}, []))
        self.assertEqual(travel.assign([4], [0, 1]), ({0: 4}, [1]))

    def test_shipped_rides_replay(self):
        # The rides in resources/data/quest_travel.json each have a fixture of theirs ("travel": true) that replays.
        from questkit import travel
        data = json.loads(travel.OUT.read_text())
        travel_fixtures = {json.loads(p.read_text())["quest"] for p in repo.FIXTURES.glob("*.json")
                           if json.loads(p.read_text()).get("travel")}
        for quest in data:
            self.assertIn(int(quest), travel_fixtures, f"quest {quest}'s rides have no travel fixture")


class SideTalkTest(unittest.TestCase):
    """questkit sidetalk: the scene of each talk a script leaves unanswered, from a made-up quest laid out as the
    client's scripts are (343's shape: the objective's NPC then the bystanders, sequence by sequence)."""

    @staticmethod
    def _client(scenes: dict):
        from questkit import travel
        text = ""
        for number, (methods, speaker) in scenes.items():
            fields = f"TEXT_MADEUP000_00001_{speaker}_000_00{number % 10}" if speaker else ""
            text += (f"== MadeUp000:OnScene{number:05d}  [function 0.0.{number}, 3 params]\n"
                     + (f"   methods  {methods}\n" if methods else "") + (f"   fields   {fields}\n" if fields else ""))
        return travel.read_client_script(text)

    @staticmethod
    def _sheet(rows: list, labels: dict):
        return {"listeners": [{"listener": base, "spawn_sequence": sequence, "quest_uint8a": kind}
                              for sequence, base, kind in rows],
                "params": [{"name": f"ACTOR{i}", "value": base, "label": label}
                           for i, (base, label) in enumerate(labels.items())],
                "issuer_start": {"value": 1000001}}

    PLAIN = "TurnTo, WaitForTurn, PlayActionTimeline, Talk"
    OFFER = [{"talk": 1000001, "scenes": [{"scene": 0}, {"scene": 1}], "expect": {"sequence": 1}}]

    def test_a_scene_whose_fields_line_is_empty(self):
        # The harness's listings of quests 52 and 54 (2026-12-16) had "fields" with nothing after it, and sidetalk
        # stopped there.
        from questkit import travel
        client = travel.read_client_script("== MadeUp000:OnScene00003  [function 0.0.3, 3 params]\n"
                                           "   methods  LookAt\n   fields   \n")
        self.assertEqual(client.scenes[3], (("LookAt",), ()))

    def test_lining_up(self):
        from questkit import sidetalk
        blocks = [{"base": None}, {"base": 1000002}, {"base": 5000000}, {"base": 1000003}]
        # Three scenes: the offer's, then one for each NPC (the listener that isn't one may have none.)
        self.assertEqual(sidetalk.line_up(3, blocks, lambda i, j: True), [{0, 1}, {1, 2, 3}, {3}])
        self.assertEqual(sidetalk.line_up(3, blocks, lambda i, j: (i, j) != (0, 1)), [{0}, {1}, {3}])
        # Fewer scenes than NPCs don't line up.
        self.assertIsNone(sidetalk.line_up(1, blocks, lambda i, j: True))

    def test_bystanders_lines_and_silences(self):
        from questkit import sidetalk
        # Sequence 1: the sergeant (a recorded step), a private with a line, one with none. Sequence 2: the same
        # three with the sergeant's and the first private's lines, no step recorded.
        sheet = self._sheet([(1, 1000002, 1), (1, 1000003, 1), (1, 1000004, 1),
                             (2, 5000000, 10), (2, 1000002, 1), (2, 1000003, 1), (2, 1000004, 1),
                             (255, 1000005, 1)],
                            {1000002: "sergeant", 1000003: "private", 1000004: "private", 1000005: "captain"})
        client = self._client({0: ("QuestOffer", None), 1: ("Talk, QuestAccepted", "CAPTAIN"),
                               2: (self.PLAIN, "SGT"), 3: (self.PLAIN, "PVT"), 4: ("", None),
                               5: (self.PLAIN, "SGT"), 6: (self.PLAIN, "PVT"), 7: ("", None),
                               8: ("Talk, QuestReward", "CAPTAIN")})
        fixtures = [{"steps": self.OFFER + [
            {"talk": 1000002, "scenes": [{"scene": 2}], "expect": {"sequence": 2}},
            {"scenes": [], "expect": {"sequence": 255}},
            {"talk": 1000005, "scenes": [{"scene": 8}], "expect": {"sequence": 255}}]}]
        wanted = [(1, 1000003), (1, 1000004), (2, 1000002), (2, 1000003), (2, 1000004)]
        scenes, why, sure = sidetalk.infer(sheet, client, fixtures, "", set(), wanted)
        self.assertEqual(why, [])
        self.assertEqual(scenes, {(1, 1000003): 3, (1, 1000004): None, (2, 1000002): 5, (2, 1000003): 6,
                                  (2, 1000004): None})
        # A line the script plays itself isn't given again.
        scenes, _, _ = sidetalk.infer(sheet, client, fixtures, "play(player, 6, HIDE_HOTBAR)", set(), wanted)
        self.assertIsNone(scenes[(2, 1000003)])

    def test_what_cant_be_told_is_left(self):
        from questkit import sidetalk
        # Two NPCs, three scenes, no names to go by: the middle one could be either's.
        sheet = self._sheet([(1, 1000002, 1), (1, 1000003, 1)], {})
        client = self._client({0: ("QuestOffer", None), 1: (self.PLAIN, "NPC"), 2: (self.PLAIN, "NPC"),
                               3: (self.PLAIN, "NPC")})
        fixtures = [{"steps": [{"talk": 1000001, "scenes": [{"scene": 0}], "expect": {"sequence": 1}}]}]
        scenes, why, _ = sidetalk.infer(sheet, client, fixtures, "", set(), [(1, 1000002), (1, 1000003)])
        self.assertEqual(scenes, {})
        self.assertEqual(len(why), 2)
        # An emote's NPC with a line before it and one after: the script's to tell apart.
        sheet = self._sheet([(1, 1000002, 1), (1, 1000002, 2)], {})
        fixtures = [{"steps": [{"talk": 1000001, "scenes": [{"scene": 0}], "expect": {"sequence": 1}},
                               {"emote": [59, 1000002], "scenes": [{"scene": 2}], "expect": {"sequence": 1}}]}]
        scenes, why, _ = sidetalk.infer(sheet, client, fixtures, "", set(), [(1, 1000002)])
        self.assertEqual(scenes, {})
        self.assertIn("around their emote", why[0])

    def test_shipped_lines_play(self):
        # Every line in resources/data/quest_side_talks.json, talked to through its quest's script as the server
        # runs it (SideTalk.lua after it): that scene, with HIDE_HOTBAR, and the talk ends.
        from questkit import sidetalk
        self.assertEqual(sidetalk.played_problems(), [])
        self.assertGreater(len(json.loads(sidetalk.OUT.read_text())), 30)

    def test_hand_readings(self):
        # Every talk read by hand is in the shipped file as read (a line, or nothing for an NPC with none), and
        # nothing is left unanswered.
        from questkit import sidetalk
        hand = json.loads(sidetalk.HAND.read_text())
        data = json.loads(sidetalk.OUT.read_text())
        for quest, reading in hand.items():
            self.assertTrue(reading["why"])
            shipped = {str(e["actor"]): e["scenes"] for e in data.get(quest, [])}
            for actor, lines in reading["lines"].items():
                for sequence, line in lines.items():
                    self.assertEqual(shipped.get(actor, {}).get(sequence), line, f"quest {quest}: {actor}")
        self.assertEqual(json.loads(sidetalk.KNOWN.read_text()), [])
        # A line for before a salute and one for after it (3872's privates), told apart by the quest's flags.
        private = next(e for e in data["3872"] if e["actor"] == 1006648)
        self.assertEqual(private["scenes"]["2"], {"scene": 9, "after": 11, "var": 5, "mask": 0x80})

    def test_a_script_that_answers_keeps_its_answer(self):
        # Biggs in 1005's sequence 4 has a side line (scene 11); Wedge there is the step (scene 9), the script's.
        from questkit import harness
        script = next(repo.QUEST_SCRIPTS.rglob("*_01005.lua"))
        params = json.loads((repo.FIXTURES / "1005.json").read_text())["params"]
        for base, scene in ((params["ACTOR6"], 11), (params["ACTOR4"], 9)):
            probe = harness.Harness(script, 1005, params)
            probe.world.quests[1005] = harness.Quest(4, [0] * 6)
            self.assertEqual([p["scene"] for p in probe.talk(base, {}, [])["played"]][:1], [scene])


class UltimateWeaponExitsTest(unittest.TestCase):
    """The Ultimate Weapon (4522): the Praetorium lets out at POPRANGE0 (9168838: (-817.5, -344.13, 0.0)), by the way
    into the Porta Decumana; the Porta Decumana at POPRANGE2 ((-690, -185.73, 480)), as ZoneInit had it in all of
    Bob's captures (9ba7d981, 50e72631, 6320ae56). Kawari let the Praetorium out at the second (Bob's mark of
    2026-11-27: "the ending segment of the trial porta decumana not the transition area")."""

    def exit_after(self, sequence, content):
        from questkit import harness
        script = next(repo.QUEST_SCRIPTS.rglob("*_04522.lua"))
        params = json.loads((repo.FIXTURES / "4522.json").read_text())["params"]
        probe = harness.Harness(script, 4522, params)
        probe.world.quests[4522] = harness.Quest(sequence, [0] * 6)
        probe.duty_cleared(params[content])
        exits = [task.args[1:] for task in probe.tasks if task.kind == "call" and task.args[0] == "set_duty_exit"]
        return params["TERRITORYTYPE0"], [(zone, (at["x"], at["y"], at["z"])) for zone, at, *_ in exits]

    def test_the_passage_goes_between_the_duties(self):
        # The passage to the Praetorium (EOBJECT1) asks (the client's YesNo scenes 14, 18, 23) and goes to POPRANGE0
        # before the Porta Decumana, POPRANGE2 after it (Bob's marks of 2026-11-27); "no" stays.
        from questkit import harness
        script = next(repo.QUEST_SCRIPTS.rglob("*_04522.lua"))
        params = json.loads((repo.FIXTURES / "4522.json").read_text())["params"]
        for sequence, scene, pop, yes in ((3, 14, "POPRANGE0", 1), (4, 18, "POPRANGE0", 1), (6, 23, "POPRANGE2", 1),
                                          (4, 18, None, 0)):
            probe = harness.Harness(script, 4522, params)
            probe.world.quests[4522] = harness.Quest(sequence, [0] * 6)
            outcome = probe.talk(params["EOBJECT1"], {scene: [yes]})
            self.assertEqual([p["scene"] for p in outcome["played"]], [scene])
            moves = [t.args[1:] for t in probe.tasks if t.kind == "call" and t.args[0] == "change_territory_pop_range"]
            self.assertEqual(moves, [(params["TERRITORYTYPE0"], params[pop])] if pop else [])

    def test_each_duty_lets_out_where_retails_did(self):
        zone, exits = self.exit_after(2, "INSTANCEDUNGEON0")
        self.assertEqual(exits, [(zone, (-817.5, -344.13, 0.0))])
        zone, exits = self.exit_after(4, "INSTANCEDUNGEON1")
        self.assertEqual(exits, [(zone, (-690.0, -185.73, 480.0))])


class GreatestStoryTest(unittest.TestCase):
    """The Greatest Story Never Told (1437) off retail's one path (capture dba9b575: groups 2, 2 and 3): the other
    groups, another company's object, the wrong emote, and what the harness gives a script that rolls or reads the
    game's data."""

    def setUp(self):
        from questkit import harness
        self.harness = harness
        self.script = next(repo.QUEST_SCRIPTS.rglob("*_01437.lua"))
        self.params = json.loads((repo.FIXTURES / "1437.json").read_text())["params"]

    def probe(self, sequence, variables, spelled=None):
        probe = self.harness.Harness(self.script, 1437, self.params)
        probe.world.quests[1437] = self.harness.Quest(sequence, list(variables))
        probe.game = {"emote_spelled_by": spelled or {}}
        return probe

    @staticmethod
    def scenes(outcome):
        return [p["scene"] for p in outcome["played"]]

    def test_only_the_rolled_group_answers(self):
        p = self.params
        # Second puzzle, group 3: EOBJECT7-9 are scenes 25, 27, 29, then the bar and the scene after it.
        for index, name in enumerate(("EOBJECT7", "EOBJECT8", "EOBJECT9")):
            probe = self.probe(3, [0, 0, 0x13, 0, 0, 0])
            self.assertEqual(self.scenes(probe.talk(p[name], {}, [])), [25 + 2 * index, 26 + 2 * index])
            self.assertEqual(probe.state()["sequence"], 4)
            self.assertEqual(probe.state()["vars"], "001000000000")
        probe = self.probe(3, [0, 0, 0x13, 0, 0, 0])
        self.assertEqual(self.scenes(probe.talk(p["EOBJECT4"], {}, [])), [])
        # Fourth puzzle: group 1 is the message itself (scene 61), group 2 EOBJECT20 (62).
        for group, name, scene in ((1, "EOBJECT0", 61), (2, "EOBJECT20", 62)):
            probe = self.probe(7, [0, 0, 0x10 | group, 0, 0, 0])
            self.assertEqual(self.scenes(probe.talk(p[name], {}, [])), [scene])
            self.assertEqual(probe.state()["sequence"], 8)
        probe = self.probe(7, [0, 0, 0x12, 0, 0, 0])
        self.assertEqual(self.scenes(probe.talk(p["EOBJECT21"], {}, [])), [])

    def test_a_cancelled_scene_changes_nothing(self):
        p = self.params
        # Another company's place: the client's scene cancels itself (error code 50), so no bar and no progress.
        probe = self.probe(3, [0, 0, 0x12, 0, 0, 0])
        outcome = probe.talk(p["EOBJECT5"], {"21": {"results": [0, 0], "error": 50}}, [])
        self.assertEqual(self.scenes(outcome), [21])
        self.assertEqual(probe.state()["sequence"], 3)
        # Another company's explorer.
        probe = self.probe(1, [0] * 6)
        outcome = probe.talk(p["ACTOR3"], {"4": {"results": [0, 0], "error": 50}}, [])
        self.assertEqual(self.scenes(outcome), [4])
        self.assertEqual(probe.state(), {"sequence": 1, "vars": "000000000000"})

    def test_the_emote_is_the_one_the_objects_clue_spells(self):
        p = self.params
        # EOBJECT17: group 3, the second company's: line 140 + 3 * 1 + 2.
        spelled = {"TEXT_SUBFST999_01437_IBUN01437_000_145": 26}
        probe = self.probe(5, [0, 0, 0x13, 0, 0, 0], spelled)
        self.assertEqual(self.scenes(probe.emote(21, p["EOBJECT17"], {}, [])), [])
        self.assertEqual(probe.state()["sequence"], 5)
        self.assertEqual(self.scenes(probe.emote(26, p["EOBJECT17"], {}, [])), [53])
        self.assertEqual(probe.state()["sequence"], 6)
        # Not the group's object: nothing, whatever the emote.
        probe = self.probe(5, [0, 0, 0x11, 0, 0, 0], spelled)
        self.assertEqual(self.scenes(probe.emote(26, p["EOBJECT17"], {}, [])), [])
        # A clue the server can't read an emote from lets any through.
        probe = self.probe(5, [0, 0, 0x13, 0, 0, 0])
        self.assertEqual(self.scenes(probe.emote(5, p["EOBJECT17"], {}, [])), [53])

    def test_a_roll_needs_the_steps_numbers(self):
        p = self.params
        probe = self.probe(2, [0, 0x10, 0, 0, 0, 0])
        with self.assertRaises(self.harness.HarnessError):
            probe.talk(p["ACTOR0"], {}, [])
        probe = self.probe(2, [0, 0x10, 0, 0, 0, 0])
        probe.random = [1]
        probe.talk(p["ACTOR0"], {}, [])
        self.assertEqual(probe.state(), {"sequence": 3, "vars": "000011000000"})


class ClientCheckTest(unittest.TestCase):
    """questkit clientcheck against a made-up client listing laid out as kawari-questdump writes them."""

    LISTING = """; scenes: Npc:OnScene00000, Npc:OnScene00001, Npc:OnScene00002
== Npc:OnScene00000  [function 0.0.1]
== Npc:OnScene00001  [function 0.0.2]
== Npc:OnScene00002  [function 0.0.3]
== <main>/<anonymous 1>  [function 0.1]
      4  SETTABLE   R0["MAIN_MENU_RESULT_MENU"] = 1
      6  SETTABLE   R0["MAIN_MENU_RESULT_SPECIALSHOP"] = 2
"""

    def _setup(self, root: Path, lua: str) -> Path:
        from questkit import clientcheck  # noqa: F401

        scripts = root / "scripts"
        (scripts / "events" / "custom" / "001").mkdir(parents=True)
        (scripts / "events" / "custom" / "001" / "Npc_00107.lua").write_text(lua)
        dumps = root / "dumps" / "custom"
        (dumps / "001").mkdir(parents=True)
        (dumps / "001" / "Npc_00107.txt").write_text(self.LISTING)
        (dumps / "001" / "Npc_00107.json").write_text(json.dumps({"params": [{"name": "ACTOR0", "value": 10}]}))
        (dumps / "index.json").write_text(json.dumps([{
            "name": "Npc_00107", "handler_id": 720896 + 107, "path": "001/Npc_00107.luab",
            "server_script": "events/custom/001/Npc_00107.lua", "on_server": True, "found": True}]))
        return scripts

    def test_agrees(self):
        from questkit import clientcheck

        lua = ("SCENE_GREETING = 00000\nSCENE_MENU = 00001\nSCENE_GIVE = 00002\nSCENE_UNUSED = 00009\n"
               "MAIN_MENU_RESULT_SPECIALSHOP = 2\n"
               "function onTalk(target, player) player:play_scene(SCENE_MENU, HIDE_HOTBAR, {0}) end\n"
               "function more(player) play(player, SCENE_GREETING) play(player, SCENE_GIVE) end\n"
               "-- 255 is Kawari's, not a scene\nSCENE_RETURNED_FROM_NEST = 255\nlocal x = ACTOR0\n")
        with tempfile.TemporaryDirectory() as tmp:
            scripts = self._setup(Path(tmp), lua)
            checks, missing = clientcheck.collect(Path(tmp) / "dumps", scripts)
        self.assertEqual(missing, [])
        self.assertEqual(len(checks), 1)
        self.assertFalse(checks[0].issues, checks[0])
        self.assertEqual(checks[0].played, [0, 1, 2])

    def test_talks_table(self):
        # A script that plays its scenes from a TALKS table (the Arcanist and Summoner quests of 2026-11-12.)
        from questkit import clientcheck

        lua = ("TALKS = {\n    { seq = nil, who = ACTOR0, scenes = { 0, 1 }, go_on = offered },\n"
               "    { seq = 1, who = ACTOR0, scenes = { 2 } },\n}\n")
        with tempfile.TemporaryDirectory() as tmp:
            scripts = self._setup(Path(tmp), lua)
            checks, _ = clientcheck.collect(Path(tmp) / "dumps", scripts)
        self.assertEqual(checks[0].played, [0, 1, 2])
        self.assertEqual(checks[0].unplayed, [])

    def test_finds_what_disagrees(self):
        from questkit import clientcheck

        lua = ("SCENE_GREETING = 00000\nSCENE_SHOP = 00010\nMAIN_MENU_RESULT_SPECIALSHOP = 3\n"
               "function onTalk(target, player) play(player, SCENE_GREETING) play(player, SCENE_SHOP) end\n"
               "-- TODO: how is his shop menu brought up?\nlocal x = ACTOR1\n")
        with tempfile.TemporaryDirectory() as tmp:
            scripts = self._setup(Path(tmp), lua)
            checks, _ = clientcheck.collect(Path(tmp) / "dumps", scripts)
            text = clientcheck.report(checks, [])
        check = checks[0]
        self.assertEqual(check.unknown_scenes, [10])
        self.assertEqual(check.unplayed, [1, 2])
        self.assertEqual(check.constant_mismatches, [("MAIN_MENU_RESULT_SPECIALSHOP", 3.0, 2.0)])
        self.assertEqual(check.unknown_params, ["ACTOR1"])
        self.assertEqual(len(check.notes), 1)
        self.assertIn("needs a look", text)


class PublicSourcesTest(unittest.TestCase):
    """Boss Mod's modules and cactbot's timelines, read into numbers (made-up module and timeline)."""

    MODULE = """namespace BossMod.Made.Up;

public enum OID : uint
{
    Boss = 0x1234,
    Helper = 0x233C,
    SomeAdd = 0x1235,
}

public enum AID : uint
{
    AutoAttack = 870, // Boss->player, no cast, single-target
    BigCone = 5001, // Boss->self, 4.0s cast, range 12 90-degree cone
    Ring = 5002, // Helper->self, 5.0s cast, range 5-20 donut
    Guess = 5003, // Boss->self, 3.0s cast, range 8 ?-degree cone
    AddHit = 5004, // SomeAdd->player, no cast, single-target
}

class BigCone(BossModule module) : Components.StandardAOEs(module, AID.BigCone, new AOEShapeCone(12, 45.Degrees()));
class Ring(BossModule module) : Components.StandardAOEs(module, AID.Ring, new AOEShapeDonut(5, 20));
class Guess(BossModule module) : Components.StandardAOEs(module, AID.Guess, new AOEShapeCone(8, 30.Degrees())); // TODO: verify angle

[ModuleInfo(BossModuleInfo.Maturity.Verified, GroupType = BossModuleInfo.GroupType.CFC, GroupID = 77, NameID = 99)]
public class MadeUp(ModuleInit init) : BossModule(init, new(10, -20), new ArenaBoundsCircle(20));
"""

    def public(self, folder: Path) -> public_sources.Public:
        checkout = folder / "bossmod" / "BossMod.Modules" / "Made"
        checkout.mkdir(parents=True)
        (checkout / "Up.cs").write_text(self.MODULE, encoding="utf-8")
        cactbot = folder / "cactbot"
        (cactbot / "resources").mkdir(parents=True)
        (cactbot / "resources" / "zone_id.ts").write_text("const data = {\n  'MadeUp': 4242,\n} as const;\n")
        data = cactbot / "ui" / "raidboss" / "data" / "00-made"
        data.mkdir(parents=True)
        (data / "up.ts").write_text("export default { zoneId: ZoneId.MadeUp };\n")
        (data / "up.txt").write_text('hideall "--sync--"\n'
                                     '10.0 "A Name" Ability { id: "1389", source: "A Boss" }\n'
                                     '25.0 "Other Name" Ability { id: "138A", source: "A Boss" }\n'
                                     '40.0 "A Name" Ability { id: "1389", source: "A Boss" }\n'
                                     '70.0 "A Name" Ability { id: "1389", source: "A Boss" } jump 10.0\n')
        out = folder / "out"
        made = public_sources.build(folder / "bossmod", cactbot, out)
        self.assertEqual(made, {"bossmod": 1, "cactbot": 1})
        return public_sources.Public(out)

    def test_module_is_read_as_numbers(self):
        with tempfile.TemporaryDirectory() as folder:
            public = self.public(Path(folder))
            text = (Path(folder) / "out" / "bossmod.json").read_text() + (Path(folder) / "out" / "cactbot.json").read_text()
        for name in ("BigCone", "SomeAdd", "A Name", "Other Name"):
            self.assertNotIn(name, text)
        module, = public.duty(77)
        self.assertEqual(module["oids"], {"Boss": 0x1234, "Helper": 0x233C, "actor4661": 0x1235})
        self.assertEqual(module["arena"], {"x": 10.0, "z": -20.0, "bounds": "circle", "size": [20.0]})
        # Boss Mod's half angle is the server's whole one; a TODO line is its guess.
        self.assertEqual(public.area(5001), {"shape": "cone", "radius": 12.0, "angle": 90.0})
        self.assertEqual(public.cone_angles(), {5001: 90.0})
        self.assertEqual(public.cone_angles(verified_only=False), {5001: 90.0, 5003: 60.0})
        self.assertEqual(public.timing(4242)[0x1389]["every"], 30.0)

    def test_server_data_and_draft(self):
        with tempfile.TemporaryDirectory() as folder:
            public = self.public(Path(folder))
        data = duty_sources.server_data(public)
        self.assertEqual(data["cone_angles"], {"5001": 90.0})
        self.assertEqual(data["donut_holes"], {"5002": 0.25})
        files = duty_sources.draft(77, 4242, public)
        timeline = json.loads(files["Up_4660.json"])
        self.assertEqual(timeline["autoattack_action_id"], 870)
        # The boss's own actions: not the helper's ring, not the add's hit.
        self.assertEqual([entry["action"] for entry in timeline["rotation"]["actions"]], [5001, 5003])
        self.assertIn("Boss Mod's guess", files["README.md"])

    def test_draft_takes_what_the_captures_hold(self):
        class Made:
            id = "madeupcapture"

        def spawn(actor, base, hp):
            return {"e": "spawn", "t": 1.0, "a": actor, "k": "npc", "kind": 2, "base": base, "name": 99, "lv": 50,
                    "hp": hp, "max": hp, "job": 0, "p": [0.0, 0.0, 0.0]}

        def hit(t, actor, action, amount):
            return {"e": "effect", "t": t, "a": actor, "action": action, "type": 1, "seq": 0, "lock": 0.6, "p": None,
                    "r": 0.0, "hits": [{"on": 0, "p": None, "fx": [[3, amount, 0, 0, 0, 0, 0]]}]}

        events = [{"e": "class", "t": 0.0, "a": 0, "job": 19, "lv": 50, "class_lv": 50, "synced": 0},
                  {"e": "zone", "t": 0.5, "territory": 4242, "content": 77},
                  spawn(1, 0x1234, 60000), spawn(2, 0x233C, 1), spawn(3, 555, 3000),
                  {"e": "cast", "t": 9.0, "a": 2, "action": 5002, "type": 1, "time": 5.0, "on": None,
                   "p": [10.0, 0.0, -20.0], "r": 0.0}]
        events += [hit(10.0 + 20 * k, 1, 5001, 900 + k) for k in range(4)]
        events += [hit(11.0, 2, 5002, 700), hit(12.0, 3, 870, 40), hit(15.0, 3, 870, 44), hit(18.0, 3, 870, 48),
                   hit(13.0, 1, 5999, 100), hit(30.0, 3, 6001, 10), {"e": "zone", "t": 200.0, "territory": 1, "content": 0}, hit(201.0, 1, 5001, 5)]
        with tempfile.TemporaryDirectory() as folder:
            public = self.public(Path(folder))
        captured = duty_sources.capture_facts([(Made, events)], 77)
        self.assertEqual((captured["territory"], captured["runs"]), (4242, ["madeupca"]))
        boss = captured["bases"][0x1234]
        self.assertEqual((boss["level"], boss["hp"]), (50, 60000))
        self.assertEqual(boss["actions"][5001], {"uses": 4, "most_hit": 1, "every": 20.0, "players": 902})
        files = duty_sources.draft(77, None, public, captured)
        timeline = json.loads(files["Up_4660.json"])
        self.assertEqual(timeline["recorded_amounts"], {"5001": {"players": 902}, "5999": {"players": 100}})
        self.assertEqual(timeline["rotation"]["actions"][0]["every"], 20.0)
        self.assertIn("60000 HP", timeline["comment"])
        readme = files["README.md"]
        self.assertIn("Helper: 5002", readme)
        self.assertIn("cast from 1 spots (x, z): (10, -20)", readme)
        self.assertIn("not in Boss Mod's module: 5999", readme)
        # The add fought: its own timeline, from the captures alone (the helper has none.)
        add = json.loads(files["Duty77Enemy_555.json"])
        self.assertEqual((add["autoattack_action_id"], add["recorded_amounts"]["870"]), (870, {"players": 44}))
        # Its area attack, once 18 s into its fight (as Castrum Meridianum's casters' were, once or twice a fight from
        # 14 to 46 s in): once a fight and not before then, not every turn it's free (Bob's run of 2026-11-21.)
        self.assertEqual(add["rotation"]["actions"][0],
                         {"action": 6001, "every": 120.0, "first_uses": [18.0], "comment": "1 uses"})
        self.assertEqual(boss["actions"][5999]["every"], 120.0)
        self.assertNotIn("not_before", boss["actions"][5999])
        self.assertNotIn("Duty77Enemy_9020.json", files)

    def test_audit_lists_what_a_timeline_never_mentions(self):
        with tempfile.TemporaryDirectory() as folder:
            public = self.public(Path(folder))
            repo = Path(folder) / "repo"
            (repo / "resources" / "timelines").mkdir(parents=True)
            (repo / "resources" / "scripts" / "content").mkdir(parents=True)
            (repo / "resources" / "data").mkdir(parents=True)
            (repo / "resources" / "timelines" / "MadeUp_4660.json").write_text(json.dumps(
                {"autoattack_action_id": 870, "rotation": {"actions": [{"action": 5001}]}, "comment": ""}))
            (repo / "resources" / "data" / "action_areas.json").write_text(json.dumps({"cone_angles": {"5001": 60}}))
            report = duty_sources.audit(repo, public)
        self.assertIn("never mentioned: 5003", report)
        self.assertNotIn("5004", report)
        self.assertIn("5001: recorded 60, Boss Mod 90", report)


class LedgerTest(unittest.TestCase):
    """A capture read into typed events with nobody named, and the fact tables over it (a made-up capture)."""

    VERSION = "2026.10.06.0000.0000"
    TABLES = {VERSION: {
        "ServerZoneIpcType": {716: ("ZoneInit", 136, "t"), 1: ("SpawnNpc", 640, "t"), 2: ("SpawnPlayer", 640, "t"),
                              3: ("ActionEffect1", 124, "t"), 4: ("EffectResult", 96, "t"), 5: ("ActorGauge", 16, "t"),
                              6: ("ActorControl", 24, "t"), 7: ("UpdateClassInfo", 16, "t")},
        "ClientZoneIpcType": {10: ("ActionRequest", 32, "t"), 11: ("ClientTrigger", 32, "t")}}}
    YOU, OTHER, ENEMY = 0x1000_0001, 0x1000_0002, 0x4000_0001

    def frames(self) -> bytes:
        import struct

        t = 1_760_000_000_000

        def frame(ms, src, opcode, data, direction=1):
            ipc = struct.pack("<HHHHII", 0x14, opcode, 0, 0, (t + ms) // 1000, 0) + data
            body = struct.pack("<IIIHH", 16 + len(ipc), src, self.YOU, 3, 0) + ipc
            header = bytes(16) + struct.pack("<QIHHBBHI", t + ms, 40 + len(body), 1, 1, 1, 0, 0, 0)
            return _delimited(_pb([(1, _pb([(1, 1), (2, direction)])), (2, header + body)]))

        def spawn(lead, job, level, base=0):
            common = bytearray(560)
            struct.pack_into("<II", common, 48, base, 0)
            struct.pack_into("<II", common, 76, 1000, 1000)
            common[113], common[118], common[119] = (2 if base else 1), level, job
            return bytes(lead) + bytes(common) + bytes(640 - lead - 560)

        def effect(action, sequence, target, kind, value):
            data = bytearray(124)
            struct.pack_into("<I", data, 8, action)
            struct.pack_into("<f", data, 16, 0.6)
            struct.pack_into("<H", data, 24, sequence)
            data[31], data[33] = 1, 1
            struct.pack_into("<BBBBBBH", data, 42, kind, 0, 0, 0, 0, 0, value)
            struct.pack_into("<I", data, 112, target)
            return bytes(data)

        def result(status, seconds, source):
            data = bytearray(96)
            struct.pack_into("<IIH", data, 12, 900, 1000, 10000)
            data[25] = 1
            struct.pack_into("<BBHHHfI", data, 28, 0, 0, status, 0, 0, seconds, source)
            return bytes(data)

        def request(action, sequence, target):
            return struct.pack("<IBBH", action, 0, 1, sequence) + bytes(8) + struct.pack("<II", target, 0) + bytes(8)

        out = frame(0, self.YOU, 716, _zone_init(132, 0))
        out += frame(10, self.YOU, 7, struct.pack("<BBHHH", 26, 0, 30, 30, 0) + bytes(8))
        out += frame(20, self.OTHER, 2, spawn(32, 21, 50)) + frame(20, self.ENEMY, 1, spawn(16, 0, 30, base=77))
        out += frame(30, self.YOU, 5, bytes([26]) + bytes(15))
        for k in range(8):  # eight uses 2.5 s apart, each asked for 0.1 s before it lands
            ms = 1000 + k * 2500
            out += frame(ms - 100, self.YOU, 10, request(163, k + 1, self.ENEMY), direction=2)
            out += frame(ms, self.YOU, 3, effect(163, k + 1, self.ENEMY, 3, 100))
        out += frame(21000, self.YOU, 3, effect(164, 9, self.ENEMY, 14, 179))
        out += frame(21100, self.ENEMY, 4, result(179, 30.0, self.YOU))
        out += frame(21200, self.YOU, 5, bytes([26, 0, 0, 0, 0, 0, 0, 0, 2]) + bytes(7))
        out += frame(21300, self.OTHER, 3, effect(31, 0, self.ENEMY, 3, 50))
        out += frame(21400, self.ENEMY, 6, struct.pack("<HHIIII", 9999, 0, self.OTHER, 5, 0, 0) + bytes(4))
        out += frame(21500, self.YOU, 11, struct.pack("<IIIIII", 8888, 1, 0, 0, 0, 0) + struct.pack("<II", 0, 0), 2)
        out += frame(21600, self.YOU, 999, bytes(8))
        return out

    def capture(self, folder: Path):
        folder.mkdir()
        version_info, capture_info, _ = _capture_parts("ledgertest", self.VERSION)
        (folder / "VersionInfo").write_bytes(version_info)
        (folder / "CaptureInfo").write_bytes(capture_info)
        (folder / "Data").write_bytes(self.frames())
        return chronofoil.find_captures([folder])[0]

    def test_events_name_nobody(self):
        with tempfile.TemporaryDirectory() as tmp:
            capture = self.capture(Path(tmp) / "cap")
            events = list(ledger.events(capture, self.TABLES))
        text = json.dumps(events)
        for entity in (self.YOU, self.OTHER, self.ENEMY):
            self.assertNotIn(str(entity), text)
        kinds = [event["e"] for event in events]
        self.assertEqual(kinds[:5], ["zone", "class", "spawn", "spawn", "gauge"])
        spawns = [event for event in events if event["e"] == "spawn"]
        self.assertEqual([(s["a"], s["k"], s["job"], s["lv"]) for s in spawns], [(1, "player", 21, 50), (2, "npc", 0, 30)])
        self.assertEqual(spawns[1]["base"], 77)
        hit = next(event for event in events if event["e"] == "effect")
        self.assertEqual((hit["a"], hit["action"], hit["seq"], hit["lock"], hit["hits"][0]["on"]), (0, 163, 1, 0.6, 2))
        given = next(event for event in events if event["e"] == "result")
        self.assertEqual(given["st"], [[179, 0, 30.0, 0]])
        control = next(event for event in events if event["e"] == "control")
        self.assertEqual((control["cat"], control["args"][:2]), (9999, ["a1", 5]))
        self.assertEqual(events[-1]["e"], "coverage")
        self.assertEqual(events[-1]["unnamed"]["out"], {"999/8": 1})

    def test_fact_tables(self):
        with tempfile.TemporaryDirectory() as tmp:
            capture = self.capture(Path(tmp) / "cap")
            cache = Path(tmp) / "ledgers"

            def ledgers():
                return [(capture, list(ledger.events(capture, self.TABLES)))]

            uses = ledger_facts.uses(ledgers())
            self.assertEqual(uses["ACN:30"]["uses"], {"163": 8, "164": 1})
            self.assertEqual(uses["WAR:50"]["uses"], {"31": 1})
            statuses = ledger_facts.statuses(ledgers())
            self.assertEqual(statuses["player"]["164"]["gives"][0]["status"], 179)
            self.assertEqual(statuses["player"]["164"]["gives"][0]["durations"], {"30": 1})
            gauges = ledger_facts.gauges(ledgers())
            self.assertEqual(gauges["ACN"]["after"], {"164": [[7, 0, 2, 1]]})
            actions = ledger_facts.actions(ledgers())
            self.assertEqual((actions["163"]["own"], actions["163"]["lock"], actions["163"]["shortest_gap"],
                              actions["163"]["request_to_effect"]), (8, 0.6, 2.5, 0.1))
            controls = ledger_facts.controls(ledgers())
            self.assertEqual([(r["category"], r["known"]) for r in controls["control"]], [(9999, False)])
            self.assertEqual(controls["trigger"][0]["category"], 8888)
            coverage = ledger_facts.coverage(ledgers())
            self.assertEqual(coverage[self.VERSION]["out"]["packets"], coverage[self.VERSION]["out"]["named"] + 1)
            self.assertIn("999/8: 1", ledger_facts.coverage_text(coverage))
            # An unfinished capture (a folder) isn't cached.
            self.assertEqual(len(list(ledger.cached(capture, self.TABLES, cache))), len(ledgers()[0][1]))
            self.assertFalse(cache.exists())


class RotationSimTest(unittest.TestCase):
    """Every bot rotation, run with its real action scripts: no script error, no bot standing idle."""

    def test_every_rotation_runs(self):
        if rotation_sim.lua54 is None:
            self.skipTest("lupa not installed")
        self.assertEqual(rotation_sim.check(seconds=60), [])

    def test_summoner_summons(self):
        if rotation_sim.lua54 is None:
            self.skipTest("lupa not installed")
        run = rotation_sim.simulate(27, 80, 120)
        # Bahamut, then the three arcana and their gem spells, as retail's Summoners (rotations/Summoner.lua).
        for action in (7427, 25820, 25805, 25806, 25807, 25823, 25824, 25825):
            self.assertIn(action, run["uses"])
        self.assertFalse(run["errors"])


class DutySimTest(unittest.TestCase):
    """A duty's director script against a retail run, and a wipe rehearsed in its boss fight (a made-up script and
    run.)"""

    SCRIPT = """
BOSS = 5000001
ADD = 5000002
EOBJ_DOOR = 2000001
pulled = false
add_came = false
door_open = false
function onSetup(director) director:set_sequence(1) end
function onCommence(director) end
function onUpdate(director, health, player_health, info)
    if not pulled and info[BOSS] ~= nil and info[BOSS].target ~= nil then
        pulled = true
        director:set_bgm(37)
    end
    if pulled and not add_came and health[BOSS] ~= nil and health[BOSS] < 80 then
        add_came = true
        director:delay(2)
        director:spawn_bnpc(ADD)
        director:delay(0)
    end
end
function onGimmickAccessor(director, actor, id) if id == EOBJ_DOOR then director:event_action(24, actor, id) end end
function onEventActionCast(director, actor, target) door_open = true director:hide_eobj(target) end
function onActorDeath(director, layout)
    if layout == BOSS and door_open then
        director:set_bgm(0)
        director:objective(0)
        director:complete_duty()
    end
end
"""
    RESET = "function onPartyWipe(director) pulled = false add_came = false director:despawn_bnpc(ADD) end\n"

    def fixture(self, script: Path) -> dict:
        life = {"spawn": None, "pulled": 10.0, "death": 70.0, "max_hp": 1000, "base": 1, "gone": 80.0,
                "hp": [[10.0, 99.0], [20.0, 79.0], [45.0, 40.0], [70.0, 0.0]], "pos": [[0.0, 1.0, 0.0, 2.0]]}
        add = {"spawn": 22.0, "pulled": 22.0, "death": 30.0, "max_hp": 100, "base": 2, "gone": 40.0,
               "hp": [[22.0, 100.0], [30.0, 0.0]], "pos": [[22.0, 3.0, 0.0, 2.0]]}
        return {"duty": 999, "script": str(script), "source": "made up", "tolerance": 3.0,
                "npcs": {"5000001": [life], "5000002": [add]},
                "player": {"pos": [[0.0, 0.0, 0.0, 0.0]], "hp": []}, "party": {}, "casts": [], "wipes": [],
                "bars": [[5.0, 24, 2.0]],
                "events": [[10.0, "bgm", 37], [70.0, "bgm", 0], [70.0, "objective", 0], [70.0, "complete"]]}

    def test_run_matches_and_a_wipe_is_rehearsed(self):
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "made.lua"
            script.write_text(self.SCRIPT + self.RESET)
            fixture = self.fixture(script)
            run = duty_sim.simulate(fixture, "made")
            self.assertIsNone(run.error)
            self.assertEqual(run.problems, [])
            self.assertEqual([(kind, value) for kind, value, _, _ in run.matched],
                             [("bgm", 37), ("bgm", 0), ("objective", 0), ("complete", None)])
            # The door's bar (5 s, 2 s long) opened it, and the add came 2 s after the boss went below 80 % (the delay.)
            calls = {name: t for t, name, _ in run.calls}
            self.assertEqual((calls["hide_eobj"], calls["spawn_bnpc"]), (7.0, 22.0))
            wipes = duty_sim.rehearse_wipes(fixture, "made")
            self.assertEqual((wipes.error, wipes.problems), (None, []))
            self.assertEqual(len(wipes.matched), 1)
            # Against what's written down: nothing new, nothing gone.
            self.assertEqual(duty_sim.against_known([(run, wipes)], {}), ([], 0))
            self.assertEqual(duty_sim.against_known([(run, wipes)], {"made": ["an old one"]})[0],
                             ["made: no longer happens (take it off duties/known.json): an old one"])

    def test_a_script_that_forgets_a_fight_at_a_wipe(self):
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "made.lua"
            script.write_text(self.SCRIPT)  # no onPartyWipe: `pulled` and `add_came` stay set
            fixture = self.fixture(script)
            self.assertEqual(duty_sim.simulate(fixture, "made").problems, [])
            wipes = duty_sim.rehearse_wipes(fixture, "made")
            # The fight's music isn't asked for again: a wipe leaves it playing (Dungeon.lua's `music`.)
            self.assertEqual([problem.split(" (")[0] for problem in wipes.problems], ["boss 5000001: spawn_bnpc"])
            changes, standing = duty_sim.against_known([(duty_sim.simulate(fixture, "made"), wipes)],
                                                       {"made": wipes.problems})
            self.assertEqual((changes, standing), ([], 1))

    def test_what_landed_on_nobody_known_is_heard(self):
        """An enemy's own action whose script says `effects:heard()` reaches the duty's script half a second on
        (Snowcloak's harriers' Dragon's Blood turns them into aevises, capture 44b21690.)"""
        heard = """
function onActionLandedOnNpcs(director, caster, action, npcs, target)
    if caster == 5000002 and action == 2224 then director:log_message(7, {}) end
end
"""
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "made.lua"
            script.write_text(self.SCRIPT + self.RESET + heard)
            fixture = self.fixture(script)
            fixture["heard"] = [[24.0, 5000002, 2224]]
            run = duty_sim.simulate(fixture, "made")
            self.assertIsNone(run.error)
            said = [t for t, name, _ in run.calls if name == "log_message"]
            self.assertEqual(len(said), 1)
            self.assertAlmostEqual(said[0], 24.5, delta=0.3)

    def test_late_and_missing(self):
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "made.lua"
            script.write_text(self.SCRIPT + self.RESET)
            fixture = self.fixture(script)
            fixture["bars"] = []  # nobody opens the door: the script never completes the duty
            fixture["events"][0][0] = 2.0  # and retail's music began 8 s before the script's
            problems = duty_sim.simulate(fixture, "made").problems
            self.assertIn("bgm 37: 10.0 s, retail 2.0 s", problems)
            self.assertIn("complete at 70.0 s on retail: the script never did it", problems)

    def test_fixture_from_a_run(self):
        you, boss, mate = 0x1000_0001, 0x4000_0001, 0x1000_0002
        pet = 0x4000_0009
        def director(t, event, arg=0):
            return {"S": t, "Id": you, "Category": 109, "Params": [0x8003_0001, event, arg, 0], "Packet": "ActorControlSelf"}
        run = {
            "ContentFinderCondition": 999, "Source": "chronofoil abcdef0123 2026.10.16",
            "Actors": {str(you): {"Kind": "you", "MaxHp": 1000, "Seen": 0.0, "Position": [0, 0, 0]},
                       str(mate): {"Kind": "player", "MaxHp": 1000, "Seen": 0.0, "Position": [0, 0, 0]},
                       # A Summoner's pet (no layout, the party's side, plenty of positions): not a member.
                       str(pet): {"Kind": "battle npc", "BaseId": 13498, "LayoutId": 0, "Battalion": 0, "MaxHp": 2329,
                                  "Seen": 0.0, "Position": [0, 0, 0]},
                       str(boss): {"Kind": "battle npc", "LayoutId": 5000001, "BaseId": 77, "MaxHp": 2000, "Seen": 12.0,
                                   "LastSeen": 90.0, "Died": 80.0, "Position": [5.0, 0.0, 5.0], "Battalion": 4}},
            "Samples": [{"S": 12.0, "Id": boss, "Hp": 2000, "P": [5.0, 0.0, 5.0]}, {"S": 30.0, "Id": boss, "T": you},
                        {"S": 40.0, "Id": boss, "Hp": 1000}, {"S": 80.0, "Id": boss, "Hp": 0},
                        {"S": 11.0, "Id": you, "P": [1.0, 0.0, 1.0]}, {"S": 20.0, "Id": mate, "P": [2.0, 0.0, 2.0]}]
                       + [{"S": 11.0 + n, "Id": pet, "P": [3.0 + n, 0.0, 3.0]} for n in range(25)],
            "Actions": [],
            "Events": [{"S": 31.0, "Kind": "cast", "Id": boss, "Text": "action 903 spell 903"},
                       {"S": 32.0, "Kind": "battle talk", "Id": boss, "Text": "text 3700 name 1644 icon 0 5000 ms"},
                       # The opening's end (before the start) isn't kept; a cutscene's halfway through is.
                       {"S": 8.0, "Kind": "scene end", "Text": "event 0x80030001 scene 1"},
                       {"S": 45.0, "Kind": "scene end", "Text": "event 0x80030001 scene 3"}],
            "Controls": [{"S": 33.0, "Id": boss, "Category": 407, "Params": [1415, 0, 0, 0], "Packet": "ActorControl"},
                         director(10.0, 0x40000001, 5400), director(30.0, 0x80000001, 37), director(80.0, 0x80000001),
                         director(80.0, 0x80000016), director(80.0, 0x40000003), director(50.0, 0x40000005),
                         director(60.0, 0x40000006),
                         {"S": 15.0, "Id": mate, "Category": 3, "Params": [1, 24, 0, 0], "Packet": "ActorControlTarget"},
                         {"S": 17.0, "Id": mate, "Category": 3, "Params": [0, 24, 0, 0], "Packet": "ActorControlTarget"}],
        }
        fixture = duty_sim.fixture_from_run(run, "made.lua")
        life, = fixture["npcs"]["5000001"]
        self.assertEqual((life["spawn"], life["pulled"], life["death"], life["max_hp"]), (2.0, 20.0, 70.0, 2000))
        self.assertEqual(life["hp"], [[2.0, 100.0], [30.0, 50.0], [70.0, 0.0]])
        # The fight's own timeline too (since 2026-11-11): the boss coming out, its battle talk and ActionTimelines.
        self.assertEqual(fixture["events"], [[2.0, "appear", 5000001], [20.0, "bgm", 37], [22.0, "talk", 3700],
                                             [23.0, "timeline", [5000001, 1415]], [70.0, "bgm", 0],
                                             [70.0, "complete"], [70.0, "objective", 0]])
        self.assertEqual((fixture["wipes"], fixture["bars"], fixture["casts"]),
                         ([[40.0, 50.0]], [[5.0, 24, 2.0]], [[21.0, 5000001, 903]]))
        self.assertEqual(list(fixture["party"]), ["party1"])
        self.assertEqual(fixture["scenes"], [[35.0, 3]])
        with tempfile.TemporaryDirectory() as tmp:
            path = duty_sim.save(fixture, Path(tmp) / "999-made.json")
            self.assertEqual(json.loads(path.read_text()), fixture)

    def test_the_script_hears_a_scene_s_end(self):
        # The Porta Decumana's cutscene between its two fights: what follows it waits for `onSceneFinished`.
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "made.lua"
            script.write_text(self.SCRIPT + self.RESET
                              + "function onSceneFinished(director, scene) director:set_sequence(scene + 4) end\n")
            fixture = self.fixture(script)
            fixture["scenes"] = [[33.0, 3]]
            fixture["events"].append([33.0, "sequence", 7])
            run = duty_sim.simulate(fixture, "made")
            self.assertEqual((run.error, run.problems), (None, []))
            self.assertIn(("sequence", 7), [(kind, value) for kind, value, _, _ in run.matched])
            del fixture["scenes"]
            self.assertIn("sequence 7 at 33.0 s on retail: the script never did it",
                          duty_sim.simulate(fixture, "made").problems)


class DutySimFightKindsTest(unittest.TestCase):
    """A fixture's talk, timeline and appear events are compared only where it has them (older fixtures don't.)"""

    def test_only_the_fixtures_kinds(self):
        calls = [(5.0, "battle_talk", [4246177, 1644, 3700, 0, 5000]), (6.0, "complete_duty", [])]
        result = duty_sim.SimResult("x", Path("x.lua"))
        old = {"events": [[6.0, "complete"]]}
        self.assertEqual(duty_sim.compare(old, calls, result), [])
        new = {"events": [[5.5, "talk", 3700], [6.0, "complete"]]}
        self.assertEqual(duty_sim.compare(new, calls, result), [])
        late = {"events": [[1.0, "talk", 3700], [6.0, "complete"]]}
        self.assertEqual(duty_sim.compare(late, calls, result), ["talk 3700: 5.0 s, retail 1.0 s"])


class LibZstdTest(unittest.TestCase):
    """Finished Chronofoil captures read through the system's libzstd when neither `zstandard` nor Python 3.14's
    module is there."""

    def test_round_trip(self):
        import ctypes
        import ctypes.util
        import io

        name = ctypes.util.find_library("zstd")
        if not name:
            self.skipTest("no libzstd")
        lib = ctypes.CDLL(name)
        lib.ZSTD_compressBound.restype = ctypes.c_size_t
        lib.ZSTD_compressBound.argtypes = [ctypes.c_size_t]
        lib.ZSTD_compress.restype = ctypes.c_size_t
        lib.ZSTD_compress.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int]
        data = bytes(range(256)) * 5000
        out = ctypes.create_string_buffer(lib.ZSTD_compressBound(len(data)))
        size = lib.ZSTD_compress(out, len(out), data, len(data), 3)
        reader = io.BufferedReader(chronofoil._LibZstdReader.open(io.BytesIO(out.raw[:size])))
        self.assertEqual(reader.read(1), b"\x00")
        self.assertEqual(reader.read(), data[1:])


class ChronofoilSpotsTest(unittest.TestCase):
    """`questkit chronofoil --spots`: an enemy that walked to a spot and fought from it needs `fights_from` in its
    timeline (the Magitek Vanguard F-1, Bob's marks of 2026-11-22); one that only held where its tank found it (the
    Black Eft) doesn't."""

    def entry(self, base, walked, held=True, spot=(-13.02, 70.24, 30.99)):
        return {"capture": "281f92fb", "territory": 1043, "content": 15, "base": base, "hp": 77022, "casts": 8,
                "spot": list(spot), "off": 0.0 if held else 6.0, "span": 88.0, "held": held, "walked": walked}

    def test_the_vanguard_fights_from_its_middle(self):
        from questkit import chronofoil_spots
        text, problems = chronofoil_spots.report([self.entry(14541, 6.0)])
        self.assertIn("walked 6.0 yalms to its arena's middle", text)
        self.assertEqual(problems, [])  # its timeline has fights_from

    def test_one_at_its_middle_without_fights_from_is_missing(self):
        from questkit import chronofoil_spots
        # The Black Eft's timeline has none: had it walked to its arena's middle (10, -40 in Boss Mod), missing.
        _, problems = chronofoil_spots.report([self.entry(14538, 6.0, spot=(10.2, 70.2, -40.3))])
        self.assertEqual(len(problems), 1)
        self.assertIn("14538", problems[0])
        # Held where it stood (retail's: its tank in reach), or a spot not its arena's middle: not fights_from.
        _, problems = chronofoil_spots.report([self.entry(14538, 1.9, spot=(13.44, 70.48, -39.6))])
        self.assertEqual(problems, [])
        text, problems = chronofoil_spots.report([self.entry(272, 7.4, spot=(3.22, 0.11, 1.24))])
        self.assertEqual(problems, [])
        self.assertIn("not its arena's middle", text)

    def test_a_fights_from_off_retails_spot(self):
        from questkit import chronofoil_spots
        # Retail's Vanguard held a spot that isn't where its timeline says (`fights_from` the middle): off.
        _, problems = chronofoil_spots.report([self.entry(14541, 1.0, spot=(-5.0, 70.2, 31.0))])
        self.assertEqual(len(problems), 1)
        self.assertIn("off retail's", problems[0])


class NpcAuditTest(unittest.TestCase):
    """`questkit npc-audit` (docs/src/fork/duty-procedure.md): every NPC held up to what retail's did, packet by packet."""

    def test_every_territorys_timelines_hold_to_retails_facts(self):
        # Each territory's facts (data/npc_facts, from retail's captures) against the repository's timelines and
        # cast_aims.json: what's still different is in npc_audit_known.json, word for word, or this fails. Bob's
        # Whorleater (Hard) run of 2026-12-10 had Leviathan walking, turning and swinging every 3 s with a 0.1 lock
        # though three retail runs said otherwise.
        from questkit import npc_audit

        for path in sorted(npc_audit.FACTS_DIR.glob("*.json")):
            territory = int(path.stem)
            facts = npc_audit.load_facts(territory)
            findings = npc_audit.audit_timelines(territory, facts)
            findings += [f"aim {f}" for f in npc_audit.audit_aims(facts)]
            new, gone = npc_audit.report(findings, territory)
            self.assertEqual(new, [], f"territory {territory}: npc-audit's findings not in npc_audit_known.json")
            self.assertEqual(gone, [], f"territory {territory}: fixed, take them out of npc_audit_known.json")

    def test_what_retails_director_had_an_npc_send_is_in_the_script(self):
        # Bob's marks of 2026-12-31 in the Bowl of Embers (Hard): the doubles' 414 and 415 were in the captures and in
        # no script, and the helper Sear comes from could be hit and was killed.
        from questkit import npc_audit

        facts = npc_audit.load_facts(292)
        script = npc_audit.duty_script(292)
        self.assertEqual(npc_audit.audit_controls(facts, script), [])
        without = script.replace("CONTROL_SHOWN = 414", "").replace("CONTROL_SHOWN_TOO = 415", "")
        found = npc_audit.audit_controls(facts, without)
        self.assertEqual([f.split(" [")[0] for f in found],
                         ["209: retail's sent ActorControl 414", "209: retail's sent ActorControl 415"])
        self.assertEqual(npc_audit.audit_helpers(facts, script), [])
        with tempfile.TemporaryDirectory() as folder:
            text = (npc_audit.DROPINS / "territory_292.json").read_text()
            (Path(folder) / "territory_292.json").write_text(text.replace('"hostile": false', '"hostile": true'))
            with unittest.mock.patch.object(npc_audit, "DROPINS", Path(folder)):
                hit = npc_audit.audit_helpers(facts, script)
        self.assertEqual({f.split(" is a")[0].split("layout ")[1] for f in hit},
                         {"4082426", "3640608", "3640609", "3640610"})

    def test_a_helper_told_to_cast_while_locked_is_late(self):
        from questkit import duty_sim

        calls = [(10.0, "actor_use_action", [900001, 1358]), (18.0, "actor_use_action", [900001, 1359]),
                 (22.0, "actor_use_action", [900001, 1358]), (22.0, "actor_use_action", [900002, 1358])]
        late = duty_sim.late_casts(calls, {900001: 4082426, 900002: 4082426}, {4082426})
        self.assertEqual(late, ["cast 1358 at 22.0 s: its helper is still at its last action for 1.1 s"])
        # An enemy's own next action waits its turn, as it should.
        self.assertEqual(duty_sim.late_casts(calls, {900001: 1, 900002: 1}, {4082426}), [])

    def test_the_whorleaters_leviathan_is_retails(self):
        from questkit import npc_audit

        facts = npc_audit.load_facts(281)["bases"]
        head = facts["2663"]
        self.assertGreaterEqual(head["lives"], 4)
        self.assertEqual((head["moved"], head["turned"]), (0, 0))
        self.assertEqual(set(head["actions"]["1853"]["locks"]), {2.1})
        self.assertEqual(npc_audit.audit_timelines(281, npc_audit.load_facts(281)), [])

    def test_what_isnt_the_clocks_or_a_locks_isnt_written(self):
        # 2026-12-11, every duty's facts written at once: what had to be kept out of the timelines.
        from questkit import npc_audit

        # A wait for a swing no longer than the action's lock and a swing's wait is the clock's (Ifrit's 5.4 s after
        # 458, lock 4.4); quest battle 5061's boss's 98.56 s after 29780 and Cape Westwind's boss's 8.81 s after
        # 28866 (lock 2.1) are phases their directors time.
        self.assertTrue(npc_audit.clocks_gap(5.4, 4.4, 3.03))
        self.assertTrue(npc_audit.clocks_gap(12.23, 12.3, 3.03))
        self.assertFalse(npc_audit.clocks_gap(98.56, 42.6, 3.04))
        self.assertFalse(npc_audit.clocks_gap(8.81, 2.1, 3.03))
        for name, action in (("QB5061Boss_14643", "29780"), ("CapeWestwindBoss_14581", "28866"),
                             ("PraetoriumBoss3_14453", "28499")):
            timeline = json.loads((npc_audit.TIMELINES / f"{name}.json").read_text())
            self.assertNotIn(action, (timeline.get("auto_attack") or {}).get("after", {}), name)
        # (Nor a clock that says only the default's 3 s.)
        self.assertNotIn("auto_attack", json.loads((npc_audit.TIMELINES / "CapeWestwindBoss_14581.json").read_text()))
        # A scene's lock (42.6 s as that boss goes away) would keep him where he stands: not written.
        boss = json.loads((npc_audit.TIMELINES / "QB5061Boss_14643.json").read_text())
        self.assertNotIn("29780", boss["animation_locks"])
        self.assertEqual(boss["animation_locks"]["29787"], 3.1)
        # An NPC moving inside a lock: one use in three isn't "mostly", a leap's own move isn't the NPC walking off,
        # and an ActorMove as it strikes was on its way.
        entry = {"count": 6, "locks": [2.1] * 6, "aims": ["self"] * 6, "casts": [2.7] * 6, "early": 5}
        self.assertTrue(npc_audit.moved_through(entry))
        self.assertFalse(npc_audit.moved_through({**entry, "early": 2}))
        self.assertFalse(npc_audit.moved_through({**entry, "aims": ["ground"] * 6}))
        self.assertFalse(npc_audit.moved_through({**entry, "casts": []}))
        # An action a timeline has only a lock or an amount for isn't one it uses.
        named = npc_audit._named_actions({"autoattack_action_id": 870, "animation_locks": {"1135": 2.1},
                                          "recorded_amounts": {"720": {"players": 55}},
                                          "rotation": {"pace": 9.5, "actions": [{"action": 403}]}})
        self.assertEqual(named, {870, 403})

    def test_a_duty_plays_retail_s_cutscenes(self):
        """Bob's mark of 2026-12-25 as Shiva fell, "this cutscene is not the right one": 520, a Binding Coil's, written
        down for retail's 642."""
        from questkit import npc_audit, repo
        for territory, script in ((377, "cfc_79"), (1040, "f1d2_re"), (1043, "w1d4_re"), (1046, "s1fa_re"),
                                  (1062, "cfc_27")):
            scenes = npc_audit.load_facts(territory)["scenes"]
            self.assertTrue(scenes)
            text = (repo.SCRIPTS / "content" / f"{script}.lua").read_text()
            self.assertEqual(npc_audit.audit_scenes(scenes, text), [])
        self.assertEqual(len(npc_audit.audit_scenes([[642, 1, 18, 0, 0]], "CUTSCENE_END = 520")), 1)

    def test_how_fast_an_npc_runs_is_a_fact(self):
        """Shiva ran at 6 yalms a second, retail's at 12 (Bob's marks of 2026-12-25: her positions and timings); the
        audit read no speeds then."""
        from questkit import npc_audit
        facts = npc_audit.load_facts(377)
        self.assertEqual(npc_audit.run_speed(facts["bases"]["3100"]["speeds"]), 12.0)
        self.assertIsNone(npc_audit.run_speed({"20": 40, "60": 5}))  # a walker, seen running too few times
        self.assertIsNone(npc_audit.run_speed({"30": 129, "60": 93}))  # neither
        ours = {3100: {**facts["bases"]["3100"], "speeds": {"60": 30}}}
        self.assertIn("3100: ran at 6 yalms a second, retail's at 12", npc_audit.audit_run(377, ours, facts))

    def test_a_move_inside_a_lock_is_counted(self):
        from questkit import npc_audit

        head = 0x40000001
        zone = bytearray(40)
        struct.pack_into("<HHH", zone, 2, 281, 1, 72)
        spawn = bytearray(npc_audit.SPAWN_NPC_OWNER + 8)
        struct.pack_into("<I", spawn, npc_audit.SPAWN_NPC_BASE, 2663)
        struct.pack_into("<I", spawn, npc_audit.SPAWN_NPC_OWNER, npc_audit.NO_ONE)
        effect = bytearray(40)
        struct.pack_into("<I", effect, 0, head)
        struct.pack_into("<I", effect, 8, 1860)
        struct.pack_into("<f", effect, 16, 2.1)
        records = [self._segment("ZoneInit", bytes(zone), 0, 100.0),
                   self._segment("SpawnNpc", bytes(spawn), head, 101.0)]
        # Three uses: a move 0.1 s on (on its way), one 1.0 s on (inside the lock), one 2.5 s on (after it.)
        for at, moved in ((110.0, 0.1), (120.0, 1.0), (130.0, 2.5)):
            records += [self._segment("AoeEffect8", bytes(effect), head, at),
                        self._segment("ActorMove", bytes(16), head, at + moved)]
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "run.json"
            path.write_text(json.dumps(records))
            from questkit.chronofoil import load_opcodes
            facts = npc_audit.merge({}, npc_audit.read_visits(npc_audit.open_any(path), load_opcodes(), 281))
        self.assertEqual(facts["2663"]["actions"]["1860"]["count"], 3)
        self.assertEqual(facts["2663"]["actions"]["1860"]["early"], 1)

    def test_a_run_is_held_to_whom_retail_landed_on_and_how_often_it_swung(self):
        # Bob's run of The Whorleater (Hard) on 2026-12-12: the barge's knock threw only its knocker, 1860 caught all
        # eight where retail's caught five at most, and the head swung once in 140 s. `--run` said none of it: it
        # compared each action's lock, aim and cast, not whom it landed on, and swings only by their gaps.
        from questkit import npc_audit

        def use(count, landed, **more):
            return {"count": count, "packets": ["AoeEffect8"] * count, "locks": [0.6] * count,
                    "aims": ["other"] * count, "casts": [], "landed": landed, **more}

        def npc(actions, auto=None):
            return {"lives": 1, "moved": 0, "turned": 0, "actions": actions, "controls": {}, "set_target": [],
                    "auto": auto}

        clock = {"action": 1853, "every": [5.08] * 20, "first": [2.1], "after": {}}
        retail = {"bases": {
            "2663": npc({"1853": use(125, [1] * 125), "1860": use(16, [0] * 6 + [1] * 4 + [2, 2, 4, 5, 3, 1]),
                         "1876": use(102, [1] * 102)}, clock),
            "2765": npc({"1938": use(15, [8] * 15)})}}
        run = {
            "2663": npc({"1853": use(1, [1]), "1860": use(2, [8, 7]), "1876": use(13, [1] * 13)},
                        {"action": 1853, "every": [], "first": [0.5], "after": {}}),
            "2765": npc({"1938": use(2, [0, 0])})}
        findings = npc_audit.audit_run(281, run, retail)
        self.assertIn("2663: 1860 landed on 7 to 8 (2 of 2 uses); retail's on 0 to 5 (16 uses)", findings)
        self.assertIn("2765: 1938 landed on 0 (2 of 2 uses); retail's on 8 (15 uses)", findings)
        self.assertIn("2663: swung (1853) 1 times beside 15 other actions; retail's 125 beside 118 (about 16 by then)",
                      findings)
        # As retail's: nothing said.
        run["2663"]["actions"].update({"1853": use(14, [1] * 14), "1860": use(2, [0, 3])})
        run["2765"]["actions"]["1938"] = use(2, [8, 8])
        self.assertEqual([f for f in npc_audit.audit_run(281, run, retail) if "landed" in f or "swung" in f], [])
        # The real facts have what it goes by.
        facts = npc_audit.load_facts(281)["bases"]
        self.assertEqual(set(facts["2765"]["actions"]["1938"]["landed"]), {8})
        self.assertLessEqual(max(facts["2663"]["actions"]["1860"]["landed"]), 5)

    def _segment(self, name, data, src, t):
        from questkit.chronofoil import KINDS, Names, Segment, _current_opcodes, load_opcodes

        names = Names(load_opcodes(), _current_opcodes()[0])
        opcode = names.ops[(KINDS[("zone", "out")], name)]
        raw = struct.pack("<HH12x", 0x14, opcode) + data
        return {"t": int(t * 1000), "dir": "out", "src": src, "dst": 0, "name": name, "hex": raw.hex()}

    def test_a_kawari_run_is_held_up_to_retails(self):
        # A server capture (the harness's records) read as retail's are: Leviathan walking, turning, swinging with a
        # lock of 0.1 and naming his tank with 1855, as Kawari's did before 2026-12-10.
        from questkit import npc_audit

        head, tank = 0x40000001, 0x10000001
        zone = bytearray(40)
        struct.pack_into("<HHH", zone, 2, 281, 1, 72)
        spawn = bytearray(npc_audit.SPAWN_NPC_OWNER + 8)
        struct.pack_into("<I", spawn, npc_audit.SPAWN_NPC_BASE, 2663)
        struct.pack_into("<I", spawn, npc_audit.SPAWN_NPC_OWNER, npc_audit.NO_ONE)

        def effect(action, target, lock, facing):
            data = bytearray(40)
            struct.pack_into("<I", data, 0, target)
            struct.pack_into("<I", data, 8, action)
            struct.pack_into("<f", data, 16, lock)
            struct.pack_into("<H", data, 26, facing)
            return bytes(data)

        records = [
            self._segment("ZoneInit", bytes(zone), 0, 100.0),
            self._segment("SpawnNpc", bytes(spawn), head, 101.0),
            self._segment("ActorMove", bytes(16), head, 102.0),
            self._segment("ActionEffect1", effect(1853, tank, 0.1, 1000), head, 103.0),
            self._segment("ActionEffect1", effect(1853, tank, 0.1, 9000), head, 106.0),
            self._segment("ActionEffect1", effect(1855, tank, 0.6, 9000), head, 108.0),
        ]
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "zone-1-ClientId2.jsonl"
            path.write_text("\n".join(json.dumps(r) for r in records) + "\n")
            from questkit.chronofoil import load_opcodes

            ours = npc_audit.merge({}, npc_audit.read_visits(npc_audit.open_any(path), load_opcodes(), 281))
        findings = npc_audit.audit_run(281, ours)
        for expected in ("2663: moved in 1 of 1 lives; never on retail", "2663: turned in 1 lives; never on retail",
                         "2663: 1853's lock 0.1, retail's 2.1", "2663: 1855's lock 0.6, retail's 3.1",
                         "2663: 1855 aimed at ['other'], retail's ['self']"):
            self.assertIn(expected, findings)

    def test_a_coordinate_is_no_action(self):
        from questkit.npc_audit import names_action

        self.assertTrue(names_action(474, "ACTION_X = 474\n"))
        self.assertTrue(names_action(474, "d:use_action(BOSS, 474, BOSS)"))
        for text in ("{ -474.81, -25.47, 75.0 }", "{ 474.5, 0 }", "x = 12.474", "6784474", "-474"):
            self.assertFalse(names_action(474, text), text)

    def test_writing_keeps_a_timelines_own_layout(self):
        from questkit.npc_audit import _set_key

        text = ('{\n    "autoattack_action_id": 870,\n    "timepoints": [\n        { "time": 0, "data": { "type": '
                '"action", "action_id": 75 } }\n    ],\n    "animation_locks": {\n        "75": 0.6\n    }\n}\n')
        changed = _set_key(_set_key(text, "animation_locks", {"75": 2.1}), "fixed", True)
        self.assertIn('{ "time": 0, "data": { "type": "action", "action_id": 75 } }', changed)
        self.assertEqual(json.loads(changed)["animation_locks"], {"75": 2.1})
        self.assertTrue(json.loads(changed)["fixed"])


class PotenciesTest(unittest.TestCase):
    """Bob, 2026-12-29: "Many later jobs still have wrong potencies at low levels."""

    TIP = "威力：<If(GreaterThanOrEqualTo(PlayerParameter(72),84))>200<Else/>150</If>"

    def test_a_tooltip_by_level(self):
        from questkit import potencies

        self.assertEqual(potencies.of_tooltip(potencies.text_at(self.TIP, 83, 21)), {150})
        self.assertEqual(potencies.of_tooltip(potencies.text_at(self.TIP, 84, 21)), {200})

    def test_a_script_against_its_tooltip(self):
        from questkit import potencies

        if potencies.lua54 is None:
            self.skipTest("lupa isn't installed")

        with tempfile.TemporaryDirectory() as folder:
            tips, actions, traits = (Path(folder) / name for name in ("tips.csv", "actions.csv", "traits.csv"))
            columns = "#,Name,ClassJob,ClassJobLevel,IsPvP\n"
            actions.write_text(columns + "31,x,3,1,False\n", encoding="utf-8")
            traits.write_text("#,Level\n", encoding="utf-8")
            # Heavy Swing: 150, 200 from 84, 240 from 94, as its script has it.
            tip = ("威力：<If(GreaterThanOrEqualTo(PlayerParameter(72),94))>240<Else/>"
                   "<If(GreaterThanOrEqualTo(PlayerParameter(72),84))>200<Else/>150</If></If>")
            tips.write_text(f'31,"{tip}"\n', encoding="utf-8")
            self.assertEqual(potencies.compare(tips, actions, traits), [])
            tips.write_text(f'31,"{self.TIP}"\n', encoding="utf-8")
            self.assertIn("    from 94: tooltip [200], script lacks [200], has [240]",
                          potencies.compare(tips, actions, traits))


class LandingsTest(unittest.TestCase):
    """Bob, 2026-12-29: "Buffs land the moment you act; on retail they land up to 0.8 s later."""

    def test_delays_and_medians(self):
        from questkit import landings

        me, foe = 0x10000001, 0x40000001

        class Segment:
            def __init__(self, name, t, src, data):
                self.name, self.t, self.src, self.data, self.dir = name, t, src, data, "out"

        class Capture:
            def segments(self, protocols):
                for n, delay in enumerate((0.62, 0.6, 0.7)):
                    effect = bytearray(120)
                    struct.pack_into("<II", effect, 8, 20, n + 1)
                    effect[31] = 1
                    yield Segment("ActionEffect1", n * 10.0, me, bytes(effect))
                    result = struct.pack("<III", 1, n + 1, me) + bytes(20)
                    yield Segment("EffectResult", n * 10.0 + delay, me, result)
                    yield Segment("EffectResultBasic", n * 10.0 + delay + 0.2, foe, result)
                    # Another zone's with the same number.
                    yield Segment("EffectResult", n * 10.0 + 400, foe, result)

        class Names:
            def name(self, segment):
                return segment.name

        found = landings.table(landings.observe(Capture(), Names()))
        self.assertEqual(found, {20: [0.62, 0.82]})


class IdleWalksTest(unittest.TestCase):
    """Retail's duties' enemies walk about (Bob's Chronofoil capture a65853e2, 2026-12-31): made-up walks."""

    @staticmethod
    def walk(points, start=0.0):
        """ActorMoves half a second apart at 2 yalms a second along these points (x, z)."""
        out, t = [], start
        for a, b in zip(points, points[1:]):
            steps = max(1, round(math.dist(a, b)))
            for i in range(steps):
                out.append((t, a[0] + (b[0] - a[0]) * i / steps, 1.0, a[1] + (b[1] - a[1]) * i / steps))
                t += 0.5
        return out

    def test_a_path_is_known_once_it_comes_round_again(self):
        from questkit import idle_walks

        square = [(0, 0), (20, 0), (20, 10), (0, 10)]
        once = {"at": (0, 1.0, 0), "walks": [self.walk(square)], "fought": False}
        twice = {"at": (0, 1.0, 0), "walks": [self.walk(square * 2 + square[:2])], "fought": False}
        self.assertIsNone(idle_walks.path_of([once]))
        path = idle_walks.path_of([once, twice])
        for corner in square:
            self.assertTrue(any(math.dist(corner, (x, z)) < 1.0 for x, _, z in path), corner)
        around = sum(math.dist((a[0], a[2]), (b[0], b[2])) for a, b in zip(path, path[1:] + path[:1]))
        self.assertAlmostEqual(around, 60, delta=1.5)

    def test_home_is_the_middle_of_where_one_stood(self):
        from questkit import idle_walks

        ring = [(100 + 5.9 * math.cos(i), 2.0, 50 + 5.9 * math.sin(i)) for i in range(24)]
        sighting = {"at": ring[0], "fought": False,
                    "walks": [self.walk([(a[0], a[2]), (b[0], b[2])], i * 30) + [(i * 30 + 8, *b)]
                              for i, (a, b) in enumerate(zip(ring, ring[1:]))]}
        wander, paths = idle_walks.settle({1: [sighting], 2: [dict(sighting, walks=sighting["walks"][:4])]})
        self.assertEqual(paths, {})
        yalms, home = wander[1]
        self.assertEqual(yalms, 6.0)
        self.assertLess(math.dist((home[0], home[2]), (100, 50)), 0.3)
        self.assertEqual(wander[2], (6.0, None))  # seen too little to say where its home is

    def test_sent_somewhere_by_its_duty_is_not_wandering(self):
        from questkit import idle_walks

        sent = [{"at": (0, 0, 0), "walks": [self.walk([(0, 0), (6, 0)])], "fought": False} for _ in range(4)]
        self.assertEqual(idle_walks.settle({1: sent}), ({}, {}))

    def test_every_patrol_has_its_path(self):
        from questkit import repo

        patrols = 0
        for path in sorted((repo.ROOT / "resources" / "dropins").glob("*.json")):
            objects = [o for layer in json.loads(path.read_text(encoding="utf-8"))["layers"] for o in layer["objects"]]
            paths = [o["layout_id"] for o in objects if o["data"]["type"] == "server_path"]
            self.assertEqual(len(paths), len(set(paths)), path.name)
            for npc in objects:
                if npc["data"].get("patrol") is not None:
                    patrols += 1
                    self.assertIn(npc["data"]["patrol"], paths, f"{path.name} {npc['layout_id']}")
        self.assertGreater(patrols, 30)
