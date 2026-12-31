# Debug Commands

These special debug commands start with `!` and are custom to Kawari.

| Usage | Details|
| --- | --- |
| `!acs <category> <param1 (optional)> <param2 (optional)> <param3 (optional)> <param4 (optional)>` | Send an ActorControlSelf to the player. |
| `!achievement <id>`, `!achievement clear <id>`, `!achievement check` | Completes an achievement (with the pop-up), takes one away, or completes every one whose requirements are met. |
| `!ai_disable` | Disables AI for enemies in the current area. |
| `!condition <name>` | Forcefully sets a condition, see `condition.rs` for what is supported. |
| `!cf <id>` | Joins the Content Finder ID specified as if you'd queued. |
| `!classjob <id>` | Unlocks said class/job at level 1, and gives you a job crystal (if applicable). |
| `!clearconditions` | Forcefully clears all conditions set on your character. |
| `!emptypacket <opcode> <size>` | Sends an empty IPC packet with a given opcode and size. |
| `!equip <name>` | Forcefully equip an item, useful for bypassing class/job and other client restrictions. This will *overwrite* any item in that slot! |
| `!fate <id>` | Starts this FATE. |
| `!fateinfo` | Tells you information about the FATE you're standing in. |
| `!fatecomplete`| Completes the FATE that you're standing in. |
| `!festival <id1> <id2> <id3> <id4>` | Sets the festival in the current zone. Multiple festivals can be set together to create interesting effects. |
| `!directorscene <scene> <flags in hex (optional, 40000)>` | Play a scene of the current content director (such as a quest battle's), the way its victory fanfare (60001) is played. |
| `!forkopcodes` | List this fork's own opcodes (`resources/data/fork_opcodes.yml`): which are known for the current game version, and how to find the rest. |
| `!finishevent` | Forcefully finishes the current event, useful if the script has an error and you're stuck talking to something. |
| `!gate <id>` | Spawns a non-functional debug GATE. |
| `!item <name>` | Gives you an item matching by name. |
| `!itemlevel <level>` | Temporarily set your own item level. |
| `!mark <what you saw>` | Writes a note into your packet capture and the server log: your words, then the zone, where you stand and face, and your quests' steps. For anyone, not just GMs; a diagnostics bundle lists the marks with their capture line, and the battle replay shows them. See [Recorder and diagnostics](fork/recorder-and-diagnostics.md#mark). |
| `!mapeffect <state> <timeline_id> <index>` | Sets the map effect at index to a new state. |
| `!mount <id/name>` | Allows you to mount in any zone, on the specified mount ID/name. |
| `!monies` | Give a unreasonable amount of some currencies. |
| `!nudge <distance> <up/down (optional)>` | Teleport forward, back, up or down `distance` yalms. Specifying up or down will move the player up or down instead of forward or back. |
| `!ofbg <id> <phase (optional)>` | Sets the background scenery to the given `id` during Ocean Fishing content. For a list of ids, refer to the `IKDSpot` Excel sheet. Changing `phase` doesn't seem to do much, but you can try it out here. |
| `!rawpacket <opcode> <hex>` | Sends an IPC packet with a given opcode, its contents written as hex. |
| `!rawsweep <from> <to> <hex>` | Sends the same IPC packet with every opcode in a range that Kawari doesn't know yet, to find one the client reacts to. |
| `!reload` | Reloads `Global.lua` that is normally only loaded once at start-up. |
| `!unlockbuddyequip <id>` | Unlocks the specified BuddyEquip (Companion Barding) ID. |
| `!unlockcontent <id/all>` | Unlocks the specified instanced content. The ID to use is from the InstanceContent Excel sheet. |
| `!shortcut <id>` | Teleports to a content shortcut defined in the Lua script. |
| `!skipintro` | Teleports you to Limsa, unlocks all features and completes all quests. |
| `!spawnmonster <id>` | Spawn a monster for debugging. |
| `!spawn playernpc <class>` | A party bot of that class joins you (`whitemage`, `PLD`, ...); `!spawn playernpc dismiss` sends yours away. See [Party Bots](fork/party-bots.md). |
| `!spectator` | Switches you to the specator camera, which can fly everywhere but still responds to collision. There's currently no way to toggle it back off. |
| `!strikingdummy` | Summons a striking dummy at your location. |
| `!togglemount <id>` | Toggles the unlock status of the specified mount ID. |
| `!toggleglassesstyle <id>` | Toggles the unlock status of the specified GlassesStyle ID. |
| `!toggleornament <id>` | Toggles the unlock status of the specified ornament ID. |
| `!togglechocobotaxistand <id>` | Toggles the unlock status of the specified ChocoboTaxiStand ID. |
| `!togglecaughtfish <id>` | Toggles the caught status of the specified fish ID. |
| `!togglecaughtspearfish <id>` | Toggles the caught status of the specified fish ID (for Spearfishing). |
| `!toggletripletriadcard <id>` | Toggles the unlock status of the specified Triple Triad Card ID. |
| `!toggleadventure <id>` | Toggles the unlock status of the specified Adventure (Sightseeing) ID. |
| `!toggleminion <id>` | Toggles the unlock status of the specified minion ID. |
| `!toggleaethercurrent <id>` | Toggles the unlock status of the specified Aether Current ID. |
| `!toggleaethercurrentcompflgset <id>` | Toggles the unlock status of the specified AetherCurrentCompFlgSet ID. |
| `!toggleallcutscene` | Marks all cutscenes as seen. |
| `!yell <id>` | Sends a debug NpcYell. |
| `!path <id> <path id>` | Sends a particular NPC to follow a path. Not very useful. |
| `!target` | Prints your currently targeted actor. |
| `!treasurehunt` | Spawns a debug treasure hunt at your location. |
| `!leve <id>` | Begins a debug levequest at your location. |
| `!complete_duty` | Forcefully completes the current duty and makes the exit visible. |
| `!aoetest <id>` | Spawns the AoE tester with a given action ID. |
| `!delhouse` | Unconditionally deletes your personal estate from the database for testing purposes. |
| `!seals <amount>` | Give yourself that many seals of your Grand Company (a quest's that weren't given, for one). |
