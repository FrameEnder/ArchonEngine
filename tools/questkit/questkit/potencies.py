"""The action scripts' potencies against the game's own tooltips, at every level (`questkit potencies`.)

A tooltip (the ActionTransient sheet, by level where a trait changes it) lists every potency an action has: out of its
combo and in it, from its side, over time, cured. The script runs at each level in every state it asks about (combo,
side, each status and gauge it reads) and what it hits, heals and ticks for is set against them. The sheet is game text:
it's given on the command line (a CSV export whose text keeps the level conditions, as the Chinese and Korean clients'
does), never kept here.
"""

from __future__ import annotations

import csv
import itertools
import re
from pathlib import Path

from . import repo
from .rotation_sim import CLASS_JOB, action_scripts, lua54

MOCK = """
EffectsBuilder = function()
    local e = { ops = {} }
    return setmetatable(e, { __index = function(_, name)
        return function(self, ...) table.insert(self.ops, { name, ... }) end
    end })
end
-- A damage trait or an element raises what a potency does, not the potency its tooltip names.
function levelPotency(player, potency) return potency end
function whmPotency(player, potency) return potency end
function classPotency(player, potency) return potency end
function blmFirePotency(player, potency) return potency end
function blmIcePotency(player, potency) return potency end
function blmEnochian() return 1 end
"""
# Where each call has its amount.
AMOUNTS = {"damage": 2, "damage_over_time": 3, "heal": 1, "heal_self": 1, "heal_over_time": 3, "heal_over_time_self": 3}
PLAYER = """
__p.gauge = function(self, n) return __g end
__p.get_effect = function(self, id) if __st[id] then return { param = __st[id] } end return nil end
__p.effect_time_left = function(self, id) if __st[id] then return 10 end return nil end
__p.has_trait = function(self, id) return __trait(id) <= self.level end
__p.positional = function(self, side) return __side end
setmetatable(__p, { __index = function(_, k) return function() return true end end })
setmetatable(__p.parameters, { __index = function(_, k) return function(self, potency) return potency end end })
"""
# (威力 is potency, 恢复力 what a heal cures for; a number after either.)
POTENCY = re.compile(r"(威力|恢复力)(?:提高|提升)?(?:为|至|到)?[：:]?\s*(\d[\d,]*)")
CONDITION = re.compile(r"(\w+)\((.*)$")


def _holds(condition: str, level: int, job: int) -> bool:
    match = CONDITION.match(condition)
    values = re.findall(r"PlayerParameter\(\d+\)|\d+", match.group(2)) if match else []
    if len(values) < 2:
        return False
    first, second = ({"PlayerParameter(68)": job, "PlayerParameter(72)": level}.get(value, 0) if value.startswith("P")
                     else int(value) for value in values[:2])
    return {"Equal": first == second, "NotEqual": first != second, "GreaterThan": first > second,
            "GreaterThanOrEqualTo": first >= second, "LessThan": first < second,
            "LessThanOrEqualTo": first <= second}.get(match.group(1), False)


def text_at(text: str, level: int, job: int) -> str:
    """A tooltip as a client at this level and job shows it."""
    out: list[str] = []
    open_: list[list[bool]] = []
    at = 0
    while at < len(text):
        if text.startswith("<If(", at):
            end = text.index(")>", at)
            open_.append([_holds(text[at + 4:end], level, job), False])
            at = end + 2
        elif text.startswith("<Else/>", at):
            open_[-1][1] = True
            at += 7
        elif text.startswith("</If>", at):
            open_.pop()
            at += 5
        elif text[at] == "<" and re.match(r"</?[A-Za-z]", text[at:at + 3]):
            end = text.index(">", at)
            name = text[at + 1:end]
            at = end + 1
            if name.startswith("UI"):  # a colour's number
                at = text.index(">", text.index("</", at)) + 1
        else:
            if all(first != otherwise for first, otherwise in open_):
                out.append(text[at])
            at += 1
    return "".join(out)


def of_tooltip(text: str) -> set[int]:
    return {int(number.replace(",", "")) for _, number in POTENCY.findall(text)}


