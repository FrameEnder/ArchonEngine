use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use kawari::{
    common::{
        ContentDirectorEvent, DirectorEvent, DirectorTrigger, DutyOption, EventState,
        GimmickAccessorType, GimmickRectEvent, HandlerId, HandlerType,
        InstanceContentDirectorEvent, LeveDirectorEvent, LogMessageType, ObjectId, ObjectTypeId,
        ObjectTypeKind, Position, PublicContentType, TerritoryIntendedUse, WarpType,
        timestamp_secs,
    },
    config::get_config,
    ipc::chat::ChatChannelType,
    ipc::zone::{
        ActorControlCategory, ActorControlSelf, ActorSetPos, BattleNpcSubKind, ChatMessage,
        DisplayFlag, DutyFinderSetting, EventLogMessage, MapEffects, ObjectKind, PlayerVisibility,
        PrepareZoning, ServerZoneIpcData, ServerZoneIpcSegment, SpawnObject, TreasureKind,
        WalkInEvent, WeatherChange,
    },
};
use mlua::{Function, LuaSerdeExt, UserData, UserDataMethods, Value};
use parking_lot::Mutex;

use crate::{
    ClientId, FromServer, GameData, QUEST_BATTLE_SCENE_FINISH, QUEST_BATTLE_SCENE_FINISH_FLAGS,
    ToServer,
    lua::KawariLua,
    server::{
        WorldServer,
        actor::NetworkedActor,
        effect::{gain_effect_instance, lose_effect_instance},
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
        task::QueuedTaskData,
    },
};

/// Which of an EObj's objects a director means (`delete_eobj`'s and `eobj_control`'s last argument): one, named by
/// its EObj or layout ID (nothing given); every one of that EObj (`true`); or the one of them nearest a spot (a
/// position). The Ultimate Weapon's last battle's helpers leave seven of EObj 2012984 at once, none in the layout:
/// the one the player walks into goes alone, the rest together (Bob's Chronofoil capture 50e72631.)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WhichEObj {
    One,
    All,
    Nearest(Position),
}

impl WhichEObj {
    fn from_lua(lua: &mlua::Lua, value: Value) -> Self {
        match value {
            Value::Boolean(true) => Self::All,
            Value::Table(_) => lua
                .from_value::<Position>(value)
                .map(Self::Nearest)
                .unwrap_or(Self::One),
            _ => Self::One,
        }
    }

    pub(crate) fn of(&self, instance: &Instance, id: u32) -> Vec<ObjectId> {
        match self {
            Self::One => instance
                .find_object_by_eobj_or_layout_id(id)
                .into_iter()
                .collect(),
            Self::All => instance.objects_of_eobj(id),
            Self::Nearest(spot) => instance
                .objects_of_eobj(id)
                .into_iter()
                .filter_map(|actor_id| match instance.find_actor(actor_id) {
                    Some(NetworkedActor::Object { object, .. }) => {
                        Some((actor_id, object.position.0.distance(spot.0)))
                    }
                    _ => None,
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(actor_id, _)| actor_id)
                .into_iter()
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LuaDirectorTask {
    HideEObj {
        base_id: u32,
    },
    ShowEObj {
        base_id: u32,
    },
    DeleteEObj {
        base_id: u32,
        which: WhichEObj,
    },
    /// Spawn an event object of the zone's layout (moved to `position`), or, when the layout has none, one made from
    /// its EObj row alone, as retail spawned Haukke Manor's dropped keys (layout ID 0, the director's handler; Bob's
    /// Chronofoil captures of 2026-11-02.) `args2` is SpawnObject's, as retail sent it (EObj-specific.) `state` is
    /// its event state, when it isn't the layout's: the two objects by the bound Scions of Escape from Castrum
    /// Centri's battle came with 1 and their own layout IDs as `args2` (Bob's Chronofoil capture d1c46dff.)
    SpawnEObj {
        base_id: u32,
        position: Option<Position>,
        args2: Option<u32>,
        state: Option<u8>,
        /// Retail's flags byte for it (`SpawnObject::flag_4`: bit 0 not targetable, bit 2 unknown), when the
        /// script gives one.
        flags: Option<u8>,
        /// Its facing, when the script gives one (the lightning the last battle's helpers leave faced as they did.)
        rotation: Option<f32>,
    },
    SendVariables,
    AbandonDuty {
        actor_id: ObjectId,
    },
    BeginEventAction {
        actor_id: ObjectId,
        target: ObjectId,
        action_id: u32,
    },
    FinishGimmickEvent {
        actor_id: ObjectId,
    },
    /// A WalkInEvent to one player (`director:walk_in_event`.)
    WalkIn {
        actor_id: ObjectId,
        event: WalkInEvent,
    },
    LogMessage {
        id: u32,
        params: Vec<u32>,
    },
    /// Spawn a BNpc by layout ID as this actor (`spawn_bnpc` returns it, so a script can tell apart several spawned
    /// from one layout ID, like the Copperbell Mines' three helpers sharing 9054923.)
    SpawnBattleNpc {
        id: u32,
        actor_id: ObjectId,
        /// Where, if not its layout's spot (and its facing, if given): the Thousand Maws of Toto-Rak's last boss put its
        /// adds (one layout ID for each kind) wherever it called them.
        at: Option<(Position, Option<f32>)>,
    },
    /// Spawn a BNpc (by layout ID) tethered to another actor (an actor ID: a player, a bot; or a BNpc's layout ID):
    /// the line the client draws between them, a Channeling row, comes with its spawn and goes when it dies (retail:
    /// Tam-Tara's shields to Galvanth; the Praetorium's Death Claws to one of the party, Channeling 17.) `actor_id` is
    /// the one it's given; `at` where, if not its layout's spot.
    SpawnTetheredBattleNpc {
        id: u32,
        to: u32,
        channeling: u16,
        actor_id: ObjectId,
        at: Option<(Position, Option<f32>)>,
    },
    /// Remove a BNpc (by layout ID) without it dying, e.g. the background fighters before a quest battle's cutscene.
    DespawnBattleNpc {
        layout_id: u32,
    },
    /// Fix a BNpc's (actor or layout ID) target on someone (`Instance::fixed_targets`), or no longer (None).
    FixateBattleNpc {
        who: u32,
        on: Option<u32>,
    },
    /// Keep a BNpc (actor or layout ID) where it stands till it's hurt, `seconds` at the most
    /// (`Instance::standing_till_hit`.)
    StandTillHit {
        who: u32,
        seconds: f32,
    },
    /// Have the party's damage dealers go for an NPC (actor or layout ID) first (`Instance::party_focus`.)
    FocusBattleNpc {
        who: u32,
    },
    /// Two NPCs (actor or layout IDs) with one health between them from now (`Instance::shared_health`): what either
    /// loses, both have. `None` for the second: the first shares with nobody any more.
    ShareHealth {
        one: u32,
        other: Option<u32>,
    },
    /// An action's damage so many times what it would be, from now; 1 or `None`: as ever (`Instance::action_scales`.)
    ScaleAction {
        action_id: u32,
        factor: Option<f32>,
    },
    /// Let an NPC (actor or layout ID, an event NPC too) go without telling the clients (`NetworkState::let_go_unseen`):
    /// the next spawn takes its place, as retail's took the Praetorium's Gaius.
    LetGoUnseen {
        who: u32,
    },
    /// `tick`: damage every 3 s while the actor has the status, from no one (`periodic.rs`): Heart of the Forest's
    /// one who prays under status 324 (quest battle 76.)
    GainEffect {
        actor_id: ObjectId,
        id: u16,
        param: u16,
        duration: f32,
        tick: Option<i32>,
    },
    /// The status `id` on an actor ends now (`effect::lose_effect_instance`): the Navel's Granite Gaol (292) as the
    /// gaol holding them breaks.
    LoseEffect {
        actor_id: ObjectId,
        id: u16,
    },
    /// A BNpc (actor ID or layout ID) kept `distance` yalms in front of another, facing as it faces, wherever that one
    /// goes (`Instance::attached_npcs`): the Navel's Heart of the Mountain at Titan's chest.
    AttachBattleNpc {
        who: u32,
        to: u32,
        distance: f32,
    },
    /// A BNpc spawned as a part of another (BattleNpcSubKind Part, the other's actor ID in the spawn's `pet_id`), in
    /// front of it and attached there: the client draws and targets it where the other's model has it, as retail
    /// spawned the Navel's Heart of the Mountain in Titan's chest (Bob's Chronofoil captures 650dbfd8, 0fd8bce0 and
    /// 48aaf6fe: subkind 1, Titan's actor ID, no layout ID, display flags 0x40003, his facing.) Spawned as an ordinary
    /// enemy, its target ring stood on the ground before him (Bob's bundle 20261109-201914.)
    SpawnPartBattleNpc {
        id: u32,
        actor_id: ObjectId,
        to: u32,
        distance: f32,
    },
    SetBGM {
        id: u32,
    },
    /// A boss that isn't the duty's last fell: its EXP to every player (InstanceContent.BossExp, counted from 1.)
    BossFell {
        index: u8,
    },
    /// One of the director's commands by number (ActorControlSelf 109 `[director, id, args…]`), for those with no
    /// name: Cape Westwind's `0x10000001 [text]` and `0x10000002 [text]`, InstanceContentTextData rows.
    Command {
        id: u32,
        args: [u32; 7],
    },
    /// An ActorControlSelf of any category to every player (`director:control_self`.)
    ControlSelf {
        category: u32,
        params: [u32; 5],
    },
    /// What each action costs the bearer of a status (`Instance::action_tolls`; 0: nothing any more.)
    ActionToll {
        who: u32,
        status: u16,
        amount: u32,
    },
    /// A hit of these actions ends the status on whom it lands (`Instance::hit_ends`; no actions: none do.)
    HitEnds {
        status: u16,
        actions: Vec<u32>,
    },
    /// The least health damage leaves an NPC (0: none), `Instance::health_floors`.
    SetHealthFloor {
        who: u32,
        health: u32,
    },
    /// An NPC's health set outright (None: full), as a boss gets its health back between two parts of its fight.
    SetHealth {
        who: u32,
        health: Option<u32>,
    },
    SealBossWall {
        actor_id: ObjectId,
        id: u32,
        place_name: u32,
        time_until: u32,
    },
    SpawnBoss {
        bnpc_id: u32,
        wall_id: u32,
        line_id: u32,
        place_name: u32,
        /// The layout's range (an EventRange or MapRange's layout ID, 0 for none) the room's floor is: see
        /// `DirectorBoss::arena`.
        arena: u32,
        floor: Option<ArenaFloor>,
    },
    /// A boss arena whose boss is spawned some other way (or later): sealed `wall_id` 15 s after the boss or one of
    /// `triggers` (layout IDs) goes for someone, unsealed when the boss dies. The Tam-Tara Deepcroft's rooms seal as
    /// their pack is pulled and open when the boss that pack calls dies.
    BossRoom {
        bnpc_id: u32,
        wall_id: u32,
        line_id: u32,
        place_name: u32,
        triggers: Vec<u32>,
        arena: u32,
        floor: Option<ArenaFloor>,
    },
    /// Whether a BNpc takes damage (`director:set_invulnerable`.)
    SetInvulnerable {
        layout_id: u32,
        invulnerable: bool,
    },
    /// What a coffer held on retail, one list of items per recorded opening (`server/loot.rs`.)
    TreasureLoot {
        base_id: u32,
        openings: Vec<Vec<u32>>,
    },
    /// What a coffer may hold besides what was recorded: the wiki's list for it (`director:treasure_pool`.)
    TreasurePool {
        base_id: u32,
        items: Vec<u32>,
    },
    SpawnTreasure {
        id: u32,
    },
    VariantVoteRoute {
        npc_route: u32,
    },
    /// Play a cutscene (scene 3 with its ID), with the scene's parameters after the ID: `DEFAULT_CUTSCENE_PARAMS`
    /// unless the script gives its own.
    /// Where players are sent back to after a wipe from now on (`Instance::quest_battle_start`, as a quest's solo
    /// duty has from its script): a duty whose fight has moved on from its entrance. The Porta Decumana's second
    /// arena.
    SetStart {
        position: Position,
        rotation: f32,
    },
    /// Cuts short what an NPC (actor ID or layout ID) is casting, as the fight itself does
    /// (`action::cut_cast_short`): the cast never lands, CancelCast with `message` (537 unless given.)
    StopCast {
        npc: u32,
        message: u32,
    },
    PlayCutscene {
        cutscene_id: u32,
        params: Vec<u32>,
    },
    UpdateShortcut {
        poprange_id: u32,
    },
    /// Put a player on a mount as an event does, with no summoning cast, or take them off theirs (mount 0):
    /// `mount_player`.
    MountPlayer {
        actor_id: ObjectId,
        mount: u16,
    },
    /// Point the duty's shortcut at a spot instead of a pop range (`update_shortcut_spot`).
    UpdateShortcutSpot {
        position: Position,
        rotation: f32,
    },
    /// Send this player through a shortcut: to `pop_range_id`, or (without one) to where the duty's shortcut
    /// points now (`update_shortcut`).
    UseShortcut {
        actor_id: ObjectId,
        pop_range_id: Option<u32>,
    },
    CompleteDuty,
    /// Win a quest battle, which also moves its quest to this sequence. "Duty Complete" shows straight away; unless
    /// `stay`, the players are then sent back, otherwise they stay until `LeaveQuestBattle`.
    CompleteQuestBattle {
        sequence: u8,
        stay: bool,
        /// The scene played before they're sent back, see `QUEST_BATTLE_SCENE_FINISH`.
        finish_scene: u16,
        /// Its scene flags, see `QUEST_BATTLE_SCENE_FINISH_FLAGS`.
        finish_flags: u32,
        /// Quest variables (index 0-5, value) set in the same journal update as the sequence (Lurkers in the Grotto's
        /// ITEM0, UI8BH, as retail sets it on winning.)
        variables: Vec<(u8, u8)>,
        /// The finish scene's parameters. With any, it's a duty's closing cutscene (the cutscene's ID first), played
        /// in a GameComplete event: Cape Westwind's scene 4 with `[263, 1]`.
        finish_params: Vec<u32>,
        /// Whether "Duty Complete" and its fanfare (`QUEST_BATTLE_SCENE_COMPLETE`) play before the finish scene.
        /// Retail skips them when the battle ends on a timer into a cutscene (Lord of the Inferno's: scene 7 at once.)
        fanfare: bool,
        /// A LogMessage row the quest's own event shows as the finish scene ends (Austerities of Wind's LOGMESSAGE0,
        /// 3675: retail's EventLogMessage from quest 1095 then, Bob's Kawari Recorder export of 2026-11-12.)
        quest_log: Option<u32>,
    },
    /// Play one of the director's scenes for every player (e.g. a cutscene halfway through a quest battle), with
    /// these scene flags. The script's `onSceneFinished(director, scene)` is called when a player finishes it.
    PlayScene {
        scene: u16,
        flags: u32,
        /// The scene's parameters and its event's argument, when the script gives them (Cape Westwind's scene 5 as
        /// the player falls: `[1, 2]` in a GameProgress event with 2, Bob's Chronofoil capture 9ba7d981.)
        params: Vec<u32>,
        arg: Option<u32>,
    },
    /// The fight is over: every NPC stops fighting (`npc_behavior::end_fight`.)
    EndFight,
    /// Send the players of a won quest battle back (see `CompleteQuestBattle`'s `stay`.)
    LeaveQuestBattle,
    /// Move every player to a position in the same instance through a loading screen, as retail does after To Guard
    /// a Guardian's cutscene (PrepareZoning to the same territory, then ActorSetPos; the client then finishes zoning
    /// and gets ZoneIn). A cutscene that ends this way leaves the client waiting for it.
    WarpPlayers {
        position: Position,
        rotation: f32,
    },
    /// Whether every player being down is left alone (true) instead of being a party wipe: a fight that fells the
    /// player itself and gets them up again (The Ultimate Weapon's last battle, InstanceContent 5061.)
    HoldWipe {
        held: bool,
    },
    /// Every fallen player gets up where they lie, whole (the same battle: 60 s after falling, retail's player had
    /// full health and their conditions back, with no loading screen.)
    RevivePlayers,
    /// Lose a quest battle, which sends the players back to where they entered it.
    FailQuestBattle,
    /// Make a BNpc use an action on another BNpc (by layout ID), or on the player if there's no target.
    UseAction {
        layout_id: u32,
        action_id: u32,
        target: Option<u32>,
    },
    /// A BNpc says a line of quest text (by its key) in /say, e.g. an ally's battle chatter.
    Say {
        layout_id: u32,
        key: String,
    },
    /// Someone says the quest battle's quest's `number`th battle talk line (1-based, in key order), see
    /// `GameData::get_quest_battle_talk`. It comes from the BNpc at `layout_id`, under the name `name_id` (BNpcName) if
    /// given, for speakers that aren't there, like the masked mage.
    SayBattleTalk {
        layout_id: u32,
        name_id: Option<u32>,
        number: usize,
    },
    /// Shows the battle talk window (DirectorPopupMessage), as retail does in quest battles: `text_id` is the
    /// content's text (InstanceContentTextData; one outside the content's range crashes the client, so use recorded
    /// IDs), `name_id` the speaker's BNpcName and `icon` the portrait. It comes from the BNpc at `layout_id` if
    /// it's there. `kind` is the speaker's ObjectKind: 2 (BattleNpc, `name_id` a BNpcName) or 3 (EventNpc, `name_id`
    /// an ENpcResident); the client crashes on a name that isn't in the sheet `kind` points it to.
    BattleTalk {
        layout_id: u32,
        name_id: u32,
        text_id: u32,
        icon: u32,
        duration_ms: u32,
        kind: u8,
        /// The packet's byte after `kind`: 0 in nearly every battle talk of the captures; 6 for the Porta Decumana's
        /// ten lines under BNpcName 2183 and none of its others (Connor's Chronofoil capture af05916c and Bob's
        /// 9ba7d981.) What the client draws differently for it isn't known.
        style: u8,
    },
    /// Where the party goes as an enemy casts `action` from near `caster` (x, z; anywhere if None): retail's Duty
    /// Support members' spots for it, by role (`dodge::AuthoredSpots`.)
    PartySpots {
        action: u32,
        caster: Option<(f32, f32)>,
        spots: crate::server::dodge::RoleSpots,
        react: (f32, f32),
        inside: bool,
    },
    /// Sends the party to spots for `seconds`, whatever is being cast (`dodge::PartyCue`); None calls them off.
    PartyPositions {
        spots: Option<crate::server::dodge::RoleSpots>,
        seconds: f32,
        everyone: bool,
    },
    /// Sends one member of the party (an actor ID) to a spot for `seconds`, before its role's spot
    /// (`dodge::MemberCue`); None calls it off.
    MemberPosition {
        member: ObjectId,
        at: Option<(f32, f32)>,
        seconds: f32,
    },
    /// The arena's floor and its edge (`director:floor`, `brink.rs`.)
    Floor {
        brink: Option<crate::server::brink::Brink>,
    },
    /// Names something on the ground that hurts whoever stands in it (`dodge::Hazard`): a circle `radius` wide, gone
    /// after `seconds`. None takes `key`'s away.
    Hazard {
        key: u32,
        circle: Option<(glam::Vec3A, f32)>,
        seconds: f32,
    },
    /// Sends a BNpc along a line to `to` at `speed` yalms a second after `delay` seconds, `helper` (or itself) using
    /// `action` where it is every `every` seconds from `cast_after` seconds on until it arrives (`server/sweep.rs`.)
    SweepBattleNpc {
        who: u32,
        to: Position,
        speed: f32,
        delay: f32,
        helper: Option<u32>,
        action: u32,
        every: f32,
        cast_after: Option<f32>,
        /// It goes with its walk (ActorMove's movement type 2) whatever its speed, as QB86's darting bombs did.
        walking: bool,
        /// The points it goes by on its way to `to`, without stopping (`sweep_bnpc_path`; none: straight.)
        via: Vec<Position>,
        /// Which of those points and `to` it jumps down to (`Sweep::falls`.)
        falls: Vec<usize>,
    },
    /// Plays an animation (ActionTimeline) on a BNpc, as retail's Sastasha captain does as he calls his men through the
    /// gate (980.)
    PlayActionTimeline {
        layout_id: u32,
        timeline_id: u32,
    },
    /// Several NPCs (actor or layout IDs) play an animation each in the same moment, sent from the first
    /// (`ActionTimelineSync`.)
    PlayTogether {
        played: Vec<(u32, u32)>,
    },
    /// Has the party NPC (Duty Support member) of a role ("tank", "healer", "melee", "ranged") yell a line from the
    /// NpcYell sheet, `delay` seconds from now: the duty's story lines, at the moments retail's members said them.
    /// `otherwise`: the role and line said instead when no party NPC plays `role` (the player does.)
    PartyNpcYell {
        role: String,
        npc_yell_id: u32,
        delay: f32,
        otherwise: Option<(String, u32)>,
    },
    /// Has an NPC yell a line from the NpcYell sheet: a speech bubble over them, and the line in chat.
    Yell {
        layout_id: u32,
        npc_yell_id: u32,
    },
    /// Change the director's sequence, which the client's script for it reacts to (e.g. `OnSequence001`.)
    SetSequence {
        sequence: u8,
    },
    /// Whether an aggressive BNpc notices whoever comes close (the default) or only fights when hit or sent after
    /// someone.
    SetNotice {
        layout_id: u32,
        notices: bool,
    },
    /// BNpcs (layout IDs) that keep to a boss room, a circle round `middle` (`Room`, `director:keep_in_room`.)
    KeepInRoom {
        layouts: Vec<u32>,
        middle: glam::Vec3A,
        radius: f32,
    },
    /// How close (in yalms) a BNpc gets to its target before attacking: melee (3) or a caster's range (15.)
    SetAttackRange {
        layout_id: u32,
        yalms: f32,
    },
    /// Keep a BNpc within `yalms` of every one of its anchors (BNpcs by layout ID; `None` is the player): it heads back
    /// to the middle of them when it's further from any, whatever it's fighting (a support near the tank and the
    /// player.) No anchors or no distance stops it.
    KeepNear {
        layout_id: u32,
        anchors: Vec<Option<u32>>,
        yalms: Option<f32>,
    },
    /// Have a BNpc stand behind the enemy another BNpc (the tank) is fighting, `yalms` beyond it: out of its frontal
    /// cones and cleaves, where a support belongs. `None` stops it.
    StandBehind {
        layout_id: u32,
        tank: u32,
        yalms: Option<f32>,
    },
    /// Make a BNpc hate another BNpc (by layout ID), or the player if there's no target, by this much enmity.
    SetHate {
        layout_id: u32,
        target: Option<u32>,
        amount: u32,
    },
    /// A map effect's state and timeline (DirectorMapEffect): `state` 1 for most; Brayflox's Longstop's puddles went
    /// to 4 with timeline 8 as they burst (Bob's Chronofoil capture 44df02fc of 2026-11-03.)
    MapEffect {
        index: u32,
        timeline_id: u32,
        state: u16,
    },
    /// The same, for the map effect on a layout object (`layout_id`, e.g. a SharedGroup of the duty's LGB): its index
    /// is where that ID stands in the InstanceContent's ContentDirectorManagedSG list (`GameData::get_map_effects`,
    /// the list retail's DirectorSetupMapEffects follows), or `otherwise` when it isn't in it.
    MapEffectAt {
        layout_id: u32,
        timeline_id: u32,
        state: u16,
        otherwise: Option<u32>,
    },
    /// See `director:eobj_timeline`.
    EObjTimeline {
        id: u32,
        states: [u32; 2],
        gone: Option<bool>,
    },
    /// See `director:stops_sheltering`.
    StopsSheltering {
        npc: ObjectId,
    },
    /// Send an EObj (by EObj ID or layout ID) an ActorControl by its category and parameters, for the ones Kawari has
    /// no name for: the Copperbell Mines' blasts (413 with 8, 2 on the charge as it goes off, Bob's captures of
    /// 2026-10-25.)
    EObjControl {
        id: u32,
        category: u32,
        params: [u32; 4],
        which: WhichEObj,
    },
    /// Fade a BNpc (actor ID or layout ID) out, as retail does before taking away one that leaves without dying
    /// (ActorControl `FadeOut`, 607); the script despawns it a moment later (`despawn_bnpc`.)
    FadeOutBattleNpc {
        who: u32,
    },
    /// A BNpc (actor ID or layout ID) gives up the fight and runs back to where it appeared, paying no attention to
    /// anyone (as an enemy leashed in the open world does; it keeps its health): Brotherly Love's beast as its friends
    /// fell (Bob's Chronofoil capture 5fcc970c.) With `to`, it runs there instead (its home from then on): Haukke
    /// Manor's eye to the last room's door. A cast it's in the middle of is cancelled (CancelCast 537, as retail
    /// cancelled the eye's 514.)
    RetreatBattleNpc {
        who: u32,
        to: Option<glam::Vec3A>,
    },
    /// Make a BNpc (actor ID or layout ID) targetable or not (ActorControl `SetTargetable`, 54, to everyone around):
    /// the Thousand Maws of Toto-Rak's room bosses wait in their webs untargetable until their room's guards are down.
    SetTargetable {
        who: u32,
        targetable: bool,
        /// No packet: the server's side alone, for one the client already shows so from its spawn (the Porta
        /// Decumana's three in the middle, whose display flags 393224 retail's client never let anyone target and
        /// no action of retail's ever named: Bob's Chronofoil captures 9ba7d981 and 6320ae56.)
        quiet: bool,
    },
    /// Send a BNpc (actor ID or layout ID) an ActorControl by its category and parameters, for the ones Kawari has no
    /// name for (as `EObjControl`): the Thousand Maws of Toto-Rak's last boss's 30 and 31 as its tail comes off.
    BattleNpcControl {
        who: u32,
        category: u32,
        params: [u32; 4],
    },
    /// A BNpc (actor ID or layout ID) gets off its mount where it is: ActorControl 930 (PlayDismountAnimation) with
    /// where it stands and faces, as retail's for a player and for In the Eyes of Gods and Men's Haurchefant (Bob's
    /// Chronofoil captures 3c56e09f, 130088ec, 21f967d2: his x, y, then rotation and z packed), and its spawn on foot
    /// from then on.
    DismountBattleNpc {
        who: u32,
    },
    /// A BNpc (actor ID or layout ID) dies where it stands, as if its health ran out (`actor::kill_actor`): the
    /// Thousand Maws of Toto-Rak's last boss's eggs, gone with their own blast.
    KillBattleNpc {
        who: u32,
    },
    /// The duty's objectives (ContentDirector 0x80000016 and 0x80000015): `done` is done, and `next` is the one now, if
    /// there's another.
    Objective {
        done: u32,
        next: Option<u32>,
    },
    /// The weather everyone in the instance sees now (WeatherId), fading in over `fade` seconds; `forced` as retail's
    /// second byte (1 for the Thousand Maws of Toto-Rak's last fight's, 0 as it went back.)
    SetWeather {
        id: u8,
        fade: f32,
        forced: bool,
    },
    /// Show the duty's exits (every event object in the zone whose gimmick is the duty exit, `Zone::exit_eobjs`.)
    ShowExits,
    /// Show the duty's shortcuts (`Zone::shortcut_eobjs`: 2000700, or Castrum Meridianum's 2000603, `is_duty_shortcut`.)
    ShowShortcuts,
    /// Bring a BNpc spawned hidden (its display flags have INVISIBLE, as retail's spawn had) into view `delay` seconds
    /// from now: ActorControl `Appear` (a fade-in, and `action_timeline` played on it) then `SetTargetable`, as retail
    /// did for the Copperbell Mines' ambushing gigas (158, 0.6-0.9 s after their spawn; Bob's captures of 2026-10-25.)
    AppearBattleNpc {
        layout_id: u32,
        action_timeline: u32,
        delay: f32,
        fade_in: bool,
        targetable: bool,
    },
    /// Put a BNpc (by actor ID, or layout ID) somewhere at once: an ActorSetPos from it to everyone, as retail moves
    /// its invisible helpers before they cast (the Copperbell Mines' first boss's three markers.)
    /// (`rotation` None keeps the way it faces: `warp_bnpc`'s `keep_facing`, as Castrum Meridianum's last boss going
    /// from one volley's spot to the next, the same facing throughout in retail's ActorSetPos.)
    WarpBattleNpc {
        who: u32,
        position: Position,
        rotation: Option<f32>,
    },
    /// A BNpc (by actor ID, or layout ID) jumps somewhere: ActorControl `SnapNextMove` then an ActorMove there, as
    /// retail's Kottos leapt onto each marked spot in turn (`npc_behavior` picks up from where it lands.)
    JumpBattleNpc {
        who: u32,
        position: Position,
        /// Facing as it lands; `None` faces the way it leapt (retail's Kottos did, on all three of each round.)
        rotation: Option<f32>,
        /// The ActorMove's speed byte (`JUMP_MOVE_SPEED` unless given: Cape Westwind's boss's was 60.)
        speed: Option<u8>,
        /// It keeps the facing it has (with no `rotation`: Cape Westwind's boss landed facing as he had stood.)
        keep_facing: bool,
    },
    /// A BNpc (by actor ID, or layout ID) runs somewhere: one ActorMove there, which the client walks it along, as
    /// retail's last Copperbell boss went to the arena's middle for 28760. `speed` is the ActorMove's speed byte
    /// (`JUMP_MOVE_SPEED` unless given; retail's walk is 20, its run 60.)
    MoveBattleNpc {
        who: u32,
        position: Position,
        rotation: f32,
        speed: Option<u8>,
    },
    /// When a BNpc (by actor ID, or layout ID) on retail's auto-attack clock (`Timeline::auto_attack`) next swings: in
    /// `seconds` from now. For a boss whose specials are on its director's clock: retail's Leviathan swung 3.1 s before
    /// each of them (`content/cfc_72.lua`.)
    AutoAttackIn {
        who: u32,
        seconds: f32,
    },
    /// Make a BNpc (by actor ID) use an action on another actor (by actor ID), or on itself if there's none.
    ActorUseAction {
        actor_id: u32,
        action_id: u32,
        target: Option<u32>,
    },
    /// Draw a BNpc (by actor ID, or layout ID) at another ModelScale row (ActorControl `SetModelScale`), as retail grew
    /// the Copperbell Mines' second boss each round.
    SetModelScale {
        who: u32,
        model_scale_id: u32,
    },
    /// Let a helper go as its boss falls: ActorControl 417 with no one (0xE0000000) from it, as retail sent each of
    /// Kottos' and the last boss's helpers the moment their boss died.
    ReleaseBattleNpc {
        who: u32,
    },
    /// Hold a BNpc (by actor ID, or layout ID): `npc_behavior` leaves it alone, so it does only what the director has it
    /// do, as retail's boss helpers (`Instance::held_npcs`); `false` lets it go back to its own ways.
    /// Keep a BNpc (actor ID or layout ID) busy for `seconds`: it doesn't move, turn or act on its own (no
    /// auto-attacks), but its timeline goes on counting, as retail's Kottos did nothing of its own from 28543 to its
    /// third landing (`Instance::busy_npcs`.)
    BusyBattleNpc {
        who: u32,
        seconds: f32,
    },
    /// A BNpc (actor ID or layout ID) joins the fight of another (`with`, actor ID or layout ID): it takes on the
    /// enmity the party holds on that one (`fight_enmity_of`), so it goes for whoever holds the most (the tank, its
    /// stance and enmity actions) and the rest keep their standing; or the player, if that one is fighting no one. An
    /// add that appears has pulled no one itself, so the party's enmity decides (Bob, 2026-11-23). Retail's Black Eft's
    /// three waves each went for the tank, the moment they appeared (Bob's Chronofoil capture 281f92fb: 14 of 14, 0.0
    /// s); Kawari's waited to notice someone (Bob's mark of 2026-11-23, "reinforcements from the black eft fight don't
    /// auto aggro when spawned like in retail".)
    JoinFight {
        who: u32,
        with: u32,
    },
    /// Hold a BNpc's timeline (actor ID or layout ID) for `seconds`: what comes due meanwhile waits until then (late,
    /// not dropped), while it moves and auto-attacks as ever (`Instance::timeline_held`). A boss's next attack waits
    /// for its helpers' attacks from its last to land: retail's Magitek Vanguard F-1 began Hypercharge as Targeted
    /// Support's marks landed, never with them still down; Kawari's half-second ticks had them on the ground together
    /// for 0.5 and 1.0 s (Bob, 2026-11-22: "I legit saw him cast targetted support inside a thermobaric strike".)
    HoldTimeline {
        who: u32,
        seconds: f32,
    },
    /// Stop a BNpc's timeline's clock (actor ID or layout ID) for `seconds`: everything after comes that much later
    /// (`Instance::timeline_stopped`), where a hold only puts off what comes due meanwhile. Beroald's round (quest battle
    /// 157) went on 4.6 s later with a 9507 of his director's in it than with a 9503.
    DelayTimeline {
        who: u32,
        seconds: f32,
    },
    /// A launcher (`launcher.rs`, by layout ID) goes on (`on`) or stops: retail's Praetorium launchers cast only while
    /// their stretch was fought (the first five from map effect 4 to the ten's fall, the ride's five from its first six
    /// falling to map effect 5, five runs), though the party was near before and after.
    Launcher {
        layout: u32,
        on: bool,
    },
    /// Someone (an actor ID: a player, a bot) thrown through the air to a spot: an ActorControl 220
    /// (ExecuteGimmickJump) from them to everyone with the landing, its GimmickJump row and the duty's count of tosses,
    /// as retail's Jade Stoa threw the one Byakko had seized to the spot a helper had been marked at (row 10, eleven
    /// throws in Bob's Chronofoil capture 84700114, landing to 0.04 yalms of the helper's spot.)
    TossPlayer {
        who: u32,
        to: Position,
        gimmick_jump: u32,
    },
    /// An ActorControl from any actor (an actor ID, a player's or a bot's too, or a BNpc's layout ID) to everyone,
    /// itself included: a marker over one of the party comes from them (retail's Jade Stoa marked everyone with 101,
    /// ActorControl 34 [101, their own ID], from each of them, and Hakutei's one with 87.) `bnpc_control` is a BNpc's,
    /// to the others.
    ActorControlFrom {
        who: u32,
        category: u32,
        params: [u32; 4],
    },
    /// A BNpc's (actor ID or layout ID) attacks on another (`on`) are only shown, or (`shown` false) real again: each
    /// hit lands as a miss and does nothing (`Instance::shown_attacks`). Retail's Cid hit Castrum Meridianum's 9091115
    /// with 29159 and 29160 every 2 s until the cutscene, every one a Miss, its health untouched (four runs.)
    ShowAttacks {
        who: u32,
        on: u32,
        shown: bool,
    },
    /// Keep a BNpc (actor ID or layout ID) where it stands for `seconds`: it doesn't move, but acts as ever (its
    /// timeline, its attacks), as retail's Lady Amandine stood 4.9 s beside her eye where she'd leapt, using her 28643
    /// there (`Instance::rooted_npcs`.)
    RootBattleNpc {
        who: u32,
        seconds: f32,
    },
    /// A BNpc (actor ID or layout ID) holds a guard up in front of it, `degrees` to each side of the way it faces (nil
    /// or 0: lowers it): a hit from inside it does nothing (effect 6, nothing through) and the script hears
    /// `onActorGuarded` (`Instance::front_guards`). Cape Westwind's boss after his 28866.
    GuardFront {
        who: u32,
        degrees: Option<f32>,
    },
    /// Where a BNpc's action at no one is aimed from now on (`Instance::action_aims`): the position its landing
    /// carries. Retail's AoeEffect8 for Cape Westwind's boss's leap (28872) named the arena's middle, where he came
    /// down 1.1 s later, wherever he leapt from.
    AimAction {
        who: u32,
        action: u32,
        position: Position,
    },
    /// Starts a `from_pull` timeline's clock again from now for its points `after` this (an action's ID, as a point
    /// with `restarts` does, or any number the timeline's points use for a phase): a phase the director begins
    /// (Ifrit's at 80 % and 50 %, and after his Hellfire, in the Bowl of Embers.)
    RestartTimeline {
        who: u32,
        anchor: u32,
        /// Seconds into the anchor's points to begin from.
        at: f32,
    },
    HoldBattleNpc {
        who: u32,
        held: bool,
    },
    /// `director:lie_fallen`: a BNpc that isn't faded out and taken away when it falls (`Instance::lies_fallen`), or
    /// is again (`lies` false).
    LieFallen {
        who: u32,
        lies: bool,
    },
    /// `director:raise_bnpc`: one that lay where it fell gets up, whole (`actor::raise_npc`).
    RaiseBattleNpc {
        who: u32,
    },
    /// A BNpc's auto-attacks stopped (`held`) or let go again (`Instance::attacks_held`): its timeline and its moves
    /// go on. Cape Westwind's boss never auto-attacked while the four were out or in his last part (six retail
    /// runs), with players in his reach in both.
    HoldAttacks {
        who: u32,
        held: bool,
    },
    /// `director:engage_bnpc`: into a fight, after `target` (its weapon drawn, its nameplate red), or out of it.
    EngageBattleNpc {
        who: u32,
        target: Option<u32>,
    },
    /// `director:aim_bnpc`: a BNpc's target (SetTarget) and nothing else, its weapon and battle left as they are, or
    /// cleared: retail's Cid took Castrum Meridianum's 9091115 as his target 0.1 to 0.6 s after reaching it, with no
    /// other ActorControl (four runs.)
    AimBattleNpc {
        who: u32,
        target: Option<u32>,
    },
    /// A task for later (`director:delay`): it runs when its time comes, in a later tick.
    Later {
        at: Instant,
        task: Box<LuaDirectorTask>,
    },
}

/// Whether `player` finishing a scene is the end of it for the director (`Instance::cutscene_watchers`): the last of
/// those its cutscene went to who are still here, or a scene that wasn't one of those (a player's own.)
pub(crate) fn last_to_finish(instance: &mut Instance, player: ObjectId) -> bool {
    if !instance.cutscene_watchers.remove(&player) {
        return true;
    }
    let here: std::collections::HashSet<ObjectId> = instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, _)| *id)
        .collect();
    instance.cutscene_watchers.retain(|id| here.contains(id));
    instance.cutscene_watchers.is_empty()
}

/// Any actor by its actor ID (a player too), or failing that a BNpc by layout ID.
pub(crate) fn actor_or_bnpc(instance: &Instance, who: u32) -> Option<ObjectId> {
    if instance.find_actor(ObjectId(who)).is_some() {
        Some(ObjectId(who))
    } else {
        resolve_bnpc(instance, who)
    }
}

/// A BNpc by actor ID, or failing that by layout ID.
fn resolve_bnpc(instance: &Instance, who: u32) -> Option<ObjectId> {
    match instance.find_actor(ObjectId(who)) {
        Some(NetworkedActor::Npc { .. }) => Some(ObjectId(who)),
        _ => instance.find_npc(who).map(|(id, _)| id),
    }
}

/// An NPC into a fight after `target`, or out of it (`director:engage_bnpc`): what clients see of it, as retail's
/// one who talks in History Repeating showed it (`EngageBattleNpc`.)
pub fn engage_npc(
    network: &mut NetworkState,
    instance: &mut Instance,
    actor_id: ObjectId,
    target: Option<ObjectId>,
) {
    let fighting = target.is_some();
    network.send_ac_in_range_instance(
        instance,
        actor_id,
        ActorControlCategory::ToggleWeapon {
            shown: fighting,
            unk_flag: 1,
            unk2: if fighting { 0 } else { 1 },
        },
    );
    if fighting {
        network.send_ac_in_range_instance(
            instance,
            actor_id,
            ActorControlCategory::SetEventState {
                state: EventState::empty(),
            },
        );
    }
    network.send_ac_in_range_instance(
        instance,
        actor_id,
        ActorControlCategory::SetBattle { battle: fighting },
    );
    aim_npc(network, instance, actor_id, target);
}

/// An NPC's target (`director:aim_bnpc`, and `engage_npc`'s last): SetTarget to everyone around, and its spawn's.
pub fn aim_npc(
    network: &mut NetworkState,
    instance: &mut Instance,
    actor_id: ObjectId,
    target: Option<ObjectId>,
) {
    let aimed = ObjectTypeId {
        object_id: target.unwrap_or_default(),
        object_type: ObjectTypeKind::None,
    };
    network.send_in_range_instance(
        actor_id,
        instance,
        FromServer::ActorControlTarget(actor_id, aimed, ActorControlCategory::SetTarget),
        DestinationNetwork::ZoneClients,
    );
    if let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor_mut(actor_id) {
        spawn.common.target_id.object_id = target.unwrap_or_default();
    }
}

/// Retail's speed byte on the ActorMove that lands a jump (Kottos', Bob's Copperbell Mines captures of 2026-10-25.)
const JUMP_MOVE_SPEED: u8 = 90;
/// CancelCast's first parameter for a cast the director called off (`retreat_bnpc`): retail's for Haukke Manor's eye,
/// its 514 cut short as it fled (Bob's Chronofoil capture 5d9c7d7f, the Duty Support run.)
const RETREAT_CANCEL: u32 = 537;
/// The line retail's director logged as a player left a duty by its exit, with the InstanceContent's ID.
const LOG_DUTY_EXIT: u32 = 1534;

/// A BNpc to bring into view (`LuaDirectorTask::AppearBattleNpc`.)
#[derive(Debug, Clone, Copy)]
pub struct PendingAppearance {
    pub at: std::time::Instant,
    pub layout_id: u32,
    pub action_timeline: u32,
    /// The actor itself, for one with no layout ID (a player's pet as it's summoned, `PET_APPEARS_AFTER`.)
    pub actor: Option<ObjectId>,
    /// Whether it fades in (Appear's first parameter): retail's Leviathan's body (The Whorleater (Hard)'s 2695)
    /// appeared at once, Appear `[0, 0]` (Bob's Chronofoil capture 1890bb0c.)
    pub fade_in: bool,
    /// Whether it's targetable as it appears (SetTargetable `[1]` with it); that body wasn't: SetTargetable `[0]`
    /// 0.04 s after its Appear, the director's.
    pub targetable: bool,
    /// For a director's: how long after its spawn reached the clients (`Instance::shown_at`) it appears, `at` being
    /// the earliest. Retail's adds appeared 0.62 to 0.95 s after their SpawnNpc (0.80 the median of sixteen) and
    /// Leviathan's tail 0.62 to 0.93 (The Whorleater (Hard), Bob's captures 1890bb0c, 2f153964, a992d4c2); Kawari's
    /// counted from the director's spawn on the half-second tick, and the spawn itself went out on the next one: its
    /// adds appeared 0.5 s after their SpawnNpc, its tail's Appear went before the SpawnNpc and was lost.
    pub after_shown: Option<std::time::Duration>,
}

/// A summoned pet comes into view like an ambusher: retail spawned it unseen (display flags 0x40028) and sent Appear
/// with this timeline and SetTargetable 0.58 to 0.98 s later (median 0.8; 338 summonings of the five pets, BNpcBases
/// 13498 to 13502, in Bob's and Connor's Chronofoil captures).
pub const PET_APPEAR_TIMELINE: u32 = 142;
pub const PET_APPEARS_AFTER: f32 = 0.8;

/// How long after its spawn retail brought an ambushing gigas into view: 0.58-0.94 s in six ambushes (Bob's Copperbell
/// Mines captures of 2026-10-25.)
pub const DEFAULT_APPEAR_DELAY: f32 = 0.75;

/// How far an attached BNpc may be from its place, and how far turned from its facing (radians), before it's moved
/// (`keep_attached`.)
const ATTACHED_SLACK: f32 = 0.1;
const ATTACHED_TURN_SLACK: f32 = 0.05;
/// The speed byte of retail's ActorMoves for the Navel's Heart of the Mountain as it went with Titan (Bob's Chronofoil
/// capture 650dbfd8.)
const ATTACHED_MOVE_SPEED: u8 = 60;

/// Puts every attached BNpc (`director:attach_bnpc`) in its place, `distance` yalms in front of the one it's attached
/// to and facing as it faces, with an ActorMove when it has moved or turned: retail moved the Navel's Heart of the
/// Mountain with Titan, 2.3 yalms before him the way he faced, as he walked and turned (Bob's Chronofoil captures
/// 650dbfd8, 0fd8bce0 and 48aaf6fe.) Either one gone or dead, it's no longer attached.
pub fn keep_attached(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance) {
    if instance.attached_npcs.is_empty() {
        return;
    }
    let attached: Vec<(ObjectId, (ObjectId, f32))> = instance
        .attached_npcs
        .iter()
        .map(|(child, to)| (*child, *to))
        .collect();
    for (child, (parent, distance)) in attached {
        let alive = |id: ObjectId| {
            instance
                .find_actor(id)
                .is_some_and(|actor| actor.get_common_spawn().health_points > 0)
        };
        if !alive(child) || !alive(parent) {
            instance.attached_npcs.remove(&child);
            continue;
        }
        let Some(parent_actor) = instance.find_actor(parent) else {
            continue;
        };
        let rotation = parent_actor.rotation();
        let parent_at = parent_actor.position();
        let spot = parent_at.0
            + glam::Vec3A::new(distance * rotation.sin(), 0.0, distance * rotation.cos());
        let Some(NetworkedActor::Npc {
            spawn,
            navmesh_path,
            navmesh_path_lerp,
            last_position,
            ..
        }) = instance.find_actor_mut(child)
        else {
            continue;
        };
        let turned = {
            let difference = (spawn.common.rotation - rotation).rem_euclid(std::f32::consts::TAU);
            difference.min(std::f32::consts::TAU - difference)
        };
        if (spawn.common.position.0 - spot).length() <= ATTACHED_SLACK
            && turned <= ATTACHED_TURN_SLACK
        {
            continue;
        }
        spawn.common.position = Position(spot);
        spawn.common.rotation = rotation;
        navmesh_path.clear();
        *navmesh_path_lerp = 0.0;
        *last_position = Some(spot);
        // The one it's attached to as well, with the same facing: retail sent Titan's ActorMove with every one of the
        // Heart's (Bob's Chronofoil captures 650dbfd8, 0fd8bce0 and 48aaf6fe). Kawari sent the Heart's alone, and when
        // Titan had turned to his target without an ActorMove the clients still saw him facing the old way, the Heart
        // in front of him on the side away from his chest (Bob's bundle 20261109-195426.)
        let mut network = network.lock();
        for (who, at, facing) in [
            (child, Position(spot), rotation),
            (parent, parent_at, rotation),
        ] {
            network.send_in_range_instance(
                who,
                instance,
                FromServer::ActorMove(
                    who,
                    at,
                    facing,
                    kawari::common::MoveAnimationType::empty(),
                    kawari::common::MoveAnimationState::None,
                    kawari::common::JumpState::NoneOrFalling,
                    Some(ATTACHED_MOVE_SPEED),
                ),
                DestinationNetwork::ZoneClients,
            );
        }
    }
}

/// The weather a battle's director forced is the zone's own again once the battle is over: retail sent the zone's
/// weather, unforced, with its 20 s fade, as To Guard a Guardian's battle and the two like it were won (with "Duty
/// Complete") and as the others were left, won or lost (0.2 s after sequence 254 in Trial by Wind's and Escape from
/// Castrum Centri's; Bob's Chronofoil captures). Kawari sends it as the battle is won or lost, which is some 4 s
/// early for those last two when won.
pub fn restore_weather(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
) {
    if !std::mem::take(&mut instance.weather_forced) {
        return;
    }
    let own = game_data
        .lock()
        .get_weather(instance.zone.id as u32)
        .map(|weather| weather as u8)
        .unwrap_or(instance.weather_id);
    instance.weather_id = own;
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::WeatherId(WeatherChange {
        weather_id: own,
        disables_override: false,
        fade_length: RESTORED_WEATHER_FADE,
        ..Default::default()
    }));
    network.lock().send_to_instance(
        ObjectId::default(),
        instance,
        FromServer::PacketSegment(ipc, ObjectId::default()),
        DestinationNetwork::ZoneClients,
    );
}

const RESTORED_WEATHER_FADE: f32 = 20.0;

/// Brings the BNpcs whose time has come into view: `Appear` and `SetTargetable` to everyone around, and INVISIBLE
/// dropped from their spawn, so whoever sees them spawn later sees them at once.
pub fn update_appearances(
    network: &mut NetworkState,
    instance: &mut Instance,
    now: std::time::Instant,
) {
    if instance.pending_appearances.is_empty() {
        return;
    }
    let shown = |pending: &PendingAppearance| -> Option<std::time::Instant> {
        let actor = match pending.actor {
            Some(actor) => actor,
            None => resolve_bnpc(instance, pending.layout_id)?,
        };
        instance.shown_at.get(&actor).copied()
    };
    let due_now: Vec<bool> = instance
        .pending_appearances
        .iter()
        .map(|pending| {
            pending.at <= now
                && pending.after_shown.is_none_or(|after| {
                    // (Not yet sent to anyone: when it is.)
                    shown(pending).is_some_and(|shown| shown + after <= now)
                })
        })
        .collect();
    let mut flags = due_now.into_iter();
    let (due, later): (Vec<PendingAppearance>, Vec<PendingAppearance>) =
        std::mem::take(&mut instance.pending_appearances)
            .into_iter()
            .partition(|_| flags.next().unwrap_or(false));
    instance.pending_appearances = later;
    for pending in due {
        let found = match pending.actor {
            Some(actor) => instance.find_actor(actor).map(|_| actor),
            // (An actor ID from `spawn_bnpc` too, since 2026-11-17: the Porta Decumana's four of one layout.)
            None => resolve_bnpc(instance, pending.layout_id),
        };
        let Some(actor_id) = found else {
            // (A pet dismissed before it came into view is simply gone.)
            if pending.actor.is_none() {
                tracing::warn!(
                    "Failed to find bnpc {} to bring into view!",
                    pending.layout_id
                );
            }
            continue;
        };
        if let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor_mut(actor_id) {
            spawn.common.display_flags.remove(DisplayFlag::INVISIBLE);
            // A pet out already had no display flags when retail spawned it for someone arriving.
            if pending.actor.is_some() {
                spawn.common.display_flags = DisplayFlag::empty();
            }
        }
        network.send_ac_in_range_instance(
            instance,
            actor_id,
            ActorControlCategory::Appear {
                fade_in: pending.fade_in,
                action_timeline: pending.action_timeline,
            },
        );
        // (One that stays untargetable, `PendingAppearance::targetable`: its director says when.)
        if pending.targetable {
            instance.untargetable_npcs.remove(&actor_id);
            network.send_ac_in_range_instance(
                instance,
                actor_id,
                ActorControlCategory::SetTargetable { targetable: true },
            );
        }
    }
}

/// One actor's numbers for a director's `onUpdate` (see `DirectorData::update`.)
#[derive(Debug, Clone)]
pub struct ActorInfo {
    pub hp: u32,
    pub max_hp: u32,
    pub position: glam::Vec3A,
    /// Which way it faces (`info[…].rotation`): a boss's cone goes where it looks as the cast begins (the Path
    /// Infernal's duty's helpers', put on its spot facing as it does.)
    pub rotation: f32,
    /// Who it's targeting: an NPC's layout ID, or the player.
    pub target_layout: Option<u32>,
    pub target_is_player: bool,
    /// Whether it's targeting anyone at all (a party NPC has no layout ID: its target shows as "party".)
    pub has_target: bool,
    /// Its actor ID, and its target's (0 for none): the Navel's Granite Gaol falls on whomever Titan's Rock Throw was
    /// aimed at, and his Weight of the Land under two of the party other than the one he fights.
    pub actor_id: u32,
    pub target_id: u32,
    /// The second on an NPC's enmity list among the living, by actor ID (0: none): Thornmarch (Hard)'s king's 29206
    /// fell on his second both times (the other tank, with 20 and 54 of the first's 100 on the EnmityList), not on
    /// the one he was hitting (Bob's Chronofoil capture a6893e03, Connor's af05916c.)
    pub second_id: u32,
    /// An NPC's BNpcBase (0 for a player and a party bot): which of retail's Duty Support members one of the party is (the Porta
    /// Decumana's event NPCs after the fight are theirs, one for each who fought it.)
    pub base_id: u32,
    /// Its class or job (`info[…].class_job`): The Whorleater (Hard)'s Waterspout came down on the party's two healers,
    /// every time (Bob's Chronofoil captures of 2026-12-09, sixteen times.)
    pub class_job: u8,
    /// Whether its cast bar is running (`info[…].casting`): Master Musosai's Beroald turns on him once his cast is over.
    pub casting: bool,
    /// Whether it can't act (`info[…].held`, `modifiers::is_incapacitated`): the Bowl of Embers (Hard)'s Ifrit, stunned for
    /// 5 s on his way to Hellfire, did all the rest of it 5.0 s late (Bob's Chronofoil capture 1fe61bf6 of 2026-12-30);
    /// `Dungeon:plays` waits as he did.
    pub held: bool,
    /// A player's job gauge by name (`info[…].gauge`, `job_gauge::GaugeField`; none for anyone else): The Crimson Duelist's
    /// lines come as the Red Mage's White and Black Mana reach a mark (Bob's Chronofoil capture 5f05f877.)
    pub gauge: Vec<(&'static str, i32)>,
}

/// A director cutscene's scene parameters after its ID, unless the script gives its own: upstream's, as retail sent
/// for Denn's arrival in Sastasha (175, then 1, 38, 1, 0). Retail sent other ones for his death (176: 1, 18, 0, 0), and
/// with these the client went on to play his arrival's dialogue again after it (Bob's bundle of 2026-10-23.)
pub const DEFAULT_CUTSCENE_PARAMS: [u32; 4] = [1, 38, 1, 0];

// TODO: Maybe collapse into DirectorData?
#[derive(Default, Debug)]
pub struct LuaDirector {
    pub data: [u8; 10],
    pub tasks: Vec<LuaDirectorTask>,
    pub bosses: HashMap<u32, DirectorBoss>,
    /// From which task on (its index) the ones queued are delayed, and by how many seconds (`director:delay`.)
    pub delays: Vec<(usize, f32)>,
}

#[cfg(test)]
mod battle_talk_source_tests {

