use std::io::Cursor;

use binrw::{BinWrite, binrw};
use strum_macros::IntoStaticStr;

use crate::common::{
    ContainerType, DirectorTrigger, DistanceRange, HandlerId, ObjectId, ObjectTypeId,
    read_bool_from, write_bool_as,
};
use crate::ipc::zone::{HousingAppealTag, WaymarkPosition, client::HouseId};

#[binrw]
#[derive(Debug, PartialEq, Clone, IntoStaticStr)]
pub enum ClientTriggerCommand {
    /// The player sheathes/unsheathes their weapon.
    #[brw(magic = 1u32)]
    ToggleWeapon {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        shown: bool,
        unk_flag: u32,
    },

    /// When toggling auto-attack on and off.
    #[brw(magic = 2u32)]
    ToggleAutoAttack {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        on: bool,
        target: ObjectId,
        unk3: u32,
    },

    /// The player looks or stops looking at an actor.
    #[brw(magic = 3u32)]
    SetTarget {
        actor_id: ObjectId,
        /// The client sends value(s) that differ from ObjectTypeKind, so we cannot use it here.
        /// It differs for minions, which the client sends as 2, while 4 is used elsewhere (see ObjectTypeKind).
        actor_type: u32,
    },

    /// The player looks or stops looking at an actor using the soft targetting system.
    #[brw(magic = 4u32)]
    SetSoftTarget,

    /// The client is trying to dismount their current mount.
    #[brw(magic = 101u32)]
    Dismount { sequence: u32 },

    /// The client requests a minion to be summoned.
    #[brw(magic = 102u32)]
    SummonMinion { minion_id: u32 },

    /// The client requests a minion to be despawned.
    #[brw(magic = 103u32)]
    DespawnMinion,

    /// When the player right-clicks their status effect to remove it.
    #[brw(magic = 104u32)]
    ManuallyRemoveEffect {
        effect_id: u32,
        effect_param: u32,
        source_actor_id: ObjectId,
    },

    /// The player's fashion accessory is put away (fork): 109 twice and 110 nine times in Bob's Chronofoil captures; what
    /// sends which isn't known, only that the answer's second number tells them apart.
    #[brw(magic = 109u32)]
    PutAwayOrnament,
    #[brw(magic = 110u32)]
    PutAwayOrnament2,

    /// The client requests to ride pillion with another player.
    #[brw(magic = 106u32)]
    RidePillionRequest {
        /// The target actor to ride with.
        target_actor_id: ObjectId,
        /// The target seat to occupy.
        target_seat_index: u32,
    },

    /// The client accepted a revive, at least from the system.
    /// The dead player chose how to come back: 5 accepts a Raise where they lie, 8 returns to the starting point (Bob's
    /// Chronofoil captures.)
    #[brw(magic = 200u32)]
    AcceptRevive { kind: u32 },

    /// The client is finished zoning.
    #[brw(magic = 201u32)]
    FinishZoning,

    /// The player selects a teleport destination.
    #[brw(magic = 202u32)]
    TeleportQuery {
        aetheryte_id: u32,
        unk1: u32,
        /// TODO: Determine if this is used for anything else than Apartment flag.
        unk2: u32,
        unk3: u32,
        unk4: u32,
    },

    /// The player answers a teleport offer sent by someone in their party.
    #[brw(magic = 203u32)]
    TeleportOfferReply {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        decline_teleport: bool,
    },

    /// Examine menu option on characters.
    #[brw(magic = 300u32)]
    ExamineCharacter { target_actor_id: ObjectId },

    /// The client toggles a sign for their current target.
    #[brw(magic = 301u32)]
    ToggleSign {
        #[brw(pad_after = 12)] // Empty/zeroes
        /// The id of the sign to apply. See the Marker Excel sheet.
        sign_id: u32,
        /// These two unknowns contain data but seemingly don't matter to the server. The server response doesn't repeat these at all.
        unk1: u16,
        unk2: u16,
    },

    /// The client sets a specific title.
    #[brw(magic = 302u32)]
    SetTitle { title_id: u32 },

    /// The client requests the player's unlocked titles.
    #[brw(magic = 303u32)]
    RequestTitleList,

    /// Requests the name of a player by their content ID. Seen used for crafted items.
    #[brw(magic = 305u32)]
    RequestPlayerName,

    /// The client shows an Active Help pop-up. This is triggered *when* it's shown, not when closed.
    #[brw(magic = 306u32)]
    ShownActiveHelp { id: u32 },

    /// The client has seen this cutscene. This is usually followed up by a ToggleCutsceneSeen ACS.
    #[brw(magic = 307u32)]
    SeenCutscene { id: u32 },

    /// The client clears all waymarks.
    #[brw(magic = 313u32)]
    ClearAllWaymarks,

    /// The client begins using the Idle Camera or Group Pose feature.
    #[brw(magic = 314u32)]
    GroupPoseOrIdleCamera {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        on: bool,
        /// 721193 (0x000B0129) in all of retail's.
        unk2: u32,
    },

    /// The client opens the World Visit menu.
    #[brw(magic = 316u32)]
    OpenWorldVisit,

    /// The client places a waymark.
    #[brw(magic = 317u32)]
    PlaceWaymark {
        /// The waymark's id.
        id: u32,
        /// The waymark's position in the world.
        pos: WaymarkPosition,
    },

    /// The client clears a waymark.
    #[brw(magic = 318u32)]
    ClearWaymark {
        /// The waymark's id.
        id: u32,
    },

    /// When the client requests to reset a striking dummy in the UI.
    #[brw(magic = 319u32)]
    ResetStrikingDummy {
        /// The dummy's object id.
        id: ObjectId,
    },