class Scripts:
    def __init__(self, traits: dict[int, int]) -> None:
        if lua54 is None:
            raise RuntimeError("needs lupa: pip install lupa")
        self.lua = lua54.LuaRuntime(unpack_returned_tuples=True)
        self.lua.execute('setmetatable(_G, {__index = function(_, k) if type(k) == "string" and '
                         'k:match("^[A-Z][A-Z_0-9]*$") then return 0 end end})')
        self.lua.execute((repo.SCRIPTS / "Global.lua").read_text(encoding="utf-8"))
        self.lua.execute(MOCK)
        self.lua.globals()["__trait"] = lambda trait: traits.get(trait, 101)
        self.load = self.lua.eval('function(src) local env = setmetatable({}, {__index = _G}); '
                                  'load(src, "s", "t", env)(); return env.doAction end')

    def potencies(self, path: Path, level: int, job: int) -> tuple[set[int], set[int]]:
        """What it hits (and heals, and ticks) for at this level: with no status or gauge at play, and over every state
        it asks about."""
        source = path.read_text(encoding="utf-8")
        action = self.load(source)
        g = self.lua.globals()
        found: set[int] = set()
        asked: set[int] = set()
        self.lua.globals()["__ask"] = asked.add

        def run(combo: bool, statuses: dict[int, int], gauge: int, side: bool) -> None:
            player = self.lua.table_from({"is_player": True, "level": level, "classjob": job, "mp": 10000,
                                          "max_mp": 10000, "hp": 100, "max_hp": 100, "in_combat": True,
                                          "parameters": self.lua.table()})
            g["__p"], g["__g"], g["__st"], g["__side"] = player, gauge, self.lua.table_from(statuses), side
            self.lua.execute(PLAYER)
            self.lua.execute("local st = __st; __p.get_effect = function(self, id) __ask(id); if st[id] then return "
                             "{ param = st[id] } end end")
            effects = action(player, combo)
            for op in effects["ops"].values():
                values = list(op.values())
                name = values[0]
                amount = AMOUNTS.get(name)
                if amount is not None and len(values) > amount and isinstance(values[amount], (int, float)):
                    found.add(round(values[amount]))

        for combo, side in itertools.product((False, True), repeat=2):
            run(combo, {}, 0, side)
        plain = set(found)
        for combo, gauge, side in itertools.product((False, True), (3, 250), (False, True)):
            run(combo, {}, gauge, side)
        for status in list(asked)[:8]:
            for combo, gauge, side in itertools.product((False, True), (0, 3), (False, True)):
                for stacks in (1, 5):
                    run(combo, {status: stacks}, gauge, side)
        return plain, found


def tooltips(path: Path) -> dict[int, str]:
    with open(path, encoding="utf-8-sig", newline="") as sheet:
        return {int(row[0]): row[1] for row in csv.reader(sheet) if len(row) > 1 and row[0].isdigit()}


def players_actions(path: Path) -> dict[int, tuple[int, int]]:
    """Every action a job has, by the Action sheet: (ClassJob, the level it's learnt at.)"""
    with open(path, encoding="utf-8-sig", newline="") as sheet:
        rows = csv.reader(sheet)
        header = next(rows)
        at = {name: index for index, name in enumerate(header)}
        return {int(row[0]): (int(row[at["ClassJob"]]), int(row[at["ClassJobLevel"]])) for row in rows
                if row[0].isdigit() and row[at["ClassJob"]] not in ("", "-1", "0", "255")
                and row[at["IsPvP"]] == "False" and int(row[at["ClassJobLevel"]]) > 0}


def trait_levels(path: Path) -> dict[int, int]:
    with open(path, encoding="utf-8-sig", newline="") as sheet:
        rows = csv.reader(sheet)
        at = next(rows).index("Level")
        return {int(row[0]): int(row[at]) for row in rows if row[0].isdigit()}


def compare(tooltip_csv: Path, action_csv: Path, trait_csv: Path, jobs: set[int] | None = None) -> list[str]:
    """Every action whose script and tooltip differ at some level: the levels, what the tooltip says and what the script
    does."""
    texts = tooltips(tooltip_csv)
    scripts = action_scripts()
    run = Scripts(trait_levels(trait_csv))
    lines = []
    for action, (job, learnt) in sorted(players_actions(action_csv).items(), key=lambda entry: (entry[1], entry[0])):
        if action not in scripts or action not in texts or (jobs and CLASS_JOB.get(job, job) not in jobs):
            continue
        job = CLASS_JOB.get(job, job)
        bands: list[tuple[int, tuple]] = []
        for level in range(learnt, 101):
            says = of_tooltip(text_at(texts[action], level, job))
            plain, does = run.potencies(scripts[action], level, job)
            missing, extra = sorted(says - does), sorted(plain - says)
            state = (tuple(sorted(says)), tuple(missing), tuple(extra))
            if not bands or bands[-1][1] != state:
                bands.append((level, state))
        if any(missing or extra for _, (_, missing, extra) in bands):
            lines.append(f"job {job} {action} {scripts[action].name}")
            for level, (says, missing, extra) in bands:
                lines.append(f"    from {level}: tooltip {list(says)}"
                             + (f", script lacks {list(missing)}, has {list(extra)}" if missing or extra else ""))
    return lines