    use super::*;

    /// A battle talk's source is "no one", which a connection turns into the player (`send_ipc_from`): retail's 89
    /// battle talks all came from the player's own actor (Bob's Chronofoil captures of 2026-11-16 and 17.)
    #[test]
    fn a_battle_talk_comes_from_the_player() {
        assert_eq!(BATTLE_TALK_SOURCE, ObjectId::default());
    }
}

/// The segment source a battle talk goes out with: none (`ObjectId::default()`'s 0xE0000000), which the connection
/// makes the player's own actor (retail's.)
const BATTLE_TALK_SOURCE: ObjectId = ObjectId(0xE000_0000);

impl UserData for LuaDirector {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut("hide_eobj", |_, this, base_id: u32| {
            this.tasks.push(LuaDirectorTask::HideEObj { base_id });
            Ok(())
        });
        methods.add_method_mut("show_eobj", |_, this, base_id: u32| {
            this.tasks.push(LuaDirectorTask::ShowEObj { base_id });
            Ok(())
        });
        methods.add_method_mut(
            "delete_eobj",
            |lua, this, (base_id, which): (u32, Value)| {
                this.tasks.push(LuaDirectorTask::DeleteEObj {
                    base_id,
                    which: WhichEObj::from_lua(lua, which),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "spawn_eobj",
            |lua,
             this,
             (base_id, position, args2, state, flags, rotation): (
                u32,
                Value,
                Option<u32>,
                Option<u8>,
                Option<u8>,
                Option<f32>,
            )| {
                let position: Option<Position> = lua.from_value(position).ok();
                this.tasks.push(LuaDirectorTask::SpawnEObj {
                    base_id,
                    position,
                    args2,
                    state,
                    flags,
                    rotation,
                });
                Ok(())
            },
        );
        methods.add_method_mut("set_data", |_, this, (index, data): (u8, u8)| {
            this.data[index as usize] = data;
            Ok(())
        });
        methods.add_method("data", |_, this, index: u8| Ok(this.data[index as usize]));
        methods.add_method_mut(
            "event_action",
            |_, this, (action_id, actor_id, target): (u32, u32, u32)| {
                this.tasks.push(LuaDirectorTask::BeginEventAction {
                    actor_id: ObjectId(actor_id),
                    target: ObjectId(target),
                    action_id,
                });
                Ok(())
            },
        );
        methods.add_method_mut("finish_gimmick", |_, this, actor_id: u32| {
            this.tasks.push(LuaDirectorTask::FinishGimmickEvent {
                actor_id: ObjectId(actor_id),
            });
            Ok(())
        });
        methods.add_method_mut("log_message", |_, this, (id, params): (u32, Vec<u32>)| {
            this.tasks.push(LuaDirectorTask::LogMessage { id, params });
            Ok(())
        });
        methods.add_method_mut(
            "spawn_bnpc",
            |_, this, (id, x, y, z, rotation): (u32, Option<f32>, Option<f32>, Option<f32>, Option<f32>)| {
                let actor_id = Instance::generate_actor_id();
                let at = match (x, y, z) {
                    (Some(x), Some(y), Some(z)) => {
                        Some((Position(glam::Vec3A::new(x, y, z)), rotation))
                    }
                    _ => None,
                };
                this.tasks
                    .push(LuaDirectorTask::SpawnBattleNpc { id, actor_id, at });
                Ok(actor_id.0)
            },
        );
        methods.add_method_mut(
            "spawn_tethered_bnpc",
            |_,
             this,
             (id, to, channeling, x, y, z, rotation): (
                u32,
                u32,
                u16,
                Option<f32>,
                Option<f32>,
                Option<f32>,
                Option<f32>,
            )| {
                let actor_id = Instance::generate_actor_id();
                let at = match (x, y, z) {
                    (Some(x), Some(y), Some(z)) => {
                        Some((Position(glam::Vec3A::new(x, y, z)), rotation))
                    }
                    _ => None,
                };
                this.tasks.push(LuaDirectorTask::SpawnTetheredBattleNpc {
                    id,
                    to,
                    channeling,
                    actor_id,
                    at,
                });
                Ok(actor_id.0)
            },
        );
        methods.add_method_mut(
            "share_health",
            |_, this, (one, other): (u32, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::ShareHealth { one, other });
                Ok(())
            },
        );
        methods.add_method_mut(
            "scale_action",
            |_, this, (action_id, factor): (u32, Option<f32>)| {
                this.tasks
                    .push(LuaDirectorTask::ScaleAction { action_id, factor });
                Ok(())
            },
        );
        methods.add_method_mut("fixate_bnpc", |_, this, (who, on): (u32, Option<u32>)| {
            this.tasks
                .push(LuaDirectorTask::FixateBattleNpc { who, on });
            Ok(())
        });
        methods.add_method_mut("stand_till_hit", |_, this, (who, seconds): (u32, f32)| {
            this.tasks
                .push(LuaDirectorTask::StandTillHit { who, seconds });
            Ok(())
        });
        methods.add_method_mut("focus_bnpc", |_, this, who: u32| {
            this.tasks.push(LuaDirectorTask::FocusBattleNpc { who });
            Ok(())
        });
        methods.add_method_mut("let_go_unseen", |_, this, who: u32| {
            this.tasks.push(LuaDirectorTask::LetGoUnseen { who });
            Ok(())
        });
        methods.add_method_mut("despawn_bnpc", |_, this, layout_id: u32| {
            this.tasks
                .push(LuaDirectorTask::DespawnBattleNpc { layout_id });
            Ok(())
        });
        methods.add_method_mut(
            "gain_effect",
            |_, this, (actor_id, id, param, duration, tick): (u32, u16, u16, f32, Option<i32>)| {
                this.tasks.push(LuaDirectorTask::GainEffect {
                    actor_id: ObjectId(actor_id),
                    id,
                    param,
                    duration,
                    tick,
                });
                Ok(())
            },
        );
        methods.add_method_mut("lose_effect", |_, this, (actor_id, id): (u32, u16)| {
            this.tasks.push(LuaDirectorTask::LoseEffect {
                actor_id: ObjectId(actor_id),
                id,
            });
            Ok(())
        });
        methods.add_method_mut(
            "spawn_bnpc_part",
            |_, this, (id, to, distance): (u32, u32, f32)| {
                let actor_id = Instance::generate_actor_id();
                this.tasks.push(LuaDirectorTask::SpawnPartBattleNpc {
                    id,
                    actor_id,
                    to,
                    distance,
                });
                Ok(actor_id.0)
            },
        );
        methods.add_method_mut(
            "attach_bnpc",
            |_, this, (who, to, distance): (u32, u32, f32)| {
                this.tasks
                    .push(LuaDirectorTask::AttachBattleNpc { who, to, distance });
                Ok(())
            },
        );
        // `director:boss_fell(n)` gives every player the EXP of the duty's `n`th boss, not its last
        // (`ZoneConnection::duty_boss_exp`; the last's comes with the clear.) `Dungeon:fell` says it.
        methods.add_method_mut("boss_fell", |_, this, index: u8| {
            this.tasks.push(LuaDirectorTask::BossFell { index });
            Ok(())
        });
        methods.add_method_mut("set_bgm", |_, this, id: u32| {
            this.tasks.push(LuaDirectorTask::SetBGM { id });
            Ok(())
        });
        methods.add_method_mut(
            "spawn_boss",
            |_,
             this,
             (bnpc_id, wall_id, line_id, place_name, arena): (
                u32,
                u32,
                u32,
                u32,
                Option<mlua::Value>,
            )| {
                let (arena, floor) = arena_of(arena)?;
                this.tasks.push(LuaDirectorTask::SpawnBoss {
                    bnpc_id,
                    wall_id,
                    line_id,
                    place_name,
                    arena,
                    floor,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "boss_room",
            |_,
             this,
             (bnpc_id, wall_id, line_id, place_name, triggers, arena): (
                u32,
                u32,
                u32,
                u32,
                Option<Vec<u32>>,
                Option<mlua::Value>,
            )| {
                let (arena, floor) = arena_of(arena)?;
                this.tasks.push(LuaDirectorTask::BossRoom {
                    bnpc_id,
                    wall_id,
                    line_id,
                    place_name,
                    triggers: triggers.unwrap_or_default(),
                    arena,
                    floor,
                });
                Ok(())
            },
        );
        // A boss that leaves its room without dying, as retail's dragon (BNpcBase 429) flew off from Brayflox's Longstop's
        // third boss room: it no longer holds the room, which opens (wall and line hidden, log 2014) if none of the
        // room's other bosses is left (Bob's Chronofoil capture 44df02fc of 2026-11-03: the room opened as it went.)
        methods.add_method_mut("leave_boss_room", |_, this, bnpc_id: u32| {
            if let Some(boss) = this.bosses.remove(&bnpc_id)
                && !this
                    .bosses
                    .values()
                    .any(|other| other.wall_id == boss.wall_id)
            {
                this.tasks.push(LuaDirectorTask::HideEObj {
                    base_id: boss.wall_id,
                });
                this.tasks.push(LuaDirectorTask::HideEObj {
                    base_id: boss.line_id,
                });
                this.tasks.push(LuaDirectorTask::LogMessage {
                    id: LogMessageType::BossRoomUnsealed as u32,
                    params: vec![boss.place_name],
                });
            }
            Ok(())
        });
        methods.add_method_mut(
            "set_invulnerable",
            |_, this, (layout_id, invulnerable): (u32, bool)| {
                this.tasks.push(LuaDirectorTask::SetInvulnerable {
                    layout_id,
                    invulnerable,
                });
                Ok(())
            },
        );
        methods.add_method_mut("spawn_treasure", |_, this, id: u32| {
            this.tasks.push(LuaDirectorTask::SpawnTreasure { id });
            Ok(())
        });
        methods.add_method_mut(
            "treasure_loot",
            |_, this, (base_id, openings): (u32, Vec<Vec<u32>>)| {
                this.tasks
                    .push(LuaDirectorTask::TreasureLoot { base_id, openings });
                Ok(())
            },
        );
        methods.add_method_mut(
            "treasure_pool",
            |_, this, (base_id, items): (u32, Vec<u32>)| {
                this.tasks
                    .push(LuaDirectorTask::TreasurePool { base_id, items });
                Ok(())
            },
        );
        methods.add_method_mut("variant_vote_route", |_, this, npc_route: u32| {
            this.tasks
                .push(LuaDirectorTask::VariantVoteRoute { npc_route });
            Ok(())
        });
        methods.add_method_mut(
            "play_cutscene",
            |_, this, (cutscene_id, params): (u32, Option<Vec<u32>>)| {
                this.tasks.push(LuaDirectorTask::PlayCutscene {
                    cutscene_id,
                    params: params.unwrap_or_else(|| DEFAULT_CUTSCENE_PARAMS.to_vec()),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "set_start",
            |_, this, (x, y, z, rotation): (f32, f32, f32, f32)| {
                this.tasks.push(LuaDirectorTask::SetStart {
                    position: Position(glam::Vec3A::new(x, y, z)),
                    rotation,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "stop_cast",
            |_, this, (npc, message): (u32, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::StopCast {
                    npc,
                    message: message.unwrap_or(crate::server::action::CAST_STOPPED),
                });
                Ok(())
            },
        );
        methods.add_method_mut("update_shortcut", |_, this, poprange_id: u32| {
            // Show the shortcut object because it's hidden by default
            this.tasks.push(LuaDirectorTask::ShowShortcuts);
            this.tasks
                .push(LuaDirectorTask::UpdateShortcut { poprange_id });
            Ok(())
        });
        // A player put on a mount by one of the duty's objects, as a quest's event does it, or taken off it (mount
        // 0): the Praetorium's armour (EObj 2012819 gave Mount 17: ActorControlSelf 928 [9], SetMode 4, the Mount
        // packet and 263 [1] as its one-second event ended; Bob's Chronofoil capture 6320ae56), and its end as
        // cutscene 392 begins (SetMode 1 and ActorControl 930.) `ZoneConnection::mount_by_event`.
        methods.add_method_mut("mount_player", |_, this, (actor_id, mount): (u32, u16)| {
            this.tasks.push(LuaDirectorTask::MountPlayer {
                actor_id: ObjectId(actor_id),
                mount,
            });
            Ok(())
        });
        // The shortcut pointed at a spot, for a duty whose pop ranges aren't known: where retail's shortcut put the
        // player (Castrum Meridianum's, outside the last room: Bob's Chronofoil capture 6320ae56.)
        methods.add_method_mut(
            "update_shortcut_spot",
            |_, this, (x, y, z, rotation): (f32, f32, f32, f32)| {
                this.tasks.push(LuaDirectorTask::ShowShortcuts);
                this.tasks.push(LuaDirectorTask::UpdateShortcutSpot {
                    position: Position(glam::Vec3A::new(x, y, z)),
                    rotation,
                });
                Ok(())
            },
        );
        // Send a player somewhere in the duty, as a shortcut does (a gimmick of the script's own.)
        methods.add_method_mut(
            "warp_to_pop_range",
            |_, this, (actor_id, pop_range_id): (u32, u32)| {
                this.tasks.push(LuaDirectorTask::UseShortcut {
                    actor_id: ObjectId(actor_id),
                    pop_range_id: Some(pop_range_id),
                });
                Ok(())
            },
        );
        methods.add_method_mut("complete_duty", |_, this, _: ()| {
            // Show the exit objects
            this.tasks.push(LuaDirectorTask::ShowExits);
            this.tasks.push(LuaDirectorTask::CompleteDuty {});
            Ok(())
        });
        methods.add_method_mut(
            "complete_quest_battle",
            |_,
             this,
             (
                sequence,
                stay,
                finish_scene,
                finish_flags,
                variables,
                fanfare,
                quest_log,
                finish_params,
            ): (
                u8,
                Option<bool>,
                Option<u16>,
                Option<u32>,
                Option<mlua::Table>,
                Option<bool>,
                Option<u32>,
                Option<Vec<u32>>,
            )| {
                // `variables` is a table of quest variable index (0-5) to value, e.g. { [1] = 0x10 }.
                let mut set = Vec::new();
                if let Some(variables) = variables {
                    for pair in variables.pairs::<u8, u8>() {
                        set.push(pair?);
                    }
                    set.sort();
                }
                this.tasks.push(LuaDirectorTask::CompleteQuestBattle {
                    sequence,
                    stay: stay.unwrap_or(false),
                    finish_scene: finish_scene.unwrap_or(QUEST_BATTLE_SCENE_FINISH),
                    finish_flags: finish_flags.unwrap_or(QUEST_BATTLE_SCENE_FINISH_FLAGS),
                    variables: set,
                    fanfare: fanfare.unwrap_or(true),
                    quest_log,
                    finish_params: finish_params.unwrap_or_default(),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "play_scene",
            |_, this, (scene, flags, params, arg): (u16, u32, Option<Vec<u32>>, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::PlayScene {
                    scene,
                    flags,
                    params: params.unwrap_or_default(),
                    arg,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "warp_players",
            |_, this, (x, y, z, rotation): (f32, f32, f32, f32)| {
                this.tasks.push(LuaDirectorTask::WarpPlayers {
                    position: Position(glam::Vec3A::new(x, y, z)),
                    rotation,
                });
                Ok(())
            },
        );
        methods.add_method_mut("hold_wipe", |_, this, held: Option<bool>| {
            this.tasks.push(LuaDirectorTask::HoldWipe {
                held: held.unwrap_or(true),
            });
            Ok(())
        });
        methods.add_method_mut("revive_players", |_, this, _: ()| {
            this.tasks.push(LuaDirectorTask::RevivePlayers);
            Ok(())
        });
        methods.add_method_mut("leave_quest_battle", |_, this, _: ()| {
            this.tasks.push(LuaDirectorTask::LeaveQuestBattle);
            Ok(())
        });
        methods.add_method_mut(
            "use_action",
            |_, this, (layout_id, action_id, target): (u32, u32, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::UseAction {
                    layout_id,
                    action_id,
                    target,
                });
                Ok(())
            },
        );
        methods.add_method_mut("end_fight", |_, this, _: ()| {
            this.tasks.push(LuaDirectorTask::EndFight);
            Ok(())
        });
        methods.add_method_mut("say", |_, this, (layout_id, key): (u32, String)| {
            this.tasks.push(LuaDirectorTask::Say { layout_id, key });
            Ok(())
        });
        methods.add_method_mut(
            "say_battle_talk",
            |_, this, (layout_id, number, name_id): (u32, usize, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::SayBattleTalk {
                    layout_id,
                    name_id,
                    number,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "battle_talk",
            |_,
             this,
             (layout_id, name_id, text_id, icon, duration_ms, kind, style): (
                u32,
                u32,
                u32,
                u32,
                Option<u32>,
                Option<u8>,
                Option<u8>,
            )| {
                this.tasks.push(LuaDirectorTask::BattleTalk {
                    layout_id,
                    name_id,
                    text_id,
                    icon,
                    // Retail shows every line for 4 seconds.
                    duration_ms: duration_ms.unwrap_or(4000),
                    // A BattleNpc unless said otherwise.
                    kind: kind.unwrap_or(BATTLE_TALK_KIND_BATTLE_NPC),
                    style: style.unwrap_or(0),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "play_action_timeline",
            |_, this, (layout_id, timeline_id): (u32, u32)| {
                this.tasks.push(LuaDirectorTask::PlayActionTimeline {
                    layout_id,
                    timeline_id,
                });
                Ok(())
            },
        );
        // `director:play_together({ { npc, timeline }, ... })`: ten of them at the most.
        methods.add_method_mut("play_together", |_, this, played: Vec<Vec<u32>>| {
            this.tasks.push(LuaDirectorTask::PlayTogether {
                played: played
                    .iter()
                    .filter(|pair| pair.len() == 2)
                    .take(10)
                    .map(|pair| (pair[0], pair[1]))
                    .collect(),
            });
            Ok(())
        });
        methods.add_method_mut(
            "party_npc_yell",
            |_,
             this,
             (role, npc_yell_id, delay, other_role, other_yell): (
                String,
                u32,
                Option<f32>,
                Option<String>,
                Option<u32>,
            )| {
                this.tasks.push(LuaDirectorTask::PartyNpcYell {
                    role,
                    npc_yell_id,
                    delay: delay.unwrap_or(0.0),
                    otherwise: other_role.zip(other_yell),
                });
                Ok(())
            },
        );
        methods.add_method_mut("yell", |_, this, (layout_id, npc_yell_id): (u32, u32)| {
            this.tasks.push(LuaDirectorTask::Yell {
                layout_id,
                npc_yell_id,
            });
            Ok(())
        });
        methods.add_method_mut("set_sequence", |_, this, sequence: u8| {
            this.tasks.push(LuaDirectorTask::SetSequence { sequence });
            Ok(())
        });
        methods.add_method_mut("fail_quest_battle", |_, this, _: ()| {
            this.tasks.push(LuaDirectorTask::FailQuestBattle);
            Ok(())
        });
        methods.add_method_mut(
            "set_hate",
            |_, this, (layout_id, target, amount): (u32, Option<u32>, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::SetHate {
                    layout_id,
                    target,
                    amount: amount.unwrap_or(1),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "set_notice",
            |_, this, (layout_id, notices): (u32, bool)| {
                this.tasks
                    .push(LuaDirectorTask::SetNotice { layout_id, notices });
                Ok(())
            },
        );
        // `director:keep_in_room({ layouts }, x, y, z, radius)`: they notice only whoever is in the circle, are pulled
        // together, and don't step out of it (`Room`.)
        methods.add_method_mut(
            "keep_in_room",
            |_, this, (layouts, x, y, z, radius): (Vec<u32>, f32, f32, f32, f32)| {
                this.tasks.push(LuaDirectorTask::KeepInRoom {
                    layouts,
                    middle: glam::Vec3A::new(x, y, z),
                    radius,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "set_attack_range",
            |_, this, (layout_id, yalms): (u32, f32)| {
                this.tasks
                    .push(LuaDirectorTask::SetAttackRange { layout_id, yalms });
                Ok(())
            },
        );
        methods.add_method_mut(
            "keep_near",
            |_, this, (layout_id, anchors, yalms): (u32, mlua::Value, Option<f32>)| {
                // One anchor (a layout ID, or nil / "player" for the player) or a list of them.
                let one = |value: &mlua::Value| match value {
                    mlua::Value::Integer(layout) => Some(Some(*layout as u32)),
                    mlua::Value::Number(layout) => Some(Some(*layout as u32)),
                    mlua::Value::Nil => Some(None),
                    mlua::Value::String(text) if text.to_str().is_ok_and(|t| t == "player") => {
                        Some(None)
                    }
                    _ => None,
                };
                let anchors = match &anchors {
                    mlua::Value::Table(list) => list
                        .sequence_values::<mlua::Value>()
                        .filter_map(|value| value.ok())
                        .filter_map(|value| one(&value))
                        .collect(),
                    value => one(value).into_iter().collect(),
                };
                this.tasks.push(LuaDirectorTask::KeepNear {
                    layout_id,
                    anchors,
                    yalms,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "stand_behind",
            |_, this, (layout_id, tank, yalms): (u32, u32, Option<f32>)| {
                this.tasks.push(LuaDirectorTask::StandBehind {
                    layout_id,
                    tank,
                    yalms,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "map_effect",
            |_, this, (index, timeline_id, state): (u32, u32, Option<u16>)| {
                this.tasks.push(LuaDirectorTask::MapEffect {
                    index,
                    timeline_id,
                    state: state.unwrap_or(1),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "map_effect_at",
            |_, this, (layout_id, timeline_id, state, otherwise): (u32, u32, Option<u16>, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::MapEffectAt {
                    layout_id,
                    timeline_id,
                    state: state.unwrap_or(1),
                    otherwise,
                });
                Ok(())
            },
        );
        // Seconds on the clock `onTimer` is called with (`director_clock`.)
        methods.add_method("now", |_, _, _: ()| Ok(director_clock()));
        methods.add_method_mut("delay", |_, this, seconds: f32| {
            this.delays.push((this.tasks.len(), seconds.max(0.0)));
            Ok(())
        });
        methods.add_method_mut(
            "warp_bnpc",
            |_,
             this,
             (who, x, y, z, rotation, keep_facing): (
                u32,
                f32,
                f32,
                f32,
                Option<f32>,
                Option<bool>,
            )| {
                this.tasks.push(LuaDirectorTask::WarpBattleNpc {
                    who,
                    position: Position(glam::Vec3A::new(x, y, z)),
                    rotation: if keep_facing.unwrap_or(false) {
                        None
                    } else {
                        Some(rotation.unwrap_or(0.0))
                    },
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "jump_bnpc",
            |_,
             this,
             (who, x, y, z, rotation, speed, keep_facing): (
                u32,
                f32,
                f32,
                f32,
                Option<f32>,
                Option<u8>,
                Option<bool>,
            )| {
                this.tasks.push(LuaDirectorTask::JumpBattleNpc {
                    who,
                    position: Position(glam::Vec3A::new(x, y, z)),
                    rotation,
                    speed,
                    keep_facing: keep_facing.unwrap_or(false),
                });
                Ok(())
            },
        );
        methods.add_method_mut("root_bnpc", |_, this, (who, seconds): (u32, f32)| {
            this.tasks
                .push(LuaDirectorTask::RootBattleNpc { who, seconds });
            Ok(())
        });
        methods.add_method_mut(
            "guard_front",
            |_, this, (who, degrees): (u32, Option<f32>)| {
                this.tasks
                    .push(LuaDirectorTask::GuardFront { who, degrees });
                Ok(())
            },
        );
        methods.add_method_mut(
            "aim_action",
            |_, this, (who, action, x, y, z): (u32, u32, f32, f32, f32)| {
                this.tasks.push(LuaDirectorTask::AimAction {
                    who,
                    action,
                    position: Position(glam::Vec3A::new(x, y, z)),
                });
                Ok(())
            },
        );
        methods.add_method_mut("busy_bnpc", |_, this, (who, seconds): (u32, f32)| {
            this.tasks
                .push(LuaDirectorTask::BusyBattleNpc { who, seconds });
            Ok(())
        });
        methods.add_method_mut("join_fight", |_, this, (who, with): (u32, u32)| {
            this.tasks.push(LuaDirectorTask::JoinFight { who, with });
            Ok(())
        });
        methods.add_method_mut("launcher", |_, this, (layout, on): (u32, bool)| {
            this.tasks.push(LuaDirectorTask::Launcher { layout, on });
            Ok(())
        });
        methods.add_method_mut(
            "actor_control",
            |_, this, (who, category, params): (u32, u32, Option<Vec<u32>>)| {
                let mut four = [0; 4];
                for (slot, value) in four.iter_mut().zip(params.unwrap_or_default()) {
                    *slot = value;
                }
                this.tasks.push(LuaDirectorTask::ActorControlFrom {
                    who,
                    category,
                    params: four,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "toss_player",
            |_, this, (who, x, y, z, gimmick_jump): (u32, f32, f32, f32, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::TossPlayer {
                    who,
                    to: Position(glam::Vec3A::new(x, y, z)),
                    gimmick_jump: gimmick_jump.unwrap_or(10),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "show_attacks",
            |_, this, (who, on, shown): (u32, u32, Option<bool>)| {
                this.tasks.push(LuaDirectorTask::ShowAttacks {
                    who,
                    on,
                    shown: shown.unwrap_or(true),
                });
                Ok(())
            },
        );
        methods.add_method_mut("hold_timeline", |_, this, (who, seconds): (u32, f32)| {
            this.tasks
                .push(LuaDirectorTask::HoldTimeline { who, seconds });
            Ok(())
        });
        methods.add_method_mut("delay_timeline", |_, this, (who, seconds): (u32, f32)| {
            this.tasks
                .push(LuaDirectorTask::DelayTimeline { who, seconds });
            Ok(())
        });
        // (`at`: seconds into the anchor's points to begin from, for a fight that goes round again: The Ultimate
        // Weapon's last battle's second part.)
        methods.add_method_mut(
            "restart_timeline",
            |_, this, (who, anchor, at): (u32, u32, Option<f32>)| {
                this.tasks.push(LuaDirectorTask::RestartTimeline {
                    who,
                    anchor,
                    at: at.unwrap_or(0.0),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "set_model_scale",
            |_, this, (who, model_scale_id): (u32, u32)| {
                this.tasks.push(LuaDirectorTask::SetModelScale {
                    who,
                    model_scale_id,
                });
                Ok(())
            },
        );
        methods.add_method_mut("fade_out_bnpc", |_, this, who: u32| {
            this.tasks.push(LuaDirectorTask::FadeOutBattleNpc { who });
            Ok(())
        });
        methods.add_method_mut(
            "retreat_bnpc",
            |_, this, (who, x, y, z): (u32, Option<f32>, Option<f32>, Option<f32>)| {
                let to = match (x, y, z) {
                    (Some(x), Some(y), Some(z)) => Some(glam::Vec3A::new(x, y, z)),
                    _ => None,
                };
                this.tasks
                    .push(LuaDirectorTask::RetreatBattleNpc { who, to });
                Ok(())
            },
        );
        methods.add_method_mut(
            "set_targetable",
            |_, this, (who, targetable, quiet): (u32, bool, Option<bool>)| {
                this.tasks.push(LuaDirectorTask::SetTargetable {
                    who,
                    targetable,
                    quiet: quiet.unwrap_or(false),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "bnpc_control",
            |_, this, (who, category, params): (u32, u32, Option<Vec<u32>>)| {
                let mut four = [0; 4];
                for (slot, value) in four.iter_mut().zip(params.unwrap_or_default()) {
                    *slot = value;
                }
                this.tasks.push(LuaDirectorTask::BattleNpcControl {
                    who,
                    category,
                    params: four,
                });
                Ok(())
            },
        );
        methods.add_method_mut("dismount_bnpc", |_, this, who: u32| {
            this.tasks.push(LuaDirectorTask::DismountBattleNpc { who });
            Ok(())
        });
        methods.add_method_mut("kill_bnpc", |_, this, who: u32| {
            this.tasks.push(LuaDirectorTask::KillBattleNpc { who });
            Ok(())
        });
        // `director:walk_in_event(actor_id, path, { x, y, z }, rotation, speed, arg, kind)`: a WalkInEvent to that
        // player: the client walks them along the zone's ClientPath `path` to the spot (`speed` in tenths of a yalm
        // a second, 150 unless given; `kind` the byte after the event type, 0 unless given) and answers with
        // ClientTrigger 606 `[arg]` (`onWalkInFinished`.) The Path Infernal's duty's first quick time event: path
        // 10154315 to (-4, 0, 0), speed 150, `arg` 1, `kind` 6.
        methods.add_method_mut(
            "walk_in_event",
            |lua,
             this,
             (actor_id, path_id, position, rotation, speed, arg, kind): (
                u32,
                u32,
                Value,
                f32,
                Option<u16>,
                Option<u8>,
                Option<u8>,
            )| {
                let position: Position = lua.from_value(position)?;
                this.tasks.push(LuaDirectorTask::WalkIn {
                    actor_id: ObjectId(actor_id),
                    event: WalkInEvent {
                        path_id,
                        unk1: arg.unwrap_or(0),
                        rotation,
                        speed: speed.unwrap_or(150),
                        unk6: kind.unwrap_or(0),
                        position,
                        ..Default::default()
                    },
                });
                Ok(())
            },
        );
        // `director:control_self(category, { params })`: an ActorControlSelf of any category, with up to five
        // parameters, to every player in the instance: the ones Kawari has no name for. The Path Infernal's duty's
        // duty actions (1512 [23], 1513 [33997, 0, 34790, 0], 1515 [1], 1516 [1, 1]) and its QTEs' (263, 253, 260.)
        methods.add_method_mut(
            "control_self",
            |_, this, (category, list): (u32, Option<Vec<u32>>)| {
                let mut params = [0u32; 5];
                for (slot, value) in params.iter_mut().zip(list.unwrap_or_default()) {
                    *slot = value;
                }
                this.tasks
                    .push(LuaDirectorTask::ControlSelf { category, params });
                Ok(())
            },
        );
        methods.add_method_mut("command", |_, this, (id, list): (u32, Option<Vec<u32>>)| {
            let mut args = [0u32; 7];
            for (slot, value) in args.iter_mut().zip(list.unwrap_or_default()) {
                *slot = value;
            }
            this.tasks.push(LuaDirectorTask::Command { id, args });
            Ok(())
        });
        methods.add_method_mut(
            "action_toll",
            |_, this, (who, status, amount): (u32, u16, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::ActionToll {
                    who,
                    status,
                    amount: amount.unwrap_or(0),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "hit_ends",
            |_, this, (status, actions): (u16, Option<Vec<u32>>)| {
                this.tasks.push(LuaDirectorTask::HitEnds {
                    status,
                    actions: actions.unwrap_or_default(),
                });
                Ok(())
            },
        );
        methods.add_method_mut("set_health_floor", |_, this, (who, health): (u32, u32)| {
            this.tasks
                .push(LuaDirectorTask::SetHealthFloor { who, health });
            Ok(())
        });
        methods.add_method_mut(
            "set_health",
            |_, this, (who, health): (u32, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::SetHealth { who, health });
                Ok(())
            },
        );
        methods.add_method_mut("objective", |_, this, (done, next): (u32, Option<u32>)| {
            this.tasks.push(LuaDirectorTask::Objective { done, next });
            Ok(())
        });
        methods.add_method_mut(
            "set_weather",
            |_, this, (id, fade, forced): (u8, Option<f32>, Option<bool>)| {
                this.tasks.push(LuaDirectorTask::SetWeather {
                    id,
                    fade: fade.unwrap_or(0.0),
                    forced: forced.unwrap_or(false),
                });
                Ok(())
            },
        );
        methods.add_method_mut("release_bnpc", |_, this, who: u32| {
            this.tasks.push(LuaDirectorTask::ReleaseBattleNpc { who });
            Ok(())
        });
        // An NPC the director holds into a fight as retail's are, without its own AI: its weapon drawn, its nameplate
        // red and `target` targeted; with no target, out of it again (weapon away, nameplate as before, no target.)
        // Retail's History Repeating (quest battle 86): its one who talks, held all through, did this as the lead-in
        // began, after the director's helper, and undid it as it stopped healing its side (Bob's Chronofoil capture
        // d7993cf0: ToggleWeapon, SetEventState 0, SetBattle and SetTarget; then ToggleWeapon off, SetBattle off and
        // the target cleared.)
        methods.add_method_mut(
            "engage_bnpc",
            |_, this, (who, target): (u32, Option<u32>)| {
                this.tasks
                    .push(LuaDirectorTask::EngageBattleNpc { who, target });
                Ok(())
            },
        );
        methods.add_method_mut("aim_bnpc", |_, this, (who, target): (u32, Option<u32>)| {
            this.tasks
                .push(LuaDirectorTask::AimBattleNpc { who, target });
            Ok(())
        });
        methods.add_method_mut(
            "hold_attacks",
            |_, this, (who, held): (u32, Option<bool>)| {
                this.tasks.push(LuaDirectorTask::HoldAttacks {
                    who,
                    held: held.unwrap_or(true),
                });
                Ok(())
            },
        );
        methods.add_method_mut("lie_fallen", |_, this, (who, lies): (u32, Option<bool>)| {
            this.tasks.push(LuaDirectorTask::LieFallen {
                who,
                lies: lies.unwrap_or(true),
            });
            Ok(())
        });
        methods.add_method_mut("raise_bnpc", |_, this, who: u32| {
            this.tasks.push(LuaDirectorTask::RaiseBattleNpc { who });
            Ok(())
        });
        methods.add_method_mut("auto_attack_in", |_, this, (who, seconds): (u32, f32)| {
            this.tasks
                .push(LuaDirectorTask::AutoAttackIn { who, seconds });
            Ok(())
        });
        methods.add_method_mut("hold_bnpc", |_, this, (who, held): (u32, Option<bool>)| {
            this.tasks.push(LuaDirectorTask::HoldBattleNpc {
                who,
                held: held.unwrap_or(true),
            });
            Ok(())
        });
        methods.add_method_mut(
            "move_bnpc",
            |_,
             this,
             (who, x, y, z, rotation, speed): (
                u32,
                f32,
                f32,
                f32,
                Option<f32>,
                Option<u8>,
            )| {
                this.tasks.push(LuaDirectorTask::MoveBattleNpc {
                    who,
                    position: Position(glam::Vec3A::new(x, y, z)),
                    rotation: rotation.unwrap_or(0.0),
                    speed,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "party_spots",
            |_,
             this,
             (action, caster_x, caster_z, spots, react_low, react_high, inside): (
                u32,
                Option<f32>,
                Option<f32>,
                mlua::Table,
                Option<f32>,
                Option<f32>,
                Option<bool>,
            )| {
                let (low, high) = crate::server::dodge::AUTHORED_REACTION_SECONDS;
                let low = react_low.unwrap_or(low);
                this.tasks.push(LuaDirectorTask::PartySpots {
                    action,
                    caster: caster_x.zip(caster_z),
                    spots: role_spots(spots)?,
                    react: (low, react_high.unwrap_or(high).max(low)),
                    inside: inside.unwrap_or(false),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "party_positions",
            |_, this, (spots, seconds, everyone): (Option<mlua::Table>, Option<f32>, Option<bool>)| {
                this.tasks.push(LuaDirectorTask::PartyPositions {
                    spots: spots.map(role_spots).transpose()?,
                    seconds: seconds.unwrap_or(0.0),
                    everyone: everyone.unwrap_or(false),
                });
                Ok(())
            },
        );
        // `director:member_position(actor_id, x, z, seconds)` sends one of the party's members (a bot: a player goes
        // where they like) to a spot for that long, before its role's spot; without a spot, calls it off.
        methods.add_method_mut(
            "member_position",
            |_, this, (member, x, z, seconds): (u32, Option<f32>, Option<f32>, Option<f32>)| {
                this.tasks.push(LuaDirectorTask::MemberPosition {
                    member: ObjectId(member),
                    at: x.zip(z),
                    seconds: seconds.unwrap_or(0.0),
                });
                Ok(())
            },
        );
        // `director:hazard(key, x, y, z, radius, seconds)` names something on the ground that hurts whoever stands
        // in it, there for `seconds`: the party's members leave it, keep out of it and walk round it
        // (`dodge::Hazard`). `director:clear_hazard(key)` takes it away sooner.
        methods.add_method_mut(
            "hazard",
            |_, this, (key, x, y, z, radius, seconds): (u32, f32, f32, f32, f32, Option<f32>)| {
                this.tasks.push(LuaDirectorTask::Hazard {
                    key,
                    circle: Some((glam::Vec3A::new(x, y, z), radius)),
                    // (Without a time: until it's cleared. A day.)
                    seconds: seconds.unwrap_or(86400.0),
                });
                Ok(())
            },
        );
        // `director:floor(x, z, radius, lost_below, { x, y, z })`: the arena's a round floor over nothing (`brink.rs`): the
        // party's bots keep on it, whoever falls below `lost_below` dies, and lies at the spot given. Again with another
        // radius as its rings go (Titan's Geocrushes.) `director:floor()` for none.
        methods.add_method_mut(
            "floor",
            |_,
             this,
             (x, z, radius, lost_below, back): (
                Option<f32>,
                Option<f32>,
                Option<f32>,
                Option<f32>,
                Option<Vec<f32>>,
            )| {
                let brink = match (x, z, radius) {
                    (Some(x), Some(z), Some(radius)) => {
                        let back = back.unwrap_or_default();
                        let at = |i: usize| back.get(i).copied();
                        Some(crate::server::brink::Brink {
                            x,
                            z,
                            radius,
                            lost_below: lost_below.unwrap_or(-30.0),
                            back: Position(glam::Vec3A::new(
                                at(0).unwrap_or(x),
                                at(1).unwrap_or(0.0),
                                at(2).unwrap_or(z),
                            )),
                        })
                    }
                    _ => None,
                };
                this.tasks.push(LuaDirectorTask::Floor { brink });
                Ok(())
            },
        );
        // `director:stops_sheltering(npc)`: that NPC (an actor ID) shelters no one any more from what its kind does
        // (`action_areas.json`'s `sheltered_by`), though it still stands: a glowing shard of Snowcloak's last boss,
        // burst before the attack one hides from.
        methods.add_method_mut("stops_sheltering", |_, this, npc: u32| {
            this.tasks
                .push(LuaDirectorTask::StopsSheltering { npc: ObjectId(npc) });
            Ok(())
        });
        // `director:eobj_timeline(eobj, { state, animation }, gone)`: an event object (EObj or layout ID) plays its
        // shared group's timeline and stays so: ActorControl 413 from it, and the state for whoever it's spawned for
        // later (SpawnObject's `args1`, as retail's: Snowcloak's walls of snow and winds, spawned with 4 or 1 once
        // they'd been `{ 4, 8 }` or `{ 1, 2 }`.) `gone` true or false takes what it blocks out of the instance's
        // collision or puts it back; nil leaves it.
        methods.add_method_mut(
            "eobj_timeline",
            |_, this, (id, states, gone): (u32, Vec<u32>, Option<bool>)| {
                this.tasks.push(LuaDirectorTask::EObjTimeline {
                    id,
                    states: [
                        states.first().copied().unwrap_or_default(),
                        states.get(1).copied().unwrap_or_default(),
                    ],
                    gone,
                });
                Ok(())
            },
        );
        methods.add_method_mut("clear_hazard", |_, this, key: u32| {
            this.tasks.push(LuaDirectorTask::Hazard {
                key,
                circle: None,
                seconds: 0.0,
            });
            Ok(())
        });
        methods.add_method_mut(
            "sweep_bnpc",
            |_,
             this,
             (who, x, y, z, speed, delay, helper, action, every, cast_after, walking): (
                u32,
                f32,
                f32,
                f32,
                f32,
                Option<f32>,
                Option<u32>,
                Option<u32>,
                Option<f32>,
                Option<f32>,
                Option<bool>,
            )| {
                this.tasks.push(LuaDirectorTask::SweepBattleNpc {
                    who,
                    to: Position(glam::Vec3A::new(x, y, z)),
                    speed,
                    delay: delay.unwrap_or(0.0),
                    helper,
                    action: action.unwrap_or(0),
                    every: every.unwrap_or(1.0),
                    cast_after,
                    walking: walking.unwrap_or(false),
                    via: Vec::new(),
                    falls: Vec::new(),
                });
                Ok(())
            },
        );
        // A BNpc run by several points in one go, at `speed` (`{ { x, y, z }, ... }`, the last its end): no stop at
        // any (the Praetorium's Cid, five retail runs.) A point with a fourth, true, it jumps down to from the one
        // before (Snowcloak's cave.)
        methods.add_method_mut(
            "sweep_bnpc_path",
            |_, this, (who, points, speed, delay): (u32, Vec<mlua::Table>, f32, Option<f32>)| {
                let mut path = Vec::new();
                let mut falls = Vec::new();
                for point in points {
                    if point.get::<Option<bool>>(4)?.unwrap_or(false) {
                        falls.push(path.len());
                    }
                    let x: f32 = point.get(1)?;
                    let y: f32 = point.get(2)?;
                    let z: f32 = point.get(3)?;
                    path.push(Position(glam::Vec3A::new(x, y, z)));
                }
                let Some(to) = path.pop() else {
                    return Ok(());
                };
                this.tasks.push(LuaDirectorTask::SweepBattleNpc {
                    who,
                    to,
                    speed,
                    delay: delay.unwrap_or(0.0),
                    helper: None,
                    action: 0,
                    every: 1.0,
                    cast_after: None,
                    walking: false,
                    via: path,
                    falls,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "actor_use_action",
            |_, this, (actor_id, action_id, target): (u32, u32, Option<u32>)| {
                this.tasks.push(LuaDirectorTask::ActorUseAction {
                    actor_id,
                    action_id,
                    target,
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "appear_bnpc",
            |_,
             this,
             (layout_id, action_timeline, delay, fade_in, targetable): (
                u32,
                Option<u32>,
                Option<f32>,
                Option<bool>,
                Option<bool>,
            )| {
                this.tasks.push(LuaDirectorTask::AppearBattleNpc {
                    layout_id,
                    action_timeline: action_timeline.unwrap_or(0),
                    delay: delay.unwrap_or(DEFAULT_APPEAR_DELAY),
                    fade_in: fade_in.unwrap_or(true),
                    targetable: targetable.unwrap_or(true),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "eobj_control",
            |lua, this, (id, category, params, which): (u32, u32, Option<Vec<u32>>, Value)| {
                let mut four = [0; 4];
                for (slot, value) in four.iter_mut().zip(params.unwrap_or_default()) {
                    *slot = value;
                }
                this.tasks.push(LuaDirectorTask::EObjControl {
                    id,
                    category,
                    params: four,
                    which: WhichEObj::from_lua(lua, which),
                });
                Ok(())
            },
        );
    }
}

/// `ActorControlCategory::SetSharedGroupTimelineState`'s category, for `director:eobj_control`.
const EOBJ_SHARED_GROUP_STATE: u32 = 409;

/// A director's spots by role from Lua: `{ tank = { x, z }, healer = { x, z }, dps = { x, z }, ... }`.
fn role_spots(table: mlua::Table) -> mlua::Result<crate::server::dodge::RoleSpots> {
    let mut spots = Vec::new();
    for pair in table.pairs::<String, mlua::Table>() {
        let (role, at) = pair?;
        let x: f32 = at.get(1)?;
        let z: f32 = at.get(2)?;
        spots.push((role.to_lowercase(), glam::Vec2::new(x, z)));
    }
    spots.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(crate::server::dodge::RoleSpots(spots))
}

/// A map effect that takes down one of the duty's barriers (`map_effect_barriers`): its SharedGroup, at that index of
/// the duty's ContentDirectorManagedSG, goes from this instance's collision, as the client takes it away for players.
fn take_down_barrier(
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    index: u32,
    timeline: u32,
    state: u32,
) {
    if !crate::map_effect_barriers::takes_down(instance.zone.id, index, timeline, state) {
        return;
    }
    let layout_id = game_data
        .lock()
        .get_map_effects(instance.content_id as u32)
        .and_then(|ids| ids.get(index as usize).copied())
        .filter(|layout_id| *layout_id > 0);
    match layout_id {
        Some(layout_id) => {
            tracing::info!("Map effect {index} takes down its barrier (SharedGroup {layout_id})");
            instance.set_gimmick_gone(layout_id as u32, true);
        }
        None => tracing::warn!("Map effect {index}'s barrier has no SharedGroup in this duty"),
    }
}

/// A boss room's arena (`DirectorBoss::arena`) the zone has no range for keeps nobody in: said once, as it's set.
fn warn_if_no_arena(instance: &Instance, arena: u32) {
    if arena != 0
        && !instance
            .zone
            .map_ranges
            .iter()
            .any(|range| range.instance_id == arena)
    {
        tracing::warn!(
            "Boss room arena {arena} isn't one of the zone's ranges: the party isn't kept in it"
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DirectorBossState {
    /// The boss arena is open and nothing has happened yet.
    Open,
    /// The boss arena is closing soon, because the boss was aggravated.
    Aggro,
    /// The boss arena is closed.
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectorBoss {
    state: DirectorBossState,
    actor_id: ObjectId,
    wall_id: u32,
    line_id: u32,
    place_name: u32,
    /// Other BNpcs (layout IDs, 0 for none) whose pull seals the arena too.
    triggers: [u32; 8],
    /// The layout's range that is the room's floor (an EventRange's or MapRange's layout ID, 0 for none): from the
    /// pull until the boss is gone, party bots and party NPCs keep inside it (`dodge::arena`). Brayflox's Longstop's
    /// last boss's terrace is the cylinder 9059667 (20 yalms) in its gimmick layer; retail's party never went more
    /// than 19.4 yalms from its middle, Kawari's ran 27 out to get away from its puddles (Bob's bundle 20261104-204423.)
    arena: u32,
    /// The room's floor as a shape, for a duty whose ranges aren't known (`ArenaFloor`): kept to as `arena` is.
    floor: Option<ArenaFloor>,
}

/// A boss room's floor as a shape (`director:boss_room`'s arena as { x, z, half_x, half_z, round }), for a duty whose
/// layout ranges aren't known: its middle across the ground, its half-sizes (a circle's radius in both), and whether
/// it's round. Castrum Meridianum's, from Boss Mod's arenas (github.com/awgil/ffxiv_bossmod, BSD-3-Clause): Kawari's
/// bots dodged out past the Magitek Vanguard F-1's ring and through its arena's side (Bob's marks of 2026-11-22.)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArenaFloor {
    pub x: f32,
    pub z: f32,
    pub half_x: f32,
    pub half_z: f32,
    pub round: bool,
}

/// How much enmity an NPC joining a fight (`director:join_fight`) has for the player when the one whose fight it joins
/// is fighting no one: as much as the scripts' own waves were set on the player with (`set_hate(…, nil, 300)`.)
const JOIN_FIGHT_ENMITY: u32 = 300;
/// An event object's shared group plays a timeline (`director:eobj_timeline`): `[state, animation]`.
const SHARED_GROUP_TIMELINE: u32 = 413;

/// The enmity an NPC joining the fight of the BNpc `with` (actor ID or layout ID) takes on (`director:join_fight`): the
/// party's on `with`, each as much as they hold there (those still there), so the one holding the most is whom it goes
/// for; or the first player's in (`JOIN_FIGHT_ENMITY`) if `with` holds none, or isn't there.
pub fn fight_enmity_of(instance: &Instance, with: u32) -> Vec<(ObjectId, u32)> {
    let held: Vec<(ObjectId, u32)> = resolve_bnpc(instance, with)
        .and_then(|id| instance.find_actor(id))
        .map(|actor| match actor {
            NetworkedActor::Npc { enmity, .. } => enmity
                .iter()
                .filter(|(id, amount)| **amount > 0 && instance.find_actor(**id).is_some())
                .map(|(id, amount)| (*id, *amount))
                .collect(),
            _ => Vec::new(),
        })
        .unwrap_or_default();
    if !held.is_empty() {
        return held;
    }
    // The first player in (the lowest ID): the actors are a map, so "any" would differ run to run.
    instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, _)| *id)
        .min_by_key(|id| id.0)
        .map(|id| vec![(id, JOIN_FIGHT_ENMITY)])
        .unwrap_or_default()
}

/// An NPC's timeline held until `until` (`director:hold_timeline`), or longer if a longer hold is already on: a boss's
/// attack whose helpers land later than another's keeps its own (the Magitek Vanguard F-1's.)
pub fn hold_timeline_until(
    held: &mut std::collections::HashMap<ObjectId, Instant>,
    actor_id: ObjectId,
    until: Instant,
) {
    let entry = held.entry(actor_id).or_insert(until);
    *entry = (*entry).max(until);
}

/// A boss room's arena as a script gives it: a layout's range by its ID, or (a duty whose ranges aren't known) its
/// floor as a shape, { x, z, half_x, half_z, round } (`ArenaFloor`.)
fn arena_of(arena: Option<mlua::Value>) -> mlua::Result<(u32, Option<ArenaFloor>)> {
    Ok(match arena {
        Some(mlua::Value::Integer(id)) => (id as u32, None),
        Some(mlua::Value::Number(id)) => (id as u32, None),
        Some(mlua::Value::Table(shape)) => (0, Some(ArenaFloor::from_lua(&shape)?)),
        _ => (0, None),
    })
}

impl ArenaFloor {
    fn from_lua(shape: &mlua::Table) -> mlua::Result<Self> {
        let half_x: f32 = shape.get("half_x")?;
        Ok(Self {
            x: shape.get("x")?,
            z: shape.get("z")?,
            half_x,
            half_z: shape.get::<Option<f32>>("half_z")?.unwrap_or(half_x),
            round: shape.get::<Option<bool>>("round")?.unwrap_or(false),
        })
    }
}

#[derive(Debug, Default)]
pub struct DirectorData {
    pub id: HandlerId,
    /// The director's sequence (DirectorVars' first byte.)
    pub flag: u8,
    pub data: [u8; 10],
    /// Lua state for this director.
    pub lua: KawariLua,
    pub tasks: Vec<LuaDirectorTask>,
    /// List of alive bosses and their data.
    pub bosses: HashMap<u32, DirectorBoss>,
    /// What the shortcut is currently pointing to.
    pub shortcut_poprange_id: Option<u32>,
    /// Where the shortcut points when it's a spot and not a pop range (`update_shortcut_spot`): the last set of the
    /// two is the one used.
    pub shortcut_spot: Option<(Position, f32)>,
    /// For quest battles, the quest it belongs to.
    pub quest_battle_quest_id: u32,
}

/// A player put somewhere else in the same territory as retail sent it: a normal warp, the character hidden, the
/// usual fade (the director's `warp_players`, and its shortcut when it points at a spot.)
/// How long after its PrepareZoning retail's move within a duty puts the player there (1.5 s in all 30 of Bob's
/// captures, `warp_player_within`.)
pub(crate) const IN_DUTY_WARP_DELAY: Duration = Duration::from_millis(1500);

/// ActorSetPos' `arg` for a player put somewhere: 0 when they're riding (on their own mount or someone's), else 2.
/// Retail's, in the ActorSetPos to the player with a warp type in Bob's 110 Chronofoil captures: 2 for 399 of the 400
/// on foot or dead, 0 for all 8 mounted (the Praetorium's ride taken below, type 25, in 4 runs; 4 in the field), 0
/// and 1 for the two riding pillion. With 2 the client got off the mount: Bob was put below on the Praetorium's armour
/// and landed on foot, the server still having him on it (his mark of 2026-11-25.)
pub(crate) fn set_pos_arg(mode: kawari::common::CharacterMode, mount: u16) -> u8 {
    use kawari::common::CharacterMode;
    if mount != 0 || matches!(mode, CharacterMode::Mounted | CharacterMode::RidingPillion) {
        0
    } else {
        2
    }
}

/// How long everyone waits at most for a player a director moved to be in (their ZoneIn): Bob's came 5.1 s after the
/// Praetorium's warp after cutscene 118 (2026-11-26).
pub(crate) const ARRIVAL_PATIENCE: Duration = Duration::from_secs(20);

pub(crate) fn warp_player_within(
    instance: &mut Instance,
    network: &mut NetworkState,
    actor_id: ObjectId,
    position: Position,
    rotation: f32,
) {
    // Retail's moves within a duty (the Praetorium's lifts and hangar, Castrum Meridianum's, the Porta Decumana's: 30
    // in Bob's captures 9ba7d981, 6320ae56 and 84700114): PrepareZoning with warp type 25 (Event), hide_character 0,
    // fade 1, and the ActorSetPos the same warp type 1.5 s later (`IN_DUTY_WARP_DELAY`). Kawari's were Normal, hidden,
    // 2 s.
    instance
        .arriving
        .insert(actor_id, std::time::Instant::now() + ARRIVAL_PATIENCE);
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::PrepareZoning(PrepareZoning {
        territory_type_id: instance.zone.id,
        warp_type: WarpType::Event,
        player_visibility: PlayerVisibility::Keep,
        fade_out_length: 1,
        ..Default::default()
    }));
    network.send_to_by_actor_id(
        actor_id,
        FromServer::PacketSegment(ipc, actor_id),
        DestinationNetwork::ZoneClients,
    );
    let Some(client_id) = network
        .clients
        .iter()
        .find(|(_, (handle, _))| handle.actor_id == actor_id)
        .map(|(id, _)| *id)
    else {
        return;
    };
    let arg = match instance.find_actor(actor_id) {
        Some(NetworkedActor::Player { spawn, .. }) => {
            set_pos_arg(spawn.common.mode, spawn.common.current_mount)
        }
        _ => 2,
    };
    let segment = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorSetPos(ActorSetPos {
        position,
        rotation,
        warp_type: WarpType::Event,
        arg,
        ..Default::default()
    }));
    instance.insert_task(
        client_id,
        actor_id,
        IN_DUTY_WARP_DELAY,
        QueuedTaskData::PacketSegment { segment },
    );
    // Where the server has them from now on: the client sends no position until they move, so a player who stood
    // still after the Praetorium's hangar object took them up stayed on the first boss's floor for the server (Bob's
    // marks of 2026-11-25): their bots were put back there beside them, and the armour refused them, its floor not
    // theirs.
    if let Some(NetworkedActor::Player { spawn, .. }) = instance.find_actor_mut(actor_id) {
        spawn.common.position = position;
        spawn.common.rotation = rotation;
    }
}

/// Where a shortcut takes whoever uses it.
#[derive(Debug, PartialEq)]
pub enum ShortcutTo {
    PopRange(u32),
    Spot(Position, f32),
}

impl DirectorData {
    /// Where a shortcut goes: to its own pop range if it has one (a gimmick that isn't the duty's shortcut), else
    /// where the director last pointed the duty's (a pop range, `update_shortcut`, or a spot,
    /// `update_shortcut_spot`); nowhere before it was pointed.
    pub fn shortcut_goes(&self, own_pop_range: Option<u32>) -> Option<ShortcutTo> {
        own_pop_range
            .or(self.shortcut_poprange_id)
            .map(ShortcutTo::PopRange)
            .or(self
                .shortcut_spot
                .map(|(position, rotation)| ShortcutTo::Spot(position, rotation)))
    }

    pub fn setup(&mut self) {
        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;

                let func: Function = self.lua.0.globals().get("onSetup")?;

                func.call::<()>(data)?;

                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onSetup: {err:?}");
        }
    }

    /// Called every server tick for scripts that define `onUpdate`, with the health (in percent) of every living NPC
    /// by its layout ID, the player's, and (fourth) everyone's details: `info[layout] = { hp, max_hp, x, y, z, rotation, target, id,
    /// target_id, second_id }` (`target`: the layout ID it's after, or "player"; `id` and `target_id` the actor IDs,
    /// `second_id` the second on an NPC's enmity list, if there is one),
    /// `info["actor" .. id]` the same for every living NPC by its actor ID, and `info.player` the same for the player, for scripts that need real numbers or distances (content/lib/Battle.lua.)
    pub fn update(
        &mut self,
        npc_health: &HashMap<u32, u32>,
        player_health: Option<u32>,
        info: &HashMap<String, ActorInfo>,
    ) {
        let Ok(func) = self.lua.0.globals().get::<Function>("onUpdate") else {
            return;
        };

        let mut lua_director = self.create_lua_director();
        let err = self.lua.0.scope(|scope| {
            let data = scope.create_userdata_ref_mut(&mut lua_director)?;
            let health = self
                .lua
                .0
                .create_table_from(npc_health.iter().map(|(k, v)| (*k, *v)))?;
            let details = self.lua.0.create_table()?;
            for (key, actor) in info {
                let entry = self.lua.0.create_table()?;
                entry.set("hp", actor.hp)?;
                entry.set("max_hp", actor.max_hp)?;
                entry.set("x", actor.position.x)?;
                entry.set("y", actor.position.y)?;
                entry.set("z", actor.position.z)?;
                entry.set("rotation", actor.rotation)?;
                if let Some(target) = actor.target_layout {
                    entry.set("target", target)?;
                } else if actor.target_is_player {
                    entry.set("target", "player")?;
                } else if actor.has_target {
                    entry.set("target", "party")?;
                }
                entry.set("id", actor.actor_id)?;
                entry.set("base_id", actor.base_id)?;
                entry.set("class_job", actor.class_job)?;
                entry.set("casting", actor.casting)?;
                entry.set("held", actor.held)?;
                if !actor.gauge.is_empty() {
                    let gauge = self.lua.0.create_table()?;
                    for (name, value) in &actor.gauge {
                        gauge.set(*name, *value)?;
                    }
                    entry.set("gauge", gauge)?;
                }
                if actor.has_target {
                    entry.set("target_id", actor.target_id)?;
                }
                if actor.second_id != 0 {
                    entry.set("second_id", actor.second_id)?;
                }
                match key.parse::<u32>() {
                    Ok(layout_id) => details.set(layout_id, entry)?,
                    Err(_) => details.set(key.as_str(), entry)?,
                }
            }

            func.call::<()>((data, health, player_health, details))?;

            Ok(())
        });
        self.apply_lua_director(lua_director);
        if let Err(err) = err {
            tracing::warn!("Syntax error during onUpdate: {err:?}");
        }
    }

    /// Called every `DIRECTOR_TIMER_MILLISECONDS` for scripts that define `onTimer(director, now)`: `now` is
    /// `director:now()`, seconds on a clock that only runs forward. For what a script times itself; it gets no
    /// health or positions (that's `onUpdate`, every half second.)
    pub fn timer(&mut self, now: f64) {
        let Ok(func) = self.lua.0.globals().get::<Function>("onTimer") else {
            return;
        };
        let mut lua_director = self.create_lua_director();
        let err = self.lua.0.scope(|scope| {
            let data = scope.create_userdata_ref_mut(&mut lua_director)?;
            func.call::<()>((data, now))?;
            Ok(())
        });
        self.apply_lua_director(lua_director);
        if let Err(err) = err {
            tracing::warn!("Syntax error during onTimer: {err:?}");
        }
    }

    /// An NPC's health came down to the floor the director holds it at (`director:set_health_floor`): the script's
    /// `onHealthFloor(director, layout_id, actor_id)`, if it has one. For one that goes at 1 HP instead of dying:
    /// the Howling Eye (Hard)'s two sisters, untargetable and faded out the moment they got there (Bob's Chronofoil
    /// capture f7428381.)
    pub fn on_health_floor(&mut self, layout_id: u32, actor_id: ObjectId) {
        let Ok(func) = self.lua.0.globals().get::<Function>("onHealthFloor") else {
            return;
        };
        let mut lua_director = self.create_lua_director();
        let err = self.lua.0.scope(|scope| {
            let data = scope.create_userdata_ref_mut(&mut lua_director)?;
            func.call::<()>((data, layout_id, actor_id.0))?;
            Ok(())
        });
        self.apply_lua_director(lua_director);
        if let Err(err) = err {
            tracing::warn!("Syntax error during onHealthFloor: {err:?}");
        }
    }

    /// Called when the player is ready for the content to begin, after its opening cutscene.
    pub fn commence(&mut self) {
        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;

                let func: Function = self.lua.0.globals().get("onCommence")?;

                func.call::<()>(data)?;

                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onCommence: {err:?}");
        }
    }

    /// The opening scene's flags, for a script that sets `OPENING_SCENE_FLAGS` (quest battles: retail's differ from
    /// one to the next.)
    /// Which way players face as they come in (and after a wipe), for a script that sets `ENTRANCE_ROTATION`: a duty
    /// whose InstanceContent has no entrance rect (the Bowl of Embers': retail turned players to face Ifrit, 1.571,
    /// where its entrance circle faces 0.)
    pub fn entrance_rotation(&self) -> Option<f32> {
        self.lua
            .0
            .globals()
            .get::<Option<f32>>("ENTRANCE_ROTATION")
            .ok()
            .flatten()
    }

    pub fn opening_scene_flags(&self) -> Option<u32> {
        self.lua
            .0
            .globals()
            .get::<Option<u32>>("OPENING_SCENE_FLAGS")
            .ok()
            .flatten()
    }

    /// Called when a player finishes one of the director's scenes, for scripts that define `onSceneFinished`.
    pub fn scene_finished(&mut self, scene: u16) {
        let Ok(func) = self.lua.0.globals().get::<Function>("onSceneFinished") else {
            return;
        };

        let mut lua_director = self.create_lua_director();
        let err = self.lua.0.scope(|scope| {
            let data = scope.create_userdata_ref_mut(&mut lua_director)?;
            func.call::<()>((data, scene))?;
            Ok(())
        });
        self.apply_lua_director(lua_director);
        if let Err(err) = err {
            tracing::warn!("Syntax error during onSceneFinished: {err:?}");
        }
    }

    pub fn gimmick_accessor(&mut self, actor_id: ObjectId, id: u32, params: &[i32]) {
        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;

                let func: Function = self.lua.0.globals().get("onGimmickAccessor")?;

                func.call::<()>((data, actor_id.0, id, params))?;

                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onGimmickAccessor: {err:?}");

            // Finish the gimmick event so the client at least gets unstuck
            self.tasks
                .push(LuaDirectorTask::FinishGimmickEvent { actor_id });
        }
    }

    /// A player's talk with a ContentNpc (row `id`, event NPC `npc`) returned: the script's `onContentNpc(director,
    /// actor_id, id, npc, results)`, which finishes the event (`finish_gimmick`). Without one the event just finishes.
    pub fn content_npc(&mut self, actor_id: ObjectId, id: u32, npc: ObjectId, results: &[i32]) {
        let Ok(func) = self.lua.0.globals().get::<Function>("onContentNpc") else {
            self.tasks
                .push(LuaDirectorTask::FinishGimmickEvent { actor_id });
            return;
        };

        let mut lua_director = self.create_lua_director();
        let err = self.lua.0.scope(|scope| {
            let data = scope.create_userdata_ref_mut(&mut lua_director)?;
            func.call::<()>((data, actor_id.0, id, npc.0, results))?;
            Ok(())
        });
        self.apply_lua_director(lua_director);
        if let Err(err) = err {
            tracing::warn!("Syntax error during onContentNpc: {err:?}");
            self.tasks
                .push(LuaDirectorTask::FinishGimmickEvent { actor_id });
        }
    }

    /// A player talked to an event object of this battle's (`ToServer::QuestBattleTalk`): the script's
    /// `onObjectTalk(director, actor_id, object_id, base_id)`, which answers it (an event action, then
    /// `finish_gimmick`.) False if the script has none, so it gets EVENT_QIB_NOT_TALK instead.
    pub fn object_talk(&mut self, actor_id: ObjectId, object_id: ObjectId, base_id: u32) -> bool {
        let Ok(func) = self.lua.0.globals().get::<Function>("onObjectTalk") else {
            return false;
        };

        let mut lua_director = self.create_lua_director();
        let err = self.lua.0.scope(|scope| {
            let data = scope.create_userdata_ref_mut(&mut lua_director)?;
            func.call::<()>((data, actor_id.0, object_id.0, base_id))?;
            Ok(())
        });
        self.apply_lua_director(lua_director);
        if let Err(err) = err {
            tracing::warn!("Syntax error during onObjectTalk: {err:?}");
            self.tasks
                .push(LuaDirectorTask::FinishGimmickEvent { actor_id });
        }
        true
    }

    /// `target`: the object's EObj ID (`Instance::event_action_ended`.)
    pub fn event_action_cast(&mut self, actor_id: ObjectId, target: u32) {
        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;

                let func: Function = self.lua.0.globals().get("onEventActionCast")?;

                func.call::<()>((data, actor_id.0, target))?;

                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onEventActionCast: {err:?}");
        }
    }

    /// Calls the script's `name(director)`, if it has it (`onPartyWipe`, `onDutyRecommence`: `server/wipe.rs`.)
    pub fn call_hook(&mut self, name: &str) {
        if self.lua.0.globals().get::<Function>(name).is_err() {
            return;
        }
        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;
                let func: Function = self.lua.0.globals().get(name)?;
                func.call::<()>(data)?;
                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during {name}: {err:?}");
        }
    }

    /// Called when a player in this instance dies, if the script has `onPlayerDeath`.
    pub fn on_player_death(&mut self) {
        if self
            .lua
            .0
            .globals()
            .get::<Function>("onPlayerDeath")
            .is_err()
        {
            return;
        }

        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;

                let func: Function = self.lua.0.globals().get("onPlayerDeath")?;

                func.call::<()>(data)?;

                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onPlayerDeath: {err:?}");
        }
    }

    /// A BNpc (`layout_id`, as `actor_id`) began an action (`onActorCast`), for scripts that answer what a boss does:
    /// the Copperbell Mines' Kottos' 28543 sets off its markers and its jumps. Where its target stood comes after
    /// (x, y, z; nil without one): the Thousand Maws of Toto-Rak's last boss's eggs land there; then its target's actor
    /// ID (nil without one): the Navel's Granite Gaol holds the one Titan's Rock Throw was aimed at.
    pub fn on_actor_cast(
        &mut self,
        layout_id: u32,
        action_id: u32,
        actor_id: ObjectId,
        target: Option<(Position, ObjectId)>,
    ) {
        if self.lua.0.globals().get::<Function>("onActorCast").is_err() {
            return;
        }
        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;
                let func: Function = self.lua.0.globals().get("onActorCast")?;
                let (x, y, z, target_id) = match target {
                    Some((position, id)) => (
                        Some(position.0.x),
                        Some(position.0.y),
                        Some(position.0.z),
                        Some(id.0),
                    ),
                    None => (None, None, None, None),
                };
                func.call::<()>((data, layout_id, action_id, actor_id.0, x, y, z, target_id))?;
                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onActorCast: {err:?}");
        }
    }

    /// A battle NPC's action landed on `players` players (it wasn't dodged), half a second after it went off, as
    /// its result does: `onActionLanded(director, layout_id, action_id, players)`. Retail's clay golems (quest
    /// battles 15, 18 and 29) move their director on and have the masked mage speak only when their breath hit: 1.1
    /// and 1.3 s after the action in two fights, and not at all in the one where Bob stepped out of it (his capture
    /// 0cafbf61, 2026-11-17.)
    /// `onActionEvaded(director, layout_id, action_id, caster, evader)`: a battle NPC's action did nothing to
    /// `evader` (an actor ID), who had the status it's evaded with (`EffectsBuilder::evaded_with`.)
    pub fn on_action_evaded(
        &mut self,
        layout_id: u32,
        action_id: u32,
        caster: ObjectId,
        evader: ObjectId,
    ) {
        if self
            .lua
            .0
            .globals()
            .get::<Function>("onActionEvaded")
            .is_err()
        {
            return;
        }
        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;
                let func: Function = self.lua.0.globals().get("onActionEvaded")?;
                func.call::<()>((data, layout_id, action_id, caster.0, evader.0))?;
                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onActionEvaded: {err:?}");
        }
    }

    /// `onDirectorTrigger(director, actor_id, id, arg1, arg2, arg3)`: a ClientTrigger 808 for this director that the
    /// server has no name for (`DirectorTrigger::Unknown`.) The Path Infernal's duty's quick time events end with
    /// `[0x80000002, which]` from the client (Bob's Chronofoil capture d9454551 of 2026-12-06: `[…, 0]` 8.0 s after
    /// the first's QTEActivate, `[…, 1]` for the second.)
    pub fn on_director_trigger(&mut self, actor_id: ObjectId, id: u32, args: [u32; 3]) {
        self.call_if_defined("onDirectorTrigger", |func, data| {
            func.call::<()>((data, actor_id.0, id, args[0], args[1], args[2]))
        });
    }

    /// `onWalkInFinished(director, actor_id, arg)`: the client's ClientTrigger 606 as the walk the server sent it on
    /// (`director:walk_in_event`) ends, with the WalkInEvent's own `arg`.
    pub fn on_walk_in_finished(&mut self, actor_id: ObjectId, arg: u32) {
        self.call_if_defined("onWalkInFinished", |func, data| {
            func.call::<()>((data, actor_id.0, arg))
        });
    }

    /// `onPlayerAction(director, actor_id, action_id)`: a player used an action whose script asked for the director to
    /// hear (`effects:heard()`.) The Path Infernal's duty says its hint (talk 37914) with each dodge until the player
    /// has used what a dodge gives them, 34515, once (all five runs of Bob's Chronofoil capture d9454551.)
    pub fn on_player_action(&mut self, actor_id: ObjectId, action_id: u32) {
        self.call_if_defined("onPlayerAction", |func, data| {
            func.call::<()>((data, actor_id.0, action_id))
        });
    }

    /// Calls a script's global function with the director, if the script has it.
    fn call_if_defined(
        &mut self,
        name: &str,
        call: impl FnOnce(&Function, mlua::AnyUserData) -> mlua::Result<()>,
    ) {
        let Ok(func) = self.lua.0.globals().get::<Function>(name) else {
            return;
        };
        let mut lua_director = self.create_lua_director();
        let err = self.lua.0.scope(|scope| {
            let data = scope.create_userdata_ref_mut(&mut lua_director)?;
            call(&func, data)
        });
        self.apply_lua_director(lua_director);
        if let Err(err) = err {
            tracing::warn!("Syntax error during {name}: {err:?}");
        }
    }

    /// A battle NPC's action landed on NPCs with a layout ID (`npcs`), as `on_action_landed` hears of players:
    /// `onActionLandedOnNpcs(director, layout_id, action_id, npcs, caster)`, `npcs` a list of layout IDs. Chasing
    /// Shadows' Yda and Papalymo shout as the boss's 863 first lands on them (Bob's Chronofoil captures c0a12d38 and
    /// 18cc0a29: 1.2 to 3.1 s after, and not after one that landed on no one.)
    pub fn on_action_landed_on_npcs(
        &mut self,
        layout_id: u32,
        action_id: u32,
        npcs: &[u32],
        caster: ObjectId,
    ) {
        if self
            .lua
            .0
            .globals()
            .get::<Function>("onActionLandedOnNpcs")
            .is_err()
        {
            return;
        }
        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;
                let func: Function = self.lua.0.globals().get("onActionLandedOnNpcs")?;
                let npcs = self.lua.0.create_sequence_from(npcs.iter().copied())?;
                func.call::<()>((data, layout_id, action_id, npcs, caster.0))?;
                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onActionLandedOnNpcs: {err:?}");
        }
    }

    pub fn on_action_landed(
        &mut self,
        layout_id: u32,
        action_id: u32,
        players: u32,
        caster: ObjectId,
    ) {
        if self
            .lua
            .0
            .globals()
            .get::<Function>("onActionLanded")
            .is_err()
        {
            return;
        }
        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;
                let func: Function = self.lua.0.globals().get("onActionLanded")?;
                func.call::<()>((data, layout_id, action_id, players, caster.0))?;
                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onActionLanded: {err:?}");
        }
    }

    /// A BNpc (`layout_id`) with its guard up (`director:guard_front`) blocked `attacker`'s hit (`onActorGuarded`):
    /// Cape Westwind's boss answers through a helper a second later.
    pub fn on_actor_guarded(&mut self, layout_id: u32, attacker: ObjectId) {
        let Ok(func) = self.lua.0.globals().get::<Function>("onActorGuarded") else {
            return;
        };
        let mut lua_director = self.create_lua_director();
        let err = self.lua.0.scope(|scope| {
            let data = scope.create_userdata_ref_mut(&mut lua_director)?;
            func.call::<()>((data, layout_id, attacker.0))?;
            Ok(())
        });
        self.apply_lua_director(lua_director);
        if let Err(err) = err {
            tracing::warn!("Syntax error during onActorGuarded: {err:?}");
        }
    }

    /// `actor_id` tells which of several brought out from one layout it was (`onActorDeath`'s last argument.)
    pub fn on_actor_death(&mut self, bnpc_id: u32, position: Position, actor_id: ObjectId) {
        // A room with several bosses (`boss_room` called for each with the same wall: Haukke Manor's pair) opens as
        // the last of them falls (Bob's Chronofoil captures of 2026-11-02, four runs: whichever of the two died
        // last.)
        if let Some(boss) = self.bosses.remove(&bnpc_id)
            && !self
                .bosses
                .values()
                .any(|other| other.wall_id == boss.wall_id)
        {
            self.unseal_boss_wall(boss.wall_id, boss.line_id, boss.place_name);
        }

        // Most directors (and FATEs) don't care who dies.
        if self
            .lua
            .0
            .globals()
            .get::<Function>("onActorDeath")
            .is_err()
        {
            return;
        }

        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;

                let func: Function = self.lua.0.globals().get("onActorDeath")?;

                func.call::<()>((data, bnpc_id, position, actor_id.0))?;

                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onActorDeath: {err:?}");
        }
    }

    pub fn build_var_segment(&self) -> ServerZoneIpcSegment {
        ServerZoneIpcSegment::new(ServerZoneIpcData::DirectorVars {
            handler_id: self.id,
            flag: self.flag,
            branch: 0,
            data: self.data,
            unk1: 0,
            unk2: 0,
            unk3: 0,
            unk4: 0,
        })
    }

    fn create_lua_director(&self) -> LuaDirector {
        LuaDirector {
            data: self.data,
            tasks: Vec::new(),
            bosses: self.bosses.clone(),
            delays: Vec::new(),
        }
    }

    fn apply_lua_director(&mut self, lua: LuaDirector) {
        if self.data != lua.data {
            self.data = lua.data;
            self.tasks.push(LuaDirectorTask::SendVariables {});
        }
        if self.bosses != lua.bosses {
            self.bosses = lua.bosses;
        }
        // Tasks queued after `director:delay(seconds)` wait that long (until the next `delay`; 0 is at once.)
        let now = Instant::now();
        for (index, task) in lua.tasks.into_iter().enumerate() {
            let delay = lua
                .delays
                .iter()
                .rev()
                .find(|(from, _)| *from <= index)
                .map(|(_, seconds)| *seconds)
                .unwrap_or(0.0);
            if delay > 0.0 {
                self.tasks.push(LuaDirectorTask::Later {
                    at: now + Duration::from_secs_f32(delay),
                    task: Box::new(task),
                });
            } else {
                self.tasks.push(task);
            }
        }
    }

    /// The bosses being fought (their rooms sealing or sealed): their actors.
    pub fn bosses_fought(&self) -> impl Iterator<Item = ObjectId> + '_ {
        self.bosses
            .values()
            .filter(|boss| boss.state != DirectorBossState::Open)
            .map(|boss| boss.actor_id)
    }

    /// The same by their layout IDs.
    pub fn layouts_fought(&self) -> impl Iterator<Item = u32> + '_ {
        self.bosses
            .iter()
            .filter(|(_, boss)| boss.state != DirectorBossState::Open)
            .map(|(layout, _)| *layout)
    }

    /// The range a boss being fought keeps the party in (`DirectorBoss::arena`): its layout ID.
    pub fn arena(&self) -> Option<u32> {
        self.bosses
            .values()
            .find(|boss| boss.arena != 0 && boss.state != DirectorBossState::Open)
            .map(|boss| boss.arena)
    }

    /// The floor, as a shape (`ArenaFloor`), of the boss room being fought, if it was given one.
    pub fn arena_floor(&self) -> Option<ArenaFloor> {
        self.bosses
            .values()
            .find(|boss| boss.floor.is_some() && boss.state != DirectorBossState::Open)
            .and_then(|boss| boss.floor)
    }

    /// A party wipe: every boss room that was sealed (or sealing) opens again, its boss to be pulled anew. Retail, the
    /// Stone Vigil's first boss (Bob's Chronofoil capture 1cefedf4, 2026-11-07): log 2014 for its room 4.3 s after the
    /// party wiped (as everyone was sent back), its wall open, its line still there (the boss lives); pulled again,
    /// 2012 and 2013 as ever. Returns whether any did (the sealing timers queued for them are dropped by the caller.)
    pub fn reopen_rooms_after_wipe(&mut self) -> bool {
        let mut walls: Vec<(u32, u32)> = Vec::new();
        for boss in self.bosses.values_mut() {
            if boss.state == DirectorBossState::Open {
                continue;
            }
            boss.state = DirectorBossState::Open;
            if !walls.iter().any(|(wall, _)| *wall == boss.wall_id) {
                walls.push((boss.wall_id, boss.place_name));
            }
        }
        for (wall_id, place_name) in &walls {
            self.tasks
                .push(LuaDirectorTask::HideEObj { base_id: *wall_id });
            self.tasks.push(LuaDirectorTask::LogMessage {
                id: LogMessageType::BossRoomUnsealed as u32,
                params: vec![*place_name],
            });
        }
        !walls.is_empty()
    }

    /// Actually insert tasks to seal the boss wall.
    pub fn seal_boss_wall(&mut self, id: u32, place_name: u32) {
        if self.bosses.values().any(|boss| boss.wall_id == id) {
            self.tasks.push(LuaDirectorTask::LogMessage {
                id: LogMessageType::BossRoomSealed as u32,
                params: vec![place_name],
            });
            self.tasks.push(LuaDirectorTask::ShowEObj { base_id: id });
            for boss in self.bosses.values_mut().filter(|boss| boss.wall_id == id) {
                boss.state = DirectorBossState::Closed;
            }
        }
    }

    /// Actually insert tasks to unseal the boss wall.
    pub fn unseal_boss_wall(&mut self, wall_id: u32, line_id: u32, place_name: u32) {
        self.tasks
            .push(LuaDirectorTask::HideEObj { base_id: wall_id });
        self.tasks
            .push(LuaDirectorTask::HideEObj { base_id: line_id });
        self.tasks.push(LuaDirectorTask::LogMessage {
            id: LogMessageType::BossRoomUnsealed as u32,
            params: vec![place_name],
        });
    }

    /// `id` (a layout ID) went for `target`.
    pub fn on_actor_aggro(&mut self, id: u32, target: ObjectId) {
        let key = if self.bosses.contains_key(&id) {
            Some(id)
        } else if id != 0 {
            self.bosses
                .iter()
                .find(|(_, boss)| boss.triggers.contains(&id))
                .map(|(key, _)| *key)
        } else {
            None
        };
        if let Some(boss) = key.and_then(|key| self.bosses.get_mut(&key))
            && boss.state == DirectorBossState::Open
        {
            // TODO: is there times that are longer than 15 secs?
            self.tasks.push(LuaDirectorTask::LogMessage {
                id: LogMessageType::BossRoomSealing as u32,
                params: vec![boss.place_name, 15],
            });
            // A boss room's boss may not be there yet: the wall's timer goes with whoever was pulled on.
            let actor_id = if boss.actor_id == ObjectId::default() {
                target
            } else {
                boss.actor_id
            };
            let wall_id = boss.wall_id;
            self.tasks.push(LuaDirectorTask::SealBossWall {
                actor_id,
                id: wall_id,
                place_name: boss.place_name,
                time_until: 15,
            });
            // The room's other bosses are sealed in with it.
            for boss in self
                .bosses
                .values_mut()
                .filter(|boss| boss.wall_id == wall_id)
            {
                boss.state = DirectorBossState::Aggro;
            }
        }
    }

    pub fn on_gimmick_rect(&mut self, id: u32) {
        // Skip if the fucntion isn't defined'
        if !self
            .lua
            .0
            .globals()
            .contains_key("onGimmickRect")
            .unwrap_or_default()
        {
            return;
        }

        let mut run_script = || {
            let mut lua_director = self.create_lua_director();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;

                let func: Function = self.lua.0.globals().get("onGimmickRect")?;

                func.call::<()>((data, id))?;

                Ok(())
            });
            self.apply_lua_director(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onGimmickRect: {err:?}");
        }
    }

    pub fn get_debug_shortcut(&self, id: u32) -> u32 {
        let run_script = || {
            self.lua.0.scope(|_| {
                let func: Function = self.lua.0.globals().get("getDebugShortcut")?;

                func.call::<u32>(id)
            })
        };
        match run_script() {
            Ok(pop_range_id) => pop_range_id,
            Err(err) => {
                tracing::warn!("Syntax error during getDebugShortcut: {err:?}");

                0
            }
        }
    }

    pub fn is_gimmick_functional(&self, id: u32) -> bool {
        let run_script = || {
            self.lua.0.scope(|_| {
                let func: Function = self.lua.0.globals().get("isGimmickFunctional")?;

                func.call::<bool>(id)
            })
        };
        match run_script() {
            Ok(value) => value,
            Err(err) => {
                tracing::warn!("Syntax error during isGimmickFunctional: {err:?}");

                true
            }
        }
    }
}

/// Calls the director's `onUpdate` with the health of every living NPC.
fn update_director(instance: &mut Instance) {
    // Not before the duty begins (`Instance::awaiting_commence`): its timers count from then.
    if instance.awaiting_commence {
        return;
    }
    let npc_health: HashMap<u32, u32> = instance
        .actors
        .values()
        .filter_map(|actor| match actor {
            NetworkedActor::Npc { spawn, .. }
                if spawn.common.health_points > 0 && spawn.common.max_health_points > 0 =>
            {
                Some((
                    spawn.common.layout_id,
                    spawn.common.health_points * 100 / spawn.common.max_health_points,
                ))
            }
            _ => None,
        })
        .collect();
    // The player's health too (in percent), e.g. for allies that heal them.
    let player_health = instance.actors.values().find_map(|actor| match actor {
        NetworkedActor::Player { spawn, .. } if spawn.common.max_health_points > 0 => {
            Some(spawn.common.health_points * 100 / spawn.common.max_health_points)
        }
        _ => None,
    });
    // Everyone's real numbers, position and target: living NPCs by layout ID, and "player".
    let layout_of: HashMap<ObjectId, u32> = instance
        .actors
        .iter()
        .filter_map(|(id, actor)| match actor {
            NetworkedActor::Npc { spawn, .. } => Some((*id, spawn.common.layout_id)),
            _ => None,
        })
        .collect();
    let players: Vec<ObjectId> = instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, _)| *id)
        .collect();
    let mut info = HashMap::new();
    for (actor_id, actor) in &instance.actors {
        let key = match actor {
            NetworkedActor::Npc { spawn, .. } if spawn.common.health_points > 0 => {
                spawn.common.layout_id.to_string()
            }
            NetworkedActor::Player { .. } => "player".to_string(),
            _ => continue,
        };
        let common = actor.get_common_spawn();
        let target = common.target_id.object_id;
        let details = ActorInfo {
            hp: common.health_points,
            max_hp: common.max_health_points,
            position: common.position.0,
            rotation: common.rotation,
            target_layout: layout_of.get(&target).copied(),
            target_is_player: players.contains(&target),
            has_target: target.is_valid(),
            actor_id: actor_id.0,
            target_id: target.0,
            second_id: second_hated(instance, actor),
            base_id: match actor {
                NetworkedActor::Npc { spawn, .. } => spawn.common.base_id,
                _ => 0,
            },
            class_job: common.classjob_id,
            casting: is_casting(actor),
            held: is_held(actor),
            gauge: match actor {
                NetworkedActor::Player { job_gauge, .. } => job_gauge.named(),
                _ => Vec::new(),
            },
        };
        // Every living NPC by its actor ID too ("actor<id>"): several brought out from one layout are one entry
        // by layout (whichever comes first), and a script that spawned them has their IDs (the Praetorium's last
        // boss's four of layout 9055068, each gone at 1 HP.)
        if matches!(actor, NetworkedActor::Npc { .. }) {
            info.insert(format!("actor{}", actor_id.0), details.clone());
        }
        info.entry(key).or_insert(details);
    }
    // Every player too, as "player1", "player2"... ("player" is one of them): a duty's line is crossed by whoever
    // reaches it first (the Thousand Maws of Toto-Rak's rooms, another player's in a Duty Finder run.)
    let mut sorted_players = players.clone();
    sorted_players.sort_by_key(|id| id.0);
    for (index, id) in sorted_players.iter().enumerate() {
        let Some(actor) = instance.find_actor(*id) else {
            continue;
        };
        let common = actor.get_common_spawn();
        let target = common.target_id.object_id;
        info.insert(
            format!("player{}", index + 1),
            ActorInfo {
                hp: common.health_points,
                max_hp: common.max_health_points,
                position: common.position.0,
                rotation: common.rotation,
                target_layout: layout_of.get(&target).copied(),
                target_is_player: players.contains(&target),
                has_target: target.is_valid(),
                actor_id: id.0,
                target_id: target.0,
                second_id: 0,
                base_id: 0,
                class_job: common.classjob_id,
                casting: is_casting(actor),
                held: is_held(actor),
                gauge: match actor {
                    NetworkedActor::Player { job_gauge, .. } => job_gauge.named(),
                    _ => Vec::new(),
                },
            },
        );
    }
    // The party's NPCs (Duty Support members and bots, which have no layout ID) as "party1", "party2"...: whom an
    // attack on the party can fall on (Ifrit's Eruption, under one of them.)
    let mut party: Vec<ObjectId> = instance.party_bots.keys().copied().collect();
    party.sort_by_key(|id| id.0);
    for (index, id) in party.iter().enumerate() {
        let Some(actor) = instance.find_actor(*id) else {
            continue;
        };
        let common = actor.get_common_spawn();
        if common.health_points == 0 {
            continue;
        }
        let target = common.target_id.object_id;
        info.insert(
            format!("party{}", index + 1),
            ActorInfo {
                hp: common.health_points,
                max_hp: common.max_health_points,
                position: common.position.0,
                rotation: common.rotation,
                target_layout: layout_of.get(&target).copied(),
                target_is_player: players.contains(&target),
                has_target: target.is_valid(),
                actor_id: id.0,
                target_id: target.0,
                second_id: 0,
                // (A party bot's own is nobody's: only Duty Support's members have one to the script.)
                base_id: if instance.party_bots[id].party_npc.is_some() {
                    common.base_id
                } else {
                    0
                },
                class_job: common.classjob_id,
                casting: is_casting(actor),
                held: is_held(actor),
                gauge: Vec::new(),
            },
        );
    }
    if let Some(director) = instance.directors.first_mut() {
        director.update(&npc_health, player_health, &info);
    }
}

/// Whether someone can't act for a status of theirs (`ActorInfo::held`.)
fn is_held(actor: &NetworkedActor) -> bool {
    actor
        .status_effects()
        .is_some_and(crate::server::modifiers::is_incapacitated)
}

/// Whether an NPC's cast bar is running (`ActorInfo::casting`.)
fn is_casting(actor: &NetworkedActor) -> bool {
    matches!(actor, NetworkedActor::Npc { cast: Some(cast), .. }
        if !cast.bar_left(std::time::Instant::now()).is_zero())
}

/// The second on an NPC's enmity list among the living (`ActorInfo::second_id`): 0 with fewer than two.
pub(crate) fn second_hated(instance: &Instance, actor: &NetworkedActor) -> u32 {
    let NetworkedActor::Npc { enmity, .. } = actor else {
        return 0;
    };
    let mut living: Vec<(u32, ObjectId)> = enmity
        .iter()
        .filter(|(id, _)| {
            instance
                .find_actor(**id)
                .is_some_and(|hated| hated.get_common_spawn().health_points > 0)
        })
        .map(|(id, amount)| (*amount, *id))
        .collect();
    // (The most first; equals by actor ID, so it's the same one every update.)
    living.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.0.cmp(&b.1.0)));
    living.get(1).map_or(0, |(_, id)| id.0)
}

/// Perform any queued director tasks
pub fn director_tick(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    game_data: Arc<Mutex<GameData>>,
) {
    // What's attached to what goes with it (`director:attach_bnpc`.)
    keep_attached(&network, instance);

    // What it's sweeping along a line moves on, and hurts where it is (`director:sweep_bnpc`.)
    crate::server::sweep::update(&network, &game_data, instance, Instant::now());

    // Let the script see how the fight is going, if it wants to
    let wants_update = instance
        .directors
        .first()
        .is_some_and(|x| x.lua.0.globals().get::<Function>("onUpdate").is_ok());
    if wants_update {
        update_director(instance);
    }

    run_director_tasks(network, instance, game_data);
}

/// How often a director's timer runs (`director_timer_tick`): what a script puts on the clock lands within half of
/// this of its time. The director's update (`onUpdate`, with everyone's health and whereabouts) stays the server's
/// half-second tick.
pub const DIRECTOR_TIMER_MILLISECONDS: u32 = 100;

#[cfg(test)]
thread_local! {
    /// What `director_clock` says in a test that plays a recorded run (`contract_tests.rs`.)
    pub static CLOCK_FOR_TESTS: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}

/// Seconds on the clock scripts time things by (`director:now()`, `onTimer`'s second argument): from the server's
/// start, so only differences mean anything.
pub fn director_clock() -> f64 {
    #[cfg(test)]
    if let Some(now) = CLOCK_FOR_TESTS.get() {
        return now;
    }
    static BEGAN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    BEGAN.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// The director's timer, every `DIRECTOR_TIMER_MILLISECONDS`: the script's `onTimer(director, now)` if it has one,
/// then whatever tasks are due (those it just queued, and `director:delay`'s). Until 2026-11-29 a director did
/// things only on the half-second tick, so everything a script timed came up to half a second off (a quarter with
/// `delay`): The Ultimate Weapon's last battle's director's steps landed 0.2 to 0.7 s from retail's (Bob: "if the
/// director needs to tick more often to get more accurate results wouldn't that tip you off to the fact we should
/// probably increase it's response time".)
pub fn director_timer_tick(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    game_data: Arc<Mutex<GameData>>,
) {
    if instance.directors.is_empty() {
        return;
    }
    if !instance.awaiting_commence
        && let Some(director) = instance.directors.first_mut()
    {
        director.timer(director_clock());
    }
    tell_health_floors(instance);
    run_director_tasks(network, instance, game_data);
}

/// Tells the director of each NPC that has come down to its health floor, once (`on_health_floor`.)
pub(crate) fn tell_health_floors(instance: &mut Instance) {
    let mut reached: Vec<(ObjectId, u32)> = instance
        .health_floors
        .iter()
        .filter(|(id, _)| !instance.floors_reached.contains(id))
        .filter_map(|(id, floor)| {
            let common = instance.find_actor(*id)?.get_common_spawn();
            (common.health_points > 0 && common.health_points <= *floor)
                .then_some((*id, common.layout_id))
        })
        .collect();
    reached.sort_by_key(|(id, _)| id.0);
    for (id, layout_id) in reached {
        instance.floors_reached.insert(id);
        if let Some(director) = instance.directors.first_mut() {
            director.on_health_floor(layout_id, id);
        }
    }
}

/// The director's queued tasks: those whose time has come, and what its script asked for since the last run.
fn run_director_tasks(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    game_data: Arc<Mutex<GameData>>,
) {
    // Tasks a script queued for later (`director:delay`) whose time has come.
    if !instance.later_director_tasks.is_empty() {
        let now = Instant::now();
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut instance.later_director_tasks)
            .into_iter()
            // Within half a timer tick counts as due now, so a step comes in the tick nearest its time rather than
            // always the one after (Kottos' markers 2 s apart went out 2.5 and 1.5 s apart on the half-second tick.)
            .partition(|(at, _)| {
                *at <= now + Duration::from_millis(DIRECTOR_TIMER_MILLISECONDS as u64 / 2)
            });
        instance.later_director_tasks = later;
        if let Some(director) = instance.directors.first_mut() {
            director.tasks.extend(due.into_iter().map(|(_, task)| task));
        }
    }

    let tasks = if let Some(director) = &instance.directors.first() {
        director.tasks.clone()
    } else {
        return;
    };
    // How many of the director's tasks this tick takes: any a death in it queues (`KillBattleNpc`'s `onActorDeath`)
    // wait for the next.
    let taken = tasks.len();
    // The duty's exits, each shown as an event object.
    let tasks: Vec<LuaDirectorTask> = tasks
        .into_iter()
        .flat_map(|task| match task {
            LuaDirectorTask::ShowExits => instance
                .zone
                .exit_eobjs
                .iter()
                .map(|base_id| LuaDirectorTask::ShowEObj { base_id: *base_id })
                .collect(),
            LuaDirectorTask::ShowShortcuts => instance
                .zone
                .shortcut_eobjs
                .iter()
                .map(|base_id| LuaDirectorTask::ShowEObj { base_id: *base_id })
                .collect(),
            task => vec![task],
        })
        .collect();

    let mut bosses = if let Some(director) = &instance.directors.first() {
        director.bosses.clone()
    } else {
        return;
    };

    let director_id = instance.directors.first().as_ref().unwrap().id;

    for task in &tasks {
        match task {
            LuaDirectorTask::HideEObj { base_id } => {
                let Some(actor_id) = instance.find_object_by_eobj_or_layout_id(*base_id) else {
                    tracing::warn!("Failed to find eobj {base_id} for HideEObj, it won't despawn!");
                    continue;
                };

                let state = EventState::OFF | EventState::UNK2 | EventState::UNK3;

                let mut network = network.lock();
                network.send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::SetEventState { state },
                );

                // Update invisibility flags for next spawn
                if let Some(NetworkedActor::Object { object, .. }) =
                    instance.find_actor_mut(actor_id)
                {
                    object.event_state = state;
                    let layout_id = object.layout_id;
                    // Its barrier or door goes from the collision with it, as for players.
                    instance.set_gimmick_gone(layout_id, true);
                }
            }
            LuaDirectorTask::ShowEObj { base_id } => {
                let Some(actor_id) = instance.find_object_by_eobj_or_layout_id(*base_id) else {
                    tracing::warn!("Failed to find eobj {base_id} for ShowEObj, it won't despawn!");
                    continue;
                };

                let state = EventState::empty();

                let mut network = network.lock();
                network.send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::SetEventState { state },
                );

                // Update invisibility flags for next spawn
                if let Some(NetworkedActor::Object { object, .. }) =
                    instance.find_actor_mut(actor_id)
                {
                    object.event_state = state;
                    let layout_id = object.layout_id;
                    // A boss room's wall sealing it: in the collision again, for everyone.
                    instance.seal_gimmick(layout_id);
                }
            }
            LuaDirectorTask::DeleteEObj { base_id, which } => {
                let actor_ids = which.of(instance, *base_id);
                if actor_ids.is_empty() {
                    tracing::warn!(
                        "Failed to find eobj {base_id} for DeleteEObj, it won't despawn!"
                    );
                    continue;
                }
                for actor_id in actor_ids {
                    if let Some(NetworkedActor::Object { object, .. }) =
                        instance.find_actor(actor_id)
                    {
                        let layout_id = object.layout_id;
                        instance.set_gimmick_gone(layout_id, true);
                    }
                    let mut network = network.lock();
                    network.remove_actor(instance, actor_id);
                }
            }
            LuaDirectorTask::SpawnEObj {
                base_id,
                position,
                args2,
                state,
                flags,
                rotation,
            } => {
                let object = instance.zone.get_event_object(*base_id).or_else(|| {
                    let targetable = game_data.lock().eobj_targetable(*base_id)?;
                    Some(SpawnObject {
                        kind: ObjectKind::EventObj,
                        base_id: *base_id,
                        not_targetable: !targetable,
                        entity_id: Instance::generate_actor_id(),
                        handler_id: director_id,
                        radius: 1.0,
                        ..Default::default()
                    })
                });
                if let Some(mut object) = object {
                    if let Some(position) = position {
                        object.position = *position;
                    }
                    // A quest battle's object with no event of its own (its EObj's Data 0) is the battle's to answer
                    // when talked to: retail's rosary in In the Eyes of Gods and Men came with the director as its
                    // handler (SpawnObject, Bob's Chronofoil captures 130088ec and 3c56e09f.)
                    if object.handler_id.0 == 0
                        && director_id.handler_type() == HandlerType::QuestBattle
                    {
                        object.handler_id = director_id;
                    }
                    if let Some(args2) = args2 {
                        object.args2 = *args2;
                    }
                    if let Some(state) = state {
                        object.event_state = EventState::from_bits_retain(*state);
                    }
                    if let Some(flags) = flags {
                        object.not_targetable = flags & 1 != 0;
                        object.flag_4 = flags & 4 != 0;
                    }
                    if let Some(rotation) = rotation {
                        object.rotation = *rotation;
                    }
                    instance.insert_object(object.entity_id, object, String::default()); // TODO: insert layer name
                } else {
                    tracing::warn!("Failed to find eobj {base_id} for SpawnEObj, it won't spawn!");
                }
            }
            LuaDirectorTask::SendVariables => {
                let vars = if let Some(director) = &instance.directors.first() {
                    director.build_var_segment()
                } else {
                    panic!("There's no way this could've happened!");
                };

                let mut network = network.lock();
                // Only to those whose client has asked for them (`Instance::vars_ready`.)
                for id in instance.vars_ready() {
                    let Some((handle, _)) = network.get_by_actor_mut(id) else {
                        continue;
                    };

                    let msg = FromServer::PacketSegment(vars.clone(), id);
                    let _ = handle.send(msg.clone()); // TODO: use result
                }
            }
            LuaDirectorTask::AbandonDuty { actor_id } => {
                let mut network = network.lock();
                network.send_to_by_actor_id(
                    *actor_id,
                    FromServer::LeaveContent,
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::BeginEventAction {
                actor_id,
                target,
                action_id,
            } => {
                // The bar is on the object (retail's ActorControlTarget EventAction names its actor: The Whorleater
                // (Hard)'s converter, Bob's Chronofoil capture 1890bb0c); a script that gives its event object's base
                // ID (`onGimmickAccessor` has only that) gets the object's.
                let target = &if instance.actors.contains_key(target) {
                    *target
                } else {
                    instance.find_object_by_eobj_id(target.0).unwrap_or(*target)
                };
                let act = ActorControlCategory::EventAction {
                    unk1: 1,
                    id: *action_id,
                };

                // Everyone near sees the bar on whoever uses it, a party bot too (retail's went to the others in
                // range: another player's at the converter in capture 2f153964, its start and its end.)
                let mut network = network.lock();
                network.send_in_range_inclusive_instance(
                    *actor_id,
                    instance,
                    FromServer::ActorControlTarget(
                        *actor_id,
                        ObjectTypeId {
                            object_id: *target,
                            object_type: ObjectTypeKind::None,
                        },
                        act,
                    ),
                    DestinationNetwork::ZoneClients,
                );

                // TODO: set OccupiedInEvent?

                let cast_time = game_data.lock().get_event_action_cast_time(*action_id);
                instance.insert_task(
                    ClientId::default(),
                    *actor_id,
                    Duration::from_secs(cast_time as u64),
                    QueuedTaskData::CastEventAction {
                        target: *target,
                        id: *action_id,
                    },
                );
            }
            LuaDirectorTask::FinishGimmickEvent { actor_id } => {
                let mut network = network.lock();
                network.send_to_by_actor_id(
                    *actor_id,
                    FromServer::FinishEvent,
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::LogMessage { id, params } => {
                let ipc = EventLogMessage {
                    handler_id: director_id,
                    message_type: *id,
                    params: params.to_vec(),
                }
                .package()
                .unwrap();

                let mut network = network.lock();
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, ObjectId::default()), // TODO: how do we just send it from the player?
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::SpawnBattleNpc { id, actor_id, at } => {
                if let Some(mut npc) = instance.zone.get_battle_npc(*id) {
                    npc.common.handler_id = director_id;
                    // A duty's event NPC spawned later is its director's as the others are (`give_event_npcs_to`):
                    // retail's armour below in the Praetorium (1043118), 2.3 s into cutscene 392, display flags 0x40008.
                    if npc.common.object_kind == ObjectKind::EventNpc {
                        npc.common.display_flags = DisplayFlag::UNK1 | DisplayFlag::UNK2;
                    }
                    if let Some((position, rotation)) = at {
                        npc.common.position = *position;
                        if let Some(rotation) = rotation {
                            npc.common.rotation = *rotation;
                        }
                    }
                    let config = get_config();
                    let mut game_data = game_data.lock();
                    instance.insert_npc(*actor_id, npc, &config, &mut game_data);
                } else {
                    tracing::warn!("Failed to find bnpc {id} for SpawnBattleNpc, it won't spawn!");
                }
            }
            LuaDirectorTask::SpawnTetheredBattleNpc {
                id,
                to,
                channeling,
                actor_id,
                at,
            } => {
                if let Some(mut npc) = instance.zone.get_battle_npc(*id) {
                    npc.common.handler_id = director_id;
                    if let Some((position, rotation)) = at {
                        npc.common.position = *position;
                        if let Some(rotation) = rotation {
                            npc.common.rotation = *rotation;
                        }
                    }
                    // An actor ID (one of the party), else a BNpc's layout ID.
                    let target = if instance.find_actor(ObjectId(*to)).is_some() {
                        Some(ObjectId(*to))
                    } else {
                        resolve_bnpc(instance, *to)
                    };
                    match target {
                        Some(target) => {
                            // Retail's spawn carried the tether: its target and the Channeling row (Bob's Tam-Tara
                            // captures of 2026-10-24: every shield, tether 1 to Galvanth.)
                            npc.common.tether_target_id = target;
                            npc.common.tether_id = *channeling;
                        }
                        None => tracing::warn!(
                            "Bnpc {to}, which {id} is tethered to, isn't there; it spawns without the tether"
                        ),
                    }
                    let config = get_config();
                    let mut game_data = game_data.lock();
                    instance.insert_npc(*actor_id, npc, &config, &mut game_data);
                } else {
                    tracing::warn!(
                        "Failed to find bnpc {id} for SpawnTetheredBattleNpc, it won't spawn!"
                    );
                }
            }
            LuaDirectorTask::FixateBattleNpc { who, on } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to fix its target!");
                    continue;
                };
                match on.and_then(|on| actor_or_bnpc(instance, on)) {
                    Some(target) => {
                        instance.fixed_targets.insert(actor_id, target);
                        // It takes the fight up on the next NPC tick, as being attacked does.
                        if let Some(actor) = instance.find_actor_mut(actor_id) {
                            actor.add_enmity(target, 1);
                        }
                    }
                    None => {
                        instance.fixed_targets.remove(&actor_id);
                    }
                }
            }
            LuaDirectorTask::StandTillHit { who, seconds } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to have stand till it's hit!");
                    continue;
                };
                instance.standing_till_hit.insert(
                    actor_id,
                    Instant::now() + Duration::from_secs_f32(seconds.max(0.0)),
                );
            }
            LuaDirectorTask::FocusBattleNpc { who } => {
                if let Some(actor_id) = resolve_bnpc(instance, *who) {
                    instance.party_focus.retain(|focus| *focus != actor_id);
                    instance.party_focus.push(actor_id);
                }
            }
            LuaDirectorTask::ShareHealth { one, other } => {
                if let Some(one) = resolve_bnpc(instance, *one) {
                    instance
                        .shared_health
                        .retain(|(a, b)| *a != one && *b != one);
                    if let Some(other) = other.and_then(|other| resolve_bnpc(instance, other)) {
                        instance.shared_health.push((one, other));
                        crate::server::action::share_health(network.clone(), instance, one);
                    }
                }
            }
            LuaDirectorTask::ScaleAction { action_id, factor } => match factor {
                Some(factor) if (*factor - 1.0).abs() > f32::EPSILON => {
                    instance.action_scales.insert(*action_id, *factor);
                }
                _ => {
                    instance.action_scales.remove(action_id);
                }
            },
            LuaDirectorTask::LetGoUnseen { who } => {
                if let Some(actor_id) = resolve_bnpc(instance, *who) {
                    network.lock().let_go_unseen(instance, actor_id);
                }
            }
            LuaDirectorTask::DespawnBattleNpc { layout_id } => {
                // An actor ID (from `spawn_bnpc`), or a layout ID: every one of it. The Praetorium's second boss's
                // Death Claws are all one layout, one more with each 28479; the wipe's `despawn_bnpc` took one of them
                // away and left the other fighting, so the reset party went back after it (Bob's marks of
                // 2026-11-26: "bots gaining aggro on boss not resetting properly"; 0x4000009E outlived the wipe by
                // 80 s in his capture.)
                let ids: Vec<ObjectId> = match instance.find_actor(ObjectId(*layout_id)) {
                    Some(NetworkedActor::Npc { .. }) => vec![ObjectId(*layout_id)],
                    _ => instance.find_npcs(*layout_id),
                };
                let mut network = network.lock();
                for actor_id in ids {
                    network.remove_actor(instance, actor_id);
                }
            }
            LuaDirectorTask::GainEffect {
                actor_id,
                id,
                param,
                duration,
                tick,
            } => {
                // An NPC by its layout ID too, as the other methods take one.
                let actor_id = &match instance.find_actor(*actor_id) {
                    Some(_) => *actor_id,
                    None => resolve_bnpc(instance, actor_id.0).unwrap_or(*actor_id),
                };
                gain_effect_instance(
                    network.clone(),
                    ClientId::default(),
                    instance,
                    *actor_id,
                    *id,
                    *param,
                    *duration,
                    ObjectId::default(),
                    // Everyone sees it come (ActorControl GainEffect and the status list), as retail showed Ifrit's
                    // 775 and the Navel's gaoled players' 292 (Bob's Chronofoil captures b8432613 and 650dbfd8.)
                    true,
                );
                if let Some(amount) = tick {
                    crate::server::periodic::add_status_tick(instance, *actor_id, *id, *amount);
                }
            }
            LuaDirectorTask::LoseEffect { actor_id, id } => {
                let actor_id = &match instance.find_actor(*actor_id) {
                    Some(_) => *actor_id,
                    None => resolve_bnpc(instance, actor_id.0).unwrap_or(*actor_id),
                };
                lose_effect_instance(network.clone(), instance, *actor_id, *id);
            }
            LuaDirectorTask::SpawnPartBattleNpc {
                id,
                actor_id,
                to,
                distance,
            } => {
                let Some(parent) = resolve_bnpc(instance, *to) else {
                    tracing::warn!(
                        "Failed to find bnpc {to}, which {id} is a part of; it won't spawn!"
                    );
                    continue;
                };
                let Some(mut npc) = instance.zone.get_battle_npc(*id) else {
                    tracing::warn!(
                        "Failed to find bnpc {id} for SpawnPartBattleNpc, it won't spawn!"
                    );
                    continue;
                };
                if let Some(parent_actor) = instance.find_actor(parent) {
                    let rotation = parent_actor.rotation();
                    npc.common.position = Position(
                        parent_actor.position().0
                            + glam::Vec3A::new(
                                distance * rotation.sin(),
                                0.0,
                                distance * rotation.cos(),
                            ),
                    );
                    npc.common.rotation = rotation;
                }
                npc.common.handler_id = director_id;
                npc.common.object_kind = ObjectKind::BattleNpc(BattleNpcSubKind::Part);
                npc.common.pet_id = parent.0;
                {
                    let config = get_config();
                    let mut game_data = game_data.lock();
                    instance.insert_npc(*actor_id, npc, &config, &mut game_data);
                }
                instance
                    .attached_npcs
                    .insert(*actor_id, (parent, *distance));
            }
            LuaDirectorTask::AttachBattleNpc { who, to, distance } => {
                let (Some(child), Some(parent)) =
                    (resolve_bnpc(instance, *who), resolve_bnpc(instance, *to))
                else {
                    tracing::warn!("Failed to find bnpc {who} or {to} to attach!");
                    continue;
                };
                instance.attached_npcs.insert(child, (parent, *distance));
                keep_attached(&network, instance);
            }
            LuaDirectorTask::BossFell { index } => {
                network.lock().send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::DutyBossFell(instance.content_id, *index),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::SetBGM { id } => {
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(
                    ActorControlSelf {
                        category: ActorControlCategory::DirectorEvent {
                            handler_id: director_id,
                            event: DirectorEvent::ContentDirector(ContentDirectorEvent::SetBGM {
                                bgm: *id,
                            }),
                        },
                    },
                ));

                let mut network = network.lock();
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, ObjectId::default()), // TODO: how do we just send it from the player?
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::SealBossWall {
                actor_id,
                id,
                place_name,
                time_until,
            } => {
                instance.insert_task(
                    ClientId::default(),
                    *actor_id,
                    Duration::from_secs(*time_until as u64),
                    QueuedTaskData::SealBossWall {
                        id: *id,
                        place_name: *place_name,
                    },
                );
            }
            LuaDirectorTask::SpawnBoss {
                bnpc_id,
                wall_id,
                line_id,
                place_name,
                arena,
                floor,
            } => {
                if let Some(mut npc) = instance.zone.get_battle_npc(*bnpc_id) {
                    npc.common.handler_id = director_id;

                    let actor_id = Instance::generate_actor_id();
                    let config = get_config();
                    let mut game_data = game_data.lock();
                    instance.insert_npc(actor_id, npc, &config, &mut game_data);
                    warn_if_no_arena(instance, *arena);
                    bosses.insert(
                        *bnpc_id,
                        DirectorBoss {
                            state: DirectorBossState::Open,
                            actor_id,
                            wall_id: *wall_id,
                            line_id: *line_id,
                            place_name: *place_name,
                            triggers: [0; 8],
                            arena: *arena,
                            floor: *floor,
                        },
                    );
                } else {
                    tracing::warn!("Failed to find bnpc {bnpc_id} for SpawnBoss, it won't spawn!");
                }
            }
            LuaDirectorTask::BossRoom {
                bnpc_id,
                wall_id,
                line_id,
                place_name,
                triggers,
                arena,
                floor,
            } => {
                let mut ids = [0; 8];
                for (slot, id) in ids.iter_mut().zip(triggers) {
                    *slot = *id;
                }
                warn_if_no_arena(instance, *arena);
                bosses.insert(
                    *bnpc_id,
                    DirectorBoss {
                        state: DirectorBossState::Open,
                        actor_id: ObjectId::default(),
                        wall_id: *wall_id,
                        line_id: *line_id,
                        place_name: *place_name,
                        triggers: ids,
                        arena: *arena,
                        floor: *floor,
                    },
                );
            }
            LuaDirectorTask::SetInvulnerable {
                layout_id,
                invulnerable,
            } => {
                let Some(actor_id) = resolve_bnpc(instance, *layout_id) else {
                    tracing::warn!("Failed to find bnpc {layout_id} for SetInvulnerable!");
                    continue;
                };
                if let Some(NetworkedActor::Npc {
                    currently_invulnerable,
                    ..
                }) = instance.find_actor_mut(actor_id)
                {
                    *currently_invulnerable = *invulnerable;
                }
            }
            LuaDirectorTask::TreasureLoot { base_id, openings } => {
                instance.loot_pools.insert(*base_id, openings.clone());
            }
            LuaDirectorTask::TreasurePool { base_id, items } => {
                instance.loot_wiki_pools.insert(*base_id, items.clone());
            }
            LuaDirectorTask::SpawnTreasure { id } => {
                if let Some(mut treasure) = instance.zone.get_treasure(*id) {
                    treasure.handler_id = director_id;
                    // A duty's coffer, closed (retail's: kind 2, event state 1; Bob's Chronofoil capture of Sastasha.)
                    treasure.coffer_kind = TreasureKind::DungeonRaid;
                    treasure.event_state = EventState::OFF;

                    // The client opens it by the ID in its spawn, so that's its actor ID too (they were two random
                    // numbers, and nothing could be opened.)
                    let actor_id = treasure.entity_id;
                    instance.insert_treasure(actor_id, treasure);
                } else {
                    tracing::warn!(
                        "Failed to find treasure {id} for SpawnTreasure, it won't spawn!"
                    );
                }
            }
            LuaDirectorTask::VariantVoteRoute { .. } => {
                // TODO: Restore, this was removed after the refactor
                // let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(
                //     ActorControlSelf {
                //         category: ActorControlCategory::DirectorEvent {
                //             handler_id: director_id,
                //             event: DirectorEvent::VariantVoteRoute {
                //                 votes_needed: 1, // TODO: set to the number of players in the instance
                //                 npc_route: *npc_route,
                //             },
                //         },
                //     },
                // ));
                //
                // let mut network = network.lock();
                // network.send_to_instance(
                //     ObjectId::default(),
                //     instance,
                //     FromServer::PacketSegment(ipc, ObjectId::default()), // TODO: how do we just send it from the player?
                //     DestinationNetwork::ZoneClients,
                // );
            }
            LuaDirectorTask::CompleteQuestBattle {
                sequence,
                stay,
                finish_scene,
                finish_flags,
                variables,
                fanfare,
                quest_log,
                finish_params,
            } => {
                // A duty's clock stops with it (no party wipe after the win.)
                instance.duty_clock = None;
                let quest_id = instance.directors.first().unwrap().quest_battle_quest_id;
                let exit = instance.quest_battle_win_exit;
                let self_network = network.clone();
                let mut network = network.lock();
                // Won: no one fights on through "Duty Complete" and the closing scene.
                crate::server::npc_behavior::end_fight(instance, &mut network);
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::QuestBattleComplete(
                        director_id,
                        quest_id,
                        *sequence,
                        *stay,
                        *finish_scene,
                        *finish_flags,
                        variables.clone(),
                        *fanfare,
                        exit,
                        *quest_log,
                        finish_params.clone(),
                    ),
                    DestinationNetwork::ZoneClients,
                );
                drop(network);
                restore_weather(&self_network, &game_data, instance);
            }
            LuaDirectorTask::EndFight => {
                let mut network = network.lock();
                crate::server::npc_behavior::end_fight(instance, &mut network);
            }
            LuaDirectorTask::PlayScene {
                scene,
                flags,
                params,
                arg,
            } => {
                let mut network = network.lock();
                let message = if params.is_empty() && arg.is_none() {
                    FromServer::PlayDirectorScene(director_id, *scene, *flags)
                } else {
                    FromServer::PlayDirectorSceneWith {
                        handler: director_id,
                        scene: *scene,
                        flags: *flags,
                        flags_high: 0,
                        params: params.clone(),
                        arg: arg.unwrap_or(1),
                    }
                };
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    message,
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::HoldWipe { held } => {
                instance.wipe_held = *held;
                if *held {
                    instance.party_wipe = None;
                }
            }
            LuaDirectorTask::RevivePlayers => {
                let fallen: Vec<ObjectId> = instance
                    .actors
                    .iter()
                    .filter(|(_, actor)| {
                        matches!(actor, NetworkedActor::Player { .. })
                            && actor.get_common_spawn().health_points == 0
                    })
                    .map(|(id, _)| *id)
                    .collect();
                for actor_id in fallen {
                    if let Some(actor) = instance.find_actor_mut(actor_id) {
                        let common = actor.get_common_spawn_mut();
                        common.health_points = common.max_health_points;
                        common.resource_points = common.max_resource_points;
                    }
                    crate::server::actor::update_actor_hp_mp(network.clone(), instance, actor_id);
                    let mut network = network.lock();
                    crate::server::actor::set_character_mode(
                        instance,
                        &mut network,
                        actor_id,
                        kawari::common::CharacterMode::Normal,
                        0,
                        true,
                    );
                    crate::server::action::set_casting(&mut network, actor_id, false);
                }
            }
            LuaDirectorTask::WarpPlayers { position, rotation } => {
                let players: Vec<ObjectId> = instance
                    .actors
                    .iter()
                    .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
                    .map(|(id, _)| *id)
                    .collect();
                let mut network = network.lock();
                for actor_id in players {
                    warp_player_within(instance, &mut network, actor_id, *position, *rotation);
                    // Their party's bots with them, as every character of a party is on retail.
                    crate::server::party_bot::warp_beside(
                        &mut network,
                        instance,
                        actor_id,
                        position.0,
                        *rotation,
                    );
                }
            }
            LuaDirectorTask::LeaveQuestBattle => {
                {
                    let mut network = network.lock();
                    network.send_to_instance(
                        ObjectId::default(),
                        instance,
                        FromServer::LeaveQuestBattle(director_id),
                        DestinationNetwork::ZoneClients,
                    );
                }
                restore_weather(&network, &game_data, instance);
            }
            LuaDirectorTask::UseAction {
                layout_id,
                action_id,
                target,
            } => {
                let Some(actor_id) = resolve_bnpc(instance, *layout_id) else {
                    tracing::warn!("Failed to find bnpc {layout_id} for UseAction!");
                    continue;
                };
                let target_id = match target {
                    Some(target) => resolve_bnpc(instance, *target),
                    None => instance
                        .actors
                        .iter()
                        .find(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
                        .map(|(id, _)| *id),
                };
                let Some(target_id) = target_id else {
                    continue;
                };
                crate::server::npc_behavior::npc_use_action(
                    &network, &game_data, instance, actor_id, *action_id, target_id,
                );
            }
            LuaDirectorTask::Say { .. } | LuaDirectorTask::SayBattleTalk { .. } => {
                let (layout_id, name_override) = match task {
                    LuaDirectorTask::Say { layout_id, .. } => (*layout_id, None),
                    LuaDirectorTask::SayBattleTalk {
                        layout_id, name_id, ..
                    } => (*layout_id, *name_id),
                    _ => unreachable!(),
                };
                // Someone who isn't around (e.g. the golem once it's gone) still gets their line said.
                let actor_id = instance
                    .find_npc(layout_id)
                    .map(|(actor_id, _)| actor_id)
                    .unwrap_or_default();
                let name_id = name_override.unwrap_or_else(|| {
                    instance
                        .find_actor(actor_id)
                        .map(|actor| actor.get_common_spawn().name_id)
                        .unwrap_or_default()
                });
                let quest_id = instance
                    .directors
                    .first()
                    .map(|director| director.quest_battle_quest_id)
                    .unwrap_or_default();
                let (name, text) = {
                    let mut game_data = game_data.lock();
                    let text = match task {
                        LuaDirectorTask::Say { key, .. } => game_data.get_quest_text(key),
                        LuaDirectorTask::SayBattleTalk { number, .. } => game_data
                            .get_quest_battle_talk(quest_id)
                            .get(number.saturating_sub(1))
                            .map(|(_, text)| text.clone()),
                        _ => unreachable!(),
                    };
                    // BNpcName 0 is a speaker whose name isn't given yet, shown as "???" like on retail.
                    let name = if name_id == 0 {
                        Some("???".to_string())
                    } else {
                        game_data.get_bnpc_name(name_id)
                    };
                    (name, text)
                };
                let Some(text) = text else {
                    tracing::warn!("Couldn't find the quest text for {task:?}!");
                    continue;
                };

                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ChatMessage(ChatMessage {
                    sender_actor_id: actor_id,
                    channel: ChatChannelType::Say,
                    // BNpcName is lower case ("short-tempered thaumaturge"); retail shows "Short-tempered Thaumaturge".
                    sender_name: capitalize_words(&name.unwrap_or_default()),
                    message: text,
                    ..Default::default()
                }));
                let mut network = network.lock();
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, actor_id),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::BattleTalk {
                layout_id,
                name_id,
                text_id,
                icon,
                duration_ms,
                kind,
                style,
            } => {
                let actor_id = resolve_bnpc(instance, *layout_id).unwrap_or_default();
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::DirectorPopupMessage {
                    actor_id: ObjectTypeId {
                        object_id: actor_id,
                        object_type: ObjectTypeKind::None,
                    },
                    handler_id: director_id,
                    npc_name: *name_id,
                    text_data_id: *text_id,
                    duration_msecs: *duration_ms,
                    icon: *icon,
                    kind: *kind,
                    style: *style,
                    params_count: 0,
                    param1: 0,
                    param2: 0,
                });
                let mut network = network.lock();
                // Retail's comes from the player, not the speaker (the segment's source was the player's own actor
                // in all 89 battle talks of Bob's Chronofoil captures of 2026-11-16 and 17; the speaker is only in
                // the packet.) Kawari sent it from the speaker until 2026-11-17.
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, BATTLE_TALK_SOURCE),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::PlayActionTimeline {
                layout_id,
                timeline_id,
            } => {
                let Some(actor_id) = resolve_bnpc(instance, *layout_id) else {
                    continue;
                };
                let mut network = network.lock();
                network.send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::PlayActionTimeline {
                        timeline_id: *timeline_id,
                    },
                );
            }
            LuaDirectorTask::PlayTogether { played } => {
                let mut actors = [ObjectId::default(); 10];
                let mut timelines = [0; 10];
                let there = played.iter().filter_map(|(who, timeline)| {
                    Some((resolve_bnpc(instance, *who)?, *timeline as u16))
                });
                for (slot, (actor, timeline)) in there.enumerate() {
                    actors[slot] = actor;
                    timelines[slot] = timeline;
                }
                if !actors[0].is_valid() {
                    continue;
                }
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActionTimelineSync {
                    actors,
                    timelines,
                });
                network.lock().send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, actors[0]),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::PartyNpcYell {
                role,
                npc_yell_id,
                delay,
                otherwise,
            } => {
                crate::server::party_npc::queue_yell(
                    instance,
                    role,
                    *npc_yell_id,
                    *delay,
                    otherwise.clone(),
                );
            }
            LuaDirectorTask::Yell {
                layout_id,
                npc_yell_id,
            } => {
                let Some(actor_id) = resolve_bnpc(instance, *layout_id) else {
                    continue;
                };
                let name_id = game_data
                    .lock()
                    .get_npc_yell_name_id(*npc_yell_id)
                    .unwrap_or_default();
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::NpcYell {
                    object_id: ObjectTypeId {
                        object_id: actor_id,
                        object_type: ObjectTypeKind::None,
                    },
                    name_id,
                    npc_yell_id: *npc_yell_id,
                    param1: 0,
                    param2: 0,
                    param3: 0,
                    param4: 0,
                });
                let mut network = network.lock();
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, actor_id),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::SetSequence { sequence } => {
                let vars = if let Some(director) = instance.directors.first_mut() {
                    director.flag = *sequence;
                    director.build_var_segment()
                } else {
                    continue;
                };

                let mut network = network.lock();
                // Only to those whose client has asked for them (`Instance::vars_ready`.)
                for id in instance.vars_ready() {
                    let Some((handle, _)) = network.get_by_actor_mut(id) else {
                        continue;
                    };
                    let _ = handle.send(FromServer::PacketSegment(vars.clone(), id));
                }
            }
            LuaDirectorTask::FailQuestBattle => {
                {
                    let mut network = network.lock();
                    network.send_to_instance(
                        ObjectId::default(),
                        instance,
                        FromServer::QuestBattleFailed,
                        DestinationNetwork::ZoneClients,
                    );
                }
                restore_weather(&network, &game_data, instance);
            }
            LuaDirectorTask::SetNotice { layout_id, notices } => {
                if *notices {
                    instance.unaware_npcs.remove(layout_id);
                } else {
                    instance.unaware_npcs.insert(*layout_id);
                }
            }
            LuaDirectorTask::KeepInRoom {
                layouts,
                middle,
                radius,
            } => {
                let members: std::collections::HashSet<u32> = layouts.iter().copied().collect();
                instance
                    .rooms
                    .retain(|room| room.members.is_disjoint(&members));
                instance.rooms.push(crate::server::instance::Room {
                    middle: *middle,
                    radius: *radius,
                    members,
                });
            }
            LuaDirectorTask::SetAttackRange { layout_id, yalms } => {
                let Some(actor_id) = resolve_bnpc(instance, *layout_id) else {
                    tracing::warn!("Failed to find bnpc {layout_id} for SetAttackRange!");
                    continue;
                };
                if let Some(NetworkedActor::Npc { timeline, .. }) =
                    instance.find_actor_mut(actor_id)
                {
                    timeline.attack_range = yalms.max(0.5);
                }
            }
            LuaDirectorTask::KeepNear {
                layout_id,
                anchors,
                yalms,
            } => {
                let player = instance
                    .actors
                    .iter()
                    .find(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
                    .map(|(id, _)| *id);
                let anchor_ids: Vec<ObjectId> = anchors
                    .iter()
                    .filter_map(|anchor| match anchor {
                        Some(anchor) => resolve_bnpc(instance, *anchor),
                        None => player,
                    })
                    .collect();
                let Some(actor_id) = resolve_bnpc(instance, *layout_id) else {
                    tracing::warn!("Failed to find bnpc {layout_id} for KeepNear!");
                    continue;
                };
                if let Some(NetworkedActor::Npc { placement, .. }) =
                    instance.find_actor_mut(actor_id)
                {
                    match yalms {
                        Some(yalms) if !anchor_ids.is_empty() => {
                            placement.anchors = anchor_ids;
                            placement.within = *yalms;
                        }
                        _ => placement.anchors.clear(),
                    }
                }
            }
            LuaDirectorTask::StandBehind {
                layout_id,
                tank,
                yalms,
            } => {
                let tank_id = resolve_bnpc(instance, *tank);
                let Some(actor_id) = resolve_bnpc(instance, *layout_id) else {
                    tracing::warn!("Failed to find bnpc {layout_id} for StandBehind!");
                    continue;
                };
                if let Some(NetworkedActor::Npc { placement, .. }) =
                    instance.find_actor_mut(actor_id)
                {
                    placement.behind = tank_id.zip(*yalms);
                }
            }
            LuaDirectorTask::SetHate {
                layout_id,
                target,
                amount,
            } => {
                let player = instance
                    .actors
                    .iter()
                    .find(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
                    .map(|(id, _)| *id);
                // One it was set on that's gone (the Howling Eye's monolith a razor plume was sent at, broken
                // already: Bob's bundle 20261111-112150) leaves it on the player. Anyone by actor ID, a player too
                // (Thornmarch (Hard)'s moogles go for whoever of the party is nearest, `goFor`: until 2026-12-04 a
                // player's ID wasn't looked up, and it fell on whichever player came first.)
                let target_id = match target {
                    Some(target) => actor_or_bnpc(instance, *target).or(player),
                    None => player,
                };
                let Some(target_id) = target_id else {
                    tracing::warn!(
                        "Failed to find {target:?} for SetHate, {layout_id} won't attack!"
                    );
                    continue;
                };
                // An actor ID (from `spawn_bnpc`, for one of several sharing a layout ID) or a layout ID.
                let Some(actor_id) = resolve_bnpc(instance, *layout_id) else {
                    tracing::warn!("Failed to find bnpc {layout_id} for SetHate!");
                    continue;
                };

                // Picked up on the next NPC tick, the same way as being attacked.
                if let Some(actor) = instance.find_actor_mut(actor_id) {
                    actor.add_enmity(target_id, *amount);
                }
            }
            LuaDirectorTask::SetStart { position, rotation } => {
                instance.quest_battle_start = Some((*position, *rotation));
            }
            LuaDirectorTask::StopCast { npc, message } => {
                if let Some(actor_id) = resolve_bnpc(instance, *npc) {
                    crate::server::action::cut_cast_short(
                        network.clone(),
                        instance,
                        actor_id,
                        *message,
                    );
                }
            }
            LuaDirectorTask::PlayCutscene {
                cutscene_id,
                params,
            } => {
                instance.cutscene_watchers = instance
                    .actors
                    .iter()
                    .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
                    .map(|(id, _)| *id)
                    .collect();
                let mut network = network.lock();
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PlayDirectorCutscene(*cutscene_id, director_id, params.clone()),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::UpdateShortcut { poprange_id } => {
                let director = instance.directors.first_mut().unwrap();
                director.shortcut_poprange_id = Some(*poprange_id);
                director.shortcut_spot = None;
            }
            LuaDirectorTask::MountPlayer { actor_id, mount } => {
                let mut network = network.lock();
                network.send_to_by_actor_id(
                    *actor_id,
                    FromServer::MountByEvent(*mount),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::UpdateShortcutSpot { position, rotation } => {
                let director = instance.directors.first_mut().unwrap();
                director.shortcut_spot = Some((*position, *rotation));
                director.shortcut_poprange_id = None;
            }
            LuaDirectorTask::UseShortcut {
                actor_id,
                pop_range_id,
            } => {
                let id = match instance
                    .directors
                    .first()
                    .and_then(|director| director.shortcut_goes(*pop_range_id))
                {
                    Some(ShortcutTo::PopRange(id)) => id,
                    Some(ShortcutTo::Spot(position, rotation)) => {
                        let mut network = network.lock();
                        warp_player_within(instance, &mut network, *actor_id, position, rotation);
                        continue;
                    }
                    None => {
                        tracing::warn!(
                            "The shortcut was used before the director pointed it anywhere!"
                        );
                        continue;
                    }
                };
                instance.insert_task(
                    ClientId::default(),
                    *actor_id,
                    Duration::from_secs(0),
                    QueuedTaskData::WarpToPopRange {
                        zone_id: instance.zone.id,
                        id,
                    },
                );
            }
            LuaDirectorTask::CompleteDuty => {
                // The clock stops: no more time-left re-sends.
                instance.duty_clock = None;
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(
                    ActorControlSelf {
                        category: ActorControlCategory::DirectorEvent {
                            handler_id: director_id,
                            event: DirectorEvent::ContentDirector(
                                ContentDirectorEvent::InstanceContent(
                                    InstanceContentDirectorEvent::DutyCompleted {
                                        arg1: 0,
                                        arg2: 0,
                                        arg3: 0,
                                        arg4: 0,
                                    },
                                ),
                            ),
                        },
                    },
                ));

                let mut network = network.lock();
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, ObjectId::default()), // TODO: how do we just send it from the player?
                    DestinationNetwork::ZoneClients,
                );
                // Its time flags are cleared with it, both whether set or not (`DUTY_FLAG_TIMES`.)
                if director_id.handler_type() == HandlerType::InstanceContent {
                    let players = instance_players(instance);
                    for index in 0..DUTY_FLAG_TIMES.len() as u32 {
                        send_duty_flag(&mut network, instance, &players, index, false);
                    }
                    instance.duty_flags = 0;
                }
                // Coffers' items still to be rolled for are decided now (retail did it as the duty ended.)
                crate::server::loot::decide_all(&mut network, instance);

                // Retail took the Duty Support members away as the duty was cleared (`party_npc::dismiss`.)
                crate::server::party_npc::dismiss(&mut network, instance);

                // Their quests hear of it as they leave (quest 245 moves on then on retail).
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::DutyCleared(instance.content_id, !instance.newcomers.is_empty()),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::MapEffect {
                index,
                timeline_id,
                state,
            } => {
                take_down_barrier(&game_data, instance, *index, *timeline_id, *state as u32);
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::DirectorMapEffect {
                    handler_id: director_id,
                    state: *state,
                    timeline_id: *timeline_id as u16,
                    index: *index as u8,
                });

                let mut network = network.lock();
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, ObjectId::default()), // TODO: how do we just send it from the player?
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::MapEffectAt {
                layout_id,
                timeline_id,
                state,
                otherwise,
            } => {
                let index = game_data
                    .lock()
                    .get_map_effects(instance.content_id as u32)
                    .and_then(|ids| ids.iter().position(|id| *id as u32 == *layout_id))
                    .map(|index| index as u32)
                    .or(*otherwise);
                let Some(index) = index else {
                    tracing::warn!("No map effect for layout {layout_id} in this duty!");
                    continue;
                };
                take_down_barrier(&game_data, instance, index, *timeline_id, *state as u32);
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::DirectorMapEffect {
                    handler_id: director_id,
                    state: *state,
                    timeline_id: *timeline_id as u16,
                    index: index as u8,
                });
                network.lock().send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, ObjectId::default()),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::Later { at, task } => {
                instance.later_director_tasks.push((*at, (**task).clone()));
            }
            LuaDirectorTask::WarpBattleNpc { who, position, .. }
            | LuaDirectorTask::JumpBattleNpc { who, position, .. }
            | LuaDirectorTask::MoveBattleNpc { who, position, .. } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to move!");
                    continue;
                };
                let rotation = &match task {
                    LuaDirectorTask::WarpBattleNpc { rotation, .. } => {
                        rotation.unwrap_or_else(|| {
                            instance
                                .find_actor(actor_id)
                                .map(|actor| actor.rotation())
                                .unwrap_or(0.0)
                        })
                    }
                    LuaDirectorTask::MoveBattleNpc { rotation, .. } => *rotation,
                    LuaDirectorTask::JumpBattleNpc {
                        rotation,
                        keep_facing,
                        ..
                    } => {
                        rotation.unwrap_or_else(|| {
                            // The way it leapt.
                            let from = instance
                                .find_actor(actor_id)
                                .map(|actor| actor.position().0)
                                .unwrap_or(position.0);
                            if *keep_facing || (position.0 - from).length() < 0.05 {
                                instance
                                    .find_actor(actor_id)
                                    .map(|actor| actor.rotation())
                                    .unwrap_or(0.0)
                            } else {
                                f32::atan2(position.0.x - from.x, position.0.z - from.z)
                            }
                        })
                    }
                    _ => unreachable!(),
                };
                if let Some(NetworkedActor::Npc {
                    spawn,
                    navmesh_path,
                    navmesh_path_lerp,
                    last_position,
                    ..
                }) = instance.find_actor_mut(actor_id)
                {
                    spawn.common.position = *position;
                    spawn.common.rotation = *rotation;
                    navmesh_path.clear();
                    *navmesh_path_lerp = 0.0;
                    *last_position = Some(position.0);
                }
                instance
                    .turned_by_director
                    .insert(actor_id, std::time::Instant::now());
                let mut network = network.lock();
                if matches!(task, LuaDirectorTask::WarpBattleNpc { .. }) {
                    let ipc =
                        ServerZoneIpcSegment::new(ServerZoneIpcData::ActorSetPos(ActorSetPos {
                            position: *position,
                            rotation: *rotation,
                            // (Every one of retail's 20,215 from an NPC in the captures at hand on 2026-12-25;
                            // Kawari's were Normal, the kind a player's house door uses.)
                            warp_type: WarpType::None,
                            ..Default::default()
                        }));
                    network.send_to_instance(
                        ObjectId::default(),
                        instance,
                        FromServer::PacketSegment(ipc, actor_id),
                        DestinationNetwork::ZoneClients,
                    );
                } else {
                    if matches!(task, LuaDirectorTask::JumpBattleNpc { .. }) {
                        network.send_ac_in_range_instance(
                            instance,
                            actor_id,
                            ActorControlCategory::SnapNextMove,
                        );
                    }
                    network.send_in_range_instance(
                        actor_id,
                        instance,
                        FromServer::ActorMove(
                            actor_id,
                            *position,
                            *rotation,
                            kawari::common::MoveAnimationType::empty(),
                            kawari::common::MoveAnimationState::None,
                            kawari::common::JumpState::NoneOrFalling,
                            Some(match task {
                                LuaDirectorTask::MoveBattleNpc {
                                    speed: Some(speed), ..
                                }
                                | LuaDirectorTask::JumpBattleNpc {
                                    speed: Some(speed), ..
                                } => *speed,
                                _ => JUMP_MOVE_SPEED,
                            }),
                        ),
                        DestinationNetwork::ZoneClients,
                    );
                }
            }
            LuaDirectorTask::PartySpots {
                action,
                caster,
                spots,
                react,
                inside,
            } => {
                let entry = crate::server::dodge::AuthoredSpots {
                    action: *action,
                    caster: caster.map(|(x, z)| glam::Vec2::new(x, z)),
                    spots: spots.clone(),
                    react: *react,
                    inside: *inside,
                };
                // Set again (a script's setup run twice): the same action from the same place takes the new spots.
                instance
                    .party_spots
                    .retain(|old| !(old.action == entry.action && old.caster == entry.caster));
                instance.party_spots.push(entry);
            }
            LuaDirectorTask::PartyPositions {
                spots,
                seconds,
                everyone,
            } => {
                let now = std::time::Instant::now();
                instance.party_cue = spots.clone().map(|spots| crate::server::dodge::PartyCue {
                    spots,
                    from: now,
                    until: now + Duration::from_secs_f32(seconds.max(0.0)),
                    react: crate::server::dodge::AUTHORED_REACTION_SECONDS,
                    everyone: *everyone,
                });
            }
            LuaDirectorTask::MemberPosition {
                member,
                at,
                seconds,
            } => {
                instance.member_cues.remove(member);
                if let Some((x, z)) = at {
                    instance.member_cues.insert(
                        *member,
                        crate::server::dodge::MemberCue {
                            at: glam::Vec2::new(*x, *z),
                            until: std::time::Instant::now()
                                + Duration::from_secs_f32(seconds.max(0.0)),
                        },
                    );
                }
            }
            LuaDirectorTask::Floor { brink } => {
                crate::server::brink::set(instance, *brink, std::time::Instant::now());
            }
            LuaDirectorTask::Hazard {
                key,
                circle,
                seconds,
            } => {
                let now = std::time::Instant::now();
                instance
                    .hazards
                    .retain(|hazard| hazard.key != *key && hazard.until > now);
                if let Some((centre, radius)) = circle {
                    instance.hazards.push(crate::server::dodge::Hazard {
                        key: *key,
                        centre: *centre,
                        radius: *radius,
                        until: now + Duration::from_secs_f32(seconds.max(0.0)),
                    });
                }
            }
            LuaDirectorTask::SweepBattleNpc {
                who,
                to,
                speed,
                delay,
                helper,
                action,
                every,
                cast_after,
                walking,
                via,
                falls,
            } => {
                let Some(walker) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to sweep!");
                    continue;
                };
                // A dead one isn't swept (a route's later leg, queued before it fell: `Battle:walk`.)
                if instance.find_actor(walker).is_some_and(|actor| {
                    actor.get_common_spawn().mode == kawari::common::CharacterMode::Dead
                }) {
                    continue;
                }
                let helper = match helper {
                    Some(helper) => {
                        let found = resolve_bnpc(instance, *helper);
                        if found.is_none() {
                            tracing::warn!("Failed to find bnpc {helper} to sweep with {who}!");
                        }
                        found
                    }
                    None => None,
                };
                let from = instance
                    .find_actor(walker)
                    .map(|actor| actor.position().0)
                    .unwrap_or(to.0);
                let radius = if *action != 0 {
                    game_data
                        .lock()
                        .get_action_info(*action)
                        .map(|info| info.effect_range as f32)
                        .unwrap_or(0.0)
                } else {
                    0.0
                };
                let now = std::time::Instant::now();
                let casts_from =
                    now + Duration::from_secs_f32(cast_after.unwrap_or(*delay).max(0.0));
                // A new sweep for the same walker replaces its old one.
                instance.sweeps.retain(|sweep| sweep.walker != walker);
                instance.sweeps.push(crate::server::sweep::Sweep {
                    walker,
                    from,
                    via: via.iter().map(|point| point.0).collect(),
                    to: to.0,
                    falls: falls.clone(),
                    speed: *speed,
                    sets_off: now + Duration::from_secs_f32(delay.max(0.0)),
                    helper,
                    action: *action,
                    every: Duration::from_secs_f32(every.max(0.1)),
                    casts_from,
                    next_cast: casts_from,
                    radius,
                    moving: false,
                    walking: *walking,
                });
            }
            LuaDirectorTask::SetModelScale {
                who,
                model_scale_id,
            } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} for SetModelScale!");
                    continue;
                };
                if let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor_mut(actor_id) {
                    spawn.common.model_scale_id = *model_scale_id as u8;
                }
                network.lock().send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::SetModelScale {
                        model_scale_id: *model_scale_id,
                    },
                );
            }
            LuaDirectorTask::FadeOutBattleNpc { who } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to fade out!");
                    continue;
                };
                network.lock().send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::FadeOut {
                        actor: actor_id,
                        kind: 1,
                        unk: 0,
                        time: 100,
                    },
                );
            }
            LuaDirectorTask::SetTargetable {
                who,
                targetable,
                quiet,
            } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} for SetTargetable!");
                    continue;
                };
                if *targetable {
                    instance.untargetable_npcs.remove(&actor_id);
                } else {
                    instance.untargetable_npcs.insert(actor_id);
                }
                if *quiet {
                    continue;
                }
                network.lock().send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::SetTargetable {
                        targetable: *targetable,
                    },
                );
            }
            LuaDirectorTask::BattleNpcControl {
                who,
                category,
                params,
            } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} for BattleNpcControl!");
                    continue;
                };
                network.lock().send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::Unknown {
                        category: *category,
                        param1: params[0],
                        param2: params[1],
                        param3: params[2],
                        param4: params[3],
                        param5: 0,
                    },
                );
            }
            LuaDirectorTask::DismountBattleNpc { who } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to dismount!");
                    continue;
                };
                let Some(actor) = instance.find_actor_mut(actor_id) else {
                    continue;
                };
                let common = actor.get_common_spawn_mut();
                common.current_mount = 0;
                let (unk1, unk2, unk3) =
                    kawari::common::dismount_landing(&common.position, common.rotation);
                network.lock().send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::PlayDismountAnimation { unk1, unk2, unk3 },
                );
            }
            LuaDirectorTask::ControlSelf { category, params } => {
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(
                    ActorControlSelf {
                        category: ActorControlCategory::Unknown {
                            category: *category,
                            param1: params[0],
                            param2: params[1],
                            param3: params[2],
                            param4: params[3],
                            param5: params[4],
                        },
                    },
                ));
                let mut network = network.lock();
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, ObjectId::default()),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::WalkIn { actor_id, event } => {
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::WalkInEvent(*event));
                network.lock().send_to_by_actor_id(
                    *actor_id,
                    FromServer::PacketSegment(ipc, *actor_id),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::Command { id, args } => {
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(
                    ActorControlSelf {
                        category: ActorControlCategory::DirectorEvent {
                            handler_id: director_id,
                            event: DirectorEvent::Raw {
                                id: *id,
                                args: *args,
                            },
                        },
                    },
                ));
                let mut network = network.lock();
                network.send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, ObjectId::default()),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::ActionToll {
                who,
                status,
                amount,
            } => {
                let actor_id = match instance.find_actor(ObjectId(*who)) {
                    Some(_) => ObjectId(*who),
                    None => resolve_bnpc(instance, *who).unwrap_or(ObjectId(*who)),
                };
                if *amount == 0 {
                    instance.action_tolls.remove(&(actor_id, *status));
                } else {
                    instance.action_tolls.insert((actor_id, *status), *amount);
                }
            }
            LuaDirectorTask::HitEnds { status, actions } => {
                for statuses in instance.hit_ends.values_mut() {
                    statuses.retain(|one| one != status);
                }
                instance.hit_ends.retain(|_, statuses| !statuses.is_empty());
                for action in actions {
                    instance.hit_ends.entry(*action).or_default().push(*status);
                }
            }
            LuaDirectorTask::SetHealthFloor { who, health } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} for SetHealthFloor!");
                    continue;
                };
                if *health == 0 {
                    instance.health_floors.remove(&actor_id);
                } else {
                    instance.health_floors.insert(actor_id, *health);
                }
                instance.floors_reached.remove(&actor_id);
            }
            LuaDirectorTask::SetHealth { who, health } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} for SetHealth!");
                    continue;
                };
                if let Some(actor) = instance.find_actor_mut(actor_id) {
                    let common = actor.get_common_spawn_mut();
                    common.health_points = health
                        .unwrap_or(common.max_health_points)
                        .min(common.max_health_points);
                }
                crate::server::actor::update_actor_hp_mp(network.clone(), instance, actor_id);
            }
            LuaDirectorTask::KillBattleNpc { who } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} for KillBattleNpc!");
                    continue;
                };
                let alive = instance.find_actor_mut(actor_id).is_some_and(|actor| {
                    let common = actor.get_common_spawn_mut();
                    let alive = common.health_points > 0;
                    common.health_points = 0;
                    alive
                });
                if alive {
                    crate::server::actor::kill_actor(network.clone(), instance, actor_id);
                }
            }
            LuaDirectorTask::Objective { done, next } => {
                let mut events = vec![ContentDirectorEvent::ObjectiveDone {
                    index: *done,
                    done: 1,
                }];
                if let Some(next) = next {
                    events.push(ContentDirectorEvent::SetObjective {
                        index: *next,
                        unk: 0,
                    });
                }
                let mut network = network.lock();
                for event in events {
                    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(
                        ActorControlSelf {
                            category: ActorControlCategory::DirectorEvent {
                                handler_id: director_id,
                                event: DirectorEvent::ContentDirector(event),
                            },
                        },
                    ));
                    network.send_to_instance(
                        ObjectId::default(),
                        instance,
                        FromServer::PacketSegment(ipc, ObjectId::default()),
                        DestinationNetwork::ZoneClients,
                    );
                }
            }
            LuaDirectorTask::SetWeather { id, fade, forced } => {
                instance.weather_id = *id;
                instance.weather_forced = *forced;
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::WeatherId(WeatherChange {
                    weather_id: *id,
                    disables_override: *forced,
                    fade_length: *fade,
                    ..Default::default()
                }));
                network.lock().send_to_instance(
                    ObjectId::default(),
                    instance,
                    FromServer::PacketSegment(ipc, ObjectId::default()),
                    DestinationNetwork::ZoneClients,
                );
            }
            // Expanded into `ShowEObj`s above.
            LuaDirectorTask::ShowExits | LuaDirectorTask::ShowShortcuts => {}
            LuaDirectorTask::RetreatBattleNpc { who, to } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to send back!");
                    continue;
                };
                let cancelled = instance.cancel_actor_casts(actor_id);
                if let Some(NetworkedActor::Npc {
                    spawn,
                    state,
                    enmity,
                    navmesh_target,
                    navmesh_path,
                    navmesh_path_lerp,
                    last_position,
                    returning_home,
                    home,
                    cast,
                    ..
                }) = instance.find_actor_mut(actor_id)
                {
                    if *state == crate::server::NpcState::Dead {
                        continue;
                    }
                    if let Some(to) = to {
                        *home = *to;
                    }
                    enmity.clear();
                    *state = crate::server::NpcState::natural_state_of(spawn);
                    *navmesh_target = Some(crate::server::actor::NpcTarget::Position(*home));
                    navmesh_path.clear();
                    *navmesh_path_lerp = 0.0;
                    *last_position = Some(spawn.common.position.0);
                    *returning_home = true;
                    *cast = None;
                    spawn.common.target_id = ObjectTypeId::default();
                }
                let mut network = network.lock();
                for action_id in cancelled {
                    network.send_ac_in_range_inclusive_instance(
                        instance,
                        actor_id,
                        ActorControlCategory::CancelCast {
                            unk1: RETREAT_CANCEL,
                            unk2: 1,
                            action_id,
                            unk3: 0,
                        },
                    );
                }
                network.send_in_range_instance(
                    actor_id,
                    instance,
                    FromServer::ActorControlTarget(
                        actor_id,
                        ObjectTypeId::default(),
                        ActorControlCategory::SetTarget,
                    ),
                    DestinationNetwork::ZoneClients,
                );
            }
            LuaDirectorTask::ReleaseBattleNpc { who } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    continue;
                };
                network.lock().send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::SetCompanionOwnerId {
                        new_id: ObjectId(0xE000_0000),
                    },
                );
            }
            LuaDirectorTask::RootBattleNpc { who, seconds } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to keep where it stands!");
                    continue;
                };
                instance.rooted_npcs.insert(
                    actor_id,
                    Instant::now() + Duration::from_secs_f32(seconds.max(0.0)),
                );
            }
            LuaDirectorTask::GuardFront { who, degrees } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to guard its front!");
                    continue;
                };
                match degrees.filter(|degrees| *degrees > 0.0) {
                    Some(degrees) => {
                        instance.front_guards.insert(actor_id, degrees.to_radians());
                    }
                    None => {
                        instance.front_guards.remove(&actor_id);
                    }
                }
            }
            LuaDirectorTask::AimAction {
                who,
                action,
                position,
            } => {
                let Some(actor_id) = actor_or_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to aim its action {action}!");
                    continue;
                };
                instance.action_aims.insert((actor_id, *action), position.0);
            }
            LuaDirectorTask::BusyBattleNpc { who, seconds } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to keep busy!");
                    continue;
                };
                instance.busy_npcs.insert(
                    actor_id,
                    Instant::now() + Duration::from_secs_f32(seconds.max(0.0)),
                );
            }
            LuaDirectorTask::JoinFight { who, with } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to join a fight!");
                    continue;
                };
                let enmity = fight_enmity_of(instance, *with);
                if enmity.is_empty() {
                    tracing::warn!(
                        "Nobody for bnpc {who} to fight (as {with} isn't fighting, nor is a player here)"
                    );
                    continue;
                }
                // Picked up on the next NPC tick, as being attacked is: it goes for the top of it.
                if let Some(actor) = instance.find_actor_mut(actor_id) {
                    for (target_id, amount) in enmity {
                        actor.add_enmity(target_id, amount);
                    }
                }
            }
            LuaDirectorTask::ActorControlFrom {
                who,
                category,
                params,
            } => {
                let Some(actor_id) = actor_or_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find {who} for actor_control!");
                    continue;
                };
                network.lock().send_ac_in_range_inclusive_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::Unknown {
                        category: *category,
                        param1: params[0],
                        param2: params[1],
                        param3: params[2],
                        param4: params[3],
                        param5: 0,
                    },
                );
            }
            LuaDirectorTask::TossPlayer {
                who,
                to,
                gimmick_jump,
            } => {
                let actor_id = ObjectId(*who);
                let Some(actor) = instance.find_actor_mut(actor_id) else {
                    tracing::warn!("Failed to find {who} for toss_player!");
                    continue;
                };
                // Where they come down is where the server has them (the client's next position says so too.)
                match actor {
                    NetworkedActor::Player { spawn, .. } => spawn.common.position = *to,
                    NetworkedActor::Npc { spawn, .. } => spawn.common.position = *to,
                    _ => {}
                }
                instance.tosses += 1;
                network.lock().send_ac_in_range_inclusive_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::ExecuteGimmickJump {
                        landing_position_x: to.0.x,
                        landing_position_y: to.0.y,
                        landing_position_z: to.0.z,
                        gimmick_jump_type: *gimmick_jump,
                        unk1: instance.tosses,
                    },
                );
            }
            LuaDirectorTask::Launcher { layout, on } => {
                if *on {
                    instance.launchers_off.remove(layout);
                } else {
                    instance.launchers_off.insert(*layout);
                    instance.launchers.remove(layout);
                }
            }
            LuaDirectorTask::ShowAttacks { who, on, shown } => {
                let (Some(actor_id), Some(target_id)) =
                    (resolve_bnpc(instance, *who), resolve_bnpc(instance, *on))
                else {
                    tracing::warn!("Failed to find bnpc {who} or {on} for show_attacks!");
                    continue;
                };
                if *shown {
                    instance.shown_attacks.insert((actor_id, target_id));
                } else {
                    instance.shown_attacks.remove(&(actor_id, target_id));
                }
            }
            LuaDirectorTask::HoldTimeline { who, seconds } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to hold its timeline!");
                    continue;
                };
                hold_timeline_until(
                    &mut instance.timeline_held,
                    actor_id,
                    Instant::now() + Duration::from_secs_f32(seconds.max(0.0)),
                );
            }
            LuaDirectorTask::DelayTimeline { who, seconds } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to delay its timeline!");
                    continue;
                };
                *instance.timeline_stopped.entry(actor_id).or_default() +=
                    crate::server::npc_behavior::in_ticks(*seconds);
            }
            LuaDirectorTask::RestartTimeline { who, anchor, at } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to restart its timeline!");
                    continue;
                };
                if let Some(NetworkedActor::Npc {
                    timeline_anchor,
                    timeline_position,
                    timeline_checked,
                    ..
                }) = instance.find_actor_mut(actor_id)
                {
                    let position =
                        (*at / crate::server::npc_behavior::BEHAVIOR_TICK_SECONDS).round() as i64;
                    *timeline_anchor = Some(*anchor);
                    *timeline_position = position;
                    *timeline_checked = position;
                }
            }
            LuaDirectorTask::EngageBattleNpc { who, target } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to engage!");
                    continue;
                };
                let target_id = target.and_then(|target| actor_or_bnpc(instance, target));
                engage_npc(&mut network.lock(), instance, actor_id, target_id);
            }
            LuaDirectorTask::AimBattleNpc { who, target } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to aim!");
                    continue;
                };
                // (A player by their actor ID too: retail's four of base 14697 in The Ultimate Weapon's last battle
                // took the player as their target as they came out.)
                let target_id = target.and_then(|target| actor_or_bnpc(instance, target));
                aim_npc(&mut network.lock(), instance, actor_id, target_id);
            }
            LuaDirectorTask::HoldAttacks { who, held } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to hold its attacks!");
                    continue;
                };
                if *held {
                    instance.attacks_held.insert(actor_id);
                } else {
                    instance.attacks_held.remove(&actor_id);
                }
            }
            LuaDirectorTask::LieFallen { who, lies } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} for LieFallen!");
                    continue;
                };
                if *lies {
                    instance.lies_fallen.insert(actor_id);
                } else {
                    instance.lies_fallen.remove(&actor_id);
                }
            }
            LuaDirectorTask::RaiseBattleNpc { who } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to raise!");
                    continue;
                };
                crate::server::actor::raise_npc(network.clone(), instance, actor_id);
            }
            LuaDirectorTask::HoldBattleNpc { who, held } => {
                let Some(actor_id) = resolve_bnpc(instance, *who) else {
                    tracing::warn!("Failed to find bnpc {who} to hold!");
                    continue;
                };
                if *held {
                    instance.held_npcs.insert(actor_id);
                } else {
                    instance.held_npcs.remove(&actor_id);
                }
            }
            LuaDirectorTask::AutoAttackIn { who, seconds } => {
                if let Some(actor_id) = actor_or_bnpc(instance, *who) {
                    let due = std::time::Instant::now() + Duration::from_secs_f32(seconds.max(0.0));
                    crate::server::npc_behavior::set_auto_attack_due(instance, actor_id, due);
                }
            }
            LuaDirectorTask::ActorUseAction {
                actor_id,
                action_id,
                target,
            } => {
                // An actor ID, or a layout ID (a boss named by its layout: the Praetorium's last boss's 28496, 28497,
                // 28499 and 28500 were never used, so its second part never ended, Bob's mark of 2026-11-26.)
                let who = *actor_id;
                let Some(actor_id) = actor_or_bnpc(instance, who) else {
                    tracing::warn!("Failed to find actor {who} for ActorUseAction!");
                    continue;
                };
                let target_id = target.map(ObjectId).unwrap_or(actor_id);
                crate::server::npc_behavior::npc_use_action(
                    &network, &game_data, instance, actor_id, *action_id, target_id,
                );
            }
            LuaDirectorTask::AppearBattleNpc {
                layout_id,
                action_timeline,
                delay,
                fade_in,
                targetable,
            } => {
                instance.pending_appearances.push(PendingAppearance {
                    at: std::time::Instant::now() + Duration::from_secs_f32(delay.max(0.0)),
                    layout_id: *layout_id,
                    action_timeline: *action_timeline,
                    actor: None,
                    fade_in: *fade_in,
                    targetable: *targetable,
                    after_shown: Some(Duration::from_secs_f32(delay.max(0.0))),
                });
            }
            LuaDirectorTask::StopsSheltering { npc } => {
                instance.no_shelter.insert(*npc);
            }
            LuaDirectorTask::EObjTimeline { id, states, gone } => {
                let Some(actor_id) = instance.find_object_by_eobj_or_layout_id(*id) else {
                    tracing::warn!("Failed to find eobj {id} for EObjTimeline!");
                    continue;
                };
                let mut layout_id = 0;
                if let Some(NetworkedActor::Object { object, .. }) =
                    instance.find_actor_mut(actor_id)
                {
                    object.args1 = states[0];
                    layout_id = object.layout_id;
                }
                if let Some(gone) = gone {
                    instance.set_gimmick_gone(layout_id, *gone);
                }
                network.lock().send_ac_in_range_instance(
                    instance,
                    actor_id,
                    ActorControlCategory::Unknown {
                        category: SHARED_GROUP_TIMELINE,
                        param1: states[0],
                        param2: states[1],
                        param3: 0,
                        param4: 0,
                        param5: 0,
                    },
                );
            }
            LuaDirectorTask::EObjControl {
                id,
                category,
                params,
                which,
            } => {
                let actor_ids = which.of(instance, *id);
                if actor_ids.is_empty() {
                    tracing::warn!("Failed to find eobj {id} for EObjControl!");
                    continue;
                }
                // Whoever it's spawned for later sees it as it is: retail's SpawnObject for The Crimson Duelist's barrier
                // had the last 409's state (8, open) as its `args1` when the player came back in range of it, 184 and
                // 210 s after (Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
                if *category == EOBJ_SHARED_GROUP_STATE {
                    for actor_id in &actor_ids {
                        if let Some(NetworkedActor::Object { object, .. }) =
                            instance.actors.get_mut(actor_id)
                        {
                            object.args1 = params[0];
                        }
                    }
                }
                let mut network = network.lock();
                for actor_id in actor_ids {
                    network.send_ac_in_range_instance(
                        instance,
                        actor_id,
                        ActorControlCategory::Unknown {
                            category: *category,
                            param1: params[0],
                            param2: params[1],
                            param3: params[2],
                            param4: params[3],
                            param5: 0,
                        },
                    );
                }
            }
        }
    }

    if let Some(director) = &mut instance.directors.first_mut() {
        director.tasks.drain(..taken.min(director.tasks.len()));
        director.bosses = bosses;
    }
}