    /// A called retainer's market listing gets a new asking price (Bob's Chronofoil capture of 2026-10-18: slot 0 →
    /// 501 gil.) No reply on retail.
    #[brw(magic = 400u32)]
    SetRetainerMarketPrice { slot: u32, price: u32 },

    /// The player looked at a rank of a Hunting Log (the log, 0-11; the rank, 0-based: only 0 was seen). The server
    /// keeps which were, and the log's last field shows it from then (Bob's Chronofoil captures b23b91ef, `[5, 0]`
    /// with the Conjurer's first open: its mask 0xFFFFFFFF before, 0xFFFFFFFE in the next HuntingLog; c99fe374,
    /// `[10, 0]` for the Immortal Flames'). No reply on retail.
    #[brw(magic = 401u32)]
    ViewHuntingLog { index: u32, rank: u32 },

    /// The client asks for one inventory slot again (after entrusting to or withdrawing from a retainer, the source
    /// slot); answered with that slot's UpdateInventorySlot.
    #[brw(magic = 419u32)]
    RequestInventorySlot {
        #[brw(pad_size_to = 4)] // ContainerType is u16
        container: ContainerType,
        slot: u32,
    },

    /// The armoire's window opens: answered with `ServerZoneIpcData::ArmoireContents` (Bob's Chronofoil capture of
    /// 2026-10-24.)
    #[brw(magic = 423u32)]
    OpenArmoire,

    /// An item goes into the armoire (its Cabinet row); answered with ActorControlSelf ArmoireResult.
    #[brw(magic = 424u32)]
    StoreInArmoire { cabinet_id: u32 },

    /// An item comes out of the armoire (its Cabinet row) into the bags.
    #[brw(magic = 425u32)]
    WithdrawFromArmoire { cabinet_id: u32 },

    /// Sent right after `OpenArmoire`: answered with `ServerZoneIpcData::ArmoireInfo`.
    #[brw(magic = 427u32)]
    OpenArmoireInfo,

    /// Sent after every inventory change (moves, the glamour dresser, the armoire, a used item): retail answers with
    /// ActorControlSelf MapMarkerUpdateBegin (1) and MapMarkerUpdateEnd, the quest markers that depend on items.
    #[brw(magic = 830u32)]
    InventoryChanged,

    /// The client requests materia melding from another player.
    #[brw(magic = 413u32)]
    RequestMateriaMeld { actor_id: ObjectId },

    #[brw(magic = 444u32)]
    OpenChocoboSaddlebag,

    /// The player is preparing to remove materia. Retail sent it for a materia *extraction* (the gear's container and
    /// slot, `[1000, 12]`), with an ActionRequest for action 2469 in the same moment (Bob's Chronofoil capture
    /// abdc2c14 of 2026-12-05); the world server keeps it for that action (`zone_connection/spiritbond.rs`.)
    #[brw(magic = 437u32)]
    PrepareRemoveMateria {
        #[brw(pad_size_to = 4)] // ContainerType is u16
        dst_container_type: ContainerType,
        dst_container_index: u32,
    },

    /// The player is preparing to cast a glamour.
    #[brw(magic = 438u32)]
    PrepareCastGlamour {
        #[brw(pad_size_to = 4)] // ContainerType is u16
        dst_container_type: ContainerType,
        dst_container_index: u32,
        #[brw(pad_size_to = 4)]
        src_container_type: ContainerType,
        src_container_index: u32,
    },

    /// The player is preparing to remove a glamour.
    #[brw(magic = 439u32)]
    PrepareRemoveGlamour {
        #[brw(pad_size_to = 4)] // ContainerType is u16
        dst_container_type: ContainerType,
        dst_container_index: u32,
    },

    /// The client requests repair from another player.
    #[brw(magic = 450u32)]
    RequestRepair { actor_id: ObjectId },

    /// When equipping using the Facewear window.
    #[brw(magic = 455u32)]
    EquipGlasses {
        // Guessed!
        slot: u32,
        id: u32,
    },

    /// The player begins an emote.
    #[brw(magic = 500u32)]
    Emote {
        /// The id of the emote.
        emote: u32,
        /// 0/false = text shown, 1/true = text hidden
        #[brw(pad_before = 4)] // blank
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        hide_text: bool,
    },

    /// The player interrupts their normal emote.
    #[brw(magic = 502u32)]
    EmoteInterrupted,

    /// The player interrupts their looping emote.
    #[brw(magic = 503u32)]
    LoopingEmoteInterrupted,

    /// The player explicitly changed their pose.
    #[brw(magic = 505u32)]
    ChangePose { unk1: u32, pose: u32 },

    /// The client is "reapplying" the existing pose, like after idling.
    #[brw(magic = 506u32)]
    ReapplyPose { unk1: u32, pose: u32 },

    #[brw(magic = 602u32)]
    GimmickJumpLanded {
        /// Index into the GimmickJump Excel sheet.
        gimmick_jump_type: u32,
    },

    #[brw(magic = 606u32)]
    WalkInTriggerFinished { unk1: u32 },

    /// When the player begins swimming. Seems to have no parameters.
    #[brw(magic = 608u32)]
    BeginSwimming,

    /// When the player stops swimming (by going back on land, mounting, etc.). Seems to have no parameters.
    #[brw(magic = 609u32)]
    EndSwimming,

    /// When the player enters an area where mounting is prohibited in a zone that otherwise permits zoning. Commonly seen during Moonfire Faire festivals, and does not seem to have an exit counterpart.
    #[brw(magic = 612u32)]
    EnterMountingProhibitedArea { enabled: u32 },

    /// When the player starts flying on their mount.
    #[brw(magic = 616u32)]
    StartFlying,

