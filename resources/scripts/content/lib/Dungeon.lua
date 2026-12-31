-- Dungeon: the shared framework a duty's script describes its way through with.
--
-- Every dungeon is made of the same things: packs whose fall opens the way (map effects, a gate, who comes out next),
-- places the party's steps set something off, boss rooms (a wall that goes up at the pull, a line, who is in the room
-- and keeps to it, the boss's hidden helpers, its talks and its waves), and what a wipe puts back. Each script wrote
-- them all by hand, so a fix found in one (Castrum Meridianum's boss re-pulled at once after a wipe, its room's four
-- walking out after the party) had to be found again in the others. A script now gives its duty's facts here, and
-- this does the rest the same way in every duty; what one duty does that no other does stays in its own script, in
-- the hooks each piece takes (`on_pull`, `on_cast`, `on_death`, `on_wipe`) or around the calls below.
--
-- Loaded by the server before each duty's script (servers/world/src/server/mod.rs) and by questkit's duty-sim. Pure
-- Lua. See docs/src/fork/dungeons.md ("The dungeon framework").
--
--   DUNGEON = Dungeon.new()
--   DUNGEON:pack({ layouts = { 9088382, 9088383 }, effects = { { 0, 2, 1 } }, spawns = { BOSS } })
--   DUNGEON:step({ name = "boss1_room", where = function(m) return Dungeon.within(m, MIDDLE, 26) end,
--       run = function(d) d:objective(0, 1) end })
--   DUNGEON:boss({ id = 1, layout = BOSS, wall = WALL, line = LINE, place = 434, middle = MIDDLE,
--       room = { members = { BOSS, 9169252 }, radius = 24 }, helpers = { layout = 0, count = 3 },
--       talker = { name = 557, pull = 33523, at = { { 14.6, 33524 } } },
--       waves = { action = 28774, after = 4.7, list = { { 9169258 }, { 9169264 } } },
--       on_death = function(d) d:objective(1, 2) end })
--   function onSetup(director) DUNGEON:setup(director) end
--   function onUpdate(director, health, player_health, info) DUNGEON:update(director, health, player_health, info) end
--   function onActorDeath(director, layout_id, position) DUNGEON:died(director, layout_id) end
--   function onActorCast(director, layout_id, action_id, actor_id, x, y, z) DUNGEON:cast(director, layout_id, ...) end
--   function onPartyWipe(director) DUNGEON:wipe(director) end
--   function onDutyRecommence(director) DUNGEON:recommence(director) end

Dungeon = {}
Dungeon.__index = Dungeon

-- An update is half a second.
Dungeon.UPDATES_PER_SECOND = 2
-- Retail's music in a fight and in the duty (BGM rows), unless a boss says otherwise.
Dungeon.BGM_BATTLE = 37
-- How long a battle talk shows (ms), unless a talker says otherwise.
Dungeon.TALK_MS = 6000
-- How someone in hiding comes out (ActionTimeline, and after how many seconds): Castrum Meridianum's three and two.
Dungeon.APPEAR_TIMELINE = 142
Dungeon.APPEAR_AFTER = 0.7