/// Process director-related messages.
/// The status retail gives a player for their role as a quest battle begins (with the director's scene 60000, in
/// StatusEffectList alone, from no one, with no end): tanks 1264, healers 1041, the rest 1265. Seen in every quest
/// battle of Bob's Chronofoil captures (34 of them, Gladiator, Paladin, Conjurer, White Mage and Arcanist, levels 6-45);
/// what the first two do is in `modifiers::DAMAGE_DEALT`. Melee and physical ranged players weren't recorded: they get
/// 1265 as the Arcanist did.
const QUEST_BATTLE_ROLE_STATUSES: [(u8, u16); 2] = [(1, 1264), (4, 1041)];
const QUEST_BATTLE_DPS_STATUS: u16 = 1265;

/// The Echo of a quest battle begun at Very Easy after a loss, and what it does to its player's HP
/// (`modifiers::DAMAGE_DEALT` and `HEALING_DEALT` have the rest.)
pub const QUEST_BATTLE_ECHO: u16 = 239;
pub const QUEST_BATTLE_ECHO_HP: u32 = 2;
/// "The Echo grants you strength beyond your limits!"
const QUEST_BATTLE_ECHO_LOG: u32 = 3212;

/// The Echo as a quest battle begun with it commences, as retail's two came (Bob's Chronofoil capture d1c46dff and
/// Connor's e834e436, quest battle 65 after a loss, with the role status): ActorControl 20 `[239, 0]`, the director's
/// LogMessage 3212, and the player's HP full at its doubled maximum (1962 of 3924, then 3924.)
fn give_quest_battle_echo(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    player: ObjectId,
) {
    if !instance.quest_battle_echo {
        return;
    }
    gain_effect_instance(
        network.clone(),
        ClientId::default(),
        instance,
        player,
        QUEST_BATTLE_ECHO,
        0,
        0.0,
        ObjectId::default(),
        true,
    );
    if let Some(director) = instance.directors.first_mut() {
        director.tasks.push(LuaDirectorTask::LogMessage {
            id: QUEST_BATTLE_ECHO_LOG,
            params: Vec::new(),
        });
    }
    if let Some(actor) = instance.find_actor_mut(player) {
        let common = actor.get_common_spawn_mut();
        common.health_points = common.max_health_points;
    }
    crate::server::effect::process_effects_list(network.clone(), instance, player);
}