    /// When the player starts crafting.
    #[brw(magic = 700u32)]
    BeginCraft {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        end: bool,
        /// Index into Recipe Excel sheet.
        id: u32,
    },

    /// When the player starts fishing.
    #[brw(magic = 701u32)]
    BeginOrEndFishing {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        end: bool,
    },

    /// When the client requests information about a GatheringPoint node that was spawned.
    #[brw(magic = 706u32)]
    RequestGatheringPoint {
        /// Index into the GatheringPoint Excel sheet.
        id: u32,
    },

    /// The player abandons a quest from the journal (fork): the quest's row less 65536.
    #[brw(magic = 800u32)]
    AbandonQuest { quest: u32 },

    /// The client asks after its retainers away from a bell (fork): retail sent the bell's list, 46 times.
    #[brw(magic = 1400u32)]
    RequestRetainers,

    /// The Timers window opened (fork): retail answered with the week's end (ActorControlSelf 336, as to 1301) and the
    /// retainers, once.
    #[brw(magic = 2600u32)]
    RequestTimers,

    /// The client asks after a custom delivery client (fork): their ENpcBase.
    #[brw(magic = 2300u32)]
    AskAfterDeliveryClient { npc: u32 },

    /// Seen right before the server sends DirectorVars etc.
    #[brw(magic = 801u32)]
    ReadyForDirectorVars,

    /// Various triggers related to instanced content.
    #[brw(magic = 808u32)]
    DirectorTrigger {
        handler_id: HandlerId,
        #[br(args(handler_id))]
        trigger: DirectorTrigger,
    },

    /// Start the prepared FATE, through a motivation NPC.
    #[brw(magic = 809u32)]
    StartPreparingFATE {
        /// Index into the Fate Excel sheet.
        fate_id: u32,
        /// ID of the motivation NPC actor.
        motivation_npc_id: ObjectId,
    },

    /// The client asks what a FATE it has been given (`CreateFateContext`) stands at (fork): once for each as it comes
    /// into a zone, and again for each that appears. Retail answers with the FATE's times (if it runs), its state,
    /// its start NPC (if it waits for one) and `FateUpdateTargetableStatus` (Bob's capture 76e7c0c8.)
    #[brw(magic = 810u32)]
    RequestFateState {
        /// Index into the Fate Excel sheet.
        fate_id: u32,
    },

    /// Seen while entering a running FATE. Unsure what it could be used for.
    #[brw(magic = 812u32)]
    EnteredRunningFate {
        /// Index into the Fate Excel sheet.
        fate_id: u32,
    },

    /// The player presses the "Level Sync" button in the UI for FATEs.
    #[brw(magic = 813u32)]
    FateLevelSync {
        /// Index into the Fate Excel sheet.
        fate_id: u32,
        unk1: u32,
    },

    /// The client is requesting to update the type for this actor. Responds with AC FateStartNpc.
    #[brw(magic = 814u32)]
    RequestFateNpc {
        /// The actor in question.
        actor_id: ObjectId,
    },

    /// Sent ahead of the client's `RequestFateState`s as it comes into a zone (and at login): no values, and nothing
    /// in answer on retail (fork: capture 76e7c0c8.)
    #[brw(magic = 816u32)]
    RequestFateStates,

    /// When a player requests an NPC (or player?) to a Triple Triad match.
    #[brw(magic = 815u32)]
    TripleTriadChallenge {
        /// Index into the TripleTriad Excel sheet.
        triple_triad_id: u32,
    },

    /// When a player requests to abandon their instanced content.
    #[brw(magic = 819u32)]
    AbandonContent {
        /// Believe this is 1 for timed out, but I'm unsure.
        unk1: u32,
    },

    /// The client asks how far along an achievement is (Achievement::RequestAchievementProgress in
    /// FFXIVClientStructs.) Answered with `ActorControlCategory::AchievementProgressInfo`.
    #[brw(magic = 1000u32)]
    RequestAchievementProgress { id: u32 },

    /// The client asks for its completed achievements, e.g. when the Achievements window opens
    /// (Achievement::RequestCompletedAchievements.) Answered with `ServerZoneIpcData::Achievements`.
    #[brw(magic = 1001u32)]
    RequestAchievements,

    /// The client asks for its nearly completed achievements: bit 0 for the list shown at login, bit 1 for the
    /// Achievements window's Near Completion page (Achievement::RequestNearCompletionAchievementSlot.)
    #[brw(magic = 1002u32)]
    RequestNearCompletionAchievements { slots: u32 },

    /// The client asks about one achievement by itself, as it arrives in a zone: retail's client asked for 3818 and
    /// 3811 after every zone change and was answered with `ActorControlCategory::AchievementProgress` for each
    /// (`[id, 0, 0, 1]`: not complete, 0 of 1; Bob's Chronofoil captures bb5fb70a and 47ee1e32, 2026-11-17.)
    #[brw(magic = 1011u32)]
    RequestAchievementState { id: u32 },

    /// The Challenge Log asks for one category's entries (the ContentsNote rows' ContentType): `first` is 0 as the
    /// window opens and 1 for a tab pressed (Bob's Chronofoil capture 7a4214b7, 2026-11-17: categories 1 to 5, 8 and
    /// 12.) Answered with the ChallengeLogCategory packet.
    #[brw(magic = 310u32)]
    RequestChallengeLogCategory {
        category: u32,
        #[brw(pad_before = 12)]
        tab_pressed: u32,
    },

    /// The Challenge Log asks for its clock as it opens, right after its first category (capture 7a4214b7.) Answered
    /// with `ActorControlCategory::ChallengeLogTimes`.
    #[brw(magic = 1301u32)]
    RequestChallengeLogTimes,