function Dungeon.new()
    local self = setmetatable({}, Dungeon)
    self.ticks = 0
    self.updating = false
    self.later = {}
    self.dead = {}
    self.done = {}
    self.party = {}
    -- The boss being fought (its `id`), nil between fights, "over" once the last has fallen.
    self.fight = nil
    -- Bosses on their way back home after a wipe (not pulled again until they're there.)
    self.resetting = {}
    self.wipes = 0
    self.packs = {}
    self.steps = {}
    self.bosses = {}
    self.helpers_of = {}
    self.helpers = {}
    self.next_helper = 0
    self.health = {}
    self.info = nil
    -- The duty's own clock in seconds (half a second an update), and what's due on it (`inSeconds`.)
    self.clock = 0
    self.timed = {}
    -- NPCs leading the way (`lead`.)
    self.leads = {}
    self.pursuits = {}
    -- (The framework's `onTimer` runs this one's.)
    Dungeon.current = self
    return self
end

-- ---- Time ----

-- Runs fn(director) so many seconds from now, by the director's clock (`director:now()`): what's due runs every
-- tenth of a second (the director's timer, `onTimer`), so it lands within 0.05 s of its time. Until 2026-11-29 this
-- counted the half-second updates, and whatever a duty timed came up to half a second off.
-- (Before the clock has been read, at onSetup or onCommence, the seconds wait for it: `began`.)
Dungeon.TIMER_HALF = 0.05
function Dungeon:after(seconds, fn)
    -- (`of`: the part of a fight it's a row of, `plays`.)
    if self.now == nil then
        table.insert(self.later, { wait = seconds, fn = fn, of = self.playing_part })
    else
        table.insert(self.later, { at = self.now + self:onTheClock(seconds), fn = fn, of = self.playing_part })
    end
end

-- With no clock to read (a director without `now`: a test's), the updates are the clock, and a step is as many of
-- them off as it always was: the nearest to its seconds, one more when asked for between updates.
function Dungeon:onTheClock(seconds)
    if not self.coarse then
        return seconds
    end
    local updates = math.max(1, math.floor(seconds * Dungeon.UPDATES_PER_SECOND + 0.5))
    if not self.updating then
        updates = updates + 1
    end
    return updates / Dungeon.UPDATES_PER_SECOND
end

function Dungeon:readClock(now)
    self.coarse = now == nil
    if now == nil then
        now = (self.now or 0) + (self.updating and 1 / Dungeon.UPDATES_PER_SECOND or 0)
    end
    self.now = now
    for _, entry in ipairs(self.later) do
        if entry.at == nil then
            if self.coarse then
                -- (Asked for before the first update: that update is the one it waited for.)
                local updates = math.max(1, math.floor(entry.wait * Dungeon.UPDATES_PER_SECOND + 0.5))
                entry.at = now + updates / Dungeon.UPDATES_PER_SECOND
            else
                entry.at = now + entry.wait
            end
        end
    end
end

-- The director's timer (`onTimer`): what's due.
function Dungeon:timer(director, now)
    self:readClock(now)
    self:runLater(director)
end

-- A duty's script has the framework's timer unless it gives its own `onTimer`.
function onTimer(director, now)
    if Dungeon.current ~= nil then
        Dungeon.current:timer(director, now)
    end
end

function Dungeon:runLater(director)
    local due, waiting = {}, {}
    for _, entry in ipairs(self.later) do
        if entry.at ~= nil and entry.at <= self.now + Dungeon.TIMER_HALF then
            table.insert(due, entry)
        else
            table.insert(waiting, entry)
        end
    end
    self.later = waiting
    table.sort(due, function(a, b) return a.at < b.at end)
    for _, entry in ipairs(due) do
        entry.fn(director)
    end
end

-- A clock table's rows ({ seconds, ... }) at their times from now, each run as `run(director, row)` if `still()` holds
-- then (a row under a quarter second at once): a trial's fight that keeps to one clock from its pull (the Porta
-- Decumana's two, to 0.3 s in every run.)
function Dungeon:schedule(director, rows, still, run)
    for _, row in ipairs(rows) do
        local go = function(d)
            if still() then
                run(d, row)
            end
        end
        if row[1] < 0.25 then
            go(director)
        else
            self:after(row[1], go)
        end
    end
end

-- ---- A fight in parts ----

-- A boss's fight goes in parts (from its pull, from a line of its at so much of its health, from its being back), each
-- a clock table of its own. `newPart` begins one: what the last still had to do is dropped. `plays` runs rows of
-- { seconds from now, fn(director) } for as long as the part and the fight last; with `every`, the same rows again and
-- again, that many seconds from one round's start to the next (each of the three hard trials of 2026-12-30.)
function Dungeon:newPart()
    self.part = (self.part or 0) + 1
end

function Dungeon:plays(director, rows, every)
    local part, fight, wipes = self.part, self.fight, self.wipes
    local function still()
        return self.part == part and self.fight == fight and self.wipes == wipes
    end
    -- (A row due at once runs as the rows are given: what it asks for later isn't one of them.)
    local due, coming = {}, {}
    for _, row in ipairs(rows) do
        table.insert(row[1] < 0.25 and due or coming, row)
    end
    self.playing_part = part
    self:schedule(director, coming, still, function(d, row) row[2](d) end)
    if every ~= nil then
        self:after(every, function(d)
            if still() then
                self:plays(d, rows, every)
            end
        end)
    end
    self.playing_part = nil
    self:schedule(director, due, still, function(d, row) row[2](d) end)
end

-- What's still to come of this part comes `seconds` sooner (an attack it skips; later, with less than none.)
function Dungeon:sooner(seconds)
    for _, entry in ipairs(self.later) do
        if entry.of ~= nil and entry.of == self.part and entry.at ~= nil then
            entry.at = entry.at - seconds
        end
    end
end

-- When a boss is free again: `usedFor` says it has just begun something that keeps it so many seconds, the first `cast`
-- of them its cast bar, the rest the lock after it. `casting` is whether the bar runs, `free` whether it's all over.
-- Retail's change parts (a line, a leap) under a lock, and begin what comes after once it's over.
function Dungeon:usedFor(seconds, cast)
    local now = self.now or self.clock
    self.busy_till = math.max(self.busy_till or 0, now + seconds)
    self.cast_till = math.max(self.cast_till or 0, now + (cast or 0))
end

function Dungeon:casting()
    return (self.now or self.clock) < (self.cast_till or 0)
end

-- (In how many seconds.)
function Dungeon:freeIn()
    return math.max((self.busy_till or 0) - (self.now or self.clock), 0.0)
end

function Dungeon:free()
    return self:freeIn() <= 0.0
end

-- Runs fn(director, health, info) once the clock is `seconds` on, at the start of an update (before the party, the
-- steps and the pulls are looked at), with that update's numbers: for a duty that keeps its own clock in seconds (the
-- Stone Vigil's dives and Swinges). `after` counts updates and runs at an update's end.
-- What's due on the clock goes (the Howling Eye's Garuda falling: none of her plumes or rain after her.)
function Dungeon:dropTimed()
    self.timed = {}
end

function Dungeon:inSeconds(seconds, fn, keep)
    -- `keep`: it runs on through a wipe too (the Copperbell Mines' rock coming down 10 s after its blast.)
    table.insert(self.timed, { at = self.clock + seconds, fn = fn, keep = keep })
end

function Dungeon:runTimed(director, health, info)
    local due, rest = {}, {}
    for _, task in ipairs(self.timed) do
        if task.at <= self.clock then
            table.insert(due, task)
        else
            table.insert(rest, task)
        end
    end
    self.timed = rest
    for _, task in ipairs(due) do
        task.fn(director, health, info)
    end
end

-- One that comes in along its own way before it goes for anyone: spawned, it runs its `way` ({ x, y, z } each; a fourth,
-- true, for one it jumps down to) at `speed` yalms a second (6 if not given), and at its end it's after whoever is
-- nearest. Retail's do in Snowcloak's cave: nine of them, the same line each in three runs to a tenth of a yalm, four
-- off a ledge the navmesh has no way down from.
Dungeon.RUNS_AT = 6.0
Dungeon.FALLS_AT = 13.0 -- (the server's, `sweep.rs`)
function Dungeon:comesIn(director, layout, from, way, speed)
    speed = speed or Dungeon.RUNS_AT
    local id = director:spawn_bnpc(layout) or layout
    director:hold_bnpc(id)
    director:sweep_bnpc_path(id, way, speed)
    local takes, at = 0, from
    for _, to in ipairs(way) do
        local dx, dz = to[1] - at[1], to[3] - at[3]
        if to[4] then
            takes = takes + math.sqrt(2 * math.max(at[2] - to[2], 0) / Dungeon.FALLS_AT)
        else
            takes = takes + math.sqrt(dx * dx + dz * dz) / speed
        end
        at = to
    end
    -- (A wipe on its way: it's let go of all the same, and goes for nobody.)
    local wipes = self.wipes
    self:inSeconds(takes, function(d)
        if self.dead[layout] then
            return
        end
        d:hold_bnpc(id, false)
        if self.wipes == wipes then
            d:set_hate(layout, nil, 1)
        end
    end, true)
    return id
end

-- True the first time it's asked for `name`, never again.
function Dungeon:once(name)
    if self.done[name] then
        return false
    end
    self.done[name] = true
    return true
end

-- ---- The party and the fallen ----

function Dungeon.within(member, at, yalms)
    local dx, dz = member.x - at.x, member.z - at.z
    return dx * dx + dz * dz <= yalms * yalms
end

function Dungeon:anyone(test)
    for _, member in ipairs(self.party) do
        if test(member) then
            return true
        end
    end
    return false
end

function Dungeon:allDead(layouts)
    for _, layout in ipairs(layouts) do
        if not self.dead[layout] then
            return false
        end
    end
    return true
end

function Dungeon:countDead(layouts)
    local count = 0
    for _, layout in ipairs(layouts) do
        if self.dead[layout] then
            count = count + 1
        end
    end
    return count
end

-- Those in hiding come out (spawned, then their appearing timeline.)
function Dungeon:comeOut(director, layouts, timeline, after)
    for _, layout in ipairs(layouts) do
        director:spawn_bnpc(layout)
        director:appear_bnpc(layout, timeline or Dungeon.APPEAR_TIMELINE, after or Dungeon.APPEAR_AFTER)
    end
end

-- ---- Leading the way ----

-- An NPC (layout ID) leads the way from `from` ({ x, y, z }, where it stands), leg by leg: { to = { x, y, z }, speed =
-- yalms a second, rotation = its facing there if it turns as it gets there } runs it there in a straight line
-- (`director:sweep_bnpc`), { wait = seconds } stands, and
-- { until_party = function(member) } stands until anyone of the party is where the test says; then
-- `on_end(director)`. It's held all the while (`director:hold_bnpc`), so nothing else moves it, and stays held.
-- Legs one after another at one speed, none turning it but the last, are one run by their points without a stop
-- (`director:sweep_bnpc_path`): retail's Praetorium Cid ran his seven to the terminal in one go (five runs), where a
-- sweep a leg stopped him at each till the next update (Bob's mark of 2026-11-24: "he stops on each one").
-- Retail's Cid in Castrum Meridianum ran ahead of the party, waited at a corner until they'd caught up and gone by,
-- and ran on to where he fought (four runs; Bob's mark of 2026-11-23: "cid is stationary he should move to a specific
-- location wait for us then begin moving".)
function Dungeon:lead(director, layout, from, legs, on_end)
    director:hold_bnpc(layout)
    table.insert(self.leads, { layout = layout, at = { x = from.x, y = from.y, z = from.z }, legs = legs, leg = 1,
                               on_end = on_end })
end

function Dungeon:runLeads(director)
    local going = {}
    for _, lead in ipairs(self.leads) do
        while true do
            local leg = lead.legs[lead.leg]
            if leg == nil then
                if lead.on_end ~= nil then
                    lead.on_end(director)
                end
                break
            end
            if lead.until_clock ~= nil then
                -- (Half a second an update: a leg ending between two is done at the later.)
                if self.clock + 1e-6 < lead.until_clock then
                    table.insert(going, lead)
                    break
                end
                lead.until_clock = nil
                if leg.to ~= nil and leg.rotation ~= nil then
                    director:move_bnpc(lead.layout, leg.to.x, leg.to.y, leg.to.z, leg.rotation)
                end
                lead.leg = lead.leg + 1
            elseif leg.to ~= nil then
                -- This leg and the ones straight after it at its speed, up to one that turns it.
                local last = lead.leg
                while leg.rotation == nil do
                    local next_leg = lead.legs[last + 1]
                    if next_leg == nil or next_leg.to == nil or next_leg.speed ~= leg.speed then
                        break
                    end
                    last = last + 1
                    if next_leg.rotation ~= nil then
                        break
                    end
                end
                local length = 0
                local points = {}
                local at = lead.at
                for i = lead.leg, last do
                    local to = lead.legs[i].to
                    local dx, dz = to.x - at.x, to.z - at.z
                    length = length + math.sqrt(dx * dx + dz * dz)
                    table.insert(points, { to.x, to.y, to.z })
                    at = to
                end
                if last == lead.leg then
                    director:sweep_bnpc(lead.layout, leg.to.x, leg.to.y, leg.to.z, leg.speed)
                else
                    director:sweep_bnpc_path(lead.layout, points, leg.speed)
                end
                lead.until_clock = self.clock + length / leg.speed
                lead.at = { x = at.x, y = at.y, z = at.z }
                -- Its end is the last leg's (its turn, if it turns there.)
                lead.leg = last
            elseif leg.wait ~= nil then
                lead.until_clock = self.clock + leg.wait
            elseif leg.until_party ~= nil and self:anyone(leg.until_party) then
                lead.leg = lead.leg + 1
            else
                table.insert(going, lead)
                break
            end
        end
    end
    self.leads = going
end

-- ---- Going for one of the party ----

-- An NPC (actor ID) goes for one of the party (`target`, their actor ID) and no one else: it stands `after` seconds,
-- then walks at `speed` yalms a second towards wherever they are, and within `reach` of them (centre to centre) uses
-- `action` on them, once (`on_reach(director)` then, if given). It's held (`director:hold_bnpc`): no auto-attack, no
-- other target, whoever hits it. Retail's Praetorium Death Claw (BNpcBase 14452, five runs): spawned tethered to one
-- of the party (`spawn_tethered_bnpc`), it stood 4.9 s, walked at 3.0 yalms a second after them alone and, the three
-- times it got there, used 28480 on them from 3.2 to 3.7 yalms; it never auto-attacked. It's re-aimed at them every
-- update (`director:sweep_bnpc` to just short of them.) A pursuit ends with its NPC (once seen), or its quarry, gone.
function Dungeon:pursue(director, npc, target, pursuit)
    director:hold_bnpc(npc)
    table.insert(self.pursuits, { npc = npc, target = target, speed = pursuit.speed, reach = pursuit.reach,
                                  action = pursuit.action, on_reach = pursuit.on_reach,
                                  from = self.clock + (pursuit.after or 0) })
end

function Dungeon:runPursuits(director)
    local going = {}
    for _, pursuit in ipairs(self.pursuits) do
        local it = self.info and self.info["actor" .. pursuit.npc]
        local quarry = nil
        for _, member in ipairs(self.party) do
            if member.id == pursuit.target then
                quarry = member
            end
        end
        -- (Its NPC may not be there yet, an update after its spawn: it's waited for, and the pursuit ends once it's
        -- been seen and is gone.)
        if it == nil and not pursuit.seen and quarry ~= nil then
            table.insert(going, pursuit)
        elseif it ~= nil and quarry ~= nil and not pursuit.reached then
            pursuit.seen = true
            table.insert(going, pursuit)
            if self.clock + 1e-6 >= pursuit.from then
                local dx, dz = quarry.x - it.x, quarry.z - it.z
                local distance = math.sqrt(dx * dx + dz * dz)
                if distance <= pursuit.reach then
                    pursuit.reached = true
                    director:sweep_bnpc(pursuit.npc, it.x, it.y or quarry.y, it.z, pursuit.speed)
                    if pursuit.action ~= nil then
                        director:actor_use_action(pursuit.npc, pursuit.action, pursuit.target)
                    end
                    if pursuit.on_reach ~= nil then
                        pursuit.on_reach(director)
                    end
                else
                    -- To just short of them (a tenth of its reach in, so it's there by its next look.)
                    local short = (pursuit.reach * 0.9) / distance
                    director:sweep_bnpc(pursuit.npc, quarry.x - dx * short, quarry.y, quarry.z - dz * short,
                                        pursuit.speed)
                end
            end
        end
    end
    self.pursuits = going
end

-- ---- Packs ----

-- A pack whose fall opens the way: once every one of `layouts` is dead (and `ready()`, if given), its map effects
-- ({ index, timeline, state }) play, `spawns` are spawned (`come_out`: they come out of hiding instead), and
-- `on_fall(director)` runs. `name` is what `done` calls it (`pack1`, `pack2`... if not given.)
function Dungeon:pack(pack)
    table.insert(self.packs, pack)
    pack.index = #self.packs
    pack.name = pack.name or ("pack" .. pack.index)
    return pack
end

function Dungeon:checkPacks(director)
    for _, pack in ipairs(self.packs) do
        if not self.done[pack.name] and (pack.ready == nil or pack.ready()) and self:allDead(pack.layouts) then
            self:once(pack.name)
            for _, effect in ipairs(pack.effects or {}) do
                director:map_effect(effect[1], effect[2], effect[3])
            end
            if pack.come_out then
                self:comeOut(director, pack.spawns or {})
            else
                for _, layout in ipairs(pack.spawns or {}) do
                    director:spawn_bnpc(layout)
                end
            end
            if pack.on_fall then
                pack.on_fall(director)
            end
        end
    end
end

-- ---- Steps ----

-- Somewhere the party's steps set something off, once: when `ready()` (if given) and anyone of the party passes
-- `where(member)`, `run(director)`. Steps are looked at in the order they're given, every update.
function Dungeon:step(step)
    table.insert(self.steps, step)
    return step
end

function Dungeon:checkSteps(director)
    for _, step in ipairs(self.steps) do
        if not self.done[step.name] and (step.ready == nil or step.ready()) and self:anyone(step.where) then
            self:once(step.name)
            step.run(director)
        end
    end
end

-- ---- Bosses ----

-- A boss and its room. `id` names its fight (`self.fight`); `layout` the boss; `wall`, `line` and `place` its room's
-- (`director:boss_room`, or `director:spawn_boss` for one that comes later: `comes_later`); `middle` its room's
-- middle; `room` = { members, radius }: they keep to it (`director:keep_in_room`); `helpers` = { layout, count }: its
-- hidden helpers, brought with it and held (`helperAt`, `helpersCast`); `bgm` its fight's music (`after_bgm` the
-- duty's after it falls); `talker` = { name, pull, at = { { seconds, text }... }, ms, until_fn }: its talks, at its
-- pull and so many seconds into its fight; `waves` = { action, after, list }: each of its casts of `action` brings
-- the next wave of `list` `after` seconds later (gone with its fall or a wipe); `ready()` whether it can be pulled
-- yet; `group` = { layouts }: several that are the boss together (pulled with any, fallen with the last; `layout`
-- the first of them); `pulled_by` = { layouts }: one of them after someone pulls it too; `arena` its room's range (a
-- layout ID, or its floor as { x, z, half_x, half_z, round }: Castrum Meridianum's, whose ranges aren't known);
-- `last`: its fall ends the duty's fights; `wall_shut_at_start`: its wall is a door retail spawned shut (Haukke Manor's
-- last), where every other boss's wall is opened at the start (`BossWallsOpenAtTheStartTest`). Hooks: `on_pull(director)`, `on_cast[action](director, x, y, z)` (or
-- `on_cast(director, action, x, y, z)`), `on_death(director, layout, position)` (the one that fell last, and where),
-- `on_wipe(director)`, `on_recommence(director)`.
function Dungeon:boss(boss)
    table.insert(self.bosses, boss)
    self.helpers_of[boss.id] = {}
    return boss
end

function Dungeon:bossById(id)
    for _, boss in ipairs(self.bosses) do
        if boss.id == id then
            return boss
        end
    end
    return nil
end

function Dungeon:bossByLayout(layout)
    for _, boss in ipairs(self.bosses) do
        if boss.layout == layout then
            return boss
        end
        for _, member in ipairs(boss.group or {}) do
            if member == layout then
                return boss
            end
        end
    end
    return nil
end

-- Its helpers come (held where its room's middle is.)
function Dungeon:bringHelpers(director, boss)
    local helpers = boss.helpers
    self.helpers_of[boss.id] = {}
    self.helpers_busy = {}
    if helpers == nil then
        return
    end
    local at = boss.middle
    for i = 1, helpers.count do
        -- (The simulator's spawns return nothing: the layout ID stands in there.)
        self.helpers_of[boss.id][i] = director:spawn_bnpc(helpers.layout, at.x, at.y, at.z, 0.0) or helpers.layout
        director:hold_bnpc(self.helpers_of[boss.id][i])
    end
end

function Dungeon:dropHelpers(director, boss)
    for _, helper in ipairs(self.helpers_of[boss.id] or {}) do
        -- `helpers.release`: let go first (ActorControl 417 with no one: the Copperbell Mines' first and last.)
        if boss.helpers and boss.helpers.release then
            director:release_bnpc(helper)
        end
        director:despawn_bnpc(helper)
    end
    self.helpers_of[boss.id] = {}
    self.helpers = {}
end

-- One of the boss's helpers whose last action is over, and this one's for `takes` seconds (its cast and the lock
-- after): the last of them first, those still at something passed over, as retail's directors picked (the Bowl of Embers
-- (Hard)'s eight plumes left out the helper of an Eruption not yet over, c7913fc7 and 1fe61bf6.) One told to cast in
-- its lock waits it out: three of eight plumes came a second after the rest in Bob's run of 2026-12-31. `first`: none
-- before this one (the ones before it have work of their own.)
function Dungeon:freeHelper(boss, takes, first)
    local helpers = self.helpers_of[boss.id] or {}
    local now = self.now or self.clock
    self.helpers_busy = self.helpers_busy or {}
    for i = #helpers, first or 1, -1 do
        local helper = helpers[i]
        if (self.helpers_busy[i] or 0) <= now then
            self.helpers_busy[i] = now + takes
            return helper
        end
    end
    return helpers[#helpers]
end

-- The next helper of the boss fought, put at a spot.
function Dungeon:helperAt(director, x, y, z, facing)
    if #self.helpers == 0 then
        return nil
    end
    self.next_helper = self.next_helper % #self.helpers + 1
    local helper = self.helpers[self.next_helper]
    director:warp_bnpc(helper, x, y, z, facing or 0.0)
    return helper
end

-- The boss being fought holds its timeline for `seconds` (`director:hold_timeline`): its next attack waits until its
-- helpers' attacks from this one have landed, while it auto-attacks as ever. Retail's Magitek Vanguard F-1 began each
-- attack as the last one's helpers' landed, never with them still down (Bob, 2026-11-22.)
function Dungeon:holdTimeline(director, seconds)
    local boss = self:bossById(self.fight)
    if boss ~= nil then
        director:hold_timeline(boss.layout, seconds)
    end
end

-- A helper casts `action` at each spot ({ x, z, facing }) at height `y`.
function Dungeon:helpersCast(director, action, spots, y)
    for _, spot in ipairs(spots) do
        local helper = self:helperAt(director, spot[1], y, spot[2], spot[3])
        if helper ~= nil then
            director:actor_use_action(helper, action)
        end
    end
end

-- A helper casts for someone: before its cast it's let go of whoever it cast for last (ActorControl 417 with no
-- one), takes their BNpcName (ActorControl 98) and is theirs (417 with their actor ID), so the cast and its hit show
-- under their name. Thornmarch (Hard)'s twelve helpers, spawned under its first moogle's name, did so 0.04 to 0.09 s
-- before every one of their casts: 721 and its moogle for the spread, 722 for the towers, 725 and the king for the
-- stack and for the two tanks' (Bob's Chronofoil capture a6893e03, 22 casts; Connor's af05916c, 18.)
-- `whose` = { id = their actor ID, name = their BNpcName }.
Dungeon.CONTROL_NAME = 98
Dungeon.CONTROL_OWNER = 417
Dungeon.NO_ONE = 0xE0000000
function Dungeon:castsFor(director, helper, whose)
    if helper == nil or whose == nil or whose.id == nil then
        return
    end
    director:bnpc_control(helper, Dungeon.CONTROL_OWNER, { Dungeon.NO_ONE })
    if whose.name ~= nil then
        director:bnpc_control(helper, Dungeon.CONTROL_NAME, { whose.name })
    end
    director:bnpc_control(helper, Dungeon.CONTROL_OWNER, { whose.id })
end

-- A helper's cast on each of the party, from where they stand (aimed at them.)
-- `opts` (all optional): `lockon` = a Lockon row put over each of them as the casts begin (ActorControl 34 from
-- them, as retail sends it), `at` = { x, z } where the helpers stand instead (retail's Praetorium helpers cast 28472
-- and 28492 from the room's middle, each named one of the party: a circle round them that follows them, with Lockon
-- 96 over them; captures 9ba7d981, 50e72631 and 6320ae56), `whose` = whom they cast for (`castsFor`.)
function Dungeon:helpersOnEach(director, action, y, opts)
    opts = opts or {}
    for _, member in ipairs(self.party) do
        local x, z = member.x, member.z
        if opts.at then
            x, z = opts.at.x, opts.at.z
        end
        local helper = self:helperAt(director, x, y, z)
        if helper ~= nil then
            self:castsFor(director, helper, opts.whose)
            director:actor_use_action(helper, action, member.id)
            if opts.lockon then
                self:lockon(director, member.id, opts.lockon)
            end
        end
    end
end

-- A lock-on marker (Lockon row `row`) over actor `id`, as retail puts one over whom an attack is coming for:
-- ActorControl 34 [row, id] from them (the Praetorium's spread circles: 96.)
function Dungeon:lockon(director, id, row)
    director:actor_control(id, 34, { row, id })
end

-- Its room comes as the boss does: the wall open, the line shown, its helpers held, its NPCs kept to it.
function Dungeon:setUpRoom(director, boss)
    if boss.room then
        local middle = boss.middle
        director:keep_in_room(boss.room.members, middle.x, middle.y, middle.z, boss.room.radius)
    end
end

-- The last boss and its room, when it comes later than the start (a cutscene, a wipe.)
function Dungeon:bringBoss(director, boss)
    director:spawn_boss(boss.layout, boss.wall, boss.line, boss.place, boss.arena)
    self:bringHelpers(director, boss)
end

-- Whether `boss` is pulled: hurt, or after someone. After a wipe a boss isn't pulled again until it has been back home,
-- whole and with no one to fight: it was hurt and still had a target as the party went back, and the fight began again
-- at once, its talk with it (Bob's marks of 2026-11-20 at Castrum Meridianum: "the dialogue also played for the black
-- eft after a reset".)
function Dungeon:pulled(boss)
    local layout = boss.layout
    local it = self.info and self.info[layout]
    if it == nil and boss.group then
        -- A group's first may have fallen: whichever of it is there.
        for _, member in ipairs(boss.group) do
            it = it or (self.info and self.info[member])
        end
    end
    -- One of `pulled_by` (or of its `group`) after someone pulls it too (Brayflox's first boss with its three adds,
    -- Haukke Manor's pair), even before the boss is out (the Tam-Tara Deepcroft's rooms: the pack's pull is the room's
    -- fight, its boss called by the pack's fall.)
    local by, others_there = false, false
    local others = {}
    for _, other in ipairs(boss.pulled_by or {}) do
        table.insert(others, other)
    end
    for _, other in ipairs(boss.group or {}) do
        table.insert(others, other)
    end
    for _, other in ipairs(others) do
        local them = self.info and self.info[other]
        if them ~= nil then
            others_there = true
            if them.target ~= nil then
                by = true
            end
        end
    end
    if it == nil and not (others_there and boss.pulled_by) then
        return false
    end
    local health = self.health[layout]
    if self.resetting[layout] then
        if (it == nil or it.target == nil) and not by and (health == nil or health >= 100) then
            self.resetting[layout] = nil
        end
        return false
    end
    return by or (it ~= nil and it.target ~= nil) or (health ~= nil and health < 100)
end

-- A boss that goes to a spot of its room for what it does next: it runs there at `speed`, turns to `rotation` once
-- there (retail's Shiva 0.3 s after), and keeps to itself for `keeps` seconds in all, turning to and following no one.
-- Returns how long the run takes. (Shiva to the middle, facing south, for her soldiers: three pulls of three.)
Dungeon.TURNS_AFTER = 0.3
function Dungeon:goesTo(director, boss, spot, rotation, speed, keeps)
    local it = self.info and self.info[boss]
    local takes = 0
    if it ~= nil and it.x ~= nil then
        takes = math.sqrt((spot.x - it.x) ^ 2 + (spot.z - it.z) ^ 2) / speed
    end
    director:busy_bnpc(boss, math.max(keeps, takes + 2 * Dungeon.TURNS_AFTER))
    if takes > 0 then
        director:sweep_bnpc(boss, spot.x, spot.y, spot.z, speed)
    end
    self:after(takes + Dungeon.TURNS_AFTER, function(d)
        d:move_bnpc(boss, spot.x, spot.y, spot.z, rotation, math.floor(speed * 10))
    end)
    return takes
end

-- Those of the party who stand.
function Dungeon:standing()
    local list = {}
    for _, one in ipairs(self.party) do
        if one.id ~= nil and one.x ~= nil and (one.hp == nil or one.hp > 0) then
            table.insert(list, one)
        end
    end
    return list
end

-- `count` of those standing at random, none twice: not whoever `boss` (a layout ID) is fighting unless there's no one
-- else (or, with `everyone`, too few without them), and of these roles first when `roles` ({ "healer", "ranged" }) says
-- so, the others only to make up the number.
function Dungeon:someOf(count, boss, roles, everyone)
    local fought = boss and self:foughtBy(boss)
    local first, second, last = {}, {}, {}
    for _, one in ipairs(self:standing()) do
        local wanted = roles == nil
        for _, role in ipairs(roles or {}) do
            wanted = wanted or self:isA(one, role)
        end
        if fought ~= nil and one.id == fought.id then
            table.insert(last, one)
        else
            table.insert(wanted and first or second, one)
        end
    end
    local picked = {}
    for _, list in ipairs({ first, second }) do
        while #picked < count and #list > 0 do
            table.insert(picked, table.remove(list, math.random(#list)))
        end
    end
    if #last > 0 and (#picked == 0 or (everyone and #picked < count)) then
        table.insert(picked, last[1])
    end
    return picked
end

-- Whoever of the party an enemy is fighting.
function Dungeon:foughtBy(enemy)
    local it = self.info and self.info[enemy]
    for _, member in ipairs(self.party) do
        if it ~= nil and member.id ~= nil and member.id == it.target_id then
            return member
        end
    end
end

-- Asked each update: the bot that holds `boss` brings it back once it has strayed more than `within` yalms from
-- `middle` ({ x, z }), by going `reach` (how far off the boss fights) past the middle till it's half as far. A knockback or an
-- attack got out of takes a tank off, its boss after it, and nothing brought them back: Shiva fought from 12 to 15
-- yalms out for a minute and a half (Bob's run of 2026-12-25; retail's was never more than 6.4 from it.) A player who
-- tanks goes where they like.
function Dungeon:bringsBack(director, boss, middle, within, reach)
    local it, tank = self.info and self.info[boss], self:foughtBy(boss)
    if it == nil or it.x == nil or tank == nil or tank.player then
        self.straying = nil
        return
    end
    local dx, dz = it.x - middle.x, it.z - middle.z
    local away = math.sqrt(dx * dx + dz * dz)
    if away > within then
        self.straying = boss
    elseif self.straying == boss and away <= within / 2 then
        self.straying = nil
    end
    if self.straying == boss then
        director:member_position(tank.id, middle.x - dx / away * reach, middle.z - dz / away * reach, 1.0)
    end
end

-- The duty's music, said as it changes: a wipe leaves the fight's playing, and retail said nothing of it at the next
-- pull (the Stone Vigil's first boss lost to and pulled again in Bob's captures 1cefedf4 and 216f28eb, Snowcloak's
-- second in 44b21690: one BGM each, at the first pull.)
function Dungeon:music(director, id)
    if self.playing ~= id then
        self.playing = id
        director:set_bgm(id)
    end
end

-- The roles of the party's NPCs, by class and job.
local ROLES = {
    tank = { 1, 3, 19, 21, 32, 37 }, melee = { 2, 4, 20, 22, 29, 30, 34, 39, 41 }, healer = { 6, 24, 28, 33, 40 },
    ranged = { 5, 7, 23, 25, 26, 27, 31, 35, 36, 38, 42 },
}

-- Whether one of the party has that role.
function Dungeon:isA(member, role)
    for _, class_job in ipairs(ROLES[role] or {}) do
        if member.class_job == class_job then
            return true
        end
    end
    return false
end

-- Whether someone other than a player has that role in the party.
function Dungeon:hasMember(role)
    for _, member in ipairs(self.party) do
        if not member.player and self:isA(member, role) then
            return true
        end
    end
    return false
end

-- Duty Support's lines (`{ role, NpcYell, seconds, with = role, without = role }`): retail's go by who came along, one
-- answering another only if they're both there and someone else speaking up for one who isn't (Snowcloak's three sets of
-- three, Bob's captures 44b21690, ae9f13ce and 7cf9b2be.)
function Dungeon:says(director, lines)
    for _, line in ipairs(lines) do
        if (line.with == nil or self:hasMember(line.with))
            and (line.without == nil or not self:hasMember(line.without)) then
            director:party_npc_yell(line[1], line[2], line[3])
        end
    end
end

function Dungeon:pull(director, boss)
    self.fight = boss.id
    self.waves_brought = 0
    if boss.bgm ~= false then
        self:music(director, boss.bgm or Dungeon.BGM_BATTLE)
    end
    local talker = boss.talker
    if talker then
        local ms = talker.ms or Dungeon.TALK_MS
        if talker.pull then
            director:battle_talk(boss.layout, talker.name, talker.pull, 0, ms)
        end
        for _, row in ipairs(talker.at or {}) do
            self:after(row[1], function(d)
                if self.fight == boss.id and (talker.still == nil or talker.still()) then
                    d:battle_talk(boss.layout, talker.name, row[2], 0, ms)
                end
            end)
        end
    end
    self.helpers = self.helpers_of[boss.id] or {}
    self.next_helper = 0
    if boss.on_pull then
        boss.on_pull(director)
    end
end

function Dungeon:dropWaves(director, boss)
    for _, wave in ipairs(boss.waves and boss.waves.list or {}) do
        for _, layout in ipairs(wave) do
            director:despawn_bnpc(layout)
        end
    end
end

-- ---- What the server calls ----

function Dungeon:setup(director)
    for _, boss in ipairs(self.bosses) do
        if not boss.comes_later then
            for _, layout in ipairs(boss.group or { boss.layout }) do
                director:boss_room(layout, boss.wall, boss.line, boss.place, boss.triggers or {}, boss.arena)
            end
        end
        self:setUpRoom(director, boss)
    end
    -- The walls stand open until a pull; the rooms' lines wait (`eobjs_at_setup = false`: its room's are left to
    -- `spawn_boss` as it comes.)
    for _, boss in ipairs(self.bosses) do
        if boss.wall and boss.eobjs_at_setup ~= false then
            director:hide_eobj(boss.wall)
        end
    end
    for _, boss in ipairs(self.bosses) do
        if boss.line and boss.eobjs_at_setup ~= false then
            director:show_eobj(boss.line)
        end
    end
end

-- Brings each boss's helpers that's there from the start (after the script's own setup, as it wants.)
function Dungeon:bringStartingHelpers(director)
    for _, boss in ipairs(self.bosses) do
        if not boss.comes_later and boss.helpers then
            self:bringHelpers(director, boss)
        end
    end
end

-- Every player of the instance ("player1", "player2"...; "player" alone when that's all there is), then the party's
-- NPCs ("party1"...): before 2026-11-21 only "player", one of them, so a Duty Finder run's other players set nothing
-- off (the Stone Vigil's ranges took them all.)
local function members(info)
    local keys = {}
    local index = 1
    while info["player" .. index] ~= nil do
        table.insert(keys, "player" .. index)
        index = index + 1
    end
    if #keys == 0 and info.player ~= nil then
        table.insert(keys, "player")
    end
    -- (In their numbers' order: a table's own order changes from one Lua state to the next, so a script's roll picked
    -- someone else each time, and the contract tests of Snowcloak passed or failed by it, 2026-12-23.)
    local npcs = {}
    for key, _ in pairs(info) do
        if type(key) == "string" and key:sub(1, 5) == "party" then
            table.insert(npcs, key)
        end
    end
    table.sort(npcs, function(a, b)
        local first, second = tonumber(a:sub(6)) or 0, tonumber(b:sub(6)) or 0
        return first < second or (first == second and a < b)
    end)
    for _, key in ipairs(npcs) do
        table.insert(keys, key)
    end
    return keys
end

-- Every update: the clock's due (`inSeconds`), the party, the steps, the pulls; then `between(director)` (the
-- script's own, if given), then what's due (`after`).
function Dungeon:update(director, health, player_health, info, between)
    self.ticks = self.ticks + 1
    self.clock = self.clock + 1 / Dungeon.UPDATES_PER_SECOND
    self.updating = true
    self:readClock(director:now())
    local since = self.now - (self.updated or self.now)
    self.updated = self.now
    self.health = health or {}
    -- A boss that can't act (stunned) has its clock stand still.
    local boss = self:bossById(self.fight)
    if boss ~= nil and info ~= nil and info[boss.layout] ~= nil and info[boss.layout].held then
        self:sooner(-since)
    end
    self:runTimed(director, health, info)
    if info ~= nil then
        self.info = info
        self.party = {}
        local listed = {}
        for _, key in ipairs(members(info)) do
            local actor = info[key]
            -- (Someone with no place yet, at the origin, isn't anywhere; `in_the_party(actor)`, if a script gives it,
            -- says who else isn't: the Porta Decumana's, whoever is out of the arena. Each of them once, whatever
            -- names they're under: `questkit duty-sim` has a retail run's other players as "player2" and "party2"
            -- both, and Thornmarch (Hard)'s spread came down on fifteen of its eight until 2026-12-04.)
            if not (actor.x == 0 and actor.z == 0) and (self.in_the_party == nil or self.in_the_party(actor))
                and not (actor.id ~= nil and listed[actor.id]) then
                if actor.id ~= nil then
                    listed[actor.id] = true
                end
                -- (A player and a party bot have no BNpcBase; only Duty Support's members do. Kept once seen: one who
                -- fell isn't listed.)
                if (actor.base_id or 0) ~= 0 then
                    self.duty_support = true
                end
                table.insert(self.party, { x = actor.x, y = actor.y or 0, z = actor.z, id = actor.id,
                                           hp = actor.hp, base_id = actor.base_id or 0,
                                           class_job = actor.class_job, rotation = actor.rotation,
                                           player = key:sub(1, 6) == "player" })
            end
        end
        self:checkSteps(director)
        self:runLeads(director)
        self:runPursuits(director)
        if self.fight == nil then
            for _, boss in ipairs(self.bosses) do
                local fallen = boss.group and self:allDead(boss.group) or (not boss.group and self.dead[boss.layout])
                -- (A fight ended without a death, by `fell`, is over too: Sastasha's captains, who run off hurt.)
                fallen = fallen or self.done["fell" .. boss.id]
                if not fallen and (boss.ready == nil or boss.ready()) and self:pulled(boss) then
                    self:pull(director, boss)
                    break
                end
            end
        end
        if between then
            between(director)
        end
    end
    self:runLater(director)
    self.updating = false
end

function Dungeon:cast(director, layout_id, action_id, actor_id, x, y, z, target_id)
    local boss = self:bossByLayout(layout_id)
    if boss == nil or self.fight ~= boss.id then
        return
    end
    local waves = boss.waves
    if waves and action_id == waves.action then
        self.waves_brought = (self.waves_brought or 0) + 1
        local wave = waves.list[self.waves_brought]
        if wave ~= nil then
            self:after(waves.after, function(d)
                if self.fight == boss.id then
                    -- Each comes out already in the boss's fight, with the party's enmity on the boss: it goes for
                    -- whoever holds the most, the tank (`director:join_fight`): retail's Black Eft's three waves, 14
                    -- of 14 the moment they appeared (Bob's mark of 2026-11-23.)
                    for _, layout in ipairs(wave) do
                        d:spawn_bnpc(layout)
                        d:join_fight(layout, boss.layout)
                    end
                end
            end)
        end
    end
    if type(boss.on_cast) == "table" and boss.on_cast[action_id] then
        boss.on_cast[action_id](director, x, y, z, actor_id, target_id)
    elseif type(boss.on_cast) == "function" then
        -- (`target_id`: whom it's aimed at, the Navel's Rock Throw's.)
        boss.on_cast(director, action_id, x, y, z, actor_id, target_id)
    end
end

function Dungeon:died(director, layout_id, position)
    self.dead[layout_id] = true
    self:checkPacks(director)
    local boss = self:bossByLayout(layout_id)
    if boss == nil then
        return
    end
    -- A group falls with the last of it.
    if boss.group and not self:allDead(boss.group) then
        return
    end
    self:fell(director, boss, layout_id, position)
end

-- A boss's fight is over: by its death (`died`: the last of its group, and where it fell, go to `on_death`), or as a
-- script says (one that ends at 1 HP.) Once only.
function Dungeon:fell(director, boss, layout_id, position)
    if self.fight == "over" or self.done["fell" .. boss.id] then
        return
    end
    self.done["fell" .. boss.id] = true
    self.fight = boss.last and "over" or nil
    if not boss.last then
        director:boss_fell(boss.id) -- (its EXP; the last's comes with the clear)
    end
    -- What was due in its fight goes (`after`); the clock's (`inSeconds`) stays: what a duty set off on it runs on
    -- after a boss falls (Brayflox's goblin's lines, the dragon flying off.)
    self.later = {}
    self:dropHelpers(director, boss)
    self:dropWaves(director, boss)
    if boss.after_bgm then
        self:music(director, boss.after_bgm)
    end
    if boss.on_death then
        boss.on_death(director, layout_id, position)
    end
end

-- Everyone down: the fight they fell in is forgotten (the bosses' rooms reset themselves, and none is pulled again
-- till it's home and whole), its waves go, and the boss's `on_wipe` runs.
function Dungeon:wipe(director)
    if self.fight == "over" then
        return
    end
    self.wipes = self.wipes + 1
    self.busy_till, self.cast_till = 0, 0
    for _, boss in ipairs(self.bosses) do
        self.resetting[boss.layout] = true
    end
    local was = self:bossById(self.fight)
    self.fight = nil
    self.later = {}
    local kept = {}
    for _, task in ipairs(self.timed) do
        if task.keep then
            table.insert(kept, task)
        end
    end
    self.timed = kept
    self.helpers = {}
    if was then
        self:dropWaves(director, was)
        if was.on_wipe then
            was.on_wipe(director)
        end
    end
end

function Dungeon:recommence(director)
    for _, boss in ipairs(self.bosses) do
        if boss.on_recommence then
            boss.on_recommence(director)
        end
    end
end