/// The opening scene's eleventh parameter (a duty's options) in a quest's solo duty: 0x00040008 in each of Bob's three
/// retail runs of The Ultimate Weapon's last battle (Chronofoil captures 9ba7d981, 6320ae56 and 50e72631), where
/// Kawari sent 0. What the two bits are isn't known.
const QUEST_SOLO_DUTY_OPTIONS: u32 = 0x0004_0008;

fn give_quest_battle_role_status(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    player: ObjectId,
) {
    let Some(NetworkedActor::Player { spawn, .. }) = instance.find_actor(player) else {
        return;
    };
    let class_job = spawn.common.classjob_id;
    let Some((role, ..)) = game_data.lock().classjob_role(class_job) else {
        return;
    };
    let status = QUEST_BATTLE_ROLE_STATUSES
        .iter()
        .find(|(r, _)| *r == role)
        .map_or(QUEST_BATTLE_DPS_STATUS, |(_, status)| *status);
    gain_effect_instance(
        network.clone(),
        ClientId::default(),
        instance,
        player,
        status,
        0,
        0.0,
        ObjectId::default(),
        false,
    );
    crate::server::effect::process_effects_list(network.clone(), instance, player);
}

pub fn handle_director_messages(
    data: Arc<Mutex<WorldServer>>,
    network: Arc<Mutex<NetworkState>>,
    game_data: Arc<Mutex<GameData>>,
    msg: &ToServer,
) -> bool {
    match msg {
        ToServer::GimmickAccessor(id, from_actor_id, from_object_id, params) => {
            let mut data = data.lock();
            let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
                tracing::warn!("Somehow failed to find an instance for actor?");
                return true;
            };

            let Some(base_id) = instance.find_base_id_by_actor_id(*from_object_id) else {
                tracing::warn!("Somehow failed to find base id from actor id {from_object_id}!");
                return true;
            };

            let Some(director) = &mut instance.directors.first_mut() else {
                tracing::warn!("Expected a director when recieving a GimmickAccessor?");
                return true;
            };

            let (gimmick_accessor_type, gimmick_param0, gimmick_param1, gimmick_param2);
            {
                let mut game_data = game_data.lock();
                (
                    gimmick_accessor_type,
                    gimmick_param0,
                    gimmick_param1,
                    gimmick_param2,
                ) = game_data.lookup_gimmick_accessor(*id).unwrap();
            }

            match gimmick_accessor_type {
                // Its prompt answered "No" (1; "Yes" is 0, as the other prompts'): nothing happens. Haukke Manor's
                // way back up warped the player either way (Bob's bundle 20261103-130104: params [1] twice, and he
                // was taken up both times.)
                GimmickAccessorType::Shortcut
                    if params.first().is_some_and(|answer| *answer != 0) =>
                {
                    director.tasks.push(LuaDirectorTask::FinishGimmickEvent {
                        actor_id: *from_actor_id,
                    });
                }
                GimmickAccessorType::Shortcut => {
                    // The duty's shortcut goes where the director points it; any other (Param1, a pop range) goes to
                    // its own place, after its line (Param2, a LogMessage, from the gimmick's own handler): Haukke
                    // Manor's way back up from the cellar (GimmickAccessor 0x41A), Bob's Chronofoil captures of
                    // 2026-11-02: scene 1, then LogMessage 2049 from 0x000F041A, EventFinish and the warp.
                    let duty_shortcut =
                        crate::server::zone::is_duty_shortcut(&mut game_data.lock(), base_id);
                    let pop_range_id =
                        (gimmick_param1 != 0 && !duty_shortcut).then_some(gimmick_param1);
                    if pop_range_id.is_some() && gimmick_param2 != 0 {
                        let ipc = EventLogMessage {
                            handler_id: HandlerId::new(HandlerType::GimmickAccessor, *id as u16),
                            message_type: gimmick_param2,
                            params: Vec::new(),
                        }
                        .package()
                        .unwrap();
                        network.lock().send_to_by_actor_id(
                            *from_actor_id,
                            FromServer::PacketSegment(ipc, *from_actor_id),
                            DestinationNetwork::ZoneClients,
                        );
                    }
                    director.tasks.push(LuaDirectorTask::FinishGimmickEvent {
                        actor_id: *from_actor_id,
                    });
                    director.tasks.push(LuaDirectorTask::UseShortcut {
                        actor_id: *from_actor_id,
                        pop_range_id,
                    });
                }
                GimmickAccessorType::DutyExit
                | GimmickAccessorType::DeepDungeonExit
                | GimmickAccessorType::LeapOfFaithExit => {
                    // 0 means the user hit "Yes" in the prompt
                    if params[0] == 0 {
                        // A duty's exit: retail's director logged 1534 with its InstanceContent first (Haukke Manor's
                        // `[6]`, Brayflox's Longstop's `[8]`: Bob's Chronofoil captures of 2026-11-02 and 03.)
                        if matches!(gimmick_accessor_type, GimmickAccessorType::DutyExit)
                            && director.id.handler_type() == HandlerType::InstanceContent
                        {
                            director.tasks.push(LuaDirectorTask::LogMessage {
                                id: LOG_DUTY_EXIT,
                                params: vec![director.id.event_id()],
                            });
                        }
                        director.tasks.push(LuaDirectorTask::AbandonDuty {
                            actor_id: *from_actor_id,
                        });
                    }
                    director.tasks.push(LuaDirectorTask::FinishGimmickEvent {
                        actor_id: *from_actor_id,
                    });
                }
                GimmickAccessorType::GimmickPath => {
                    let pop_range_id = gimmick_param2;
                    let path_id = gimmick_param1;
                    let speed = 150; // TODO: dunno if this is defined somewhere

                    // TODO: Needs an EventAction before this happens I think
                    if let Some((position, rotation)) =
                        instance.zone.cached_pop_ranges.get(&pop_range_id)
                    {
                        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::WalkInEvent(
                            WalkInEvent {
                                path_id,
                                rotation: *rotation,
                                speed,
                                position: *position,
                                ..Default::default()
                            },
                        ));
                        let mut network = network.lock();
                        network.send_to_by_actor_id(
                            *from_actor_id,
                            FromServer::PacketSegment(ipc, *from_actor_id),
                            DestinationNetwork::ZoneClients,
                        );
                    }

                    director.tasks.push(LuaDirectorTask::FinishGimmickEvent {
                        actor_id: *from_actor_id,
                    });
                }
                GimmickAccessorType::Talk => {
                    // This handled by the client, we just need to finish it
                    director.tasks.push(LuaDirectorTask::FinishGimmickEvent {
                        actor_id: *from_actor_id,
                    });
                }
                GimmickAccessorType::FalliblePrompt => {
                    // 0 means the user hit "Yes" in the prompt
                    if params[0] == 0 {
                        if director.is_gimmick_functional(base_id) {
                            director.gimmick_accessor(*from_actor_id, base_id, params);
                            return true;
                        } else {
                            director.tasks.push(LuaDirectorTask::LogMessage {
                                id: gimmick_param1,
                                params: Vec::default(),
                            });
                        }
                    }

                    director.tasks.push(LuaDirectorTask::FinishGimmickEvent {
                        actor_id: *from_actor_id,
                    });
                }
                GimmickAccessorType::Message => {
                    if director.is_gimmick_functional(base_id) {
                        director.gimmick_accessor(*from_actor_id, base_id, params);
                    } else {
                        director.tasks.push(LuaDirectorTask::LogMessage {
                            id: gimmick_param0,
                            params: Vec::default(),
                        });
                        director.tasks.push(LuaDirectorTask::FinishGimmickEvent {
                            actor_id: *from_actor_id,
                        });
                    }
                }
                GimmickAccessorType::InfalliblePrompt => {
                    // 0 means the user hit "Yes" in the prompt
                    if params[0] == 0 {
                        director.gimmick_accessor(*from_actor_id, base_id, params);
                    } else {
                        director.tasks.push(LuaDirectorTask::FinishGimmickEvent {
                            actor_id: *from_actor_id,
                        });
                    }
                }
                _ => {
                    director.gimmick_accessor(*from_actor_id, base_id, params);
                }
            }

            true
        }
        ToServer::QuestBattleTalk(from_actor_id, target) => {
            let mut data = data.lock();
            let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
                tracing::warn!("Somehow failed to find an instance for actor?");
                return true;
            };
            // Only an event object is the director's: its event NPCs (an onlooker) aren't there to talk.
            let base_id = instance.find_base_id_by_actor_id(*target);
            let answered = match (base_id, instance.directors.first_mut()) {
                (Some(base_id), Some(director)) => {
                    director.object_talk(*from_actor_id, *target, base_id)
                }
                _ => false,
            };
            if !answered {
                let mut network = network.lock();
                network.send_to_by_actor_id(
                    *from_actor_id,
                    FromServer::QuestBattleNotTalk,
                    DestinationNetwork::ZoneClients,
                );
            }

            true
        }
        ToServer::ContentNpc(id, from_actor_id, from_object_id, params) => {
            let mut data = data.lock();
            let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
                tracing::warn!("Somehow failed to find an instance for actor?");
                return true;
            };
            let Some(director) = &mut instance.directors.first_mut() else {
                tracing::warn!("Expected a director when recieving a ContentNpc?");
                return true;
            };
            director.content_npc(*from_actor_id, *id, *from_object_id, params);

            true
        }
        ToServer::ReadyDirectorData(from_actor_id) => {
            let mut data = data.lock();
            let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
                tracing::warn!("Somehow failed to find an instance for actor?");
                return true;
            };

            let mut network = network.lock();
            for director in &instance.directors {
                let flags = if instance
                    .content_settings()
                    .contains(DutyFinderSetting::EXPLORER_MODE)
                    && director.id.handler_type().is_content_director()
                {
                    1
                } else {
                    0
                };

                network.send_to_by_actor_id(
                    *from_actor_id,
                    FromServer::ActorControlSelf(ActorControlCategory::InitDirector {
                        handler_id: director.id,
                        content_id: if director.id.handler_type().is_content_director() {
                            instance.content_id
                        } else {
                            0xFFFF
                        },
                        flags,
                    }),
                    DestinationNetwork::ZoneClients,
                );
            }

            // Sync to new max level
            if let Some(synced_level) = instance.synced_level {
                network.send_to_by_actor_id(
                    *from_actor_id,
                    FromServer::SyncMaxLevel(synced_level, instance.synced_item_level),
                    DestinationNetwork::ZoneClients,
                );
            }
            if let Some(item_level) = instance.minimum_item_level {
                network.send_to_by_actor_id(
                    *from_actor_id,
                    FromServer::MinimumItemLevel(item_level),
                    DestinationNetwork::ZoneClients,
                );
            }

            true
        }
        ToServer::EnterTerritoryEvent(from_actor_id) => {
            let mut data = data.lock();
            let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
                tracing::warn!("Somehow failed to find an instance for actor?");
                return true;
            };

            // The duty's music is the opening scene's first parameter: retail sends no BGM director event in the
            // Howling Eye, and its opening carries 155 there, 157 in the Navel and 0 in the Stone Vigil (Bob's
            // Chronofoil captures 09ecf8e7, 6a5244ec, 6c495fc4, 650dbfd8, 1cefedf4.)
            let bgm = game_data
                .lock()
                .find_content_bgm(instance.content_id)
                .unwrap_or_default() as u32;
            let mut network = network.lock();
            for director in &instance.directors {
                if director.id.handler_type().is_content_director() {
                    // Start the initial cutscene
                    network.send_to_by_actor_id(
                        *from_actor_id,
                        FromServer::PlayInitialCutscene(
                            instance.duration.unwrap_or_default().as_secs() as u32,
                            // (A quest's solo duty's: `QUEST_SOLO_DUTY_OPTIONS`.)
                            if instance.quest_solo_duty {
                                QUEST_SOLO_DUTY_OPTIONS
                            } else {
                                DutyOption::from_content_flags(instance.content_settings()).bits()
                            },
                            director.opening_scene_flags(),
                            bgm,
                        ),
                        DestinationNetwork::ZoneClients,
                    );
                }
            }

            true
        }
        ToServer::DirectorSceneFinished(from_actor_id, scene) => {
            let mut data = data.lock();
            let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
                return true;
            };
            if last_to_finish(instance, *from_actor_id)
                && let Some(director) = instance.directors.first_mut()
            {
                director.scene_finished(*scene);
            }
            // Keybound Brawler's result and way out (`keybound.rs`.)
            crate::server::keybound::scene_finished(&network, instance, *from_actor_id, *scene);

            true
        }
        ToServer::QuestBattleWon(from_actor_id) => {
            let mut data = data.lock();
            let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
                return true;
            };
            if let Some(director) = instance.directors.first_mut()
                && director.id.handler_type() == HandlerType::QuestBattle
            {
                won(&mut director.flag, &mut director.data);
                network.lock().send_to_by_actor_id(
                    *from_actor_id,
                    FromServer::PacketSegment(director.build_var_segment(), *from_actor_id),
                    DestinationNetwork::ZoneClients,
                );
            }
            true
        }
        ToServer::ReadyToCommence(from_actor_id) => {
            let mut data = data.lock();
            let Some(instance) = data.find_actor_instance_mut(*from_actor_id) else {
                tracing::warn!("Somehow failed to find an instance for actor?");
                return true;
            };

            // Quest battles don't have the InstanceContent duty start, their script decides what happens; like a
            // duty's, its NPCs wait until the opening is over (`Instance::awaiting_commence`.)
            if instance
                .directors
                .first()
                .is_some_and(|director| director.id.handler_type() == HandlerType::QuestBattle)
            {
                let Some((_, first_time)) = ready_to_begin(instance, *from_actor_id) else {
                    return true;
                };
                if first_time && let Some(director) = instance.directors.first_mut() {
                    director.commence();
                }
                give_quest_battle_role_status(&network, &game_data, instance, *from_actor_id);
                give_quest_battle_echo(&network, instance, *from_actor_id);
                return true;
            }

            // The duty begins once every player in it has finished its opening (retail's DutyCommence came to all
            // at once); until then its enemies and the party's bots wait (`Instance::awaiting_commence`.) Someone
            // coming in after it began gets it alone.
            if instance.awaiting_commence && !instance.quest_solo_duty {
                // Retail's began `COMMENCES_AFTER` the last opening's end (`begin_when_due`.)
                if instance.commences_at.is_none() && everyone_has_seen_it(instance, *from_actor_id)
                {
                    instance.commences_at = Some(Instant::now() + COMMENCES_AFTER);
                }
                return true;
            }
            let Some((to, first_time)) = ready_to_begin(instance, *from_actor_id) else {
                return true;
            };
            begin_duty(&network, &game_data, instance, to, first_time);

            true
        }
        _ => false,
    }
}