    /// When a player opens the Shared FATE window.
    #[brw(magic = 1009u32)]
    OpenSharedFATEWindow {
        /// The page index, starting at 0.
        page: u32,
    },

    /// When a player selects "Build Estate Hall" in the Housing submenus.
    #[brw(magic = 1100u32)]
    OpenConstructionPermitSelectionMenu { plot_index: i8 },

    /// When a player selects "Remodel Exterior" in the Housing menu.
    #[brw(magic = 1101u32)]
    OpenRemodelExteriorMenu { plot_index: i8 },

    /// When a player selects "Remodel Interior" in the Housing menu.
    #[brw(magic = 1102u32)]
    OpenRemodelInteriorMenu,

    /// When a player selects "Remove Estate Hall" in the Housing submenus.
    #[brw(magic = 1103u32)]
    OpenRemoveEstateHallMenu { plot_index: i8 },

    /// When the client begins editing a plot in some way (used to notify the server for multiple housing-related submenus).
    #[brw(magic = 1104u32)]
    PlotEditingNotification {
        /// The plot to edit. If it's -1 then the client isn't editing any plot.
        plot_index: i8,
    },

    /// When a player interacts with any Placard in a ward.
    #[brw(magic = 1105u32)]
    RequestPlotPriceInfo {
        /// The zone id of the housing ward.
        zone_id: u32,
        /// 0-based index, so plot number - 1.
        plot_index: u8,
        /// 0-based index, so ward number - 1.
        ward_index: u8,
    },

    /// When a player interacts with an occupied Placard in a ward.
    #[brw(magic = 1106u32)]
    RequestEstateProfile {
        /// The zone id of the housing ward.
        zone_id: u32,
        /// 0-based index, so plot number - 1.
        plot_index: u8,
        /// 0-based index, so ward number - 1.
        ward_index: u8,
    },

    /// The client requests information about a housing ward from an aetheryte's ward selection menu.
    #[brw(magic = 1107u32)]
    RequestHousingWardInfo {
        /// The zone id of the housing ward.
        zone_id: u32,
        /// 0-based index, so ward number - 1.
        ward_index: u32,
    },

    /// When a player selects and confirms the "Relinqusish Land" option in the Housing submenus.
    #[brw(magic = 1108u32)]
    RelinquishPlot {
        #[brw(pad_before = 4)] // Always 0
        plot_index: i8,
    },

    /// When a player selects "Yes" in the "Remove Estate Hall" menu.
    #[brw(magic = 1109u32)]
    RemoveEstateHall {
        #[brw(pad_before = 4)] // Always 0
        plot_index: i8,
    },

    /// The client needs the items of the "Remodel Exterior" menu.
    #[brw(magic = 1110u32)]
    RequestRemodelExteriorInventory { plot_index: i8 },

    /// The client needs the items of the "Remodel Interior" menu.
    #[brw(magic = 1111u32)]
    RequestRemodelInteriorInventory,

    /// The client requests the items in the placed/storeroom tab of the Outdoor Furnishings menu.
    #[brw(magic = 1112u32)]
    RequestOutdoorFurnishingsInventory {
        #[brw(pad_before = 4, pad_after = 3)] // Always 0
        plot_index: i8,
        /// Which housing inventory to access. If true, the client wants the storeroom's inventory, otherwise, the placed furniture.
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        storeroom: bool,
    },

    /// The client removes a piece of furniture from the world and puts it in their inventory or the storeroom.
    // TODO: Research is still ongoing for this one
    #[brw(magic = 1113u32)]
    MoveHousingItemToInventory {
        /// The house's id.
        house_id: HouseId,
        /// The source container to move the item from.
        storage_id: ContainerType,
        unk1: [u8; 2], // likely padding
        /// The slot that contains the desired item.
        slot: u16,
        /// If the item should be moved to the storeroom or not.
        #[br(map = read_bool_from::<u16>)]
        #[bw(map = write_bool_as::<u16>)]
        to_storeroom: bool, // TODO: This might actually just be a u8
    },

    /// When a player selects "Rename Estate" in the Housing submenus.
    #[brw(magic = 1114u32)]
    OpenRenameEstateMenu {
        #[br(map = |x: i64| HouseId::from(x.rotate_left(32)))]
        house_id: HouseId,
    },

    /// When a player selects "Edit Greeting" in the Housing submenus.
    #[brw(magic = 1115u32)]
    OpenEditGreetingMenu {
        #[br(map = |x: i64| HouseId::from(x.rotate_left(32)))]
        house_id: HouseId,
    },

    /// The client requests an estate's short message/greeting from the ward selection menu.
    #[brw(magic = 1116u32)]
    RequestEstateGreeting {
        zone_id: u32,
        plot_index: u8,
        ward_index: u8,
    },

    /// When a player selects "Guest Access Settings" in the Housing submenus.
    #[brw(magic = 1117u32)]
    OpenGuestAccessSettingsMenu {
        #[br(map = |x: i64| HouseId::from(x.rotate_left(32)))]
        house_id: HouseId,
    },

    /// When a player changes either option in the "Guest Access Settings" menu.
    #[brw(magic = 1118u32)]
    UpdateEstateGuestAccessSettings {
        #[br(map = |x: i64| HouseId::from(x.rotate_left(32)))]
        house_id: HouseId,

        #[br(map = read_bool_from::<u8>)]
        #[bw(map = write_bool_as::<u8>)]
        #[brw(pad_after = 1)]
        teleportation: bool,

        #[br(map = read_bool_from::<u8>)]
        #[bw(map = write_bool_as::<u8>)]
        entrance_access: bool,
    },

