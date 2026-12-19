"""questkit replay: runs each quest script against its fixture (what retail did) and reports where they differ."""

from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path

from . import fixtures, repo
from .harness import DISMOUNT_YIELD, Harness, HarnessError, Quest


@dataclass
class StepResult:
    index: int
    step: dict
    ok: bool
    problems: list[str] = field(default_factory=list)
    got: dict = field(default_factory=dict)
    trace: list[str] = field(default_factory=list)
    outcome: dict = field(default_factory=dict)


@dataclass
class QuestResult:
    quest: int
    script: Path | None
    steps: list[StepResult] = field(default_factory=list)
    error: str | None = None
    skipped: str | None = None

    @property
    def ok(self) -> bool:
        return self.error is None and self.skipped is None and all(s.ok for s in self.steps)


def describe(step: dict) -> str:
    for key in ("talk", "event_item", "emote", "action", "kill", "range", "enter_territory", "battle_won", "duty_cleared",
                "leve_completed", "fate", "todo"):
        if key in step:
            value = step[key]
            what = f" ({step['what']})" if step.get("what") else ""
            return f"{key} {value}{what}"
    return "?"


def run(fixture: dict, script: Path | None = None) -> QuestResult:
    quest = fixture["quest"]
    script = script or repo.find_quest_script(quest)
    result = QuestResult(quest, script)
    if script is None or not Path(script).exists():
        result.error = f"no script for quest {quest} in {repo.QUEST_SCRIPTS}"
        return result
    try:
        harness = Harness(script, quest, fixture.get("params", {}))
    except HarnessError as error:
        result.error = str(error)
        return result
    harness.world.aetherytes.update(fixture.get("aetherytes", []))
    harness.game = fixture.get("game", {})
    # A run recorded from the middle of the quest (a capture started after it was accepted): it's already active.
    if "from" in fixture:
        start = fixture["from"]
        harness.world.quests[quest] = Quest(start["sequence"], list(bytes.fromhex(start.get("vars", "00" * 6))))

    for index, step in enumerate(fixture.get("steps", [])):
        trace: list[str] = []
        problems: list[str] = []
        outcome: dict = {}
        if "todo" in step:
            result.steps.append(StepResult(index, step, False, [f"not filled in: {step['todo']}"]))
            break
        try:
            results = step["scenes"] if "scenes" in step else step.get("results", {})
            harness.territory = step.get("territory")
            layers_before = _layer_entries(harness, quest)
            harness.interrupt_bar = bool(step.get("interrupted"))
            harness.event_ended = bool(step.get("ended"))
            # Retail took the player off a mount no script had put them on: they had ridden in (Bob's Chronofoil
            # capture 9e8505e7 of 2026-12-08, quest 1192's EVENTRANGE0 entered riding, scene 4's yield 232.)
            if (not harness.world.mounted and {"dismount": 1} in step.get("effects", [])
                    and any(isinstance(scene, dict) and scene.get("yield_id") == DISMOUNT_YIELD
                            for scene in step.get("scenes", []))):
                harness.world.mounted = 1
            harness.random = list(step.get("random", []))
            if "talk" in step:
                outcome = harness.talk(step["talk"], results, trace, step.get("layout"))
            elif "event_item" in step:
                item, base_id = step["event_item"][0], step["event_item"][1]
                outcome = harness.event_item(item, base_id, results, trace, step.get("layout"))
            elif "emote" in step:
                emote, base_id = step["emote"][0], step["emote"][1]
                outcome = harness.emote(emote, base_id, results, trace, step.get("layout"))
            elif "action" in step:
                action, base_id = step["action"][0], step["action"][1]
                outcome = harness.action(action, base_id, results, trace, step.get("layout"))
            elif "kill" in step:
                outcome = harness.kill(step["kill"][0], step["kill"][1], trace)
            elif "range" in step:
                if step.get("scenes"):
                    # Retail played the range, so what it had brought out before was gone by then (the player had
                    # fallen and they left: 1190, 1192 and 1359's recordings; a fixture doesn't say who fell.)
                    harness.bnpcs_out = {layout: range_of for layout, range_of in harness.bnpcs_out.items()
                                         if range_of != int(step["range"])}
                outcome = harness.enter_range(step["range"], results, trace)
            elif "enter_territory" in step:
                outcome = harness.enter_territory(results, trace)
            elif "battle_won" in step:
                outcome = harness.battle_won(step["battle_won"])
            elif "duty_cleared" in step:
                outcome = harness.duty_cleared(step["duty_cleared"], trace)
            elif "leve_completed" in step:
                outcome = harness.leve_completed(step["leve_completed"], trace)
            elif "fate" in step:
                outcome = harness.fate_completed(step["fate"], trace)
            else:
                problems.append("a step needs one of talk, event_item, emote, action, kill, range, enter_territory, "
                                "battle_won, duty_cleared, leve_completed or fate")
        except HarnessError as error:
            problems.append(str(error))
        except Exception as error:  # Lua errors
            problems.append(f"script error: {str(error).strip().splitlines()[0] if str(error).strip() else error!r}")

        if not problems and outcome:
            _layer_filter_warp(harness, quest, layers_before, outcome)

        if not problems and outcome and not outcome.get("finished"):
            problems.append("the event was never finished (no finish_event): the client would be left waiting")

        expect = step.get("expect")
        state = harness.state()
        if expect and not problems:
            if expect.get("accepted") is False:
                # Retail hadn't accepted it yet (the offer was declined).
                if "sequence" in state or state.get("completed"):
                    problems.append("the quest was accepted, retail declined the offer")
            elif expect.get("completed"):
                if not state.get("completed"):
                    problems.append(f"expected the quest to be completed, it's at sequence {state.get('sequence')} "
                                    f"vars {state.get('vars')}")
            else:
                if state.get("completed"):
                    problems.append("the quest was completed, retail wasn't done yet")
                elif "sequence" not in state:
                    problems.append("the quest isn't active")
                else:
                    if "sequence" in expect and state["sequence"] != expect["sequence"]:
                        problems.append(f"sequence {state['sequence']}, retail {expect['sequence']}")
                    if "vars" in expect and state["vars"] != expect["vars"]:
                        problems.append(f"vars {spaced(state['vars'])}, retail {spaced(expect['vars'])}")
            if "notices" in expect:
                got = outcome.get("notices", [])
                if got != expect["notices"]:
                    problems.append(f"notices {got}, retail {expect['notices']}")
            for key, what in (("items", "gave items"), ("logs", "log messages")):
                if key in expect and outcome.get(key, []) != expect[key]:
                    problems.append(f"{what} {outcome.get(key, [])}, retail {expect[key]}")
        if "scenes" in step and not problems:
            problems += compare_scenes(outcome.get("played", []), step["scenes"])
        if "effects" in step and not problems:
            got, want = sorted(map(_key, outcome.get("effects", []))), sorted(map(_key, step["effects"]))
            if got != want:
                problems.append(f"did {_effects_text(outcome.get('effects', []))} outside the quest, retail "
                                f"{_effects_text(step['effects'])}")
        elif "scenes" in step and not problems and outcome.get("effects"):
            # Retail did nothing outside the quest here, the script did.
            problems.append(f"did {_effects_text(outcome['effects'])} outside the quest, retail nothing")
        if "spawns" in step and not problems:
            # Which came out, not in what order: retail's SpawnNpcs of one wave arrive in the same instant, in an
            # order that changes from run to run (Shock and Awe's three, Bob's captures 01d3f16b and d185f891.)
            if sorted(outcome.get("spawned", [])) != sorted(step["spawns"]):
                problems.append(f"spawned {outcome.get('spawned', [])}, expected {step['spawns']}")
        result.steps.append(StepResult(index, step, not problems, problems, state, trace, outcome))
        if problems:
            break
    return result