/// How long after the last player's opening ends a duty begins: 1.9 to 2.1 s after the recording player's EventFinish in
/// 36 of 47 dungeons, trials and raids in Bob's Chronofoil captures, and later in the rest, which waited for someone
/// else; a quest's solo duty begins at once (ContentFinderConditions 702 and 646.)
const COMMENCES_AFTER: Duration = Duration::from_millis(2000);

/// Begins a duty whose players have all seen its opening, `COMMENCES_AFTER` that.
pub fn begin_when_due(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    now: Instant,
) {
    if let Some((to, first_time)) = due_to_begin(instance, now) {
        begin_duty(network, game_data, instance, to, first_time);
    }
}

/// Whom a duty that's due begins for (`begin_when_due`), once.
pub(crate) fn due_to_begin(instance: &mut Instance, now: Instant) -> Option<(Vec<ObjectId>, bool)> {
    instance.commences_at.take_if(|at| *at <= now)?;
    instance.awaiting_commence = false;
    Some((players_in(instance), true))
}

/// DutyCommence, the clock and the entrance's circle, for `to`; `first_time` as the duty itself begins.
fn begin_duty(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    to: Vec<ObjectId>,
    first_time: bool,
) {
    // A quest's solo duty gives its player a quest battle's role status too: retail's three players in The
    // Ultimate Weapon's last battle (InstanceContent 5061) had theirs from their first status list in it (a
    // Paladin 1264, a White Mage 1041, an Arcanist's job 1265: Bob's Chronofoil captures 6320ae56, 50e72631
    // and 9ba7d981), and Kawari's had none (his run of 2026-11-29: Stone II for 260 where retail's did 473.)
    if instance.quest_solo_duty {
        for player in &to {
            give_quest_battle_role_status(&network, &game_data, instance, *player);
            give_quest_battle_echo(&network, instance, *player);
        }
    }

    // Someone of them hasn't cleared it: said in the same instant, before it begins (36 of the same 47 runs; not
    // in the five of 80 and the one of 78 Bob ran again on his own.) Never in a solo duty.
    if first_time && !instance.newcomers.is_empty() && !instance.quest_solo_duty {
        let ipc =
            ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                category: ActorControlCategory::DirectorEvent {
                    handler_id: instance.directors.first().unwrap().id,
                    event: DirectorEvent::ContentDirector(ContentDirectorEvent::InstanceContent(
                        InstanceContentDirectorEvent::DutyFirstTimeCompletionNotice {
                            arg1: 0,
                            arg2: 0,
                            arg3: 0,
                            arg4: 0,
                        },
                    )),
                },
            }));
        let mut network = network.lock();
        for player in &to {
            network.send_to_by_actor_id(
                *player,
                FromServer::PacketSegment(ipc.clone(), *player),
                DestinationNetwork::ZoneClients,
            );
        }
    }

    // Have the director commence the duty
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
        category: ActorControlCategory::DirectorEvent {
            handler_id: instance.directors.first().unwrap().id,
            event: DirectorEvent::ContentDirector(ContentDirectorEvent::InstanceContent(
                InstanceContentDirectorEvent::DutyCommence {
                    time_limit: instance.duration.unwrap_or_default().as_secs() as u32,
                },
            )),
        },
    }));
    let mut network = network.lock();
    for player in &to {
        network.send_to_by_actor_id(
            *player,
            FromServer::PacketSegment(ipc.clone(), *player),
            DestinationNetwork::ZoneClients,
        );
    }
    // Its time flags: an unrestricted party's second is set as it begins; someone coming in later gets those
    // already set (`DUTY_FLAG_TIMES`.)
    if first_time
        && Some(instance.content_settings()).is_some_and(|settings: DutyFinderSetting| {
            settings.contains(DutyFinderSetting::UNRESTRICTED_PARTY)
        })
    {
        instance.duty_flags |= 1 << DUTY_FLAG_SET_AT_ONCE_UNRESTRICTED;
    }
    for index in 0..DUTY_FLAG_TIMES.len() as u32 {
        if instance.duty_flags & (1 << index) != 0 {
            send_duty_flag(&mut network, instance, &to, index, true);
        }
    }

    // A dungeon's script that times something from the duty's start hears it too (Brayflox's Longstop's
    // dragon flew off 3.7 s after DutyCommence: Bob's Chronofoil capture 44df02fc of 2026-11-03.)
    if first_time
        && let Some(director) = instance.directors.first_mut()
        && director
            .lua
            .0
            .globals()
            .contains_key("onCommence")
            .unwrap_or_default()
    {
        director.commence();
    }

    let state = EventState::OFF | EventState::UNK2 | EventState::UNK3;
    match instance.find_entrance_circle() {
        Some(entrance_actor_id) => {
            // Update invisibility flags for next spawn
            if let Some(NetworkedActor::Object { object, .. }) =
                instance.find_actor_mut(entrance_actor_id)
            {
                object.event_state = state;
                object.not_targetable = true;
                // The entrance's barrier goes with it (the Copperbell Mines' held the bots up.)
                let layout_id = object.layout_id;
                instance.set_gimmick_gone(layout_id, true);
            }
            // Make the entrance circle invisible.
            for player in &to {
                network.send_to_by_actor_id(
                    *player,
                    FromServer::ActorControl(
                        entrance_actor_id,
                        ActorControlCategory::SetEventState { state },
                    ),
                    DestinationNetwork::ZoneClients,
                );
            }
        }
        // The countdown begins all the same (it didn't, and nothing after it, where the circle wasn't
        // known: the Howling Eye before 2026-11-11.)
        None => tracing::warn!("Failed to find entrance circle, it won't despawn!"),
    }

    // This begins the countdown
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
        category: ActorControlCategory::DirectorEvent {
            handler_id: instance.directors.first().unwrap().id,
            event: DirectorEvent::ContentDirector(ContentDirectorEvent::SetDutyTimeRemaining {
                time_remaining: instance.duration.unwrap_or_default().as_secs() as u32,
            }),
        },
    }));
    for player in &to {
        network.send_to_by_actor_id(
            *player,
            FromServer::PacketSegment(ipc.clone(), *player),
            DestinationNetwork::ZoneClients,
        );
    }
    if instance.duty_clock.is_none() {
        let now = Instant::now();
        instance.duty_clock = Some((now, now));
    }
}