    /// When a player selects "Estate Tag Settings" in the Housing submenus.
    #[brw(magic = 1119u32)]
    OpenEstateTagMenu {
        #[br(map = |x: i64| HouseId::from(x.rotate_left(32)))]
        house_id: HouseId,
    },

    /// When a player changes any of the tags in the "Estate Tag Settings" menu.
    #[brw(magic = 1120u32)]
    UpdateEstateTags {
        #[br(map = |x: i64| HouseId::from(x.rotate_left(32)))]
        house_id: HouseId,

        /// Not defined as an array since it's in reverse order.
        third_tag: HousingAppealTag,
        second_tag: HousingAppealTag,
        first_tag: HousingAppealTag,
    },

    /// The client requests the furnishing inventory in the placed/storeroom tab of the Indoor Furnishings menu.
    #[brw(magic = 1121u32)]
    RequestIndoorFurnishingsInventory {
        /// Which housing inventory to access. If true, the client wants the storeroom's inventory, otherwise, the placed furniture.
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        storeroom: bool,
    },

    /// The client opens or closes the Outdoor/Interior Furnishings menu.
    #[brw(magic = 1123u32)]
    FurnitureMenuToggled {
        /// If the menu was closed or not.
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        closed: bool,
        /// If closing is true, then this is always 0.
        /// If closing is false, and this is for the Indoor menu, then this is always 0 as well.
        /// If closing is false, and this is for the Outdoor menu, then this is the plot index where the menu was opened
        plot_index: i8,
    },

    /// The client requests to warp to the housing interior's front door.
    #[brw(magic = 1122u32)]
    HousingMoveToFrontDoor,

    /// The client has requested an apartment building's residents list from either an apartment building entrance or an apartment's front door.
    #[brw(magic = 1125u32)]
    RequestApartmentList {
        /// The desired starting index of apartments.
        starting_index: u32,
    },

    /// When a player right clicks an apartment in the list to retrieve its estate info.
    #[brw(magic = 1126u32)]
    RequestApartmentInfo {
        /// The zone id of the housing ward.
        zone_id: u32,
        /// 0-based index, so room number - 1.
        apartment_room_number: u8,
        /// 0-based index, so ward number - 1.
        ward_index: u8,
    },

    /// The client requests the tenants of the Estate when opening either the "Shared Estate Settings" menu or the "Estate Holder Rights Settings" submenu.
    #[brw(magic = 1135u32)]
    RequestEstateTenants {
        /// If true, the client opened the "Estate Holder Rights Settings" submenu, otherwise, the "Shared Estate Settings" menu was opened.
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        estate_holder_rights_submenu: bool,
    },

    /// The client sets the interior settings.
    #[brw(magic = 1137u32)]
    SetInteriorSettings {
        /// See HousingInteriorDetails in housing_interior_furniture.rs for further details, but `level` is actually a level of *darkness*, not light, so this CT is a misnomer, but it's more intuitive to just call it a light level...
        level: u32,
        /// If SSAO should be enabled in this interior for furniture.
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        enable_ssao: bool,
    },

    /// The client places furniture from the storeroom.
    #[brw(magic = 1150u32)]
    PlaceFurnitureFromStoreroom {
        unk1: u8, // Unknown, observed as 0x54/84
        unk2: u8, // Always 1?
        /// Seems to be the current world id.
        world_id: u16,
        /// Seems to be the affected plot's index.
        plot_index: u16,
        /// Seems to be the affected ward's index.
        ward_index: u16,
        /// The source container to retrieve the item from.
        container_type: ContainerType,
        unk3: u16, // Just in case, observed as zeroes but with all this stuff lately, you never know.
        /// The index into the container.
        container_index: u16,
        unk4: u16, // Just in case, observed as zeroes but with all this stuff lately, you never know.
    },

    /// When a player selects "Storeroom Status" in the Housing submenus.
    #[brw(magic = 1151u32)]
    OpenStoreroomStatusMenu {
        #[br(map = |x: i64| HouseId::from(x.rotate_left(32)))]
        house_id: HouseId,
    },

    /// When a player selects "Interior Design" in the Housing submenus.
    #[brw(magic = 1168u32)]
    OpenInteriorDesignMenu { plot_index: i8 },

    /// When a player confirms their change in the "Interior Design" menu.
    #[brw(magic = 1169u32)]
    UpdateEstateInteriorDesign {
        #[brw(pad_after = 3)]
        plot_index: u8,

        /// Index into the HousingRenovation sheet. The new Interior Design to be set.
        new_style_id: u16,
    },

    /// When a player selects and confirms the "Vacate Apartment" option in the Housing submenus.
    #[brw(magic = 1171u32)]
    VacateApartment,

    /// The client requests to repair and item at a mender.
    /// Repairing one item at a mender (Merchant & Mender): its container, slot and item (Bob's Chronofoil capture of
    /// 2026-10-24.)
    #[brw(magic = 1600u32)]
    RepairItem {
        #[brw(pad_size_to = 4)] // ContainerType is u16
        container: ContainerType,
        slot: u32,
        item_id: u32,
    },

    /// A mender's "repair all" for one group of the armoury chest: 0 the weapons (main and off hand), 1 head, body and
    /// hands, 2 waist, legs and feet, 3 earrings and necklaces, 4 bracelets and rings (Bob's capture of 2026-10-24.)
    #[brw(magic = 1601u32)]
    RepairArmouryGroup { group: u32 },

    /// A mender's "repair all" for one container (1000, the gear worn, in Bob's capture of 2026-10-24.)
    #[brw(magic = 1602u32)]
    RepairContainer {
        #[brw(pad_size_to = 4)] // ContainerType is u16
        container: ContainerType,
    },