def _layer_entries(harness: Harness, quest: int) -> list[int]:
    """Which of this quest's layer filter entries (resources/data/layer_filters.json) apply in the step's territory:
    the quest accepted and as far as the entry's sequence, or completed (the server's `layer_filter_key`)."""
    if harness.territory is None:
        return []
    entries = repo.layer_filters().get(int(harness.territory), [])
    state = harness.state()
    applying = []
    for index, entry in enumerate(entries):
        if entry.get("quest") != quest:
            continue
        # (An entry that asks for the quest's completion doesn't apply while it's only open: 1453's 100184 in the
        # Rising Stones came as it was finished, 2026-12-15.)
        if state.get("completed") or (not entry.get("completed") and "sequence" in state
                                      and state["sequence"] >= entry.get("sequence", 0)):
            applying.append(index)
    return applying


def _layer_filter_warp(harness: Harness, quest: int, before: list[int], outcome: dict):
    """After an event the server warps the player where they stand when the story moved the zone's layer filter on
    (`ZoneConnection::refresh_layer_filter`: PrepareZoning to the same territory, warp type 18), unless the script
    already moved them within it, which loads the new filter too. Retail's zone change in the fixture's terms."""
    if _layer_entries(harness, quest) == before:
        return
    territory = int(harness.territory)
    if any(effect.get("zone") == territory for effect in outcome.get("effects", [])):
        return
    outcome.setdefault("effects", []).append({"zone": territory})