/// A won quest battle's last DirectorVars, as its closing scene ends: sequence 0xFE with the last data byte's 0x80 set
/// (Bob's Chronofoil captures: every one of 32 won runs of 27 battles; a lost one's 0xFE has it clear, the script's.)
pub(crate) fn won(sequence: &mut u8, data: &mut [u8; 10]) {
    *sequence = QUEST_BATTLE_OVER;
    data[9] |= QUEST_BATTLE_WON_BIT;
}

/// A quest battle's sequence once it's over, won or lost.
const QUEST_BATTLE_OVER: u8 = 0xFE;
/// The last data byte's bit for a win.
const QUEST_BATTLE_WON_BIT: u8 = 0x80;

/// Whether a duty of this director's kind holds its NPCs until its players have seen its opening
/// (`Instance::awaiting_commence`): a dungeon's or trial's, and a quest battle's (since 2026-11-11, Bob's bundle
/// 20261111-194208: Notorious Biggs was fought through its opening.)
pub(crate) fn waits_for_its_opening(director_type: HandlerType) -> bool {
    matches!(
        director_type,
        HandlerType::InstanceContent | HandlerType::QuestBattle
    )
}

/// `player` has finished the duty's opening: whom the duty begins for now, and whether it's the duty's beginning. It
/// begins for every player at once when the last of them is ready (retail's DutyCommence came to all together); until
/// then None (`Instance::awaiting_commence` stays). Someone coming in after it began gets it alone.
pub(crate) fn ready_to_begin(
    instance: &mut Instance,
    player: ObjectId,
) -> Option<(Vec<ObjectId>, bool)> {
    instance.ready_to_commence.insert(player);
    if !instance.awaiting_commence {
        return Some((vec![player], false));
    }
    if !everyone_has_seen_it(instance, player) {
        return None;
    }
    instance.awaiting_commence = false;
    Some((players_in(instance), true))
}