    /// A command for the chocobo companion (its context menu, the Companion window): a BuddyAction row, 2 Withdraw, 3
    /// Follow, 4 Free Stance, 5 Defender, 6 Attacker, 7 Healer Stance (Bob's Chronofoil capture of 2026-10-24.)
    #[brw(magic = 1700u32)]
    WithdrawCompanion { unk1: u32 },

    /// Puts barding on the chocobo companion (the Companion window): `slot` 0 head, 1 body, 2 legs, `equip` a BuddyEquip
    /// row (Bob's Chronofoil capture of 2026-10-24.)
    #[brw(magic = 1701u32)]
    SetCompanionBarding { slot: u32, equip: u32 },

    /// Learns the chocobo companion's next skill in one of its lines (the Companion window): `line` 0 Defender, 1
    /// Attacker, 2 Healer (Bob's Chronofoil capture of 2026-10-24.)
    #[brw(magic = 1702u32)]
    LearnCompanionSkill { line: u32 },

    /// The client is performing a pet action.
    #[brw(magic = 1800u32)]
    PetAction {
        /// Index into the PetAction Excel sheet.
        action_id: u32,
    },

    /// The client wants to start or stop playing an instrument.
    #[brw(magic = 1820u32)]
    StartOrStopPerforming {
        /// Index into the Perform Excel sheet. If zero, it means to stop performing.
        perform_id: u32,
    },

    /// The client opens the General tab in the Gold Saucer window.
    #[brw(magic = 1850u32)]
    OpenGoldSaucerGeneralTab,

    /// The client challengers another player to a normal match.
    #[brw(magic = 1950u32)]
    ChallengeNormalMatch { unk1: u32, unk2: u32 },

    #[brw(magic = 1980u32)]
    BeginContentsReplay,

    #[brw(magic = 1981u32)]
    EndContentsReplay,

    /// Sent whenever the client tries to begin a Hall of the Novice exercise.
    #[brw(magic = 2050u32)]
    BeginNoviceExercise {
        id: u32, // not specific to a class/job
    },

    /// Sent whenever the client uses the /nastatus command.
    #[brw(magic = 2100u32)]
    ToggleNoviceStatus,

    /// Sent when the "Join Novice Network" button is pressed in the chat window.
    #[brw(magic = 2102u32)]
    JoinNoviceNetwork,

    /// Sent whenever the client requests to duel another player.
    #[brw(magic = 2200u32)]
    RequestDuel {
        /// Whom to duel with.
        actor_id: ObjectId,
    },

    /// Sent whenever the client presses the buttons on the duel dialog.
    #[brw(magic = 2201u32)]
    RequestDuelResponse {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        cancel: bool,
    },

    /// Sent when the duel opponent accepts or rejects the challenge.
    #[brw(magic = 2202u32)]
    DuelDecision {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        decline: bool,
    },

    /// The glamour dresser's window opens: answered with its two pages (`ServerZoneIpcData::GlamourDresser`; Bob's
    /// Chronofoil capture of 2026-10-24.)
    #[brw(magic = 2350u32)]
    OpenGlamourDresser,

    /// An item from the bags or the armoury chest goes into the glamour dresser.
    #[brw(magic = 2351u32)]
    StoreInGlamourDresser {
        #[brw(pad_size_to = 4)] // ContainerType is u16
        container: ContainerType,
        slot: u32,
    },

    /// An item comes back out of the glamour dresser (its index) into the bags.
    #[brw(magic = 2352u32)]
    RestoreFromGlamourDresser { index: u32 },

    /// Asks for the glamour plates (GlamourPlates answers): as the plate list opens at the dresser or in the character
    /// window, and before equipping a gear set linked to a plate. Retail's client always sent 0 (Bob's captures of
    /// 2026-10-24), so `open` doesn't mean open.
    #[brw(magic = 2356u32)]
    ToggleGlamourPlatesWindow {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        open: bool,
    },

    /// The character window's glamour plate list opened (1) or closed (0) to apply one; retail set condition 14 while it
    /// was open (Bob's Chronofoil capture of 2026-10-24.)
    #[brw(magic = 2357u32)]
    ToggleGlamourPlateSelection {
        #[br(map = read_bool_from::<u32>)]
        #[bw(map = write_bool_as::<u32>)]
        open: bool,
    },

    /// Applies a glamour plate (0–19) to the gear worn, from the character window (Bob's capture of 2026-10-24.)
    #[brw(magic = 2358u32)]
    ApplyGlamourPlate { plate: u32 },

    /// The beasts assigned to the Beastmaster's three Battlehorns (XBMPet rows, 0 for none), from the Master's Bestiary:
    /// `[22, 0, 0]`, `[1, 0, 0]` and `[0, 0, 0]` in Bob's Chronofoil capture 65d51be7 (2026-12-29.) That the other two follow
    /// the first is a guess: he had only that one.
    #[brw(magic = 2420u32)]
    AssignBattlehorns { horns: [u32; 3] },

    /// Asks which beasts the Beastmaster has: sent 0.03 s after `ActorControlCategory::BeastLearned`, with nothing in it
    /// (Bob's Chronofoil capture 811cb228 of 2026-12-26.) Answered with `ServerZoneIpcData::Beasts`.
    #[brw(magic = 2421u32)]
    RequestBeasts,

