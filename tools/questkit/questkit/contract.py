"""questkit contract: every hook the simulators call on a script, with its arguments, as JSON lines.

The simulators (`duty-sim`, `battle-sim`, `replay`) play retail's runs to the scripts through stand-ins for the server's
objects, which take anything. This writes down what they called, so the server's own tests
(`servers/world/src/server/contract_tests.rs`) call the same hooks through its real functions and objects: a method that
isn't there, an argument of another kind or an ID the script doesn't know fails there and not in game.

One line each:
* `{"run": name, "script": path, "kind": "duty"|"battle"|"quest", "globals": {...}}`: a fresh Lua state for the script.
* `{"hook": name, "at": clock, "args": [...], "rolls": [...], "did": n, "scenes": [...], "state": {...}}`: a hook called from outside
  the script; `did` is how many calls it made on the stand-in (but `UNCOUNTED`), `rolls` what `math.random` gave it, `scenes` a quest's scenes it
  played. A table is `{"t": [[key, value], ...]}`, and the
  stand-in itself `"@"`.
"""

from __future__ import annotations

import json
from pathlib import Path

from . import repo

# Set by `write`: takes a line. None (always, but for `questkit contract`): nothing is wrapped.
SINK = None

# Left out of what a hook `did`: whom an NPC goes after next (`set_hate`) goes by healths a point apart and the order of a
# table; the rest leave no task on the server's director (a variable, a boss's room, a question.)
UNCOUNTED = {"set_hate", "set_data", "data", "boss_room"}

WRAP = """
local enc
local function str(s)
  return '"' .. s:gsub('[%c"\\\\\\128-\\255]', function(c) return string.format('\\\\u%04x', c:byte()) end) .. '"'
end
enc = function(v)
  local kind = type(v)
  if kind == "number" then
    if v ~= v or v == math.huge or v == -math.huge then return "null" end
    return math.type(v) == "integer" and string.format("%d", v) or string.format("%.9g", v)
  elseif kind == "string" then return str(v)
  elseif kind == "boolean" then return tostring(v)
  elseif kind == "nil" then return "null"
  elseif kind == "table" and getmetatable(v) == nil then
    local parts = {}
    for key, value in pairs(v) do parts[#parts + 1] = "[" .. enc(key) .. "," .. enc(value) .. "]" end
    return '{"t":[' .. table.concat(parts, ",") .. ']}'
  end
  return '"@"'
end
local depth = 0
local rolls = {}
local roll = math.random
math.random = function(...)
  local rolled = roll(...)
  rolls[#rolls + 1] = enc(rolled)
  return rolled
end
local hooks = {}
for name, own in pairs(_G) do
  if type(own) == "function" and type(name) == "string" and name:match("^on[A-Z]") then hooks[name] = own end
end
for name, own in pairs(hooks) do
  _G[name] = function(...)
    if depth > 0 then return own(...) end
    local args = {}
    for n = 1, select("#", ...) do args[n] = enc((select(n, ...))) end
    rolls = {}
    CONTRACT_BEGIN()
    depth = depth + 1
    local results = table.pack(pcall(own, ...))
    depth = depth - 1
    CONTRACT_END(name, "[" .. table.concat(args, ",") .. "]", "[" .. table.concat(rolls, ",") .. "]")
    if not results[1] then error(results[2], 0) end
    return table.unpack(results, 2, results.n)
  end
end
"""


def watch(lua, script, kind: str, name: str, clock, calls, state=None, globals_=None) -> None:
    """Has every hook of a script just loaded write its line. `clock()` is the simulator's time, `calls()` what the
    stand-in has been told so far, `state()` what else the server's object needs to be told before the hook."""
    if SINK is None:
        return
    SINK(json.dumps({"run": name, "script": str(Path(script).resolve().relative_to(repo.ROOT)), "kind": kind,
                     "globals": globals_ or {}}))
    before = {}

    def begin():
        before["calls"] = len(calls())
        before["at"] = clock()
        before["state"] = json.dumps(state() if state else {})

    def end(hook, args, rolls):
        did = sum(1 for call in calls()[before["calls"]:] if not (isinstance(call, tuple) and call[1] in UNCOUNTED))
        scenes = [call.args[0] for call in calls()[before["calls"]:] if getattr(call, "kind", None) == "scene"]
        SINK(f'{{"hook":"{hook}","at":{before["at"]:.3f},"did":{did},"scenes":{scenes},"args":{args},"rolls":{rolls},'
             f'"state":{before["state"]}}}')

    g = lua.globals()
    g.CONTRACT_BEGIN, g.CONTRACT_END = begin, end
    lua.execute(WRAP)


def shortest_of_each(paths: list[Path]) -> list[Path]:
    """One fixture of each duty's script, the smallest."""
    chosen: dict[str, Path] = {}
    for path in sorted((path for path in paths if path.name != "known.json"),
                       key=lambda path: (path.stat().st_size, path.name)):
        chosen.setdefault(json.loads(path.read_text())["script"], path)
    return sorted(chosen.values())


def write(kind: str, sink, only: list[int] | None = None, one_each: bool = False) -> int:
    """Plays every fixture of a kind (`one_each`: one of each duty's) and gives `sink` the lines. The runs' own verdicts
    are the simulators' to give."""
    global SINK
    SINK = sink
    try:
        if kind == "duties":
            from . import duty_sim
            if one_each:
                for path in shortest_of_each(duty_sim.all_fixtures()):
                    fixture = json.loads(path.read_text())
                    duty_sim.simulate(fixture, path.stem)
                    duty_sim.rehearse_wipes(fixture, path.stem)
                return 0
            results = duty_sim.run_all(only)
        elif kind == "battles":
            from . import battle_sim
            results = battle_sim.run_all(only)
        else:
            from . import replay
            results = replay.run_all(only)
    finally:
        SINK = None
    return len(results)
