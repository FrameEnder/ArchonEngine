# Quest battles and directors

Quest battles are the solo duties inside story quests (Chasing Shadows, Spirithold Broken, Leia's Legacy, To Guard a
Guardian, Underneath the Sultantree). The fork added them on top of upstream's content directors.

## Entering one

1. The quest offers it. On the client, talking to the right NPC/object during the right sequence plays a scene that
   asks the client to show **YesNoQuestBattle**. The client first sends client trigger **9003** (Kawari's
   `ClientTriggerCommand::OpenUnk1`; `unk1` is the callback slot, `unk2` the command, 10 for this prompt) and waits.
   During a quest event the server answers with actor control **925**, `ServerRequestReply { callback_index, command,
   argument, result }` (`main.rs`, `events::content::quest_battle_prompt`), which the client hands to
   `ServerRequestCallbackManager`. Only then does the prompt open. Retail's reply (60 prompts in Bob's and Connor's
   Chronofoil captures) is `[0, 10, the QuestBattle, losses]`: **the battle named again**, which the client reads the
   prompt's level sync from, and **how many times the player has lost it** (0 the first time, 1 after a loss, up to
   5 over five losses of battle 59). Kawari answered `[0, 10, 0, 0]` until 2026-11-14 and every prompt said "Level:
   1" (Bob's screenshot of Escape from Castrum Centri's, which syncs to 50). The losses are counted since logging in
   and cleared by a win (what clears them on retail isn't known). **The prompt's difficulty** (2026-11-15) is client
   trigger **823** (`ClientTriggerCommand::SoloQuestBattleDifficulty`; the client's `StartSoloQuestBattle`: 0 Normal,
   1 Easy, 2 Very Easy): the prompt sends 0 as it opens and what was picked as it's confirmed. Retail took no notice
   of 2 before a first attempt (Questionable asks for Very Easy every time: Bob's capture d1c46dff has `[0, 2, 0]`
   before battles 63, 64 and 65, each begun as any other) and, after a loss, began the battle with **the Echo**:
   as it commences ActorControl 20 `[239, 0]`, the director's LogMessage 3212 and the player's HP full at twice its
   maximum (1962 → 3924, 2198 → 4396), and for the battle twice the damage dealt and twice the healing done (Bob's
   White Mage in battle 65, the lost run against the one with it: Stone II 289 → 575 a hit, Holy 190 → 405, Cure II
   767 → 1552; what it took was unchanged). Both retail wins of battle 65 by a White Mage (Bob's and Connor's
   e834e436) were such retries; of 60 prompts no other came with 2 after a loss, and none with 1.
   `quest_battle_difficulty` (only Very Easy, only after a loss), `ZoneConnection::quest_battle_echo` (the HP, in
   `base_parameters`), `director::give_quest_battle_echo`, `modifiers::DAMAGE_DEALT` and `HEALING_DEALT` (status
   239). Outside quests, 9003 still gets upstream's retainer list. (Found with Kawari Probe in
   `f4e7ad8`; the first attempt used Sapphire's EventBattleDialog, actor control 924.) The server always allows entry;
   retail presumably checks something first.
2. The scene returns `1` if the player agreed; the quest script calls
   `player:join_quest_battle(QUESTBATTLE0, TERRITORYTYPE0)`.
3. The server creates a **solo instance** of that territory with a **QuestBattle director**, scripted by
   `resources/scripts/content/questbattle/<QuestBattle id>.lua`. The instance gets the server's Lua state (FATE code
   needs it; an empty state crashed the server in `0663bfc`).
4. It's a duty (2026-10-27): its ContentFinderCondition is the row whose Content is the battle and whose territory
   is where it's fought, so ZoneInit names it and the player is synced to it ([Level Sync](level-sync.md)). ZoneInit
   also carries where the player starts, as retail's does (every zone change; Kawari sent the origin).
5. Its NPCs come from the territory's drop-in (`resources/dropins/fst_f1_planmap.json` layers named
   `QB_<quest script>_001`), with positions, levels and HP from Sapphire or a retail recording. **Each NPC is held to
   how retail spawned it** (2026-11-14): `tools/questkit/retail_spawns.json` (`questkit chronofoil <captures>
   --spawns`, every instanced territory's battle NPCs from every capture: BNpcBase, BNpcName, level, HP, character
   data flags, display flags, Mount, ModelChara) and `questkit lint` (CI) fails on any field a layer has otherwise,
   and on an NPC retail spawned there that no layer has (unless the layer lists it as `"unplaced"`: known of from the table, its spot in no capture at hand; Heart of the Forest's 4290121 and 4290123); `lint --fix-spawns` writes retail's in. Layers had been
   written once from an export, by hand or by script, and what they left out showed only when Bob played: Fool Me
   Twice's boss and Escape from Castrum Centri's Wedge ride Magitek Reapers (Mount 14) and stood on foot (Bob's
   bundle 20261114-015635). Its first run set 329 NPCs in 13 drop-ins to retail's: character data flags 3 (0x1 with
   hostile, the passive bit on retail's quest battle enemies) for most, 114 made hostile and 21 passive as retail
   had them, display flags 0x40000 (`UNK1`) on most, 8 HPs, and the two mounts.

## Director script

Globals the script sets:

| Global | Meaning |
|---|---|
| `START_POSITION = {x, y, z}`, `START_ROTATION` | Where the player appears. |
| `EXIT_AFTER_WIN = {territory, x, y, z, rotation}` | Where a won battle sends the player when they leave it, instead of back where they entered it from (also where a logout after the win puts them): Lord of the Inferno's sends them on to Southern Thanalan. A lost one always goes back. |
| QuestBattle sheet variables | Injected like quest variables (`INIT_POP_01`, `BNPC_NAME_01`, `DEF_ACTION_*`…). Scripts use `X or <number>` so they still work if a name is missing. |

Callbacks:

| Callback | When |
|---|---|
| `onSetup(director)` | The instance was created. |
| `onCommence(director)` | The player is in: spawn NPCs, set the first sequence, start the chatter. A dungeon's script that defines it hears it as the duty commences (DutyCommence, since 2026-11-03): Brayflox's Longstop's dragon flies off 3.7 s later. |
| `onUpdate(director, health, player_health, info)` | Every logic tick (500 ms). `health` maps each living NPC's layout ID to its health %, `player_health` the player's; `info` has everyone's real numbers and position (`info[layout] = { hp, max_hp, x, y, z, rotation }`; `rotation`, which way it faces, since 2026-12-06, `info.player` the same, and the party's NPCs, which have no layout ID, as `info.party1`, `info.party2`...), for highest-HP and nearest choices. (`held`, since 2026-12-30: whether it can't act for a status, a stunned boss.) Waves, thresholds and timed steps live here. Since 2026-10-30 every player is in `info` too, as `player1`, `player2`... (`player` is one of them), and an NPC targeting a party NPC (no layout ID) has `target` `"party"` (it had none, so a boss pulled by a Duty Support tank looked unpulled.) Since 2026-11-06 each entry has its actor ID (`id`) and its target's (`target_id`, when it has one): whom the Navel's Weight of the Land isn't under, and where a gaoled player stands. Since 2026-12-04 an NPC's has `second_id` too, the second on its enmity list among the living (`director::second_hated`; none with fewer than two): whom Thornmarch (Hard)'s king's 29206 falls on. Since 2026-12-27 each player has `gauge` too, their job gauge by name (`info.player.gauge.white_mana`; `job_gauge::GaugeField`): The Crimson Duelist's lines on the Red Mage's mana. Since 2026-12-09 each has `class_job` too (a player's and a bot's class or job; `Dungeon` keeps it in `D.party`): The Whorleater (Hard)'s Waterspout comes down on the healers. `info[…].casting` is whether its cast bar is running (2026-12-29). |
| `onActorCast(director, layout_id, action_id, actor_id, x, y, z, target_id)` | An NPC began an action from its timeline or rotation (its cast bar, or an instant one). Optional. For scripts that answer what a boss does: the Copperbell Mines' Kottos' 28543 sets off its markers and leaps. Since 2026-10-30 also where its target stood as it began (`x, y, z`, nil without one): the Thousand Maws of Toto-Rak's last boss's eggs land where its 698 was aimed. Since 2026-11-06 the target's actor ID after them (`target_id`, nil without one): the Navel's Rock Throw gaols that one. |
| `onActionLanded(director, layout_id, action_id, players, caster)` | (`caster`, the actor ID of who used it, since 2026-12-06; a helper with no layout ID is heard only if its action's script says `effects:heard()`.) A battle NPC's action landed on players (it wasn't dodged or missed), half a second after it went off, as its result does (`QueuedTaskData::ActionLanded`, from `execute_action`); `players` is how many. Optional. The clay golems' breath (quest battles 15, 18, 29): sequence and second line only when it hit (2026-11-17). |
| `onActionLandedOnNpcs(director, layout_id, action_id, npcs, caster)` | (2026-12-09) The same for NPCs with a layout ID that an action landed on: `npcs` is a list of their layout IDs (`QueuedTaskData::ActionLanded`'s `npcs`). Optional. Chasing Shadows' Yda and Papalymo shout as the elm's 863 first lands on them. battle-sim's `landed_npcs`. |
| `onActionEvaded(director, layout_id, action_id, caster, evader)` | (2026-12-06) A battle NPC's action did nothing to `evader` (an actor ID), who had the status its script names (`effects:evaded_with(status)`): half a second after it, as `onActionLanded`. The Path Infernal's duty's dodge. Optional. |
| `onPlayerAction(director, actor_id, action_id)` | (2026-12-06) A player used an action whose script asks for it (`effects:heard()`): the Path Infernal's duty's 34515, whose first use ends its hints. Optional. |
| `onWalkInFinished(director, actor_id, argument)` | (2026-12-06) The client's ClientTrigger 606 as a walk the director sent the player on (`walk_in_event`) ends, with the walk's own argument. Optional. |
| `onDirectorTrigger(director, actor_id, id, arg1, arg2, arg3)` | (2026-12-06) A ClientTrigger 808 for this director that the server has no name for: a quick time event's answer, `[0x80000002, which]`. Optional. |
| `onHealthFloor(director, layout_id, actor_id)` | (2026-12-30) An NPC has come down to the health its director holds it at (`set_health_floor`), once, till the floor is set again: for one that goes at 1 HP instead of dying (the Howling Eye (Hard)'s sisters and monoliths.) |
| `onActorDeath(director, layout_id, position, actor_id)` | An NPC died; `actor_id` (since 2026-12-25) says which of several brought out from one layout. `onUpdate`'s `info` lists only the living, so this is the way to know of a death. Optional (the server skips it when a script, or a FATE's, doesn't define it). |
| `onPlayerDeath(director)` | The player fell. |
| `onPartyWipe(director)` | A duty's party wipe (every player down, `server/wipe.rs`), as everyone is sent back to the start: reset the fight (the Bowl of Embers takes Ifrit away and brings him back). Whatever the script had `delay`ed is dropped first. Optional. |
| `onDutyRecommence(director)` | The duty begins again after a wipe (DutyRecommence). Optional. |
| `onActorGuarded(director, layout_id, attacker)` | (2026-11-18) An NPC with its guard up (`guard_front`) blocked a hit from `attacker` (an actor ID): Cape Westwind's boss answers through a helper a second later. Optional. |
| `onSceneFinished(director, scene)` | A player finished one of the director's own scenes (`play_scene`), e.g. a cutscene halfway through. Optional. |
| `onObjectTalk(director, actor_id, object_id, base_id)` | A player talked to an event object of a quest battle's (one it brought out with `spawn_eobj`: a quest battle's object with no event of its own gets the director as its handler, as retail's rosary in In the Eyes of Gods and Men did). The script answers with no scene, as retail: `event_action(bar, actor_id, object_id)`, then `onEventActionCast` as the bar ends, which finishes the event (`finish_gimmick`). Since 2026-11-07 the server ends a director's bar as retail does, ActorControlTarget EventAction `[0, id]` on its target (a quest's bar always had it; the dungeons' keys and doors didn't). Since 2026-12-09 both go to everyone near, not to the one using it alone (another player's bar at the Whorleater's converter was sent to the capturing player), and `event_action` given an event object's base ID puts the bar on its actor (retail's names the object). Without it, or for anything else in the battle (an event NPC), the server plays EVENT_QIB_NOT_TALK (scene 10001) as before (`ToServer::QuestBattleTalk`, `FromServer::QuestBattleNotTalk`; since 2026-11-06). |
| `onContentNpc(director, actor_id, id, npc, results)` | A player's talk with a duty's ContentNpc (row `id`, event NPC actor `npc`) returned: the server played its scene (4, flags 0x2000, retail's for ContentNpc 1) and the script finishes the event (`finish_gimmick(actor_id)`); without it the event just finishes. Brayflox's Longstop's key (2026-11-03). |

Director methods (`servers/world/src/server/director.rs`), the ones the fork added:

| Method | Does |
|---|---|
| `spawn_bnpc(layout_id, x, y, z, rotation)` | (upstream) Spawns a drop-in NPC, and returns its actor ID (fork): several spawned from one layout ID (retail's invisible helpers share one) can then be told apart by the methods below that take an actor ID. With a position (fork, 2026-10-30) it spawns there instead of its layout's spot, and faces `rotation` if given: the Thousand Maws of Toto-Rak's adds and eggs, one layout ID each, wherever retail put them. |
| `delay(seconds)` | The tasks queued after it wait that long (to the tick, 500 ms), until the next `delay` (`delay(0)` is at once again): a boss's choreography timed to the tenth of a second from one moment (`LuaDirectorTask::Later`, `Instance::later_director_tasks`). |
| `boss_fell(n)` | (2026-12-25) A duty's `n`th boss, not its last, fell: its InstanceContent.BossExp to every player ([Clear rewards](dungeons.md#clear-rewards)). `Dungeon:fell` says it. |
| `warp_bnpc(npc, x, y, z, rotation, keep_facing)` | Puts an NPC (actor ID or layout ID) somewhere at once: an ActorSetPos from it, as retail moves its helpers before they cast. `keep_facing` (2026-11-23) keeps the way it faces (else `rotation`, 0 if not given): Castrum Meridianum's last boss put at each volley's spot. |
| `control_self(category, { params })` | (2026-12-06) An ActorControlSelf of any category, with up to five parameters, to every player in the instance: the ones Kawari has no name for (the Path Infernal's duty's duty actions, 1512, 1513, 1515, 1516, and its quick time events' 236, 240, 253, 260, 263.) |
| `walk_in_event(actor_id, path, { x, y, z }, rotation, speed, argument, kind)` | (2026-12-06) A WalkInEvent to that player: the client walks them along the zone's ClientPath to the spot (`speed` 150 unless given) and says so when it's there (`onWalkInFinished`.) |
| `aim_action(npc, action, x, y, z)` | (`npc` an actor ID too since 2026-12-06, for one of several helpers; and a cast the director starts, `use_action` or `actor_use_action`, is placed where it's aimed: its ActorCast's position and its area's.) (2026-11-18) Where the NPC's action at no one is aimed from now on: the position its landing carries (`Instance::action_aims`), which is where the client plays it to. Cape Westwind's boss's leap, 28872, names the arena's middle ([Combat](combat.md), "An action at no one that isn't an area"). |
| `jump_bnpc(npc, x, y, z, rotation, speed, keep_facing)` | (`speed`, the ActorMove's speed byte, 90 unless given, and `keep_facing`, true to land facing as it stood, since 2026-11-18: Cape Westwind's boss's were 60 and kept.) An NPC (actor ID or layout ID) leaps somewhere: ActorControl `SnapNextMove` (239) then an ActorMove there (speed byte 90), as retail's Kottos landed each leap; it carries on from where it lands. Without `rotation` it faces the way it leapt (retail's Kottos did). |
| `hold_timeline(npc, seconds)` | Holds an NPC's timeline, its rotation too since 2026-12-27, (actor ID or layout ID) that long: what comes due meanwhile waits until then (late, not dropped), while it moves and auto-attacks as ever (`Instance::timeline_held`; a longer hold already on stays, `hold_timeline_until`). A boss's next attack waits for its helpers' to land: the Magitek Vanguard F-1's (Bob, 2026-11-22: its Targeted Support marks were still down into its Hypercharge). |
| `busy_bnpc(npc, seconds)` | Keeps an NPC (actor ID or layout ID) from moving, turning or acting on its own for that long, its timeline still counting (`Instance::busy_npcs`): Kottos from its 28543 to its 28546, through its leaps. |
| `guard_front(npc, degrees)` | (2026-11-18) The NPC holds a guard up in front of it, `degrees` to each side of its facing (nil or 0 lowers it): a damaging hit from inside it is blocked for nothing (effect 6) with none of its statuses, and the script hears `onActorGuarded`. Cape Westwind's boss with his shield up after 28866. `action::guards_against`; test `a_guard_takes_a_hit_from_in_front`. |
| `root_bnpc(npc, seconds)` | Keeps an NPC (actor ID or layout ID) where it stands for that long: it doesn't move, but acts as ever, its timeline and attacks included (`Instance::rooted_npcs`; `busy_bnpc` would hold its timeline's actions back until it's over): Lady Amandine standing 4.9 s beside her eye where she leapt, using 28643 there. |
| `delay_timeline(npc, seconds)` | (2026-12-27) Stops a `from_pull` timeline's clock for that long (`Instance::timeline_stopped`): everything after comes that much later. A hold only puts off what comes due meanwhile, the clock going on, so what came after a held action stayed where it was. Beroald's round goes on 4.6 s later with a 9507 of his director's in it (quest battle 157). |
| `restart_timeline(npc, anchor)` | Starts a `from_pull` timeline's clock again from now for its points `after` `anchor` (an action's ID, as a point with `restarts` does, or any number the timeline uses for a phase), so the director begins a boss's phase: Ifrit's at 80 % and 50 % (his lines' text IDs, 2601 and 2602) and after Hellfire (458). |
| `move_bnpc(npc, x, y, z, rotation, speed)` | One ActorMove there (no snap), which the client walks the NPC along: the last Copperbell boss going to the middle for 28760. `speed` is the ActorMove's speed byte (90 unless given; retail's walk is 20, its run 60): Haukke Manor's eye drifting through the last room's door at a walk. |
| `sweep_bnpc(npc, x, y, z, speed, delay, helper, action, every, cast_after, walking)` | Sends an NPC (actor ID or layout ID) down a straight line to (x, y, z) at `speed` yalms a second, `delay` seconds from now: an ActorMove each tick to where it will be by the next (byte `speed` × 10), as retail's every 0.31 s, and its position along the line on the server (a single ActorMove far off, as `move_bnpc` sends, snaps the NPC there on the client). Without `action`, just a run (the Stone Vigil's first boss to its Swinge spots). `helper` (an NPC, or the walker itself if nil) uses `action` (instant) where the walker is every `every` seconds, from `cast_after` seconds on (`delay` if nil) until it arrives, put there first with an ActorSetPos. The way ahead of it is a danger the party gets out of while it moves (`server/sweep.rs`). Retail's Koshchei's whirlwinds and their helpers in the Stone Vigil. A new sweep of the same NPC replaces its old one; a wipe ends them all. `walking` sends its ActorMoves with movement type 2 (its walk) whatever its speed, as quest battle 86's darting bombs; otherwise 0, a run. |
| `sweep_bnpc_path(npc, points, speed, delay)` | (2026-11-24) An NPC run by several points in one go (`{ { x, y, z }, ... }`, the last its end) at `speed`, no stop at any: each tick's ActorMove is where it will be a tick on along the whole way, round a corner if one comes (`Sweep::via`). Retail's Praetorium Cid ran his seven to the terminal so (five runs); one sweep a point stopped him at each (Bob's mark: "he stops on each one"). Test `a_path_goes_on_round_its_points_without_stopping`. A point with a fourth, `true`, it jumps down to (2026-12-23, `Sweep::falls`: a fall at 13 yalms/s², its ActorMoves of type 0x30, the first with state 1; Snowcloak's cave.) |
| `party_spots(action, x, z, spots, react_low, react_high, inside)` | Where the party goes as an enemy casts `action` from near (x, z) (within 3 yalms; anywhere if nil): `spots = { tank = { x, z }, healer = { x, z }, dps = { x, z } }` (also `melee`, `ranged`, `dps2`), each member to its role's spot, caught or not, setting off `react_low`-`react_high` s after the cast begins (0.0-0.3 if nil), unless the spot is in an attack being cast (then by the shapes). With `inside` true the spots stand inside `action`'s own area by design (one that covers the arena and hurts less farther out: Titan's Geocrush) and only the other attacks being cast send a member to the shapes (2026-11-09). Set in `onSetup`: retail's Duty Support members' spots for a duty's big casts ([Party Bots](party-bots.md#how-it-fights)). The same action and place set again takes the new spots. |
| `party_positions(spots, seconds)` | Sends the party to `spots` (as `party_spots`') for `seconds`, whatever is being cast; nil calls it off (a wipe does too). The Stone Vigil's flight before the Sheets of Ice, and the whirlwinds' lanes. |
| `member_position(actor_id, x, z, seconds)` | Sends one party member (a bot) to a spot for `seconds`, before its role's spot; without a spot, calls it off (`dodge::MemberCue`). Thornmarch (Hard)'s comets' two. |
| `hazard(key, x, y, z, radius, seconds)`, `clear_hazard(key)` | Names a circle on the ground that hurts whoever stands in it, for `seconds`: the bots leave it, keep out of it and walk round it (`dodge::Hazard`; [Party bots](party-bots.md)). Thornmarch (Hard)'s pool. |
| `engage_bnpc(npc, target)` | An NPC (actor ID or layout ID) joins the fight as retail's did, without fighting on its own: ActorControl ToggleWeapon (weapon out), SetEventState 0, SetBattle and SetTarget `target` (an NPC; `director::engage_npc`). Without `target` it leaves the fight: weapon away, SetBattle off, its target cleared. Quest battle 86's talker (since 2026-11-11). |
| `hold_attacks(npc, held)` | (2026-11-18) Stops the NPC's auto-attacks (`held` defaults to true) or lets them go again; its timeline and moves go on. Cape Westwind's boss while the four are out and in his last part. |
| `hold_bnpc(npc, held)` | Holds an NPC (actor ID or layout ID; `held` defaults to true): `npc_behavior` leaves it alone (no noticing, chasing, timeline or enmity on players), so it does only what the director has it do, as retail's boss helpers (`Instance::held_npcs`). |
| `fade_out_bnpc(npc)` | Fades an NPC (actor ID or layout ID) out, as retail does before taking away one that leaves without dying: ActorControl `FadeOut` (607) `[itself, 1, 0, 100]` from it; despawn it a moment later (retail's DeleteActor came 0.6-1.4 s after). Brotherly Love's beast and Claxio as "Duty Complete" played. |
| `retreat_bnpc(npc, x, y, z)` | The NPC gives up the fight and runs back to where it appeared, paying no attention to anyone (an open-world leash's return: enmity cleared every tick, its target dropped, no health back in content). Whoever was after it can chase it. Brotherly Love's beast as its friends fell. With `x, y, z` (since 2026-11-03) it runs there instead, along the navmesh (its home from then on): Haukke Manor's eye to the last room's door. A cast it was in the middle of is cancelled (CancelCast 537 `[537, 1, action, 0]`, retail's for the eye's 514). |
| `release_bnpc(npc)` | ActorControl 417 with no one (0xE0000000) from the NPC, as retail let each boss helper go the moment its boss died. |
| `set_model_scale(npc, row)` | Draws an NPC at another ModelScale row (ActorControl 48, `SetModelScale`), as retail grew the second Copperbell boss (16, 17, 18). |
| `actor_use_action(actor_id, action, target_actor_id)` | `use_action` by actor IDs; with no target the NPC casts on itself, as retail's helpers do (an area attack cast on oneself lands on everyone inside it the caster's battalion is at war with, `action.rs`). |
| `set_sequence(n)` | Sets the director's sequence and sends DirectorVars (its first byte is the sequence). The client's own battle script reacts to it (e.g. `OnSequence001` sets the duty objective). `0xFE` = lost, shows "Duty Failed". |
| `complete_quest_battle(quest_sequence, stay, finish_scene, finish_flags, variables, fanfare, quest_log, finish_params)` | Wins: the quest moves to `quest_sequence` (with `variables`, a table of quest variable index 0–5 to value, in the same journal update: Lurkers in the Grotto's UI8BH, `{ [1] = 0x10 }`, as retail sets it; replay reads the battle script's `QUEST_VARS_AFTER_WIN` for its `battle_won` step), "Duty Complete" and the victory fanfare (60001) play (unless `fanfare`, the sixth argument, is `false`: Lord of the Inferno's battle goes straight into its cutscene, as retail's), then `finish_scene` (default 6, `QUEST_BATTLE_SCENE_FINISH`; retail plays 6 in Chasing Shadows and Leia's Legacy, 11 in To Guard a Guardian, 9 in Spirithold Broken) with `finish_flags` (default 0x2001, HIDE_HOTBAR and NO_DEFAULT_CAMERA, as retail plays all of them but Spirithold Broken's, a cutscene with 0xF8402EFB), and the players go back when it ends. With `stay = true` the players remain (for closing lines) until `leave_quest_battle()`. `quest_log` (since 2026-11-12) is a LogMessage row the quest's own event shows as the finish scene ends: Austerities of Wind's LOGMESSAGE0 (3675), as retail sent it then from quest 1095 (Bob's Kawari Recorder export of 2026-11-12). |
| `leave_quest_battle()` | Sends the players back where they entered. |
| `fail_quest_battle()` | Loses: players go back where they entered, the quest stays on the same step to retry. Retail sets sequence `0xFE` first and sends them out about 6 s later. |
| `toss_player(who, x, y, z, gimmick_jump)` | (2026-11-24) Throws someone (an actor ID: a player, a bot) through the air to (x, y, z): ActorControl 220 (ExecuteGimmickJump) from them to everyone, with the landing, the GimmickJump row (10 unless given) and the duty's count of tosses; the server has them there. The Jade Stoa's seizings (eleven throws in Bob's capture 84700114). |
| `actor_control(who, category, params)` | (2026-11-24) An ActorControl from any actor (an actor ID, a player's or a bot's too, or a BNpc's layout ID) to everyone, itself included: a marker over one of the party comes from them (the Jade Stoa's 34 [101, their ID]). `bnpc_control` is a BNpc's, to the others. |
| `launcher(layout, on)` | (2026-11-24) Puts one of the zone's launchers (`launchers.json`, [Combat](combat.md)) off (`on` false: it rests, whoever is near) or on again (`Instance::launchers_off`). Retail's ten in the Praetorium cast only while their stretch was fought, though the party was near before and after (five runs). |
| `aim_bnpc(npc, target)` | (2026-11-23) The NPC's target (SetTarget, ActorControlTarget 50) and nothing else: its weapon and battle left as they are (`engage_bnpc` draws the weapon and enters battle too); no `target` clears it (`director::aim_npc`). Retail's Cid took Castrum Meridianum's generator as his target with no other ActorControl. |
| `show_attacks(npc, target, shown)` | (2026-11-23) The NPC's attacks on `target` are only shown: each hit lands as a Miss and does nothing, no damage, no status, no enmity (`Instance::shown_attacks`, `action::only_shown`); `shown` false makes them real again. Retail's Cid hit Castrum Meridianum's generator every 2.05 s, 266 Misses in four runs, its health untouched. |
| `join_fight(npc, with)` | NPC `npc` (actor ID or layout ID) joins the fight of `with`: it takes on the enmity the party holds on `with`, each as much as there, so it goes for whoever holds the most (the tank), or 300 on the first player in when `with` holds none (`fight_enmity_of`). An add that appears has pulled no one, so the party's enmity decides (Bob, 2026-11-23). The dungeon framework's waves (retail's Black Eft's went for the tank the moment they appeared, Bob's mark of 2026-11-23). |
| `set_hate(npc, target, amount)` | Gives NPC `npc` (a layout ID, or since 2026-10-27 an actor ID from `spawn_bnpc` for one of several sharing a layout ID, as Trial by Wind's two 4248510 wind sprites) enmity on `target` (another NPC's layout ID, or the player when `nil`). Used to make allies and enemies fight each other. |
| `use_action(npc, action, target)` | Makes an NPC use an action (with its cast bar and area aimed where the target stands). |
| `end_fight()` | The fight is over: every NPC still standing forgets whom it hated, sheathes, leaves battle and drops its target, the players leave battle (retail's packets the moment Victory in Peril's boss fell: ActorControl ToggleWeapon 0 and SetBattle 0, ActorControlTarget SetTarget 0), and none takes anyone on again (`Instance::fight_over`: not hits, heals or damage over time, nor anyone coming close). `complete_quest_battle` does it too, so no one fights on through "Duty Complete" and the closing scene. |
| `battle_talk(npc, name_id, text_id, icon, duration_ms, kind, style)` | (`style`, since 2026-11-17: the packet's byte after `kind`, 0 unless given; retail's was 6 and 7 for the Porta Decumana's lines under BNpcNames 2183 and 2664 and 0 for every other battle talk in the captures; what it changes on screen isn't known.)  The **battle talk window** (DirectorPopupMessage, opcode 162 on 7.57), as retail shows it: the packet goes out with the player's own actor as its source, as retail's (all 89 in Bob's Chronofoil captures of 2026-11-16 and 17; from the speaker until 2026-11-17), and the portrait is the packet's `icon`, which retail left 0 for most speakers (58 of the 89: every one of quest battles 25, 29, 69, 76 and 82) and set for a few (73175 and 73176 in Cape Westwind, 73187 for quest battle 35's ally); `text_id` is the content's text by ID (retail's IDs from a recording; one outside the content's range crashes the client), `name_id` the speaker's BNpcName, `icon` the portrait, 4000 ms unless given. It comes from `npc` if it's there. `kind` is the speaker's object kind, 2 (BattleNpc) unless given; 3 (EventNpc) makes `name_id` an ENpcResident, for a speaker who isn't in the fight (Victory in Peril's watcher). A name that isn't in the sheet `kind` points to crashes the client. A `talk` step passes its speaker's `kind`. |
| `play_scene(scene, flags, params, arg)` | (`params`, the scene's parameters, and `arg`, the event's argument, since 2026-11-18: Cape Westwind's scene 5 as the player falls, `{ 1, 2 }` and 2; without them as before.) Plays one of the director's scenes for every player (event type GameProgress), e.g. To Guard a Guardian's cutscene, scene 6 with flags `0xF8402EFB`. The script hears `onSceneFinished` when it's over. |
| `despawn_bnpc(layout_id)` | Removes an NPC (layout ID, or an actor ID from `spawn_bnpc`) without it dying (no `onActorDeath`). By layout ID, every NPC of that layout (since 2026-11-26: one of the Praetorium's Death Claws outlived a wipe). |
| `share_health(one, other)` | (2026-12-09) Two NPCs (layout or actor IDs) with one health: what one has, the other has too, sent; `share_health(one)` parts them (The Whorleater (Hard)'s head and tail; [Combat](combat.md#one-health-for-two)). |
| `scale_action(action, factor)` | (2026-12-09) The director's NPCs' `action` does `factor` of its damage until called again with 1 or nothing (Tidal Wave under the Whorleater's barrier; [Combat](combat.md#an-action-made-weaker-for-a-while)). |
| `eobj_timeline(eobj, { state, animation }, gone)` | (2026-12-23) An event object (EObj or layout ID) plays its shared group's timeline and stays so: ActorControl 413 from it, and the state for whoever it's spawned for later (SpawnObject's `args1`). `gone` true takes what it blocks out of the collision, false puts it back, nil leaves it. Snowcloak's walls of snow and winds: `{ 4, 8 }` and `{ 1, 2 }`. |
| `stops_sheltering(npc)` | (2026-12-23) That NPC (an actor ID) shelters no one any more from what its kind does (`action_areas.json`'s `sheltered_by`), though it still stands: a burst shard of Snowcloak's last boss. |
| `fixate_bnpc(npc, target)` | (2026-12-31) The NPC (actor or layout ID) goes for `target` (the same) and no one else, whoever hits or provokes it, till `target` is gone (`Instance::fixed_targets`, `npc_behavior::whom_it_goes_for`); then for whoever has hurt it most. No `target` lets it choose again. The Howling Eyes' razor plumes and their monoliths. |
| `stand_till_hit(npc, seconds)` | (2026-12-31) The NPC stands where it is till it's first hurt, `seconds` at the most, its timeline going on (`Instance::standing_till_hit`). The Howling Eyes' plumes: 4.9 s. |
| `focus_bnpc(who)` | (2026-11-26) The party's damage-dealing bots go for this NPC (layout or actor ID) first, while it's up (`Instance::party_focus`); the last one named before those named earlier (2026-12-31): the Praetorium's Death Claw, which retail's Duty Support damage dealer hit 2.3 and 4.8 s after each came. |
| `let_go_unseen(who)` | (2026-11-25) Lets an NPC go (layout or actor ID, an event NPC too) without telling the clients, as retail lets some go: no DeleteActor; each client keeps it until the next spawn takes its spawn index, which replaces it there (`NetworkState::let_go_unseen`, `SpawnAllocator::free_unseen`: an index given up so is handed out first). The Praetorium's Gaius: retail's SpawnNpc for a helper of the first boss took his index 2.4 s into cutscene 280, and he was gone as it ended. |
| `spawn_tethered_bnpc(layout_id, to, channeling, x, y, z, rotation)` | Spawns a drop-in NPC tethered to `to` (an actor ID: a player, a bot; or an NPC's layout ID): its spawn's tether target and Channeling row, the line the client draws between them until the NPC dies; at (x, y, z) facing `rotation` if given; returns its actor ID. The Tam-Tara Deepcroft's shields to Galvanth (Channeling 1); the Praetorium's Death Claws to one of the party (Channeling 17, 2026-11-24). |
| `stop_cast(npc, message)` | (2026-11-17) Cuts short what an NPC (actor ID or layout ID) is casting, as the fight itself does: the cast's task is dropped, so it never lands, and everyone near gets CancelCast (ActorControl 15) `[message, 1, action, 0]`; `message` is 537 unless given (retail's for a cast the fight stops; 538 is an interrupt's, 540 came with a caster's death). The Porta Decumana's 29435, 28510 and 28990, stopped 19.0, 17.9 and 21.9 s into their casts. `action::cut_cast_short`; test `a_cast_the_fight_stops_never_lands`. |
| `set_start(x, y, z, rotation)` | (2026-11-17) Where a wipe sends everyone from now on (`Instance::quest_battle_start`, which a quest's solo duty has from its script), instead of the duty's entrance: the Porta Decumana's second arena. |
| `update_shortcut_spot(x, y, z, rotation)` | (2026-11-18) Shows the duty's shortcut and points it at a spot, for a duty whose pop ranges aren't known (`update_shortcut` takes one): whoever uses it is put there as `warp_players` does it (PrepareZoning, then ActorSetPos). Castrum Meridianum's, outside its last room ([Dungeons](dungeons.md#castrum-meridianum)) |
| `mount_player(actor_id, mount)` | (2026-11-18) Puts a player on a mount as an event does, with no summoning cast, or takes them off theirs (mount 0): `FromServer::MountByEvent` to their connection, `ZoneConnection::mount_by_event` and `dismount_by_event` (the same as a quest's `player:mount_by_event`). The Praetorium's armour (EObj 2012819: Mount 17 as its event action ends) and its end 1.6 s into cutscene 392 |
| `warp_players(x, y, z, rotation)` | Moves every player in the instance through a loading screen to a position in it (PrepareZoning to the same territory, then ActorSetPos). |
| `keep_in_room({ npcs }, x, y, z, radius)` | (2026-11-21) Those NPCs (layout IDs) keep to a boss room, the circle of `radius` round (x, y, z) (`Instance::rooms`, `Room`): they notice only whoever is inside it, the rest are pulled when one of them is (its target theirs), and a chase stops a yalm short of the edge (`Room::keep_inside`). Castrum Meridianum's Black Eft and its four: retail's were pulled within 2.1 s of each other as the player came 7 to 11 yalms inside the line (24 out), none more than 10.7 yalms from the middle; Kawari's four noticed the party at the door 11 s before their boss and walked out after it (Bob's mark of 2026-11-21). Test `a_boss_rooms_enemies_keep_to_it` |
| `set_notice(npc, notices)` | With `false`, an aggressive NPC no longer notices whoever comes close (players or allied NPCs, `AGGRO_RANGE`); it fights only when hit or sent after someone (`set_hate`). `true` restores it. Kept per layout ID for the instance (`Instance::unaware_npcs`). |
| `set_invulnerable(npc, invulnerable)` | Whether NPC `npc` takes damage (its `currently_invulnerable`, as a timeline's invulnerability timepoint sets it). The Tam-Tara Deepcroft's last boss while a shield stands. |
| `boss_room(boss, wall, line, place, triggers, arena)` | A boss arena whose boss isn't spawned with it (`spawn_boss(boss, wall, line, place, arena)` spawns and seals on the boss's own pull): sealed 15 s after the boss or any of `triggers` (layout IDs) goes for someone (logs 2012, 2013, the wall shown), opened when `boss` dies (both hidden, log 2014). The Tam-Tara Deepcroft's rooms, sealed by their pack's pull.Called for several bosses with the same wall, they're one room (since 2026-11-02): sealed by any one's pull, opened as the **last** of them dies (Haukke Manor's pair). `arena` (both, optional): the layout's range (an EventRange's or MapRange's layout ID: a cylinder, sphere or unturned box) that is the room's floor; from the pull until the boss is gone, party bots and party NPCs don't go off it to dodge (`dodge::arena`; since 2026-11-04, Brayflox's Longstop's last boss's terrace). A layout ID the zone hasn't got is logged and keeps nobody in. |
| `leave_boss_room(boss)` | A boss that leaves its room without dying (despawned, not killed): it no longer holds the room, which opens (wall and line hidden, log 2014) if none of the room's other bosses is left. Brayflox's Longstop's dragon (429), which holds the third room with its boss (`boss_room` for both with one wall) and flies off (2026-11-03). |
| `map_effect(index, timeline, state)` | DirectorMapEffect: a map effect to `timeline` and `state` (1 unless given; Brayflox's Longstop's puddles go to 4 with timeline 8 as they burst). |
| `map_effect_at(layout_id, timeline, state, otherwise)` | The same for the map effect on a layout object (a SharedGroup of the duty's LGB): its index is where the ID stands in the InstanceContent's ContentDirectorManagedSG (`GameData::get_map_effects`, the list the director's DirectorSetupMapEffects follows), or `otherwise` if it isn't there (Brayflox's Longstop's puddles.) A map effect, either way, that takes down one of the duty's barriers (`resources/data/map_effect_barriers.json`: by territory, each index and the timeline and state that take it down) takes its SharedGroup out of the instance's collision (`take_down_barrier`); `kawari-navimesh` builds those SharedGroups as gimmicks (out of the navmesh, by their layout ID) and the server seals them as the duty begins, so nobody walks through before then (`map_effect_barriers.rs`, collision version 7). Castrum Meridianum's 0, 1, 5 and 6 (timeline 2, state 1): 1 is the way into the first boss's room, which stayed in the collision and navmesh after it opened, so Player NPCs stopped at it and enemies walked on through it (Bob's marks of 2026-11-20 and 21). |
| `spawn_eobj(eobj, position, args2, state, flags)` | (`flags`, since 2026-11-18: retail's flags byte for the object, bit 0 not targetable and bit 2 unknown; Cape Westwind's burning ground has 5.) |
| `spawn_eobj(eobj, position, args2, state)` | `state` (since 2026-11-14) is SpawnObject's event state when it isn't the layout's: a quest battle's own objects came with 1 and their layout ID as `args2` (65's two, 60's rosary). Spawns an event object of the zone's layout (at `position`, a table with x, y, z, if given), or, when the layout has none, one made from its EObj row alone (layout ID 0, the director's handler, radius 1: Haukke Manor's pair's key, as retail spawned it). `args2` is SpawnObject's, as retail sent it (EObj-specific: 1282 and 66818 for Haukke Manor's two dropped keys). |
| `warp_to_pop_range(actor_id, pop_range)` | Sends that player to a pop range of the duty, as a shortcut does (PrepareZoning to the same territory, then ActorSetPos): a gimmick of the script's own that warps. |
| `set_attack_range(npc, yalms)` | How close the NPC gets to its target before attacking: melee (3) or a caster's distance. |
| `keep_near(npc, anchors, yalms)` | Keeps the NPC within `yalms` of every anchor (one, or a list: NPC layout IDs, `"player"` or `nil` for the player): it heads back to the middle of them when it's further from any, whatever it's fighting (Papalymo near Yda and you). `yalms` `nil` stops it. |
| `stand_behind(npc, tank, yalms)` | Has the NPC stand `yalms` behind the enemy `tank` (a layout ID) is fighting, out of its frontal cones and cleaves, as long as that keeps it near its anchors and its own target in reach. `yalms` `nil` stops it. |
| `say(npc, key)` | NPC says a line from the quest's text sheet by key, in `/say` under its BNpcName. |
| `say_battle_talk(npc, number, name_id)` | Says the quest's n-th `*BATTLETALK*` line (key order) under BNpcName `name_id` (0 shows `???`), even if the speaker isn't present. The log names the key it used. |
| `play_action_timeline(npc, timeline_id)` | Plays an animation (ActionTimeline row) on the NPC (ActorControl 407), as Sastasha's second captain does (980) as he calls his men. |
| `play_together({ { npc, timeline_id }, ... })` | (2026-12-31) Up to ten NPCs play an animation each in the same moment, in one packet from the first of them (ActionTimelineSync): the Keeper of the Lake's Astraeas letting their tanks go. |
| `yell(npc, npc_yell_id)` | A speech bubble over the NPC: NpcYell row (e.g. 117/118 Yda's and Papalymo's in Chasing Shadows, 122/123 the golem's rumbles). The packet (NpcYell) is the actor, 4 bytes, the speaker's BNpcName (for a battle NPC; upstream's comment says ENpcResident), the NpcYell row, then four u32 parameters, 0 in every quest battle bubble on retail. |
| `party_npc_yell(role, npc_yell_id, delay)` | The party NPC (Duty Support member) playing `role` (`"tank"`, `"healer"`, `"melee"`, `"ranged"`) yells an NpcYell line `delay` seconds from now (0 if left out), under its BNpcName; nobody of that role, nothing. For a duty's story lines: see [Party NPCs](party-npcs.md#talking). |
| `play_cutscene(id, params)` | (upstream; `params` the fork's) Plays a duty's cutscene: the director's scene 3 with the cutscene's ID, then `params` (default 1, 38, 1, 0, retail's for Denn's arrival in Sastasha). Retail's differ per cutscene: Denn's death was 176 with 1, 18, 0, 0, and with the default ones the client played his arrival's dialogue again after it (Bob's bundle and Chronofoil capture of 2026-10-23). Take them from a capture. |
| `appear_bnpc(npc, timeline, delay)` | (`npc` a layout ID, or since 2026-11-17 an actor ID from `spawn_bnpc`: the Porta Decumana's four of one layout.) Brings a BNpc spawned hidden (display flags with INVISIBLE, kept from retail's spawn in the drop-in) into view `delay` seconds later (default 0.75, `DEFAULT_APPEAR_DELAY`): ActorControl `Appear` (36: a one-second fade-in, and ActionTimeline `timeline` played on it, 0 for none) and `SetTargetable` (54, 1) to everyone around, and INVISIBLE dropped from its spawn for whoever sees it later (`director::update_appearances`). As retail brought in the Copperbell Mines' ambushing gigas (158, 0.58-0.94 s after the spawn, all six ambushes). |
| `eobj_control(eobj, category, params)` | Sends an EObj (by EObj ID or layout ID) an ActorControl by category with up to four parameters, for the ones Kawari has no name for: the Copperbell Mines' blasts (413 with 8, 2) and last hall (409 with 64 and the director). Since 2026-12-27 a 409's state is kept for whoever the object is spawned for later (SpawnObject's `args1`, as retail's: The Crimson Duelist's barrier, open, when the player came back in range of it.) `hide_eobj`, `show_eobj` and `delete_eobj` take a layout ID too, for EObjs sharing an ID (the EObj ID is tried first). |
| `bnpc_control(npc, category, params)` | The same for an NPC (actor ID or layout ID): the Thousand Maws of Toto-Rak's last boss's ActorControl 31 and 30 as its tail comes off and 20, 30, 31 as the tail dies (what they do isn't known). |
| `set_targetable(npc, targetable)` | ActorControl `SetTargetable` (54) from the NPC (actor ID or layout ID) to everyone around: the Thousand Maws of Toto-Rak's room bosses, spawned untargetable (retail's display flags 0x8, kept in the drop-in), become targetable as their web burns. Since 2026-11-06 the party's bots leave an NPC made untargetable alone until it's targetable again (or brought into view, `appear_bnpc`): retail's Duty Support members let Titan go through his leaps and while his Heart stood (`Instance::untargetable_npcs`). A third argument `true` (since 2026-11-28) sends nothing: the server's side alone, for one the client already shows untargetable from its spawn (the Porta Decumana's three in the middle, display flags 393224, which no action of retail's ever named; Bob's bots had killed them). Area actions leave such an NPC be too (`action::beyond_area_actions`). |
| `attach_bnpc(npc, to, distance)` | Keeps an NPC (actor ID or layout ID) `distance` yalms in front of another, facing as it faces, wherever that one goes: an ActorMove whenever it has moved or turned (`director::keep_attached`), until either is gone or dead. The Navel's Heart of the Mountain, 2.3 yalms before Titan (retail moved it with him: Bob's Chronofoil captures of 2026-11-06). |
| `spawn_bnpc_part(layout_id, to, distance)` | Spawns a drop-in NPC as a part of another (`to`: actor ID or layout ID): BattleNpcSubKind Part with `to`'s actor ID in the spawn's `pet_id`, `distance` yalms in front of it facing its way, kept there as `attach_bnpc` keeps one; returns its actor ID. The client draws and targets a part where the other's model has it, not where the part stands: the Navel's Heart of the Mountain in Titan's chest, as retail spawned it (Bob's Chronofoil captures 650dbfd8, 0fd8bce0, 48aaf6fe). Spawned as an ordinary enemy and attached, its target ring stood on the ground before him (Bob's bundle 20261109-201914). Bots and actions treat a part as an enemy. |
| `effects:toss(gimmick_jump, value)` (action scripts) | Whoever the action lands on is thrown into the air: the GimmickJump row and retail's value for the effect ([Combat](combat.md): tossed into the air). The Stone Vigil's whirlwinds, `effects:toss(64, 173)`. |
| `lose_effect(actor_id, status)` | The status ends now on that actor (player or NPC): its expiry dropped, ActorControl LoseEffect from 0xE0000000 and the status list to everyone around (`effect::lose_effect_instance`). The Navel's Granite Gaol (292) as the gaol breaks. `gain_effect` (actor, status, param, seconds; 0 never ends) is shown to everyone since 2026-11-06 (ActorControl GainEffect and the status list: Ifrit's 775 wasn't). Both take an NPC's layout ID too, and `gain_effect` a fifth argument (since 2026-11-16): damage every 3 s while the actor has the status, from no one (`periodic::add_status_tick`; ActorControl 1541 `[0, amount ±5 %, 0xE0000000, 0xFFFFFFFF]`, a barrier taking it first), as Heart of the Forest's one who prays loses health under status 324. Test `a_director_s_status_ticks_from_no_one`. A negative amount heals (2026-12-30: the Howling Eye (Hard)'s green tether, 2510 every 3 s; test `a_directors_status_can_heal`). |
| `dismount_bnpc(npc)` | The NPC (actor ID or layout ID) gets off its mount where it is: ActorControl 930 (PlayDismountAnimation) with where it stands and faces packed as for a player's (x, y, then rotation and z), to everyone around, and its spawn on foot from then on. One that rides in has the drop-in's `mount` (CommonSpawn's current_mount): In the Eyes of Gods and Men's Haurchefant (mount 10), off as he speaks (since 2026-11-10). |
| `floor(x, z, radius, lost_below, { x, y, z })` | (2026-12-30) The arena's a round floor over nothing ([Combat](combat.md#off-the-edge-serverbrinkrs)); again with another radius as its rings go; with nothing, no more. |
| `kill_bnpc(npc)` | The NPC (actor ID or layout ID) dies where it stands, its health at 0 (`actor::kill_actor`, so `onActorDeath` follows): the Thousand Maws of Toto-Rak's eggs, gone 2.1 s after their burst. A death a task causes has its own tasks run the next tick (the director's task list used to be cleared after each tick, losing them.) |
| `objective(done, next)` | The duty's objectives (InstanceContent's ObjectiveStart to ObjectiveEnd, as the Duty Information shows them): ContentDirector event 0x80000016 `[done, 1]`, then 0x80000015 `[next, 0]` if `next` is given (`ContentDirectorEvent::ObjectiveDone`, `SetObjective`; upstream's `UnknownDirector16`, `15` with one parameter). Retail's in the Thousand Maws of Toto-Rak, which counts its progress with them instead of DirectorVars. |
| `set_weather(id, fade, forced)` | A forced weather is the zone's own again as the battle is won or lost (`director::restore_weather`, since 2026-11-14: retail's WeatherId, unforced, 20 s). The instance's weather (WeatherId to everyone, fading in over `fade` seconds; `forced` is the second byte, Kawari's `disables_override`): the Thousand Maws of Toto-Rak's last room, 19 (forced, 20 s) from its cutscene until the boss's death, then 2 (4 s). |

## The battle framework (`content/lib/Battle.lua`)

On retail a battle's director runs the fight by an outline the developers wrote for it: who is on which side, what each
ally is there to do, and how that changes as the fight does. In Chasing Shadows Yda (a pugilist, close-range damage) is
there for the boss and then finishes whatever's left, toughest first; Papalymo (a thaumaturge, ranged damage) stands in
as support, since neither knows your class: he takes the adds from range, stays near everyone and heals you when you're
low. When new adds arrive the outline already says who deals with them.

`content/lib/Battle.lua` is that outline as code, shared by every battle. The server loads it before the battle's own
script; the script describes its fight and calls `BATTLE:update` / `BATTLE:died` from its callbacks:

```lua
BATTLE = Battle.new()
BATTLE:ally(BNPC_IDA, { focus = { "boss", "adds" }, order = "highest_hp" })
BATTLE:ally(BNPC_PAPALYMO, { focus = { "adds", "boss" }, order = "oldest", range = 10,
    keep_near = { within = 15 }, heals = { { action = 120, targets = { Battle.PLAYER }, below = 50, every = 4 } } })
BATTLE:enemy(BNPC_BOSS, { group = "boss", attacks = BNPC_IDA })
BATTLE:onHealth(BNPC_BOSS, 75, function(director) BATTLE:spawn(director, WAVE_1) end)
```

| Part | |
|---|---|
| `ally(layout, role)` | `focus`: the enemy groups it goes for, in order (`"any"` is everyone; `"mine"`, since 2026-11-12, the enemies after it, by `info`'s `target` or, for one just come, its `attacks`: Notorious Biggs' escort and conjurer met whoever came for them); `order` within a group: `oldest`, `newest`, `highest_hp`, `lowest_hp`, `nearest`; `range` (yalms, `set_attack_range`); `keep_near` (`{ anchor, within }`, `keep_near`); `heals` (another healer doesn't pick a target one has just started healing for `HEAL_PENDING_UPDATES`, 1.5 s: three healers on one timer all Cured the same ally at once, QB 38); `protect = false` for a tank that doesn't pull enemies off others (`Battle:provoke(director, tank, enemy, action)` has it take one at a set moment, above everyone's enmity, `action` used on it for the show); the rules are tried in order, and after any heal the NPC heals again only after its `heal_gap` (`HEAL_GAP_SECONDS`, 2.5 s, a cast's global cooldown; since 2026-11-10: each rule kept its own clock, so QB 60's enemy conjurer Cured and Cure II'd 1.5 s apart). |
| `enemy(layout, role)` | `group` (a name or a list, e.g. `{ "lostwings", "adds" }`); `attacks`: whom it goes for first (an ally, or the player when `nil`) with `enmity` (300); `passive = true`: no one at first, it waits to be hit (To Guard a Guardian's masked mage); it can have `heals` too (the sincallers heal Quzal). |
| heals | `{ action, targets (layout IDs, Battle.PLAYER, or "allies" for its whole side), below (%), every (s), say (a function) }`: heals whichever target is lowest under `below`. |
| `spawn(director, layouts, at)` / `remove(director, layouts)` | Brings NPCs in as their roles say (placement, first target) / takes them out without dying. Enemies that come once the fight is on stand `ARRIVAL_STAND_SECONDS` (4.9) where they appear first (`root_bnpc`: they act if someone comes into reach; a role's `stands_for` overrides it, 0 off), as retail's waves stood 4.8-5.0 s (Notorious Biggs' two in four runs, QB 61's adds, To Guard a Guardian's gargoyle; since 2026-11-12). Allies look at their targets again the next update, once the newcomers' health is known. `at` (`{ x, y, z }`, since 2026-11-07) spawns them there instead of their layout's spot: what quest battle 61's boss turns into, where he stood. A heal rule keeps its own wait, so two NPCs need a table each (QB 60's `enemyHeals()`). |
| `walk(director, layout, from, legs, release)` | A set route, held (no fighting, Battle leaving it alone) until its end: legs `{ wait = s }` or `{ to = { x, y, z }, speed = yalms/s over the ground }` (`sweep_bnpc` each, queued with `director:delay`), then let go unless `release` is false; returns the seconds it takes. For an entrance retail plays the same way every time where no navmesh path leads (quest battle 61's adds dropping off their ledge). A walker that dies on the way isn't carried on (`sweep.rs`). |
| `enemy(…, { unaware = true })` / `engage(director, layouts, target, enmity)` | An enemy that doesn't notice anyone on its own (`set_notice(npc, false)` when it spawns) / sends enemies after someone (`nil`, the player) and lets unaware ones notice people again. |
| `holdBack(layouts)` / `release(director, layouts)` | Keeps allies out of the fight, spawned or not, until released (the tank then goes at once, the others `FOLLOW_DELAY` later): Victory in Peril's allies appear during a cutscene and wait for it to end. |
| `change(director, name, changes)` | A new context: `changes = { [layout] = { focus = … } }` from now on (the boss gone, someone joining). |
| `steps(list)` | Timed steps, one after another: `{ updates after the one before, kind, … }` with kinds `sequence`, `talk`, `say`, `yell`, `spawn`, `remove`, `action`, `change`, `call`. A step runs the update after its count is up. |
| `atDefeated(fn)`, `atNextLook(fn)` | (2026-12-27; from `onActorDeath`, after `died`) Once, as the Defeated of the one that just fell goes out (2.0 s): for counting towards the next wave; and the next time retail looks at whether everyone is down: for the win ([below](#when-enemies-count-as-down).) |
| `onHealth(layout, percent, fn)`, `onCleared(group or list, fn)` | Phases: once an NPC's health reaches a mark (or it falls before it), once a group (or a list) that arrived has all fallen. |

**Roles.** Every class belongs to one of three roles (the ClassJob sheet's `Role`: 1 tank, 2 melee and 3 ranged DPS,
4 healer), and the role says most of what an NPC is there to do; enemies follow it too, even unique ones with no class.
`role = "tank"`, `"dps"` or `"support"` starts an NPC from `Battle.ROLES`, and anything else in its table overrides it.
`role` is the part it plays in this fight; `class_role` the one its class has, when they differ:

| Role | Default |
|---|---|
| Tank | Leads the charge: the others hold back `FOLLOW_DELAY` (2 s) when a tank is there. Keeps the enemies off everyone else (`protect`): every `provoke_every` (10) seconds it pulls onto itself an enemy that's hitting someone else, one on a support before one on a DPS before one on the player (`PROTECT_ORDER`), with more enmity each time (`TANK_ENMITY`). Up close, the toughest enemy first. |
| DPS | The most versatile role: a DPS can carry heals and buffs and still be a DPS. The enemies with the most health (`highest_hp`). Two or more DPS **split** them: the first takes the toughest, the second the next, across their focus groups (the boss, then the adds by health), so between them they cover the high-HP enemies and clean up the adds. Can heal itself (a heal on `"self"`). Up close unless given a `range`. |
| Support | The backline: from 15 yalms, within 20 of the tank and the player, and **not straight behind the tank**: with the least health it has to keep out of cones and area attacks, so it stands behind the enemy the tank is fighting (`stand_behind`, 6 yalms beyond it), unless that takes it too far from the others or out of reach of its own target. `buffs` (`{ action, every }`) go on the DPS first, then the tank, in turn. Heals on `"party"` look after the tank first (below `tank_below`, 70 %: it takes the hits) and then whoever else is lowest below `below` (50 %). For enemies, `"party"` puts their boss first. |

The tank's pull uses who each enemy is targeting (`info[layout].target`). In Chasing Shadows both are DPS by class: Yda
(a pugilist) plays the **tank**, taking the toughest enemy (the boss) on up close, without a tank's pull
(`protect = false`); Papalymo (a thaumaturge) plays a ranged **DPS** with some support (his Cure on you), taking the adds
and staying within 15 yalms of both Yda and you. That's why the pair is put together as it is.

An ally with `still = true` only stands: held (`director:hold_bnpc`) as it comes out and never sent after anyone,
while enemies can be sent after it (`attacks`) and its health still reaches the script. Every Little Thing She Does
Is Magitek's reaper (2026-11-14).

Allies are re-pointed whenever an enemy arrives or falls, roles change, and every 2 s (for highest-HP and nearest);
only an ally whose target changed gets new enmity, each time more than the last (`ALLY_ENMITY`), so it switches and
stays. Chasing Shadows and To Guard a Guardian run on it; simulated against their previous scripts (lupa), every
director call and every ally's sequence of targets came out the same. `questkit battle` drafts the outline from a
retail recording (see [questkit](questkit.md#battle)).

**The battle talk window** is DirectorPopupMessage (162), found in the 2026-10-16 recording of Leia's Legacy and To Guard a
Guardian. Layout (40 bytes): speaker actor (ObjectTypeId, 8 bytes), director handler, BNpcName, text ID, duration ms
(4000), icon, then one byte each for the speaker's object kind (2, a BattleNpc), style (0) and parameter count (0), a
pad byte and two u32 parameters. Upstream's struct had the kind as `ObjectKind`, which writes a second byte for a
BattleNpc and makes the packet 41 bytes; it's a plain `u8` now. OverlayPlugin reads the same packet (its BattleTalk2:
opcode 162, 40 bytes, the same fields; see [Outside sources](sources.md#overlayplugin)). The text IDs are the content's own (101–106 in Leia's
Legacy, 161–181 in To Guard a Guardian, 126–131 in Chasing Shadows, 152–154 in Spirithold Broken), so they're copied
from a recording or capture. A speaker who isn't in the battle (Spirithold Broken's masked mage) is sent with no actor
and no portrait, only the BNpcName. Victory in Peril's watcher, who isn't a BNpc at all, came with kind 3, an
EventNpc's actor ID (0x4000818f) and an ENpcResident name (1002702), the only talk of that battle not of kind 2; sent
as a BattleNpc with that name, the client crashed (Bob's bundle of 2026-10-22). Kawari sends it with kind 3 and no
actor.

**The portrait** is the packet's `icon`. In the 2026.11.25 client: the director's virtual function at `0x158`
(`0x140b63cd0`) takes the line, and asks the one at `0x8a0` whether to use the icon: only a quest battle's director says
yes there (`0x140e130e0`; the other 177 event handlers that share the first function say no, and get the window with no
picture). UIModule's functions 198 (no picture) and 199 (with one) queue it, and as the window is filled
(`0x140ffc19b`) bit 29 is set on an icon that isn't 0 if the UI setting `BattleTalkShowFace` (option 0x3a7, on by default)
is on. The window (`_BattleTalk`, `0x141557f3e`) loads the icon into node 9 and plays node 8's animation with bit 29, and
shows node 5 with any icon. Most of retail's lines have no icon (341 of 428 in the captures at hand on 2026-12-25).
The setting is each character's own ("Display character portraits with battle dialogue widget.", NPCs' included): with
it off the strip behind the name shows and the picture doesn't. That was all that kept them from Bob's screen
(2026-12-25: on for one of his characters, off for the one he played; they came once it was on). To check a client:
Kawari Probe's `/kprobe portrait`, and `/kprobe portrait on` to set it.

The retail flow around a quest battle, from the same recording: EventStart (type 0x0f) and the opening scene 1;
when it ends, EventStart 0x0d with scene 60000 and the fight starts (Kawari's `onCommence`); on winning scene 60001,
then the finish scene, UpdateQuest, and DirectorVars with sequence `0xFE` and the byte after it `0x80`, then the
player is sent out.

**The end of a win.** As the closing scene ends retail sends the battle's last DirectorVars: sequence 0xFE with the last
data byte's 0x80 set (every one of 32 won runs of 27 battles in Bob's Chronofoil captures); a lost battle's 0xFE has
it clear (the scripts' `SEQUENCE_FAILED`). Kawari left a won battle on the script's last sequence until 2026-11-11; now
the finish scene's return sends it (`ToServer::QuestBattleWon`, `director::won`) before the player leaves. Test
`a_won_quest_battle_ends_as_retail_s`.

**Nothing fights through the opening.** In Notorious Biggs (Bob's Chronofoil capture 689b15da) the opening ran
0.9-7.2 s after ZoneInit, scene 60000 began at 7.3 s with the HaterList, and the first blow came at 9.3 s; the
player's conditions were only BoundByDuty until then, never InCombat. Kawari's NPCs, spawned at setup with whom they
hate, fought from the moment the player loaded, the player InCombat before the opening even began (Bob's bundle
20261111-194208). A quest battle waits for its opening as a duty does (`waits_for_its_opening`,
`Instance::awaiting_commence`, set by `prepare_quest_battle_instance` in `server/mod.rs` when its instance is made): its NPCs neither move, notice nor act, show no target or battle stance and are on no
hater list (`npc_behavior::out_of_the_fight`), and the director's updates wait, until the opening's return
(`ToServer::ReadyToCommence`) begins it with `onCommence`. The 2026-11-11 fix set the wait only where duties' instances
are made (`create_instance_for_content` then, `Instance::setup_instance_for_content` now), so quest battles still fought through it and Biggs hit Bob three times in his
opening (bundle 20261112-185310: at 12.7, 27.7 and 42.7 s, scene 60000 at 43.7 s); since 2026-11-12 the quest battle's
own path sets it. Test `a_quest_battle_waits_for_its_opening`, which makes the instance as a quest battle's is made.

**The start, scene 60000.** Every one of the 60 quest battle runs in Bob's Chronofoil captures (19 battles, 2026-10-14
to 11-09) has it as the opening ends: the opening's EventFinish, then EventStart 0x0d (GameProgress) on the battle
from the player with no argument, and scene 60000 with flags 0x40000; the client answers 1.03 s later (0.3 s in quest
battle 59) and the event is finished then. The fight is on from the scene's start, not its end: DirectorVars and the
HaterList at once, and the first blow 0.05 s in (battles 12, 36, 38, 48, whose sides fight each other from the start)
to about 2 s (Notorious Biggs: 2.0, 1.9 and 2.1 s). Kawari began the fight at the opening's return with no scene until
2026-11-11; it now plays it there too (`events/content.rs`, `QUEST_BATTLE_SCENE_START`, its return a GameProgress
one like 60001's), the fight beginning with it as before. Test `a_quest_battle_starts_as_retail_s_did`.

The opening scene's flags differ from one quest battle to the next, always the same for one battle (Bob's Chronofoil
captures, 14 openings of 9 battles): 0xF841AEFB for 11, 12, 15, 35 and 36 (Kawari's default,
`QUEST_BATTLE_OPENING_FLAGS` in `main.rs`), 0xF8412FF7 for 14, 0xF8412EFB for 24, 0xF841AF0B for 29, 0xF841AFFF for 16 (two openings, 2026-10-26), and 54's is
no cutscene at all (0x2001, over in 0.1 s); a script with
other flags sets `OPENING_SCENE_FLAGS`. They hide the UI (0x800) and the other characters; Kawari used to send the
duties' opening flags (0x0C53A401, right for InstanceContent), and the UI stayed up with no skip button. Retail's
EventStart also has its flags byte set to 1 for the content directors' entering (0x0f) and progress (0x0d) events and
a quest's entering event, 0 for every other event (228 events across the captures); Kawari sends the same
(`event_start_flags`). Which of the two the skip button needs isn't known.

`!directorscene <scene> [flags]` plays any scene of the current director, which is how the victory fanfare scene
(60001, from the client's generic director script) was found.

### When enemies count as down

(2026-12-27, from every battle in Bob's and Connor's captures.) A step that waits for enemies to have fallen doesn't come as
the last one's health reaches 0. Two rules:

* **So many defeated bring the next wave**: each counts as its Defeated goes out, 2.0 s after its fall, and the step comes with
  the last one's (within 0.1 s). Those at 0 whose Defeated is still to come don't count: Axe in the Stone's waves came with the
  2nd, 5th and 10th in both runs, though a 3rd and a 6th were at 0 by then; Lord of the Inferno's second with the 4th, though
  five were (Dags' run); The Crimson Duelist's with the 2nd, 5th and 9th; Master Musosai's archers' end with their 4th, though a
  body had gone 1.2 s before with all four at 0.
* **Everyone down wins**: retail looks at whether anyone is above 0 **as an enemy's Defeated goes out and as a body is taken
  away (9.6 s after its fall)**. Mostly that's the last one's own Defeated (51 of the runs won, 2.04 to 2.09 s after its fall);
  in nine runs another's look came first, the win 0.18 to 1.95 s after the last fall, each 9.6 s after an earlier one (14, 21,
  25 twice, 35, 50, 51, 64, 75), and in 53, 65 and 81 within 0.2 s of that. Two runs fit neither: 61's of capture 21f967d2
  (the win at the last's Defeated, though another's went out 0.1 s before) and 48's (0.4 s after its vanguard fell.)

Some steps are a third kind, at once as the health reaches 0 (Lord of the Inferno's third wave, The Crimson Duelist's in the
valley, a boss's fall): what a battle uses is read from its runs.

Kawari: `Battle:atDefeated` and `Battle:atNextLook`, on the director's 0.1 s timer (the library sets up `onTimer` when a script
first asks; one with its own calls `Battle:look`.) The first is used by 19, 20, 21, 25, 45, 157 and 161, the second by 20, 21,
25, 35, 50, 51, 53, 62, 63, 64, 65, 75, 81 and (its third wave) 161, which each had a wait of their own (0 to 2.5 s) before. Against retail's runs of
them the wins are within 0.25 s, but for 35's first run and 157's (3.3 and 0.9 s sooner), whose steps before that come sooner.

## The battles

### Quest battle 19 — Ul'dah's Most Wanted (`content/questbattle/19.lua`)

* Quest 261 (ClsGla100_00261, the Gladiators' level 10 quest) enters it (scene 5, YesNoQuestBattle; territory 253,
  duty 314). Territory 253's TerritoryType has Central Thanalan's level (w1f2), so its NPCs are layer
  `QB_ClsGla100_002` of `wil_w1_planmap.json`, with the QuestBattle sheet's layout IDs and retail's levels, HP,
  positions, gear, display flags (0x40003) and character data flags (2 for the ally, 3 for the enemies) from Bob's
  Chronofoil capture a763f0a0 (2026-11-05, `--battle 0.5`, one run, won; a level 14 gladiator): the gladiator on your
  side (3977801, base 625, BNpcName 924, level 10, 211 HP), three thugs (3977803-3977805, base 626), then two more and a
  tougher one (3977807-3977809, 626 and 627), then their leader (3983981, base 628, 672 HP). The start spot (27.35, 13.0,
  51.79, facing -2.571) and the opening's flags (0x2001: no cutscene) are the run's.
* The flow (seconds from the fight starting; the director acted on a death **2 s after the health reached 0**, its
  death animation, all four times, as Lord of the Inferno's: `DEATH_NOTICED_AFTER`): sequence 2, the thugs on the
  gladiator; battle talk 107 (the gladiator, no portrait) at 5.9 s. **The second of the three down** (18.4 s): sequence 3,
  the next three 0.6 s later, on the gladiator, 108 10.1 s after. **All six down** (47.3 s): sequence 4 and 103 at once;
  5.0 s later sequence 5 and their leader, on the gladiator, who holds back (no target, `holdBack`) until **sequence 6**,
  5.1 s after 5; 104 2.0 s after that. **The leader down** (77.6 s): "Duty Complete", sequence 7, the battle's scene 7
  (0x2001) 3.6 s later; the quest moves to 5. `questkit battle-sim 19` matches all 15 events within 0.5 s (the win 1.1 s
  early: 2.1 s after the death that time).
* The gladiator fights up close (Fast Blade, Rampart and Fight or Flight on himself) and Cures himself at 25-35 %
  (retail's at 52 and 74 of 211), never you. He's on your side by his battalion (0), not his character flags (2, an
  enemy's bit on Kawari's reading): until 2026-11-05 your area actions hit him, he hated you for it and, the thugs
  down, turned on you (Bob's bundle 20261105-163414, [Combat](combat.md): sides). The thugs only auto-attack, the tougher one with a True Thrust; the leader
  uses Heartstopper (866) 8 s after he comes, then every 8.9 s. Timelines `QB19*` (bases 625-628).
* The client's battle script (`ClsGla100Btl_00261`, Bob's extracted scripts of 2026-11-05) has scenes 1 and 7 (both
  just END_EVENT_SCENE_RESULT), OnSequence001 (the objective) and OnSequence002 (its message); nothing reacts to
  sequences 3-7. The director plays only 1 and 7.
* The quest's two thugs (layer `QB_ClsGla100_001`, base 1245, level 10, 192 HP; timeline `ClsGla100Thug_1245`) were
  spawned on retail for the player by the gutless gladiator's event (their SpawnNpc names him), which is why
  `questkit chronofoil --dropin` left them out ("owned by someone").

### Quest battle 20 — That Old Familiar Feeling (`content/questbattle/20.lua`)

* Quest 262 (ClsGla150_00262, the Gladiators' level 15 quest) enters it (scene 40, Aldis' YesNoQuestBattle; territory
  254, duty 315). Territory 254 is a copy of Ul'dah - Steps of Nald: the run's positions stand on Steps of Nald's ground
  (the median height difference from the same capture's visits to 130 is 0.03 yalms; from Eastern and Central
  Thanalan's drop-in spawns nearby, 1.7 and 8.6), so its NPCs are layer `QB_ClsGla150_002` of `wil_w1t1_planmap.json`, with retail's layout IDs, levels, HP,
  positions, gear, display flags (0x40003) and character data flags (3) from Bob's Chronofoil capture 941895d2
  (2026-11-06, `--battle 0.7`, one run, won; a gladiator synced to 19): the ally (3993254, base 629, BNpcName 690,
  level 50, 5178 HP, the talk's speaker); five archers out from the start (3993614-3993618, base 669, level 17, 1845
  HP), on him; then four more on him (base 630, level 20, 1280 HP) and two on you (base 631, 223 HP); then three more
  of 630 on him and four on you (two of 632, two lancers of 670.) The start spot (28.64, 7.21, -100.73, facing 2.876)
  and the opening's flags (0xF841AEFB, Kawari's default) are the run's.
* The flow (seconds from the fight starting): sequence 2, talk 122 (the ally, no portrait) at 5.1 s. **The second of
  the first five down** (32.7 s; heard 2.0 s later, its death animation): sequence 3 and 123 at once. **30.1 s after
  sequence 3**, whatever the first five were doing (two were still up at 1 % and 12 %): sequence 4, the second wave
  0.45 s later; 10.1 s after that sequence 10 (sic) and 124, and 125 15.1 s later. **The fifth of the second wave
  down** (106.8 s): sequence 5 at once, not 2 s later (as Big Trouble in Little Ala Mhigo's second wave), the third wave
  0.44 s later, 126 5.1 s after 5. **Every enemy down** (162.0 s, heard 2.0 s later): "Duty Complete", sequence 6, the
  battle's scene 6 (a cutscene, 0xF8402EFB) 3.6 s later; the quest moves to 255. `questkit battle-sim 20` matches all
  25 events within 0.6 s.
* The ally fights up close, on whichever enemy last hit him (21 of his 23 target changes); auto-attacks of 229,
  Fast Blade, Savage Blade and Rage of Halone about every 32 s, Flash (14) every 9.9 s and Sentinel on himself. The
  archers on him only plink (12-42), so he holds the whole fight; the ones on you hit for 1-10. Timelines `QB20*`
  (bases 629-632, 669, 670) and `ClsGla150Trafficker_1244` for the quest's two.
* The client's battle script (`ClsGla150Btl_00262`, Bob's extracted scripts of 2026-11-06) has scenes 1 (CUT_SCENE_01)
  and 6 (the closing cutscene), OnSequence001 (the objective) and OnSequence002 (its message). The director plays
  only 1 and 6.
* Flash (14) had no script: `actions/000/Flash_00014.lua` gives status 15 at 236 to every enemy within 5 yalms (the
  Action sheet's area), as retail's did each time (how long isn't recorded: 12 s).

### Quest battle 21 — The Face of Thal (`content/questbattle/21.lua`)

* Quest 263 (ClsGla200_00263, the Gladiators' level 20 quest) enters it (scene 18, Mylla's YesNoQuestBattle in
  Western Thanalan; territory 255, duty 316). Territory 255 is a copy of Western Thanalan (the run's positions within
  0.02 yalms of the capture's visits to 140), so its NPCs are layer `QB_ClsGla200_001` of `wil_w1f1_planmap.json`, with
  retail's layout IDs, levels, HP, positions, gear and flags from the same capture (`--battle 0.14`, one run, won; a
  gladiator synced to 24). On your side: the one who speaks (4000991, base 638, BNpcName 689, level 50, 1941 HP) and
  four gladiators (4001010-4001013, bases 868-871, level 20-26). Against you: four lancers (633), three archers (634)
  and two gladiators (635); then three lancers, three archers and two conjurers (636); then three lancers, three
  thaumaturges (637) and their leader (4001144, base 872, level 25, 2554 HP.) Start spot (-239.7, 32.44, 395.6, facing
  2.354); the opening is no cutscene (0x2001, over in 0.2 s).
* The flow: sequence 2, talk 165 at 5.1 s. **The seventh of the first nine down** (42.5 s, heard 2.0 s later):
  sequence 3, the second wave 0.45 s later. **10.05 s after 3**: sequence 4, 166 and 167 5.1 and 10.1 s after it.
  **The sixth of the second wave down** (84.6 s): sequence 5 at once, the third wave 0.17 s later, 168 10.1 s after 5.
  **Their leader at half health** (124.7 s): sequence 6 and 169. **Their leader down**, the rest already (136.0 s): the
  win 0.3 s later, before his death animation (unlike 20's): "Duty Complete", sequence 7, the battle's scene 7 (a
  cutscene, 0xF8402EFB) 3.7 s later; the quest moves to 255. `questkit battle-sim 21` matches all 27 events within
  0.6 s.
* Who goes for whom, from the run: every lancer and their leader on the one who speaks, the gladiators on two of the
  four (then him), the archers on the four, him and you (Quick Nock's cone takes several), a conjurer and a
  thaumaturge each on you, the rest on the four; the director starts each on retail's first target. The one who speaks
  takes the lancers then their leader, the first two of the four the archers, the other two the gladiators. Heals
  (Cure, 120): the one who speaks on the four below 70 % (615 each; 3-66 % after the heal, every 6.3 s or so, never
  himself or you), the second of the four on him, the others and himself below 65 % (132), the conjurers on their own
  side below 60 % (125). Timelines `QB21*` (bases 633-638, 868-872).
* The client's battle script (`ClsGla200Btl_00263`) has OnSequence001 and 002 and scenes 1 and 7 only.
* The enemy gladiators' Shield Bash is the NPC one, 718 (`actions/007/ShieldBash_00718.lua`: a hit and stun, status 2
  at 0), and the conjurers' Fluid Aura 134 (`actions/001/FluidAura_00134.lua`: status 13 at 0, no damage), as retail's
  effects were; neither had a script. How long the stun and bind last isn't recorded (6 s).

### Quest battle 22 — On Holy Ground (`content/questbattle/22.lua`)

* The one watching stands there since 2026-11-14 (event NPC 4065824, ENpcBase 1004411, at (-517.86, -21.59, 122.10),
  retail's spawn at the start of the run; in layer `QB_ClsGla250_002`, brought out in `onSetup`): found by
  `battle-sim`'s line-up check, its lines came from no one. Not played.

* Quest 264 (ClsGla250_00264, the Gladiators' level 25 quest) enters it (scene 6, Aldis' YesNoQuestBattle in Eastern
  Thanalan; territory 256, duty 317). Territory 256 is a copy of Eastern Thanalan (the run's positions within 0.02
  yalms of the same capture's visits to 145; nothing else in the capture comes near), so its one NPC is layer
  `QB_ClsGla250_002` of `wil_w1f3_planmap.json`, retail's from Bob's Chronofoil capture accc33a9 (2026-11-06, `--battle
  0.6`, one run, won; a gladiator synced to 29): a duel with a pugilist (4004491, base 640, BNpcName 698, level 25,
  2079 HP). The one watching (ENpcResident 1004411) isn't in the fight: its lines go as an EventNpc's (kind 3, layout
  0), as Victory in Peril's watcher's. Start spot (-518.39, -21.6, 120.48, facing 2.334); opening flags 0xF8412EFB.
* The flow: sequence 2, talk 124 (the watcher) at 5.1 s. **Him at 80 %** (12.5 s): sequence 3, 127 (him) 2.5 s and 126
  (the watcher) 10.1 s after. **Him at 40 %** (24.6 s): sequence 4, 128 (him) 3.1 s, 125 (him) and 129 (the watcher)
  8.0 s after. His Second Wind (57) took him from 33 % back to 47 % at 29.6 s, so each threshold goes once. **Him down**
  (48.7 s, heard 2.1 s later): "Duty Complete", sequence 5, the battle's scene 5 (a cutscene with its menu, 0xF8482EFB)
  3.5 s later; the quest moves to 255. `questkit battle-sim 22` matches all 11 events within 1.1 s (the 80 % crossing
  falls between two of retail's samples.) The talk runs on timers of the script's own, not `Battle:steps`, which
  queues each step after the last: a quick kill would have waited for the talk.
* His timeline (`QB22Pugilist_640`): auto-attacks of 25, Fists of Earth (60), 55, Internal Release (59) and Second
  Wind at 4.1, 10.7, 13.3 and 26.5 s from his pull, one 84 hit (865), Hundred Fists (829, a 5 s cast) at 40.1 s. 59,
  60 and 829 had no scripts (`actions/000/QuestBattleNpc_00059.lua`, `_00060.lua`, `actions/008/QuestBattleNpc_00829.lua`:
  statuses 100, 104 and 291 on himself, as retail's effects; how long each lasts isn't recorded).
* The client's battle script (`ClsGla250Btl_00264`) has scenes 1 (the opening), 5 (the closing cutscene with a menu)
  and 10001, OnSequence001 and 002. The director plays 1 and 5.

### Quest battle 23 — The Rematch (`content/questbattle/23.lua`)

* Quest 265 (ClsGla300_00265, the Gladiators' level 30 quest) enters it (scene 11, after ACTOR2's NpcTrade in Eastern
  Thanalan; territory 257, duty 318). Territory 257 is a copy of Eastern Thanalan too (the run's positions on its ground,
  median 0.00 yalms off over 424 points), so its NPCs are layer `QB_ClsGla300_003` of `wil_w1f3_planmap.json`, all 43
  of retail's (`--battle 0.15`, one run, won; a gladiator synced to 34). Out before the opening cutscene (the script's
  `onSetup`), as retail's 39:
  * along the way up from the start, pairs that take the player on as they come close (`passive`, aware from the fight
    starting): a lancer (658), two conjurers (659), a pugilist (660), two archers (661), two thaumaturges (662);
  * at the camp above, waiting (`unaware`) for sequence 5: four pugilists (664), a lancer (663) and a conjurer (687)
    against the three on your side (4011016, base 665, BNpcName 689, who speaks; 666; 667), held back till then;
  * two champions, yours (4011120, base 657, BNpcName 690) and theirs (4011122, 1324), level 50 and 258900 HP, fighting
    each other only, from sequence 5;
  * twenty soldiers in ten pairs (yours 1335 and 1336, theirs 1338-1340; level 15, 191400 HP, chipping 15-40 a hit),
    each on its own one of the other side's from 1-2 s into the fight, the whole fight: none falls, and none counts.
  Then the last wave: three more lancers (663) on the one who speaks and a thaumaturge (656) on you.
* The flow: sequence 2, 145 (your champion) at 5.1 s. **The player at the third pair** (20.1 s, within 6 yalms of
  either; they came at the player there): sequence 3. **The player at the archers below the camp** (36.2 s, within 9
  yalms): sequence 5 and 146 (the one who speaks) at once; the camp and the champions fight. Both are where retail's
  player was (no kill or timer fits them; the director's sequence 4 never came); the battle-sim fixture holds the run's
  player trail (`positions`) to check them. **The conjurer down** (94.0 s): its 152 at once, as its health reached 0;
  sequence 6 2.4 s later, the last wave 0.35 s after that, 147 10.05 s after 6. **Every one that counts down** (177.6 s,
  0.05 s later: no death animation waited for): "Duty Complete", sequence 8, the battle's scene 8 (a cutscene,
  0xF8402EFB) 3.1 s later; the quest moves to 255 with UI8B 0 (`QUEST_VARS_AFTER_WIN`: its two key items gone, as
  retail's UpdateQuest). `questkit battle-sim 23` matches all 14 events within 1.1 s.
* Heals (Cure, 120), from the run: the one who speaks on himself and the other two below 40 % (6-36 % before the heal,
  every 6.9 s), the third on him and the second below 45 % (31-44 %, every 7.6 s), the conjurer its side below 30 %
  (0-29 %, every 5.9 s). Timelines `QB23*` (bases 656-667, 687, 1324, 1335-1340). The second gladiator's Awareness
  (29167) had no script (`actions/291/QuestBattleNpc_29167.lua`: status 3285 on himself); their champion's one Provoke
  (18) is left out of its timeline (no script; the director's targeting does what it would).
* The client's battle script (`ClsGla300Btl_00265`) has scenes 1 and 8 and OnSequence001 and 002 only.

### Quest battle 86 — History Repeating (`content/questbattle/86.lua`)

* Quest 967 (GaiUsc208_00967) enters it from the campfire (EOBJECT1: scene 8, EVENT_ACTION_WAITING2_MIDDLE's 5 s bar,
  scene 9's YesNoQuestBattle; territory 330, duty 379). Territory 330 is taken to be a copy of Western La Noscea: the
  run's spots stand on its ground (-42 under foot, 13 yalms from one of that zone's open-world enemies in `sea_s1f4`),
  so its NPCs are layer `QB_GaiUsc208_001` of `sea_s1f4_planmap.json` (21 NPCs from `questkit chronofoil --dropin
  330`, all `nonpop`), with retail's layout IDs, levels, HP, positions, display flags, character data flags (3, and 1
  for the two below) and looks from Bob's Chronofoil captures d7993cf0, 195176f8 and 0d10bf45 (2026-11-08,
  `--battle 0.1` of each: three runs, all won, level 44 players). Start spot (-305.5, -41.82, 697.34, facing 0) and
  the opening's flags (0xF8402EF3) are the runs'.
* No ally fights beside you. **The one who talks** (4294351, base 1632, BNpcName 1417, level 50, 258900 HP,
  battalion 4, display flags 0x40008: untargetable) stands on the rise behind the enemies the whole fight; all eight
  battle talks are its (portrait 73188) and so are the four NpcYells. **The director's helper** (4317701, base 2201,
  0x40208: unseen) stands beside you; the one who talks throws 1329 at it once (a miss) and faces it from sequence 2
  to 7. Both are out from `onSetup` (retail's spawned before the opening) and held.
* **A lead-in before the fight**, as The Lominsan Way's: the director's scene 2 (0x2001, 10.1 s; its client script
  waits 300 frames) with sequence 2, talk 81 5.1 s in and the throw 9.1 s in; scene 3 (0x2001, 270 frames) with
  sequence 3 and talk 82 5.1 s in; scene 60000 1.0-1.1 s after scene 3 ended. Kawari starts the fight as scene 3
  ends (`onSceneFinished`; the second's wait is left out, see below.)
* **Five waves**, each brought in when the one before is down, the same in all three runs (seconds from the last
  one's health reaching 0, which is the next sequence): sequence 4 and the first (a lancer, two marauders) 1.4-1.5 s
  after the fight starts, NpcYell 1321 at 4.1; sequence 5, the second (lancer, thaumaturge, marauder) at 2.2-2.3,
  talk 83 at 5.1, NpcYell 1342 at 10.0; sequence 6, talk 84 at 5.1, NpcYell 1343 at 10.1, the third (lancer,
  marauder, two base 2200) at 15.3-15.5; sequence 7, talks 85 and 86 at 5.0 and 10.0, the bombs from 10.2-10.5, the
  fourth (lancer, thaumaturge, marauder) at 15.4; sequence 8, talk 87 at 5.1, NpcYell 1344 at 10.0, the last (2202,
  2683 HP, and a lancer and a thaumaturge who run in from behind) at 15.3-15.5; sequence 9 when it's down, talk 88
  2.1 s later, "Duty Complete" and sequence 10 7.1 s after sequence 9, the battle's scene 10 (0x2001) 3.6 s after
  that; the quest moves to sequence 4 with ITEM0 gone (`QUEST_VARS_AFTER_WIN`), the director to 254. The waves' timers
  are 15.0 s where retail's waves came at 15.3-15.5: a timer set at a death fires up to half a second late on the
  tick, and battle-sim drifted 2.0 s by the end of the first run with 15.5 (`questkit battle-sim 86`: 139 events in
  three runs, within 0.8 s.)
* **The one who talks joins the fight** as it begins and leaves it after (Bob's Chronofoil captures d7993cf0,
  195176f8 and 0d10bf45): with sequence 2 it draws its weapon, goes red (ToggleWeapon, SetEventState 0, SetBattle)
  and targets the director's helper (SetTarget); 1.5-3.8 s after sequence 7 it puts its weapon away and leaves the
  fight (ToggleWeapon off, SetBattle off, its target cleared). Kawari: `engage_bnpc` at the fight's start and 3 s
  after sequence 7 (since 2026-11-11: it never did, Bob's bundle 20261111-072219, "not all of the sirens effects are
  being replicated".)
* **The one who talks heals its side** (1070: 5.7 s, an area aimed at one of them, 654 a heal, 630-978, and Regen
  158 for about 18 s, 38-58 a tick) every 14-38 s while sequences 4-6 last, never after: `Battle`'s heal rule on its
  side below 80 %, every 14 s, dropped at sequence 7. One cast healed three of its side (195176f8): an NPC's area heal
  aimed at one of its own side now heals everyone of that side inside it ([Combat](combat.md)). It's cast at no one (retail's 1070 named nobody in every cast), and heals nobody already dead.
* **The bombs** (sequence 7 on: one every 10 s from 10.2-10.5 s after it; from sequence 8 the clock starts again, one
  8.3-8.5 s after it and every 8 s, the last wave's arrival not counting; none after sequence 9). Which of three
  layouts comes is random (11, 11 and 16 bombs in the three runs, each layout often). Nobody can target them (display
  flags 0x40008, 0x4000B). The two of base 1633 (4317589 and 4317648) wait 5 s, then run a loop each round the fight
  at 9 yalms a second (ActorMove speed byte 90, movement type 2: their walk, sent since 2026-11-11 with
  `sweep_bnpc`'s `walking`), the same loop every time (a patrol path of the
  layout's that the client never sees; Kawari has retail's corners, from its positions every 0.3 s: 13 s and 22 s
  around) and blow (1069, 200-243 on the player) when they pass within 3.2-3.8 yalms of you; 1634 (4317650) waits
  5 s and comes for you at 1 yalm a second (speed byte 10), blowing within 3.9-5.3 yalms. Each falls 1.0 s after its
  blast (ActorControl Kill, by itself; Defeated 3.1 s after the blast). Kawari: the director spawns and holds them,
  moves them with `sweep_bnpc` (one line to each next corner; the creeper towards wherever you are, every tick),
  tracks where each is itself (one layout can be out several times at once, and `info` has one entry a layout), and
  has each blow (`actor_use_action` on you) and fall (`kill_bnpc`.)
* Their fighting (timelines `QB86*`, from their pull): lancers (1647) auto-attack 871 and use Heartstopper (866) every
  10.1 s, Life Surge and 477 on themselves early; marauders (1649) 870 with Heavy Swing, Fracture (33: a damage over
  time, status 244, 18 s), 35, 34 on themselves and 47 (heals itself 4); thaumaturges (1648, 227 HP, who never
  auto-attacked) Fire III, Fire, Scathe, Thunder II, Fire II, Manaward, Blizzard and 1304 (round itself: Bind, 13);
  the third wave's pair (2200) 870 and 1330 (389) every 20.4 s; the last wave's leader (2202) 870 and Hell Slash (341)
  every 8.3 s. Recorded amounts are the median damage to the player. New action scripts: `QB86Bomb_01069`,
  `QB86Talker_01070`, `QB86Talker_01329`, `QB86Enemy_01330`, `QB86Thaumaturge_01304`, `QuestBattleNpc_00033`,
  `QuestBattleNpc_00047`.
* The client's battle script (`GaiUsc208Btl_00967`, Bob's extracted scripts of 2026-11-08) has scenes 1 (the opening),
  2 and 3 (the lead-in's waits) and 10 (empty), OnSequence001 (no music), OnSequence004 (a message) and its objective
  (TODO001 before sequence 4, TODO002 from it).
* **After the win** the player comes out in Western La Noscea (territory 138) at (-306.05, -41.48, 688.68), facing 0:
  retail's ZoneInit there named pop range 4294805 in all three runs (`EXIT_AFTER_WIN`; since 2026-11-11, where Kawari
  had let them out elsewhere, Bob's bundle 20261111-072620.) Retail's ZoneInit of that version is 136 bytes, the
  position at 104 and the pop range at 12.
* **Where each cast is aimed** is retail's ([Combat](combat.md)): the lancers' Heartstopper (866) on themselves, the
  talker's 1070 and the thaumaturges' 1304 at no one. The thaumaturges' 1304 was never seen in Bob's runs on Kawari
  only because they fell before its 33 s.

### Quest battle 62 — Notorious Biggs (`content/questbattle/62.lua`)

* Quest 983 (GaiUsc408_00983) enters it from ACTOR2 (Cid, scene 3, YesNoQuestBattle; territory 304, duty 351).
  Territory 304 is taken to be a copy of Coerthas Central Highlands: retail's start spot is where it let the player out
  there afterwards (-499.6, 287.1, 166.9), so its NPCs are layer `QB_GaiUsc408_001` of `roc_r1f1_planmap.json` (17 NPCs
  from `questkit chronofoil --dropin 304`, `nonpop`, character data flags 3), from three runs: Connor's Chronofoil
  capture e834e436 (`--battle 9.53`, won, level 47) and Bob's 689b15da (`0.2` lost, `0.4` won, level 45). Start
  (-498.89, 286.89, 167.44, facing -2.512) and opening flags (0xF8412FFF) the same in all three.
* **Allies**: one to keep alive (4264070, base 1656, 5109 HP), a level 50 fighter (4264069, base 1650: holds the
  boss, heals itself at 40-47 %) and a level 50 conjurer (4264062, base 1651: Cure at 40-57 %, 129 on someone every
  20 s). **Enemies**: the boss (4264130, base 1652, 12038 HP, heals itself at 43-49 %) and three archers from the
  start; a second wave of six and a third of four. Each enemy's first target is retail's (the same in every run).
* **Flow** (seconds from the fight starting): sequence 2, talks 97-100 (the four sides' speakers) at 5.1, 10.1, 15.1
  and 20.1; the three archers down, or the boss under 50 % first (one run): sequence 3 and the second wave, talks 101
  and 102 5.1 and 15.1 s after; **five** of the boss and the later waves down (which five differed between runs, so
  it's a count): sequence 4 and the third wave, talks 103 and 104 5.1 and 10.1 s after; **seven** down: sequence 5 and
  talk 105; everyone down: "Duty Complete" and sequence 6 2.1 s after the last one's health reached 0, the battle's
  scene 6 (0xF8402EFB); the quest moves to 255. The one to keep alive under 20 %: NpcYell 1530; its health at 0: talk
  108 and sequence 0xFE (the lost run, 90.8 s in). A fifth run (Bob's capture 898dd0b9 of 2026-11-12, visit 0.12,
  `62-898dd0b9.json`) agrees too. `questkit battle-sim 62`: 115 events in the five runs within 1.4 s
  (fixtures `62.json`, `62-689b15da.json`, `62-lost.json`, and `62-da424662.json` from Bob's Chronofoil capture of
  2026-11-12, visit 0.22, which agrees with the counts: sequence 4 at the fifth down with the boss still up, sequence
  5 at the seventh, the boss).
* In Bob's run of 2026-11-12 the boss's killing blow carried no HP of its own (his last was 25, 0.2 %): he fell with
  his ActorControl 2 (status 2, dead), 0.09 s before sequence 5, and Defeated came 2.1 s after. `battle-sim --make`
  reads that status as the death since then; before, his death came out at Defeated, 2 s late, and the run looked
  like sequence 5 at six down.
* **Where everyone fights** (Bob's bundle 20261112-195353: "doesn't play out exactly how it did in retail"; four retail
  runs, 689b15da 0.2 and 0.4, da424662 0.22, 898dd0b9 0.12, read with `questkit battle` against Bob's Kawari capture
  made into a battle run). Retail: the first wave's archers never moved (they shoot from 11-13 yalms; Kawari's walked
  up to 9 yalms to melee range); each later wave stood 4.8-5.0 s where it appeared, while the escort and the conjurer
  ran out at once (0.2-1.6 s) to the ones that came for them, 25-35 yalms down the slope, meeting them at about z 190;
  the boss followed whoever its 1068 was for (never the fighter) to 9.1-10.5 yalms of them, 10-21 s after the second
  wave came, and the fighter came after it, so the fight moved down the slope; the third wave the same. Every enemy
  kept the one it was sent after unless the player drew it off; the fighter never pulled any. Kawari's escort and
  fighter stayed on the boss up the slope, the fighter provoked the archers off the conjurer and the player, and each
  wave walked 45-54 yalms up to them. Now: `"mine"` in the escort's and the conjurer's focus (the weakest first: the
  conjurer's archer before its marauders, all three runs), the fighter `protect = false` and on the boss, then the
  ones after it; the conjurer fights from 6.5 yalms (retail 6.0-7.1), not a support's 15 behind the tank; the waves
  stand 4.9 s (`Battle.ARRIVAL_STAND_SECONDS`); the timelines' `attack_range` where retail's stopped (archers 12.5,
  1654 3.5, 1655 and 1657 5.5, the boss 3.5), and the boss's 1068 `target: other` with `reach` 9.5. Since the second
  change of the day, everyone also stands further off the big 1655s and 1657s, by their hitbox (retail 5.4-6.2 yalms
  against 3.0-3.7 from the rest: `reach_for_size`), and an ally settles on the weakest of a new wave the update after
  it comes (`retarget_soon`), not up to 2 s later. Not checked in game yet.
* Timelines `QB62*`; new action scripts `QuestBattleNpc_00064`, `QuestBattleNpc_00129` (status 151, 30 s: its end not
  seen), `QB62Boss_01068`, `QB62Enemy_00527` (status 17, 10 s: likewise). The battle's client script
  (`GaiUsc408Btl_00983`) has scenes 1 and 6 and OnSequence001-002, as played.

### Quest battle 64 — Every Little Thing She Does Is Magitek (`content/questbattle/64.lua`)

* Quest 1005 (GaiUsc605_01005) enters it from ACTOR6 (scene 44, YesNoQuestBattle; territory 309, duty 358).
  Territory 309 is taken to be Mor Dhona's copy as 63's (its spots are within 50 yalms of 63's), so its NPCs are layer
  `QB_GaiUsc605_001` of `lak_l1f1_planmap.json` (6 NPCs, `nonpop`; character data flags 3, 1 for the ally the enemies
  wear down), from one run: Connor's Chronofoil capture e834e436 (`--battle 9.202`, won, level 48). Start (-78.43,
  1.89, -627.73, facing -1.159), opening flags 0xF841AEFB.
* **Bob's mark of 2026-11-14** ("the magitek reaper shouldn't move, and Biggs, and Wedge are gone they should be
  background set npcs"; his capture, read through the harness: the reaper sent 26 ActorMoves and no event NPC was
  spawned). All three retail runs: the reaper (4277157) at (-59.6, 3.3, -637.6) with **no ActorMove and no action**
  from it, and two **event NPCs** spawned at the start beside it, 4277249 (ENpcBase 1007075) at (-56.49, 3.75,
  -641.92) and 4277250 (1007076) at (-57.15, 3.63, -642.13). The script had the reaper as a tank after the boss and
  the two as voices with no one there (the battle export and the spawn registry both kept battle NPCs only). Now the
  reaper is `still`, the two are in the layer (8 NPCs) and brought out in `onSetup`, and their lines come from
  them. `questkit battle-sim` checks both in every battle since ([questkit](questkit.md#battle-sim)). Not played.
* **Allies**: one who fights (4277164, base 1876: 870, and 1170 every 6.6 s) and the reaper the enemies wear down
  (4277157, base 1877, 11193 HP: it never moved or acted). **Enemies**, all out from the start: the boss (4277127, base 1958: 526 and
  525, an area that caught both allies, every 20 s) and three others (4277134-4277136; 4277136 cures itself at 6 %).
  Two event NPCs talk (1007075 and 1007076: kind 3, no actor, as Victory in Peril's watcher).
* **Flow**: sequence 2, talks 122 (4277136) and 123 (the one who fights) at 5.1 and 10.1; the worn-down ally under 90 %:
  talk 124; **the first of the four down**, whoever it is: sequence 3; **the second down**: sequence 4, talk 128 5.0 s
  later, and talk 125 1.2 s later when the second is the boss; everyone down: "Duty Complete" and sequence 5
  2.1 s later, the battle's scene 5 (0xF8402EFB); the quest moves to 255. Connor's run had the boss second (sequence
  4 with him, 125 and 128 after); Bob's Chronofoil run of 2026-11-12 (capture da424662, visit 0.30, `64-da424662.json`)
  had 4277135 second (sequence 4 with it, the boss last, no 125: the win came 1.4 s after him) and the worn-down ally
  never under 90 % (no 124). His third (capture d1c46dff, visit 1.16, `64-d1c46dff.json`, `npc_health: held`: the
  worn-down ally's 124 came with the hit that took it under 90 %) had 4277134 first and 4277136 second, the boss
  third, and no 125: so neither sequence is any one enemy's, and 125 is the boss as the second. Until then the script
  took sequence 3 for 4277136's death and 4 for the boss's. No lost run: only your health at 0 loses it. `questkit
  battle-sim 64`: 27 events in the three runs within 1 s.
* Timelines `QB64*`; new action scripts `QuestBattleNpc_00091` (status 119, 18 s: its end not seen) and
  `QB64Ally_01171`. The battle's client script (`GaiUsc605Btl_01005`) also has scenes 10001 and 10002, never played.

### Quest battle 63 — Fool Me Twice (`content/questbattle/63.lua`)

* Quest 1004 (GaiUsc604_01004) enters it from EOBJECT0 (ITEM0 used on it, scene 12, YesNoQuestBattle; territory 308,
  duty 357). Territory 308 is taken to be a copy of Mor Dhona: its spots are a few yalms from where the item is used
  in Mor Dhona and where retail let the player out (-129.6, -2.7, -629.2), so its NPCs are layer `QB_GaiUsc604_001` of
  `lak_l1f1_planmap.json` (10 NPCs from `questkit chronofoil --dropin 308`, all `nonpop`, character data flags 3 as
  retail's SpawnNpc; the boss rides a Magitek Reaper, Mount 14, as retail's spawn had him: on foot until 2026-11-14,
  Bob's bundle 20261114-015635), with retail's layout IDs, levels, HP, positions, display flags and looks from
  Connor's Chronofoil
  capture e834e436 (2026-11-07, `--battle 9.195` lost and `9.197` won; a level 47 player). Start spot (-127.58, -2.66,
  -630.68, facing -0.719) and the opening's flags (0xF8412EF3) are both runs'.
* **The ally to keep alive** (4270049, base 1987, 10560 HP) goes for whoever is after you, the adds before the boss,
  and heals you or itself at 15-48 % (964, 395-412, every 5.7-7.2 s): a tank (`protect`) with that heal. Its weapon
  skill 1170 (76-95) every 6.3 s. The boss (4270036, base 1988, 6540 HP) swings 1172 every 2 s instead of an
  auto-attack and casts 1204 (2.7 s, where its target stood) every 15.7 s; under 40 % it casts 1286 on itself (status
  61). The first wave is out from the start beside him (a gladiator, two lancers, two archers, who took the ally on at
  once); the second (an archer, a lancer, a conjurer who cured the boss at 39 %) comes as the first is down.
* **Flow** (seconds from the fight starting): sequence 2, talks 101 and 102 (the ally) at 5.1 and 10.1; **the first
  wave down and the boss under 70 %**: sequence 3 with the second wave, talks 103 (the second wave's lancer) and 104
  5.1 and 10.1 s after; the boss under 40 %: sequence 4, sequence 5 4.8-5.5 s later, talk 105 6.1 s after it; **the
  boss under 20 %**: talk 106 at once; **everyone down**, the boss and both waves: "Duty Complete" and sequence 6 2.1 s
  after the last (Bob's second run of 2026-11-12, capture d1c46dff, visit 1.11, `63-d1c46dff.json`: an archer outlived
  the boss by 2.8 s and the win waited for it; until then the script won on the boss's death), the battle's scene 6
  (0xF8402EFB); the
  quest moves to 255 with ITEM0 (UI8BH) gone (`QUEST_VARS_AFTER_WIN`). Lost: the ally's health at 0 (talk 107 and
  sequence 0xFE at once, 69.6 s in, the lost run) or yours. `questkit battle-sim 63`: 49 events in the four runs
  within 0.7 s (fixtures `63.json`, `63-lost.json`, `63-da424662.json`, `63-d1c46dff.json`).
* What Bob's Chronofoil run of 2026-11-12 (capture da424662, visit 0.25) showed: sequence 3 came 9.3 s after the first
  wave's last fell (4.3 s in Connor's run), both times as the boss went under 70 % (72.3 → 67.9, 71.2 → 67.2); with
  the first wave always down first, which of the two retail waits for can't be told, so the script waits for both.
  Talk 106 came 3.6 s after sequence 5, before 105, as the boss went under 20 % (11.9 s after in Connor's, 21.0 → 18.7
  around it). Until then the script had sequence 3 4.3 s after the first wave and 106 11.9 s after sequence 5.
* Timelines `QB63*` (median damage to the player and the other side); new action scripts `QB63Ally_00964`,
  `QB63Ally_01170`, `QB63Boss_01172`, `QB63Boss_01204`, `QB63Boss_01286` (1286's status length not seen: 30 s). The
  battle's client script (`GaiUsc604Btl_01004`, Bob's extracted scripts of 2026-11-09) has scenes 1 (the opening) and
  6 (the finish) and OnSequence001-002 only, as played.

### Role statuses

As a quest battle begins (`onCommence`, with the director's scene 60000) retail gives the player a status for their
role, in StatusEffectList alone (no ActorControl GainEffect), from no one, with no end: tanks 1264, healers 1041,
others 1265 (seen in all 34 quest battles of Bob's captures, levels 6-45). Kawari does too since 2026-11-10
(`director::give_quest_battle_role_status`); the tanks' and healers' add 30 % to their damage
([Combat](combat.md)). It goes with the instance (statuses start empty in each zone).

### Quest battle 60 — In the Eyes of Gods and Men (`content/questbattle/60.lua`)

* Quest 912 (GaiUsb803_00912) enters it (ACTOR2's YesNoQuestBattle, scene 4, or EVENTRANGE0's, scene 18; territory
  301, duty 343). Territory 301's TerritoryType has Coerthas Central Highlands' level (r1f1), so its NPCs are layer
  `QB_GaiUsb803_001` of `roc_r1f1`, with retail's layout IDs, levels, HP, positions, flags, looks and the start spot
  (457.38, 303.03, -264.67, facing 2.673) from Bob's Chronofoil captures 130088ec and 3c56e09f (2026-11-06,
  `--battle 0.9` and `0.7`) and 21f967d2 (2026-11-07, `--battle 0.9`): one run on each of his three characters, all
  won; level 40. The third run's NPCs spawned at the same spots with the same levels and HP. On your side a conjurer (4261257,
  base 1739, 3787 HP) and, from sequence 3, a gladiator (4261300, base 1738, 4257 HP); against you the one you fight
  (4261262, base 1735, 9150 HP), an archer (1733) and a conjurer (1732), then a lancer (1736) and a pugilist (1734),
  then a marauder (1731), another conjurer (1732, 4287237) and a **wyvern** (4261305, base 1737, 15150 HP, battalion
  5: at war with both sides, and invulnerable: every hit on it was effect 7, `set_invulnerable`). An onlooker (event
  NPC 1007071, 4261248) talks and yells; talking to him plays scene 10001 (retail's, three times).
* The flow (seconds from scene 60000), the same in all three runs: sequence 2 and the onlooker's yell 1030; talks 85 (the
  conjurer, name 2081, portrait 73194) and 86 (the boss, 1454, 73195) at 5.0 and 10.0. The boss under **80 %** (78.7,
  78.4): sequence 3; the gladiator 4.2-4.4 s later; sequence 4 and talk 87 5.0 s after it; the second wave 6.4-6.5 s
  after sequence 4; sequence 5 10.0 s after sequence 4 with talk 88 (the gladiator, 2082, 73124), then 89 (the
  onlooker, ENpcResident 1007071, 73193, kind 3) 10.1 s later and yells 1031 (the conjurer) and 1032 (the onlooker)
  15.1 and 20.1 s later (they came even when sequence 6 had come first: 7.4 s after sequence 5 in the third run). The
  boss under **50 %** (48.3, 49.4, 47.7): sequence 6, talk 95 (the boss) 1.0 s and yell 1033 (the
  boss) 6.0 s later, the third wave 8.3-8.4 s later, talks 90 and 91 18.0 and 23.0 s later. Under **20 %**: the
  gladiator's yell 1034. Health at 0: sequence 7 and the boss's talk 92 at once. An enemy still up then fights on (the
  third run's marauder, killed 8.5 s later); nothing waits for it.
* **The rosary.** 0.2-0.5 s after sequence 7 an event object appears (EObj 2002279, layout 4285063, at (458.88,
  304.81, -279.59) both times, not where the boss fell), its handler the director (SpawnObject). The director's log
  3206 5.0 s after sequence 7; the wyvern runs off at once (0.2 s after sequence 7, a straight line at 5.9 yalms a
  second from wherever it was to (442.25, 302.42, -324.64), the same spot within half a yalm in all three runs), fades
  (FadeOut 607) as it gets there 6.4-7.0 s after and goes 1.35 s later (since 2026-11-10 `hold_bnpc` and `sweep_bnpc`
  at 6; Kawari faded it where it stood, Bob's bundle 20261110-102239); log 3209 10.05 s after
  (both runs), and if the rosary is still there then sequences 8 and 9 at once and the gladiator's yell 1371 12.1 s
  later. Talking to it (4.5, 24.8 and 17.2 s after sequence 7): EventStart (Talk, the director's event), **no scene**,
  the director's event action 22 at once (ActorControlTarget 3 `[1, 22]`, 5 s); as it ends, EventFinish and the bar's
  end (ActorControlTarget 3 `[0, 22]` on the rosary, which Kawari sends for every director's event action since
  2026-11-07, as for a quest's), sequence 10, the rosary fades (607) and goes 1.1 s later, log 3208; 3.0 s later "Duty Complete" and
  sequence 11, then the battle's scene 11 (0xF8402FFF). Kawari: `onObjectTalk` (above) and `onEventActionCast`.
* The boss's health stood at 50.1 % for 12 s in one run (the player was on the adds), which an interpolated health
  curve crosses early: its fixtures hold health (`npc_health: held`). The opening scene 1 is a cutscene (0xF8412FFF).
* **The enemy conjurers' heals** (the three runs' battle exports, each Cure and Cure II with its target's health as
  the cast began): one heal every 5.6-8.3 s, never closer, Cure II on one of their side under about 23 % (6-22 %),
  else Cure under 50 % (31-50 %); Cure healed 444-468, Cure II 695-730. Kawari's healed as much but each rule had its
  own clock, so a Cure II came 1.5 s after a Cure (Bob's bundle 20261110-091329, "heals twice in quick succession");
  since 2026-11-10 they share one, `heal_gap` 5.6 s. In that run (the damage formula and role status in) the first
  conjurer fell 81 s after it came, where retail's went in 15-35 s.
* **Who fights whom, against Kawari's play of it** (Bob's bundle 20261110-095652, "far more difficult": the
  gladiator fell at 202 s, after 10,047 damage where retail's took 2,547-4,826 in a whole fight). Retail's first wave
  archer shot the conjurer ally from the start (5-12 shots), and the conjurer ally went for it first; the gladiator
  Provoked (18) the boss once, 2.0-9.6 s after he began fighting, and pulled nothing else: the second wave's archer
  and the wyvern stayed on the player (the wyvern's 12-18 auto-attacks all on the player in two runs). Kawari's archer
  shot the player; Battle's tank `protect` pulled an enemy off the player every 10 s, so the archer and the wyvern
  fought the gladiator (the wyvern's 13 auto-attacks on him); hits on the invulnerable wyvern still angered it; and
  their auto-attacks on him, recorded only against players, went unscaled (229 and 240 where the player took 96 and
  85). Since 2026-11-10: the archer `attacks` the conjurer ally, who focuses it first (`archer` group); the gladiator
  doesn't `protect` but Provokes the boss 2.5 s after he arrives (`Battle:provoke`); an invulnerable NPC isn't
  angered by hits (`server/action.rs`); and an NPC with no recorded amount against NPCs hits them as it hits players
  (`Timeline::recorded_amount_at`).
* **The wyvern's 1136 hits everyone** (Bob's bundle 20261110-102239): on retail it caught whoever stood in it, both
  sides: the boss 3-6 times (1308-2642 of its 9150 HP), the third wave's marauder and conjurer, the allies and the
  player, 7-10 casts while it was out. Kawari's caught only the player's side, so the boss lost nothing to it, the
  last phase ran longer (14 casts) and the gladiator took 12 of them (3854 of the 6001 he took; 4-5 on retail). An
  NPC's area attack now lands on everyone its battalion is at war with ([combat](combat.md)).
* **How often each acts** (since 2026-11-10, as quest battle 61's below): every `every` is the seconds out over the
  uses in the three runs, and the pace three quarters of the seconds over all the rotation's uses. The enemies had
  acted up to 2.3 times as often as retail's: the marauder's Overpower (1003) every 11.6 s against 26.5, the enemy
  conjurers' Stone II every 24.8 against 55.5, the boss's Flash every 24.7 against 29.0.
* **Haurchefant rides in** (all three runs, to a yalm): retail's SpawnNpc had him on mount 10, 4.3-4.4 s after
  sequence 3, where the drop-in puts him; he runs (6 yalms a second, speed byte 60) along his facing to (463.1, 304.3,
  -275.1) in 7.6-7.8 s, turns towards the fight and runs on to (459.5, 304.5, -307.0), getting off his mount on the way
  as he says talk 88 (ActorControl 930 with where he was, 10.8-11.0 s after he appeared), and fights from 13.2-13.4 s.
  Kawari brought him out on foot where the drop-in has him and let Battle walk him to the boss (Bob: "he rode in on a
  horse and walked through the battle field before dismounting"). Since 2026-11-10: the drop-in's `mount`, two
  `sweep_bnpc` legs while he's held, `dismount_bnpc` with talk 88, let go at 13 s.
* **Haurchefant** (the gladiator, 4261300) falling loses the battle, as yours does (Bob, from retail; no retail run
  lost): Kawari fought on in that run and the player fell 6 s later.
* Retail's boss Cures itself once under about 15 % (its first 0.7-8 s after crossing it; 3.6-7.6 s apart); the enemy
  conjurers Cure their side under 50 % (every 5.6-21.7 s) and Cure II under about 25 % (the third run's, which lived
  long enough: 6-23 %, every 13.7 s); yours Cures the gladiator, you and itself at 31-79 % (every 16.7-23.4 s) and
  once Cure II on the gladiator at 25 %. Retail's enemy conjurers' Cures healed 435-475 (the first wave's took itself
  from 2 % to 53 % in one) and Cure II 712-737, as Kawari's do. Your conjurer attacked every 7.6 s (the median gap of
  74 attacks over three runs; its timeline's pace since 2026-11-10, when Bob's bundle 20261110-081839 had it at Stone
  II's own 13.2 s, half as often). The third run's marauder used Rive (1135, two at a time) too. Both allies went for the
  newest enemy, and for the wyvern while it was out. Timelines `QB60*` (1731-1739).
* Fixtures: `60.json` (130088ec), `60-3c56e09f.json` and `60-21f967d2.json`, each with the onlooker added, held health and the rosary's
  `object_talks` (retail's StartTalkEvent on it, [questkit](questkit.md#battle-sim)).

### Quest battle 61 — The Heretic among Us (`content/questbattle/61.lua`)

* Quest 941 (GaiUsc004_00941) enters it (ACTOR1's YesNoQuestBattle, scene 2, or EVENTRANGE0's, scene 9; territory
  302, duty 344, also r1f1's level): layer `QB_GaiUsc004_001` of `roc_r1f1`, retail's layout IDs, levels, HP,
  positions, flags, looks and the start spot (-865.98, 226.1, 14.44, facing -1.832) from the same captures
  (`--battle 0.11`; `0.13`, `0.15`, `0.17`; 21f967d2's `0.13`: five runs, three won, one lost as the gladiator fell,
  one as the player did; level 41). On your side a **gladiator you must keep alive** (4256801, base 1750, 2401
  HP), a conjurer (4256802, 1751) and an archer (4256803, 1752); against you the one you fight (4256791, base 1746,
  17030 HP), three adds (1748, 4256796-4256798), what he turns into (4291248, base 1747, 12772 HP), a wyvern (4256804,
  1749) and one more add (4292887).
* The flow (seconds from scene 60000), the same in all five runs: sequence 2; talks 75 (the gladiator, 2085, 73189) and
  76 (the boss, 2083, 73193) at 5.1 and 10.1; sequence 3 at 17.4-17.5, the three adds 0.2-0.5 s later. The boss under
  **50 %** (49.2-49.7): sequence 4, whether the adds are down or not (one was up in the fifth run), talks 77, 78 and 79 0.1, 5.1 and 10.1 s after. **Dragon's Blood**: 11.1-13.0 s
  after sequence 4 the boss casts 1162 (3.7 s) on himself, whatever his health (31-46 %: not a health mark), and
  sequence 5 comes 4.4-4.5 s after the cast began; he fades (607) 1.1 s later, what he turns into appears 1.3-1.5 s
  after sequence 5 (0.6 once) **where he stood** (0-5.5 yalms from its layout's spot, five runs: `Battle:spawn`'s `at`,
  his last position from `info`) and sequence 6 0.7 s after that as the boss is taken away (DeleteActor); talks 80 (it,
  2084, 73190) and 81 4.0 and 8.0 s after sequence 6. It under **75 %**: sequence 7, the wyvern 0.2-0.5 s later,
  talks 82 and 83 5.1 and 10.0 s after; under **40 %**: sequence 8, the last add 0.2-0.4 s later; under **20 %**: talk
  84. It, the wyvern and the last add down: "Duty Complete" and sequence 9 2.0-2.1 s after the last one's health
  reached 0 (with its death animation, not at once as in The Face of Thal), the battle's scene 9 (0xF8402EFB) after
  it. The archer's and the conjurer's health at 0: their last words, 87 and 86 (name 2086; the archer fell in every
  run). Lost: the gladiator's health at 0 (his talk 85 and sequence 0xFE at once) or yours (0xFE).
* The director casts Dragon's Blood (`use_action`, 12.0 s after sequence 4) and does the turning; the boss's timeline
  (`QB61Boss_1746`) has his spells: Ruin and Ruin II (one or the other every 9.6 s), Eye for an Eye (1159) and Rouse
  (1160) on his adds while they're out (`on_ally` 1748; statuses 185 and 187, scripts since 2026-11-10), Virus once
  and Bio every 53.6 s (timepoints), Rotten Meat at 13.4 s. Miasma (twice in five runs) is left out. The adds' Stone Gaze (499)
  petrifies (status 1, 9 s) whoever faces it, and a petrified NPC does nothing (`modifiers::INCAPACITATED`).
* Fixtures: `61.json` (130088ec, won), `61-3c56e09f.json` (won), `61-21f967d2.json` (won), `61-lost-13.json` (the
  gladiator) and `61-lost-15.json` (you), all with held health.
* **The adds' way down** (since 2026-11-10; Bob's bundle 20261110-122816: Kawari's walked into the cliff under their
  ledge, stuck 3 yalms inside it, and never reached the fight). Retail, the same in all five runs to a yalm: each
  stood 5.0-5.4 s where it appeared; 4256796, 4256798 and the last add walked (2.7-2.8 yalms a second) to the ledge's
  edge at (-907.4, 246.2, -18.2) and dropped 15 yalms to the arena in 1.56 s, landing 9.2-10.8 s after they
  appeared; 4256797 walked (2.0 a second) to the ledge's front, (-899.1, 243.9, -25.9), by 9.1 s and fought from there
  (it hit the archer 13.9 yalms off and 12 below), then took the edge at 34-39 s (36.4, median) and dropped. The
  wyvern stood 5.2-5.6 s before it set off. `Battle:walk` plays each route (`ADD_ROUTES`; 4256797's reach 15 yalms
  while it's up there). Simulated: 4256796 lands 9.97 s after appearing (retail 9.73-10.01), 4256798 10.72 (10.49-10.77),
  4256797 at the front at 9.08 and down at 37.45.
* **How often each acts** (since 2026-11-10). The timelines had each action's `every` (and the `pace`) as the median
  gap between two of its uses, which counts only the closest ones: the archer ally's Quick Nock "every 4.6 s" (16 in
  Kawari's 99 s) against 13 in 318 s on retail, the boss's Ruin II every 9.9 s with Ruin never (the rotation took
  the first ready), the adds' Overpower every 19.2 s against 21.4. Each `every` is now the seconds the NPC was out
  and fighting over its uses (all five runs), and the pace three quarters of the seconds over all its rotation's
  uses, so each comes about as often as on retail.
* The gladiator doesn't `protect` (no target but the boss, what he turned into and the last add in any run); the
  archer goes for 4256796 first, then 4256797 (all five runs).
* **Second pass** (Bob's bundle 20261110-131148, lost: the conjurer ally fell at 62 s, the archer at 129, Bob at 280;
  the boss reached half at 134 s against retail's 78-90). The archer went for the first add while it was still on
  its ledge, walked into the cliff under it and didn't fight for 40 s, so that add went for the conjurer instead of
  the archer, and with the other add's Overpower and a Stone Gaze she fell before the boss was at half. Retail's
  archer stayed on the boss until the add had dropped (every run). Allies now leave an enemy on its way in alone
  (`Battle.away`, set by `Battle:walk`; 4256797 until it drops). Battle's DPS split the enemies between them, which
  gave the archer the conjurer's second choice: both keep to their own focus now (`split = false`). The boss took
  five Ruins off the White Mage where retail's stayed on the gladiator all fight (all but the Paladin's run): he
  starts on the gladiator at 10,000 enmity (`BOSS_ON_GLADIATOR`), which a healer's never passes and a tank's stance
  does.

### Quest battle 75 — Seer Folly (`content/questbattle/75.lua`)

* Quest 1079 (JobWhm300_01079, the White Mage's first quest) enters it (scene 2, YesNoQuestBattle; territory 319,
  duty 368). Territory 319's TerritoryType has the Central Shroud's level (f1f1), so its NPCs are layer
  `QB_JobWhm300_001` of `fst_f1_planmap.json`, with the QuestBattle sheet's layout IDs and retail's levels, HP,
  positions, display flags (0x40001 for the allies, 0x40003 for the enemies) and character data flags (3 for all) from
  Bob's Chronofoil capture 8d550e33 (2026-11-05, `--battle 0.4`, one run, won; a level 35 conjurer synced to 34):
  Raya-O-Senna and A-Ruhn-Senna on your side (4293115, base 1675, BNpcName 1422; 4293116, 1676, 1423; level 40 and 41,
  white mages), the boss (4293124, base 1674, 6209 HP) with a raptor (1678) and two bats (1680), then two waves of
  three. The sheet's other layout IDs (four more raptors, bats and slugs, two water sprites) never came in that run and
  aren't spawned. The start spot (-284.58, 19.84, 119.85, facing -0.149) and the opening's flags (0xF8412FFF) are the
  run's.
* The flow (seconds from the fight starting, the director's scene 60000): sequence 2, the boss on Raya-O-Senna and its
  adds on A-Ruhn-Senna; battle talk 86 (Raya-O-Senna, no portrait) at 5.1 s and 87 (A-Ruhn-Senna) at 10.1 s. **The
  boss's adds down** (20.8 s, as the last of them fell; the boss was at 85.6 % from 17.5 to 23.5 s, so not its health):
  sequence 3 and the second wave at once (a raptor on Raya-O-Senna, a bat on A-Ruhn-Senna, a slug on you). **The boss at
  40 %** (44.1 -> 38.3 %, 56.7 s): sequence 4 and the third wave at once (a raptor on A-Ruhn-Senna, a bat on you, a
  water sprite on Raya-O-Senna), her 88 3.1 s later. **Everything down** (113.0 s; the report's deaths are the Kill
  ActorControl, about 2 s after the health reached 0): "Duty Complete" and sequence 5, the battle's scene 5
  (0xF8402EFB) 3.1 s later, the quest to 255 with UI8BH 1 (`QUEST_VARS_AFTER_WIN`), the director to 254 with its last
  byte 0x80. `questkit battle-sim 75` matches all 14 events within 0.3 s.
* The allies stay by you and cast from 5 yalms (Stone, Stone II, Aero), and Cure each other below 60 % (retail's at
  40-80 %), never you. Their Regen, Stoneskin (129) and Divine Seal (138) aren't played (barriers don't absorb, and
  the others only show the status). **The boss** uses Realm Shaker (697, instant, round itself) 11.8 s in and every
  20.4 s until it's at 40 %, then only Silkscreen (701, 2.5 s, a line on whom it's fighting) every 6 s, which **knocks
  back** whoever it hits (Knockback row 1, as the Thousand Maws of Toto-Rak's boss's: its targets 9-10 yalms further
  off). The slug's Viscous Discharge (1166) silences everyone it catches for 10 s, and its Aqueous Discharge (381) hits
  round it every 7.2 s; the raptors breathe frost (318) every 20 s; the water sprite casts Water and Water II.
  Timelines `QB75*` (bases 1674-1680), action scripts `QB75Slug_00381`, `QB75Slug_01166`.
* The client's battle script (`JobWhm300Btl_01079`, Bob's extracted scripts of 2026-11-05) has scenes 1 (the opening)
  and 5 (the closing cutscene, CUT_END_NCUT: 346), OnSequence001 (the objective) and OnSequence002 (its message);
  nothing in it reacts to sequences 3-5. The director plays only 1 and 5.

### Quest battle 59 — The Lominsan Way (`content/questbattle/59.lua`)

* Quest 811 (GaiUsb004_00811) enters it from the Grey Fleet miller (scene 2; territory 307, duty 354). Territory 307's
  TerritoryType has Lower La Noscea's level (s1f2), so its NPCs are layer `QB_GaiUsb004_001` of `sea_s1f2`, with
  retail's layout IDs, levels, HP, positions, flags, looks and the start spot (704.42, 65.78, -290.68, facing -2.07)
  from Bob's Chronofoil captures 44df02fc (2026-11-03, `--battle 0.4` to `0.14`: five runs lost, the sixth won) and
  c9145fdc (2026-11-03, `--battle 0.5`, won); a level 34-35 player. The one who talks and fights (4295469, base 1769,
  BNpcName 2073, 677 HP, battalion 4), the enemy you defeat to win (4295470, base 1770, 3900 HP), the NPC you protect
  (4295472, base 1771, 2418 HP, battalion 5: the only one of its side), a bomb (4295473, base 1772, BNpcName 1385, 897
  HP) and an onlooker (event NPC 1007082, 4295474, ENpcResident name for its line: kind 3). All four battle NPCs had
  character data flags 1 on retail; battalions decide who fights whom.
* **A lead-in before the fight.** Retail's opening scene 1 (0x2001) is over at once; then the director's scene 2
  (0x2001, its client script only waits 480 frames: 16 s) as a GameProgress event with sequence 2 and three lines
  (1769's 92 and 93 at 3.1 and 8.1 s, the onlooker's 94 at 13.1 s); as scene 2 ends, scene 60000 and sequence 3. Kawari
  has no scene 60000: `onCommence` (the opening's end) plays scene 2 and `onSceneFinished(2)` starts the fight. battle-sim
  models it with the fixture's `lead_in` ([questkit](questkit.md#battle-sim)).
* The flow (seconds from the fight starting), the same in seven runs: 1769 fights 1771 the whole time and never turned
  on the player, even when hit (the director's enmity); 1770 and 1771 never moved or acted (held). 1769's NpcYells
  1274-1278 at 3.1, 8.1, 13.1, 18.1 and 23.1. 1770 at **80 %** (its first health seen under it 77.4-78.7): sequence 4
  and 1769's yell 1285; 1.7-3.6 s later 1769 casts Paralyze (1118, 3.7 s; status 17, param 0, for 30 s) on the player,
  and **sequence 5 5.0 s after that cast began** (4.95-5.06 in every run), whatever 1770's health (59.9-70.1 %: not a
  health mark), with 1769's 95 and 96 3.0 and 8.0 s after. A run that never brought 1770 to 80 % had no Paralyze.
  1770 at 50 %: sequence 6; at 40 %: sequence 7 and 1769's 97; 3.0-3.1 s later sequence 8 and 0.3-0.4 s after that
  the bomb, which stands where it came out: killed (three runs), sequence 9, 1769's yell 1279 3.0-3.1 s and its 98
  8.0-8.1 s after; otherwise its blast (1133, round itself, no cast) 32.0 s after it came out (31.8 in the other run):
  2290-2294 to 1771 and 1826 to the player beside it, both dead, and sequence 9; the bomb falls 2.0 s later (Kill).
  1770's health at 0: "Duty Complete" and sequence 10 at once, the battle's scene 10 (0xF8402EFB) 3.0 s later; the
  quest moves to sequence 255.
* Lost: sequence 0xFE as 1771's health reaches 0 (the bomb twice; 1769 wore it down in 217 s once), 1769's (1769's
  99 with it; twice) or yours; out about 5 s later.
* 1769 (QB59Attacker_1769): auto-attack 870 (25 on 1771), a 2.2 s line from itself (Rive, 1299) from 36 s and every
  15 s, three Heavy Swings (31, 37) after each, the first 2.4-2.5 s after Rive goes off and the others 2.6 s apart (timeline 41.0, 43.6, 46.2: they were at 38.5, 41.1, 43.7, measured from Rive's start, so the first began the tick Rive went off and Rive went 1771's way, Bob's bundle 20261104-190047); Paralyze is the director's (`use_action`), after sequence 4. **Rive is
  aimed at the player**, whoever 1769 is fighting: every cast's ActorCast faced the player within a degree (19 casts,
  seven runs; it hit them when they stood in it, 60 once, and 1771 once, a miss, when it stood in line with them), so
  its timeline's point has `facing: player` (Kawari had aimed it at 1771).
* **Rive knocks the player back** along its line: retail's ActionEffect on the player had a knockback after the
  damage (Knockback row 1, [Combat](combat.md#enemy-damage-to-players)) and the client took them about 8 yalms on
  the way the line faced; none when it missed. Kawari sent only the damage until 2026-11-04 (Bob's bundle
  20261104-184153); `QB59Enemy_01299` adds `effects:knockback(1)`.
* **1769 hides from the bomb.** At sequence 8 (as the bomb comes out) it runs off to (704.37, 66.09, -279.13), 2.2 s
  at a run from beside 1771, turns to -129° and does nothing while the bomb is out (no action in any run); 7.0-7.2 s
  after the bomb is gone (four runs that got that far) it runs back to (694.97, 66.45, -286.64) and fights 1771 again.
  Kawari: `retreat_bnpc` there, `hold_bnpc` and `move_bnpc` to face retail's way on arriving (`onUpdate`'s `info`),
  then `retreat_bnpc` back and the director's enmity on 1771 again as it gets there. Retail also used one Rive from
  where it hid about 3 s after the bomb was gone, before going back; Kawari's timeline stays where it was while 1769 is
  held, so its next Rive comes on its own count.
* **The bomb's countdown** is the director's log lines: LogMessage 3217, 3218 and 3219 ("15 seconds to
  self-destruct..." and 10, 5) 14.6, 19.6 and 24.7 s after the bomb came out, while it still stood (EventLogMessage
  from the director, every run; a bomb killed before one had none of the later). They don't line up with the blast
  (32 s), as on retail. battle-sim doesn't check log lines.
* Fixtures: `59.json` (44df02fc, won), `59-c9145fdc.json` (won), `59-lost-4.json` (the bomb), `59-lost-8.json` (1769
  killed), `59-lost-12.json` (1771 worn down), each with the onlooker added and `"npc_health": "held"` (interpolating put
  sequence 6 2.2 s early in the won run).

### Quest battle 17 — In Nature's Embrace (`content/questbattle/17.lua`)

* Quest 441 (ClsCnj006_00441) enters it (scene 26, YesNoQuestBattle; territory 235, duty 301). Territory 235's
  TerritoryType has the South Shroud's level, so its NPCs are layer `QB_ClsCnj006_002` of `fst_f1f3`, with retail's
  layout IDs, levels, HP, positions, display and character data flags and the start spot (318.21, 4.36, -82.8, facing
  1.933) from Bob's Chronofoil capture df6f5af9 (2026-11-01, `--battle 0.4` and `0.6` lost, `0.8` won; a level 33
  conjurer synced to 34): Sylphie on your side (3873175, base 558, BNpcName 628), the boss (3796294, base 301, BNpcName
  596, 2106 HP), two yodomi (4273807, 4273810, base 1710) and two imps (4273820, 4273821, base 1709). The script takes
  the layout IDs, the yells (QIB_YELL_01/02, 1003 and 1004) and the drain's ID (DEF_YODOMI_DORAIN, 1127) from the
  QuestBattle sheet.
* The flow, the same in all three runs (seconds from the fight starting): sequence 2; Sylphie's battle talk 48 and 49
  at 5 and 10 s (her BNpcName, no portrait), her yell 1003 at 15.1. The boss at 70 % (75.5 -> 66.2, 73.1 -> 66.5,
  71.4 -> 63.2): sequence 3, her yell 1004 and the first yodomi 0.2-0.5 s later. In sequence 3 the boss's first drain
  brings sequence 4 3.6 s after its cast begins and her 50 5 s after that (the first run only: in the others the boss
  reached 40 % first). The boss at 40 % (42.1 -> 39.4, 44.4 -> 36.5, 46.6 -> 38.8): sequence 5, the imps 0.3-0.5 s
  later, her 51 10 s after; 20 s after 5, sequence 6, the second yodomi and her 52 5 s after. The won run: the boss's
  health at 0 with every add already down, "Duty Complete" and sequence 7 at once, then the battle's scene 7
  (0xF8402FFF); the quest moves to 255. Both losses: sequence 0xFE at the player's health's 0. The opening scene's
  flags are 0xF841AFFF.
* **The yodomi** never act or move (`hold_bnpc`); they're there to be drained: about every 26 s the boss casts 1127 on
  one (its rotation's `on_ally`, see [Class rotations](combat.md#class-rotations-serverrotationrs)), which hurts the
  yodomi 61-97, heals the boss about 32 and gives it Regen for 21 s at about 90 a tick, some 30 % of its health
  (QuestBattleNpc_01127). Killing them stops it. **The boss's 513 is a gaze** (see [Gazes](combat.md)): it paralyses
  whoever faces it (status 17 for 16 s) and misses anyone looking away (QuestBattleNpc_00513). Bob, playing it: "this
  can be dodged with an 100% effectiveness by simply looking away from the Boss", and the fight doesn't end until every
  enemy is down; the script wins only once the boss and everything brought out are down.
* Sylphie fights the boss, then the imps when they come, and Cures you below 50 % (retail's at 7-50 %, never anyone
  else). Timelines `QB17*` (bases 301, 558, 1709, 1710). `questkit battle-sim 17` checks the three runs (`17.json`,
  `17-lost-1.json`, `17-lost-2.json`, their health held between hits, `npc_health: held`): every step within 0.8 s.
* The client's battle script (`ClsCnj006Btl_00441`, Bob's extracted scripts of 2026-11-01) has scenes 1 (the opening
  cutscene, CUT_SCENE_01: 19) and 7 (the closing one, CUT_SCENE_02: 20, which can be skipped), OnSequence001 (the
  objective) and OnSequence002 (its message); no 10001. Nothing in it reacts to sequences 3-7: they're the director's
  own. The director plays only 1 and 7.
* The quest's three tainted earth sprites (layer `QB_ClsCnj006_001`, base 294, level 20, 619 HP) are in the same
  drop-in.

### Quest battle 58 — Big Trouble in Little Ala Mhigo (`content/questbattle/58.lua`)

* Quest 782 (GaiUsa709_00782) enters it from Wilred (scene 13; territory 306, duty 353). Territory 306's TerritoryType
  has Southern Thanalan's level (w1f4), so its NPCs are layer `QB_GaiUsa709_001` of `wil_w1f4`, with retail's layout
  IDs, levels, HP, positions, display and character data flags, looks and the start spot (39.49, 3.84, -364.19, facing
  -0.14) from Bob's Chronofoil capture 20ef0e90 (2026-10-31, `--battle 0.1`, won; a level 31 player), the same in two
  more runs of other characters' (captures 9faa9bac and bd51ca23, `--battle 0.1`, both won; every spawn alike): on your side
  Wilred (4251863, base 1984, BNpcName 2071), two young men (4251864 and 4251867, bases 1985 and 1986, BNpcName 2072,
  891 HP), Gundobald (4251873, base 1982, BNpcName 2069, 7108 HP) and a conjurer (4251874, base 1983); against you the
  boss (4252035, base 1977, BNpcName 2067, 5712 HP) and three waves: three (4252772, 4252773, 4252775), three (4252781,
  4252783, 4252785) and four (4252786-4252789). The script takes the layout IDs from the QuestBattle sheet's
  INIT_P_POP_* and INIT_POP_1ST/2ST/3ST_* and the portraits from its FACE_GRAPHIC_*; the sheet names five more
  (4252774, 4252776, 4252782, 4252784, 4252790) that retail didn't bring out. Retail had everyone of the first wave
  and your side out from the moment you arrived (as in 57's runs); here they come out as the fight starts, like every
  other battle (the cutscenes make their own characters).
* The flow (seconds from the fight starting), the same in all three runs: sequence 2: the boss on Gundobald, the first
  wave's lancer on the first young man and its two pugilists on the conjurer; Wilred's battle talk 98 at 5 s,
  Gundobald's 99 at 10, the young men's yells 1127 and 1128 (the sheet's YELL_QIB_01, 02) at 15 and 20. The first wave
  down, as the last one's death animation ends (2.0 s after its health reached 0; 31.7, 35.2 and 28.4 s in): sequence
  3, the second wave 0.2-0.5 s later (on the first young man, Wilred, Wilred), the boss's 100 at + 5.1, Gundobald's
  101 with sequence 4 at + 10.1. Sequence 4 + 5.0 Gundobald's 102. **Sequence 5** comes with whichever happens first,
  and each run showed a different one: the whole second wave down (its last one's health at 0, at once: bd51ca23,
  28.9 s after 4), the boss at 40 % (40.9 -> 39.7 in 9faa9bac, 23.0 s after 4) or 50.0 s after sequence 4 (20ef0e90,
  one of the second wave still up and the boss at 53 %). With it the boss's 103 and the third wave (on Wilred, the
  conjurer, the first young man (Wilred in the run where he had already fallen), Gundobald); + 10.1 sequence 6. The
  third wave's third down (its health at 0, at once in all three: 148.9, 151.1 and 112.6 s in): sequence 7,
  Gundobald's 104 1.0-1.1 s later. A young man's health at 0: his last words (107 the first, 108 the second; both fell
  in every run); the conjurer fell in one run, saying nothing. The boss's health at 0: 2.0 s later "Duty Complete" and
  sequence 8, then the battle's scene 8 (0xF8402EFB); the
  quest moves to sequence 255 (retail's director went to 0xFE, its last byte 0x80, as the scene ended). The opening
  scene's flags are 0xF8412EFB.
* Gundobald fights the boss throughout and Cures the others below 64 % (retail's at 9-64 %; you once, never himself);
  the conjurer stands where it is and Cures its side and itself below 50 % (retail's at 2-50 %; never you); Wilred and
  the young men take the nearest add.
* Timelines `QB58*` (bases 1729, 1730, 1977-1986), their amounts and rates the three runs' medians; action scripts
  `QuestBattleNpc_00426` (status 204 for 30 s), `_00517`, `_00632` (status 197 for 20 s), `_00865`, `_01288` (status 15
  for 16 s on someone of the other side); `_00477`'s status 65 lasts 60 s (lost 60.5 s after, here; it was a 20 s
  guess). The third wave's pugilists' heal on themselves (57) is QuestBattleNpc_00057's fixed 52, not retail's 338:
  recorded amounts don't scale a heal on oneself. `questkit battle-sim 58` checks the three runs (`58.json`,
  `58-9faa9bac.json`, `58-bd51ca23.json`): every step within 0.6 s.
* The client's battle script (`GaiUsa709Btl_00782`, Bob's extracted scripts of 2026-10-31) has scenes 1 (the opening
  cutscene) and 8 (the closing one, which can be skipped), OnSequence001 (the objective, no music) and OnSequence002
  (its message); no 10001. Nothing in it reacts to sequences 3-8. The director plays only 1 and 8.

### Quest battle 13 — Nouveau Riche (`content/questbattle/13.lua`)

* Quest 3862 (XxaUsa308_03862; the old 740's battle too) enters it from Laurentius (scene 8; territory 232, duty 311).
  Territory 232's TerritoryType has the South Shroud's level, so its NPCs are layer `QB_XxaUsa308_002` of `fst_f1f3`,
  with retail's layout IDs, levels, HP, positions, display and character data flags, looks and the start spot (40.19,
  7.81, -9.13, facing -1.175) from Bob's Chronofoil capture caa5e908 (2026-10-30, `--battle 0.13`, won; a level 27
  player), checked against two more runs of other characters' (captures 1fac2416, `--battle 0.13`, and 2528a32d,
  `--battle 0.12`, both won): the boss (4293096, base 1639, BNpcName 2064, 4522 HP), three lancers with it (4293092, 4293093,
  4293095, base 1642), a lancer (4293098, base 1640) and a gladiator (4293097, base 1646, BNpcName 80) on your side, the
  second wave (archer 4293111 base 1644, thaumaturge 4293110 base 1643, lancer 4293109 base 1642, gladiator 4293099
  base 1645, BNpcName 57) and two archers who come to help (4293125, 4293126, base 1641, BNpcName 139).
* The flow (seconds from the fight starting): sequence 2 with the boss and its lancers (the boss and one on your lancer,
  one on your gladiator, one on you); battle talk 86 (the boss) at 5 s and 87 (your gladiator) at 10 s. The three
  lancers down, as the last one's death animation ends (29.9, 28.9 and 29.2 s in, 3.0, 1.1 and 2.0 s after the last
  one's health reached 0): sequence 3 and the second wave (archer and gladiator on your
  gladiator, thaumaturge and lancer on you), the enemy gladiator's 88 10 s later and the boss's 89 15 s later. 30.0 s
  after 3, sequence 4 and the archers, their 90 5.1 s later and the boss's 91 10.1 s later; 30.1 s after 4, sequence 5
  and the second wave's archer, thaumaturge and lancer again (two on the first archer). The enemy gladiator's last
  words (92) as its health reaches 0. The boss down: its 93, sequences 6 and 7 and "Duty Complete" at once, then scene 7
  (0xF8402EFB); the quest moves to sequence 255. The opening scene's flags are 0xF8412EFB.
* Your lancer takes the lancer on it, then the boss for good; your gladiator the one on it, then the newest arrivals,
  Curing your side below 63 % (retail's at 44-69 %); the boss Cures itself below 68 % (retail's at 63-68 %); the archers
  take the adds, then the boss. Sequences 4 and 5 came 30 s apart in all three runs (the second wave down by sequence 5 in
  each), so nothing else is known to hold them.
* Timelines `QB13*` (bases 1639-1646); action scripts `QuestBattleNpc_00077`, `QuestBattleNpc_00477`,
  `QuestBattleNpc_00403` (also Presence of the Enemy's fourth ambusher's) and `QuestBattleNpc_01003`, their statuses'
  durations guessed. `questkit battle-sim 13` checks the three runs (`13.json`, `13-1fac2416.json`, `13-2528a32d.json`): every step within 1 s.
* The client's battle script (`GaiUsa308Btl_00740.luab`, Bob's dump of 2026-10-30) has scenes 1 (the opening cutscene)
  and 7 (the closing one), OnSequence001 (the objective, no music) and OnSequence002 (its message); no 10001. The
  director plays only 1 and 7.

### Quest battle 57 — Brotherly Love (`content/questbattle/57.lua`)

* Quest 724 (GaiUsa201_00724) enters it from Claxio (scene 4; territory 303, duty 350). Territory 303 is taken to be a
  copy of the East Shroud (retail's spots in it are the East Shroud's, near Komuxio's quests), so its NPCs are layer
  `QB_GaiUsa201_001` of `fst_f1f2`, with retail's layout IDs, levels, HP, positions, display flags, character data
  flags (3), looks and the start spot (-288.22, 12.51, -52.01, facing -2.229) from Bob's Chronofoil capture 5fcc970c
  (2026-10-30, `--battle 0.7`, won; a level 26 player), checked against two more runs of other characters' (captures
  1fac2416, `--battle 0.4`, and 2528a32d, `--battle 0.3`, both won): three thaumaturges (4255869-4255871, base 1584) and
  their gladiator leader (4255868, base 1582, BNpcName 583), Yda (4255892, base 1586) and Papalymo (4255894, base 1587)
  on your side at level 50 with 25890 HP, Claxio watching (4256371, an event NPC, ENpcResident 1006684), and the second
  wave: a beast that isn't to be killed (4255903, base 1585, BNpcName 2063, 49300 HP), a gladiator (4255897, base 1658)
  and a conjurer (4255896, base 1583) that heals the gladiators.
* The flow (seconds from the fight starting): sequence 2; the leader's battle talk 78 at 5 s and Claxio's 79 at 10 s
  (kind 3, portrait 73208). Two thaumaturges go for Yda and Papalymo, the third and the leader for you (the leader on
  Papalymo, his every hit a 0 or a miss), and Yda and Papalymo each take the one on them, then the oldest left. The
  first thaumaturge down, as its death animation ends (2 s after its health reached 0; 26.4 s in, the first run), or 30 s
  in if none is (30.1, the second and third runs): sequence 3, the leader's 80 and the second wave (the beast on Yda, the other two
  on you). From sequence 3, the same in every run: Papalymo's 81 at 12.0 s, the beast's 604 at Yda and Papalymo at 13.6
  (14.1, 13.1 and 16.0), Claxio's 82 at 17.0, Yda's 85 and Papalymo's 86 together at 17.5 (18.2, 17.3, 17.1: 4.2 s after
  the 604 in two runs but 1.1 in the third, so they're timed from sequence 3), Yda's 83 at 22.0. Sequence 4 at 37 s
  from the start whatever came before (36.5, 37.0 and 38.6: 10.1, 6.9 and 8.5 s after sequence 3; no death, cast or
  position fits all three): Yda and Papalymo leave the rest to you and take on the beast. 10.1 s after 4, sequence 5: the leader
  turns on you. The leader at 40 % after that (43 -> 35 in the first run, 45 -> 39.9 in the second): sequence 6 and
  Papalymo's 84 (the third run's leader was already down, killed 35.9 s in: sequence 6 came 0.1 s after 5). Until
  2026-10-30 the director had sequence 3 wait for a death and timed the talks and sequence 4 from
  it; the second run (no thaumaturge down by 30 s) showed what's timed from what. Every enemy but the beast
  down: sequence 7 at once (the last one's health at 0, not its death animation's end); 2.5 s later the beast runs back
  the way it came (toward where it appeared, at speed bytes 40 then 32: Kawari's run is 60) with Yda and Papalymo after
  it (`retreat_bnpc`); 9.1 s after sequence 7 "Duty Complete" and sequence 8, ActorControl 607 from the beast, Claxio
  and the fallen conjurer, their DeleteActors 0.6-1.4 s later (`fade_out_bnpc`, then `despawn_bnpc`; until
  2026-10-30 the beast and Claxio just vanished, Bob's bundle 20261030-110334), then the battle's scene 8
  (0xF8402EFB); the quest moves to sequence 255. The opening scene's flags are 0xF8412EFB.
* The beast's first 604 left Yda and Papalymo at exactly 80 % (their EffectResults 1.2 s after its AoeEffect, whose
  effect on each was kind 48, with 63 and 52: a kind Kawari doesn't know); its second, 30.7 s later, took nothing. Here
  the director casts it once, a hit scaled to 20 % of their HP (`QB57Beast_00604`); Yda's and Papalymo's lines 85
  and 86 come as it lands. The beast fights only them; Papalymo Cures you below 62 % (retail's at 41-61 %).
* Timelines `QB57*` (bases 1582-1587, 1658); action scripts `QB57Beast_00604`, `QB57Beast_00606`,
  `QuestBattleNpc_00063` (Yda, on herself) and `QuestBattleNpc_00151` (Papalymo, on the beast), their statuses'
  durations guessed. `questkit battle-sim 57` checks the three runs (`57.json`, `57-1fac2416.json`, `57-2528a32d.json`,
  Claxio added by hand to each): every step within 1 s (the first run's talks 0.5-1.4 s early: its sequence 3 is simulated 0.4 s early).
* The client's battle script (`game_script/quest/007/GaiUsa201Btl_00724.luab`, Bob's `kawari-questdump search
  GaiUsa201` of 2026-10-30) has scene 1 (the opening cutscene), scene 8 (the closing cutscene, which can be skipped),
  scene 10001 (EVENT_QIB_NOT_TALK, for talking to someone in the battle: Kawari's generic answer), OnSequence001 (the
  objective, no music) and OnSequence002 (the objective as a message). Nothing in it reacts to sequences 3-8: they're
  the director's own. The director plays only 1 and 8.

### Quest battle 56 — Like Mother, Like Daughter (`content/questbattle/56.lua`)

* Quest 440 (ClsCnj005_00440) enters it from Sylphie (scene 11; territory 291, duty 356). Territory 291 is taken to be
  a copy of the South Shroud (retail's spots against the drop-ins'), so its NPCs are layer `QB_ClsCnj005_001` of
  `fst_f1f3`, with retail's layout IDs, levels, HP, positions, display flags and the start spot (33.69, 3.11, 34.99,
  facing 0.795) from Bob's Chronofoil capture b23b91ef (2026-10-26, `--battle 0.29` lost doing nothing, `0.31` won;
  a level 26 conjurer): the target (4250414, base 1682, 2138 HP, never acts: held), three conjurers on your side
  (Wulfiue 4249072, Nolanel 4249073, Joacin 4249074; bases 1688-1690, ClassJob 6, with retail's `appearance`),
  Sylphie standing by (4249177, an **event NPC** in retail's spawns: drop-in event NPCs can be `nonpop` now, and the
  director brings her out with `spawn_bnpc`), the waves (bases 1683-1687) and three elementals that join you
  (bases 1691-1693).
* The flow, by both runs (seconds from the fight starting): sequence 2, the target, the conjurers and three 1683s,
  each on its own conjurer; Sylphie's battle talk 103 and 104 at 5 and 10 s (ENpcResident 1006738, kind 3, no
  portrait), the conjurers' yells 996, 997, 998 at 15, 20, 25 s. Sequence 3 when the target is at 80 % (84 → 78, 37.9
  s in) or at 40 s if it isn't (the lost run, untouched, 40.1 s): a 1685 on Nolanel and a 1684 on Joacin; her 105 5 s
  later and 106 15 s later. Sequence 4 when it's at 65 % after that (69 → 62): the elementals and a second 1684 (on
  Wulfiue), her 107 10 s later; sequence 5 6 s after 4, sequence 6 15 s after 5, a 1687 5.3 s after that and her 108
  10 s after it. In the lost run sequence 4 never came, and a 1686 came 35 s after sequence 3 and again 35 s later.
  Each conjurer has last words as he falls (battle talk 110 Wulfiue, 109 Nolanel, 111 Joacin, under their BNpcNames);
  it goes on without them. The target at 0: sequence 7 and "Duty Complete" at once, then the battle's scene 7
  (0x2001); the quest moves to sequence 4. Your health at 0: sequence 0xFE.
* The conjurers stand where they are, heal whoever of the side (you included) is lowest below 40 % about every 6 s
  (retail's heals were at 11-74 %, median 21-32 %) and fight their own 1683, then the target, then the rest; the
  elementals heal too. The director keeps its own timers beside `Battle:steps` (whose steps run one after another).
* Timelines `QB56*` (bases 1682-1693); action scripts `QB56Add_00440`, `QB56Add_01119`, `QB56Sprite_01118`,
  `QB56Sprite_00313` (their statuses' durations guessed). `questkit battle-sim 56` checks both runs (`56.json`,
  `56-lost.json`): every step within 1 s, and the opening line-up.
* Until 2026-11-01 the first wave (`FIRST_WAVE`) was written the wrong way round (`{ [conjurer] = 1683 }` where
  `arrive` takes `{ [enemy] = conjurer }`): the three conjurers came out a second time, as enemies, and the 1683s never
  did, so six conjurers burnt the target down in 14 s and every wave came at once (Bob's bundle 20261101-221536: "it
  completes almost instantly", "the enemies end up changing sides").
* The client's battle script (`game_script/quest/004/ClsCnj005Btl_00440.luab`, Bob's dump of 2026-10-27) has scenes 1
  (a short wait) and 7 (nothing, the end), OnSequence001/002 (the objective and its message), and scene 10001: a log
  message, EVENT_QIB_NOT_TALK, for talking to someone in the battle. Sylphie's spawn carries the battle as its
  handler (retail's, 0x80060038), so clicking her starts the battle's event: Kawari's content events had no answer to
  a talk, so it would never have ended; a quest battle now plays 10001 for it (`QUEST_BATTLE_SCENE_NOT_TALK`, flags a
  message scene's, unseen on retail) and finishes.

### Quest battle 54 — Trial by Wind (`content/questbattle/54.lua`)

* Quest 91 (ClsCnj002_00091) enters it from the corrupted air (scene 8, YesNoQuestBattle; territory 289, duty 349).
  Territory 289 is a copy of the East Shroud: retail's spots in it are the East Shroud's, a few yalms from where the
  quest's own honeybee swarm comes out, so its NPCs are layer `QB_ClsCnj002_002` of the `fst_f1f2` drop-in (taken
  from the positions, not checked against the game's TerritoryType sheet): the thing you're there to destroy
  (4261180, BNpcBase 1662, BNpcName 1420, level 10, 768 HP), wind sprites (base 1659, level 8, 31 HP), the conjurer
  who comes to help (4248519, base 1661, BNpcName 1419, level 15, 638 HP) and a last arrival (4248516, base 1660,
  BNpcName 1910, level 10, 172 HP); layout IDs, positions, display flags and the start spot (-509.7, 6.58, 39.45,
  facing -3.021) from Bob's Chronofoil capture b23b91ef (2026-10-26, `questkit chronofoil --battle 0.11`, one run,
  won, a level 14 conjurer).
* The flow: sequence 1, the opening scene 1 with 0x2001 (no cutscene, over at once), then the fight (sequence 2) with
  the target and one wind sprite; the target never acts or moves (the script holds it, `hold_bnpc`), the wind sprites
  stay where they appear and cast Aero (969) every 3.1 s. The target's health brings the rest: at 75 % (78 → 71)
  sequence 3 and three more wind sprites, one of them **a second spawn of 4248510's layout ID** while the first
  still stands (`spawn_bnpc` again, its actor ID given enmity with `set_hate`, which takes actor IDs since); at 40 %
  (46 → 39) sequence 4 and the conjurer (Aero every 6 s, the nearest wind sprite, then the target); at 25 %
  (31 → 24) sequence 5 and 4248516 (416 on itself 5 s later: status 57, then 969); his battle talk 107 and 108
  (BNpcName 1419, no portrait) 3 and 8 s after that. The target at 0: sequence 6 and every enemy still standing gone
  with it; a second later "Duty Complete" (60001) and sequence 7, then the battle's scene 7 (0xF8402EFB); the quest
  moves to sequence 5.
* The client's battle script (`game_script/quest/000/ClsCnj002Btl_00091.luab`) has scene 1 (a short wait, no
  cutscene) and 7 (the closing cutscene), and OnSequence001/002 (the objective and its message); the script plays
  those two and nothing else.
* Bob's first run (bundle of 2026-10-27) won it, and the quest stayed at sequence 4, so the battle was offered again:
  QuestBattle row 54's quest isn't quest 91 (the server tried quest 786646), so the win moved nothing. A won battle
  now moves the quest that's being done and names it (QUESTBATTLE0..3 among its parameters) when the sheet's isn't
  (`ZoneConnection::quest_for_quest_battle`). The conjurer came out a Miqo'te in other clothes from his BNpcBase
  (1661); retail's SpawnNpc had a Hyur in Wulfiue's gear, as class 6, so the layer has his `appearance` from the
  capture (the drop-in's recorded ClassJob, weapons, gear and customize), and character data flags 3, as retail's.
* Timelines `WindSprite_1659`, `TrialByWindTarget_1662`, `TrialByWindConjurer_1661`, `TrialByWindAdd_1660`; action
  scripts `Aero_00969` and `TrialByWindAdd_00416`. `questkit battle-sim 54`: every step within 1.3 s.

### Quest battle 45 — Lord of the Inferno (`content/questbattle/45.lua`)

* Quest 343 (ManFst209_00343) enters it from the destination in Eastern Thanalan (EOBJECT0, scene 8; territory 275).
  Territory 275 is taken to be a copy of Eastern Thanalan (145; retail's spots stand on its ground), so its NPCs are
  layer `QB_ManFst209_001` of `wil_w1f3`, from `questkit chronofoil --dropin 275`: four Immortal Flames on your side
  (the lead gladiator 4098749, BNpcBase 963, level 26, 6730 HP; a second gladiator 4098743, 964; a pugilist 4098744,
  965; a thaumaturge 4098745, 966; with retail's `appearance`), the Amalj'aa leader (4098741, 967, 11360 HP), three
  waves of lancers (968), soldiers (969) and javeliniers (970), and the scout (4100860, an event NPC, ENpcResident
  1004668, there from the start). Start spot (-334.77, -12.09, -238.7, facing 2.229) and opening flags (0xF841AEFB,
  scene 1) from Bob's Chronofoil capture b8432613 (2026-10-27, `--battle 0.8`, `0.10`, `0.12` lost, `0.14` won; a
  level 24 conjurer).
* The flow (seconds from the fight starting): sequence 2 with the allies, the leader (on the lead) and the first wave
  (the lancers and two soldiers on the pugilist, two soldiers on the lead); battle talk 202 (the scout, kind 3,
  portrait 73225) at 5 s and 203 (the lead, BNpcName 993, 73226) at 10 s. **Sequence 3 when five of the first wave's
  nine are left** (four down in all four runs), 2 s after the fourth's health reached 0, as its death animation
  ended (the director counts deaths 4 updates late); sequence 4 30 s after it (three runs): the second wave (four
  soldiers on the thaumaturge, a javelinier on you), 204 at once, 205 10 s later. **Sequence 5 as the fourth of the
  second wave's five falls**, at once (all three won runs; until 2026-10-28 it was "when two adds are left", which
  an arcanist's run, Bob's Chronofoil capture cc62ad94, `--battle 0.29`, didn't fit): the third wave (three lancers and three soldiers on the second
  gladiator, a javelinier on you), 206 10 s later, 207 15 s. **55 s after sequence 5 it's won**, whatever is still
  standing (the leader at 84 %, six adds): sequence 7 and, with no "Duty Complete", the battle's scene 7 (0xF8402EFB);
  the quest moves to 3. As the cutscene ends retail sent the player
  on to Southern Thanalan (146, ZoneInit pop range 4104257, at (-56.7, -24.57, -565.88) facing -0.468), by the flame
  sergeant the quest goes to next, not back to Eastern Thanalan (`EXIT_AFTER_WIN`; Bob's bundle of 2026-10-28: he was
  sent back). After the three losses he went back where he had entered. Retail's NPCs fought on through the cutscene
  (the second gladiator fell 0.85 s into it); Kawari's stop (`end_fight`). An ally falling says its last words (the
  pugilist 209, BNpcName 1007, 73229; the thaumaturge 208, 1005, 73227; the second gladiator 210, 994, 73228, even
  once the battle is won, not once it's lost) and the battle goes on. Until 2026-10-28 the script said 210 at the win:
  in the first won run it came 0.85 s after sequence 7 as the second gladiator fell (at 0.6 %), and in Dags' won run
  (Bob's Chronofoil capture c99fe374 of 2026-10-28, a gladiator, `--battle 0.29`), where it lived, not at all. Your
  health at 0: sequence 0xFE (all three losses).
* The allies: the lead on the leader (3 yalms), the others on the adds (nearest), the thaumaturge from 25 yalms;
  Cure (120) on whoever of the side is lowest below 40 % about every 6 s from the lead, the second gladiator and the
  thaumaturge (retail's medians 31-41 %), the pugilist's Second Wind (57) on itself below 35 %.
* The client's battle script (ManFst209Btl_00343) has scenes 1 (the opening cutscene), 7 (the closing one) and 10001
  (the won't-talk message), and OnSequence001/002; the script plays 1 and 7.
* Timelines `QB45*` (bases 963-970); action script `QB45Amaljaa_00490` (the Amalj'aa's 490, potency 100). The
  Flames' 14 and 718 and the Amalj'aa's 426 (on themselves) aren't modelled. `questkit battle-sim 45` checks all five
  runs (`45.json` won, `45-lost-8/10/12.json`, and `45-dags.json`, Dags' won run as a gladiator: sequence 5 at 79.9 s,
  the win 55.1 s after it, the same exit to Southern Thanalan) and `45-arc.json` (the arcanist's, won, the win 55.1 s
  after sequence 5 again): every step within 1.6 s.

### The Company You Keep: battles 46, 47 and 48

The three Grand Companies' battles are one battle with each company's people (the same foes, BNpcBases 1016 and
1020-1023), and their scripts one script with a different head (layouts, lines, start spot), timed against all their
retail runs. Since 2026-10-28 (the Maelstrom's, Bob's Chronofoil capture cc62ad94):

* **Sequence 3**: their leader below half (49 %), **or the first wave all down**, 2 s after the last one's health
  reached 0 (the Maelstrom's run: the leader was still at 60 %). **Sequence 4** and the vanguard 11 s after it
  (11.08, 11.05, 11.06, 9.07 s) when the leader's health brought it, 8 s when the wave did.
* **The vanguard below 70 and 40 %**: sequences 5 and 6. Then **its Drill Cannons** (525) move it on: 2.9 s after it
  begins each one (2.85-2.9 s every time, `onActorCast`), sequence 7, and 8 too if it's below 30 % (27.1, 27.5 %: at
  once; 32.2 %: no, then 17.3 % at the next one). 15 s after 8 sequence 6 again (15.07 s twice), and the next Drill
  Cannons 7. Until then 7 and 8 were marks at 27 % and 6.3 s later, and the second 6-7 a mark at 14 and 8 %: they
  only happened to fit.
* **The win**: 1.5 s after the vanguard's health reached 0 (2.2, 2.05, 0.4 s).

### Quest battle 46 — The Company You Keep (Twin Adder) (`content/questbattle/46.lua`)

* Quest 680 (ManFst302_00680) enters it from the airship crewman in the East Shroud (scene 5) or EVENTRANGE0 (scene
  6), territory 277, ContentFinderCondition 340. Territory 277's Bg is the East Shroud's own (`fst_f1/fld/f1f2`,
  the same as 152: not a guess this time), so its NPCs are layer `QB_ManFst302_001` of `fst_f1f2`, from `questkit
  chronofoil --dropin 277`: three Twin Adders on your side (the lead gladiator 4103768, BNpcBase 1017, level 20, 4956
  HP; a conjurer 4103769, 1018, 1156; an archer 4103770, 1019, 1156; hostile set false), their leader (4103775, 1020,
  level 22, 3204 HP) with two lancers (1021), a thaumaturge (1022) and two archers (1023), then a magitek vanguard
  (4103788, 1016, level 22, 4683 HP) with two more archers. Start spot (51.32, 7.89, 450.57, facing 0) and opening
  flags (0xF841AEFB, scene 1) from Bob's Chronofoil capture b8432613 (2026-10-27, `--battle 0.30`, `0.32` lost,
  `0.34` won; a level 24 conjurer).
* The flow (seconds from the fight starting): sequence 2, every enemy on the lead gladiator (all three runs), battle
  talk 113 (the lead, BNpcName 1001, portrait 73216) at 5 s and 114 (their leader, 996, 73215) at 10 s. **Their leader
  below half** (his health went 50.1 -> 48.7, 50.3 -> 48.7, 50.8 -> 46.7 % as it came, 57.5-90.1 s in): sequence 3
  and 115, 116 5 s later; **11 s after it** sequence 4 and the magitek vanguard with two archers, all on the lead;
  117 7 s after that. The vanguard below 70 and 40 %: sequences 5 and 6, then its Drill Cannons bring 7 and 8, and 15 s
  after 8 sequence 6 again ([above](#the-company-you-keep-battles-46-47-and-48)). Nothing else came with them. **The
  vanguard down**: 2.2 s later (its death animation) sequence 9 and "Duty
  Complete", the battle's scene 9 (0xF8402EF3) 3.6 s after; the quest moves to 255 and the director to 0xFE with its
  last byte 0x80 (`complete_quest_battle(255, false, 9, 0xF8402EF3)`); out back to the East Shroud. The conjurer
  falling says its last words (119, BNpcName 1176, 73217; a lost run) and it goes on. Your health at 0: sequence
  0xFE (both losses).
* The allies: the lead on their leader up close, the conjurer and the archer on the adds (nearest) from about 10
  yalms; the lead and the conjurer heal the side with Cure (120) below 50 %, their leader his own below 35 % (retail's
  median 30 %).
* No client battle script was dumped for it (the scene numbers are the capture's).
* Timelines `QB46*` (bases 1016-1023, from the three runs); action scripts `QB46MagitekVanguard_00525` (Drill Cannons)
  and `_00526` (Cermet Drill), lines from the Action sheet. Flash (14), Rampart (10), Raging Strikes (101), Life Surge
  (83) and 983 aren't modelled. `questkit battle-sim 46` checks all three runs (`46.json` won, `46-lost-30/32.json`).

### Quest battle 47 — The Company You Keep (Immortal Flames) (`content/questbattle/47.lua`)

* Quest 682 (ManWil302_00682) enters it from the airship crewman in Western Thanalan (scene 5) or EVENTRANGE0 (scene
  13), territory 278, ContentFinderCondition 341. Territory 278's Bg is Western Thanalan's own (`wil_w1/fld/w1f1`, the
  same as 140), so its NPCs are layer `QB_ManWil302_001` of `wil_w1f1`, from `questkit chronofoil --dropin 278`: three
  Immortal Flames on your side (the lead gladiator 4105366, BNpcBase 1024, BNpcName 994, level 20, 4956 HP; a
  conjurer 4105365, 1025, 1006, 1156 HP; a thaumaturge 4105364, 1026, 1005, 1156 HP; hostile set false) and the Twin
  Adders' battle's foes, the same BNpcBases (their leader 4105369, 1020, level 22, 3204 HP; two lancers 1021, a
  thaumaturge 1022, two archers 1023; then the magitek vanguard 4105368, 1016, 4683 HP, with two more archers). Start
  spot (172.03, 52.36, -72.12, facing 0.506) and opening flags (0xF841AEFB, scene 1) from Bob's Chronofoil capture
  c99fe374 (2026-10-28, `--battle 0.47`, won; Dags, a level 24 gladiator).
* The flow is battle 46's, step for step (seconds from the fight starting): sequence 2, every enemy on the lead; battle
  talk 112 (the lead, BNpcName 994, portrait 73222) at 5 s and 113 (their leader, 996, 73215) at 10 s; their leader
  below half (50.8 -> 46.8 %, 47.3 s in): sequence 3 and 114, 115 5 s later; 11.05 s after it sequence 4 with the
  vanguard and two archers, 116 7.1 s after that; the vanguard below 70, 40 and 27 %: sequences 5, 6, 7 and 8; 15.2 s
  after 8 sequence 6 (the vanguard was down before the 7 that follows); the vanguard down: 2.0 s later sequence 9 and
  "Duty Complete", the battle's scene 9 (0xF8402EF3) 3.6 s after; the quest moves to 255; out back to Western
  Thanalan, where the crewman is.
* The allies: the lead on their leader up close, the conjurer and the thaumaturge on the adds (nearest) from 7-10
  yalms; the lead and the conjurer heal the side with Cure (120) below 50 % (retail's at 35-55 %), their leader his own
  below 35 % (retail's median 35 %).
* No client battle script was dumped for it (the scene numbers are the capture's). Timelines `QB47*` (bases 1024-1026)
  for the Flames; the foes use battle 46's `QB46*` timelines (the same bases). Flash (14) and Rampart (10) aren't
  modelled. `questkit battle-sim 47` checks the run (`47.json`): every step within 0.7 s.

### Quest battle 48 — The Company You Keep (Maelstrom) (`content/questbattle/48.lua`)

* Quest 681 (ManSea302_00681) enters it from the airship crewman in Lower La Noscea (scene 5) or EVENTRANGE0 (scene
  6, flags 0x2001), territory 279. Territory 279's Bg is Lower La Noscea's own (`sea_s1/fld/s1f2`, the same as 135),
  so its NPCs are layer `QB_ManSea302_001` of `sea_s1f2`, from `questkit chronofoil --dropin 279`: three of the
  Maelstrom on your side (the lead marauder 4105799, BNpcBase 1030, BNpcName 1003, 4956 HP; a conjurer 4105800, 1031;
  an archer 4105801, 1032; hostile set false) and the other two battles' foes (their leader 4105802, the first wave
  4105803-4105807, the vanguard 4105862 with archers 4105863 and 4105864). Start spot (368.26, 75.92, -326.54, facing
  -3.116) from Bob's Chronofoil capture cc62ad94 (2026-10-28, `--battle 0.54`, won; a level 24 arcanist).
* The flow is the other two's ([above](#the-company-you-keep-battles-46-47-and-48)); battle talk 112 from the lead
  (portrait 73219) and 113-116 from their leader. Here the first wave fell before their leader reached half, so
  sequence 3 came from the wave.
* Timelines `QB48LeadMarauder_1030`, `QB48Conjurer_1031` and `QB48Archer_1032`; the lead's Skull Sunder is
  `QuestBattleNpc_00035` (a slashing hit scaled by the timeline). The foes use `QB46*`. No client battle script was
  dumped for it. `questkit battle-sim 48` checks the run (`48.json`).

### Quest battle 16 — Trial by Water (`content/questbattle/16.lua`)

* Quest 92 (ClsCnj003_00092) enters it from the Gods' Quiver bow (scene 17) or EVENTRANGE0 (scene 34) (territory
  234, duty 300). Territory 234 is taken to be a copy of the East Shroud too (retail's spots against the drop-ins'),
  so its NPCs are layer `QB_ClsCnj003_002` of `fst_f1f2`: three Wood Wailer lancers (3905949, 4263914, 4263915;
  base 1423, level 15, 1244 HP) and an archer (3914511, base 1422, 995 HP) on your side; three waves of
  yellowjackets (base 298, level 15, 606 HP) and water sprites (base 1681, level 14, 146 HP). Layout IDs (Sapphire's
  INIT_POP_* too), positions, display flags and the start spot (-51.95, -9.75, 232.86, facing -3.142) from Bob's
  Chronofoil capture b23b91ef (2026-10-26, `--battle 0.18` lost doing nothing, `0.20` won; a level 19 conjurer).
* The flow, the same in both runs: sequence 1 and the opening cutscene (0xF841AFFF), sequence 2 as the fight starts
  with everyone there; 5.1 s in, battle talk 127 (BNpcName 628, no portrait, from no actor) and sequence 3. Each
  yellowjacket goes for its own lancer (the same pairs in both runs: 3905949 gets 3875540, 3905948 and 4263934;
  4263914 gets 3879109, 4263917, 4263935; 4263915 gets 3905947, 4263918, 4263936), and for you once he's down; the
  water sprites come for you (1120, then 1016 round itself). The lancers fight theirs and then help the nearest; the
  archer shoots 3905949's. **The waves come when one enemy is left standing**, not by time: 30.4 and 49.1 s in for
  the second (sequence 4, three yellowjackets and a sprite), 72.5 and 108.7 s for the third (sequence 5, three and two
  sprites), each with the archer's line (128, 129, BNpcName 621) 5 s later. Each lancer yells once as his health
  drops to 43 % (NpcYell 967 for 4263914, 966 for the others, half a second after the hit; 43.0 % yelled, 43.2 %
  didn't). All down: sequence 6, a second later "Duty Complete" and sequence 7, then scene 7 (0xF8402FFF); the
  quest moves to sequence 7. Lost when your health reaches 0 (sequence 0xFE); two lancers fell in the lost run and
  it went on.
* The client's battle script (`game_script/quest/000/ClsCnj003Btl_00092.luab`) has scene 1 (the opening cutscene,
  CUT_SCENE_01) and 7 (the closing one, CUT_SCENE_02), and OnSequence001/002; the script plays those two only.
* The lancers (ClassJob 4) and the archer (5) have their `appearance` from the capture too, and character data flags 2.
* Timelines `QB16Lancer_1423`, `QB16Archer_1422`, `QB16Yellowjacket_298`, `QB16WaterSprite_1681`; action scripts
  `QB16Yellowjacket_00321`, `QB16WaterSprite_01016`, `QB16WaterSprite_01120`. `questkit battle-sim 16` checks both
  runs (`16.json` won, `16-lost.json`): every step within 0.6 s.

### Quest battle 44 — Into a Copper Hell (`content/questbattle/44.lua`)

* Quest 660 (ManFst205_00660) starts it with `player:join_quest_battle(QUESTBATTLE0, TERRITORYTYPE0)` (44, territory
  274; ContentFinderCondition 338). Territory 274 is taken to be a copy of Ul'dah - Steps of Nald (130): the player's
  spot (37.01, 4.0, -137.54, facing 2.879) and the three adventurers stand on its ground (y 4.0, by the Quicksand,
  where the quest's Momodi is), so they're layer `QB_ManFst205_001` of a new `wil_w1t1` drop-in appending
  `bg/ffxiv/wil_w1/twn/w1t1/level/planmap.lgb` (a guess at Steps of Nald's LGB; not checked against the game's
  files): the pugilist (4094987, BNpcBase 960, level 11, 1844 HP), the gladiator (4094990, 961, level 10, 288 HP) and
  the thaumaturge (4094992, 962, level 10, 134 HP), layout IDs, positions and display flags from the capture (Sapphire
  has the same layout IDs and no script).
* Bob's Chronofoil capture of 2026-10-25 (`4777fd0f`, `questkit chronofoil --battle 0.1/0.3/0.5/0.7`, duty 338): three
  lost, one won, as a level 21 conjurer. Sequence 1 and the opening cutscene (scene 1, 0xF841AEFB), all three there
  from the start; sequence 2 as the fight starts, the pugilist coming for you; its lines (battle talk under BNpcName
  991, portrait 73230): 204 5.1 s in, 205 below 65 %, 206 below 50 %; below 35 % sequence 3 and 207, 5 s later
  sequence 4 and the other two come (before that they fought only once hit: AC 106 state 0 and SetBattle on them);
  208 below 20 %. The marks held in all four runs (65: 67.0 -> 61.5, 68.8 -> 59.4, 65.2 -> 59.8, 70.0 -> 64.5; 35:
  38.0 -> 32.6, 35.0 -> 29.6, 38.0 -> 32.8, 40.1 -> 33.8). The pugilist heals itself (57) at 33-46 %.
* Won (all three down): 2 s after the last one's health reached 0, sequence 5 and "Duty Complete" (60001), then the
  battle's scene 5 (a cutscene, 0xF8402EFB, 76 s); as it ended, UpdateQuest put quest 660 at **sequence 5** and the
  director's sequence went to 0xFE with its last data byte (9) at 0x80. The script does it with
  `complete_quest_battle(5, false, 5, 0xF8402EFB)`, as the other battles move their quest; the quest's script
  doesn't set the sequence itself. Lost (your health at 0): sequence 0xFE at once and out 5 s later.
* Timelines `IntoACopperHell*_<base>.json` (rotations from the four runs' medians); the old kits' 10, 55 and 57 that
  these NPCs use have NPC-only scripts (`QuestBattleNpc_000xx.lua`). `questkit battle-sim 44` (the won run, and
  `44-dags.json`, Dags' won run as a gladiator, Bob's capture c99fe374 visit 0.17): every step within 1.2 s. In Dags'
  run the pugilist stayed at 21.5 % from 52.5 s to 75.4 s (he was on the other two), and 208 came as it went below
  20 %, so that fixture holds an NPC's health between samples (`"npc_health": "held"`) rather than drawing it straight.

### Quest battle 38 — Duty, Honor, Country (`content/questbattle/38.lua`)

* Territory 271, a copy of Central Thanalan (layer `QB_ManWil007_001` of the `wil_w1` drop-in, 39 NPCs): Papashan
  (4087433, level 26, 5128 HP), Owyne (4087434, 17, 3690) and two Sultansworn elites (4087459/60, 15, 765) with you
  against Garibald (4087437, 20, 3799), three bowmen (271 HP) and three fistfighters (190); nine background pairs (26400
  HP each, display flags 0x40208) fight each other; the player starts at (247.74, -17.58, -131.33) facing 1.351. From
  Bob's Chronofoil capture of 2026-10-18, three runs (`questkit chronofoil --battle 0.36`, `0.38` lost as Papashan and
  Owyne fell, `0.40` won).
* Sequence 2 at the start, Papashan 149 at 5 s and Owyne 151 at 10 s. Garibald at 70 %: sequence 3, six more half a
  second later, Papashan 155 8 s after the sequence. Sequence 4 and Garibald's 157 at 30 %, or at 40 % once at most one
  other enemy stands (a guess that fits the three runs: 29.9 % with six standing, 36.5 % as the last-but-one fell, never
  at 50 %). At about 27 % he casts Void Call (867) on himself (retail's has no damage; it goes by his health: 0.6–0.7 s
  after he passed 27 % in both runs, 5.3 and 9.3 s after sequence 4); a second after it lands, sequence 5, his 158, and
  the blanga it called (after you); Owyne 156 5 s later; Papashan 150 at Garibald's 10 %. The blanga's Terror Eye (740,
  a 6-yalm circle where you stand) comes 16.3–16.9 s after it appears and then every 14.4 s (the script casts it),
  hitting you for about 33 and the allies by you for about 60.
* Bob's 2026-10-20 runs had sequence 4, Void Call and the blanga 10 s in: the script took Garibald's missing health on
  the first update (he's spawned after it) for 0 %; it now waits for his health, and battle-sim leaves NPCs spawned
  outside `onUpdate` out of the next update's health, as the server does, so it catches that.
* Papashan or Owyne falling loses it (at their 0 HP: sequence 0xFE and their line, 160 or 161); the elite 4087459
  falling only says 162.
* Everyone down (the blanga last): sequence 6, everyone else removed, the director's scene 6 (0xF8402EFB), then a
  loading screen to (258.39, -19.72, -129.58, facing 1.288). Sequence 7: a lesser gargoyle (after you) and the masked
  mage (passive until hit), the mage 165 at 5 s; sequence 8 at 22 s, 166 5 s later; the gargoyle at 50 % 168, at 30 %
  sequence 9 and Thancred (4087577, level 50), sequence 10 and his 169 10 s later, the mage 167 5 s after; the mage at
  40 % 170, Thancred 171 5 s later; the mage down: 2 s later sequence 11, scene 11 (0x2001), the quest moves to
  sequence 3. `questkit battle-sim 38`: every step within two seconds of retail.
* Who goes after whom, the same in every run: Garibald after Papashan, the bowmen after Owyne, the fistfighters
  4087449/452 after the elite 4087459 and 4087451 after 4087460, the second wave's fistfighters 504 → 460 and 502 → 459,
  its bowmen after Owyne, its two casters after Papashan; Papashan stays on Garibald, Owyne takes the bowmen, the elites
  the fistfighters. Papashan, Owyne and the elite 4087459 Cure whichever of the four is below 70 % (themselves too, never
  you), each about every 6 s (191 Cures in three runs); the spellweaver Cures its side. The gargoyle's Corrupted Tail
  comes 20.6 s after it appears, a second before sequence 8. Damage and heals are the capture's (`recorded_amounts`, 20 new timelines; hitboxes from Bob's Recorder
  export of the same runs).

### Quest battle 39 — Oh Captain, My Captain (`content/questbattle/39.lua`)

* Territory 273, a copy of Western Thanalan (the same Bg as 140, so its NPCs are layer `QB_SubWil088_001` of the
  `wil_w1f1` drop-in, `nonpop`): Baldewyn beside you (4093947, level 15, 701 HP, a gladiator), Fufulupa (4093955,
  level 15, 1403 HP, a lancer), a thaumaturge (4093957, level 15, 382 HP) and two Brass Blades (4093961, 4093962,
  level 14, 175 HP). Layout IDs, levels, HP, positions, display flags and the start spot (-238.43, 15.2, -270.35,
  facing 3.098) come from Bob's Chronofoil capture of 2026-10-18 (`questkit chronofoil --battle 0.23`, `0.25`, `0.27`,
  duty 337: lost, lost, won).
* Sequence 1 before the opening cutscene, 2 when the fight starts; Fufulupa's battle talk 102 (BNpcName 1381, portrait
  0x11E27) at 5 s, Baldewyn's 103 (1378, 0x11E26) at 10 s; Fufulupa at 70 %: sequence 3 and 104; below 45 % (45.5 %
  and 45.7 % didn't trigger it): sequence 4 and 105; 10.2 s later (a timer: his health then was 31 %, 30 % and 25 % in
  the three runs) sequence 5, half a second after he uses Gut Rip (477, Critical Skill) on himself; Baldewyn's 106
  3.1 s later; Heartstopper (866) at you 6.1 s after sequence 5 and every 6 s after (crits: about 58 on you, 110 on
  Baldewyn). Everyone but Baldewyn down: 2 s later sequence 6, "Duty Complete", scene 6 (0xF8402EFB); the quest moves
  to 255. `questkit battle-sim 39`: every step within a second of retail in all three runs.
* **Losing:** Baldewyn falling is a loss (both lost runs): his talk 101 and sequence 0xFE at once, out about 6 s later.
  The battle's fixtures include the two lost runs (`battles/39-lost-*.json`, which `battle-sim` checks too).
* As on retail: Fufulupa and the thaumaturge go after you, the Brass Blades after Baldewyn; Baldewyn takes the
  thaumaturge, then the Brass Blades, then Fufulupa, and casts Cure (about 65) on you (47–70 %) and himself (9–50 %).
  The hits are the capture's (`recorded_amounts`, timelines `BaldewynFourYalms_953`, `FufulupaTheUnbending_954`,
  `SerBaronVonQuiveronIVEsquire_955`, `BrassBlade_956`).

### Quest battle 35 — Lurkers in the Grotto (`content/questbattle/35.lua`)

* **A third run** (Bob's capture 0cafbf61 of 2026-11-17, `--battle 0.7`: a Marauder, won in 79 s;
  `battles/35-0cafbf61.json`) showed the boss's health every second or two (the October runs': every 6 to 10 s) and
  corrected what the waves and lines go by:
  * the waves at the boss's **70 %** and **40 %** (72.2 % 1.6 s before sequence 3, 69.0 % 1.1 s after; 40.4 % 0.3 s
    before sequence 4), not 65 and 41;
  * the ally's **84 comes 22 s after sequence 3** (22.07 and 22.06 s in the two won runs), **86 as the boss falls to
    15 %** (in the moment a hit took it to 13.3 %), **87 13 s after 86** (the October run; the Marauder's boss was
    down 7.3 s after 86 and 87 never came). They were read as the player's health (below 80, 40 and 15 %): the
    Marauder was at 97 % at 84 and 83 % at 86. 87's clock is from one run.
  * `battles/35.json` (October, won) allows 4 s now: its sparse health can't place 70 % and 40 % closer.

* Territory 252, a copy of Middle La Noscea (retail's positions in it are Middle La Noscea's, where the quest's stone
  monument stands, so its NPCs are layer `QB_ManSea005_001` of the `sea_s1f1` drop-in, `nonpop`; that 252 loads that
  drop-in, i.e. has Middle La Noscea's Bg, is assumed until a run shows it): the ally beside you (4083622, level 50,
  1372 HP, a conjurer), the boss (4083604, level 12, 6196 HP) and three waves of two (4083606/07 and 4083610/11, level
  5, 56 HP; 4083608/09, level 6, 75 HP). Layout IDs, levels, HP, positions, display flags (0x40003) and the start spot
  (-58.21, 25.26, -135.32, facing 0.122) come from Bob's Chronofoil capture of 2026-10-21 (`questkit chronofoil
  --battle 0.7` and `0.9`, duty 332: lost, won).
* Sequence 1 before the opening cutscene, 2 when the fight starts; the ally's battle talk 82 (BNpcName 1374, portrait
  73187) at 10 s; the boss at 65 % (it went 73.5 % → 63.0 % around then; Kawari's first guess, 75 %, came 6 s early in
  the simulation): sequence 3, the first wave and 83 seven seconds later; at 41 % (45.5 % → 37.2 %): sequence 4 and
  the second wave; 10 s later (a timer, both runs): sequence 5, the third wave and 85. The ally's 84, 86 and 87 come
  as the player's health drops below 80 %, 40 % and 15 % (86 came 0.5 s and 4.1 s after the player fell below 40 % in
  the two runs, so its fixture allows 4.5 s). Everyone down: 2 s later sequence 6, "Duty Complete", scene 6 (0x2001);
  the quest moves to 2 with UI8BH = 1 (ITEM0). Losing (the player down): 0xFE, out 6 s later.
* As on retail: the boss fights the ally the whole time and the waves go after you; the ally goes to the boss (which
  hardly moves: at most 4.1 yalms on retail) and stays on it, then takes the adds, casting Stone, Aero, Stone II and Aero II from about 5 yalms and Cure on you
  (17–48 %, every 12–20 s). The hits are the capture's (`recorded_amounts`, timelines `QB35Ally_904`, `QB35Boss_902`,
  `QB35Add_903`, `QB35Add_905`). `questkit battle-sim 35`: every step within 1 s of the won run but 86.
* First run in Kawari (Bob's 2026-10-21 bundle): with the ally told to stay within 3 yalms of you (retail's figure,
  because Bob stood by the boss there), it stayed by Bob casting from the start, the boss walked over to it and
  everyone piled onto him. The ally now goes to the boss.

### Quest battle 36 — Feint and Strike (`content/questbattle/36.lua`)

* Territory 280, taken to be a copy of Western La Noscea (retail's positions are Western La Noscea's), so its 31 NPCs
  are layer `QB_ManSea007_001` of the `sea_s1f4` drop-in, with retail's layout IDs, levels, HP, positions and display
  flags (the five background pairs are 0x4020B). The player starts at (667.83, 8.27, 524.17), facing -2.74. Bob's
  Chronofoil capture of 2026-10-21, four runs (`questkit chronofoil --battle 0.27`, `0.29`, `0.31`, the third lost as
  he fell, and `0.33`, won; territory 280, duty 334). It's Duty, Honor, Country with Limsa Lominsa's numbers.
* First half: the leader (4102995) holds the boss (4102991) and Cures his side below 70 %; the marauder takes the
  archers, the two elites the pugilists (an elite falling only says its line, 152 or 153); five pairs fight each other
  further off. Talks 144 and 145 at 5 and 10 s; the boss at 70 %: sequence 3 and six more (two archers, two
  pugilists, a conjurer that Cures its side, a thaumaturge), talk 147 8 s later; at 30 % (or 40 % with two others
  left) sequence 4 and 148; at 35 % after that Void Call (867) on itself, 4 s later sequence 5, 149 and the blanga
  (Terror Eye, 740, 16.2 s after it appears, then every 15 s); 146 5 s after; at 10 % the marauder's 154.
* The boss's health at 0: 7.8 s later (its death 2 s after, then 5.8 s) sequence 6, everyone leaves and the director's
  cutscene plays (scene 6, 0xF8402EFB); then retail sends you through a loading screen to (658.91, 9.56, 489.72)
  (`warp_players`), sequence 7, the gargoyle and the masked mage (passive until hit), talk 156 at 5 s, sequence 8 at
  22 s and 157 5 s later; the gargoyle at 50 % 159, at 25 % sequence 9 and the level-50 conjurer ally (4103188), 10 s
  later sequence 10 and 160, 158 5 s after; the mage at 40 % 161, 162 3 s later; the mage down: at once sequence 11,
  "Duty Complete", scene 11 (0x2001), the quest moves to 3. Your falling loses it.
* Timelines `QB36*_<base>.json`, with retail's recorded amounts. `questkit battle-sim 36` (the won run, NPC health held
  between hits): every step within 2 s.

### The Ultimate Weapon's last battle (`content/questbattle/5061.lua`)

* InstanceContent 5061 (the quest's QUESTBATTLE0, like Cape Westwind's 5060: a solo duty, director 0x800313C5),
  territory 1052, duty 867. Drop-in `territory_1052.json` (layer `QB_5061`: the boss, the orbs, the ally, the four
  of base 14697, the four of base 14699 and the helper, with retail's layout IDs, HP and flags). Two retail runs:
  Connor's Chronofoil capture af05916c (2026-11-09, visit 0.14) and Bob's 9ba7d981 (2026-11-17, visit 0.22; 0.20
  was left after 29 s).
* **One clock from the pull.** The two runs' boss casts, helper casts and spots, orbs, talks and yells were the same
  to within half a second for 527 s, and both ended as his health reached 0 at 528 and 527 s. So the script is that
  clock: his timeline (`QB5061Boss_14643.json`: 46 points, the first part from the pull, the second from talk 33704)
  and the script's tables, generated from Connor's run (78 helper casts with their spots, seven moves, five waves of
  orbs, four casts of the four of base 14697, 13 talks and 5 yells). The pull is his taking the fight up (he had the
  player 5.4 s before the first hit landed in one run).
* **Round him**: helpers (base 9020) cast where the director puts them, 29335 where the player stands, and each 29329
  **leaves lightning** where it landed (since 2026-11-28; Bob's mark "even simple floor attacks are not being
  displayed like Dark Thunder": Kawari had nothing there, and a 29330 from all seven spots at 7.7 s). Retail, both
  times in each of Bob's three runs (9ba7d981, 6320ae56, 50e72631): seven SpawnObjects of EObj 2012984 4.7-4.9 s after
  the casts began (flags byte 5, radius 1, the helpers' facing, the director their handler, second arguments
  0x00500003 to 0x00560003 by spot), gone together 19.6 s after the casts began the first time and 24.6 the second
  (ActorControl 106 `[7]` from each, DeleteObject 3.1-3.4 s later). The one a player walked into (50e72631: 3.6 yalms
  from it in their last position before, 4.4 in the one before that; 29330's sheet reach is 4) went alone: its 106
  `[7]`, a helper put on its spot using 29330 on them (744), DeleteObject 3.3 s later (`lightningComes`,
  `lightningSprung`, `lightningLeaves`); nine or eight orbs (base 14644) come five times, cast
  29333 7.7 s later and go after 22.5 s; the four of base 14697 come out on one of two sets of four spots of the
  arena's edge (19.5 yalms out, at random: A, A, B, B in one run, B, B, B, A in the other) to cast 29762; his 29336
  takes him away and SnapNextMove brings him out 1.8 s later where his next cast begins.
* **As retail's, since 2026-11-27** (Bob's 9ba7d981): the orbs fall 5.05 s after their cast begins (ActorControl 14
  and 2 `[2]`, no Defeated log) and fade 8.0 s later (39), and those casting as he falls have the cast stopped and fall
  then (15 `[540, 1, 29333, 1]`); the four of base 14697 go into battle with no target as they're put out (0 `[1, 1]`,
  4 `[1]`, SetTarget 0) and out of it 2.04 s after their going timeline (0 `[0, 1, 1]`, 4 `[0]`, SetTarget 0), all 28
  times; the four of base 14699 still standing at the middle's end go as the Porta Decumana's corners do (47 at
  221.86, FadeOut 607 at 222.30, gone at 223.68; one felled goes as the fallen); his 29336 and 29780 land at no one
  (`cast_aims.json`'s `none`).
* **The middle** (176 to 316 s) is the director's: he can't be targeted; four of base 14699 tethered to the player
  (ActorControl 35) while a gauge climbs (the director's 0x8000000C `[61, n]` to 10000 in 35.7 s); a helper's 29788
  (Attract 68, status 1614), then its 29565 for 9999999, which **fells the player**; 36 s later the ally's 29344
  (kind 50 and status 3123, which **doubles their maximum HP**: PlayerStats 2377 to 4754, `modifiers::MAX_HP`,
  `effect::refresh_max_hp`), and 13.5 s after that the player is up, whole; the second part begins at 312.7.
  **The player through it** (since 2026-11-28, the same in Bob's three runs to a tenth of a second; his marks
  "lahabrea cutscene broken not displaying at all how it should", "warrior of light not displayed at all how they was
  in retail", "damage being heard, and seen being taken taken during the scene", "chain vfx still showing around me
  unlike retail": in his run the 29565 was a Lua error, `combat.md` "Damage past 65535", so they never fell, kept the
  chains and were up for a scene made for someone lying down): ActorControlSelf 263 `[1]` with 2999 at 221.3 and 240
  `[0]` at 228.2; ActionTimeline 8548 on them at 246.95, the chains' status 1614 off at 247.3, status 2526 (6196) at
  248.0; the 29565 at 251.9 (their statuses after: 2999 and the permanent ones); status 2397 (116) from 271.9 to
  300.7; **up at 301.75** (log message 9344 `[1]`, status 418 for 6 s, ActorControl 1529 `[77]`, status 2056 with
  parameter 396, which Kawari gave with the 29344); 2999 off and 263 `[0]` at 312.3. The director's log messages
  10079 (43.2 and 164.45 s) and 10080 (191.77 and 204.3 s) are on the clock too. The boss's 29753, 29754, 29787 and
  29343 carry retail's effects (their own number as a combo's; 29754 kind 73 first), which were empty. For it the
  director has `hold_wipe(held)` (every player down isn't a party wipe meanwhile) and `revive_players()` (the fallen
  get up where they lie with full HP and MP, no loading screen): `LuaDirectorTask::HoldWipe` and `RevivePlayers`,
  `Instance::wipe_held`.
* **Bob's run of 2026-11-28 against retail's, packet for packet** (the first 166 s; `canon.py` in the session, each
  packet reduced to who sent it and what it carried, matched within 0.75 s). Fixed from it: every boss action's
  closing effect (`combat.md`, "An NPC's action closes with its own number"); 29340's and 29341's status 3122 as
  retail's (`0E E2 EC 01` and `02`, first, parameter 1 and 2; Kawari's parameter was 226, the first of those bytes),
  and not once 3123 is on the player; the four of base 14697 take the player as their target as they come out and
  no one 1.0 s after their weapons go (`aim_bnpc(statue, 0)` named a helper, whose layout ID is 0; `aim_bnpc` takes
  a player's actor ID now); the orbs come at 52.1 and 103.8 s and cast 7.85 s later. **Measured and not yet
  matched**: retail's NpcYell and DirectorPopupMessage come from the player's own actor with no speaker in the
  popup's first eight bytes (Kawari's from the boss, naming him); retail's helpers (base 9020) spawn as BattleNpc
  subkind 11 owned by the boss (Kawari's: 5, no owner) and are put on their spot 0.1 s before each cast (78 of 78;
  Kawari's in the same tick); the director's clock is its half-second update, so everything on it lands up to half
  a second off; the second part (312 s on) hasn't been played here yet, so it has only the simulator's check.
* **Bob's run of 2026-11-29** (thirteen marks; 1300 s from the pull against retail's 457 to 528), each against his
  three retail runs:
  * *"the lil cutscene here does not have lahabrea where he should"*, *"I was getting attacked during it"*: retail's
    boss stands at (-704, 466.7) facing the middle from 168.8 s and does nothing of his own until 315.9 (no ActorMove
    but his turning, no auto-attack, no target). Kawari's walked after the player from 175.8, auto-attacked them
    eleven times through the scene and, as they got up, began the opening cast again (a `from_pull` timeline starts
    over when its owner comes back into a fight). He's held through the middle now (`hold_bnpc`), let go at 312.7
    with his attacks held to 315.9, where he takes the player as his target (`engage_bnpc`, which takes a player's
    actor ID now).
  * The ally's 29344 landed as its closing effect alone: an action on someone at 0 HP keeps nothing but a raise's
    offer. `effects:for_the_fallen()` says the action is for them; so 3123 came, and the doubled HP with it.
  * *"check the damage during this for boosted effects"*: **3123 is two and a half times the damage dealt** too
    (its effect's first byte is 150, its second 100): the player's hits after it against before, by action, in the
    three runs, the highest of each 2.41 to 2.57 times the highest before (2.49 or 2.50 for 9 of 14 actions). What
    the boss did to them didn't change (auto-attacks 151 before, 152 after). `modifiers::DAMAGE_DEALT`.
  * **No role status**: retail's players had a quest battle's role status from their first status list here (1264,
    1041, 1265), and Kawari's none, because this battle is an InstanceContent and begins as a duty does
    (`Instance::quest_solo_duty`; Cape Westwind's the same). Given at its commence now, the Echo after a loss with
    it. With it and 3123 a healer does 3.25 times what Bob's did after the middle.
  * Bob's own numbers there: Stone II 260 (247-272) before and after against retail's White Mage's 473 and 1179.
    Besides the two statuses, his character's stats in the battle were lower than retail's (Mind 315, HP 2455,
    Determination 262 against 371, 3015, 278; outside it 367, 2996, 270): both are synced to level 50 and item level
    60 (ContentFinderCondition 867's, the same as the Porta Decumana's 830). **The sync is right; the gear is the
    difference** (Bob's list of 2026-11-29: the five Cleric's pieces, item level 90; an HQ Jade Crook, 45; and
    accessories of item level 5, 5, 17, 18 and 37). Level 51 to 50 takes his base Mind from 233 to 231; the cap takes
    the Cleric's set's 117 Mind to 69; the crook's 10 and the accessories' 5 are under it: 231 + 69 + 15 = 315.
    Retail's player was at the cap in every slot (233 + 138). His weapon damage is 50 against a capped weapon's 66.
    By the damage formula (`combat.md`) that is 141/162 for the attack power, 1024/1031 for the Determination and
    73/89 for the weapon: 0.71 of retail's, so Stone II 338 with the role status where retail's did 473, and 845 with
    3123 where retail's did 1179. His 260 without either status is the formula's 260.
  * *"the second phase ... he's just attacking without reason"*, *"it's taking longer then retail"*: his casts to
    520.6 s were retail's to the half second; past that the script had nothing, and retail's fights were over by then.
    Retail's own second part goes round: the casts from 493.7 s are those from 328.1 s again (165.6 s on for the first
    four, 163.5 for the next two). The stretch from 357.1 to 520.6 s comes again every 163.5 s (`loop`;
    `restart_timeline` takes the seconds into the anchor's points to begin from).
  * *"Check if lahabrea's attacks have all the expected effects"*: the helper's 29758 had no knockback (retail's
    `1F 00 00 00 00 00 6A 00`, Knockback row 106, both times in each run). The rest carry retail's effects since
    2026-11-28.
  * *"see if the outside ring aoe of the arena gives any effects"*: nothing to read. No retail player was ever more
    than 14.77 to 14.79 yalms from the middle (three runs, 1956 position updates), the same figure in each, as if
    walled there; none took a status or a hit that wasn't a cast's.
  * *"compare MP usage"*, *"the regen of ... Lucid Dreaming"*: Stone II costs 200 in both; Lucid Dreaming gives 550
    a tick for seven ticks in both (ActorControl 23 `[0, 11, 550]`). The tick in battle is 247 on retail and 242
    here (the Piety that goes with the lower stats above). Retail sends MP only with the 3 s tick (the cast's cost
    and the tick's gain in one UpdateHpMpTp); Kawari sends one at each cast as well.
  * *"the ending cutscene couldn't be more wrong"*: retail's scene 4 carries two parameters, `[0, 165]`, and is over
    in 1.0 to 1.1 s; Kawari sent none and the client played 20.7 s of something else. With them it's a GameComplete
    event with no argument, as retail's (`FINISH_SCENE_PARAMS`). The opening scene's eleventh parameter is retail's
    0x00040008 too (`director::QUEST_SOLO_DUTY_OPTIONS`; 0 before).
  * *"check the phase here now vs retail ... the waking sands"*: neither retail nor Kawari spawns an NPC there (no
    SpawnNpc in either retail visit); the client draws them from the quests it knows are done. The scenes and their
    order are retail's (30, the three of handlers 0x20012, 0x20013 and 0x20011, 36). Retail finished quest 524 with
    4522 (FinishQuest `0C 02 01 01` after 4522's); Kawari didn't, and does now (`mark_quest_completed`). Not
    matched: retail's UpdateQuest for 4522 has 0x38 in its seventh byte from the battle's end on and its FinishQuest
    `38 00 E7 00` after the two flags (Kawari's: zeros).
* His health at 0: untargetable, his cast cancelled (ActorControl 537), the map effect off, scene 4 (0x0C002001) in
  a GameComplete event, the quest to sequence 7 and out to the Waking Sands at (-11.07, 0.01, 0.07).
* Timelines `QB5061Boss_14643`, `QB5061Orb_14644`, `QB5061Ally_14645`, `QB5061Statue_14697`, `QB5061Shade_14699`,
  and the helper's amounts in `Helper_9020`; 33 action scripts (`QB5061Boss_*`, `QB5061Helper_*`, `QB5061Orb_29333`,
  `QB5061Statue_29762`, `QB5061Ally_29344`). `questkit battle-sim 5061`: four runs (66, 66, 48 and 58 events), each
  within 2 s.
* **The fourth run** (Bob's 6320ae56, 2026-11-18, a Paladin; his health at 0 at 500 s, before the last wave of
  orbs) is on the same clock. New from it and Kawari Witness: the helpers' **29756 come as two sets of twelve 4.0 s
  apart**, the diagonals and the cross; the diagonals came first the first time in all four runs, and the second
  time (440 s) the cross came first in this one: either at random there (`cross_first`; the fixture's `random`
  says which). **29788 is an Attract** (effect kind 32, row 68: the player drawn to the middle), not a knockback, and
  its status 1614 has no timer (param 6174). 29338's and 29339's statuses (661, 662) have no timer either: the
  server takes them off, as the script's durations already did. The player's fall in the middle, as Witness saw it:
  ActorControlSelf 511 `[1]` and 512 as they fell, the director's 0x80000001 `[1]` 4.8 s later.
* Not known (see the script's header): what happens past 527 s; what the gauge counts and whether felling the four
  changes anything; what the controls, commands and statuses
  do; the damage of what never hit anyone.

### Quest battle 82 — the Summoner's level 50 quest's (`content/questbattle/82.lua`)

* Territory 326, whose level isn't known: a drop-in of its own (`territory_326.json`, layer `QB_82`), four NPCs with
  retail's layout IDs, levels, HP, spots, gear and flags (Bob's Chronofoil capture a75e1390 of 2026-11-17,
  `--battle 0.4`, ContentFinderCondition 375: one run, won in 132 s, a Summoner of 50). Primal Burdens (1096) leads into it; retail sent no log line of the quest's at the win. The player starts at (479.62, -0.87, -794.01), facing 1.119; the opening scene 1 is
  0xF841AEFB.
* A master (4302960, 11391 HP, which never moves and goes for the ally) and its creature (4302979, 12945 HP, for
  you) against you and an ally (4302956, 13592 HP: Stone II and Aero on the master, Cure on you at 39 to 55 %).
  Sequence 2, the master's 103 at 5.0 s and the ally's 104 at 10.0. **The creature at 80 %**: sequence 3, 105 5.1 s
  later; **at 50 %**: sequence 4 and 106, the master's 1348 on its creature 1.1 s later (a 4.2 s cast: it took all
  the creature's health and filled the master's), and 6.5 s after the sequence, sequence 5 with the creature fading
  out (607); talks 107, 108, 109 at 7.1, 15.1 and 20.1 s. Each of the two came 1.7 to 1.8 s after the health had
  passed the mark (`HEALTH_NOTICED_AFTER`).
* Alone, the master casts 1349 at you (5.1 s after sequence 5, then every 28.8 s: 1319 and 1543) and 1163 on itself
  (13.7 s after, then every 28.9 s), which brings an add (4328234, level 48, 714 HP, Fire III on you) 4.5 s after
  the cast begins: the script's, each on its own clock. The master's health at 0: at once sequence 6 and "Duty
  Complete", scene 6 (0xF8402EFB) 3.1 s later; the quest moves to 4.
* Timelines `QB82Master_2218`, `QB82Creature_2219` (1295, script `QB82Creature_01295`), `QB82Ally_2220`,
  `QB82Add_2236`; scripts `QB82Master_01348` (does nothing itself: the script takes the creature away, and the
  master's health isn't restored) and `QB82Master_01349`. `questkit battle-sim 82`: every step within 0.4 s.

### Quest battle 69 — the Paladin's level 50 quest's (`content/questbattle/69.lua`)

* Territory 313, whose level isn't known, so it has a drop-in of its own (`territory_313.json`, layer `QB_69`): 17
  NPCs with retail's layout IDs, levels, HP, spots, gear and flags (Bob's Chronofoil captures 36c7d119 of 2026-11-17,
  `--battle 0.1`, ContentFinderCondition 362: one run, won in 324 s, a Paladin of 50; and b98a60bc, `--battle 0.4`:
  the first 97 s of a run the client crashed in). Keeping the Oath (1060) leads into it, and its win gives the
  quest's LogMessage 3616 (`QUEST_LOG`). The player starts at (-766.28, 225.27, 26.3), facing -0.784; the opening scene 1 is 0xF841AEFB.
* **Three parts**, the two allies (BNpcNames 1421 and 1808, bases 1558 and 1557, level 50) a new NPC in each.
  1. An ogre (4293477, 14576 HP) and an eye (4293479) against you and the allies. Sequence 2; talks 100 and 101 at
     3.0 and 8.1 s (both runs). The ogre's Defeated: sequence 3, talks 102 to 104 at 3.1, 8.1 and 13.1 s, and at
     18.1 s sequence 4 and scene 4 (0xF8412FFF): the allies fade and their second NPCs stand nearby; the scene over,
     a loading screen to (-768.71, 224.08, 33.80) (`warp_players`), sequence 5 and an event object (EObj 2002296,
     layout 4293747, state 1) 124 yalms west.
  2. The walk. The second NPCs wander off and never fight. **The object used** (the director's event action 6, 2.0
     s, `onObjectTalk` and `onEventActionCast`): sequence 6 and scene 6 (0xF8412FFF) with the allies' third NPCs
     and a helper (4323575, base 2201, 4400 HP) at the object; sequence 7 and scene 7 (0x2001), which the client
     ended 17.1 s on, with talks 105 to 107 at 3.1, 9.1 and 15.1 s; then sequence 8 and the master (4293553, 11650
     HP) half a second later; 5.0 s on sequence 9, talk 108 and its Star Map (1116) at the helper; 7.4 s later
     sequence 10: the helper and the object fade (607) and the fight is on. Talks 109 and 110 at 6.1 and 11.1 s.
  3. 13.1 s after sequence 10, sequence 11 and five adds (two of base 1560, three of 1562), talks 111 to 113 at
     3.0, 7.0 and 12.1 s. **The master at 60 %**: sequence 12 (with the hit that took it to 59.6 %), a grimoire
     (4293997, 4660 HP, which does nothing) and a vyraal (4293999) 0.4 s later, another vyraal 24.8 s after the
     first, talks 114 to 116 at 10.1, 15.1 and 20.1 s; 50.4 s after sequence 12, sequence 13. The master's
     Defeated: sequence 14, "Duty Complete", scene 14 (0xF8402EFB); the quest moves to 255.
* Read from one run, so guesses: that 60 % brings the grimoire (the adds' falling fits less well: the sequence came
  before the last one's Defeated); that sequence 13 is a clock; that a vyraal comes every 24.8 s while the grimoire
  stands (the third was only seen 9 s late, as Bob came back into sight of it, and no fourth came: the first ally
  had left the grimoire for the master by then, so it's taken to have fallen); where the second NPCs wander. Used
  again before the helper goes, the object plays its bar and nothing more (retail's, once).
* Timelines `QB69Ally1_1558`, `QB69Ally2_1557`, `QB69Ogre_1559` (618, script `QB69Ogre_00618`), `QB69Eye_1564`,
  `QB69Executioner_1560`, `QB69Assassin_1562`, `QB69Master_1561` (1116, `QB69Master_01116`), `QB69Vyraal_2228`
  (414, 415), `QB69Grimoire_2229`; the allies' Cures are the director's (the first on itself at 45-53 %, the second
  on the first at 49-68 %). `questkit battle-sim 69` (both runs, NPC health held between hits): every step within
  2 s; the fixture's object talks, the allies' and vyraals' spawn times and the grimoire's fall were set by hand
  (its `notes`).

### Quest battle 25 — Axe in the Stone (`content/questbattle/25.lua`)

* Territory 262, taken to be a copy of Lower La Noscea (as 249 is), layer `QB_ClsExc050_001` of the `sea_s1f2`
  drop-in: 18 NPCs with retail's layout IDs, levels, HP, spots, gear and flags. From Bob's Chronofoil captures 0cafbf61 of
  2026-11-17 (a Marauder of 8, won in 110 s) and e0ec7ded of 2026-12-27 (a Marauder of 5, won in 141 s); ContentFinderCondition
  328. **Two runs, both won.** A conjurer (4107368, base 713, level 35, 1220 HP) is beside you from the start, a marauder
  (4107369, base 715, level 40, 1601 HP) from the third wave; eleven small megalocrabs (714, level 5, 65 HP) go for you,
  five big ones (957, level 15, 797 HP) for the allies.
* **The flow** is the script's header: the 2nd, 5th and 10th enemy defeated bring the waves, everyone down wins ([when enemies
  count as down](#when-enemies-count-as-down).) The second run is what showed those rules: the first alone had been read as
  two, four and eight small ones, which came 2.3 s late in it, and the win 3.7.
* **Whom the conjurer goes for** (her SetTargets, the same rule both runs): whoever came first, in the order retail spawned
  them, big or small, but the last big one from the moment it comes. **The marauder**: 4107434, then 4107435, 4107437 and
  the last small one. He uses Defiance as he sets off, 4.9 s after he came.
* **What they use** (timelines `QB25Conjurer_713`, `QB25Marauder_715`, `QB25Megalocrab_714`, `QB25Megalocrab_957`): she casts
  one of Stone II, Stone and Aero at random, and Cure when you're under 65 % (`heals_below`); he has six in a ring; the big
  ones' 567. Their waits are retail's, one drawn each time ([`gaps`](combat.md#class-rotations-serverrotationrs)).
* **Checked** with `questkit battle-sim 25` against both runs (`25.json`, `25-e0ec7ded.json`): 25 events each, within 0.2 s;
  `npc-audit 262` clean. Tests `RogueJoined`. Not settled: [known
  issues](known-issues.md#the-rogue-the-first-hunts-and-axe-in-the-stone-again-2026-12-27-unplayed).

### Quest battle 24 — Victory in Peril (`content/questbattle/24.lua`)

* The watcher stands there since 2026-11-14 (event NPC 4103652, ENpcBase 1002702, at (247.35, 14.16, 611.86),
  retail's spawn at the start of both runs; in layer `QB_SubSea117_001`, brought out in `onSetup`): found by
  `battle-sim`'s line-up check. Not played.

* Territory 249, taken to be a copy of Lower La Noscea, so its NPCs are layer `QB_SubSea117_001` of the `sea_s1f2`
  drop-in (15 NPCs, display flags 0x40000); the player starts at (165.01, 14.1, 676.28), facing -2.727. Bob's
  Chronofoil capture of 2026-10-21, two runs (`--battle 0.20`, lost as he fell, and `0.22`, won; territory 249, duty
  313).
* The boss (3970651) and four corsairs stand by. Each of the first three parts starts when you come close, at
  retail's distances (Bob's capture, both runs: the player's positions are in the capture, the NPCs' in the runs,
  on one clock): the first pair when you're within 26 yalms of the nearer (or hurt one): sequence 3, they come at you
  (the won run: sequence 3 as you came within 25.6, the first arrow 1.3 s later; the lost run: the first arrow as you
  came within 22–27, sequence 3 4 s after it). The second pair, once the first is down, when you're within 26.7 yalms
  of the nearer (its conjurer both times): sequence 4 came 0.1–0.2 s after you were 26.6 and 25.4 yalms from it and
  not at 26.9–28.2, though 4.2 and 5.3 s after the first pair fell, so it's the distance; they don't notice you on
  their own until then. The cutscene, once those two are down, when you're within 15 yalms of the boss: sequence 5
  came 0.1–0.2 s after you were 13.8 and 14.4 yalms from it and not at 15.7–16.4 (Bob's X 26.1, Y 33.7, about 15 from
  it); the client then stops you where you stand, 13.1–13.3 off. (Two earlier readings of these had the player's
  clock 7.3 s off the NPCs' and gave a 9 s wait, which Bob's third run of 2026-10-22 showed wrong.) Sequence 5 brings
  the cutscene (scene 5, 0xF8402EFB) and the allied marauder and conjurer (Cure below 55 %), held back (`holdBack`)
  until it ends. Nothing fights during it (retail: the boss's first blow is 1 s after sequence 6): the boss is
  unaware until then, as it would otherwise take on the allies appearing 13 yalms from it (Bob's bundle of
  2026-10-22: it fought the marauder through the cutscene, reached 55 % and turned on him). After it sequence 6, the allies released, the boss on the marauder, three more corsairs and talks 105–108 every 5 s; the boss
  at 55 %: sequence 7, five more (after the marauder), the boss on you, 8 at 4.5 s and 109–111; at 25 %: 9 and 112,
  10 5.5 s later, 115, 113, 114. Its health at 0: the fight ends at once (`end_fight`; retail: the allies sheathed
  and left battle, and so did you, in the same packets as its death; the won run had no adds left, Bob's run of
  2026-10-22 had two archers who went on to kill the allied conjurer and shoot him through the closing scene); 2 s
  later sequence 11, "Duty Complete" (scene 11, 0xF8402FFF) and
  114 if not said yet; the quest moves to 4. The corsair conjurers Cure their side: on retail 81–86 HP each, 5.5–7.7 s
  apart, below about 50 % (34 Cures in the two runs). The one in the second pair (4167379) only ever Cured itself and
  the archer beside it, never the first pair, so only those two are its targets; the third (3970673) Cures the boss
  and the adds.
* What everyone does to whom is retail's (`recorded_amounts`): the archers' 11–12, the boss's 12 and Heavy Swing's 19
  on you, the conjurers' Stone 18 and Aero 7 with its damage over time 2–7 a tick (the tick is scaled as the hit is:
  it was 26–28, Bob's "ghost damage"), the third wave's Fire 32 every 3 s (the thaumaturges never cast it before:
  [Class rotations](combat.md#class-rotations-serverrotationrs)), Fast Blade 39 and True Thrust 38 on the allied
  marauder. Not done: the boss's Fracture, Brutal Swing, Bloodbath, Foresight, Overpower and Barbaric Surge, the
  thaumaturges' Groundburst and Spinning Kick, the marauder's Shield Bash (1–12 uses a run each; no action scripts).
* Timelines `QB24*_<base>.json`. `questkit battle-sim 24` (the won run, NPC health held, retail's positions): every
  step within 0.7 s, sequences 3–5 within 0.5 s. Against the lost run (not a fixture) sequences 4 and 5 are within
  0.3 s and sequence 3 5.5 s early (see above).

### Quest battle 29 — Just Deserts (`content/questbattle/29.lua`)

* **The golem's breath has to land** (Bob's Chronofoil capture 0cafbf61 of 2026-11-17, `--battle 0.29`: a Marauder,
  won in 60 s; `battles/29-0cafbf61.json`). He stepped out of the Sand Breath after the first line (its ActionEffect
  had no targets) and retail went from sequence 4 straight to 7 at 45 %: no sequence 5, no second line (83), no
  sequence 6. In the October run it hit, and sequence 5 came 1.3 s after the action; in Spirithold Broken True Grit
  hit and its sequence 4 came 1.08 s after (the capture of 2026-10-14, read again). The three golem scripts (15, 18,
  29) had the sequence and the line on a clock after the first line; now `onActionLanded` queues them (the first
  breath that lands: the sequence an update later, the line and the next sequence 5 s on). The fixtures of 15, 18 and
  29 have a `landed` list for it (18's and 29's October captures aren't at hand: theirs is put in from the sequence
  it brought, which their `source` says).

* Territory 272, taken to be a copy of Middle La Noscea as 252 is (retail's positions are Middle La Noscea's), so the
  clay golem is layer `QB_SubSea057_001` of the `sea_s1f1` drop-in: layout 4082418, base 549, level 10, 844 HP, display
  flags 0x40000, at retail's spot; the player starts at (-25.52, 10.87, -439.72), facing 2.49. Bob's Chronofoil capture
  of 2026-10-21 (`questkit chronofoil --battle 0.11`, territory 272, duty 333, won; he was an arcanist, so his
  carbuncle, BNpcBase 13498, is in it too). The golem's timeline is Spirithold Broken's (`ClayGolem_549`).
* Way Down in the Hole's fight with Limsa Lominsa's lines (battle talk 82, 83, 84 under BNpcName 750, no portrait):
  sequence 2 at the start, 3 five seconds later with NpcYell 122; at 70 % talk 82 and sequence 4, Sand Breath 3.2 s
  later, sequence 5 8 s after 4, talk 83 and sequence 6 5 s after that; below 45 % sequence 7, then a second later
  NpcYell 123 and Plaincracker, every 16.3 s from then on (Ul'dah's started at 30 %); below 30 % sequence 8, Sand
  Breath 2 s later and Plaincracker 6.4 s after it, then every 16.3 s again; below 15 % talk 84 and sequence 9; its
  health at 0: 2 s later sequence 10, "Duty Complete", scene 10 (0xF8402EFB) and out; the quest moves to 5.
* `questkit battle-sim 29`: every step within 2 s. Bob stopped attacking twice for about 50 s, so the golem sat at
  30.1 % for 55 s; interpolating its health between hits put sequence 8 53 s early, so this fixture holds the health
  between hits (`"npc_health": "held"`, see [questkit](questkit.md#battle-sim)).

### Quest battle 6 — Violators Will Be Shot (`content/questbattle/6.lua`)

* The Archers' level 15 quest's (68), built from Bob's Chronofoil capture 18cc0a29 of 2026-12-09 (`--battle 0.27`,
  lost, and `0.29`, won; an archer at 15) and the client's own layer in its LGB. Territory 228 is a copy of the North
  Shroud (its level is `fst_f1/f1f4`), so the fifteen NPCs are layer `QB_ClsArc003_001` of the `fst_f1f4` drop-in (the
  client's layer of that name holds the walls, lines and the event range): layout IDs, levels, HP, links, flags,
  positions and facing retail's; the ally (4246724, BNpcBase 1454, level 18) rides in on Mount 12 and keeps his gear
  (`appearance`). The player starts at (288.02, -11.62, 53.59) facing -2.963; the opening scene is 1 with 0x2001.
* Eight enemies (BNpcBases 1426 and 1427, level 12, 218 HP) are out from the start and take the player on as they
  come close or are shot (`passive`). The boss (3818956, BNpcBase 1451, level 16, 1204 HP) and five more come out as
  the player comes within 2 yalms of (302.45, 45.85), where both runs had them (see the known issues); the player in
  the client's event range by the camp (layout 4246562, a turned box): sequence 3 and the ally 0.5 s later; 5.5 s
  after sequence 3, sequence 5 (retail never sent 4) and the boss's group pulled at once, two of them (4246638,
  4246568) on the ally; the ally's battle talk 94 (BNpcName 517, no portrait) 6.5 s after that and 95 5 s later. The
  boss's health at 0: sequence 8, "Duty Complete" and scene 8 (0x2001) at once; the quest moves to 5. Nothing else
  needs to fall (every one of the first eight was up in the won run).
* Timelines `ClsArc003Enemy_1426`, `_1427`, `ClsArc003Boss_1451` (no auto-attack: Stone, Aero and 1016 from up to 20
  yalms), `ClsArc003Ally_1454` (the Lancer's actions), with retail's amounts; action 423 (status 8 for 30 s on one
  of their own) is `actions/004/QB6Enemy_00423.lua`. `battles/6.json` (won) and `6-lost.json`: every step within
  1.3 s. The enemies' NpcYells 942 and 943, one each as most of them take the fight up, aren't said (`unscripted`).

### Quest battle 18 — Way Down in the Hole (`content/questbattle/18.lua`)

* Territory 248, a copy of Central Thanalan (layer `QB_SubWil066_001` of the `wil_w1` drop-in): the clay golem
  (3872242, level 10, 844 HP, at retail's spot), the player starting at (-224.76, -31.75, 111.42), facing -0.537.
  Bob's Chronofoil capture of 2026-10-18 (`questkit chronofoil --battle 0.11`, territory 248, duty 312).
* Spirithold Broken's fight (quest battle 15) with Ul'dah's numbers: sequence 1 and the opening cutscene; 2 at the
  start, 3 three seconds later with the golem's NpcYell 122; at 70% the masked mage's battle talk 95 (BNpcName 750, no
  portrait) and sequence 4, Sand Breath (445) 2.4 s later, sequence 5, then talk 96 and sequence 6; below 45% (it went
  45.5% -> 41.4%) sequence 7, NpcYell 123 and Plaincracker (482); at 30% sequence 8, Sand Breath, then Plaincracker
  every 16.3 s; at 15% talk 97 and sequence 9; dead: 2 s later (since 2026-12-09, below) sequence 10, "Duty
  Complete", scene 10 (0xF8402EFB) and out; the quest moves to sequence 5. `questkit battle-sim 18`: every step within
  two seconds of retail.
* **"Duty Complete" 2 s after the last enemy falls** (2026-12-09): retail's win came 2.0 to 2.1 s after the deciding
  death in every capture of quest battles 11, 14, 15 and 37 (Bob's c0a12d38 of 2026-10-14 and 18cc0a29 of
  2026-12-09, among others), and battle-sim had 11, 14, 15, 18 and 37 1.7 to 2.1 s early in each of their runs: their
  scripts now wait 4 updates (`WON_DELAY_UPDATES`, or a delay on `WON_STEPS`' first step). The other battles' scripts
  already did, or win on something else.

### Quest battle 37 — Underneath the Sultantree (`content/questbattle/37.lua`)

* Territory 270, a copy of Central Thanalan (the same LGBs as 141, so its NPCs are a layer of the `wil_w1` drop-in:
  `QB_ManWil005_001`, `nonpop`). The blanga (4077147, level 12, 13608 HP), the handsome stranger beside you (4077150,
  level 50, 2589 HP, a gladiator) and three pairs of lesser blangas (level 4, 44 HP): layout IDs, levels, HP,
  positions, links and display flags from Bob's Chronofoil session of 2026-10-17 (`questkit chronofoil --battle 4.4`,
  the battle in territory 270, duty 335), and the start spot (198.3, 14.24, 538.25, facing -1.24) from its
  SpawnPlayer. Sapphire's script has the same layout IDs, two waves (70 % and 40 %) and guessed HP.
* Sequence 1 before the opening cutscene, 2 the moment the fight starts (0.1 s after scene 60000). The stranger's
  battle talk (BNpcName 1377, portrait 0x11DCD): 114 five seconds in; at the blanga's 70 % sequence 3 and two lesser
  blangas, 115 seven seconds later, 116 five after and 117 thirteen after that (25 s after sequence 3); at 40 %
  sequence 4 and two more, 118 ten seconds later; 15 s after sequence 4, sequence 5 and the last two; 119 at 10 %. Everything
  down: 2 s later (since 2026-12-09) sequence 6, scene 6 (0x2001), the quest moves to sequence 2. `questkit
  battle-sim 37`: every step within two seconds of retail.
* As on retail: the stranger stays on the blanga the whole time and it on him; the lesser blangas go after you; once
  the blanga is down he kills the lesser blangas one after another, and he casts Cure (120) on you when you're low
  (retail: once, at 42 %; Kawari below 50 %, at most every 15 s).
* A second run (Bob's Chronofoil capture of 2026-10-18, `questkit chronofoil --battle 0.9`, a level 6 gladiator)
  agreed on the layout IDs, levels, HP and timings, and settled two things: 117 is a timer (+25.1 s after sequence 3
  in both runs; the first pair was still alive in the second, so it isn't "the pair went down"), and the pairs come
  at the blanga's health (the hit before sequence 5 took it from 24.8 % to 22.7 %; both runs were also 15 s after the
  second pair, which follows from the stranger's steady damage). The third run (Bob's capture ec09c9e2, 2026-12-09, a
  level 7 thaumaturge; `battles/37-ec09c9e2.json`) settled the third pair the other way: sequence 4 at 38.8 %, and
  sequence 5 15.1 s later with the blanga at 28.7 %, so the last pair is a timer after the second (the script went
  by 23 % until then, 4.4 s late against that run).
* Damage from the capture's hits (`recorded_amounts`): the stranger's auto-attack 212.8, Fast Blade 241.8, Savage
  Blade 300.2, Rage of Halone 165, Spirits Within 425; the lesser blangas' 3.9 on the player. The blanga missed the
  stranger 25 times in 46 (its Bloody Claw 3 in 6), against Kawari's fixed 8 %, so its amounts are per swing,
  misses included (15.3 and 21.8), to wear him down as much as retail did (to about 74 %). On retail the stranger
  dealt about 13000 of the blanga's 13608.
* Rotations from the capture: the stranger's (pace 5.6 s; Savage Blade only after Fast Blade, as all four times;
  Rage of Halone on its own, which needed the combo rule in [Combat](combat.md#class-rotations-serverrotationrs)),
  the blanga's Bloody Claw every 7.9 s.
* The quest (`ManWil005_00550`): ACTOR1 offers it with scene 2; retail plays the aftermath
  (scene 5, flags 0xF8402FFF) on EventStart type 15 when the player is back in Central Thanalan.

### Quest battle 11 — Chasing Shadows (`content/questbattle/11.lua`)

* On the battle framework. Yda (DPS by class) plays the tank: the boss, then what's left, highest HP first; she goes in
  first and Papalymo follows 2 s later. Papalymo (DPS, with some support): the adds (oldest first) from 10 yalms,
  staying within 15 yalms of Yda and you (a guess until a recording shows it), Cure on you below 80 %.
* Yda (3802271) and Papalymo (3802272) fight beside you. Yda goes for the boss and stays on it; Papalymo takes the adds
  (oldest first) and casts at 10 yalms. Adds start with some enmity on their ally (`STARTING_ENMITY = 300`) that the
  player can pull away; each new ally order outweighs the last (`ALLY_ENMITY = 10000`).
* Waves arrive as the boss drops to 75 % and 45 %, and 15 s after that (Sapphire's layout IDs; Sapphire has 50 % for
  the second, but the capture shows it at 45 %: the boss went from 45.8 % to 43.7 % as it came). The third went by
  25 % until 2026-12-09: Bob's capture 06fceab1 (a lancer) had the boss at 36.4 % then, and all three captures had it
  15.0 to 15.1 s after the second.
* Yda: Pugilist rotation (Bootshine, True Strike, Snap Punch, 3 s apart). Papalymo: Thunder (refreshed as it runs out),
  Fire and Blizzard, and **Cure on the player below 80 %** at most every 4 s, saying nothing: retail's one heal (Bob's
  capture c0a12d38, read again 2026-12-09) was on a conjurer at 77 % with no line, and 18cc0a29's archer, never below
  85 %, wasn't healed. It was below 50 % with a line in `/say` until 2026-12-09.
* Director sequence as on retail: 1 before the opening cutscene, 2 the moment the fight starts (scene 60000; the
  Recorder's "8.5 s" was from entering the zone), 3–5 with each wave, 6 on winning.
* Battle talk with retail's text IDs (Bob's Chronofoil capture, 2026-10-14): Papalymo 126 and Yda 130 5 s after the
  fight starts, Yda 131 and Papalymo 127 10 s after the first wave, each pair 5 s apart, Papalymo 128 as the boss
  drops to 10 % (both captures: 8.9 % on the sample after 11 %, and 9.9 %; it went by the last wave's falling until
  2026-12-09, which came 4.7 and 6 s before it in the two); Papalymo's BNpcName here is 1376 (portrait 0x11DCC), Yda's
  1375 (0x11DC4). Closing scene 6 (0x2001).
* **The elm's Acorn Armageddon** (863: Heavy, status 14, on up to two, no damage) is the only skill any of them uses
  on retail (everyone else auto-attacks: both captures, every action read): 6 s after the last wave arrives (5.7 and
  6.7 s) and every 17.5 s after (17.4, 17.5), on Yda, catching whoever stands by her (Yda and Papalymo each time). The
  script does it (`bind_in`); the elm's timeline (`FrenziedElm_548`) had it every 30 s from the start until
  2026-12-09. **Yda and Papalymo shout**, each as it first lands on them (`onActionLandedOnNpcs`): Papalymo's NpcYell
  118 and Yda's 117, 2 s after (retail: Papalymo 1.3 and 3.2 s, Yda 2.8, 2.0 and 1.6 s; in 06fceab1 it only ever
  caught Yda, and Papalymo never shouted; in 18cc0a29 the first 863 had landed on no one). They came 7 s after the
  last wave before, where the first capture's first 863 happened to land.
* Losing: sequence `0xFE`, out after 6 s. Winning moves the quest to sequence 2, 2 s after the boss falls.
* Checked against three captures (`battles/11-c0a12d38.json`, `11-18cc0a29.json`, `11-06fceab1.json`, with the
  shouts) and the first (`11.json`): every step within 2 s. Also 15, 18 and 37 against Bob's captures 06fceab1 and
  01779132 (`15-06fceab1.json`, `18-01779132.json`, `37-01779132.json`), unchanged.

### Quest battle 15 — Spirithold Broken (`content/questbattle/15.lua`)

* The clay golem (layout 3869528, level 10, 844 HP) with auto-attacks, **True Grit** (120° cone, Blind) and
  **Plaincracker** (circle around it).
* Timed from a retail recording and Bob's Chronofoil capture (2026-10-14): sequence 1 before the opening cutscene,
  the rumble and sequence 2 the moment the fight starts (it was 10 s later, timed from entering the zone), the masked
  mage's lines (battle talk 152, 153 and 154, BNpcName 750, no speaker actor or portrait) and sequences 3–8 through the
  fight, "Duty Complete" the moment the golem falls (sequence 9), then the battle's scene 9, a cutscene (0xF8402EFB)
  with two more lines the client plays itself, and out when it ends (`complete_quest_battle(4, false, 9,
  0xF8402EFB)`). The phases come at the golem's 70 %, 45 % and 15 %, as the capture shows (`questkit battle-sim 15`);
  Sapphire's 65 % and 30 % came 7 and 16 s late against it. "Duty Complete" comes 2 s after it falls (2.05 and 2.09 s).
* **When its first breath never lands** (Bob's capture 18cc0a29 of 2026-12-09, an archer out of its reach; `battles/
  15-18cc0a29.json`): no sequences 4 and 5 and no second line, as Just Deserts (29) showed, and at 45 % (43 %) retail
  went straight to sequence 7: no sequence 6, no rumble; True Grit 0.5 s and Plaincracker 7.7 s after it. The script
  queues the phase's `unlanded` steps then. Also checked against the first capture read again
  (`15-c0a12d38.json`, with the rumble).
* Winning moves the quest to sequence 4; re-entering the Central Shroud plays the aftermath (scene 23).

### Quest battle 14 — Leia's Legacy (`content/questbattle/14.lua`)

* Layer `QB_SubFst055_001`: Janremi (2319770, level 15, 1212 HP), two hedge knights with swords (2319771, 2319773,
  level 14, 190 HP) and one who casts (2319772, level 15, 127 HP); Kuplu Kopo (4097283, level 15, 1116 HP) fights
  beside you. All from the recording (positions, levels, HP, the start position).
* Sequence 1 before the opening cutscene, 2 when the fight starts; Janremi's lines and sequences 3 and 4 at 70 % and
  40 %, and sequence 5 10 s after sequence 4 (Kuplu answers 10 s and 3 s later); from then on Janremi uses Heartstopper
  every 6 s. All down: 2 s later sequence 6, finish scene 6, the quest moves to sequence 4. Sequence 5 is a timer
  (2026-12-09): Bob's capture 18cc0a29 (an archer, `battles/14-18cc0a29.json`) had Janremi at 37.8 % then, 10.2 s
  after sequence 4, as the first capture's (10.2 s); it went by 25 % until then.
* As on retail: Janremi goes after the player, the three hedge knights after Kuplu, Kuplu after the casting knight
  first, then the others. Kuplu Cures the player below 50 % and himself below 50 %; the casting knight Cures the
  others below 75 %.
* Every hit and heal is the recording's (`recorded_amounts`): the knights' auto-attack on Kuplu 15.4, the caster's
  Aero 6 and Cure 87, Kuplu's Stone 20.7 and Cure 95, Janremi on the player 17.5 (auto), 29 (True Thrust), 81
  (Heartstopper). On retail Kuplu went from 1116 to about 450 HP before healing himself.
* Timelines: `JanremiBlackheart_152`, `HedgeKnight_153`/`_154`, `KupluKopo_932`; skill rates fitted to the recorded
  use counts.

### Quest battle 12 — To Guard a Guardian (`content/questbattle/12.lua`)

* Layer `QB_ManFst007_001` (35 NPCs). First half: Galfrid (4089300), Miraudont (4089305) and two guards (3854581,
  3854582) with you against Quzal Huatotl (4089289, level 20, 5782 HP) and six Ixali; guards and Ixali with far too
  much health (191400 / 79750) fighting each other in the background: five fights, as the layer groups them
  (`INIT_NOTAR_P_POP_<n>ST_..` for the guard, `INIT_NOTAR_POP_<n>ST_..` for its Ixali). The two sincallers fight a guard
  each, the six melee Ixali the other three guards in pairs. The Recorder bears it out: each of three guards took 112
  hits on retail (two Ixali), each of the other two 26 (one sincaller casting), and every guard and Ixal kept fighting
  the whole time. Pairing them by hand had left an Ixal 47 yalms from its guard, with two Ixali and a guard standing
  idle. The first six down bring six more (sequence 3); Quzal at 34 % (sequence 4), and at about 27 % he casts Void
  Call (2.7 s): a second after it lands, sequence 5 and the blanga it called. Which Ixali come first and which second
  is confirmed by the capture (below).
* Everyone down: sequence 6, everyone else is removed and the director's cutscene plays (scene 6). After it (sequence
  7) a lesser gargoyle and the masked mage; sequence 8 22 s later; the gargoyle at 25 % brings Yda and Papalymo
  (sequence 9, 10 s later 10); the mage below 42 % says one more line (the capture, `questkit battle-sim 12`). The
  mage down: 2 s later (its death animation, as retail waits) sequence 11, finish scene 11, the quest moves to
  sequence 3.
* As on retail: Quzal goes after Galfrid, the lostwings after Miraudont, the slowbeaks after the two guards (3803267
  the bow, 3803268 the lance), both sincallers after Galfrid at first; the blanga and the gargoyle after the player.
  The masked mage stands by, spawned not hostile, until someone hits it (34 s after it appeared, on retail), then
  goes after them, and turns on Yda when she arrives; Bob remembers it also coming once the gargoyle is down, so that
  starts it too. The gargoyle stands by the mage at the tree until the player has loaded in after the cutscene (it set
  off half a second after ZoneIn, 4.8 s after appearing), then comes straight for them. Galfrid and Yda take the boss;
  Miraudont and the guards clear the adds first and only then turn on Quzal; Papalymo takes the gargoyle first and then
  the mage.
* The sincallers stay back by the tree behind Quzal, unlike a player healer: from where they appear (18 yalms behind
  him) they settle about 15 yalms behind him, 1.6 yalms apart, and cast from 12-26 yalms. Their range alone (19) keeps
  them there; keeping them near Quzal had sent both to the same spot, inside each other.
* The player starts facing -0.636 (retail's SpawnPlayer); it was 1.88, nearly the opposite way. Leia's Legacy (-1.288,
  was -0.36), Chasing Shadows and Spirithold Broken (start spots about 1 and 3 yalms off) are retail's now too.
* The background guards and Ixali are scenery: retail spawns them with display flags 0x208 (no health bar, can't be
  targeted) where the fighters have 0x001, and without CharacterData flag 0x1. The drop-in's battle NPCs take a
  `display_flags` now, and those 13 have retail's.
* **Checked against Bob's Chronofoil capture of the same run** (2026-10-16, `questkit chronofoil --battle 41.6`, see
  [questkit](questkit.md#chronofoil)). The raw packets say what the Recorder couldn't: which layout IDs arrived when
  (SpawnNpc), every NPC's target as it changed (retail sends ActorControlTarget SetTarget for NPCs too), the enemy
  list, and the HP at each moment. All 20 timed steps and 20 battle talk lines were within half a second of the
  script. What changed: sequence 4 at 34 % (Quzal went 34.8 → 33.4 % as it came; a third would never have fired), Void
  Call at about 27 % instead of with sequence 4, and sequence 5 when Void Call lands rather than at 25 % (Quzal was
  already at 23 %); the second wave's two slowbeaks swapped; the second sincaller starts on Galfrid; the mage passive
  until hit; Papalymo on the adds first and his Cure on you below 70 % (retail's came at 67 %). One run can't tell
  whether Void Call goes by Quzal's health (26.2 % when it began) or by time (11.8 s after sequence 4).
* Healing, by the Recorder's count of each one's Cures: the bow (9) and Miraudont (9) Cure the two guards for about 60
  and Galfrid (3) for about 200, never themselves or the player; the sincallers (12, about 88) heal Quzal; Papalymo
  heals the player once, big (660). The ~100 Cures on the guards and on the player in the recording were the player's
  own (Bob is a conjurer); an earlier version gave them to Miraudont and let everyone heal themselves, so allies and
  Quzal were healed about three times as often as on retail (111 NPC Cures in one run against 35).
* Every hit and heal between them is the recording's (`recorded_amounts`, 23 timelines): e.g. Galfrid's auto-attack
  76 and Quick Nock 94 on Quzal, the slowbeaks' 24 / True Thrust 42 on the guards (who dropped to about 10 % on
  retail before being healed back), Yda's 180 and Papalymo's Blizzard 770 on the mage.
* **After the cutscene** retail sends the player through a loading screen into the second half: PrepareZoning to the
  same territory (warp type 1, character hidden), ActorSetPos 1.5 s later (-299.54, 20.99, 161.21, facing -0.64),
  then ZoneIn when the client has finished zoning. The cutscene's flags leave the client waiting for it, so without
  it the second half played behind an endless loading screen (2026-10-16 bundle). The director's `warp_players(x, y,
  z, rotation)` does it now.
* Every battle talk line is retail's text ID, speaker and portrait, at the recorded times (the header of the script
  has the table).

### The Arcanist and Summoner battles (2026-11-12): 50-53, 79-81

Bob's Kawari Recorder export of 2026-11-12 has a won run of each (81 a lost one before it), with the clients' battle
scripts he extracted that day (`ClsAcn100Btl_00456` …: the opening scene, the objective, the closing scene; nothing
in them reacts to the sequences). Each battle's NPCs are a drop-in layer named after its quest's script, made from
the run's SpawnNpcs (levels, HP, positions, display and character data flags, humanoids' looks; `QB_ClsAcn100_001` of
sea_s1f1 and so on), every kind's timeline from what it did (`QB50*` … `QB81*`), and its battle talk from the run's
DirectorPopupMessages (text, BNpcName, portrait). `questkit battle-sim 50 51 52 53 79 80 81` matches every event of
each run within 0.5 s or so. The pattern they share: K'lyhia, Thubyrgeim and Urianger cast Summon II (1307, 5.7 s)
early on and their carbuncle comes 7.3 s after the cast began (the director's `onActorCast`); talks come at whole
5-second steps from the sequence that brings them.

### Quest battle 50 — Tactical Planning (`content/questbattle/50.lua`)

* Quest 456 (ClsAcn100_00456) enters it (K'lyhia, scene 4; territory 285, Middle La Noscea's level). K'lyhia
  (4255768, base 2048) on your side, later her Topaz Carbuncle (4255788, 2049); goblin picaroons (2047) and traders
  (2046) in three waves.
* Sequence 2: three picaroons; talks 86 and 87 at 5 and 10 s. **Two of them down**: sequence 3 and the second wave (a
  trader, two picaroons); talks 88 and 89 4.6 and 5.1 s later, **sequence 4 10.4 s after sequence 3** (on time, not
  on a death). **Both of the second wave's picaroons down**: sequence 5, talk 92, the third wave 0.6 s later (a trader,
  a picaroon), talks 90, 93, 91, 94 0.8-10 s after, **sequence 6 15.1 s after sequence 5**. Everything down: "Duty
  Complete" and sequence 7 2 s later, scene 7 (0xF8402EFB); the quest to sequence 5.
* K'lyhia never attacks (her timeline has no auto-attack, only Summon II at 6.7 s and 26.1 s after); the traders only
  toss bombs (405, 6.4 s after they come, then every 11 s, 69-85 on K'lyhia and her carbuncle).

### Quest battle 51 — Over the Rails (`content/questbattle/51.lua`)

* Quest 458 (ClsAcn150_00458) enters it (the landing boat; territory 286, the Morningstar, level ocn_o1/evt/o1e2,
  whose drop-in `ocn_o1e2_planmap.json` was new). On your side K'lyhia (4256134, 2055), Geissfryn (4256136, 2053, a
  conjurer) and Aersthota (4256137, 2054, a marauder); against you three boatswains and four falmadairs on deck and
  the navigator above (4256168, 2052), who waits until hit (`passive`).
* Sequence 2; talks 99 and 100 at 3.1 and 8.1 s. **Six of the first seven down**: sequence 3, the second wave 0.7 s
  later (two gunners, two falmadairs), talk 103 15.1 s after. **The navigator down**: sequence 4, the third wave
  (two falmadairs, a gromet). Everything down: "Duty Complete" 1 s later (sequence 5), scene 5; the quest to 255.
  Geissfryn's Cure and K'lyhia's Physick go to Aersthota, who takes most of the hits.

### Quest battle 52 — Pincer Maneuver (`content/questbattle/52.lua`)

* Quest 459 (ClsAcn200_00459) enters it (territory 287, Lower La Noscea's level). Thubyrgeim (4256744, 2061) on your
  side with his carbuncle; Aersthota and Geissfryn (2064, 2063) come from behind the mercenaries 15 s in; three waves
  of mercenaries, the second wave's Mamool Ja curing the others below 40 %. Talks from Thubyrgeim and the Qiqirn
  trader (an event NPC, kind 3).
* **Three of the first five down**: sequence 3, the second wave (8); talks 5.1, 15.1, 20.1 s after. **Six of the
  second wave down**: sequence 4, the third (7); talks likewise. **All down**: sequence 5, K'lyhia's grimoire (EObj
  2002521) 0.7 s later and talk 107. **Picking it up** (the director's object talk, a 2 s bar, 31): sequence 6,
  ActorControl 607 on it, "You obtain K'lyhia's grimoire!" (LogMessage 3223), gone 1.5 s later; "Duty Complete" and
  sequence 7 5 s after sequence 6, scene 7; the quest to 255. Its fixture holds the pickup (`object_talks`).

### Quest battle 53 — Sinking Doesmaga (`content/questbattle/53.lua`)

* Quest 461 (ClsAcn300_00461) enters it (Hirskskrat; territory 288, the Morningstar again). K'lyhia (4256368, 2075,
  5460 HP) on your side with her carbuncle and the glowing grimoire (4263912, 2077), a magicked circle that stands
  still and never acts (`hold_bnpc`); the player gets Vulnerability Down (63, 30 s) as the fight begins, and the
  director's "The magicked circle grants you…" (LogMessage 3225) at 5 s.
* **Four of the first six down**: sequence 3, the second wave (6); Doesmaga's talk (the event NPC) 15 s after.
  **Everything down**: 2 s later sequence 4 and the battle's scene 4 (0xF8412FFF, his arrival); as it ends sequence
  5 and the third wave (Doesmaga Poisonheart, 4256716, 2080, 2661 HP, with three); talks 123 and 124. **Doesmaga under
  50 %**: sequence 6. Everything down: "Duty Complete" (sequence 7) 0.5 s later, scene 7; the quest to sequence 8.

### Quest battle 79 — Austerities of Flame (`content/questbattle/79.lua`)

* Quest 1091 (JobSmn300_01091) enters it (territory 323, Southern Thanalan's level). Y'mhitra (4300437, 1514) on
  your side; Ifrit-Egi (4300450, 1513, 4435 HP). **Under 80 %**: sequence 3, a flame shiver (on Y'mhitra), talk 85
  10 s after. **Under 50 %**: sequence 4, three crimson nails that stand still and never act, Ifrit-Egi's Radiant
  Shield (1323, status 313 for 30 s), "Ifrit-Egi invokes crimson nails." (LogMessage 3222) 3 s after, talk 86 8 s
  after, sequence 5 10 s after if they still stand. **The nails down**: sequence 7, talk 87 2 s after. **Ifrit-Egi
  down**: "Duty Complete" at once (sequence 8), scene 8; the quest to sequence 3.

### Quest battle 80 — Austerities of Earth (`content/questbattle/80.lua`)

* Quest 1092 (JobSmn350_01092) enters it (territory 324, the North Shroud's level). Two parts. Titan-Egi (4301700,
  2203): **under 80 %** a stone shiver, **50 %** sequence 4, **25 %** a moraine golem. **Titan-Egi down**: sequence 6
  and the battle's scene 6 (0xF8402EFB) at once, the others taken away; as it ends sequence 7 (the client's own
  OnSequence007 sets "Defeat the dark summoner!") and the dark summoner (4301698, 2206) with his Ifrit-Egi (4301699,
  2207, 8540 HP), Y'mhitra back where she began. **Ifrit-Egi under 75 %**: sequence 8; **under 30 %**: sequence 9,
  and **5 s later** (Ifrit-Egi at 20-21 %, no health mark) sequence 10 and scene 10 with **no "Duty Complete"**
  (`complete_quest_battle(…, nil, false)`): neither falls. The quest to sequence 2.

### Quest battle 81 — Austerities of Wind (`content/questbattle/81.lua`)

* Quest 1095 (JobSmn451_01095) enters it (territory 325, Outer La Noscea's level). Y'mhitra (4302425, 2211) on your
  side; Garuda-Egi (4302448, 2209, 20056 HP). **Under 80 %**: sequence 3; an Egi plume (one of 4302452, 4302454,
  4302455 at random, 80 HP) 7.4 s later and every 7 s after, each held where it comes out; talk 69 20 s after.
  **Under 40 %**: sequence 7, Chirada-Egi and Suparna-Egi (2212, 2213); no more plumes, and every one left dives
  (Featherlance, 665, round itself: 300-314 on the player) 2-6 s later and falls 2.3 s after: five of them killed Bob
  in the lost run. All three down: "Duty Complete" 1.5 s later (sequence 9), scene 9; the quest to sequence 2 and,
  as scene 9 ends, the quest's own LOGMESSAGE0 (3675) (`complete_quest_battle`'s `quest_log`). Its fixtures:
  `81.json` (won), `81-lost.json`.

### Quest battle 65 — Escape from Castrum Centri (`content/questbattle/65.lua`)

* **Bob's mark of 2026-11-15** (on `da8ad1c`, through the harness: "I use Questionable to test the predictable
  patterns of a duty, and I'm dying in this duty with it when I didn't in retail"; a White Mage, level 46, 2058 HP,
  dead 200 s in, in the second wave). The run against his three retail runs with the same plugin (Chronofoil
  da424662 visit 0.33, a Paladin, won; d1c46dff visit 1.19, the White Mage, **lost 190 s in, in the second wave**;
  visit 1.21, won):
  * *Retail's Normal killed him too.* The win was the retry at Very Easy with the Echo ("Entering one", above), which
    Kawari didn't have: twice the HP, damage and healing. Built.
  * *The signifers.* Kawari's cast Fire at the player for 500 to 720 every 4 to 8 s and nothing else (18 hits,
    8,285 in the run; retail's lost run 11 hits, 4,051). Their rotation (`QB65Signifer_2171.json`, from the two
    Recorder runs) had Fire first with no `every`, so it was always the first ready. Retail's twelve signifers
    (603 s, 113 actions) did one thing every 5.5 s in no fixed order: Fire II 19, Dark Blizzard III 17, Fire 16,
    Fire III 12, Thunder II 10, Lethargy 9, Manaward, Scathe and Blizzard III 6 each, Blizzard 5, Thunder 4,
    Thunder III 3; 58 of their 82 casts were at the player, 7 at the Scions. On the player: Fire 352 (279-490),
    Blizzard 303, Thunder 206, Fire II 189, Thunder II 84, Fire III 818 (550-1132), Thunder III 182, Blizzard III
    475, Scathe 229, Dark Blizzard III 339. The timeline has that pace, each action's `every` (603 s over its
    uses) and those amounts now.
  * *Lethargy* (151) gave Slow the 20 and Heavy 0, for 10 s; retail's is Slow (9) with 0 and Heavy (14) with 20 for
    12 s (6 s the second time on the same player, 3 s the third: not done). `QuestBattleNpc_00151.lua`.
  * *Not the server's*: the plugin fought differently. On retail it began Cure II 44 times (5 landed, 50 casts
    cancelled), Holy 12 times, auto-attacked 26 times and never cast Esuna (three runs, with Lethargy on him five
    times); on Kawari Cure II 13 times, Holy 4, no auto-attack, **Esuna 16 times**, and it never asked for Very Easy
    (client trigger 823 `[2]`), which it sent before every retail attempt and to Kawari on 2026-11-11. Questionable
    hands a quest battle to BossMod's AI only when it's set to (`IsConfiguredToRunSoloInstance`: BossMod there,
    "run solo instances with BossMod" on, the duty not blacklisted) and asks for Very Easy in the same step, so it
    looks as if another combat module fought here. Only his client's log says.
  * *Left as it is*: the rest of the damage was near retail's or under it (the optio 16 hits for 1,782 against 11
    for 2,411; the eques 9 for 1,019 against 2 for 274 and 5 for 533; the second wave's vanguards and eques never
    reached the player, where retail's did 15 hits for 2,587 in the lost run); the Scions' Cures on the player 4
    for 2,930 against 5 for 3,724.

* **Bob's mark of 2026-11-14, 21:33** (on `4ac0154`, through the harness: "something is causing loading issues
  during this quest battle"), and the whole battle gone over against retail's packets (every packet kind of the won
  run of `d1c46dff`, then the other four runs for each thing found).
  * *The loading screen that never lifted.* The cutscene (scene 8) ended, the second part began around a client
    that sent nothing but keep-alives for 100 s, and the connection timed out. **Retail ends the cutscene with a
    warp**: PrepareZoning with the scene's end, ActorSetPos 1.5 s later to (-486.64, -3.22, -262.44) facing 0.689,
    then the client's "finished" (trigger 201); the scene's flags leave the client waiting for it. The same in all
    five runs that got that far, and what To Guard a Guardian's and the other two battles with such a cutscene
    already did (`director:warp_players`). No other quest battle in the captures has one its script lacks.
  * *The field generators couldn't be seen or hit.* They spawn unseen and untargetable (their display flags,
    0x40028) and retail brings each into view 0.8 s after its spawn (Appear with timeline 142, SetTargetable; 1.1 s
    after sequences 9 and 11, three runs). The script never did, so a vanguard's shield could never come down and
    the second part couldn't be won. `director:appear_bnpc` now.
  * *Two NpcYells in the first part*, the same in three runs: 1693 by one of the bound Scions (4278277) 8.1 s after
    the battle commences, 1694 by Wedge 11.0 s after.
  * *The weather*: fair skies (2), forced, a 20 s fade, as the cutscene begins (three runs). What a run starts
    with is the zone's own (17 each time; one run's change to 2 at 15 s was the zone's too, unforced).
  * *Who's left as the cutscene begins* fades (FadeOut 607 on Wedge, Biggs, the optio's body and the signifer if
    it's up) and is deleted 1.3 s later; the script despawned them at once.
  * Built the same day (Bob: "I thought there was a directive to implement missing mechanics"), each for every
    battle and the open world, in [Combat](combat.md): the thaumaturge NPCs' Thunderhead (status 3870 as a spell
    puts them into Astral Fire or Umbral Ice, gone with a Thunder: Papalymo and the signifers here), ActorControl
    503 to the player as each enemy puts them on its list, a summoned pet coming into view 0.8 s after its spawn
    (the Appears to NPCs without a layout ID that nine other battles' runs had), and the zone's own weather back
    once a battle that forced one is over.

* **Bob's marks of 2026-11-14** (on `58b722d`, read through the harness: Biggs fell 63 s in, Wedge 145 s in, and
  the battle went on).
  * *"biggs was also taking too much damage"*: all three enemies were on him from 3 s in, the eques and the
    signifer with the optio, and stayed on him while the player hit them: he was a tank that `protect`s, pulling
    each one off Wedge and the player. Retail's five runs (who hit whom, `d1c46dff`'s two): the eques on Wedge, the
    optio on Biggs, the signifer on the player; each turned on the player once the player hit it (the eques 11 s
    after, the optio 6 s after), and Biggs only ever hit the optio. He lost 22 to 38 % of his health in a minute
    (three or four of the optio's blows at 221 to 240 and its 1135 at about 700, which hits Wedge too). Now
    `protect = false`. Kawari's hits on him were near retail's each (the optio's 243 to 366, 1135 at 710 to 994).
  * *"if he or wedge does that should count as a defeat"*: Wedge or Biggs falling in the first part loses the
    battle, as the player's fall does (Bob, from the story; neither fell in any retail run, so anything said or
    shown then isn't known). `65-biggs-falls.json` is made up to hold it (`"made_up": true`: Bob's lost Recorder
    run with Biggs falling 30 s in). Urianger and Papalymo falling in the second part still doesn't.
  * *"missing effects behind captives from what retail showed"*: retail spawned two event objects of the battle's
    by the bound Scions as the instance began, there to the end in all five runs: EObjs 2002427 (layout 4307829, at
    -393.33, -1.11, -268.54) and 2002428 (4307830, at -392.63, -0.60, -270.44), SpawnObject with the director as
    handler, event state 1 and the object's own layout ID as its second argument; nothing was sent to them after.
    The server spawns a layout's objects that pop by themselves, which these don't: `onSetup` brings them out
    (`spawn_eobj`, which now takes the event state). In the Eyes of Gods and Men's rosary (60) came the same way
    (state 1, its layout ID) and is spawned so now. Retail's third byte of SpawnObject was 4 for these and 5 for
    the layout's untargetable 2000608 (Kawari writes 0 or 1 there, `not_targetable`): a flag not looked into.

* Since 2026-11-14 (found by `battle-sim`'s line-up check; five retail runs agree): the four bound Scions stand
  there from the start (event NPCs 4278275, 4278277, 4307929, 4307930; ENpcBases 1007077, 1007078, 1007084, 1007083,
  round (-394, -1.6, -270)), the three watching the second part come as the cutscene ends (4288515, 4288517,
  4288518; 1007079-1007081, round (-471.5, -4.0, -268.8); 0.3 s after scene 8's end in Bob's run), all in the layer
  now; and the three Magitek Field Generators (4286888, 4286889, 4286891) are held: retail's never moved or acted,
  where the script's waited and would have fought back once hit. Retail deleted the bound four 232 s into Bob's run
  with the first part's objects (not looked into: they stay). Not played.

* Quest 521 (ManFst407_00521) enters it (the steel door; territory 305, Mor Dhona's level, layer
  `QB_ManFst407_001` of lak_l1f1), from Bob's two Kawari Recorder runs of 2026-11-12 (lost in the first part, then
  won; `65-lost.json`, `65.json`). **First part**: Wedge and Biggs (4278227, 4278226) on your side (Wedge in a
  Magitek Reaper, Mount 14, as retail's spawn in Bob's Chronofoil captures; since 2026-11-14), a signifer, an
  eques and an optio (4278232, 2169, 8793 HP) against you, by the bound Scions, whose talks (event NPCs, with
  portraits) come at 5, 15 and 20 s. **The optio down**: sequence 8 and the battle's scene 8 (0xF8402EFB) at once,
  the first part's NPCs gone.
* **Second part** (sequence 9, as scene 8 ends): Urianger and Papalymo (4278521, 4278513, level 50) on your side,
  Urianger's Amber Carbuncle 12.6 s later; a wave with a Magitek Vanguard H-1 shielded by a Magitek Field Generator
  (`set_invulnerable` while it stands; the generators and the signifers by them wait until someone comes at them).
  **The first generator down**: sequence 10, "The magitek field surrounding the vanguard is deactivated." (LogMessage
  3216, with every generator), and, **the first wave's vanguard (4278569) under 30 %**, sequence 11 and the second wave (two vanguards, **each shielded by its own generator**: 4285260 by 4286889, 4285261 by 4286891. Connor's Chronofoil run e834e436: generator 4286891 fell, vanguard 4285261 took 384 8.6 s later with 4286889 still up, and 4285260 took nothing until 4286889 fell 52 s after. Until 2026-11-15 both generators shielded both; Bob's mark: "only one field generator is tied to one magitek vanguard h-1 unit"). **Six of the second wave's seven down**: sequence 12, a Magitek Colossus and an optio,
  talks 270-272 10, 15 and 20 s after; **the colossus under 60 %**: sequence 13, talk 273 5 s
  after; **the colossus under 20 %**: talk 274. Everyone down: "Duty Complete" 1-2 s later (sequence 14), scene 14
  (0x2001); the quest to sequence 6, and the player goes on to Ul'dah - Steps of Nald (`EXIT_AFTER_WIN`), where the
  quest's scene 40 plays.
* Bob's Chronofoil run of 2026-11-12 (capture da424662, visit 0.33, `65-da424662.json`) showed the marks: sequence 12
  came 0.04 s after the last of the second wave's men fell with a vanguard still up at 6 % (0.25 s after the last of
  them in the Recorder run, the vanguards already down), sequence 13 25.1 s after it (14.7 s in the Recorder run)
  both times as the colossus went under 60 % (67.6 → 59.2, 68.1 → 58.7), and talk 274 39.1 s after it (30.8 s) as it
  went under 20 % (21.0 → 8.4, 30.9 → 13.6). Until then the script waited for the whole second wave, timed sequence 13
  and talks 273-274 from sequence 12, and could win before the last wave came out when a vanguard was the last to
  fall (the last wave now counts as standing from sequence 12). Bob's capture d1c46dff of 2026-11-12 (visits 1.19,
  lost, and 1.21, won: `65-lost-d1c46dff.json`, `65-d1c46dff.json`) changed two rules again. Sequence 11 came 13.3 s
  after sequence 10 (15.0 and 15.4 s before), each time as the first wave's vanguard went under 30 % (33.4 → 18.8,
  31.7 → 22.4, 40.1 → 26.2): a health mark, not a timer. And sequence 12 came 0.05 s after the sixth of the second
  wave fell, one of its men (4285278, at 89 HP) still up for 4 s more, as in the earlier Chronofoil run (a vanguard
  up): six of seven, not "its men down" (the Recorder run had all seven down 1.2 s after the sixth; its fixture reads
  NPC health as held, `npc_health`, so the vanguard's 30 % comes with the hit that crossed it). `questkit battle-sim
  65`: 153 events in the five runs.

### Quest battle 68 — Parley in the Sagolii (`content/questbattle/68.lua`)

* Quest 1059 (JobPld451_01059) enters it from EOBJECT0 (the destination: scene 2, its bar, 3, YesNoQuestBattle;
  territory 312, duty 361). Territory 312 is taken to be a copy of Southern Thanalan: retail's start spot (-407.28,
  7.21, 525.83, facing 0) is 3 yalms from where the player stood there using the object, so its NPCs are layer
  `QB_JobPld451_001` of `wil_w1f4_planmap.json` (5 NPCs from the capture's SpawnNpcs, `nonpop`, display flags 0x40003,
  their looks), from one run: Bob's Chronofoil capture da424662 of 2026-11-12 (`--battle 0.17`, won, a level 45
  Paladin). Opening scene 1, 0xF841AEFB.
* **No allies.** Against you, all from the start: the boss (4296937, base 1663, 5068 HP, a paladin), a gladiator
  (4296945, base 1664) and three more (4296942-44, base 1665), all on you.
* **Flow**: sequence 2, the boss's talk 82 at 5.1; **all four others down**: sequence 3 at once, talk 83 2.1 s later
  (the report's death times, from Defeated, put the second's 0.25 s before sequence 3; by their ActorControl 2 it
  came 0.04 s after the fourth); **the boss under 50 %**: sequence 4, talk 84 1.1 s later; **the boss at 10 %** (504
  HP; three more hits left him there): 1.8 s later "Duty Complete" and sequence 5, the director kills him
  (`kill_bnpc`), the battle's scene 5 (0xF8402EFB) 3.1 s after; the quest moves to 255, and back outside the
  quest's own LOGMESSAGE0 (3615, `QUEST_LOG`, `complete_quest_battle`'s `quest_log`; since 2026-11-13). No lost run.
  `questkit battle-sim 68`: 8 events within 0.6 s (`68.json`, `npc_health: held`).
* Timelines `QB68Boss_1663`, `QB68Gladiator_1664`, `QB68Lackey_1665`; action scripts `QB68Boss_01056` (statuses 293
  and 294 on himself, 3.7 s cast, at about 20 %; their length a guessed 30 s), `QB68Boss_01098`, `QB68Boss_01099`
  (2.7 s casts on himself whose ActionEffect had no target: nothing). The battle's client script
  (`JobPld451Btl_01059`, Bob's extracted scripts of 2026-11-12) has scenes 1 and 5 and OnSequence001-002, as played.

### Quest battle 76 — Heart of the Forest (`content/questbattle/76.lua`)

* Quest 1084 (JobWhm500_01084, the White Mage's level 50 quest) enters it from EOBJECT0 (the destination: scene 2,
  its bar, 3, YesNoQuestBattle; territory 320, duty 369). Territory 320 is taken to be a copy of the Central Shroud:
  its spots stand where the quest's destination does there, so its NPCs are layer `QB_JobWhm500_001` of
  `fst_f1_planmap.json` (25 NPCs from the capture's SpawnNpcs, `nonpop`, their flags and looks), from three runs: Bob's
  Chronofoil capture 667a68c5 of 2026-11-16 (`--battle 0.20` and `0.22` lost, `0.24` won; a level 50 White Mage).
  Opening scene 1, 0xF841AEFB.
* **On your side**: the one who prays (4290091, base 1702, 50688 HP), who never moved or acted, and three white mages
  who guard them (4290072, 4290082, 4290083; bases 1708, 1706, 1707; 15145 HP each). **The one who prays loses health
  all through**: status 324 from 0.1 s in, a tick every 3 s from no one (ActorControl 1541 `[0, amount, 0xE0000000,
  0xFFFFFFFF]`: 1763-1940 during the first wave and the wait after it, 2186-2413 from the second wave on, when retail
  took the status off and gave it again), which no enemy does: the enemies go for the guards and you. The guards'
  Cures (action 120 every 8-10 s each, for 1160 to 1390; Cure II, 135, about every 20 s, for 1690 to 2030) don't
  keep up with it; the player's healing wins the battle. **They heal the one who prays only below about 65 %**: no
  guard's heal landed on them above 64 % in the three runs (their health rebuilt from every tick, heal and hit),
  the first Cure 30.6 to 33.4 s in at 60 to 63 %; for the first half-minute they Stoneskin (129) themselves and
  the player, Regen (137) and fight. So retail's one who prays is a third down before anyone heals them and sinks
  from there: 64 % at 40 s, 41 % at 100 s, 15 % at 180 s in the lost run with 26,000 of the player's healing.
  **Bob's run of 2026-11-18** ("the balance of this battle seemed a tad different then in retail"): the script's
  guards Cured from 100 % from the first second, so the one who prays never went below 46 % (no talk 114), with
  8,300 of his healing; the waves fell in 22 and 15 s (retail's lost run: 41 and 113 s). Since then the guards heal
  below 65 % (`HEAL_PRAYER_BELOW`), Stoneskin one of themselves or the player about every 45 s each (15 uses in
  retail's 240 s run) and Regen a hurt one about every two minutes, before their Cures. Their heals on the one who
  prays still come to about 10,500 per 20 s against retail's 8,000 to 9,600 (Divine Seal, 138, and Holy, 139,
  aren't cast). questkit test `test_heart_of_the_forests_guards_heal_below_65`.
  The script gives the status with its tick (`gain_effect`'s fifth argument, 1850 then 2300).
* **Flow**: sequence 2, talks 107 and 108 (4290072) at 5.0 and 10.0. **The first wave down** (three of base 1705,
  three of 1701, out from the start, one of each on each guard): sequence 3 at once; 20.05 s later sequence 4 and the
  second wave (three of base 1703, whose 1308 poisons everyone near but the one who prays), talk 109 (4290082) 5.0 s
  on. **The second wave down**: sequence 5; 20.05 s later sequence 6 and the third wave (three more of 1701), talk
  110 5.05 s on, NpcYell 1173 at 10.07 s, and from 8.3 s **one of base 1704 every 8.05 s** at one of its spots (nine
  seen across the runs, drawn at random; two at once at one spot in the won run), after you: it stands 4.9 s, walks
  up and bursts on reaching you (1341: 448, 672, 672, 897), dying of it. **60.0 s after sequence 6**: sequence 7, and
  no more of them. **Everyone down after that**: sequence 8 at once; 20.08 s later the battle's scene 9 (0xF8402EFB)
  with sequence 9, no "Duty Complete" before it; as it ends the quest's LOGMESSAGE0 (3656, `QUEST_LOG`), the quest
  to 255, and out.
* **Marks**: the one who prays under 35 % (between 34.2 and 37.6 % in the runs' samples): talk 114 (4290083), once.
  **A guard under 20 %** (2846-2853 HP left by the hit that did it) **is down**: ActorControl 32 `[1]` and 31 `[1]`
  from it, untargetable (54 `[0]`), nothing more from or at it, and its line (112 for 4290083, 111 for 4290082, 113
  for 4290072; the second lost run, all three within 18 s). The script holds it, makes it invulnerable and
  untargetable and sends the two controls. **Lost** when the one who prays reaches 0 (sequence 0xFE at once, both
  lost runs) or you do.
* `questkit battle-sim 76`: the won run (27 events; sequences 8 and 9 allowed 13 s, since the simulator's 1704s
  burst at once where the won run's last lived 18 s past sequence 7; talk 114 allowed 3 s, the health samples
  around it 6 s apart) and both lost ones (`76-lost-20.json`, `76-lost-22.json`: 22 and 13 events), the 1704s a
  pool.
* Timelines `QB76Enemy_1705` (907), `QB76Enemy_1701` (440, 863), `QB76Enemy_1703` (1308), `QB76Bomb_1704`,
  `QB76Guard_1706`-`1708`, `QB76Prayer_1702`; new action scripts `QB76Enemy_01308` and `QB76Bomb_01341`. The
  battle's client script (`JobWhm500Btl_01084`, Bob's extracted scripts of 2026-11-16) has scenes 1 and 9 and
  OnSequence001-002, as played.
* **Guessed or not played** (no run showed it, or nothing plays it yet): everyone down before the minute is up
  (sequence 8 waits for 7); a downed guard at the win; 4290121 and 4290123, two more of 1704's spots known from an
  earlier capture's table but not where they stand; the guards' Stoneskin (129, which held the ticks off for about
  6 s each time on retail), Regen, Divine Seal and Holy; 1704's slow walk (about 1.9 yalms a second). Not played in
  game yet.

### Quest battle 89 — Guardian of Eorzea (`content/questbattle/89.lua`)

Quest 1456's (GaiUse315), in territory 379 (ContentFinderCondition 380), whose level isn't known: its NPCs are in a
drop-in of its own (`territory_379.json`, layer `QB_89`). From **three retail runs**, each won, all level 50 (Bob's
Chronofoil captures of 2026-12-15, `questkit chronofoil --battle`): 440a1109 (a Summoner, 66 s), 7e2f73f6 (a
Paladin, 78 s) and 77411363 (a White Mage, 129 s). The first build was from the first alone; what the other two
changed is marked. Not played on the server.

* **Who's there.** The first of them (4755440, BNpcBase 3101, BNpcName 2872, a paladin, level 50, 9009 HP; retail's
  flags 1) and seven event NPCs watching (ENpcBases 1009062 to 1009067 and 1009436, with their layout IDs:
  `nonpop`, brought out in `onSetup`). The second (4755441, BNpcBase 3102, BNpcName 2873, a thaumaturge, level 50,
  3857 HP) is 1009436 come out to fight. The player starts at (129.25, -6.33, -539.27) facing 2.836
  (`entrance_facing.json`), every run.
* **The fight's own clock** (seconds from scene 60000 and sequence 2; the opening is scene 1, 0xF8412FFF): his talk
  159 at 3.06 to 3.08; NpcYell 2240 (1009436) at 7.05, 2241 (1009066) at 11.06 to 11.09, 2242 (1009067) at 15.06 to
  15.09. **Changed:** the last two were taken for part of his first standing down, which came just before them in
  the first run (10.4 s); it came at 11.4 and 15.7 s in the others, after them.
* **Under 70 %** (69.8, 70.2 and 69.9 % at it): sequence 3 in that instant, and **he stands down**: ActorControl 32
  `[1]` and 31 `[1]` from him 0.09 s after, untargetable (54 `[0]`), off the player's enemy list, and his health
  doesn't move. His talk 160 at 3.06 to 3.08 s after, 161 (1009065), 162 (1009064), 163 and 164 (1009436) at 7.05,
  11.07, 15.07 and 19.06 (within 0.02 s, the three runs): 4.0 s apart, each line's own time on screen.
* **20.06 to 20.08 s after sequence 3: sequence 4.** 1009436 fades (607 `[itself, 1, 0, 100]`) and goes with no
  DeleteActor (`let_go_unseen`); 1.29 to 1.47 s after the sequence the second is out by where it stood, after the
  player. 5.05 to 5.07 s after the sequence the first **takes it up again**: 32 `[0]`, 31 `[0]`, 412 `[34]`,
  targetable.
* **Under 40 %** (36.0 from 43.7, 36.3 from 41.2, 39.0 from 44.8): sequence 5, and he stands down again, his cast
  cut if he had one (CancelCast `[540, 1, 1098, 1]`.) The second fights on. Talks 165 (1009063), 166 (1009062) and
  167 (his) at 3.06 to 3.08, 7.04 to 7.05 and 11.06 to 11.08; **sequence 6 at 12.05 to 12.09 s**, and he takes it up
  0.09 s on. **Settled:** it's the lines' clock, not the second's fall, which came 3.2 s before it, 4.8 s before
  sequence 5, and not at all by then (the second at half its health.)
* **His lines by health:** 168 under 25 % (the hits took him from 31.4 to 15.7, 25.6 to 16.8 and 28.8 to 21.0), 169
  under 15 % (15.7 to 4.4, 16.8 to 15.0, 19.2 to 13.8). **Changed:** 30 and 10 from the one run. The second's talk
  170 as it falls (three of three.)
* **Both down: the win.** 2.09, 2.05 and 2.05 s after the last of the two fell: scene 60001 with sequence 7, then
  scene 7 (0xF8402EFB), the quest to 255, and out. **Changed:** the first build won as he fell; the White Mage felled
  him with the second still up, it fought on 5.9 s (its heal on him cut with 538, then a 141), and the win waited.
  **The way out** (`EXIT_AFTER_WIN`, new): Mor Dhona at (131.03, -4.05, -550.59), (131.80, -3.77, -551.44) and
  (131.43, -3.93, -550.96) facing -2.706: a spot with half a yalm's scatter, 5.7 yalms from where they went in. The
  server had sent them back where they entered.
* **What he does** (timeline `QB89Boss_3101`, the director's `restart_timeline` for the points `after` 4 and 6). He
  swings 870 every 3.0 s (first 3.66 to 4.16 s in; 113 on a caster or healer, 71 on the Paladin); one 9 at 15.6 s in
  the run that was still above 70 % then. Taking it up after the second is out: 26 on himself 2.09 to 2.13 s after
  (status 381, param 100, no timer: `QB89Boss_00026`), 1098 at 2.84 to 3.25. Taking it up the last time: 28 at once
  (status 79), then 12 (status 72, 20 s) and 1098 within 3.8 s in either order. **After a 1098** (four times of
  five): 9 4.06 to 4.74 s after its cast began, 11 2.6 to 4.6 s after that, 21 2.6 to 6.6 s after that; another
  1098 16.2 s after the last once. **Under 10 %**: 30 (status 82, 10 s, and nothing took his health down in them),
  then 1056 (a 3.7 s cast: statuses 293 and 294 on himself, 60 s) 0.57 and 4.6 s after; the run he fell in from
  11.3 % had neither. One 17 (status 74, 15 s) in one run isn't played.
* **1098** (`QB68Boss_01098`, shared with quest battle 68's boss): a line before him, 3 yalms by 3 (the Action
  sheet's CastType 4, read through the harness), a 2.2 s cast (2.7 once; 1.16 under 293 and 294), lock 1.6. 217 and
  218 on the Paladin, 340 and 359 on the White Mage at 1.9 and 3.0 yalms; no one the three times the player was
  further off. Status 158 on himself for 20 s when it lands on someone (the effect's entry for its user.)
  **Changed:** it did nothing, having landed on no one in the first run.
* **What the second does** (`QB89Mage_3102`, a rotation): it heals him (190, a 1.2 s cast, 710 to 748) when he's
  at 60 % or less: twelve heals, he at 45 to 60 % as each began, and it attacked with him at 61 and 66 %; never
  while he stood down or under his status 82. Otherwise one of its attacks a turn: 1304 (three times), 141 (twice),
  142, 147, 152, 153 and 151 (once each), and 157 on itself once. 21 casts, most 5.1 to 7.6 s apart. It never swung.
  **Changed:** below half, and one attack, from the first run's two casts.
* **Checked:** `questkit battle-sim 89` (the three runs, 23 events each: the sequences, the eleven lines, the three
  yells, the second's spawn, the win; all within 0.6 s but talk 168, up to 1.2 s early on the simulator's health,
  and the first run's 169, allowed 3 s for the same reason); `npc-audit 379` on the three captures (1098's lock and
  1056's aim written from it, then clean); `questkit lint`.
* **Bob's client ran out of memory in it twice** (2026-12-22: on `7163d2a` 22 s into the opening scene, on
  `67694d1` 84 s after going in, mid-fight; server captures zone-1797952648 and zone-1797957962, the connection
  dropped as silent both times). The server's side of both was small (305 packets, 33 KB, in the 84 s; nine
  SpawnNpc). What it sent that retail doesn't: after the DirectorVars, **UnkDirector1, DirectorSetupMapEffects64
  with every map effect of the territory at state 4 (52 of them: territory 379 is a whole Mor Dhona), and
  UnkDirector2**. Retail's quest battles get the variables alone: none of the three in this battle's three runs,
  nor in 14 visits of eight other quest battles (handler 0x8006) in a sixth of the Chronofoil archive, where
  dungeons and trials (0x8003) had UnkDirector1 every time and the other two in some. Since 2026-12-22 a quest
  battle's player is sent its DirectorVars and nothing more (`director::quest_battle_gets_vars_alone`; test
  `a_quest_battle_is_sent_its_variables_and_nothing_more`). **That the 52 map effects were what filled the
  client's memory isn't shown**, only that they are what this battle had that retail's hadn't; not played since.
  Other quest battles were sent the same until now, in territories with few or no map effects.
* **Still after that** (Bob, on `eae05d8`: "it survived longer before the slow down into the complete stall", then
  the crash; his fourth, 40 s in, server capture zone-1797959163: 214 packets, the last his talk 160). So the
  client slows first, which is the zone, not a packet. The ZoneInit read against retail's byte by byte: **Kawari's
  carries the game festival of the fields (257 as its first), retail's into this battle none** (both runs with a
  ZoneInit in the captures; nor The Striking Tree (Hard)'s; Keybound Brawler's 223 had none either), with 257, 256
  and 120 in the fields before and after and all three still among the UI's festivals. The game's festivals are
  what the client's layout goes by, and territory 379 is a whole Mor Dhona. Since 2026-12-22 no duty's ZoneInit
  has a game festival (`zone::duty_has_no_game_festival`; ocean fishing sets its own after; test
  `a_duty_s_zone_has_no_game_festival`). Not shown to be the cause either: The Striking Tree (Hard) had it the same
  day with no stall. Left differing from retail's: the instance's number (25 and 13 there, 0 here), flag 0x08
  (retail's 0x2A to 0x22), the float 1.0 after 8.59375, the roulette bytes.
* **What the seven watching wear** (2026-12-22, the fifth run's SpawnNpc against retail's, byte by byte): an event
  NPC's equipment was its NpcEquip row's alone, and three of the seven have none (1009066, 1009067, 1009436: sent
  in nothing, no weapons), the other four another body and legs than retail's and no dye. Retail's had what
  their ENpcBase rows name over it. `GameData::get_enpc_equip`: the NpcEquip row's, each slot replaced by the
  ENpcBase row's own model where that isn't 0 and dyed by its dye where that isn't 0 (`worn_over`), for every
  event NPC a drop-in brings out; NpcEquip's dyes are sent too (enemies', as well). Test
  `an_event_npc_wears_its_own_row_s_over_its_npc_equip`. **This was the stall**: on `d0effc4` Bob's client no longer
  crashes in it (2026-12-22).
* **A damage over time doesn't tick on one who can't be hurt** (found reading that run): his first stand-down
  had the White Mage's Aero take 92 and 94 from him every 3 s; retail's ran its 30 s out without a tick.
  `periodic::spared_its_ticks`: no damage tick on an NPC made invulnerable (`director:set_invulnerable`).
* **Read again before Bob's first fight** (2026-12-22, the three runs' ledgers, every effect entry of both of them;
  `npc-audit 379` and `battle-sim 89` clean before and after):
  * **His swing lands twice under status 381** (his 26, from his second taking it up): a second damage entry and an
    entry naming action 193, 27 of the 27 swings that landed after his 26 and none of the 10 before (two more
    missed, the Miss alone). The second was 82 to 89 to the first's 108 to 121 on the Summoner and the White Mage
    (0.72 and 0.75 of it), 50 to its 68 to 73 on the Paladin, and blocked or parried by itself five times. **Built**
    (`action::sword_oath_swing`, `STATUS_SWORD_OATH`: any NPC's auto-attack under 381, 0.73 of the swing): it was a
    quarter less a swing than retail's for the last two thirds of the fight. Test
    `a_swing_under_status_381_lands_twice`.
  * **The battle syncs to 50**: the White Mage went in at 53 and fought at 50 (UpdateClassInfo with the ZoneInit).
    The server syncs a quest battle by its ContentFinderCondition ([Level sync](level-sync.md)).
  * **His 17's status 74** took the White Mage's Stone from 473 to 514 down to 334 to 367 for its 15 s (0.70), which
    is the server's (`modifiers::DAMAGE_TAKEN`). Under his 79 (his 28) and 72 (his 12) it hit as before (483 to
    518): nothing to build for the player's hits. His 17 itself still isn't in his timeline (once in three runs.)
  * **The second's 157** (status 168 on itself, 20 s; once): the White Mage's next two Stones did 0 and 79, their
    usual 405 to 429 after it had gone (6 s later, with 14 s left of it: used up.) The script gives the status;
    whether the server's 168 takes hits up wasn't checked.
  * **After his 1056** (statuses 293 and 294; one run) his three swings that weren't missed were 136 parried, 251
    critical and 159, to 108 to 119 before: about 1.4 times, the second entry unchanged (82, 74 parried, 82), and
    his 1098 359 to 340 before. Three swings of one run: not built.
  * **Standing down, nothing takes his health**: the White Mage's Aero (status 144) stayed on him through his first
    stand-down, its 30 s running out in it, and his health at its end was what it was at its start less the two
    hits after (6110.) The script makes him invulnerable and untargetable for it (`standDown`); whether a damage-over-time status
    still takes from him then on the server wasn't played.
* **Not built or not known** ([Known issues](known-issues.md)): the second's status 3870, his 17, ActorControl 13,
  what statuses 158, 293 and 294 do, a lost run.

### Quest battle 101 — The Reason Roaille (`content/questbattle/101.lua`)

The main scenario's (88), patch 2.4, level 50, territory 410 (ContentFinderCondition 387); its NPCs are layer
`QB_GaiUse418_001` of `territory_410.json`. From Bob's Chronofoil captures of 2026-12-25: 5458beb9 (a White Mage),
7c9fbc6d (a Paladin) and 2541c877 (a Summoner), three wins, and 19a5a856, whose client crashed 12 s in. Not played.

* **Who.** Eight on your side from the start, a captain (BNpcBase 3494, 60530 HP) and seven of as many classes (3495 to
  3501), and three ninjas later (3512, two 3513). Against you the one who leads them (3506, 29048 HP): he went to 1 HP in
  two runs and stayed there for a minute and more, fighting on (`set_health_floor`), and never falls.
* **The flow** is the script's header: eleven sequences, the same in all three. What moves each on: the machine by the
  boss down (3); 10.1 s (4) and 8.1 s (5) later; four of the second wave's six down (6); the colossus at half (7); 15.1 s
  after or the colossus down, whichever is first (8); the colossus down (9); all seven of the last wave down, whoever
  else stands (10, and won.) The third run killed the colossus 12.4 s after 7, which is what tells 8's two ways apart.
* **The grapplers** (3509) seize the captain and the second gladiator from 24 yalms off, rush to them and hold them (see
  [Combat](combat.md#what-an-npcs-action-does-to-its-user-and-whom-it-holds)): 7.6 to 57.6 s in the three runs, by when
  you kill them. Freed, they say so (NpcYell 2358, 2359) and begin to Cure.
* **Whom each enemy goes for** is the target its spawn packet named, all but two of the last wave an ally; the player
  took them off with their own hits.
* **Cures**: 71 of 72 went to an ally at half its health or less, never to the player (at 63 % at the lowest.)
* **Their yells as they fall**: the conjurer and the lancer 2360, the third gladiator 2361 (the third run.) It goes on
  without them.
* **Checked** with `questkit battle-sim 101` against the three wins (`101.json`, `101-5458beb9.json`,
  `101-2541c877.json`): 54, 57 and 54 events, each within 0.8 s; and `npc-audit 410` clean.
* **Guessed** ([known issues](known-issues.md#quests-86-to-89-and-quest-battle-101-2026-12-25-unplayed)): the captain's
  fall loses it; what some of the enemies' attacks would do to the player.

### Quest battle 157 — Master Musosai (`content/questbattle/157.lua`)

The Samurai's second quest's (2560), patch 4.0, level 50, territory 666 (ContentFinderCondition 462); its NPCs are layer
`QB_JobSam501_001` of `territory_666.json`. From Bob's Chronofoil captures of 2026-12-27: 5f05f877, two pulls as a Samurai,
the first lost at its very end, the second won with the Echo; and df31880a and 60bb0f75, two other characters' wins. **Four
pulls, three wins.** Bob lost it on 2026-12-29 (below).

* **Who.** Musosai tests you himself (BNpcBase 7851, 69462 HP, nothing but a swing every 8.02 s for 290), then stands by the
  wall (8002, untargetable). Beroald (7852, 27779 HP), four archers (7854) and two axes (7853). An event NPC, the
  announcer (1022929), has a quarter of the lines.
* **The flow** is the script's header. What moves each part on: Musosai at half his health (9); the scene's end (12); 6.05 s
  after talk 115 (15); the archers down (20), the axes down (25); **Beroald at a tenth of his health** (27: with the blow that
  took him from 12.6 to 7.1 %, from 11.5 to 6.9 and from 11.1 to 4.8); then timers to the end. (From the first win alone 27 looked like 9507
  lived through, 4.05 s after it; the second had two 9507s and went on past the first at 39 %.)
* **The test.** The first Iaijutsu of each kind that lands on him is the next sequence and a word of his: Midare
  Setsugekka's 112 and Higanbana's 110, both pulls. The action scripts of the three tell the director
  (`effects:heard()`, `onPlayerAction`.)
* **Beroald's round**, from his pull: 9501 (5 yalms round him) at 6.1 s (8.6 once), 9502 (a 20-yalm knock) 9.3 or 11.3 s
  after it (3 and 9 times), the next 9501 10.0 or 12.05 s after that (3 and 3): a wait of his own and 2 s more or not
  (`Timeline::lingers`, [Combat](combat.md#enemy-damage-to-players)). 0.6 s after each 9502, 9503 down a line, and
  1.07 s after that lands the same line again (9504) by an unseen helper (7855) put where he stood, facing as he did. At 60 %
  of his health or less it's 9507 instead, a half-circle of 40 yalms before him: get behind him; every round of it (at 58,
  45, 44, 30, 26 and 19 %, not at 63), the round 4.6 s longer (`delay_timeline`). Every other time he shouts: after a 9501
  (six of twelve, hit or not), before a 9503 (three of six) or a 9507 (four of six.)
* **The axes** begin with 720 or, both of them in two of the pulls, 474: status 53, half as much damage again for 15 s.
* **The end.** At a tenth of his health he goes for Musosai, whose Rebuke (9505) fells him and throws him 10 yalms
  ([Combat](combat.md#knockbacks-on-npcs-serveractionrs)).
* **Bob's run of 2026-12-29** (on `94809f1`, the server's capture zone-1798566215): "his first 1 on 1 segment seems correct,
  but then comes the next with the other challengers and I got KO'd by the main man without any visual reason instantly". He
  walked out of both 9501s, whose circles he saw, and stood in the 9503, the 9504 and the 9507 that killed him: each began in the
  half second his 9502 was on its way, whose effect then took its cast bar and its area off his screen
  ([Combat](combat.md#enemy-damage-to-players)). They begin 0.6 s after it now, as retail's (0.57 to 0.63, eleven times.) The axes
  used neither 720 nor 474 in 14 s (their fight never began), and the archers shot all four at once every 3 s: both retail's
  now ([Class rotations](combat.md#class-rotations-serverrotationrs)).
* **Bob's second run of the day** (on `e07a7b0`, the server's capture zone-1798573255) was won. His mark in it, "his cone attack
  wasn't aligned to his body center" (19:46:20), came after the round's 9503 and 9504 and the next 9501, and before the first
  9507. **What he saw isn't settled**: each of the three was sent from Beroald's own spot and facing, the same as in his
  ActorMove, as retail's were. What did differ from retail near it is put right: his step and his swing went out in one instant
  (each time he closed in), the Appear of what his Fast Blade leaves came 0.4 s after its 9504 and not with it, and, later in
  the run, he reached a tenth of his health in the middle of a 9507 and ran to Musosai under it, swinging, his half-circle left
  29 yalms behind him: sequence 27 waits for the cast (`info[…].casting`; in the three wins his last 9507 had landed 4.1 to 6.0 s
  before.)
* **Checked** with `questkit battle-sim 157` against the four pulls (`157.json`: 52 events; `157-lost.json`: 41;
  `157-df31880a.json`: 53; `157-60bb0f75.json`), each within 2 s; and `npc-audit 666` clean. Tests `ClassBattlesOfTheCrystals`.
* **Guessed** ([known issues](known-issues.md#the-samurai-and-red-mage-quests-and-battles-157-and-161-2026-12-27-unplayed)).

### Quest battle 161 — The Crimson Duelist (`content/questbattle/161.lua`)

The Red Mage's second quest's (2577), patch 4.0, level 50, territory 668 (ContentFinderCondition 458); its NPCs are layer
`QB_JobRdm501_001` of `territory_668.json`. From Bob's Chronofoil captures 5f05f877, df31880a and 60bb0f75 of 2026-12-27,
**three wins and a loss** by three characters, all Red Mages. Not played.

* **Who.** X'rhun Tia on your side (BNpcBase 6798, 27779 HP), one of him for each half. Three waves of imps (6785) and
  thaumaturges (6780); in the valley beyond, three more of ahrimans (6779), bogies (6797) and thaumaturges (6781); the
  summoner (6782); his hound (6778, 21980 HP) and what it spits (6784).
* **The flow** is the script's header. What moves each part on: all but one of a wave down (3 and 4, with that one's Defeated: eight times of eight, the one left the thaumaturge each time);
  everyone down (5, the first Defeated to go out after: the second win's third wave had one left for 4.9 s and waited, the
  first's last two fell together); you in event range 6794489 (7: the player's positions say within 0.1 s); a wave of the
  valley all down (8 and 9, 10 and 11, 12 and 13, in one go); you strike the summoner (14); his 7871 (15); the last of the
  aether's 3269 (16); the hound's first 7873 (17); the hound's end (18.)
* **The way to him.** Three barriers (EObj 2002872, layouts 7021131 to 7021133) stand across the valley, one opened after
  each wave (ActorControl 409 `[8, director]`), and a ball of aether (6783) goes on ahead each time at 6 yalms a second, by
  the way its ActorMoves show.
* **X'rhun** goes through eight actions in a ring, his Vercure between them on whoever is hurt enough
  ([Class rotations](combat.md#class-rotations-serverrotationrs), `ring` and `heals_below`), and leaps in with 7877
  (`NPC_LEAPS`), which hits those in its lane. In the first half he takes the imps before the thaumaturges, in the
  second the thaumaturges before anyone. After his 7876 he begins the ring again eight times in 28 (`again`); what 7874 makes
  instant always follows it (`leads`), whoever is hurt; his heal is for a player under 60 % (healed at 57.4 and less, not
  at 60.8 and more) and himself under half (healed at 47.5, not at 53.5).
* **His words on your mana** are the same three in each half: as both reach 80 (90; 94: said at 83 and 85 and at 85 and 80, not at 83 and 79), when one is far ahead of the other
  (91; 95: not at 24 apart), and after the first Enchanted Riposte (92; 96). The script reads the gauge (`info.player.gauge`.)
* **The summoner's Void Call** (7871, 14.7 s) is the end of him, and what the hound's Slabber (7873, where you stood as it
  began) leaves dies of its Mini (7872): `Timeline::ends_with` ([Combat](combat.md)). Mini gives Minimum (438): a tenth of
  the damage, half as much again taken.
* **Losing**: you fell with the third wave out: sequence 254 with your fall, and out 5.07 s later (60bb0f75.) The next pull
  began it all again.
* **Checked** with `questkit battle-sim 161` (`161.json`: 58 events, `161-df31880a.json`: 57, `161-60bb0f75.json` and
  `161-60bb0f75-lost.json`, each within 1.6 s) and
  `npc-audit 668`, clean but for the imps' first swing (8.64 s in the first wave, whose bite and its lock come before it; the
  later waves' come as they arrive, which `first` is). Tests
  `ClassBattlesOfTheCrystals`.
* **Guessed** ([known issues](known-issues.md#the-samurai-and-red-mage-quests-and-battles-157-and-161-2026-12-27-unplayed)).

### Cape Westwind (InstanceContent 5060) (`content/questbattle/5060.lua`)

Operation Archon's (4521) battle isn't a QuestBattle: the quest's QUESTBATTLE0 is **InstanceContent 5060** (director
0x800313C4, territory 1049, duty 865), a quest's solo battle (a trial once, and its sheet rows still are; Bob,
2026-11-18: "it use to be a trial but is no longer ... it's now a quest battle and it should be treated as much").
Built on 2026-11-17 from one retail run and **reworked on 2026-11-18 from four** after Bob's first test of it (five
marks; below): Bob's Chronofoil captures 667a68c5 of 2026-11-16 (`--battle 0.16`, won, 527 s; a level 50 White Mage)
and 9ba7d981 of 2026-11-17 (a Summoner; visits 0.6, lost, and 0.8, won) and Connor's e834e436 (visit 0.240, a White
Mage, won). **Two more runs on 2026-11-18** (Bob's capture 178b0de0, a level 50 Paladin: visit 0.4, lost in the
second part, and 0.6, won, its first part 311 s long) with Kawari Witness's `facts.json` from them settled what
the first part does past 114.9 s, which rows come, and smaller things ("The Paladin's two runs", below). None of
it is played in game yet.

**A quest's solo duty** (the reusable part; 5061, Devastation, is another):

* **The prompt** is client trigger 9003 with command **11** (a QuestBattle's is 10), answered `[0, 11, 5060, 0]`.
* **`join_quest_battle(5060, 1049)`**: no QuestBattle row answers to 5060, and a ContentFinderCondition's Content
  does, as an InstanceContent, in that territory (`GameData::quest_content_finder`): the instance is made as a quest
  battle's is (alone, the script `content/questbattle/5060.lua` with Battle.lua, `START_POSITION`,
  `EXIT_AFTER_WIN`), with an **InstanceContent director** (ActorControlSelf 100 `[0x800313C4, 5060]`), the duty's
  time limit and level sync.
* **It begins as a duty does**: on arrival DirectorVars sequence 1, DirectorSetupMapEffects, EventStart (0x0F, the
  territory) and scene 1 with a duty's parameters (BGM 151, 0, 0, 5, 14400, …, 3600, 0x40008) and flags
  **0x0C002001** (the script's `OPENING_SCENE_FLAGS`, which a duty's script can now set too), answered 0.2 s later;
  then DutyCommence (`[0x40000001, 3600]`) and the time left (`[0x80000004, 3599]`). No scene 60000.
* **It's won** with `complete_quest_battle`'s new eighth argument, the closing scene's parameters: with any, the
  scene is a duty's closing cutscene, played in a **GameComplete event** (EventStart 0x0E, argument 0; new
  `EventType::GameComplete`): retail's scene 4, flags 0x08502403, `[263, 1]` (the cutscene, then 1), 3.6 s. As it
  ends the quest goes to sequence 4 (here as the scene begins, as every quest battle's) and the player out to
  `EXIT_AFTER_WIN` at once: Western Thanalan (140) at (-462.43, 22.94, -477.23), where the quest's entering scene
  takes it to 255. No "Duty Complete". The duty's clock stops with the win.
* **Lost** as a quest battle is (since 2026-11-18; Bob's mark "I resummon in the duty instead of outside like in
  retail for this fight"). Retail's (9ba7d981, visit 0.6): as the player falls the director's **scene 5** (flags
  0x0C002001, parameters `[1, 2]`) in a GameProgress event whose argument is 2; the client ends it 3.04 s later,
  and 3.1 s after it began the event is finished and the player is in Western Thanalan again (PrepareZoning and
  ZoneInit for 140), the quest as it was. No wipe, no recommence, nobody raised inside. The script holds the duty's
  wipe off (`hold_wipe(true)` in `onSetup`), plays the scene from `onPlayerDeath` (`play_scene(5, 0x0C002001,
  { 1, 2 }, 2)`: the method's new third and fourth arguments, the scene's parameters and its event's argument) and
  calls `fail_quest_battle()` as the scene ends (`onSceneFinished`) or 3 s on, whichever is first. Until then a
  duty's wipe put the player back at the start with the boss respawned (`onPartyWipe`, gone.)
* A duty's script hears of its own scenes' ends now (`onSceneFinished` for any content director's GameProgress
  scene, as a quest battle's and Keybound Brawler's did): the cutscene before the last part is the director's scene
  3 (`play_cutscene`).

**New director methods** (all reusable):

| Method | What it does |
|---|---|
| `set_health_floor(npc, hp)` | Damage (hits and damage over time) leaves the NPC at `hp` at the least; 0 takes the floor away (`Instance::health_floors`). Retail's boss stopped at 1 HP twice. Test `a_director_s_floor_holds_an_npc_s_health`. |
| `action_toll(who, status, amount)` | (2026-12-15) While `who` (an actor ID: a player, a bot; or an NPC's layout ID) has `status`, each action it uses costs it `amount` of its health, auto-attacks too, shown as retail's ActorControl 1541 `[status, amount, 0xE0000000, 0xFFFFFFFF]` from it; 0 or nothing ends it, and so does the status going (`Instance::action_tolls`, `action::pay_action_tolls`; a wipe clears them). A cast pays as its bar starts, cancelled after or not, and not again as it lands; an instant with its use (`toll_as_an_action_begins`, `toll_as_an_action_lands`: retail's 69 of 69 casts). The Striking Tree (Hard)'s Causality (514): 600 an action. Give the status itself with `gain_effect`. Test `causality_costs_an_action_and_his_lightning_ends_terror`. |
| `hit_ends(status, actions)` | (2026-12-15) A hit of any of `actions` (a list of action IDs) that does damage ends `status` on whom it lands, as being hit ends Sleep: its LoseEffect follows the hit (`Instance::hit_ends`, `action::end_statuses_a_hit_ends`, for the action's target and for everyone else in its area). Told once, at setup; no actions takes it back. The Striking Tree (Hard)'s Terror (66), ended by Ramuh's 2274 and his helpers' 2277 and 2278. The same test. |
| `set_health(npc, hp)` | The NPC's health set outright, full with no `hp`: back to 24609 after the four fell, 13373 as 28881 landed. |
| `lie_fallen(npc, lies)` | (2026-12-02) The NPC (actor ID or layout ID) lies where it falls: its death is as any other (Kill, Defeated, `onActorDeath`) but it isn't faded out and taken away after (`Instance::lies_fallen`); `lies` false undoes it. Thornmarch (Hard)'s seven, which lay until their king came ([Dungeons](dungeons.md#thornmarch-hard)). |
| `raise_bnpc(npc)` | (2026-12-02) One that lies fallen gets up: its health full, hating no one, with no target, ActorControl SetMode `[1]` and its health to everyone (`actor::raise_npc`); whether it's targetable or held is the script's to say. Nothing for one that stands. |
| `command(id, args)` | One of the director's commands by number, ActorControlSelf 109 `[director, id, args…]` (up to seven): `0x10000001 [text]` and `0x10000002 [text]`, InstanceContentTextData rows 33420-33422, which came as each part of the fight was set (what each shows wasn't checked.) |

**The fight** (times from the talk that begins each part; the pull is talk 33400). The boss (layout 9082104, base
14581, BNpcName 2160, level 49, 24609 HP) **auto-attacks** (6499) every 3.0 s when he isn't casting (149 times in the
four runs, 75 to 103; the first write-up said he never did) and stands through each cast's animation lock (timeline
`CapeWestwindBoss_14581`, its parts by anchor, its `animation_locks` and `recorded_amounts`). Twelve helpers (base
9020, layout 0, 44 HP, timeline `Helper_9020`) stand on his spot and cast where the director puts them.

**Bob's five marks of 2026-11-18** and what each was (the server's own capture, read through the harness):

| Mark | What the server did | Retail | Since 2026-11-18 |
|---|---|---|---|
| "he teleported then moved under the ground" | After the leap (28872) he stood at retail's height for the middle, 64.35, which is under the ground the client shows there (65.08: retail's own height for him after the cutscene); the nearest floor the walk found was an older surface beneath (63.9, then 62.3 where the ground is 64.4). Territory 1049's own navmesh was loaded 22 s after entering, before the pull: it wasn't that. | The client stands him on its ground. | Someone put between two floors with no room to stand on the lower is on the upper (`collision::settle`, `HEADROOM`; [Combat](combat.md)). |
| "some of his AOE don't have effects" | The helpers' rows (28865) landed with the helper itself as the animation's target: an actor the client doesn't draw. | 0xE0000000 (no one), as its cast named. | The landing of an NPC's action retail cast at no one names no one (`action::aimed_at_someone`). |
| "the timing of the AOE damage isn't exactly right" | 28869's marker showed for all of its 7.7 s cast; he walked off as each of his casts landed; the helpers' hits took 7 where retail's take about 1,000, the four's 104 to 112 where retail's take 31 to 43. | The marker comes 5.5 s in (ActorCast's omen delay, 55); he stands 2.1 to 5.1 s after a cast lands (its animation lock). | `omen_delay` in `cast_aims.json`; `stand_through_lock`; one timeline file for base 9020 and the four's amounts read right (below). |
| "Imperial adds summon in incorrectly, and didn't attack for awhile" | They appeared and walked in when let go at 11 s; Bob's Holy then stunned all four from 273 s to 307 s, and killed five of the twelve helpers. | They stand where they come in, run to four spots by the entrance at 7.0 s, fight from 11.0 s, and refuse Stun every time (59 of 59). | `sweep_bnpc` to their spots at 7.0 s; `resistance.rs`; a player's area action leaves a director's helper alone (`beyond_area_actions`). |
| "I resummon in the duty instead of outside like in retail for this fight" | A duty's wipe. | Out to Western Thanalan (above). | `onPlayerDeath`. |

And "the entire timeline is wrong aside from the main triggers": the first part's last points (28872 at 120.9 s and
28873 every 6.15 s from 123.3) weren't the clock at all. All four runs have them, each at a different time (55.0,
99.7, 120.0 and 120.9 s): they come when his health is **below 15 %**, as soon as he's free. The slowest retail run
got there at 120.9 s, so the timeline had them there, and Bob, whose character took 252 s over the first part, was
given 28873 forty-three times in a row from 123.5 s.

* **First part**: 28871 at 6.1 s after the pull and 28870 at 11.3 (2.7 s casts where he stands, facing the player);
  28864 at 21.5 (talk 33403), and 6.0 s after it began four helpers' 28865 a second apart along a row (3.7 s casts);
  28866 at 37.7 (talk 33402, ActorControl 63 `[7]`; statuses 680, param 1, and 2195, param 394, on him 0.8 s
  after it ends for 7.0 s, the action's own effects, then 63 `[0]`): **his shield is up** (2195's param is what
  shows it). He doesn't move, turn or auto-attack from the cast's start until the statuses are
  gone (no auto-attack between 37.4 and 51.4 s in any run; `busy_bnpc` for 12.8 s), and while they're on him a hit
  from in front is **blocked for nothing** (effect 6, `06 00 00 9C 00 00 00 00`, in the damage's place) and
  answered 0.97 s later by a helper put on his spot, facing as he does, with **28867** on whoever struck: 769 and
  Knockback 7. Once in the four runs (9ba7d981 visit 0.6: a Summoner's 25811 from 0° off his facing, 0.9 s after
  the statuses); the nineteen hits from 46° to 68° off landed as ever, and one from 2° off 0.3 s after the cast
  landed did too (the statuses weren't on him yet). `director:guard_front(BOSS, 45)` from 5.5 s to 12.8 s after the
  cast began and `onActorGuarded` (both new, below); the 45° is a guess from where everyone stood. 28872 at 52.9, a leap to the middle (-689.02, 64.35, -815.03; SnapNextMove 1.1 s after it); 28868 there
  at 55.0 (talk 33424), and 4.1 s after it began the arena's map effect (index 0: timeline 2, state 1) with two
  helpers' 28869 on two of the arena's spots (7.7 s casts), the effect off (timeline 8, state 4) as they land; 28872
  and 28868 again with the other two spots (timeline 32, state 16); 28871 at 82.4, 28870 at 93.5 and 103.7, 28871
  at 114.9. **Still above 15 % after that** (178b0de0's visit 0.6 alone, which stayed there for 292 s) he goes
  round, and not through the first pass again: from 126.1 s, 28864; 28870 at 7.2 and 13.4 s into the round; 28872
  at 19.6 and 28871 at 21.6; 28872 at 31.8, 28868 at 33.9 and 28870 at 39.2; the same three at 45.3, 47.4 and 52.6;
  28872 at 58.7 and 28871 at 60.8; 28870 at 72.0; 28866 at 84.1 (63 `[7]` with it and `[0]` 12.9 s later, as the
  first time); 28870 at 105.3; and 28864 again 117.5 s after the first (once whole and again as far as 59 s in,
  each action 117.3 to 117.9 s after its first). The timeline's sixteen points from 126.1 with `every: 117.5`; it
  was the first pass again every 103.6 s until then, a guess (core test
  `cape_westwinds_first_part_goes_round_as_retails_did`). The talks 33403, 33402 and 33424 came with each action's
  first use only (the script said them every time). 28868's third use on has the map effect (timeline 128, state
  64) with spots 3 and 5, then (2, 1) with spots 1 and 2, turn about (`PATTERNS_ROUND`).
* **Which row** 28864 uses is the one of the three **nearest the player** as the cast begins (the distance to the
  line through its four spots): the second in the four older runs' six uses and the first in the Paladin's three,
  nine of nine. The script always used the second. 28878's three come nearest first, furthest last (seven of seven:
  1, 2, 3 three times, 3, 1, 2 twice, 1, 3, 2 twice; the script took one of the first two orders at random.)
  `nearestRows` in the script.
* **Below 15 %** in the first part he leaves the clock as soon as he's free (his cast landed and its animation lock
  over): 28872, talk 33425 2.2 s after it, and 28873 every 6.15 s from 2.4 s until his health is at its floor. The
  six runs, by his health in the samples (the first write-up read it from the hits' own fields, which run ahead):
  14.9 % during a 28871, the leap 2.1 s after it landed (its lock); 14.5 % in a 28870's lock, the leap as it ended;
  13.8 % in the clock's own leap's lock, the next one as it ended in 28868's place; 15.27 % with him free and the
  leap 0.7 s later (14.6 % in the next sample); 14.4 % with him free, the leap 1.1 s later; and in the long run
  15.26 % as a round's 28868 began (no push) and 14.96 % half a second into it: he was free 5.1 s after it began,
  cast the round's 28870 5.2 s after it all the same, and leapt as that one's lock ended. So the line is 15, and a
  round's 28868 and the 28870 behind it go together (seen once). The script watches his health (`PUSH_BELOW`),
  waits out what he's doing (`BUSY_SECONDS`: each action's cast and lock; `BUSY_SPOTS_THEN_LINE` for that pair,
  and it looks again when the wait is over, since a cast begun meanwhile holds him longer) and restarts the
  timeline at 33425 (questkit test `test_cape_westwinds_push_waits_for_the_line_behind_the_spots`).
* **At 1 HP**: his cast stopped (ActorControl 15 `[537, 1, 28873, 0]`; `stop_cast`, where Kawari's 28873 went on and
  landed), untargetable, talk 33404 (at once in five runs, two of them inside a 28873's lock; in the Paladin's long
  run 2.8 s after his health was at 1, as the lock of the 28873 that had just landed ended: not explained, and the
  script goes at once), ActionTimeline 10500, 63 `[27]` at 1.5 s; at 2.45 s three of base 14582 (2501
  HP) and one of 14583 (5977 HP) where the player came in, standing; at 7.0 s talk 33405 and they **run in** (their
  first ActorMove at 7.2 s in every run) to four spots by the entrance, there by 10 s: 9283147 to (-683.2, 64.0,
  -806.7), 9283146 to (-678.8, 63.7, -807.9), 9082105 to (-676.9, 63.5, -811.7), 9082106 to (-678.7, 63.5, -815.6)
  (`sweep_bnpc` at 5.7 yalms a second); at 11.0 s they're targetable (ActorControl 54 `[1]`) and fight, with
  `0x10000001` and `0x10000002 [33421]`; talks 33406, 33407, 33429 at 14.1, 21.1, 28.1 s. Each of them only uses
  28884, 28885 (and 28886): **31 to 43** to the player over 181 hits (the first write-up's "113 every time" was the
  damage's kind byte, 0x71, read as its amount, and Kawari's four hit three times too hard for it). They **refuse
  Stun** every time (59 of 59 Holys: [Combat](combat.md)). He casts 28874 from the middle 43.4 s in
  and every 14.25 s. Each yells as it falls (13647, 13822, 13648, 13821); his NpcYell 13651 35.2 s after talk 33404, on the same
  clock as the talks (35.14, 35.22 and 35.17 s in three runs, with the first of the four falling at 32.0, 44.9 and
  19.2 s; the script had it 3 s after the first fell until 2026-11-17). Two more runs check the script since then
  (Bob's Chronofoil capture 9ba7d981: visit 0.6, lost 315 s in, and 0.8, won; fixtures `5060-9ba7d981-6.json` and
  `-8.json`): every other step was within 2 s.
* **The four down** (214.1): SetBGM 1; NpcYell 13809 and ActionTimeline 10502 at 5.0 s, talk 33409 at 15.1 s,
  ActionTimeline 10503 at 18.2 s, 63 `[0]` at 21.15 s, status 2056 (param 95) at 21.6 s, SetBGM 107 and NpcYell 13810
  at 22.2 s; at 26.2 s targetable again **at full health**, the commands with 33422, talk 33410.
* **Second part** (from 240.3): 28875 on the player at 4.1 s (535 and status 2656 for 3 s), 28877 at 9.3 and 28876
  at 17.5 (5.7 s casts; NpcYells 13650 and 13649 the first two times each), 28878 at 30.7 (talk 33426) and 5.07 s
  after it began three rows of the helpers' 28865, four seconds apart; 28876 at 43.8; 28872 and 28868 (talk 33427)
  at 60.0 and 62.1 with all four spots (timeline 512, state 256), again at 74.2 and 76.3 with four (2048, 1024);
  28877, 28876, 28877, 28878 at 88.5, 106.6, 125.8, 144.0. Both of the Paladin's runs kept this clock to the tenth
  as far as each got. Talk 33427 came with the first 28868 only. Status 2056 leaves him as his health reaches 1.
* **At 1 HP again**: ActorControl 537 with himself, the casts the helpers are in stopped (ActorControl 15 `[537, 1,
  28865, 0]` from each of four in 667a68c5; `stop_cast` for his and every helper's), untargetable, NpcYell 13811,
  ActionTimeline 10506, 63 `[5]` at 2.0 s; at 6.0 s SetBGM 1 and the director's **scene 3** (flags 0x08502403,
  cutscene 2874, then 0, 173, 0, 0), 47 s. As it ends: 63 `[0]` and **his health 13534** (55 %: from 1 within 0.7 s
  of the control, Kawari Witness), him in the middle 0.73 higher, facing north; the
  player put at (-680.02, 63.86, -810.64) 1.5 s on; at 6.0 s ActorControl 35 `[0, 10, player, 15]`, his 28879 on the
  player (status 3134) and 63 `[6]`; at 6.9 s a helper's 28880 on the player from 2.5 yalms in front of him
  (-686.75, 64.86, -813.90): **the Attract sheet's row 17**, which draws them to the helper; at 7.8 s targetable,
  talk 33414. This is the chain: 35 is the tether between them, 3134 holds the player where they stand, free to
  act, until they leave (the server's condition 43), and 28880 pulls them in ("The second test's marks", below).
* **The last part** (from 454.2): 28881 at once; a helper's 28882 beside him at
  4.1 s, which leaves **the ground there burning** ("The third test's marks", below); **28883 every 13.15 s** from
  9.5 s (4.7 s casts, 507-626), status 3008 on him from 7.7 s and one stack higher with each 28883 from the second,
  talks 33415-33419 with the first five; no auto-attack from him in it; status 2194 on the player from 7.8 s to his death (523.2). 3008, 2194 and
  28879's 3134 have no timer (Kawari Witness): 3134 stays on the player until they leave (it was given for ten
  minutes here).

`questkit battle-sim 5060`: six fixtures since 2026-11-18 (`5060.json`, `5060-9ba7d981-6.json`, the lost run, which
ends in scene 5 and `fail_quest_battle`, `5060-9ba7d981-8.json`, Connor's `5060-e834e436.json`, and the Paladin's
`5060-178b0de0-4.json`, lost, and `-6.json`); each run's talks, yells, spawns and the warp (38 in the first), to 2 s
(3 s in the long run, for its late talk 33404) (the fight begins at DutyCommence there, not scene 60000; a
cutscene's end is heard after retail's 47.4 s). **The helpers are matched too** since the Paladin's runs: every
fixture has `placed`, where each helper's cast came from on retail (184 casts in the six), and the players'
positions, so the script's rows and spots are held to retail's ([Questkit](questkit.md)). The first fixture's
health before the second floor was put right with it (32 HP had been written as the floor's 0.1 %). NPCs: `resources/dropins/territory_1049.json`, layer `CAPE_WESTWIND` (the boss, the four, one helper),
whose `appends` is **`territory/1049`**: the territory's own level wasn't known where it was written, so a drop-in
can name its territory instead of an LGB (`zone.rs`). Action scripts `actions/288/CapeWestwind*` (28864-28886).

**Every attack against the four runs** (2026-11-18, the second pass; Bob: "double triple quadruple check every
attack the boss makes with how it was performed in retail"). Where the player stood as each cast ended, and whether it
hit, against Bob's own positions and hits in the server's capture of his test:

| Action | Retail (four runs) | The server in Bob's test | Since |
|---|---|---|---|
| 28871 (2.7 s, on himself) | a circle of 7 round his middle: missed at 7.1 to 7.6 (seven), hit at 5.9 and 2.1 | hit at 7.2 and 7.4 (his hitbox and half a yalm added: 9) | the circle is 7 |
| 28877 (5.7 s) | a circle of 14: missed at 14.1 to 15.1 (five), hit at 10.3, 3.8, 3.1 | not reached | the same fix |
| 28870 (2.7 s) | a line 5 wide before him: missed 2.7 to 2.9 to its side (eight), hit at 2.0 | hit at 2.7 and 3.0 | the line is 5 wide |
| 28874 (2.7 s, from the middle) | the same line: missed 2.7 aside, hit at 0.5 and 1.2 | hit at 2.7 and 2.8, three of three | the same |
| 28876 (5.7 s) | everything before him, 30 wide: hit in front (6.4 and 9.2 ahead), missed behind and beside (nine) | not reached | the sheet's shape, unchanged |
| 28873, 28883 | everyone (hit at 4.7 to 11.1) | hit | unchanged |
| 28875 (2.7 s, on the player) | 526 to 691 and status 2656 for 3.5 s; 0.6 s after it lands SnapNextMove and he is 2 yalms from them (his next cast began 2.0 off in all four) | he stayed where he was | `onActionLanded`: `jump_bnpc` to 2 yalms from the player |
| 28878's rows | three rows of four 28865, four seconds apart, in the order 1, 2, 3 (three uses) or 3, 1, 2 (two) | always 1, 2, 3 | one of the two at random; **nearest the player first** since the Paladin's runs (below) |
| 28865 (helpers) | a circle of 7 on each spot, cast at no one; landing's animation target no one | the helper named | (the first pass) |
| 28869 (helpers) | a circle of 11 on each spot, marker 5.5 s into the 7.7 s cast | marker from the start; 7 damage | (the first pass) |
| 28881 | his health is 13534 (55 %) as the cast begins: first seen as 13425 after a 109 and 13461 after a 73 | 13373 as it landed, 3 s later | `HEALTH_LAST` 13534 at the cast; as the cutscene ends since the Paladin's runs (below) |
| 35 `[0, 10, player, 15]` | the player's own client moves them 5 yalms to him at once (their position updates) | sent | unchanged |

**The second test's marks** (Bob, 2026-11-18, on `3b964c5`: "It's closer, relatively speaking ... stage 3 after the
cutscene with the chain effect being the most obvious failure"; nine marks in the server's capture, read through
the harness beside retail's packets in his capture 178b0de0):

| Mark | What the server did | Retail | Now |
|---|---|---|---|
| "shield vfx now showing after update" (Bob afterwards: "I meant not working check the shield vfx, cause it was not working") | The director gave him statuses 680 and 2195 with param 0, by ActorControl 20, 5.0 s after the cast began for 7.76 s. | They are 28866's own effects (`0E 02 00 01 00 00 A8 02`, `0E 00 00 8A 00 00 93 08`): **680 with param 1 and 2195 with param 394**, on him 0.8 s after it lands for 7.0 s, himself their source, and taken off with those params. 2195's param is the shield that shows. | The action's script gives both with retail's params (`actions/288/CapeWestwindBoss_28866.lua`); the director's two are gone. |
| "still teleporting to ring end and ring center", and three more of "circle end to circle middle teleport" | Two things. Let go after a cast and its lock, he covered his whole path in one ActorMove (13.9 yalms onto the player's own spot, 85.8 s in). And his leap (28872) was an ActionEffect1 naming himself, with the move to the middle a second later the only thing to see. | He walks back in steps a third of a second apart. The leap is an AoeEffect8 at no one whose position is the middle; SnapNextMove and the move 1.1 s later; nothing else for its 2.1 s lock. | `stands_still` in both passes; the leap goes out as retail's (`aim_action`, `jump_bnpc` with speed 60 and his facing kept), and he stands through its lock ([Combat](combat.md)). |
| "he is showing his boss aoe in the right spot then shooting it in the wrong spot" | Kept in the middle while the four were out, he never turned: 28874's marker lay towards the player, his body faced 0.0. | An ActorMove with the cast's facing with every ActorCast. | `face_for_cast`. |
| "he used his ground effect during the stage transition" | 28874 went on every 14.25 s after the four fell: twice more, the second landing 2 s into the second part. | None after the last of the four fell, in six runs. | `afterAdds` stops his clock and his cast. |
| "third stage chain doesn't work in anyway like it should it should pull you to him, and freeze you in place only to attack" | The helper stood on the player and its 28880 was sent as a Knockback (the Knockback sheet's row 17): Bob was pushed 5 yalms away, walked where he liked, and stood 14 yalms off, out of 28883's reach. | The helper stands 2.5 yalms in front of the boss; 28880 is effect 32, the **Attract** sheet's row 17; the player's client brings them to it; condition 43 with status 3134 from 28879's landing until they leave. | `PULLED_TO`, `effects:attract(17)`, `modifiers::is_held_in_place`. |

Not played since. What the client does with condition 43 and with the leap's new packet is retail's by its bytes,
not by anything seen here.

**The third test's marks** (Bob, 2026-11-18, on `54add42`: "ok only a few things to fix I think the biggest is the
AOE damage circle effect that shows up around 50% to 48% ... it casts the burns enfeeblement on the person standing
inside"; four marks. The chain and the shield weren't marked: his last mark was made standing on the spot the
pull brings the player to.)

| Mark | What the server did | Retail | Now |
|---|---|---|---|
| "missing ground aoe damage zone" | Status 2194 on the player 8 s into the last part, with nothing to see and no damage. | 0.9 s after the helper's 28882 lands beside him, a **SpawnObject**: event object 2012827 where the helper stood (flags byte 5, arguments 0 and 0x00500003, the director its handler). Status 2194 on the player 0.6 s after the landing (ActorControl 20), and **ActorControl 1541 `[0, 142 to 157, 0xE0000000]` on them every 3.0 s** until he falls, the same for a Paladin, two White Mages and a Summoner. As he falls the object gets ActorControl 106 `[7]`, and is gone 3.1 s later. 3008's first stack on him comes with it (7.7 s), not with his first 28883. | `spawn_eobj` with retail's flags and arguments; 2194 with a tick of 150 from no one while the player stands within 5 yalms of it, off when they don't; the object's control and removal as he falls; 3008 from 7.7 s. |
| "attack still doesn't perfectly align with aoe" | No ActorMove with any cast: the turn added after the second test never went out ([Combat](combat.md), "An NPC turns to its cast"). | One with every cast. | Sent with every cast. |
| "boss is using melee when he shouldn't" | He auto-attacked every 3 s while kneeling with the four out. | No auto-attack between talk 33404 and talk 33410, nor in the last part (six runs). | `hold_attacks`. |
| "leap not perfect" | The leap's packet was retail's this time (AoeEffect8 at no one, the middle for its position, lock 2.1), SnapNextMove and the move 1.0 s later, the cast 2.5 s after the leap; he didn't turn to that cast (the row above). | The move 1.1 s later, the next cast 2.1 s after the leap, with its turn. | The turn. What else was off isn't in the packets I compared: Bob to say what he saw. |

How far the burning ground reaches was never seen (every retail player stood 1.4 yalms from its middle, chained
there): 5 yalms is a guess. That event object 2012827 draws the burning circle is read from its being the only
thing retail sent then.

**The Paladin's two runs** (2026-11-18, the third pass: Bob's capture 178b0de0, "fighting Cape Westwind on my tank
twice I died and then re-ran it to get some more data", with Kawari Witness's `facts.json`). What they showed wrong,
each found by setting the script's simulated run beside the new fixtures:

| What | Retail | The script until then | Now |
|---|---|---|---|
| The first part past 114.9 s | a round of 117.5 s from 126.1 (above) | the first pass again every 103.6 s (a guess) | the timeline's round |
| 28864's row | the row nearest the player (9 of 9) | the second, always | `nearestRows()[1]` |
| 28878's rows | nearest first, furthest last (7 of 7) | 1, 2, 3 or 3, 1, 2 at random | `nearestRows()` |
| Talks 33403, 33402, 33424, 33427 | with the action's first use | every use (33424 and 33427 every other) | first use |
| 28868's later uses in the first part | map effect (128, 64) with spots 3 and 5, then (2, 1) with 1 and 2 | the first two patterns again | `PATTERNS_ROUND` |
| The push below 15 % during a round's 28868 | after the 28870 behind it | as 28868's lock ended | `BUSY_SPOTS_THEN_LINE` |
| His health after the cutscene | 13534 with 63 `[0]` as it ends | 1 until 28881's cast, 9 s later | `set_health` in `onSceneFinished` |
| Status 2056 on him | gone as his health reaches 1 the second time (131.7 s) | never taken off | `lose_effect` in `lastStand` |
| Status 2656 (28875) | about 3 s (2.8 s by Witness's quarter-second looks) | 3.5 s | 3.0 s |
| Status 3134 (28879) | no timer, there until the player leaves | 600 s | no timer |

Also seen and agreeing with what was there: the second part's clock (both runs), the shield's counter (a helper's
28867 on the Paladin, parried, 48.2 s in), the loss (scene 5 and out), his shield's arc (blocked up to 23° off his
facing and landed from 44° in Witness's count: 45° still fits, and still isn't settled). What the Paladin took:
his auto-attacks for 112 to 124 and 28870 for 1631 and 1593, more than the White Mages' 82 and 1205 (the timeline's
`recorded_amounts` are still theirs).

Every lock, cast time, omen delay and aim in the timeline and `cast_aims.json` is the packets' own (the first pass).
One thing retail's packets have that Kawari's don't: each target's effects end with effect 27 and the action's ID
(`1B 00 00 00 00 80` and the ID) for most NPC actions that aren't auto-attacks (549 of the 872 NPC actions in the
captures always, 89 never, 119 sometimes: 870 in 542 of 14,190); what the client does with it for an NPC isn't known,
and it isn't sent.

**New director pieces** (2026-11-18, all reusable):

| Piece | What it does |
|---|---|
| `guard_front(npc, degrees)` | The NPC (actor ID or layout ID) holds a guard up in front of it, `degrees` to each side of the way it faces; nil or 0 lowers it (`Instance::front_guards`). A hit with damage from someone inside it does nothing: its damage shows as blocked for nothing (effect 6, retail's bytes), its statuses and damage over time don't land, and the script hears of it. A single-target hit and a player's area action alike (`action::guards_against`, `shown_to_a_guard`). Test `a_guard_takes_a_hit_from_in_front`. |
| `onActorGuarded(director, layout_id, attacker)` | A guarded NPC blocked `attacker`'s hit (an actor ID). Optional. |
| `play_scene(scene, flags, params, arg)` | `params` (the scene's parameters) and `arg` (the event's argument, 1 unless given) are new: retail's scene 5 as the player falls. |

**Guessed, unknown or not played**: what he does in the first part past 28871 at 114.9 s while above 15 % (round
again every 103.6 s here); how far to either side the raised shield reaches (45°) and whether he answers every
blocked hit (here each, no more than one a second); `0x10000002 [33420]` comes with DutyCommence here, retail's
before the opening scene; what ActorControls 63 and 35 and statuses 2056, 2656, 3134, 3008 and 2194 do (sent and
given as retail did, nothing more: if 3134 holds the player in place or 2194 strengthens them, that isn't played);
28874's damage (it landed twice, blocked and parried: 1350 is those by 28871's blocked share) and 28870's (once,
1205); 28883 hit a White Mage for 589 to 635 and a Summoner for 317 to 334 (614 here for anyone); 28875's small
move 0.6 s after it lands isn't played; retail's `[0x40000007, 0]` and `[0x40000007, 1]` at his death aren't sent; hitboxes; the map
effects need the duty's layout to have index 0 as retail's (nothing checks it here). Where each action reaches is the
Action sheet's.

### The Path Infernal's duty (InstanceContent 5066) (`content/questbattle/5066.lua`)

Quest 4798's battle ([Events](events.md#the-path-infernal)) is **InstanceContent 5066** (director 0x800313CA,
territory 1166, ContentFinderCondition 959), a quest's solo battle as Cape Westwind is: entered from the quest, begun
with DutyCommence, won into the quest's sequence 2, lost out to where the player came in from. Built on 2026-12-06
from **five retail runs**, all Bob's Chronofoil capture d9454551 (visits 0.8, 0.10, 0.12 and 0.14 lost, 0.16 won,
404 s from the pull), in five passes (the changelog's row). **Not played in game yet.** The script's header has every
number; this is what the battle is and what it needed.

* **Who is there** (drop-in `territory_1166.json`, all `nonpop`): the enemy (10069992, base 16356, 329450 HP), which
  never auto-attacks and stops 11 yalms from whom it's after (`PathInfernalEnemy_16356.json`); its ally (10085297,
  base 16357, 8673 HP: `PathInfernalAlly_16357.json`, his rotation from the five runs), whom it turns on 5 s in; a
  second of him in the middle, unseen (10085298); four of base 16463 (26252 HP) that stand in the arena untargetable
  until their part; fifty-seven helpers (base 9020, layout 0.) Every attack is a helper's cast: the enemy's own
  actions do nothing (107 action scripts, `actions/…/PathInfernal*.lua`: the enemy's, the helpers', the ally's and the
  player's three).
* **The dodge.** The player has two duty actions (ActorControlSelf 1512 `[23]`, 1513 `[33997, 0, 34790, 0]`, 1515
  `[1]`, 1516 `[1, 1]`: `director:control_self`). 33997 gives status 3709 for 2.0 s, and an attack landing on someone
  who has it leaves its own effect on them and nothing else (`effects:evaded_with(3709)`: retail's results had `[27]`
  alone, 51 of 51.) The director hears (`onActionEvaded`) and answers as retail did: ActorControl 1543 `[0]` from the
  player, status 3710 for 5.0 s (33997 is 34515 while it lasts), and talk 37914 with log message 10338 until the
  player has used 34515 once (`onPlayerAction`: once in each lost run, twice in the clear). An attack that must be
  dodged (its area is everything, or follows the player) is warned of by a helper's cast that gives status 3787 for
  2.0 s; as that ends the director gives 3711 until the dodge or the hit (`onActionLanded`, which a helper's action
  reaches with `effects:heard()`.)
* **The clock** is the script's (no timeline): ten actions in the first 90 s, the same to 0.1 s in the four runs that
  got there. At 97.5 s the enemy's health decides (64.2 % went on, 69.7 % did three more first: 65 here.) Then its leap
  to the east wall, four charges across the arena, and the **first quick time event**; nine more actions and a leap to
  the middle; the **second quick time event**; the **four** (the enemy away, the duty's gauge filling at 125 of 10000 a
  second, six spots twice, the ally's 36255 on all four); then 35083 every 25.4 s until its health is at 1.
* **Where its charge goes** (35037): to the wall's point, of twenty-four (every 15 degrees round the middle), nearest to
  where the line from it through the player meets the wall (135, -75 and -165 degrees in the captures, the line at
  133, -82 and -172.5.) Its helpers' 35038 is a lane from where it stood to there, 20 wide: the Action sheet gives a
  charge no length (CastType 8, EffectRange 0), so its area is from the caster to where the director aimed it
  (`ActionInfo::lane_to`, `director:aim_action` with the helper's actor ID.) 35056's four lanes are the same.
* **The quick time events** are the client's, and the server waits for it. The first: the event object 2013511 (layout
  10145856, GimmickAccessor 1113) becomes usable (ActorControl 106 `[0]`); the player takes it (`onGimmickAccessor`) and
  is walked to (-4, 0, 0) (`director:walk_in_event`: ClientPath 10154315, speed 150, argument 1, kind 6); the client's
  ClientTrigger 606 `[1]` as it gets there (`onWalkInFinished`) starts the event (QTEActivate, 0x80000008 `[0]`, then
  0x8000000A 4.0 s on), and its ClientTrigger 808 `[director, 0x80000002, 0]` ends it (`onDirectorTrigger`.) The
  second has no object and no walk: QTEActivate `[1]`, 0x8000000A 7.3 s on, and the client's `[…, 0x80000002, 1]`.
  Both answered 4.0 to 4.1 s after 0x8000000A on retail; a client that never does is given up on after 15 s (a guess.)
* **Checked** with `questkit battle-sim` against all five runs (`battles/5066.json` and `5066-d9454551-8`, `-10`,
  `-12`, `-14`): the talks and the scripted NpcYells, and **every helper's cast** (439 in the clear) from within a
  yalm of retail's spot and 2 s of its time, the charges' and leaps' by where they're aimed. The fixtures replay what
  the simulator had no way to before: the player's dodges (`evaded`), their own heard actions (`player_actions`) and
  what the client asked of the director (`client`: the object, the walk's end, the two answers.)
* **Guessed or unknown** ([known issues](known-issues.md)): what the fourteen attacks nobody was hit by take; a quick
  time event failed; the gauge full; the six spots past the second set; 35083's spots from its fourth use; the ally's
  health at 0 (it stops at 1); the ally's own lines with his attacks (unsaid); what the controls and statuses it sends
  do.

## Adding a quest battle

1. Record it on retail with Recorder 2.4 or later, ideally two or three times played differently, marking moments
   with `/krec mark`. Then `python3 tools/questkit battle <export.zip>`: who's in it (with their layout layer, instance
   name and AI settings), the waves and what preceded each, every NPC's targets with which explanations fit each change
   (counted), its actions and intervals, heals with how hurt the target was, and who never acted. The Duties tab has
   the director's sequence/variable changes; the Monsters tab the enemies' HP and skills.
2. Dump the battle's client script. It sits beside its quest's: `game_script/quest/<NNN>/<class>Btl_<number>.luab`
   (Trial by Water's quest is `ClsCnj003_00092`, its battle `ClsCnj003Btl_00092.luab`; Bob's search of 2026-10-27). When
   that isn't it, `kawari-questdump search ClsCnj003` (ArchonEngine ControlPanel: Quest Lab → Scripts that mention)
   copies out every client script that mentions the quest, under its real name. A battle script has the director's
   `OnSequenceNNN` (the duty objective, a message) and its own scenes: check the director script plays only those.
3. Add the NPCs to the territory drop-in as a `QB_…` layer.
4. Write `content/questbattle/<id>.lua` with the callbacks above; keep a timing table in its header (seconds from the
   fight starting, the director's scene 60000, not from entering).
5. Make its battle fixture from a Chronofoil capture of the run (`questkit chronofoil --battle N.V --out run.json.gz`,
   then `questkit battle-sim --make <id> --run run.json.gz`) and run `questkit battle-sim <id> -v` until it matches
   ([questkit](questkit.md#battle-sim)); CI holds it to that from then on.
6. Add any new enemy skills as action scripts (`resources/scripts/actions/`), see [Combat](combat.md). Give allies and
   enemies that fight with a class's actions a `rotation` in their timeline (questkit's report writes one per NPC),
   rather than fixed timepoints.