    /// Starts a Materialize event (desynthesis 0x390000, materia extraction 0x390001, aetherial reduction 0x390002,
    /// self-repair 0x390003) on an item. The client's EventHandler vfunc +0x8C8 sends it (2026.10.16): for the first
    /// three `[container, slot, item]` (0x141A1B5C0; retail's desyntheses in Bob's capture of 2026-09-15 match); for
    /// self-repair (0x141C53F80) `[(slot << 16) | 1, container, item]` for one item, `[2, container, 0]` for a
    /// container and `[3, ?, 0]` for the third "repair all" (not seen on retail.)
    #[brw(magic = 2800u32)]
    Materialize {
        handler_id: u32,
        param1: u32,
        param2: u32,
        param3: u32,
    },

    /// The client opens the Mahjong tab in the Gold Saucer window.
    #[brw(magic = 2550u32)]
    OpenGoldSaucerMahjongTab,

    /// The client asks for the Duty Support window for one duty, from its entrance (Sastasha's: CustomTalk 772,
    /// CmnDefSdsEntrance). Answered with `ServerZoneIpcData::DutySupportContent` (Bob's Chronofoil capture of
    /// 2026-10-23: 200, then the window opened.)
    #[brw(magic = 2650u32)]
    OpenDutySupportFor {
        /// Index into the DawnContent Excel sheet.
        dawn_content_id: u32,
    },

    /// The client opens the Trust window.
    #[brw(magic = 2651u32)]
    OpenTrustWindow,

    /// The client opens the Duty Support window.
    #[brw(magic = 2653u32)]
    OpenDutySupportWindow,

    /// The client registers for a content in the Duty Support window.
    #[brw(magic = 2654u32)]
    RegisterDutySupport {
        /// Index into the DawnContent Excel sheet.
        dawn_content_id: u32,
        unk1: u32,
        unk2: u32,
        unk3: u32,
        unk4: u32,
    },

    /// The client asks for its adventurer plate's portrait, e.g. when the Portraits window opens and it doesn't have it
    /// yet. Answered with `ServerZoneIpcData::PortraitsInformation`.
    #[brw(magic = 3200u32)]
    OpenPortraitsWindow,

    /// The client is ready to begin loading a zone.
    #[brw(magic = 3201u32)]
    BeginLoading,

    /// The client rolls an n-sided die with the /random command. If the amount of sides is zero (meaning the player didn't specify any), the server treats it as a 999-sided die.
    #[brw(magic = 9000u32)]
    ZoneDiceRoll {
        // Only the second u32 is used, the others seem unused
        #[brw(pad_before = 4, pad_after = 12)]
        num_sides: u32,
    },

    /// The quest battle prompt's difficulty (the client's command 823, `StartSoloQuestBattle`): 0 Normal, 1 Easy,
    /// 2 Very Easy. The prompt sends 0 as it opens and what was picked as it's confirmed (Bob's and Connor's
    /// Chronofoil captures: 0 before every first attempt; 2 before the retries of quest battle 65 that came with
    /// the Echo, status 239).
    #[brw(magic = 823u32)]
    SoloQuestBattleDifficulty {
        #[brw(pad_after = 16)]
        difficulty: u32,
    },

    /// The client opens the Mogpendium or interacts with the Retainer Bell. A ServerRequestCallbackManager request:
    /// unk1 is the callback slot and unk2 the command. At a summoning bell (Bob's Chronofoil captures of retail): 2
    /// asks for the retainer list, 3 for one retainer's entry (unk3 and unk4 are their ID, high half first), 4 is
    /// answered with ServerRequestReply.
    #[brw(magic = 9003u32)]
    OpenUnk1 {
        unk1: u32,
        unk2: u32,
        unk3: u32,
        unk4: u32,
    },

    /// The client tells us how far in the distance we should see actors.
    #[brw(magic = 9005u32)]
    SetDistanceRange { range: DistanceRange },

