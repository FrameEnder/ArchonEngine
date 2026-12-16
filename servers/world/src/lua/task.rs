use crate::{
    RemakeMode, ToServer, WarpInfo,
    inventory::{CrystalKind, CurrencyKind},
};
use kawari::{
    common::{Position, WarpType},
    ipc::zone::{EventType, GrandCompany, SceneFlags, ServerZoneIpcSegment},
    packet::PacketSegment,
};
use physis::savedata::chardat::CustomizeData;

#[derive(Clone, Debug)]
pub enum LuaTask {
    /// Opens the gathering window of the node being talked to (`ZoneConnection::send_gathering_window`.)
    OpenGatheringWindow,
    /// A gatherer's action was used (`ZoneConnection::use_gathering_action`.)
    GatheringAction {
        action_id: u32,
    },
    ChangeTerritory {
        zone_id: u16,
        exit_position: Option<Position>,
        exit_rotation: Option<f32>,
    },
    /// Where leaving the duty (or quest battle) the player is in sends them, in place of where they entered it from.
    SetDutyExit {
        zone_id: u16,
        position: Position,
        rotation: f32,
    },
    Warp(WarpInfo),
    /// The fork's, kept over upstream's warps (2026-12): Return (`player:return_to_homepoint()`), warp type 7.
    ReturnToHomepoint,
    SetRemakeMode(RemakeMode),
    BeginLogOut,
    FinishEvent {
        nested_args: Vec<i32>,
    },
    UnlockClassJob {
        classjob_id: u8,
    },
    WarpAetheryte {
        aetheryte_id: u32,
        /// The Teleport spell (retail's warp type 4, which ends the teleport animation), rather than an aethernet or
        /// housing move.
        teleport: bool,
    },
    ToggleInvisibility {
        invisible: bool,
    },
    Unlock {
        id: u32,
    },
    UnlockAll,
    UnlockAetheryte {
        id: u32,
        on: bool,
    },
    SetLevel {
        level: u16,
    },
    /// A notice from an event, e.g. a quest's progress pop-up.
    EventNotice {
        handler_id: u32,
        notice_id: u8,
        args: Vec<u32>,
    },
    /// A LogMessage row shown in chat from an event (EventLogMessage, the event's handler with it): retail's after a
    /// talk in Allagan Attire (1094) and Austerities of Wind (1095), their LOGMESSAGE0 (Bob's Kawari Recorder export of
    /// 2026-11-12.)
    EventLogMessage {
        handler_id: u32,
        message_type: u32,
        params: Vec<u32>,
    },
    /// Only the packets of a nested event (EventStart/EventFinish with type Nest, on the current event's target):
    /// retail starts the aetheryte's event inside Close to Home's while attuning. Kawari doesn't run a handler for it.
    NestedEventPacket {
        handler_id: u32,
        start: bool,
    },
    ModifyCurrency {
        id: CurrencyKind,
        amount: i32,
        send_client_update: bool,
    },
    ModifyCrystal {
        id: CrystalKind,
        amount: i32,
        send_client_update: bool,
    },
    GmSetOrchestrion {
        value: bool,
        id: u32,
    },
    ToggleOrchestrion {
        id: u32,
    },
    /// An item an event gives (`ZoneConnection::obtain_event_item`), with retail's log and pop-up.
    ObtainItem {
        id: u32,
        quantity: i32,
    },
    AddItem {
        id: u32,
        quantity: i32,
        send_client_update: bool,
    },
    /// Takes what was handed in through the NPC's trade window (`Inventory::take_handed_in`.)
    TakeHandedInItems,
    /// A LogMessage row in the player's log with one value (ActorControlSelf 517; `player:log_message(id, value)`.)
    LogMessage {
        log_message: u32,
        value: u32,
    },
    /// A key-item trade's items are taken: retail's NpcTradeTaken packet (`player:npc_trade_taken()`.)
    NpcTradeTaken,
    UnlockContent {
        id: u16,
    },
    UnlockAllContent,
    AddExp {
        amount: i32,
    },
    /// An MGP Voucher used: one fewer, and its MGP (`ZoneConnection::redeem_mgp_voucher`.)
    RedeemMgpVoucher {
        item_id: u32,
        mgp: u32,
    },
    StartEvent {
        event_id: u32,
        event_type: EventType,
        event_arg: u32,
    },
    SetInnWakeup {
        watched: bool,
    },
    /// Hands out the Achievement Certificates the player's achievement points are owed (Jonathas.)
    GiveAchievementCertificates,
    ToggleMount {
        id: u32,
    },
    SpawnQuestBattleNpc {
        layout_id: u32,
    },
    /// `player:spawn_quest_escort`.
    SpawnQuestEscort {
        layout_id: u32,
        lines: crate::common::EscortLines,
    },
    /// `player:dismiss_quest_escort`.
    DismissQuestEscort,
    /// A summoning bell was used: its list (scene 0), or scene 1001 without retainers.
    OpenSummoningBell,
    /// Call the retainer with this ID (from the bell's list) and play their menu.
    SummonRetainer {
        id: u64,
    },
    /// Send the called retainer away and play the list again.
    DismissRetainer,
    /// `!retainer hire`.
    HireRetainer {
        name: String,
        classjob: u8,
        level: u8,
    },
    /// `!retainer list`.
    ListRetainers,
    /// Pay the gil for teleporting to this aetheryte from here.
    PayForTeleport {
        aetheryte_id: u32,
    },
    /// An item an enemy dropped, obtained directly (with retail's loot message.)
    ObtainDrop {
        id: u32,
        quantity: i32,
    },
    /// The retainer list as the vocate sends it, carrying the menu choice.
    SendRetainerListAtVocate {
        choice: u32,
    },
    /// Hire the retainer chosen at the vocate (appearance and name from the client), answering the yield.
    HireRetainerAtVocate {
        scene: u16,
        yield_id: u8,
    },
    /// Let a retainer go at the vocate, answering the yield.
    ReleaseRetainerAtVocate {
        id: u64,
        scene: u16,
        yield_id: u8,
    },
    /// ActorControlSelf 152: how many retainers the character has.
    SendRetainerCount,
    /// Turn a condition on or off (e.g. CreatingCharacter while the retainer appearance editor is open.)
    SetCondition {
        condition: kawari::ipc::zone::Condition,
        on: bool,
    },
    /// `!retainer release`.
    ReleaseRetainer {
        name: String,
    },
    ToggleGlassesStyle {
        id: u32,
    },
    ToggleGlassesStyleAll,
    ToggleOrnament {
        id: u32,
    },
    ToggleOrnamentAll,
    /// Complete an achievement (announced), or take it away with `clear`.
    SetAchievement {
        id: u32,
        clear: bool,
    },
    /// Complete every achievement the character meets the requirements of.
    CheckAchievements,
    /// Learn what an item teaches (a mount, an emote or hairstyle by unlock link, a minion…) and use the item up, as
    /// using one does on retail. `kind` is one of `ItemUnlock`'s names (`items/Items.lua` passes them).
    LearnFromItem {
        kind: String,
        id: u32,
        item_id: u32,
    },
    UnlockBuddyEquip {
        id: u32,
    },
    /// An arcade machine's payout, after its event finished (`events/gold_saucer.rs`.)
    PayArcade {
        machine: u32,
        mgp: u32,
    },
    /// Barding given and put on the chocobo companion in every slot (`give_companion_barding`.)
    GiveCompanionBarding {
        id: u32,
    },
    /// A Thavnairian Onion fed to the chocobo companion (`items/ThavnairianOnion.lua`.)
    FeedCompanionOnion {
        item_id: u32,
    },
    UnlockBuddyEquipAll,
    ToggleChocoboTaxiStand {
        id: u32,
    },
    ToggleChocoboTaxiStandAll,
    /// A chocobo porter's ride along ChocoboTaxi `taxi` from its start (`zone_connection/chocobo_taxi.rs`.)
    RideChocoboTaxi {
        taxi: u32,
        position: Position,
        rotation: f32,
    },
    ToggleCaughtFish {
        id: u32,
    },
    ToggleCaughtFishAll,
    ToggleCaughtSpearfish {
        id: u32,
    },
    ToggleCaughtSpearfishAll,
    ToggleTripleTriadCard {
        id: u32,
    },
    ToggleTripleTriadCardAll,
    ToggleAdventure {
        id: u32,
    },
    ToggleAdventureAll,
    ToggleCutsceneSeen {
        id: u32,
        value: bool,
    },
    ToggleCutsceneSeenAll,
    ToggleMinion {
        id: u32,
    },
    ToggleMinionAll,
    ToggleAetherCurrent {
        id: u32,
    },
    ToggleAetherCurrentAll,
    ToggleAetherCurrentCompFlgSet {
        id: u32,
    },
    ToggleAetherCurrentCompFlgSetAll,
    // previously, this was kept as a separate thing apart from tasks
    // but I discovered that this doesn't mix well - for example with play_scene (segment-based) and start_event (task)
    // this is because segments were always sent before tasks and there wasn't strong ordering
    // so be careful when changing this system!
    SendSegment {
        segment: PacketSegment<ServerZoneIpcSegment>,
    },
    // NOTE: this is mostly a workaround in a limitation in the scripting API
    StartTalkEvent,
    AcceptQuest {
        id: u32,
    },
    /// Puts the player on a mount as a quest does (`ZoneConnection::mount_by_event`.)
    MountByEvent {
        mount: u16,
    },
    FinishQuest {
        id: u32,
        /// The optional reward the player picked, as an item id. 0 if there's none.
        optional_item: u32,
    },
    GainStatusEffect {
        effect_id: u16,
        effect_param: u16,
        duration: f32,
    },
    RegisterForContent {
        content_id: u16,
    },
    QuestSequence {
        id: u32,
        sequence: u8,
    },
    QuestVariable {
        id: u32,
        index: u8,
        value: u8,
    },
    CancelQuest {
        id: u32,
    },
    /// Mark a quest completed with no rewards and no scene, as retail does for a quest another one replaces (Lurkers
    /// in the Grotto, 543, completes 464 with it.)
    MarkQuestCompleted {
        id: u32,
    },
    IncompleteQuest {
        id: u32,
    },
    SetHomepoint {
        homepoint: u16,
    },
    JoinContent {
        id: u32,
    },
    JoinQuestBattle {
        id: u32,
        zone_id: u16,
    },
    /// Starts an event action (a progress bar, like when examining something) during the current quest event.
    EventAction {
        id: u32,
    },
    FinishCastingGlamour,
    /// Action 2469 used: the materia extraction ClientTrigger 437 named begins.
    BeginMateriaExtraction,
    PlayScene {
        scene: u16,
        scene_flags: SceneFlags,
        params: Vec<u32>,
    },
    ResumeEvent {
        scene: u16,
        resume_id: u8,
        params: Vec<u32>,
    },
    /// An aetheryte ticket used (`ZoneConnection::teleport_by_ticket`): one used up, then off to the pop range as a
    /// teleport.
    TeleportByTicket {
        item_id: u32,
        territory_id: u16,
        pop_range_id: u32,
    },
    /// A gear coffer opened (`ZoneConnection::open_coffer`): what it holds, a set of pieces per class.
    OpenCoffer {
        item_id: u32,
        contents: Vec<Vec<u32>>,
        /// Its one set is whoever opens it's (a job quest's attire coffer), not chosen by their class.
        for_anyone: bool,
    },
    /// A coffer of one thing out of many opened (`ZoneConnection::open_loot_coffer`): its rows of item, quantity,
    /// high quality and weight.
    OpenLootCoffer {
        item_id: u32,
        loot: Vec<(u32, u32, bool, u32)>,
    },
    ToggleHowTo {
        value: bool,
        id: u32,
    },
    SendMailboxStatus,
    SetGrandCompany {
        company: GrandCompany,
    },
    SetGrandCompanyRank {
        rank: u8,
    },
    /// A promotion at the personnel officer (`ZoneConnection::promote_grand_company`.)
    PromoteGrandCompany,
    /// Names the chocobo companion from the event's text answer (`ZoneConnection::name_companion`.)
    NameCompanion {
        scene: u16,
        yield_id: u8,
    },
    FinishDyeing,
    SetCustomize {
        customize: CustomizeData,
    },
    ToServer(ToServer),
    GoToOldLocation {
        warp_type: WarpType,
    },
    /// The ward chosen at a residential district's zone line (`ActorControlCategory::ResidentialWardChosen`), after
    /// the menu's event has ended.
    ResidentialWardChosen {
        ward: i32,
    },
}