/// Marks `player` as done with the opening; whether that's everyone.
fn everyone_has_seen_it(instance: &mut Instance, player: ObjectId) -> bool {
    instance.ready_to_commence.insert(player);
    let waiting = players_in(instance)
        .iter()
        .filter(|other| !instance.ready_to_commence.contains(other))
        .count();
    if waiting > 0 {
        tracing::info!("{player} is ready to begin the duty: waiting for {waiting} more");
    }
    waiting == 0
}

fn players_in(instance: &Instance) -> Vec<ObjectId> {
    instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, _)| *id)
        .collect()
}

/// How often a duty's time left is re-sent (retail: every 300 s, Bob's Chronofoil captures.)
/// The battle talk window's speaker kind for a BattleNpc (`name_id` a BNpcName); retail's quest battles send 2 for
/// every speaker in the fight and 3 (EventNpc, an ENpcResident name) for one who isn't (Victory in Peril's watcher,
/// Bob's Chronofoil capture of 2026-10-21.)
const BATTLE_TALK_KIND_BATTLE_NPC: u8 = 2;

pub const DUTY_CLOCK_RESYNC: Duration = Duration::from_secs(300);

/// A duty's two time flags, InstanceContentDirector event 0x40000007 `[index, 1]`, and when each is set from the
/// duty's beginning (DutyCommence), as retail's were: `[0, 1]` 300.0 s after it and `[1, 1]` 900.0 s after it, in every
/// one of 65 and 20 runs of dungeons, trials and raids in Bob's Chronofoil captures that lasted that long (none came in a
/// quest battle's own director). An unrestricted party's `[1, 1]` came as it began instead (Bob at 87 in the Binding
/// Coil's turns and two level 50 trials, 32 runs). Both are cleared, `[0, 0]` and `[1, 0]`, with DutyCompleted
/// (78 clears). What the client does with them isn't known.
pub const DUTY_FLAG_TIMES: [Duration; 2] = [Duration::from_secs(300), Duration::from_secs(900)];