def _key(effect: dict) -> tuple:
    return tuple(sorted(effect.items()))


def _effects_text(effects: list[dict]) -> str:
    return ", ".join(f"{k} {v}" for e in effects for k, v in e.items()) or "nothing"


def _flags(value) -> int:
    return int(value, 16) if isinstance(value, str) else int(value)


def compare_scenes(played: list[dict], retail: list[dict]) -> list[str]:
    """The scenes the script played against retail's: the same numbers in the same order, with the same flags and
    parameters (where retail sent any)."""
    def text(scenes):
        return ", ".join(f"{s['scene']} ({_flags(s['flags']):#x}{', ' + str(s['params']) if s.get('params') else ''})"
                         for s in scenes) or "none"

    same = len(played) == len(retail) and all(
        p["scene"] == r["scene"] and p["flags"] == _flags(r["flags"]) and list(p.get("params") or []) ==
        list(r.get("params") or [])
        for p, r in zip(played, retail))
    if same:
        return []
    return [f"scenes {text(played)}, retail {text(retail)}"]


def spaced(hex_text: str) -> str:
    return " ".join(hex_text[i:i + 2] for i in range(0, len(hex_text), 2))


def run_all(quests: list[int] | None = None) -> list[QuestResult]:
    results = []
    for path in fixtures.all_fixtures():
        fixture = fixtures.load(path)
        if quests and fixture["quest"] not in quests:
            continue
        results.append(run(fixture))
    return results


def format_results(results: list[QuestResult], verbose: bool = False) -> str:
    lines = []
    for result in results:
        name = result.script.stem if result.script else "?"
        if result.error:
            lines.append(f"FAIL {result.quest} {name}: {result.error}")
            continue
        total = len(result.steps)
        if result.ok:
            lines.append(f"ok   {result.quest} {name}: {total} steps match retail")
        else:
            failed = result.steps[-1]
            lines.append(f"FAIL {result.quest} {name}: step {failed.index + 1} ({describe(failed.step)})")
            for problem in failed.problems:
                lines.append(f"       {problem}")
            if failed.trace:
                lines.append(f"       the script did: {', '.join(failed.trace)}")
        if verbose:
            for step in result.steps:
                mark = "ok " if step.ok else "!! "
                state = step.got.get("vars") and f"seq {step.got.get('sequence')} vars {spaced(step.got['vars'])}" \
                    or ("completed" if step.got.get("completed") else "")
                lines.append(f"       {mark}{step.index + 1:2}. {describe(step.step):40} -> {state}")
    passed = sum(1 for r in results if r.ok)
    lines.append(f"{passed} of {len(results)} quests match their recordings")
    return "\n".join(lines)
