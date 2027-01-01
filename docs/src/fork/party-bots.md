# Party Bots

Player-like NPCs that join you, follow your party's tank and fight by their class's role, so a dungeon can be run
without other players. Delivered in stages; this page describes what exists and what's planned.

| Stage | What | Status |
|---|---|---|
| 1 | `!spawn playernpc <class>`: a bot of any class joins you anywhere, follows, and fights by role; shown as another player (2026-10-23) | done (2026-10-21), untested in game |
| 2 | The Duty Finder fills the roles your party lacks with bots (a tank, a healer, two DPS), level synced to the duty; unsynced duties get none; bots in the party list | done (2026-10-22), untested in game: the party list as retail lists a Duty Finder party (Bob's capture of five Sastasha runs; no Duty Support run recorded) |
| 3 | Dodging area attacks, killing adds first, following each dungeon's rules (Sastasha first) | to do |

## The Duty Finder (stage 2)

**Roulettes** (QueueRoulette) roll only among the roulette's duties the queuing character, who is the party's leader,
has unlocked (the dungeon, guildhest, trial and raid bitmasks `unlock_content` sets) and whose ClassJobLevelRequired
their current class meets (`ZoneConnection::pick_roulette_duty`, `GameData::roulette_duties`). Before Bob's bundle of
2026-10-24 it rolled any duty in the roulette. With none to roll, nothing is queued (logged).

Entering a duty **alone** through the Duty Finder (or `!cf <id>`) fills the party with bots once you've loaded in
(`party_bot::fill_duty_party`, called from the zone-loaded handler; `JoinContent` marks the player in
`Instance::pending_duty_bots`):

* **Only level-synced duties of one party** (ContentFinderCondition's ClassJobLevelSync, and its ContentMemberType of
  one party of 2–8: `GameData::content_party_roles`). Unsynced duties, alliance raids and solo duties get no bots.
* **The roles you don't play**: the duty's tanks, healers, melee and ranged DPS (ContentMemberType), less your own
  place (a DPS takes a place of their own kind first). Sastasha: you as a healer get a tank and two DPS.
* **Each bot is a random base class of its role** (Gladiator or Marauder; Conjurer; Pugilist, Lancer or Rogue;
  Archer, Thaumaturge or Arcanist: the classes Kawari has scripts for), **at the duty's synced level**, with the best
  gear its class could wear at that level and a player's stats for it.
* **The party list** lists you first, as leader, then the bots: each with its actor ID, class, level, HP and MP, the
  zone, `sync_positions` 1, no entity or parent ID, then a PartyUpdate JoinParty, as retail's Duty Finder parties were
  listed (Bob's Chronofoil capture of 2026-10-22: five Sastasha runs; the PartyList as the duty's ZoneInit arrives,
  4 members, 456 bytes each). The bots' account and content IDs are made up from their actor IDs, and the party ID too
  (`0x00B1…` and the player's actor ID); the server keeps no party for it, so your `party_id` stays 0 and party chat
  and invites work as before. Leaving the duty dismisses the bots and sends an empty list with DisbandingParty, as
  retail does at the end.
* A party of real players goes in as before, with no bots.

What retail's Duty Finder parties showed (numbers only, the same capture): every member's level 18 in the list
(Sastasha's enemies are 15), HP 351–652; the list's order is the order members joined (you first when you were
first, last otherwise); PartyMemberPositions every 5 s; when a member leaves, a new list and PartyUpdate
MemberLeftParty (6) to the rest; at the end DisbandingParty (3) with an empty list, then an empty one again in the
city. Retail lists Duty Support members another way (ActorControlSelf per party slot, no PartyList): see
[Party NPCs](party-npcs.md#how-retail-spawned-and-listed-them).

## Bots and battle NPCs are kept apart

Everything bots do is keyed to the bots themselves (`Instance::party_bots`, the actors `spawn_party_bot` made), never
to a kind of NPC, so quest battle allies, enemies and other battle NPCs fight as before, from their scripts, drop-ins
and timelines, as retail's recordings show: `party_bot::update` only gives orders to `party_bots`; walking straight
where there's no navmesh path and regenerating between fights check `instance.party_bots` too; bots follow because
they're owned (`owner_id`, as pets are), not because of their kind.

## Spawning one

`!spawn playernpc <class>` in Say (any class's or job's name, without spaces or not, or its abbreviation, in the
server's language or English: `whitemage`, `White Mage`, `WHM`, `paladin`, `ARC`). The bot appears beside you and its
name and class are printed; it follows you, and joins your party when you invite it (below).
`!spawn playernpc dismiss` sends all of yours away. (It's a `!` debug command, not `//gm`: the client parses `//gm`
itself and only sends commands it knows, and it has no `spawn`; see [Tools and Debug Commands](tools.md).)

Bots are **shown as other players**: the standard since Bob saw it work in game (2026-10-23). The older looks stay as
a fallback:

* `kind=chocobo` or `kind=partymember` after the class shows that one bot the old way (see
  [What a bot is](#what-a-bot-is)): `!spawn playernpc PLD kind=chocobo`.
* `!spawn playernpc look <player|chocobo|partymember>` sets how bots are shown from then on, the Duty Finder's too,
  until the server restarts (`party_bot::set_default_look`); bots already there keep theirs.

Code: `servers/world/src/server/party_bot.rs` (`spawn_party_bot`, `update`), the command in `server/chat.rs`.

## When a bot dies

A dead bot **lies where it fell**, as a player does: `kill_actor` no longer fades it out and despawns it after 8 s as
it does every other NPC (before, it was gone before anyone could raise it). Then (`party_bot::tend_the_fallen`):

* **Raised** (anyone's Raise, Resurrection and the like, which offer the dead a revive, status 148): it accepts after
  2 s and gets up beside its raiser as a raised player does (`party_bot::raiser_position`, an ActorMove there first; the server's `revive_in_place`): 20 % of its HP and MP, Weakness
  (43, 100 s; Brink of Death, 44, if already weakened) and status 418 (5 s), and for everyone near, the raise's
  stand-up (ActorControl ZoneIn with its raise animation, as others see a raised player, then its mode back to
  normal). While 418 lasts it **uses no action** (`modifiers::holds_actions`: no heal, raise, rotation, brace,
  provoke or auto-attack; `npc_use_action` refuses one too) but walks, follows and dodges as ever, since moving
  doesn't end the protection and acting would (Bob, 2026-11-10; for a few hours that day it stood still too). No
  damage reaches it meanwhile ([Combat](combat.md): Transcendent). It carries on when 418 ends.
* **Under Causality** (514, The Striking Tree (Hard): every action costs its bearer 600) it uses no action either,
  auto-attacks included, and still walks (`modifiers::holds_actions`); the duty's script walks it from orb to orb
  until its third ends it. **Under Terror** (66) it does nothing at all (`modifiers::INCAPACITATED`) until its 40 s
  are over or one of Ramuh's lightnings lands on it ([Dungeons](dungeons.md#the-striking-tree-hard); 2026-12-15).
* **Not raised within 30 s**: it gets up by itself beside the one it follows, at full HP and MP, and carries on
  (spawned again there: clients forget it where it lay). Unlike a player returning to their home point, it gets no
  Weakness.

**Healer bots raise** (`party_bot::raise_the_fallen`): a healer bot whose class has learnt a raise Kawari has a script
for (Raise 125 for Conjurer and White Mage at 12; Resurrection 173, Ascend 3603 and Egeiro 24287 by ID, for when those
classes are bots) casts it, in combat or out of it and before healing, on the nearest dead member of its party (the
player it follows, or that player's other bots) within the raise's range (the Action sheet's, 30 yalms) that hasn't a
revive offered already and isn't being raised by another bot. A player accepts it as from anyone; a bot accepts by
itself. The bot stands still while it casts (Raise's 8 s), out of combat too.

**Keeping to the ground.** Where the navmesh has no path, a bot walks straight on (so it isn't left behind), and a
straight line between two points went under a rise in the floor: in Bob's Sastasha bundle of 2026-10-23 the tank
walked 2 yalms under the ground the player had just walked, its height falling evenly from 45.79 to 45.73 while the
floor rose to 47.8. Each step of a bot's (walking itself out of combat, and NPC walking in combat) was then set on the
navmesh's floor right under it, where there's one within 3 yalms (`Navmesh::ground_under`).

**Walking as a player walks** (2026-10-26). Where the navmesh's floor wasn't under them, that still left bots in the
air, under the floor and going up walls: in Bob's Copperbell Mines bundle of 2026-10-26 he dropped 30 yalms off a ledge (y 24
to −6); one bot stayed on it, going 3 yalms up and down the cliff face every half second, and two came down a straight
line through the air, 3 yalms a tick, with no ground anywhere near. Now every step a bot takes goes over the zone's
collision, the meshes the player stands on ([Combat: walking on the collision](combat.md#walking-on-the-collision)):
on the floor, up a step no higher than a player's, along walls rather than through them, and down off a ledge after
the player, landing on the floor below. Until a zone's collision has been made (with its navmesh, the first time the
zone is entered on a build with it), they keep to the navmesh's floor as before.

**Held up by a wall players don't have** (2026-10-27): in Bob's Copperbell Mines bundle of that day the three bots
never left the entrance. Each moved a yalm or two and stopped against something in the collision while he walked 40
yalms off, most likely the duty's entrance barrier, which is in the meshes `kawari-navimesh` reads but gone for
players once the duty starts (the bundle is the first run since the zone's navmesh was made again with its
collision). A bot the collision has stopped for `WALL_PATIENCE` (2 s) now goes on to where it was going when that's
on the navmesh (walkable ground), on the floor there, and the server logs it (`Party bot …: the zone's collision held
it up at … for … s`); off the navmesh a wall still stops it, so it doesn't go up the cliff after a player on a ledge.
Since 2026-10-27 (Bob's Tam-Tara Deepcroft bundles) a floor of the collision within a step of its feet counts as
walkable too, for where the navmesh has a hole, and a gimmick that's standing (below) never lets it through: it waits
there, as a player would (`Party bot at …: held up by the gimmick of event object …`).

**Gimmicks: barriers, doors and boss-room walls** (2026-10-27): in Bob's two Tam-Tara Deepcroft bundles of that day
the bots stopped short of the first room and the first orb for 42 and 81 s while he walked on, against "something I
was able to cross just fine". The `WALL_PATIENCE` way through didn't help: the next step had no navmesh under it. The
navmesh and the collision were built from every shared group in the zone's layout, including those an event object
controls (its LGB EventObject's `bound_instance_id`): the duty's entrance barrier (the Copperbell Mines' hold-up), the
barriers the first two orbs take away (2001697, 2001698) and the rooms' walls, which the director hides at the start
(`hide_eobj`), as the client takes them away for players with the object. Now `kawari-navimesh` tags those triangles
with the event object's layout ID and leaves them out of the navmesh (which went round, or stopped at, them for good),
and each instance takes an object's gimmick out of its own collision as the object is hidden or removed
(`hide_eobj`, `delete_eobj`, the entrance circle at the duty's start, or hidden from the start) and puts it back when
it's shown (`show_eobj`: a boss room sealing). A standing one stops bots and enemies as it stops players; one that's
gone doesn't. The server logs each (`The gimmick of event object … is gone from this instance's collision`), and the
navmesh tool how many it found. The collision file is version 2, so every zone's navmesh and collision are made again
the first time it's entered on this build.

**Only the director's gimmicks are walls for good** (same day, Bob's next Copperbell Mines run): a gimmick standing that
the director never touched (9288834, by the first lift) held all three bots until they were put beside him, though he
walked through it: some shared groups an event object controls aren't solid for players at all (a lift's, a door's
in its open state). Now only a gimmick the director has put up (`show_eobj`: a boss room sealing; `Walk::sealed`,
`Instance::seal_gimmick`) stops a bot for good; any other standing gimmick is a wall like the rest, with the
`WALL_PATIENCE` way past it, and the log says so (`held up by the gimmick of event object …, which the director hasn't
touched; on past it`).

**They fight as experts** (2026-11-27, Bob's run of the Praetorium's last boss: "the DPS of the bots are terrible and
inefficient nothing like a player ... make them experts with quick decisive reactions and perfect understanding of
their actions"). Against retail's party in capture 35e30205 (a Gunbreaker, a Samurai and a Machinist with Bob, about
180 damage a second each on the boss and on the four, the four down 21, 27, 47 and 53 s in), Kawari's Dark Knight,
Reaper and Dancer did 167, 85 and 71 a second on the boss and half that on the four, which went 66, 75, 80 and 101 s
in, past the gauge's full. What the server's capture of the run showed, and what changed:

* **The Dancer never danced.** Its steps and finishes (Emboite to Pirouette, Single and Double Standard Finish) are no
  player actions of their own (the hotbar's Standard Step turns into them), so they weren't among what the bot knew
  (`class_actions`): its rotation chose them, `bot_choice` found them unknown, and it stood out each Standard Step's
  15 s (84 s of 145 on the boss, 50 of 100 on the four). A job with a rotation script now knows its job's non-player,
  non-PvP actions with server scripts up to its level as well (`GameData::class_followups`, `is_followup`).
* **The melee bots used their ranged attacks on the four** (the Dark Knight's Unmend 31 times, the Reaper's Harpe 32):
  they stood at the four's edge, but `View:in_melee` took 6 yalms middle to middle, which their model's hitbox puts
  beyond. The rotations' `b.distance` is from the target's edge now, as for a player's hitbox
  (`rotation_distance`); for a hitbox of 0.5 it's as before.
* **They split over the four**: the tank took one (each was on one of the party's hater lists, and it provoked them in
  turn), the others another. The director has the party take them one at a time round the room (`focusNextPhantom`,
  `PHANTOMS_IN_TURN`); a tank with nothing after it goes for the director's focus with the rest, and no enemy whose
  auto-attacks the director holds is one to provoke.
* **They kept hitting ones at 1 HP**, which wait up to 2.2 s to go: an enemy held at its health floor and at it, or
  untargetable, isn't one they fight (`worth_attacking`).
* **Area attacks counted the director's helpers** (`near_target`/`near_self` for the rotations): only what an area
  attack would hit counts (`beyond_area_actions`).
* **Quicker reactions**: dodges set off 0.2-0.4 s after a cast starts (`REACTION_SECONDS`, 0.5-0.9 before), and the
  tank answers a loose enemy in about a second.

* **Out of reach, they use what reaches** (Bob, 2026-11-27: the idle stretches are the bots dodging "and just stand
  there for a second or two ... players ... would also try their best to use distance attacks if they can't get in
  close"). A bot with a rotation script uses it from up to 26 yalms of its target's edge (`BOT_ROTATION_REACH`), not
  only within its attack range; what it picks must reach from there (`out_of_reach`, from the sheet's Range: -1 the
  weapon's, a melee weapon's 3 yalms between the edges and a bow's, gun's or chakrams' 25 (`weapon_range`), plus the
  half-yalm a client allows; taken as 3 for every job, the Machinist bot only auto-attacked from more than 4.5 yalms
  off: Bob's mark of 2026-11-27, "Cea Moloyn is doing nothing", 29 s after Hypercharge and minutes at a time through
  the Praetorium). So a melee bot kept off its target
  (out of an area attack, or by its rows) uses its ranged attack (Unmend, Harpe, Tomahawk, Enpi and the rest, which
  each script already picks when `View:in_melee` says no), and `View:in_melee` agrees with the server: 4.5 from the
  target's edge as `b.distance` measures it (6 middle to middle before, which let a script choose a weaponskill that
  couldn't reach). Auto-attacks and the timelines still need the attack range. After an area attack goes off a dodger
  stays 0.3 s (`LINGER`, 1.3 s before, as retail's players did) before going back in, acting from where it is.
* Test `party_bots_fight_as_experts`; `PraetoriumFourInTurnTest`. Not checked in game; how much quicker the four go isn't
known until Bob's next run.

**They wait while their player arrives** (2026-11-26, Bob's mark in the Praetorium: "bots did not wait for all players
to leave the cutscene before attacking"): a player a director moves within a duty (`warp_player_within`) is `arriving`
until their ZoneIn, at most `ARRIVAL_PATIENCE` (20 s); meanwhile the bots and the enemies wait, as before the duty begins
(`Instance::everyone_waits`). The Praetorium's last boss came during Bob's loading screen after cutscene 118 and the
bots fought it without him.

**A gimmick no one spawns has floors but no walls** (2026-11-26, Bob's mark in the Praetorium: "bots got stuck on
barrier untill the 2 second fallback kicked in ... that's not acceptable"): the Praetorium's collision has the gimmicks of
event objects in layers its own layer set doesn't turn on (the old Praetorium's), which the world server never spawns
and retail didn't either (capture 35e30205). One, 4305499 (EObj 2000824) at (-184.6, -2.1) on the way west from the
second boss, held the bots for `WALL_PATIENCE` though Bob had walked through it; another, 4334405, is the last boss's
floor, which everyone stands on. So the client has such a shared group as its layout leaves it, and what's known says
its walls stop nobody and its floors hold. `Zone::layer_eobjs` lists the event objects in the territory's layers that
are on; any other object's gimmick is marked unspawned in each instance's collision (`Instance::mark_unspawned_gimmicks`,
`Collision::set_gimmick_unspawned`): its walls are no obstacle (unless the director puts it up: a map effect's barrier
is no event object's), its floors stay; and `kawari-navimesh` builds those floors into the navmesh (the last boss's room
had none). The log names them as each instance is made. Test `an_unspawned_gimmick_has_floors_but_no_walls`.

**Not off a ledge its way doesn't go** (2026-11-02, Bob's Haukke Manor bundle): a bot steps down only as far as its
path goes down and 3 yalms more (`npc_behavior::path_max_drop`), not as far as a player can drop. The tank bot, cutting
a corner of its path at (-32, 0, 45) into a sunken space beside it (floor at -3.2: Kawari's collision had no railing
there, as its invisible walls are simple shapes, in the collision since the same day), went on down to the cellar 18.8 yalms under the player, with the enemies after it. A duty's director shows its
closed doors at the start (Haukke Manor's `f1d2_re`) so they're sealed gimmicks, which bots and enemies don't walk
through; the tank had gone up through the locked stairs right after the player was refused.

**Through the grating** (same run): in Kottos' arena the bots dropped through the metal grating onto the floor 2
yalms below, one step at a time, where Bob walked across it (y −9.93 to −11.95 between two ticks). The collision asked
for the floor at the walker's centre only, and the grating's holes let that through. Now a walker stands on the highest
floor under its body's edge (`radius` out, eight ways round) where the floor at its centre is more than a step below
(or missing): a body as wide as a player's doesn't fall through a gap narrower than itself; at a real ledge it goes
over once its centre is past the edge by its radius (`Collision::body_floor`, also used to settle a bot that's put
somewhere).

**Open doors, and seeing whom it acts on** (Bob's Haukke Manor bundles 20261103-051638 and -051833): the bots stopped
at doorways Bob walked through, 40 s at the hall's east door (x 49, z 36) and 51 s at another (x 16.5, z 69.3), then
went on through the wall after their patience; and with no navmesh through those doorways, a path to him ended at the
nearest edge and the rest went straight, through walls and down the sunken space by the west wing towards the cellar.
Every door's shared group (`sgbg_f1d2_a1_door1.sgb` and its kind) was shut in the collision and the navmesh: a box 4.6
yalms across and 10.5 high in the doorway, the door's closed collision, though the layout places most of them open
(`BG_a1_open_door`, `DoorState::Open`). Now `kawari-navimesh` leaves that box out of a door placed open (collision
version 5, so every zone's navmesh and collision are made again), and a bot whose patience runs out goes on only where
no gimmick the director put up stands between, and onto a floor no deeper than it steps down (the navmesh's floor 3
yalms down is another storey.) Bots (and enemies) act only on whom they see ([Combat: line of
sight](combat.md)): out of sight they walk on until they do; a healer doesn't heal, nor the tank pull, through a wall.

**What a glamour put on** (same day): each bot's glamour now logs the pieces it wears (item, EquipSlotCategory, model,
stains) and the ones it left out and why (`Party bot glamour "…": wears …; left out …`). Bob's Elezen Pugilist in
"keeper of the lilacs" showed no feet (feet model 0x19A, variant 1 in his SpawnPlayer); which piece that was isn't in
the bundle.

**Catching up** (2026-10-27): out of combat, a bot more than 25 yalms (any way, `CATCH_UP_DISTANCE`) from the one it
follows for 3 s (`CATCH_UP_AFTER`) is put beside them, in its formation spot on their floor (or where they stand):
ActorSetPos, then ActorControl ZoneIn with the warp-in effect, and a log line (`Party bot …: … yalms behind … put
beside them`). Bob's next Copperbell Mines run (same day) got the bots past the entrance and then left them at the top
of the first lift, which goes 30 yalms down: there's no walking after a lift. How retail's Duty Support members come
down one isn't recorded (with the party, or after it), so the 25 yalms and 3 s are guesses.

## Sent on with their player (2026-11-23)

A director that sends the players somewhere (`director:warp_players`: a device, a cutscene's end) sends each one's bots
with them, each to its corner of the diamond round where they're sent, facing their way, on the floor there
(`party_bot::spots_beside`, `warp_beside`: ActorSetPos and ZoneIn as a bot catching up, its path and walling
forgotten). Bob's mark in Castrum Meridianum: "player NPCs didn't go with me on teleport normally on duties like this
if a character is teleported then every character is teleported save some rare exceptions": the cutscene before the
last room sent him in, and his three bots stayed outside its walls, 24 yalms off (inside `CATCH_UP_DISTANCE`) and
walled for 110 s. Which exceptions Bob has in mind isn't known. Test `a_players_bots_go_with_them_when_a_director_sends_them_on`.

## Bots kept as friends

A bot sent a friend request is **kept**: `party-bot-friends.json` in the server's data folder (beside `world.db`,
`/kawari/data` in ArchonEngine ControlPanel's container; kept out of git), by your content ID: its made-up content ID,
name, class, look (its 26 customize bytes as hex) and glamour (by name), and when (`server/bot_friends.rs`). A bot isn't
a character, so there's no row for it in the database's friend table:

* **The friend list** adds your kept bots after your other friends (`refresh_friend_list`), each online, in your
  zone, at level 100, with the context menu, so the client offers *Invite to Party* on them.
* **Invite to Party** on a kept bot that isn't with you **calls it**: it appears beside you, the same name, class,
  look and glamour (if the glamour list still has it; otherwise none), at the duty's synced level when you're in one
  (100 otherwise), already in the party, and the invite is accepted as for a bot that's there. Its content ID is the
  same each time (`PartyBot::content_id`), so the friend list's entry, the party list's and the character are one.
* **Remove from Friend List** forgets it (the file loses it; FriendRemoved to you).
* **A world bot** ([World Bots](world-bots.md)) is kept the same way when you send it a friend request, with its own
  made-up content ID (`0x00B2…`, which `bot_friends::is_bot_content_id` takes as a bot's too); a crafter or gatherer
  is kept as one of the fighting jobs (since 2026-11-11.)

## Party, and examining a bot

Bots are characters to the client, so its menus on them work (`party_bot::handle_bot_party_messages`):

* **Invite to Party** on one of your bots (from its menu, or the party finder's): it accepts at once, as a player
  would. You get the invite's result, then *invite accepted*, then the party list with it and a PartyUpdate
  JoinParty naming it (the leader executes, the bot is the target, as a real join is sent). `!spawn playernpc` bots
  start outside the party (`PartyBot::in_party`), the Duty Finder's inside. Refused (*That player is already in
  another party.*) while you're in a party of players (bots can't join one the server keeps), past eight, or when
  it's already in. How it gets there: no character has the invite's content ID, so `send_social_invite` hands it
  to the server as `ToServer::BotPartyAction` rather than giving up. The client's invite from a character's menu
  carries **only the name** (content ID 0, world 63; Bob's bundle of 2026-10-23, where the first version, which
  matched content IDs only, ignored it), so a bot is found by its made-up content ID or, with 0, by its name among
  the inviter's bots; a friend request carries the content ID.
* **Kick** a bot from the party list: it leaves and goes (dismissed); the list without it and MemberKicked naming it.
  The bot is found by the kick's content ID, or by its name (as the invite is) when the ID matches none.
* **Add to Friend List** on a bot: it's kept as your friend (below) and accepts at once (the invite's result, then
  *invite accepted*, of the pending-friend kind, as Kawari sends a player's acceptance).
* **Send Tell** to a bot: it answers by tell. `dismiss`: it goes (and leaves the party, MemberLeftParty). `leave`: it
  leaves the party and keeps following. Anything else: it lists these. The chat connection finds no character by
  the name, so it hands the tell to the server (`ToServer::BotTell`), which answers as the bot (its tell is sent
  from the bot's actor, with its made-up content ID), or with the usual *not found* when it's none of your bots.
* **Leave Party** or **Disband Party**: every bot in it goes, and the list empties (DisbandingParty).
* **Promote** a bot to leader: ignored (a bot can't lead).
* **Changing zone** (2026-10-28): the bots in your party go with you, into a duty too, and are listed again where
  you arrive ([Duty Finder Settings](duty-finder.md#your-party-goes-in-with-you)); bots following you outside the
  party stay behind and leave.

A party of bots is none the server keeps (your `party_id` stays 0), and **Kawari's party code panicked on party 0**:
`PartyMemberKick` and `PartyChangeLeader` unwrap the party (*Why are we trying to do party operations on an invalid
party?*), so kicking a Duty Finder bot or making one leader would have stopped the server. With `party_id` 0 the
connection now sends these four to the bots' code instead.

**Examine** (the client's trigger 300, `ExamineCharacter`, with the target's actor ID) went nowhere: Kawari answered
every Examine with a blank window named "test". The server now answers (`ToServer::ExamineCharacter`), from the one
examined as retail does: for a bot its class, level, gear (each piece, the glamour over it, both dyes), average item
level, look, models and stats; for a player what their spawn shows (class, level, title, models, look; their items
and stats aren't on the server's side, so those are left empty). The layout (`party_bot::examine_bytes`), read from
13 ExamineCharacterInformation packets in Bob's Chronofoil captures (2026-09 and 2026-10, numbers only), each matched
with the same player's SpawnPlayer and the Item sheet:

| Offset | What |
|---|---|
| 0 | 4, then 1 (once 0), the class, the level |
| 6 | the title (u16) |
| 8, 9 | Grand Company, its rank |
| 10 | unknown (0, 2, 3, 5, 6) |
| 16–24 | 0, 0xFF×8 or a value (a free company?) |
| 32, 40 | the main and off-hand weapon models (u64, as in the spawn) |
| 50 | unknown u16 (57 in most; 78, 407) |
| 72 | the average item level (u16: 790 at level 100, 201 at 60, 7 at 23): the twelve gear slots' item levels each capped at ParamGrow[level].ItemLevelSync, a two-handed weapon counted twice, / 12, for the 6 examined players below level 100 (the cap lowered 4 of them: 215 → 201 at level 60); the 2 at level 100 weren't capped (790 and 775, above level 100's 690). Kawari's bots: `EquippedStorage::calculate_item_level`, uncapped (their gear is their level's); it counted a one-handed weapon without a shield twice before 2026-10-25 |
| 80 | 14 equipment slots of 40 bytes, in the equipment's order (main hand, off hand, head, body, hands, belt, legs, feet, ears, neck, wrists, right ring, left ring, soul crystal): the item (u32), its glamour's item (u32), the crafter's content ID (u64), 1 for high quality, a byte, five materia (u16 type, u16 grade: 16 and 11 in one), the two dyes |
| 640 | the name (32 bytes) |
| 672–704 | 0 in all 13 |
| 704 | the look (26 bytes, as in the spawn) |
| 732 | the ten gear models (u32 each) |
| 772 | their second dyes (10 bytes) |
| 782 | the two facewear IDs (u16 each: 460 in one) |
| 816 | the stats, as PlayerStats' first 30 (strength to perception: a level 60 Dancer's 199, 800, 783, 189, 174, 218, HP 8863, MP 10000, …) |

The packet is 944 bytes (Kawari's `ExamineCharacterInformation`, whose two unknown arrays are these two parts).

## What a bot is

* **Shown as another player** (since 2026-10-23, the standard; Bob saw them as players in game the same day). To the server a bot is the same
  owned battle NPC as below (sub-kind 3), so its fighting, following and everything keyed to `party_bots` is
  unchanged, and enemies, pets and area attacks treat it as before; only what clients are sent differs. The actor
  holds `shown_as_player` (`ShownAsPlayer`: its account and content ID, the leader's world and content handler), and
  `NetworkState::spawn_existing_actor_message`, the one place an actor's spawn is made for a client, sends a
  **SpawnPlayer** built from its NPC spawn as it is then (`party_bot::player_spawn`), laid out as retail's Duty Finder
  members' are. From Bob's Chronofoil capture of five Sastasha runs (2026-10-22), the other three members'
  SpawnPlayer, numbers only:

  | Field | Retail's members | A bot's |
  |---|---|---|
  | Object kind | Player (1, sub-kind Player) | the same |
  | Owner, tether | 0xE0000000 (none) | the same |
  | Content handler | the duty's (`INSTANCE_CONTENT`, 4 in Sastasha) | the leader's (the duty's in a duty, none outside) |
  | Display flags | 0x40000 with INVISIBLE (they spawned while the duty loaded), plus each one's own hide-head and visor | 0x40000 |
  | Battalion, ModelChara, BNpcBase, BNpcName, layout ID | 0 | the same |
  | Online status | each one's own (Party Leader, New Adventurer, Mentor) | Party Member (37) |
  | Current and home world | each one's own (40, 65, 57; one on 57 from 405) | the leader's home world |
  | Account and content ID | real ones | the party list's made-up ones (`0x00B0…` and the actor ID), so the list's entry and the character are one |
  | Title, voice, the two bytes after the GM rank (1–3, 9–11) | each one's own | 0 |
  | Level, class, HP, MP | synced (level 18), MP 10,000 | the bot's |

  Its actor ID is drawn from 0x10000000–0x1FFFFFFF, the range every player's has in Bob's captures (NPCs' are
  random), and not already used in the instance. A bot has no character in the database, so the client's requests
  that look one up, *View Search Info* (`RequestSearchInfo`, by content ID) and *View Adventurer Plate*
  (`RequestAdventurerPlate`, by actor ID), are now answered with nothing when there's no such character, rather than
  panicking the connection as the lookups (`unwrap`) would have.
* **Its SpawnPlayer's online status, title and pose** come from `ShownAsPlayer` (2026-11-11): a party bot's are Party
  Member, none and 0; a world bot's ([World Bots](world-bots.md)) its own.
* **Or an NPC with a player's look** (`kind=chocobo`, as before), spawned as retail spawns a **chocobo companion**: a battle NPC of sub-kind 3
  (`Chocobo`), owned by the player (`owner_id`), its name in the spawn's text and no BNpcName (`name_id` 0), character
  data flags 0x1, no display flags, battalion 0 (your side), ModelChara 0 (a human model built from its customize data
  and gear). Its nameplate then shows its name (Bob, in game, 2026-10-21). Retail's party-member NPCs (Trust, six in
  Bob's Chronofoil captures in territories 822 and 884) are sub-kind 9 (`NpcPartyMember`), owned, display flags
  0x40000, character data flags 0x2 and a BNpcName; spawned that way (`kind=partymember`) a bot's nameplate shows
  only "Lv100", since for that kind the client takes the name from the BNpcName. Player area attacks don't hit
  bots (they only hit `Enemy` NPCs).
* **A random look, of any race.** Each bot is one of the races, clans and sexes the character creator offers
  (CharaMakeType's rows, read from the game at runtime: every race, Hrothgar and Viera of both sexes too), with a
  face, hairstyle and ears or tail from that row's own lists (`GameData::creator_looks`): a menu's `Customize` is the
  look's byte it sets (5 face, 6 hairstyle, 22 ears or tail), its options the values (an option over 255, an icon's
  ID, counts 1 up to the number of options), and a hairstyle option is a CharaMakeCustomize row whose FeatureID is the
  byte. Other features and colours are random within the creator's smallest ranges. Without the creator's data, the
  first six races and faces and hairstyles 1–4, as before. (Workspace icarus features `CharaMakeType`,
  `CharaMakeCustomize`.)
* **Fighting from the target's edge** (2026-10-28): a bot's fighting distance (and a party NPC's reach for its kit)
  counts from its target's hitbox, not its middle, as retail's Duty Support members fought Ifrit from 6.5, 7.6 and
  13-15 yalms of his middle with his 3.5 hitbox; a melee bot (not the tank) stands behind what the tank holds, 2
  yalms beyond its edge (`MELEE_BEHIND`, `Placement::behind`), out of its frontal cones. Area attacks a director's held
  helpers cast are dodged as an enemy's are (`dodge::dangers`).
* **Only gear its race and sex may wear.** Every item's EquipRestriction is a row of EquipRaceCategory, which says
  which races and which sexes may wear it (everyone, one sex, or one race's own gear). A bot's best gear leaves out
  what its race and sex may not wear (`GameData::wearable_restrictions`, `best_gear`), and so does its glamour: such a
  piece is left out and the slot keeps its gear's look. There's no model of another race's gear for it, so it showed
  as nothing (Bob's 2026-10-23 bundle: a Viera in a Miqo'te loincloth). The look is now chosen before the gear.
  Until 2026-10-27 none of this worked: EquipRaceCategory has no text, so its file is in no language
  (`EquipRaceCategory_0.exd`), and read in the server's (`_0_en`) it wasn't found and the set came back empty, which
  lets everything through (Bob's bundle of that day: a Hyur Highlander woman in "honeycrisp" with legs item 3303,
  EquipRestriction 11, Miqo'te women only, showed no legs). It's read in no language now, as CharaMakeCustomize (the
  creator's hairstyles) is; a warning says when it can't be read at all.
* **Hats a race can't show are hidden.** Viera and Hrothgar wear their own hat models, and can't wear the rest; the
  client then shows a stand-in (Bob's 2026-10-23 bundle: a Viera Pugilist's glamour hat, model 13). A Viera or
  Hrothgar bot whose head model has no file for its race and sex
  (`chara/equipment/e<model>/model/c<code>e<model>_met.mdl`, code 1501/1601 Hrothgar, 1701/1801 Viera) gets the
  hide-headgear display flag (`HIDE_HEAD`, as the headgear button sets), kept in its player spawn. Retail doesn't do
  this for players: in 3,532 players' spawns from Bob's Chronofoil captures, Viera and Hrothgar had their hat models
  sent as anyone's, the flag set only when they hid it themselves (about a third), so the client hides what it can't
  show itself.
* **A made-up name:** two words built from syllables (not the game's text), within retail's 20 characters.
* **Level 100** (`BOT_LEVEL`) with **the best gear its class can wear at that level**, found in the Item sheet at
  runtime (`GameData::best_gear`): for each slot (weapon or two-handed weapon, off-hand, head, body, hands, legs, feet,
  ears, neck, wrists, two rings) the item of the highest item level whose ClassJobCategory includes the class and
  whose LevelEquip is at most the bot's level, rarity then the newest breaking ties; PvP gear left out; no off-hand with
  a two-handed weapon; two of a ring that isn't unique, otherwise the best two. Up to level 50 its item level is at most
  its level (A Realm Reborn's gear is the level it's worn at; since 2026-11-10: later items that any level may wear,
  with item levels far above, made level 43 Duty Finder bots 5736, 4345 and 3919 HP in the Stone Vigil, where retail's
  party members at 41 had 2422, 1662 and 1678, capture 1cefedf4, and a level 41 White Mage's Cure II took eight casts
  to fill the tank, bundle 20261110-134029). **At 50 it's 130** (since 2026-12-05, `GameData::bot_item_level_cap`):
  the cap is retail's own sync for the level, ParamGrow.ItemLevelSync, which is the level itself up to 49 (so nothing
  changes below 50) and 130 at 50. With item level 50 gear the seven bots in Bob's run of Thornmarch (Hard) had 2209
  to 2514 HP (the tanks 3510 and 3587) against hits of 1700 to 1800 and 1100 after; the others of retail's party
  there had 5636 to 6437 (tanks 6416 to 8772; Bob's captures a6893e03 and af05916c). **A job that begins above the
  bot's level** (ClassJob.StartingLevel: a Sage or a Gunbreaker at 50) has no weapon of its own to equip yet and
  was given whatever anyone may hold (the Sage an item level 1 one, the Gunbreaker a level 30 one): now its first
  own weapon, counted as synced to the cap (`bot_parameters`: `weapon_damage` and `equipped_item_stats` with the
  sync, as a synced player's). Above 50 there's no cap (as before), so that weapon counts in full there: unchecked.
  Not run against the game's data here (no game install in a session): the join line in the log gives each bot's HP
  and gear.
* **Hit as a player is.** Enemies' hits on a bot are scaled as their hits on players, with a player's defences (its
  class's and statuses'); until 2026-10-23 they were unscaled, NPC against NPC, about eight times as hard (see
  [Combat](combat.md#enemy-damage-to-players)).
* **A player's stats.** The same formulas as players' (`use_retail_formula`, `perform_calculations`, the gear's stats
  as high quality, `calculate_potencies`): its class's modifiers, its tribe, level 100 and that gear, so its HP, damage
  and healing are a player's. 10,000 MP.
* **Its class's actions.** Every player action of the class (or its base class, for a job) learned by its level
  (Action sheet: IsPlayerAction, ClassJob, ClassJobLevel; no PvP or role actions) that Kawari has an action script for.
  Kawari's scripts cover levels 1–50 of the base classes and White Mage (see [Combat](combat.md)), so a level 100 bot
  fights with those for now; once synced to a level 1–50 duty that's its whole kit anyway.

## How it fights

Every server tick (500 ms), before NPCs move, `party_bot::update` tells each bot what to do:

* **Movement.** Where the navmesh has no path (none around Summerford Farms' houses), a bot walks straight to where
  it's going, as NPCs in content do; out in the world other NPCs give up, and bots stood still while you walked off
  (Bob's 2026-10-21 bundle: 550 failed paths, both ends off the mesh).
* **Out of combat** each bot has **its own spot in a sideways diamond around you**, as retail's Duty Support members
  kept (see [Party NPCs](party-npcs.md#out-of-combat-the-diamond)): the tank in front, the healer behind, the damage
  dealers either side, you in your own role's corner (`diamond_spots`: with you a healer, the tank 2 yalms ahead and
  the damage dealers 1 ahead and 1.72 aside), turned with the way you face as you move: turning on the spot leaves it
  where it was (`FORMATION_MOVED`: the facing is taken only while you've moved 0.1 yalms since the last tick,
  `Instance::formation_facings`; it used to turn with you, so the bots reshuffled every time you looked round, Bob
  2026-10-26); bots beyond the diamond's four corners stand
  in rows of three behind it. (Until 2026-10-23 they stood in a formation behind the party's tank, `FORMATION`: 35°
  either side of straight behind at 2.5 yalms, and so on.) It walks to its spot
  when it's more than 0.6 yalms off and stops there. Out of combat **the bot walks itself** (`PartyBot::walking_itself`):
  `party_bot::update` keeps its path, moves it along it at NPCs' running speed (6 yalms a second, 3 a tick) and sends
  the ActorMove, and NPCs' own walking (`npc_behavior`) leaves it alone until it fights, when that takes over to chase
  its target. While you move it **walks with you**: its path is re-aimed at where its spot is now, from where it
  stands (the navmesh, straight on where that stops), every tick (`REAIM_EVERY`, half a second; once a second until 2026-10-26) and only when the spot has
  moved a yalm from the path's end. (The first build had every bot walk to within 2.5 yalms of the same person, so
  they ended up on top of each other; the next threw its path away each time the spot moved a yalm, which is every
  tick while you run, so bots only set off once you stopped; the one after left both its own code and NPCs' walking
  steering it, and NPCs' walking pulled it back along its old path, so it went to and fro at its spot: Bob's
  2026-10-21 bundles and testing.) It regenerates 10 % of its HP every 3 s between fights.
* **In combat**: anything with you or a bot on its enmity list is fighting the party.
  * The **tank** plays as the player tanks in Bob's Chronofoil capture of five Sastasha runs (2026-10-22) did; the
    three runs by other players (Paladin, Marauder, Warrior) give the numbers:
    * It answers each enemy that's after someone else after one of those tanks' reaction times (`TANK_REACTIONS`: 54
      of them, 2.9 s the median, from an enemy hitting someone else to the tank's next action hitting it), a little
      quicker since 2026-10-26 (each scaled by `TANK_REACTION_SCALE`: 0.6, 1.7 s the median, Bob found the bots slow;
      0.35, 1.0 s, since 2026-11-27, as an expert), the nearest
      due first: it goes for it and takes it (50,000 enmity above the top of its list, as the quest battle framework's
      tanks do). It used to take one every 10 s.
    * With two or more enemies fighting the party within 5.5 yalms, its area enmity combo (Total Eclipse, Overpower:
      `tank_aoe_action`) is its GCD, and keeps each enemy it reaches on it (`TANK_STANCE_ENMITY` above the rest); those
      tanks made it their main attack then (Total Eclipse 74 times to 38 single-target hits, Overpower 62 to 43 and
      117 to 37).
    * An enemy it hasn't hit yet, 6–20 yalms away, gets its ranged attack (Shield Lob, Tomahawk: `tank_pull_action`),
      as those tanks threw it from 6–21 yalms (14 the median) at enemies joining the fight.
    * An enemy that turns on someone else counts as fresh again, so the tank throws its ranged attack at it when it's
      6–20 yalms off; further, it runs at it until it's in range.
    * It stands **across its target from the rest of the party** (`Placement::opposite`, 2.5 yalms from its middle,
      and no nearer than a yalm off its edge: `tank_spot_beyond`, since 2026-12-22, when the tank stood inside Ramuh
      and all the party within his attack's five yalms round it; retail's tanks stood 4.6 to 7.6 yalms from his
      middle, his hitbox 4.0), so the
      enemy faces away from them and its cones and cleaves miss them. It moves round only when the party is less than
      120° round from it, seen from the enemy (the capture's tanks were past that about half the time: 113° the median
      over 313 hits).
    * It **keeps up with the player** (unless the player is the tank): more than 15 yalms from them while fighting (the
      player has run on ahead, pulling as they go, wall to wall), it goes after them, and keeps throwing its ranged
      attack at whatever turns on someone and using its area combo on what comes along with it.
    * Otherwise it keeps on what it's fighting; its rotation fills the rest (it's told about the area attacks and
      pulls, so it doesn't use another GCD at once).
  * **DPS** attack what the tank is attacking (the enemy most after a tank bot, or your target if you're the tank),
    else your target, else what they were on.
  * **With nothing to hit and the fight not over** (2026-12-12, `heals_between`): while something alive still has
    one of the party on its enmity list though none of it can be targeted (Leviathan under the barge, 20 s round his
    Tidal Wave), a healer goes on healing as below. Before, the party stood as after a fight, and Bob fell to the
    Body Slam as he came up, unhealed for 19.7 s (The Whorleater (Hard), server capture zone-1797067401.)
  * The **healer** heals whoever in the party is lowest when someone is below 75 % (60 until 2026-12-05; its highest
    level single-target heal on the GCD, at most once a GCD), everyone round it when three or more are below that
    (`area_heal_action`: Medica, Cure III, Succor, Helios, Prognosis; since 2026-12-05, only Duty Support's healers
    before), and otherwise attacks like a DPS. **Which heal** (`heal_action`; Bob's mark of 2026-12-05 in Thornmarch
    (Hard): "are bots even using mitigation actions at all they seem far too fragile"): "its highest level action
    the party can be the target of" was its raise for a Sage at every level from 12 (Egeiro over Diagnosis), for a
    Conjurer or an Arcanist from 12 to 29, and Regen alone for a White Mage from 35. In that run the Sage bot cast
    Egeiro 28 times and Diagnosis never; all it healed in 7.5 minutes was 3884 HP of Druochole (its rotation's),
    against Bob's own 100,000. Now never the raise, and a heal that lands at once before one that only heals over
    time (`ClassAction::over_time`, the script's `heal_over_time`): Cure II, Benefic II, Adloquium, Diagnosis.
    **What they did use** in that run: Feint 9 times, Addle 5, Rampart 6, Shadow Wall 3, Dark Mind 7, Nebula 2,
    Camouflage 5 (the braces and the tanks' rotations). Thornmarch's hits on everyone are instant (no cast to
    brace for), so the fragility was the healing and the gear (below), not those.
  * Melee bots fight from 3 yalms, ranged bots and healers from 15 and stay within 20 of the one they follow.
  * **Getting out of area attacks** (`server/dodge.rs`, 2026-10-24, Bob: "they should move out of an AOEs way to a
    safe area as close as possible"): every bot, and every party NPC, standing in an area attack an enemy is casting
    (circles on the caster or where it aimed, cones, lines and rectangles: the shapes `in_area` resolves hits with,
    from the Action sheet's CastType, EffectRange, XAxisModifier and the omen's angle) sets off 0.5–0.9 s after it
    notices (0.8–1.3 s, retail's, until 2026-10-26: Bob found the bots slow) (at once if waiting wouldn't leave it time to get out at running speed), as retail's Duty Support members
    did ([Party NPCs](party-npcs.md#getting-out-of-area-attacks)). It runs to the nearest spot out of **every** area
    attack being cast, half a yalm past their hit edge (`DODGE_MARGIN`, beyond the half yalm `in_area` already
    counts): the shapes' own exits (straight out of a circle, off a cone's nearer side or out of its far end, off a
    line's nearer side, past its end or behind the caster) and rings of points around it every half yalm out to 40,
    keeping those on the navmesh; of the nearest (within a yalm of the very nearest), the one closest to its target
    (or the player). It walks itself there (`PartyBot::dodge`), sliding its own cast if it has one going; once out it
    holds that spot and still acts (NPCs' own acting runs for it, so casters and healers in reach keep going; melee
    ones wait), and 1.3 s after the last attack it was avoiding has gone off (`LINGER`, retail's) it goes back to
    fighting. Before this they stood in everything.
    **Only on the map** (Bob, 2026-10-24): a spot counts only if it's on the navmesh and a navmesh path reaches it
    (the best 8 are tried, `DODGE_PATHS_TRIED`), and the run follows that path, never a straight line off it; with no
    navmesh, no spot counts. **Nowhere to go**: it stays and braces once for that attack (`dodge::choose_brace`),
    shielding as many as it can: with two or more of the party caught, something for all of them (Reprisal, Feint or
    Addle on the caster; else Temperance, Succor or Medica around itself); with one, that or a shield on the most hurt
    one caught (Aquaveil, Divine Benison, Adloquium); else its own (Sheltron, Vengeance, Sentinel, Rampart). Only
    actions its class has learnt by its level (`GameData::brace_actions`: the Action row's ClassJobCategory and
    ClassJobLevel), each kept to its recast (`PartyBot::brace_ready`).
    **In turn, on the floor** (2026-11-04, Bob, of Brayflox's Longstop's last boss, whose puddles, old and new,
    covered its whole terrace and sent the party off it: "they should avoid older AOEs wait for them to lapse before
    then avoiding newer AOEs in a queue like system, all while respecting the arena bounds"). The attacks being cast
    are taken as waves by when they go off (within 0.25 s, `SAME_WAVE`: a boss's helpers' puddles together), and a
    dodger tries to be out of all of them, then of all but the last wave, and so on to the first alone
    (`dodge::in_turn`, `dodge::choose`): if it's out of the soonest ones where it stands it waits there (no brace);
    once they've gone off it gets out of the next. It braces only when it can't get out of even the first wave. While
    a boss whose room names its floor (`spawn_boss`/`boss_room`'s `arena`) is being fought, no spot off that floor
    counts (half a yalm in from its edge, `ARENA_MARGIN`: retail's party never went more than 19.4 yalms from the middle
    of the 20-yalm terrace). Before, with no spot out of everything on the floor, the nearest one off it won (27
    yalms out on the terrace's rocks, Bob's bundle 20261104-204423).
    **Behind what shelters** (2026-12-23, Bob, Snowcloak: "bots aren't always following best practice when avoiding, or
    playing into the mechanics"). An attack that takes the whole room but for whoever has something between them and it
    (`action_areas.json`'s `sheltered_by`: Lunar Cry's shards, Mistral Shriek's monoliths) had nowhere to go by its
    shape, so his three stood in it (2097, 4575 and 4165, then frozen for the shards' burst). A `Danger` now knows its
    shelters (`dodge::Shelters`): behind one is out of it, and the spot behind each is one of its exits. One that has
    burst doesn't count (`stops_sheltering`.) Test `behind_a_shelter_from_what_takes_the_whole_room`.

    **Where the duty puts them** (2026-11-07, Bob, of the Stone Vigil's Duty Support members: "they dodge on coming
    hazards in intelligent ways ... we need this behavior in our bots whether party, or player NPCs"). Retail's members
    didn't run from a boss's big moves by their shapes: for each move from each place they went to the same spots, by
    role, every time, caught or not, setting off as the cast began (or as the boss ran to cast it) and holding there,
    still fighting, until it had gone off (Bob's capture 1cefedf4: Chudo-Yudo's ten Swinges from three spots, Isgebind's
    eleven Cauterizes from five, the five Typhoons' whirlwinds, the Sheets of Ice three times; [Dungeons](dungeons.md#the-stone-vigil)).
    A duty's director now says where, and its party NPCs go by it (`dodge::authored_spot`, before the
    shapes): `director:party_spots(action, x, z, spots)` for a cast of `action` from near (x, z) (within 3 yalms,
    `CASTER_NEAR`; anywhere without them), `director:party_positions(spots, seconds)` for a while whatever is cast (a
    flight's spreading out, the whirlwinds' lanes). The Duty Finder's bots (Player NPCs, `party_npc` none) go by the
    shapes there, as retail's players did, unless the cue is for everyone: `party_positions(spots, seconds, true)`
    (`PartyCue::everyone`, 2026-12-05), for what only standing somewhere answers and no shape says, Thornmarch (Hard)'s
    towers. Until then this page said every bot went, but the code took only party NPCs: in Bob's run of 2026-12-05
    the seven Duty Finder bots never went to the third call's towers, all four landed empty and the party died
    (bundle test `a_cue_for_everyone_is_the_duty_finder_bots_too`). Such a cue's places are each given a standing
    bot (`dodge::cover_spots`): by role, then the last of the fullest place to one nobody's role covers (the melee's
    tower with no melee among the bots), again whenever one falls. `spots` names a spot (x, z) for `tank`, `healer`, `melee`,
    `ranged` or `dps` (either; a second DPS `dps2`); a role with none, or whose spot is in one of the attacks being cast
    (to its hit edge: retail's spots are trusted that far, some stood 0.5 yalms out), dodges by the shapes as before (a
    second Swinge aimed at the tank where it stood: only the tank moved, to the cone's edge, as on retail). An attack
    nobody can leave (Titan's Geocrush covers the Navel, and hurts less the farther out) has its spots inside it:
    `party_spots(…, true)` as its seventh argument (`AuthoredSpots::inside`) trusts them inside that attack, only the
    others count. Without it, every spot was caught, so the bots dodged by the shapes, found nowhere safe and stayed by
    the player (Bob's bundle 20261109-201914, 2026-11-09). It sets off
    0.0-0.3 s after it notices (`AUTHORED_REACTION_SECONDS`), along a navmesh path that reaches the spot (else by the
    shapes), and holds there until the cast has gone off, plus `LINGER`.
    **Too quick to get out of**: an area attack cast in under a second (`dodge::TOO_QUICK_TO_DODGE`, by the cast's own
    length, `NpcCast::length`) isn't dodged at all: retail's Duty Support members set off 1.0-1.4 s into a cast, and
    Chudo-Yudo's Lion's Breath (902, 0.7 s, a cone at its target) hit the tank 24 times of 25 in capture 1cefedf4.
    Kawari's bots all got out of it at once, and it hit nobody in two runs of three (Bob's bundles 20261107-221820 and
    20261108-145830; since 2026-11-10).
    **Moving hazards** (`server/sweep.rs`): what a director sends down a line with `director:sweep_bnpc` (Koshchei's
    whirlwinds) is a danger while it moves: the way ahead of it to its end, as wide as its action's reach each side, and
    a little behind it (`Sweep::danger`), gone as it arrives. One that hasn't set off isn't (retail's party stood in its
    lane meanwhile). So a dodger in its way gets out sideways or behind it, as retail's did when the second pair went.
    **What lies on the ground** (`dodge::Hazard`; since 2026-12-05, Bob of Thornmarch (Hard): "the bots aren't told to
    leave the puddle ... I want to try making the bots as intelligent as possible given content is only going to get
    more difficult"). Something with no cast that hurts whoever stands in it (a pool, a patch of fire) is named by
    the duty's director: `director:hazard(key, x, y, z, radius, seconds)`, a circle there for `seconds` (a day
    without them), `director:clear_hazard(key)` to take it away sooner (a wipe takes all). `Instance::hazards`. For
    as long as it's there:
    * it's among the dangers (`Hazard::danger`, one that goes off "now"): a bot in it leaves at once for the nearest
      spot out of it, and is back to its fight as soon as it's out; no spot in it is a safe one from anything else
      being cast, so nobody dodges into it;
    * no walk ends in it: a chase or a spot of the fight's is put at its edge, `HAZARD_CLEAR` (1 yalm) out, on the
      line from its middle (`dodge::keep_out`: `npc_behavior`'s goal, the out-of-combat diamond's spot, the spot
      a stack is taken at), and a boss fight's own spot is never chosen in it (`boss_fight_spot`'s `walkable`);
    * no walk goes through it: where a leg of a path crosses it, points round it are put in every 45 degrees, far
      enough out that the legs between them clear it by a yalm, the shorter way round if all of it is floor (the
      navmesh and the boss room's `Arena`), else the longer, else straight as before (`dodge::way_round`,
      `party_bot::round_hazards`: the fight's paths in `npc_behavior` and the dodging's);
    * a stack's own target in it leaves it first (it isn't held there for the others).
    No retail party is recorded at one; it's how a player treats one. Name it as its cast begins (a player sees the
    marker), not when it starts to hurt.
    **One member somewhere** (`dodge::MemberCue`, `director:member_position(actor_id, x, z, seconds)`; without a spot,
    called off): one bot sent to a spot of its own for a while, before its role's (`party_positions`), to take
    something that follows it away from the rest: Thornmarch (Hard)'s comets. Not while the spot is in something
    being cast (then its role's spot, or the shapes); a player's ID does nothing.
    **A cue's spot and what lands after it** (`dodge::authored_spot`, `CUE_THEN_OUT` 1.2 s): a `party_positions` spot
    used to be left as soon as anything being cast covered it. Now only for what goes off before the cue is over, or
    within 1.2 s after: a tower is stood in until it lands though a ring due 1.7 s later is already being cast over
    it, and the bot gets out of the ring then (its set-off is already past: it goes at once).
* **Its job's rotation script** (`resources/scripts/rotations/`, `server/bot_rotation.rs`; since 2026-11-10): one
  Lua script per job and its base class (Paladin, Warrior, Monk, Dragoon, Bard, Ninja, White Mage, Black Mage,
  Summoner, Scholar; and from the stage after, Dark Knight, Gunbreaker, Machinist, Samurai, Dancer, Reaper, Viper, Red
  Mage, Pictomancer, Astrologian, Sage), whose `choose(b)` the server calls each tick the bot could act (`npc_behavior::bot_choice`) with
  what a player's rotation goes by: its level, MP and HP, the actions it knows at its level that the server has
  scripts for (each one's cooldown left and MP cost), its statuses (procs, buffs, forms) with their time left, its
  target's statuses (its own damage over time), its last GCD action (the combo), its GCD and the abilities woven since,
  how many enemies are within 5 yalms of its target and of itself, and its job gauge; `b.mem` keeps anything else
  between calls. It returns the action (and `"self"` for one used on itself); the server uses it only if it's known,
  off cooldown, a GCD action when the GCD is back and an ability between them, and affordable. The priorities are
  the community's (Boss Mod's standard rotations, awgil/ffxiv_bossmod, BSD-3, and The Balance's guides, 7.x) checked
  against what retail's players used at each level in Bob's Chronofoil captures (all 181 duty visits exported with
  `questkit chronofoil --battle`: each job's uses a minute by ten-level band), and simulated against a dummy (a lupa
  harness: Paladin 35 Fast Blade - Riot Blade - Rage of Halone 8 a minute each with Spirits Within and Fight or Flight,
  as retail's 30-39 Paladins; Dragoon 35 Disembowel 2.3 a minute against retail's 1.7-2.4; Summoner 35 ten Gemshines a
  minute against retail's nine). From 51 to 100 (since the ARR jobs' 51-100 kits, 2026-11-10) they play their jobs'
  mechanics off the server's gauge: the Monk's Furies and Beast Chakra for Masterful Blitz, the Ninja's mudras chosen
  for the Ninjutsu it wants (Suiton before Trick Attack, Raiton, Katon on three, Hyosho Ranryu under Kassatsu, Ten Chi
  Jin's three), the Bard's Pitch Perfect and Apex Arrow, the Black Mage's Fire IV - Despair - Paradox - Flare Star
  round with Manafont and Polyglot, the Summoner's demi-summons in turn and the arcana's gem spells and Favors, the
  Dragoon's Stardiver in Life of the Dragon, the Paladin's Sheltron off the Oath Gauge, the Scholar's Baneful Impaction
  and Dissipation, the White Mage's Afflatus Rapture before a fourth Lily would be lost. Simulated at every band against
  the real action scripts (a lupa harness with a mock EffectsBuilder): every GCD used (Black Mage 19-21 a minute
  for its cast times), and close to retail's 80-89 players (Summoner: Topaz and Emerald Rite 4 a minute each, Ruby Rite
  2, Astral Impulse 4, Fester 2; retail 54, 47, 28, 36, 31 uses in 764 s). Party bots play as players do (`action::plays_as_player`): the scripts' player branch
  (Thunderhead, Firestarter, Hawk's Eye, forms; it was the NPC one, so a Thaumaturge bot never got Thunderhead), their
  critical and direct hits (they had none), and their area actions hit everything inside (only the target before).
  They get MP back as players do (200 a tick plus Piety's in combat, 600 out of it, none in Astral Fire; they never
  did, and cast on at none) and 1 % HP a tick in combat. From 30 a Duty Finder bot is its class's job (`job_at`;
  retail's players were jobs at every level from 30), a healer a White Mage or a Scholar; the jobs without a class
  (Dark Knight, Gunbreaker, Machinist, Samurai, Dancer, Reaper, Viper, Red Mage, Pictomancer, Astrologian, Sage) are
  in the draw at every level (`DUTY_BOT_CLASSES`), synced down as retail's were. A bot's combo goes by its combo steps
  only (`RotationState::last_combo`), so its Gnashing Fang or Bloodspiller doesn't break Keen Edge's or Hard Slash's. A class without a script
  keeps the heuristic below. Heals stay the bots' own (`heal_action`: the highest level single-target GCD heal that
  needs nothing but MP, so not Afflatus Solace or Manifestation), and take the GCD (the rotation hears of them).
* **The heuristic rotation** (`build_rotation`, for a class without a script), run by the NPC class rotations
  (`server/rotation.rs`, a 2.5 s pace like a player's GCD): its abilities whenever they're ready; its combos, each step
  after the one it follows (highest level first, so a combo runs to its end); its damage over time spells and
  weaponskills re-applied 2 s before they wear off (the duration in their script); and its filler: the highest level
  combo starter, or its strongest plain weaponskill or spell (the potency in its script), so Stone II replaces Stone.
  Single-target attacks only. Melee bots auto-attack (870), physical ranged ones too (872); casters don't.
  **A GCD action with a cooldown of its own starts the 2.5 s GCD**, not its cooldown (`npc_behavior::gcd_started_by`,
  since 2026-11-23): Hot Shot's 40 s held a Machinist bot's GCD 40 s, so it used Hot Shot every 40 s and its oGCDs
  and auto-attacks and never Split Shot (Bob's mark in Castrum Meridianum: "the machinist doesn't seem to be using any
  moves"; 13 Hot Shots and no other weaponskill in 860 s). `questkit rotation` never showed it: its simulation took
  the 2.5 s. Every job with such a GCD (Drill, Gnashing Fang, ...) had it. Test
  `a_gcd_action_with_a_cooldown_of_its_own_starts_the_gcd`.
  **A combo step gets its combo potency** as a player's does, when the GCD action before it was the step it follows
  within 30 s (since 7.0; `RotationState::continues_combo`, since 2026-11-10). Before, a bot's combos were never in combo: Riot
  Blade, Rage of Halone and Disembowel always hit for their lower potency (135, 79 and 126 where Fast Blade did 119 and
  True Thrust 153), and the bots dealt 31-45 a second in the Stone Vigil where retail's Duty Support members dealt
  45-75 (capture 1cefedf4) and its Duty Finder players 56-180 (341808b0), so pulls lasted far longer and the tank and
  the healer's MP took the difference (Bob's bundle 20261110-134659).

## Glamours

Each bot can wear its own outfit over its gear: one picked at random, for its sex and class, from a list the server's
owner writes (`servers/world/src/server/glamour.rs`). The Chrome extension in `tools/glamour-collector` builds the list
from Eorzea Collection's glamour pages ([Tools](tools.md#glamour-collector-toolsglamour-collector)) and sends it to
ArchonEngine ControlPanel, which writes the file ([ArchonEngine ControlPanel → Bot
glamours](kawari-web.md#bot-glamours-dashboard--bot-glamours)). The list is **`glamours.txt` in the server's data
folder**: `$KAWARI_DATA`, which in ArchonEngine ControlPanel's container is `/kawari/data`, the folder mounted from the
host with `world.db` and `login.db` (without `KAWARI_DATA`, the working directory). Before 2026-10-23's fix it was read
from the working directory only, `/kawari` in the container, which isn't mounted, so a file put beside `config.yaml` was
never seen. It's kept out of git, as the item names in it are the game's. The server reads it the first time a bot joins
and again whenever it changes, and logs where it read it, how many glamours, and any item, dye or class it couldn't
find.

```text
# One glamour per block. A line starting "==" names it; end it with (male) or (female) for the sex it's for, or
# (ANY), (either) or neither for either. An optional Class line lists the classes or jobs it's for. Then one line per
# piece: the item's name as the game spells it, then | and its dyes.
== Seaside captain (female)
Class: <Black Mage> | <SCH>
Head: <item name>
Body: <item name> | <dye>
Hands: <item name> | <dye> | <second dye>
Legs: <item name>
Feet: <item name> | <dye>
```

* The slot before the colon is optional (the item says where it goes); weapon lines are skipped (bots keep their
  class's weapon), and so are `Face:` lines (facewear isn't gear). Names match whatever the case or spacing, and either kind of apostrophe, with or without the
  `<...>` round them (the extension writes them); `undyed` means no dye.
* `Class:` (or `Job:`) takes classes and jobs by name, English name or abbreviation (`Black Mage`, `BLM`), `|`
  between them; several lines add up. It also takes the role groups Eorzea Collection uses: `Tanks`, `Healers`,
  `Melee DPS`, `Physical Ranged DPS` and `Caster DPS` (and `Disciples of War` / `Disciples of Magic`), worked out from
  the ClassJob sheet's Role and PrimaryStat (dexterity marks the physical ranged); `All Classes` means any class.
  Gatherer and crafter groups match no combat class, so those glamours are left out. A job and its base class count as one: a Black Mage glamour fits a Thaumaturge
  bot and a Thaumaturge glamour fits a Black Mage, but jobs sharing a base class don't fit each other (a Scholar
  glamour fits an Arcanist, not a Summoner). Without the line a glamour fits any class; one whose classes are all
  unknown is left out (and logged) rather than worn by every class.
* Names are looked up in the game's Item sheet (equippable items), Stain sheet and ClassJob sheet (combat classes), in
  the server's language.
* A piece goes in the slots its EquipSlotCategory fills, as the gear's glamour, and empties the slots it covers (a
  long coat over the legs). Only the looks change; the bot's stats are its gear's.
* Without the file, bots wear their gear's looks, as before.

## The Whorleater (Hard) (2026-12-09)

* **A second tank stands apart in a boss fight** (2026-12-22, `BOSS_ANGLES_OFF_TANK`): a tank whose target another
  tank holds takes a boss-fight spot 75 degrees round from where the boss faces (the other side for a third), 2
  yalms off its edge, instead of the first tank's own spot across from the party. Retail's second tanks in The
  Striking Tree (Hard) stood 71 and 78 degrees round from the first, 5.6 and 6.0 yalms from Ramuh's middle, and
  his attack round the first (5 yalms) caught them 5 and 6 times in 43 and 44 swings; Kawari's stood 1.7 yalms from
  the first and was caught 63 times in 162 (Bob's run of 2026-12-22).
* **One tank holds what it holds.** (2026-12-10, `party_bot::held_by_another_tank`, `action::off_tank_on`.) A tank bot
  leaves an enemy another tank of its party holds (the top of its enmity list) to them: it doesn't pull or provoke
  it, picks an enemy of its own first, and its stance doesn't count on that enemy (its hits make enmity as a damage
  dealer's.) In Bob's run of 2026-12-10 the WAR and GNB bots, both in stance, took Leviathan's head from each other
  every 1.5 s (18 SetTargets to retail's two a pull); retail's off-tank stayed at 4 to 7 % of the top (Bob's captures
  of 2026-12-09: the PLD on the head and the WAR on the tail and adds in 1890bb0c, one tank on both in the others.)
  Test `a_tank_bot_leaves_another_tanks_enemy_to_them`.

* **Off what turns their attacks back.** A damage dealer or healer bot whose attack a part would turn back
  (`reflect::turns_back`: a caster's or healer's spells on Leviathan's tail, a shooter's shots on his head) goes for
  another of the enemies it may fight instead, the part that takes it, if there is one (`away_from_reflection`; its
  focus and its tank's target too.) Its statuses come with each enemy it may fight (`Engaged::statuses`.) The guide:
  "magic DPS can only attack the head; ranged DPS only the tail. Hitting the wrong one ricochets damage back".
* **The adds first.** Each wavespine Sahagin, gyre spume and the wavetooth Sahagin is the party's focus as it comes
  (`focus_bnpc`): the gyre spumes must fall for the converter, the wavetooth before its Dreadstorm.
* **Out of what lands.** Grand Fall's spot (1873, 8 yalms), each Hydro Shot's and Dreadstorm's spot and the puddle it
  leaves (5 and 6 yalms, from the cast for as long as the puddle lies), and the dive's path when the converter was
  wasted are hazards. The barge's knock throws them along it as it does players (Knockback direction 1.)
* **Esuna** (from 2026-12-09, every duty): a healer bot with nobody below its line uses Esuna (7568, level 10) on the
  first of the party with a status the Status sheet's CanDispel says it takes off (Heavy, Paralysis, Dropsy here; one
  healer to each), as a healer player would (The Scrub's guide: Heavy "is esunable".)
* **Waterspout** comes down on the healers (all sixteen times); nothing to dodge (no cast).
* **The converter.** When it can be used, the bot nearest it that isn't what either part is after is sent there
  (`member_position`, to (0, 16.6)); as the ultimate begins it uses it (the director's `event_action` for it: 1.0 s in,
  once there's 30 power, and 5.5 s in whatever there is, so its 2 s bar is done before Tidal Wave at 8.31 s), and the
  director hears it as a player's (`onEventActionCast`.) A player at the converter first lets the bot go. The party
  sees the bot's bar (an event action's start and end go to everyone near.)

## The three hard trials (2026-12-30)

* **Not the main tank's.** Eruption picks healers and ranged damage dealers first, Friction, Landslide and Rock Throw anyone but whom the boss
  fights (`D:someOf`), as retail's did.
* **On what's left of the floor.** They stand inside the floor Geocrush will leave, and nobody's dodge goes past its edge
  (`director:floor`, [Combat](combat.md#off-the-edge-serverbrinkrs)); one a Landslide throws past it falls and is lost, as a player.
* **What has to fall first** is the party's focus, one at a time: nails, a gaol, the Heart, the satin plume, the sister with
  the green tether and then the other, razor plumes. In a gaol they do nothing till it breaks. The last one named comes first,
  those before it once it's gone (2026-12-31; it was a set, and naming the boss once left her in it.)
* **What a director fixed on someone** (`fixate_bnpc`: razor plumes) no tank provokes.
* **By the arena's edge** (2026-12-31) a bot whose spot round the boss is off the navmesh stops where the navmesh ends if it reaches
  the boss from there; it went round by its player's footsteps. Its place beside its player is on the floor
  ([Combat](combat.md#off-the-edge-serverbrinkrs)).

## Not done yet

* In combat melee bots still crowd the same spot by their target (only following is in formation).
* Bots outside your party don't follow you into another zone (they leave when you do; those in it come along). Bots from `!spawn playernpc` aren't level synced outside duties; they're in the party list
  once invited.
* The party list didn't follow chocobo-look bots' HP (retail sends HP through the members' actors, which the client
  may or may not take from an NPC); shown as players, with the list's content IDs, it may: to be checked in game.
  PartyMemberPositions isn't sent for bots (no minimap dots).
* Bots don't know a dungeon's route: the tank bot follows you, so you lead.
* Bots always pass on coffers' loot (see [Coffers and Loot](loot.md#party-bots)) and don't open coffers.
* The tank doesn't Provoke (a role action, not in bots' kits), use mitigation, or pull packs before the player.
* No area attacks, buffs, role actions, mitigation, Raise, or dodging enemy area attacks.
* Targets are picked by these simple rules, not by watching retail Duty Support members; their rotations, heal
  thresholds and pull timing are guesses to be checked against a recording.
* Nothing has been tried in game yet: the look, the gear models and how the client shows an `NpcPartyMember` outside
  a duty are the first things to check.

## Checked by simulation (2026-11-10)

`questkit rotation --check` ([questkit](questkit.md#rotation)) runs every rotation with its real action scripts at
every level band, in CI. Its first run found the Thaumaturge idle at level 1: with full MP the rotation asked for
Fire, learnt at 2, so a level 1 bot cast nothing. It casts Blizzard until it has Fire now
(`rotations/BlackMage.lua`).

## Dodging, and fighting on (2026-11-10)

From Bob's bundle 20261110-182408 (the Stone Vigil, a party of Player NPCs):

* **Player NPCs dodge by the shapes; Duty Support's members keep their set spots.** A duty's `party_spots` (where
  retail's Duty Support members stood for a cast) are for Duty Support members only now (`party_bot`'s `authored`:
  none for a bot without a `party_npc`); a Player NPC gets out of what it sees coming, as a player would. This is how
  his mark "party bots normally wouldn't dodge but player bots should" was read.
* **A bot waiting somewhere still fights.** One holding a spot (walking itself there, or standing on it) had no
  position for its target that tick, so nothing it could do was in range and it stood idle until it moved again: the
  whole party stopped attacking through the whirlwinds, where retail's members and players kept on (both captures).
  Its target's position is filled in for it now (`npc_behavior`'s position pass). Not tested without the game's data.

**Kept on the floor, and braced for a knockback** (Bob's mark of 2026-11-26, "bots are not avoiding the electrocution
radius around the arena as a result they are taking on more damage then is neccessary and dying"). In his run the
Praetorium's ring (20 yalms from the second boss's middle) electrocuted the bots 14 times in 3.5 minutes: half of them
thrown out by a knockback (Augmented Suffering, 28476, from the middle; the Death Claw's 28480), from 16-19 yalms to
23-30; the rest walked out to 20.0-21.0 on their own (after the claws and the boss on his edge). Three changes:
* The boss room's floor (`dodge::Arena`) keeps a party bot's walks on it too, not only its dodges and boss spots
  (`Arena::keep_inside` in `npc_behavior`'s chase), and the second boss's floor ends at the ring (`BOSS2_FLOOR` 20.0,
  was 20.6: its spots and walks went to 20.1).
* A knockback the bots see coming (`Danger::knockback`: the caster's timeline gives the action's Knockback row,
  `RecordedAmount::knockback`; 28476 row 156, 12 yalms) that covers the whole floor (`braces_for`: it catches eight
  points round its edge) isn't fled; each bot it would throw off the floor goes nearer its caster, on its line, until
  the throw lands on it (`braced_spot`, half a yalm at a time), and holds there. For the second boss in the middle, within
  7.5 yalms of him; retail's party stood 1.7 to 8.5 from him as it hit (capture 35e30205). A knockback that can be
  walked out of is dodged as before.
* The claw's 28480 has no cast (it strikes as it reaches its quarry), so nothing sees it coming; its quarry may still be
  thrown out, as retail's Lancer was (to 23.3).
Test `a_knockback_is_braced_for_on_the_floor`.

## Boss fights: spots of their own (2026-11-10)

(2026-11-22) A boss room's floor can be a shape where its range isn't known (`director:boss_room` / `spawn_boss`'s
arena as `{ x, z, half_x, half_z, round }`, `director::ArenaFloor`; `dodge::arena` takes it first): Castrum
Meridianum's three, from Boss Mod's arenas. The bots' spots and dodges keep to it as to a range; without one, Bob's bots
dodged out past the Magitek Vanguard F-1's ring and through its arena's side. They no longer walk through a wall the
navmesh goes round after their 2 s either (combat.md, "No walking through a wall the navmesh goes round").

(2026-11-25, Bob's mark at the Praetorium's first boss on `edd693daa`: "the bots just walked outside the arena to avoid
an unavoidable attack"; "they should always stay in the arena like a real player".) The Praetorium's bosses had no
floor, and a dodge's way out was checked with `instance_navmesh_path`, which goes straight on from where the navmesh
stops, however far: its path "reached" any spot, so a spot beyond the room's side walls (at z ±18.8, where retail's
party never went past z -9.8 or 7.8) passed for one a bot could get to, and the bots ran there through the walls from
28474, the boss's attack on everyone. Now a dodge (and a spot the duty set for a cast) is taken only with a way there
along the navmesh all the way, through no gimmick the director has up (`dodge_way`: `Navmesh::find_path` not falling
short, `Collision::crosses_sealed` on each leg); with none, it stays where it is, and with nowhere out of the attack on
the floor it braces. The Praetorium's three bosses have floors from where retail's party stood in its five runs
(`w1d5_re.lua`'s `BOSS1_FLOOR`, `BOSS2_FLOOR`, `BOSS3_FLOOR`; test `PraetoriumTest.test_each_boss_has_its_floor`).
`dodge_way` has no test of its own (no navmesh in the tests); untested in game.

(2026-11-25, Prototype Laser Beta.) A circle that follows one of the party (`Danger::follows`: a cast naming them, a
circle round them) can't be got out of by them, so a bot leaves its own out of what it dodges, and keeps out of the
others': with one on each of the party, they spread out, and nobody takes two (Bob's mark: "players who intersect with
another players position with the marker both get stacked damage"). Untested in game.

Bob, 2026-11-10: "have the NPCs act more freely rather than snapping onto the leader until after the death of the
boss, have them stand in their spots, and move accordingly as needed to stay close to where they need to be."

**A boss fight** (`party_bot::boss_fight`) is from a director's boss being pulled (`spawn_boss`, its room sealing or
sealed: `DirectorData::bosses_fought`) until it falls, while it's after one of the party; and the whole of a trial
(ContentFinderCondition's ContentType 4, `GameData::content_is_trial`, asked once per instance).

In one, each bot that isn't the tank takes **a spot of its own round what it fights** (`placement::boss_fight_spot`)
and stays there (`Placement::hold`: its walking goes to the spot, and its chases stop there), whoever else moves. It
keeps the spot while what it fights is in its reach from there, no nearer than half its hitbox and no further than
its edge plus the spot's distance plus 6 yalms (`placement::keeps_spot`), and the spot is on the navmesh and inside
the boss room's floor; otherwise it takes a new one, the same way round from where the boss faces then. Getting out
of an attack (`dodge.rs`) still comes first; the spot is taken up again after.

| Who | Where | Retail (Bob's Chronofoil captures, 129 boss fights in ten dungeons and trials, a sample a second) |
|---|---|---|
| Healers | 6 yalms beyond the edge, 100 degrees round from the boss's facing to its left (the next 130, then 70) | 7.9 yalms from the middle (Duty Support), 11.1 (players), median; 90-115 degrees round |
| Ranged and casters | the same to its right | 9.5-9.7 yalms; 90-110 degrees |
| Melee | 2 yalms beyond the edge (`MELEE_BEHIND`), 135 degrees round (the next -135, then 160) | 4-6 yalms; players 125 degrees |
| The tank | on its own side of the boss, 1 yalm past its edge, no longer kept within 15 yalms of the player ([since 2027-01-01](#in-front-of-a-boss-stands-its-tank-alone-2027-01-01); across from the party before) | 5.0-8.2 yalms (Titan, his hitbox 5.25) |

Retail's ranged and healers stood still about three-quarters of every boss fight (69-77 % of the seconds), and half
of the seconds in which the boss moved more than a yalm; melee less (44 % players, 72 % Duty Support). The healers'
and ranged's sides are opposite so one attack on a side catches only one of them. Outside a boss fight (and once the
boss falls) the bots keep near the one they follow as before. Not seen in game yet; checked by the placement tests
(`holding_a_spot`, `a_spot_round_the_boss`).

### In front of a boss stands its tank alone (2027-01-01)

Bob cleared the Navel (Hard) with nine deaths among his seven bots and three marks: "the tank keeps dying and IDK why",
"the fight seems to be killing the player bots more then it should", "much death here". Seven of the nine were Mountain Buster
(643), two the off-tank falling off. Of the 40 hits of it and Rock Buster (1360), both cones of 120 degrees with no cast,
22 were on damage dealers and healers; in retail's two pulls with eight (captures 4e6e5a6c and c7913fc7) every one was on a
tank. What let them, each fixed for every boss fight:

| What | Now |
|---|---|
| A spot round the boss was kept while it was in reach, wherever the boss had turned | Given up in front of it (`placement::Front`: towards whoever holds it, 60 degrees either side), and picked round from its holder, not from where it's turned that moment |
| Getting out of the boulders, everyone took the nearest gap, their tank's, and waited there | A safe spot out of the front is taken first if there's time; one out of danger but in front walks round to another (`dodge::sidestep`), through nothing being cast |
| A caster began its next spell as the last ended, and never walked off (7 s before Titan, twice) | It walks out first (`party_bot::leaves_the_front`, 4 s at most; a healer heals on with someone under 40 %) |
| The tank stood under Titan for a minute and more in all, and he turned with its every step; to get across from the party it ran through him | It stays on its side at his edge, and goes round, never through, when a player is in front (`Placement::holds_its_side`) |
| Titan walked up to 5 yalms from it, as every enemy: inside his own edge | A big enemy swings from 2.5 yalms past its edge (`npc_behavior::reach_from_edge`, [Combat](combat.md)) |
| His instant cones went where he was last turned, 205 degrees wide once | To where whom he fights stands as it's used (`npc_behavior::faces_whom_it_fights`) |
| A bot out of a cast's way walked into it: the off-tank across a Landslide | What it'd walk in its next half second is looked at, and it waits (`dodge::walks_into`) |
| A way once begun was walked to its end: the off-tank 24 yalms off, to where Titan had been | Looked for again once it should be 2.5 yalms elsewhere |
| As Geocrush began, the Duty Finder's bots left the spots the director gave them, being in it, and formed up round him | Spots inside such an attack are everyone's (`dodge::spots_for`) |

Enemies with a hitbox under 2 yalms have no front here (a boss's adds). Tests: `nobody_but_the_tank_stands_before_titan` (his
capture's positions at 238 s and 207 s, run through both updates), `nobody_walks_into_what_is_being_cast`,
`a_tank_holds_its_side`.

## At a wipe (2026-11-10)

A Player NPC goes back to the start with its party as retail's party members do: moved (an ActorSetPos with the
player's warp type, its mode back to normal, ZoneIn), alive and whole, never taken away and spawned again
(`party_bot::return_beside`; [Dungeons](dungeons.md) has retail's packets). The same when one that fell isn't raised
within 30 s and gets up beside its player. Duty Support's members are still spawned again
(`party_bot::get_up_beside`), as retail's were. Test: `a_player_npc_goes_back_at_a_wipe_without_leaving`
([Testing](testing.md)).

**Where, and the entrance circle** (2026-11-20, Bob's mark in Castrum Meridianum: "the player NPCS are standing in
the air not to mention they do not respect the interior lock of the starting ring barrier"). Every bot went back to
one spot 2.5 yalms behind the player, at the circle's edge there, and coming into the duty they stood behind the
player too; then they walked out through the circle (its barrier was a gimmick the director hadn't touched, which a
bot passes after `WALL_PATIENCE`) and stood outside it. Retail's Duty Support members came in 1.0 to 2.0 yalms from
the player in their diamond, inside the circle (captures 6320ae56, deea324c, 9ba7d981). Now:

* each bot goes to **its corner of the diamond** at once, facing the player's way, on the floor there, as it comes
  into a zone with them (`place_in_the_diamond`) and at a wipe or getting up by itself (`formation_spot_now`, from
  `PartyBot::diamond`, which `update_party` keeps); the formation faces the player's way from then;
* the **entrance circle's barrier holds everyone in** while it shows: at the duty's creation and when it's shown
  again after a wipe it's sealed (`Instance::seal_gimmick`: no way past, as for players), and it goes when the duty
  commences or goes on (`mod.rs`, `wipe.rs`).

Tests: `player_npcs_go_back_to_their_places_in_the_diamond`, `the_circle_holds_everyone_in_while_it_shows`.

**After the player, the way they walked** (2026-11-20, Bob's marks in Castrum Meridianum: "player NPCs couldn't path
through wall barrier"). The way into the first boss's room is shut by a barrier that map effect 1 opens as the five
before it fall; the zone's collision and navmesh were built with it, and no event object owns it, so it stood for the
bots and there was no navmesh path through. Each instance now keeps where each bot party's leader walked
(`Instance::footsteps`: a step every 0.7 yalms, the last 400), ground the client let a player cross. A bot held up on
its way out of combat (past `WALL_PATIENCE`), or with no navmesh path to its spot, follows them along it
(`along_the_trail`: from the step nearest it, within 4 yalms, on to the one nearest its spot), and where the player
walked (within 1.5 yalms of a step) it goes on through what the collision has there; a gimmick the director put up
still stops it. Test `a_bot_held_up_follows_the_way_its_player_walked`.

Since 2026-11-21 that barrier is a gimmick that goes with its map effect ([Quest battles](quest-battles.md):
`map_effect_at`), so the bots' navmesh path goes through it once it's down; the footsteps stay for what isn't listed.

**On the ground their player walked on** (2026-11-21, Bob's screenshot on `a8d58e5`: "Thalvath Mos is standing in
the air everyone else isn't … walking in the road"). The server had that bot 0.75 to 1.0 yalms over the road the
player and the other bots walked: Castrum Meridianum's collision has something about a yalm over the road there,
and a step on the slope (up to `climb`) took him onto it, where he walked on. A bot's step now ends on the ground its
player walked on nearby when the collision has it standing more than 0.5 yalms over it and has a floor at the
player's height too (`on_the_players_ground`, from `Instance::footsteps`: the player's client is the truth of which
floor is the ground). Test `a_bot_walks_on_the_ground_its_player_walked_on`. What the surface over the road is isn't
known (no collision file here); where no player walked it can still happen.

From 0.25 yalms over since 2026-11-23 (Bob's mark at the Magitek Vanguard's way in, "characters are in the air"): the
bots stood 0.38 to 0.5 over the road there, where retail's players stood at 70.6 to 70.88 within a yalm (281f92fb),
which the 0.5 let be. The floor it's put down on is the highest within 0.5 of the player's step and below the one it's
on (a slope the player walked lower on leaves it be). Every bot put down that day (17, from 0.50 to 0.97 over) had
been on a surface of material 0x7006, which vnavmesh's reading counts as ground; it isn't left out of the floors as
long as no collision file says what it is.

**Same navigation as the enemies; what was missing was the material bits** (Bob, 2026-11-21: "why is using the
navmesh like the monsters, and questionable the plugin can do so hard of a workaround … something is wrong with the
playerNPC implementation of navigation"). Player NPCs and enemies go the same way: a path on the navmesh, each step on
the zone's collision (`npc_behavior.rs` and `walk_like_a_player`); Castrum Meridianum's enemies just never walk the
road. What Questionable walks with, vnavmesh, reads each collision triangle's material: 0x2000000 ("holes in arenas")
and 0x11 in the low five bits (the invisible walls round every zone, some flat) are never ground. Kawari kept the
materials (since 2026-10-30) but stood on both. Now `collision::walkable_material` says which: such a triangle is
still a wall, never a floor, for every walker; and `kawari-navimesh` makes no navmesh ground of it (for zones built
from now on). Whether the surface over Castrum Meridianum's road is one of them isn't known without the collision
file: a bot put down by `on_the_players_ground` logs that surface's material, so the next run says. Test
`invisible_walls_and_holes_are_never_floors`.

**Material 0x2006 is passed through** (Bob's screenshots and marks of 2026-11-26, the Praetorium's rubble outside the
blasted wall at about (238, 157, -39): "adds bumps to the ground that the bots are visibly getting stuck on"). Read
through the ControlPanel's harness (2.37.0 serves the collision file): the rubble is 525 triangles of material 0x2006,
150.4 to 160.3 high over a floor of 0x7006 at about 157. Bob walked the way the bots were held on, (238.06, -39.42) to
(236.79, -41.04), at 157.0-157.3, through rubble faces 0.6 to 1.4 yalms over his feet, standing on the 0x7006 under it.
Across four of his captures (about 3700 moves) his body went through 0x2006 faces 31 times and through no other
material that isn't a gimmick's, though he passed walls of 0x2000, 0x7000, 0x7006 and 0x7400 hundreds of times; of
his 165 positions over the rubble, 148 stood on the 0x7006 under it and 15 had rubble over his feet. So
`collision::passable_material` (0x2006 in the low 16 bits; which bit says so isn't known) is no wall and no floor for
any walker, and `kawari-navimesh` leaves it out of the navmesh; a collision file of version 9 or older that has some
is made again (version 10), so the Praetorium's navmesh, which went round the rubble, is made again on its next visit.
The bump guess of `434e6863a` was wrong (the rubble isn't low; it's not there for the client). Test
`the_praetoriums_rubble_is_passed_through`.

"Standing in the air" itself was the floor (Bob, the same day: "literally standing in the air about 1 yalm … a fix you
made for Cape Westwind's boss"): since 2026-11-18 anyone with a second surface less than 2 yalms over the floor they
stood on was put on that surface (`collision::settle`'s `HEADROOM`); now only someone between the two goes up, not
one standing on the lower ([Combat](combat.md)).

**In combat, round the way their player walked** (2026-11-24, Bob's mark in the Praetorium on `095404aa3`: "Orra Fenra
never cleared the exit of the walkway and is now broken"; "if they snag anywhere and get into combat they go pure
stupid and don't know how to actually path through it and go back to run at a wall forever"). Read through the
harness: the tank bot went out of the walkway by the hole Bob had gone out of, and an enemy of the ten came up from
the room south of it; 7 yalms apart, a wall between, each walked at the other for two minutes (the log's "stepping
round it" every 5 s, the capture's ActorMoves going back and forth over a yalm). The navmesh had no way between them,
and in a duty a path the navmesh can't finish went straight on from where it stopped, however far and through
whatever was there. Out of combat a bot already went the way its player walked; in combat it's walked as the enemies
are (`npc_behavior.rs`), which never did. Now:

* where the navmesh stops short, a walker goes straight on only where it can walk it over the collision
  (`straight_on`); otherwise as near as the navmesh goes (enemies), and a party bot
* goes round by its player's footsteps (`by_the_footsteps`): its way to the nearest of them it can get to (the
  navmesh's, or straight on), along them, on or back, to the one nearest whom it's after, and on from there if it can
  (`walkers_way`). The same when a bot is held up by a wall on its way (its patience run out), before stepping round
  it;
* where its player walked (within `TRODDEN_WITHIN`), a bot in combat goes on through what the collision has there
  without waiting, as out of combat.

Test `a_bot_cut_off_from_its_foe_goes_round_the_way_its_player_walked`. Where the wall between them was, and why the
navmesh had no way there, isn't known without the collision file; untested in game.