    #[doc(hidden)]
    Unknown {
        category: u32,
        unk1: u32,
        unk2: u32,
        unk3: u32,
        unk4: u32,
        unk5: u32,
    },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum ClientTriggerTarget {
    /// Refers to a GameObject.
    Actor(ObjectTypeId),
    /// Refers to a player by their unique content ID.
    ContentId(u64),
    #[default]
    None,
}

fn read_target(id: u64) -> ClientTriggerTarget {
    if let Ok(actor) = ObjectTypeId::try_from(id) {
        ClientTriggerTarget::Actor(actor)
    } else if id > 0 {
        ClientTriggerTarget::ContentId(id)
    } else {
        ClientTriggerTarget::None
    }
}

fn write_target(target: &ClientTriggerTarget) -> u64 {
    match target {
        ClientTriggerTarget::Actor(object_type_id) => {
            let mut cursor = Cursor::new(Vec::new());
            object_type_id.write_le(&mut cursor).unwrap();

            u64::from_le_bytes(cursor.into_inner().try_into().unwrap_or_default())
        }
        ClientTriggerTarget::ContentId(content_id) => *content_id,
        ClientTriggerTarget::None => 0,
    }
}

#[binrw]
#[derive(Debug, Clone)]
pub struct ClientTrigger {
    #[brw(pad_size_to = 24)] // take into account categories without params
    pub trigger: ClientTriggerCommand,
    #[br(map = read_target)]
    #[bw(map = write_target)]
    pub target: ClientTriggerTarget,
}

impl Default for ClientTrigger {
    fn default() -> Self {
        Self {
            trigger: ClientTriggerCommand::SetTarget {
                actor_id: ObjectId::default(),
                actor_type: 0,
            },
            target: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use binrw::BinRead;
    use std::{fs::read, io::Cursor, path::PathBuf};

    use super::*;
    use crate::common::{ObjectId, ObjectTypeId, ObjectTypeKind};

    use crate::client_zone_tests_dir;

    #[test]
    fn read_toggle_sign() {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push(client_zone_tests_dir!("toggle_sign.bin"));

        let buffer = read(d).unwrap();
        let mut buffer = Cursor::new(&buffer);

        let toggle_sign = ClientTrigger::read_le(&mut buffer).unwrap();
        assert_eq!(
            toggle_sign.trigger,
            ClientTriggerCommand::ToggleSign {
                sign_id: 4,
                unk1: 0,
                unk2: 0,
            }
        );
        assert_eq!(
            toggle_sign.target,
            ClientTriggerTarget::Actor(ObjectTypeId {
                object_id: ObjectId(1140471), // Random NPC in New Gridania
                object_type: ObjectTypeKind::EObjOrNpc,
            })
        )
    }

    /// A summoning bell asking for one retainer's entry (client trigger 9003, command 3), as retail's client sent it
    /// (Bob's Chronofoil capture of 2026-09-15.)
    /// Retail's client asking about achievement 3818 as it arrived in a zone (Bob's Chronofoil capture bb5fb70a,
    /// 2026-11-17: client trigger 1011.)
    #[test]
    fn read_request_achievement_state() {
        let mut bytes = vec![0u8; 32];
        bytes[..2].copy_from_slice(&1011u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&3818u32.to_le_bytes());
        let trigger = ClientTrigger::read_le(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(
            trigger.trigger,
            ClientTriggerCommand::RequestAchievementState { id: 3818 }
        );
    }

    /// Retail's client pressing the Challenge Log's second tab (Bob's Chronofoil capture 7a4214b7: client trigger
    /// 310, `[2, 0, 0, 0, 1]`.)
    #[test]
    fn read_request_challenge_log_category() {
        let mut bytes = vec![0u8; 32];
        bytes[..2].copy_from_slice(&310u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&2u32.to_le_bytes());
        bytes[20..24].copy_from_slice(&1u32.to_le_bytes());
        let trigger = ClientTrigger::read_le(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(
            trigger.trigger,
            ClientTriggerCommand::RequestChallengeLogCategory {
                category: 2,
                tab_pressed: 1
            }
        );
    }

    /// What retail answered and Kawari called unknown until 2026-12-28 (Bob's and Connor's Chronofoil captures): quest
    /// 1481 abandoned (5b1bb948), an accessory put away (1aac5be2, 3c680060), the camera on and off (188a140b), a
    /// delivery client asked after (075f502a), the retainers (3c680060).
    #[test]
    fn read_the_once_unknown() {
        let read = |command: u16, params: [u32; 2]| {
            let mut bytes = vec![0u8; 32];
            bytes[..2].copy_from_slice(&command.to_le_bytes());
            bytes[4..8].copy_from_slice(&params[0].to_le_bytes());
            bytes[8..12].copy_from_slice(&params[1].to_le_bytes());
            ClientTrigger::read_le(&mut Cursor::new(&bytes))
                .unwrap()
                .trigger
        };
        for (command, params, expected) in [
            (
                800,
                [1481, 0],
                ClientTriggerCommand::AbandonQuest { quest: 1481 },
            ),
            (109, [0, 0], ClientTriggerCommand::PutAwayOrnament),
            (110, [0, 0], ClientTriggerCommand::PutAwayOrnament2),
            (
                314,
                [1, 721193],
                ClientTriggerCommand::GroupPoseOrIdleCamera {
                    on: true,
                    unk2: 721193,
                },
            ),
            (
                2300,
                [1031801, 0],
                ClientTriggerCommand::AskAfterDeliveryClient { npc: 1031801 },
            ),
            (1400, [0, 0], ClientTriggerCommand::RequestRetainers),
        ] {
            assert_eq!(read(command, params), expected);
        }
    }

    /// Retail's client asking for its beasts (Bob's Chronofoil capture 811cb228: 0x975 and zeros.)
    #[test]
    fn read_request_beasts() {
        let mut bytes = vec![0u8; 32];
        bytes[..2].copy_from_slice(&[0x75, 0x09]);
        let trigger = ClientTrigger::read_le(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(trigger.trigger, ClientTriggerCommand::RequestBeasts);
    }

    /// Retail's as Bob put the sabotender on his First Battlehorn (Chronofoil capture 65d51be7.)
    #[test]
    fn read_assign_battlehorns() {
        let mut bytes = vec![0u8; 32];
        bytes[..2].copy_from_slice(&[0x74, 0x09]);
        bytes[4] = 22;
        let trigger = ClientTrigger::read_le(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(
            trigger.trigger,
            ClientTriggerCommand::AssignBattlehorns { horns: [22, 0, 0] }
        );
    }

    /// Retail's as Bob opened the Conjurer's Hunting Log (Chronofoil capture b23b91ef: the log 5, the rank 0), and
    /// the Immortal Flames' (c99fe374: `0a 00 00 00` in the log's place).
    #[test]
    fn read_view_hunting_log() {
        let bytes: Vec<u8> = [
            0x91, 0x01, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x3e, 0x80,
            0x3e, 0, 0, 0, 0, 0, 0, 0, 0,
        ]
        .to_vec();
        let trigger = ClientTrigger::read_le(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(
            trigger.trigger,
            ClientTriggerCommand::ViewHuntingLog { index: 5, rank: 0 }
        );
    }

    #[test]
    fn read_retainer_entry_request() {
        let bytes: Vec<u8> = [
            0x2b, 0x23, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0x17, 0, 0x78, 0, 0x97, 0xe0, 0xa7, 0x4a, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]
        .to_vec();
        let trigger = ClientTrigger::read_le(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(
            trigger.trigger,
            ClientTriggerCommand::OpenUnk1 {
                unk1: 0,
                unk2: 3,
                unk3: 0x0078_0017,
                unk4: 0x4aa7_e097,
            }
        );
    }
}