/// The flag an unrestricted party has from the duty's beginning.
const DUTY_FLAG_SET_AT_ONCE_UNRESTRICTED: u32 = 1;

/// The flags (by index) due `elapsed` into the duty and not yet sent (`sent`, bits.)
pub(crate) fn duty_flags_due(elapsed: Duration, sent: u8) -> Vec<u32> {
    DUTY_FLAG_TIMES
        .iter()
        .enumerate()
        .filter(|(index, at)| elapsed >= **at && sent & (1 << index) == 0)
        .map(|(index, _)| index as u32)
        .collect()
}

/// Sends a duty's time flag (`DUTY_FLAG_TIMES`) to these players.
fn send_duty_flag(
    network: &mut NetworkState,
    instance: &Instance,
    to: &[ObjectId],
    index: u32,
    set: bool,
) {
    let Some(director) = instance.directors.first() else {
        return;
    };
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
        category: ActorControlCategory::DirectorEvent {
            handler_id: director.id,
            event: DirectorEvent::ContentDirector(ContentDirectorEvent::InstanceContent(
                InstanceContentDirectorEvent::Unknown7 {
                    arg1: index,
                    arg2: set as u32,
                },
            )),
        },
    }));
    for player in to {
        network.send_to_by_actor_id(
            *player,
            FromServer::PacketSegment(ipc.clone(), *player),
            DestinationNetwork::ZoneClients,
        );
    }
}

/// The players in an instance.
fn instance_players(instance: &Instance) -> Vec<ObjectId> {
    instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, _)| *id)
        .collect()
}

/// Re-sends a running duty's time left to its players every `DUTY_CLOCK_RESYNC`, as retail does.
pub fn resync_duty_clock(network: &mut NetworkState, instance: &mut Instance) {
    let (Some((started, last)), Some(duration), Some(director)) = (
        instance.duty_clock,
        instance.duration,
        instance.directors.first(),
    ) else {
        return;
    };
    let now = Instant::now();
    let due = duty_flags_due(now.duration_since(started), instance.duty_flags);
    if !due.is_empty() {
        let players = instance_players(instance);
        for index in due {
            instance.duty_flags |= 1 << index;
            send_duty_flag(network, instance, &players, index, true);
        }
    }
    if now.duration_since(last) < DUTY_CLOCK_RESYNC {
        return;
    }
    instance.duty_clock = Some((started, now));
    let remaining = duration
        .saturating_sub(now.duration_since(started))
        .as_secs() as u32;
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
        category: ActorControlCategory::DirectorEvent {
            handler_id: director.id,
            event: DirectorEvent::ContentDirector(ContentDirectorEvent::SetDutyTimeRemaining {
                time_remaining: remaining,
            }),
        },
    }));
    let players: Vec<ObjectId> = instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, _)| *id)
        .collect();
    for player in players {
        network.send_to_by_actor_id(
            player,
            FromServer::PacketSegment(ipc.clone(), player),
            DestinationNetwork::ZoneClients,
        );
    }
}

/// Handles an incoming director trigger from a client.
pub fn handle_director_trigger(
    network: Arc<Mutex<NetworkState>>,
    game_data: Arc<Mutex<GameData>>,
    from_actor_id: ObjectId,
    handler_id: HandlerId,
    trigger: &DirectorTrigger,
) {
    if handler_id.handler_type() == HandlerType::GimmickRect {
        let ipc =
            ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                category: ActorControlCategory::DirectorEvent {
                    handler_id,
                    event: DirectorEvent::GimmickRect(GimmickRectEvent::Activate { arg1: 1 }),
                },
            }));
        let mut network = network.lock();
        network.send_to_by_actor_id(
            from_actor_id,
            FromServer::PacketSegment(ipc, from_actor_id),
            DestinationNetwork::ZoneClients,
        );
    }
    // Air Force One's duty asks which course it is (`[0]`), answered with its GFateRideShooting row (retail: `[0, 6]` in
    // InstanceContent 62005, Bob's Chronofoil capture 2c98f9e8.) The GATEs' own director (GoldSaucer) is answered by the
    // connection (`zone_connection/gate.rs`.)
    if handler_id.handler_type() == HandlerType::InstanceContent
        && let DirectorTrigger::Unknown { id: 0, .. } = trigger
    {
        let course = game_data
            .lock()
            .ride_shooting_course(handler_id.event_id() as u16);
        if let Some(course) = course {
            let mut network = network.lock();
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::ActorControlSelf(ActorControlCategory::DirectorEvent {
                    handler_id,
                    event: DirectorEvent::Unknown {
                        id: 0,
                        arg1: course as u32,
                        arg2: 0,
                        arg3: 0,
                        arg4: 0,
                    },
                }),
                DestinationNetwork::ZoneClients,
            );
        }
    }

    // TODO: send triggers to Lua etc.
}

/// UnkDirector1 as retail sends it to a player who asks for the director's variables: 0xFF from 12 to 17, the duty's
/// gauge at 28 (`send_director_vars`.)
pub(crate) fn unk_director1(gauge: u8) -> [u8; 32] {
    let mut unk = [0u8; 32];
    unk[12..18].fill(255);
    unk[28] = gauge;
    unk
}

/// Whether a director's variables are all its player is sent on asking for them: a quest battle's. Retail's quest
/// battles had no UnkDirector1, no DirectorSetupMapEffects and no UnkDirector2 after their DirectorVars (14 visits of
/// eight quest battles in a sixth of Bob's Chronofoil archive, and Guardian of Eorzea's three: captures 440a1109,
/// 7e2f73f6, 77411363), where its dungeons and trials had the first always and the others in some. Kawari sent all
/// three to every content director, the map effects "playing" (4) for each of the territory's: 52 of them in
/// territory 379, a whole Mor Dhona, where Bob's client ran out of memory twice (2026-12-22: 22 s into the opening
/// scene, and 84 s in).
pub(crate) fn quest_battle_gets_vars_alone(handler: HandlerType) -> bool {
    handler == HandlerType::QuestBattle
}

pub fn send_director_vars(
    data: Arc<Mutex<WorldServer>>,
    network: Arc<Mutex<NetworkState>>,
    game_data: Arc<Mutex<GameData>>,
    from_actor_id: ObjectId,
) {
    let mut data = data.lock();
    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
        tracing::warn!("Somehow failed to find an instance for actor?");
        return;
    };
    // Its later DirectorVars go to it too (`Instance::vars_ready`.)
    instance.director_vars_ready.insert(from_actor_id);

    let mut network = network.lock();
    for director in &instance.directors {
        if director.id.handler_type().is_content_director() {
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::PacketSegment(director.build_var_segment(), from_actor_id),
                DestinationNetwork::ZoneClients,
            );

            // A quest battle gets its variables and nothing more (`quest_battle_gets_vars_alone`.)
            if quest_battle_gets_vars_alone(director.id.handler_type()) {
                continue;
            }

            // Its 28th byte is the InstanceContent's gauge (its ContentGauge row, the sheet's Unknown12): retail's in
            // every duty of Bob's captures (the Praetorium's 58, "Blade Energy" for its last boss; the Ultimate
            // Weapon's battle 61; 0 where there's none); Kawari sent 38 everywhere, and 1 at byte 8, which retail had
            // 0 in all but two (Territory 810's 30, 899's 1: not known why.)
            let gauge = match director.id.handler_type() {
                HandlerType::InstanceContent => game_data
                    .lock()
                    .instance_content_gauge(director.id.event_id() as u16),
                _ => 38,
            };
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::UnkDirector1 {
                unk: unk_director1(gauge),
            });
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::PacketSegment(ipc, from_actor_id),
                DestinationNetwork::ZoneClients,
            );

            let mut game_data = game_data.lock();
            if let Some(map_effects) = game_data.get_map_effects(instance.content_id as u32) {
                let mut states = Vec::new();
                for (i, layout_id) in map_effects.iter().enumerate() {
                    // A layout ID of zero means the effect should be skipped.
                    if *layout_id != 0 {
                        states.resize(i + 1, 0);
                        states[i] = 4; // 4 means to play it, I guess?
                    }
                }
                // Where retail's begin in other states (`map_effect_barriers::opening_states`.)
                if director.id.handler_type() == HandlerType::InstanceContent
                    && let Some(opening) =
                        crate::map_effect_barriers::opening_states(director.id.event_id() as u16)
                {
                    states = opening;
                }
                // Keybound Brawler's barrier begins whole, as retail's (`keybound::OPENING_MAP_EFFECTS`.)
                if instance.content_finder_condition_id == crate::server::keybound::DUTY {
                    states = crate::server::keybound::OPENING_MAP_EFFECTS.to_vec();
                }

                let ipc = MapEffects {
                    handler_id: director.id,
                    unk_flag: 5,
                    states,
                    ..Default::default()
                }
                .package()
                .unwrap();
                network.send_to_by_actor_id(
                    from_actor_id,
                    FromServer::PacketSegment(ipc, from_actor_id),
                    DestinationNetwork::ZoneClients,
                );
            }

            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::UnkDirector2 {
                unk: [
                    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                ],
            });
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::PacketSegment(ipc, from_actor_id),
                DestinationNetwork::ZoneClients,
            );
        }

        if director.id.handler_type() == HandlerType::PublicContent {
            let content_type;
            {
                let mut game_data = game_data.lock();
                content_type = game_data
                    .find_public_content_type(director.id.event_id())
                    .unwrap_or_default();
            }

            if content_type == PublicContentType::OccultCrescent {
                // Setup the panel
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::OccultCrescentSetup {
                    unk1: [
                        243, 152, 1, 0, 136, 182, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                        0, 0, 48, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 137, 21, 36, 0, 0,
                        0, 0, 0, 0, 0, 2, 5, 0, 1, 0, 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0,
                        0, 0, 0, 1, 223, 63, 0, 0, 0, 0, 0, 0, 0, 0,
                    ],
                });
                network.send_to_by_actor_id(
                    from_actor_id,
                    FromServer::PacketSegment(ipc, from_actor_id),
                    DestinationNetwork::ZoneClients,
                );

                // Setup duty actions
                network.send_to_by_actor_id(
                    from_actor_id,
                    FromServer::ActorControlSelf(ActorControlCategory::UnkDutyActions { unk1: 24 }),
                    DestinationNetwork::ZoneClients,
                );
                network.send_to_by_actor_id(
                    from_actor_id,
                    FromServer::ActorControlSelf(ActorControlCategory::EnableDutyActions {
                        enabled: true,
                    }),
                    DestinationNetwork::ZoneClients,
                );
                network.send_to_by_actor_id(
                    from_actor_id,
                    FromServer::ActorControlSelf(ActorControlCategory::SetDutyActions {
                        action_ids: [41588, 41589, 41590, 0, 0],
                    }),
                    DestinationNetwork::ZoneClients,
                );
            }
        }

        if director.id.handler_type() == HandlerType::TreasureHunt {
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::PacketSegment(director.build_var_segment(), from_actor_id),
                DestinationNetwork::ZoneClients,
            );
        }

        if director.id.handler_type().is_leve_director() {
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::PacketSegment(director.build_var_segment(), from_actor_id),
                DestinationNetwork::ZoneClients,
            );

            // Send a dummy commence for now
            // TODO: I think this can be extrapolated from Excel
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::ActorControlSelf(ActorControlCategory::DirectorEvent {
                    handler_id: director.id,
                    event: DirectorEvent::LeveDirector(LeveDirectorEvent::DutyCommence {
                        time_limit: 1200,
                        start_timestamp: timestamp_secs(),
                    }),
                }),
                DestinationNetwork::ZoneClients,
            );
        }

        if instance.zone.intended_use == TerritoryIntendedUse::CrystallineConflictCustomMatch {
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::SpectatorList {
                object_ids: [
                    from_actor_id,
                    ObjectId::default(),
                    ObjectId::default(),
                    ObjectId::default(),
                    ObjectId::default(),
                    ObjectId::default(),
                    ObjectId::default(),
                    ObjectId::default(),
                ],
                unk1: 1,
            });
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::PacketSegment(ipc, from_actor_id),
                DestinationNetwork::ZoneClients,
            );
        }
    }
}

/// Capitalizes the first letter of each word, the way retail shows NPC names in chat.
fn capitalize_words(name: &str) -> String {
    name.split(' ')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Castrum Meridianum's shortcut on retail put Bob outside the last room after each of his two falls there
    /// (Chronofoil capture 6320ae56, 2026-11-18: ActorSetPos to (-67.9, 69.5, -38.4) as its event ended). The
    /// duty's pop ranges aren't known, so the script points the shortcut at that spot.
    #[test]
    fn a_shortcut_goes_where_it_was_last_pointed() {
        let spot = (Position(glam::Vec3A::new(-67.9, 69.5, -38.4)), -1.396);
        let mut director = DirectorData::default();
        assert_eq!(director.shortcut_goes(None), None);
        director.shortcut_spot = Some(spot);
        assert_eq!(
            director.shortcut_goes(None),
            Some(ShortcutTo::Spot(spot.0, spot.1))
        );
        // A gimmick with a pop range of its own goes there whatever the duty's shortcut does.
        assert_eq!(
            director.shortcut_goes(Some(7)),
            Some(ShortcutTo::PopRange(7))
        );
        director.shortcut_spot = None;
        director.shortcut_poprange_id = Some(11438017);
        assert_eq!(
            director.shortcut_goes(None),
            Some(ShortcutTo::PopRange(11438017))
        );
    }

    /// Bob, 2026-11-29: "if the director needs to tick more often to get more accurate results wouldn't that tip you
    /// off to the fact we should probably increase it's response time". A director's script is called on the timer
    /// (`onTimer(director, now)`), reads the same clock itself (`director:now()`), and what it queues there is the
    /// director's to run.
    #[test]
    fn a_director_s_timer_calls_its_script_and_takes_its_tasks() {
        let mut director = DirectorData::default();
        director
            .lua
            .0
            .load(
                r#"
                heard = {}
                function onTimer(director, now)
                    table.insert(heard, now)
                    assert(type(director:now()) == "number")
                    director:hide_eobj(7)
                end
                "#,
            )
            .exec()
            .unwrap();
        let first = director_clock();
        director.timer(first);
        director.timer(first + DIRECTOR_TIMER_MILLISECONDS as f64 / 1000.0);
        let heard: Vec<f64> = director.lua.0.globals().get("heard").unwrap();
        assert_eq!(heard.len(), 2);
        assert!((heard[1] - heard[0] - 0.1).abs() < 1e-9);
        assert_eq!(
            director.tasks,
            [
                LuaDirectorTask::HideEObj { base_id: 7 },
                LuaDirectorTask::HideEObj { base_id: 7 }
            ]
        );
        // The clock only runs forward.
        assert!(director_clock() >= first);
        // A script without one is left alone.
        let mut plain = DirectorData::default();
        plain.timer(first);
        assert!(plain.tasks.is_empty());
    }

    fn room(wall_id: u32) -> DirectorBoss {
        DirectorBoss {
            state: DirectorBossState::Open,
            actor_id: ObjectId::default(),
            wall_id,
            line_id: wall_id + 1,
            place_name: 609,
            triggers: [0; 8],
            arena: 0,
            floor: None,
        }
    }

    fn unsealed(director: &DirectorData) -> bool {
        director.tasks.iter().any(|task| {
            matches!(task, LuaDirectorTask::LogMessage { id, .. } if *id == LogMessageType::BossRoomUnsealed as u32)
        })
    }

    /// Snowcloak's walls of snow and its winds (Bob's Chronofoil capture 44b21690): `eobj_timeline` carries both of
    /// ActorControl 413's states and what becomes of the object's collision, `stops_sheltering` the burst shard.
    #[test]
    fn an_event_object_s_timeline_and_a_burst_shard_reach_the_director() {
        let lua = mlua::Lua::new();
        let director = lua.create_userdata(LuaDirector::default()).unwrap();
        lua.globals().set("director", &director).unwrap();
        lua.load(
            "director:eobj_timeline(4725562, { 4, 8 }, true) director:eobj_timeline(5018301, { 1, 2 }) \
             director:stops_sheltering(77)",
        )
        .exec()
        .unwrap();
        let tasks = &director.borrow::<LuaDirector>().unwrap().tasks;
        assert!(matches!(
            tasks[0],
            LuaDirectorTask::EObjTimeline {
                id: 4725562,
                states: [4, 8],
                gone: Some(true)
            }
        ));
        assert!(matches!(
            tasks[1],
            LuaDirectorTask::EObjTimeline {
                id: 5018301,
                states: [1, 2],
                gone: None
            }
        ));
        assert!(matches!(
            tasks[2],
            LuaDirectorTask::StopsSheltering { npc: ObjectId(77) }
        ));
    }

    /// Austerities of Wind's (1095) battle ends with the quest's own LogMessage (3675) as its closing scene ends (Bob's
    /// Kawari Recorder export of 2026-11-12): `complete_quest_battle`'s seventh argument carries it to the win.
    #[test]
    fn a_won_quest_battle_carries_its_quest_s_log() {
        let lua = mlua::Lua::new();
        let director = lua.create_userdata(LuaDirector::default()).unwrap();
        lua.globals().set("director", &director).unwrap();
        lua.load("director:complete_quest_battle(2, false, 9, 0xF8402EFB, nil, true, 3675)")
            .exec()
            .unwrap();
        let director = director.borrow::<LuaDirector>().unwrap();
        assert!(director.tasks.iter().any(|task| matches!(
            task,
            LuaDirectorTask::CompleteQuestBattle {
                sequence: 2,
                finish_scene: 9,
                quest_log: Some(3675),
                ..
            }
        )));
    }

    /// The clay golem's breath moves its director on only when it lands (Just Deserts with a Marauder who stepped out
    /// of it, Bob's Chronofoil capture 0cafbf61 of 2026-11-17: sequence 4, then 7, and no second line): the script
    /// hears of an action that landed, with the NPC's layout ID, the action and how many players it hit.
    #[test]
    fn a_script_hears_of_an_action_that_landed() {
        let mut director = DirectorData::default();
        director
            .lua
            .0
            .load(
                "function onActionLanded(director, layout_id, action_id, players)
                    if layout_id == 4082418 and action_id == 445 and players == 1 then
                        director:set_sequence(5)
                    end
                end",
            )
            .exec()
            .unwrap();
        let moved_on = |director: &DirectorData| {
            director
                .tasks
                .iter()
                .any(|task| matches!(task, LuaDirectorTask::SetSequence { sequence: 5 }))
        };
        // Its Plaincracker isn't what the script waits for.
        director.on_action_landed(4082418, 482, 1, ObjectId(0));
        assert!(!moved_on(&director));
        director.on_action_landed(4082418, 445, 1, ObjectId(0));
        assert!(moved_on(&director));
    }

    /// A script hears which of several of one layout fell (The Akh Afah Amphitheatre (Hard)'s four soldiers, each with
    /// a crystal of its own; Bob's run of 2026-12-25, whose crystals never went.)
    #[test]
    fn a_script_hears_which_of_a_layout_fell() {
        let mut director = DirectorData::default();
        director
            .lua
            .0
            .load(
                "function onActorDeath(director, layout_id, position, actor_id)
                    if layout_id == 4738618 and actor_id == 0x40000007 then
                        director:set_sequence(7)
                    end
                end",
            )
            .exec()
            .unwrap();
        director.on_actor_death(4738618, Position::default(), ObjectId(0x4000_0006));
        assert!(director.tasks.is_empty());
        director.on_actor_death(4738618, Position::default(), ObjectId(0x4000_0007));
        assert!(matches!(
            director.tasks[..],
            [LuaDirectorTask::SetSequence { sequence: 7 }]
        ));
    }

    /// The Path Infernal's duty's quick time events (Bob's Chronofoil capture d9454551 of 2026-12-06): the director
    /// sends the player on a walk (WalkInEvent: ClientPath 10154315 to (-4, 0, 0), speed 150, argument 1, kind 6) and
    /// hears its end (ClientTrigger 606 `[1]`), then the client's answer to the event (ClientTrigger 808 `[director,
    /// 0x80000002, which]`), of an attack a dodging player evaded and of the player's own action that asks for it
    /// (`effects:heard()`); what it answers with are ActorControlSelfs Kawari has no name for.
    #[test]
    fn a_script_hears_the_client_through_a_quick_time_event() {
        let mut director = DirectorData::default();
        director
            .lua
            .0
            .load(
                "function onGimmickAccessor(director, actor_id, id, params)
                    director:walk_in_event(actor_id, 10154315, { x = -4.0, y = 0.0, z = 0.0 }, -1.571, 150, 1, 6)
                    director:control_self(253, { 0, 1, 0, 487338, 6 })
                end
                function onWalkInFinished(director, actor_id, argument)
                    director:set_sequence(10 + argument)
                end
                function onDirectorTrigger(director, actor_id, id, which)
                    if id == 0x80000002 then
                        director:set_sequence(20 + which)
                    end
                end
                function onActionEvaded(director, layout_id, action_id, caster, evader)
                    if action_id == 35044 and evader == 0x10000001 then
                        director:set_sequence(30)
                    end
                end
                function onPlayerAction(director, actor_id, action_id)
                    if action_id == 34515 then
                        director:set_sequence(40)
                    end
                end",
            )
            .exec()
            .unwrap();
        let player = ObjectId(0x1000_0001);
        let at_sequence = |director: &DirectorData, wanted: u8| {
            director.tasks.iter().any(
                |task| matches!(task, LuaDirectorTask::SetSequence { sequence } if *sequence == wanted),
            )
        };
        director.gimmick_accessor(player, 2013511, &[]);
        assert!(director.tasks.iter().any(|task| matches!(
            task,
            LuaDirectorTask::WalkIn { actor_id, event }
                if *actor_id == player
                    && event.path_id == 10154315
                    && event.unk1 == 1
                    && event.unk6 == 6
                    && event.speed == 150
                    && event.position.0.x == -4.0
        )));
        assert!(director.tasks.iter().any(|task| matches!(
            task,
            LuaDirectorTask::ControlSelf {
                category: 253,
                params: [0, 1, 0, 487338, 6]
            }
        )));
        director.on_walk_in_finished(player, 1);
        assert!(at_sequence(&director, 11));
        // The second event's answer isn't the first's.
        director.on_director_trigger(player, 0x8000_0002, [1, 0, 0]);
        assert!(at_sequence(&director, 21));
        assert!(!at_sequence(&director, 20));
        director.on_action_evaded(0, 35044, ObjectId(0x4000_0001), player);
        assert!(at_sequence(&director, 30));
        director.on_player_action(player, 34515);
        assert!(at_sequence(&director, 40));
    }

    /// A room's floor keeps the party in from the pull on, not before (Brayflox's Longstop's last boss's terrace.)
    #[test]
    fn the_arena_holds_from_the_pull() {
        let mut director = DirectorData::default();
        director.bosses.insert(
            9059658,
            DirectorBoss {
                arena: 9059667,
                ..room(2002872)
            },
        );
        assert_eq!(director.arena(), None);
        director.on_actor_aggro(9059658, ObjectId(1));
        assert_eq!(director.arena(), Some(9059667));
        director.bosses.clear();
        assert_eq!(director.arena(), None);
    }

    #[test]
    fn a_room_of_two_opens_as_the_last_falls() {
        // Haukke Manor's pair: one wall, two bosses.
        let mut director = DirectorData::default();
        director.bosses.insert(3633631, room(2001607));
        director.bosses.insert(3633633, room(2001607));

        director.on_actor_aggro(3633633, ObjectId(1));
        let sealing = director
            .tasks
            .iter()
            .filter(|task| matches!(task, LuaDirectorTask::SealBossWall { .. }))
            .count();
        assert_eq!(sealing, 1);
        assert!(
            director
                .bosses
                .values()
                .all(|boss| boss.state == DirectorBossState::Aggro)
        );
        // The other's pull doesn't seal it again.
        director.on_actor_aggro(3633631, ObjectId(1));
        let sealing_again = director
            .tasks
            .iter()
            .filter(|task| matches!(task, LuaDirectorTask::SealBossWall { .. }))
            .count();
        assert_eq!(sealing_again, 1);

        director.on_actor_death(3633633, Position::default(), ObjectId(2));
        assert!(!unsealed(&director));
        director.on_actor_death(3633631, Position::default(), ObjectId(3));
        assert!(unsealed(&director));
    }
}

#[cfg(test)]
mod set_pos_arg_tests {
    use super::set_pos_arg;

    /// Riding, the client stays on (retail's 0 for all 8 mounted moves); on foot, 2 (399 of 400.)
    #[test]
    fn a_rider_put_somewhere_stays_on() {
        use kawari::common::CharacterMode;
        assert_eq!(set_pos_arg(CharacterMode::Mounted, 17), 0);
        assert_eq!(set_pos_arg(CharacterMode::RidingPillion, 0), 0);
        assert_eq!(set_pos_arg(CharacterMode::Normal, 0), 2);
        assert_eq!(set_pos_arg(CharacterMode::Dead, 0), 2);
    }
}

#[cfg(test)]
mod unk_director1_tests {
    use super::unk_director1;

    /// Retail's for the Praetorium (InstanceContent 86, its gauge 58), all four runs in Bob's captures.
    #[test]
    fn the_praetoriums_is_retails() {
        let retail = "000000000000000000000000ffffffffffff000000000000000000003a000000";
        let ours: String = unk_director1(58)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(ours, retail);
    }
}
