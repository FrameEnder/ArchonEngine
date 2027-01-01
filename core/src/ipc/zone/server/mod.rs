use binrw::binrw;
use kawari_core_macro::opcode_data;
use physis::savedata::chardat::CustomizeData;

use super::OnlineStatusMask;
pub use super::social_list::{SocialList, SocialListUIFlags, SocialListUILanguages};

mod chara_card;
pub use chara_card::CharaCardData;

mod chara_info;
use chara_info::CharaInfoFromContentIdsData;

mod spawn_player;
pub use spawn_player::SpawnPlayer;

mod status_effect;
pub use status_effect::StatusEffect;

mod update_class_info;
pub use update_class_info::UpdateClassInfo;

mod player_setup;
pub use player_setup::PlayerSetup;

mod player_stats;
pub use player_stats::PlayerStats;

mod actor_control;
pub use actor_control::{
    ActorControl, ActorControlCategory, ActorControlSelf, ActorControlTarget, BaseStat,
    LiveEventType,
};

mod zone_init;
pub use zone_init::{ZoneInit, ZoneInitFlags};

mod spawn_npc;
pub use spawn_npc::{CharacterDataFlag, SpawnNpc};

mod common_spawn;
pub use common_spawn::{
    BattleNpcSubKind, CommonSpawn, DisplayFlag, GameMasterRank, ObjectKind, PlayerSubKind,
};

mod status_effect_list;
pub use status_effect_list::StatusEffectList;

mod weather_change;
pub use weather_change::WeatherChange;

mod container_info;
pub use container_info::ContainerInfo;

mod item_info;
pub use item_info::ItemInfo;

mod event_scene;
pub use event_scene::{EventScene, SceneFlags};

mod event_notice;
pub use event_notice::EventNotice;

mod event_start;
pub use event_start::{EventStart, EventType};

mod action_effect;
pub use action_effect::{
    ActionEffect, ActionEffectFlag, DAMAGE_PAST_U16, DamageElement, DamageKind, DamageType,
    TargetEffect, TargetEffectKind, damage_amount, damage_fields,
};

mod actor_set_pos;
pub use actor_set_pos::ActorSetPos;

mod equip;
pub use equip::Equip;

mod currency_info;
pub use currency_info::CurrencyInfo;

pub use super::config::Config;

mod spawn_object;
pub use spawn_object::SpawnObject;

mod quest_active_list;
pub use quest_active_list::{ActiveQuest, QuestActiveList};

mod effect_result;
pub use effect_result::{EffectEntry, EffectResult};

mod condition;
pub use condition::{Condition, Conditions};

mod chat_message;
pub use chat_message::ChatMessage;

mod free_company;
pub use free_company::FcHierarchy;

mod actor_move;
use crate::common::{
    DeepDungeonRoomFlag, HandlerId, LONG_COMMENT_MAX_LENGTH, ObjectTypeId, Position,
    SHORT_COMMENT_MAX_LENGTH, read_packed_position, read_quantized_rotation, write_packed_position,
    write_quantized_rotation,
};
use crate::constants::{
    ACHIEVEMENT_BITMASK_SIZE, ADVENTURER_PLATE_PORTRAIT_SIZE, AVAILABLE_CLASSJOBS,
    BEASTS_BITMASK_SIZE, COMPLETED_LEGACY_QUEST_BITMASK_SIZE, COMPLETED_LEVEQUEST_BITMASK_SIZE,
    COMPLETED_QUEST_BITMASK_SIZE, COMPLETED_RECIPES_BITMASK_SIZE,
    GATHERED_GATHERING_ITEMS_BITMASK_SIZE, TITLE_UNLOCK_BITMASK_SIZE,
    UNLOCKED_MAP_MARKERS_BITMASK_SIZE,
};
pub use crate::ipc::zone::server::actor_move::ActorMove;

mod server_notice;
pub use server_notice::{ServerNoticeFlags, ServerNoticeMessage};

mod quest_tracker;
pub use quest_tracker::{QuestTracker, TrackedQuest};

mod apartment_list;
pub use apartment_list::{ApartmentList, ApartmentListEntry};

mod house_list;
pub use house_list::{House, HouseExterior, HouseList};

mod housing_ward;
pub use housing_ward::{
    ApartmentBuildingState, HousingWardInfo, HousingWardSummaryItem, HousingWardSummaryItemFlags,
    UpdateMapMarkersForWardDivision, WardDivisionInfo, WardMapInfo, WardMapInfoFlags,
};

mod housing_interior_furniture;
pub use housing_interior_furniture::{
    Furniture, FurnitureList, FurnitureTranslatedForObserver, HousingInteriorDetails,
};

mod estate_profile;
pub use estate_profile::*;

mod plot_acquire_info;
pub use plot_acquire_info::PlotAcquireInfo;

mod trust_information;
pub use trust_information::{TrustContent, TrustInformation};

mod event_resume;
pub use event_resume::EventResume;

mod map_markers;
pub use map_markers::MapMarkers;

mod enmity_list;
pub use enmity_list::{EnmityList, PlayerEnmity};

mod hater_list;
pub use hater_list::{Hater, HaterList};

mod map_effects;
pub use map_effects::MapEffects;

mod marketboard;
pub use marketboard::{
    BoughtMarketBoardItem, MARKETBOARD_HISTORY_ENTRIES, MARKETBOARD_ITEMS_PER_PAGE,
    MARKETBOARD_LISTINGS_PER_PAGE, MarketBoardHistory, MarketBoardHistoryEntry, MarketBoardItem,
    MarketBoardListing,
};

mod linkshell;
pub use linkshell::*;

mod retainer;
pub use retainer::{
    ItemMarketBoardInfo, ItemMarketBoardSummary, PLAYER_RETAINER_ENTRIES, PlayerRetainerEntry,
    PlayerRetainerInfo, RETAINER_STATE_DISMISSED, RETAINER_STATE_HIRED, RETAINER_STATE_SUMMONED,
    RetainerSaleHistory, RetainerState,
};

mod fellowships;
pub use fellowships::*;

mod spawn_treasure;
pub use spawn_treasure::{SpawnTreasure, TreasureKind};

mod mogpendium;
pub use mogpendium::{Mogpendium, MogpendiumCompletionFlags};

mod cross_realm_listing;
pub use cross_realm_listing::{CrossRealmListing, CrossRealmListings};

mod prepare_zoning;
pub use prepare_zoning::{PlayerVisibility, PrepareZoning, PrepareZoningFlag};

mod mail;
pub use mail::{
    AttachedItemInfo, LETTER_MSG_MAX_LENGTH, Letter, LetterPreview, LetterType, MAX_ATTACHMENTS,
    MAX_FRIEND_LETTERS, MAX_MAIL, MAX_MAIL_ATTACHMENTS_STORAGE, MAX_REWARD_LETTERS,
    MAX_SYSTEM_LETTERS, PREVIEW_MSG_MAX_LENGTH,
};

mod aoe_effect;
pub use aoe_effect::AoeEffect;

mod duty_support_information;
pub use duty_support_information::DutySupportInformation;

mod walk_in_event;
pub use walk_in_event::{WalkInEvent, WalkInEventType};

mod dice_roll_result;
pub use dice_roll_result::ZoneDiceRollResult;

mod event_log_message;
pub use event_log_message::EventLogMessage;

mod owned_housing;
pub use owned_housing::OwnedHousing;

mod inventory_action_ack;
pub use inventory_action_ack::{InventoryActionAck, InventoryActionAckAction, TradingAction};

mod update_house;
pub use update_house::UpdateHouse;

mod housing_estate_name;
pub use housing_estate_name::HousingEstateName;

mod housing_estate_guest_access_settings;
pub use housing_estate_guest_access_settings::HousingEstateGuestAccessSettings;

mod housing_estate_tenants;
pub use housing_estate_tenants::{EstateTenant, HousingEstateTenants};

mod housing_estate_tags;
pub use housing_estate_tags::HousingEstateTags;

mod housing_estate_rightholders;
pub use housing_estate_rightholders::HousingEstateRightsholders;

mod log_message_text_parameters;
pub use log_message_text_parameters::LogMessageTextParameters;

mod log_message_target_text_parameters;
pub use log_message_target_text_parameters::LogMessageTargetTextParameters;

use crate::common::{
    CHAR_NAME_MAX_LENGTH, ContainerType, ItemOperationKind, ObjectId, read_bool_from, read_string,
    write_bool_as, write_string,
};
pub use crate::ipc::zone::black_list::{Blacklist, BlacklistedCharacter};
use crate::opcodes::ServerZoneIpcType;
use crate::packet::IpcSegment;
use crate::packet::ServerIpcSegmentHeader;

use crate::ipc::{
    chat::ChatChannel,
    zone::{
        DutyFinderSetting, PartyMemberEntry, PartyMemberPositions, PartyUpdateStatus,
        StrategyBoard, StrategyBoardUpdate, WaymarkPlacementMode, WaymarkPosition, WaymarkPreset,
    },
};

use crate::ipc::zone::social_list::{FriendGroupIconInfo, GrandCompany};
use crate::ipc::zone::{
    ActionType, HousingEstateGreeting, InviteReply, InviteType, InviteUpdateType, SearchInfo,
};

pub type ServerZoneIpcSegment =
    IpcSegment<ServerIpcSegmentHeader<ServerZoneIpcType>, ServerZoneIpcType, ServerZoneIpcData>;

#[opcode_data(ServerZoneIpcType)]
#[binrw]
#[br(import(magic: &ServerZoneIpcType, size: &u32))]
#[derive(Debug, Clone)]
pub enum ServerZoneIpcData {
    InitResponse {
        /// The actor id of the player logging in.
        #[brw(pad_before = 8, pad_after = 4)] // empty
        actor_id: ObjectId,
    },
    ZoneInit(ZoneInit),
    ActorControlSelf(ActorControlSelf),
    PlayerStats(PlayerStats),
    PlayerSetup(PlayerSetup),
    UpdateClassInfo(UpdateClassInfo),
    SpawnPlayer(SpawnPlayer),
    LogOutComplete {
        unk: [u8; 8],
    },
    ActorSetPos(ActorSetPos),
    ServerNoticeMessage(ServerNoticeMessage),
    PrepareZoning(PrepareZoning),
    ActorControl(ActorControl),
    ActorMove(ActorMove),
    SocialList(SocialList),
    SpawnNpc(SpawnNpc),
    StatusEffectList(StatusEffectList),
    WeatherId(WeatherChange),
    UpdateItem(ItemInfo),
    ContainerInfo(ContainerInfo),
    EventResume2(#[brw(args { max_params: 2 } )] EventResume),
    EventResume4(#[brw(args { max_params: 4 } )] EventResume),
    EventResume8(#[brw(args { max_params: 8 } )] EventResume),
    /// Resumes a scene with 9 to 16 parameters (fork: the Gold Saucer's staged arcade games, Bob's Chronofoil capture
    /// deaf7e28.)
    EventResume16(#[brw(args { max_params: 16 } )] EventResume),
    EventScene2(#[brw(args { max_params: 2 } )] EventScene),
    EventScene4(#[brw(args { max_params: 4 } )] EventScene),
    EventScene8(#[brw(args { max_params: 8 } )] EventScene),
    EventScene16(#[brw(args { max_params: 16 } )] EventScene),
    EventScene32(#[brw(args { max_params: 32 } )] EventScene),
    EventScene64(#[brw(args { max_params: 64 } )] EventScene),
    EventScene128(#[brw(args { max_params: 128 } )] EventScene),
    EventScene255(#[brw(args { max_params: 255 } )] EventScene),
    EventNotice2(#[brw(args { max_args: 2 } )] EventNotice),
    EventNotice4(#[brw(args { max_args: 4 } )] EventNotice),
    EventStart(EventStart),
    UpdateHpMpTp {
        /// The new health point value.
        hp: u32,
        /// The new resource point value.
        mp: u16,
        /// The maximum MP (Bob's Chronofoil captures: 10000 for players.)
        max_mp: u16,
    },
    ActionEffect1(#[brw(args { max_targets: 1 } )] ActionEffect),
    Equip(Equip),
    DeleteActor {
        /// The index into the client-side object pool.
        spawn_index: u8,
        /// The ID of the actor being deleted.
        #[brw(pad_before = 3)] // padding
        actor_id: ObjectId,
    },
    EventFinish {
        /// ID of this event.
        handler_id: HandlerId,
        /// Type of this event.
        event_type: EventType,
        /// Arbitrary value.
        result: u8,
        /// Arbitrary value.
        #[brw(pad_before = 2)] // padding
        #[brw(pad_after = 4)] // padding
        arg: u32,
    },
    Condition(Conditions),
    ActorControlTarget(ActorControlTarget),
    CurrencyCrystalInfo(CurrencyInfo),
    Config(Config),
    InventoryActionAck(InventoryActionAck),
    PingSyncReply {
        timestamp: u32,
        #[brw(pad_after = 24)]
        transmission_interval: u32,
    },
    QuestCompleteList {
        /// Bitmask of completed quests.
        #[br(count = COMPLETED_QUEST_BITMASK_SIZE)]
        #[brw(pad_size_to = COMPLETED_QUEST_BITMASK_SIZE)]
        completed_quests: Vec<u8>,
        #[brw(pad_after = 1)] // unused I guess
        #[br(count = UNLOCKED_MAP_MARKERS_BITMASK_SIZE)]
        #[brw(pad_size_to = UNLOCKED_MAP_MARKERS_BITMASK_SIZE)]
        unlocked_map_markers: Vec<u8>,
    },
    UnkResponse2 {
        #[brw(pad_after = 7)]
        unk1: u8,
    },
    InventoryTransaction {
        /// This is later reused in InventoryTransactionFinish, so it might be some sort of sequence or context id, but it's not the one sent by the client.
        sequence: u32,
        /// Same as the one sent by the client, not the one that the server responds with in InventoryActionAck!
        operation_type: ItemOperationKind,
        src_actor_id: ObjectId,
        #[brw(pad_size_to = 4)]
        src_storage_id: ContainerType,
        src_container_index: u16,
        #[brw(pad_before = 2)]
        src_stack: u32,
        src_item_id: u32,

        /// The player for a move between two of their slots (a gearset's), 0xE000_0000 (no actor) otherwise.
        dst_actor_id: ObjectId,
        /// The destination container: a u32 on retail, its low half here (fork: every gearset of Bob's Chronofoil
        /// captures has the container in the low half and 0 in the high half, e.g. `0x0000_0DAC`; Kawari had read the
        /// halves as two containers and sent the Equipped container in the low one for every gearset move.)
        /// DiscardingItemSentinel when there's none (discards, updates), with `dst_storage_high` 0xFFFF.
        dst_storage_id: ContainerType,
        /// The container's high half: 0, or 0xFFFF with DiscardingItemSentinel.
        dst_storage_high: u16,
        dst_container_index: u16,
        /// For a gearset's moves, what each side holds afterwards: the destination's stack and item (retail's); zero
        /// otherwise.
        #[brw(pad_before = 2)]
        dst_stack: u32,
        dst_item_id: u32,
    },
    InventoryTransactionFinish {
        /// Same sequence value as in InventoryTransaction.
        sequence: u32,
        /// Repeated sequence value. No, it's not a copy-paste error.
        sequence_repeat: u32,
        /// The operation that's finishing.'
        operation_type: ItemOperationKind,
        /// Seems to be empty.
        unk1: u8,
        /// Number of preceding InventoryTransaction packets, plus this one.
        packet_count: u8,
        /// Seems to be empty.
        unk2: u8,
        /// Seems to be empty.
        unk3: u8,
    },
    /// The client's handler (ClientStructs' `PacketDispatcher.HandleQueueUpdatePacket`, `QueueUpdatePacket`) reads
    /// every field below; the layout is from what it reads (`kawari-opcodescan layouts`, 2026.10.16).
    ContentFinderUpdate {
        /// The queue's state (ContentsFinderQueueState):
        /// 0 = Nothing happens
        /// 1 = Reserving server
        /// 2 = again? ^
        /// 3 = duty ready
        /// 4 = checking member status
        /// nothing appears to happen above 5
        state1: u8,
        /// The class you registered with. Index into the ClassJob Excel sheet.
        classjob_id: u8,
        /// The languages queued for (the client reads one byte.)
        #[brw(pad_after = 5)]
        language_flags: u8,
        duty_settings: DutyFinderSetting,
        /// The roulette queued for (0 for none.)
        #[brw(pad_after = 2)]
        roulette_id: u8,
        /// Whether the queue has just begun (the client reads it as a bool.)
        began_queue: u8,
        /// The content IDs you registered for. Index into the ContentFinderCondition Excel sheet. The client reads each
        /// as a u32 (they were u16s here, so a second duty landed in the first one's upper half.)
        content_ids: [u32; 5],
    },
    ContentFinderFound {
        /// The queue's state (ContentsFinderQueueState; `ContentsFinderNotificationPacket.QueueState`): 3 when a duty has
        /// popped.
        queue_state: u8,
        unk1: [u8; 7],
        duty_settings: DutyFinderSetting,
        unk2: [u8; 12],
        /// The content ID that popped. Index into the ContentFinderCondition Excel sheet.
        content_id: u16,
        unk3: [u8; 10],
    },
    SpawnObject(SpawnObject),
    ActorGauge {
        /// The class (ideally the one you actually are) to update the gauge for. Index into the ClassJob Excel sheet.
        classjob_id: u8,
        /// Arbitrary class-specific data.
        data: [u8; 15],
    },
    FreeCompanyInfo {
        unk: [u8; 80],
    },
    TitleList {
        /// Bitmask of unlocked titles.
        #[br(count = TITLE_UNLOCK_BITMASK_SIZE)]
        #[brw(pad_size_to = TITLE_UNLOCK_BITMASK_SIZE)]
        unlock_bitmask: Vec<u8>,
    },
    QuestActiveList(QuestActiveList),
    LevequestCompleteList {
        /// Bitmask of completed levequests.
        #[br(count = COMPLETED_LEVEQUEST_BITMASK_SIZE)]
        #[brw(pad_size_to = COMPLETED_LEVEQUEST_BITMASK_SIZE)]
        completed_levequests: Vec<u8>,
        #[br(count = 6)]
        #[brw(pad_size_to = 6)]
        unk2: Vec<u8>,
    },
    EventLogMessage2(#[brw(args { max_params: 2 } )] EventLogMessage),
    EventLogMessage4(#[brw(args { max_params: 4 } )] EventLogMessage),
    UpdateInventorySlot(ItemInfo),
    EffectResult(EffectResult),
    ContentFinderCommencing {
        unk1: [u8; 24],
    },
    StatusEffectList3 {
        /// List of status effects.
        status_effects: [StatusEffect; 30],
    },
    CrossworldLinkshells {
        /// List of cross-world linkshells.
        #[brw(pad_before = 8)] // Seems to be empty/zeroes
        #[br(count = CrossworldLinkshell::COUNT)]
        #[brw(pad_size_to = CrossworldLinkshell::COUNT * CrossworldLinkshell::SIZE)]
        linkshells: Vec<CrossworldLinkshell>,
    },
    SetSearchInfo(SearchInfo),
    Blacklist(Blacklist),
    WalkInEvent(WalkInEvent),
    GrandCompanyInfo {
        /// Which Grand Company this player is affiliated with.
        active_company_id: GrandCompany,
        /// Maelstrom rank.
        maelstrom_rank: u8,
        /// Twin Adder rank.
        twin_adder_rank: u8,
        /// Immortal Flames rank.
        #[brw(pad_after = 4)]
        immortal_flames_rank: u8,
    },
    CraftingLog {
        #[brw(pad_after = 7)] // unaccounted for in the CS size
        #[br(count = COMPLETED_RECIPES_BITMASK_SIZE)]
        #[brw(pad_size_to = COMPLETED_RECIPES_BITMASK_SIZE)]
        bitmask: Vec<u8>,
    },
    GatheringLog {
        #[brw(pad_after = 2)] // unaccounted for in the CS size
        #[br(count = GATHERED_GATHERING_ITEMS_BITMASK_SIZE)]
        #[brw(pad_size_to = GATHERED_GATHERING_ITEMS_BITMASK_SIZE)]
        bitmask: Vec<u8>,
    },
    Fellowships {
        unk1: [u8; 808],
    },
    DailyQuests {
        unk1: [u8; 56],
    },
    DailyQuestRepeatFlags {
        unk1: [u8; 8],
    },
    Linkshells {
        /// List of linkshells.
        #[br(count = LinkshellEntry::COUNT)]
        #[brw(pad_size_to = LinkshellEntry::SIZE * LinkshellEntry::COUNT)]
        shells: Vec<LinkshellEntry>,
    },
    ChatMessage(ChatMessage),
    LocationDiscovered {
        map_part_id: u32,
        map_id: u32,
    },
    Mount {
        /// Index into the Mount Excel sheet.
        id: u16,
        unk1: [u8; 14],
    },
    SetOnlineStatus(OnlineStatusMask),
    FreeCompanyGreeting {
        unk: u8, // TODO: What is this? Seems to commonly be 0x01 or 0x02. Could this opcode be used as a general updater? Needs more research.
        #[brw(pad_size_to = LONG_COMMENT_MAX_LENGTH)]
        #[br(count = LONG_COMMENT_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 6)]
        message: String,
    },
    CharaInfoFromContentIds {
        #[brw(pad_before = 8)] // empty
        #[br(count = 10)]
        #[brw(pad_size_to = 10 * CharaInfoFromContentIdsData::SIZE)]
        info: Vec<CharaInfoFromContentIdsData>,
    },
    InviteCharacterResult {
        /// The invited character's content id.
        content_id: u64,
        /// The pre-defined LogMessage to display. 0 seems to indicate no errors, and the client will display a default message such as "You invite \[name\] to a party."
        message_id: u16,
        #[brw(pad_before = 2)]
        /// The invited character's home world id.
        world_id: u16,
        /// The type of social invite that was sent.
        invite_type: InviteType,
        unk1: u8, // TODO: What is this?
        /// The invited character's name.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        character_name: String,
    },
    InviteReplyResult {
        content_id: u64,
        #[brw(pad_before = 4)]
        invite_type: InviteType,
        response: InviteReply,
        unk1: u8,
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 1)]
        character_name: String,
    },
    InviteUpdate {
        sender_account_id: u64,
        #[brw(pad_after = 8)] // empty
        sender_content_id: u64,
        expiration_timestamp: u32, // usually the packet's timestamp + 300
        world_id: u16,
        #[brw(pad_after = 1)] // Pretty sure this is empty
        invite_type: InviteType,
        update_type: InviteUpdateType,
        unk1: u8, // TODO: Usually 1? What is this?
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 6)] // empty
        sender_name: String,
    },
    /// This opcode informs the client about members leaving, joining, going offline, if the party is disbanding, and even handles ready checking directly within it. When a ready check is initiated, the target_content_id field is treated differently and used to keep track of the party's votes. While further information can be found below on the unk2 field, most of this process is described in more detail in party_misc.rs, on the ReadyCheckReply struct.
    PartyUpdate {
        execute_account_id: u64,
        target_account_id: u64,
        execute_content_id: u64,
        target_content_id: u64,
        unk1: u8, // TODO: Usually 1? What is this?
        /// This field seems to control what "mode" the target_content_id field operates in. During ready checks, this field is set to zero, and 2 otherwise. It's unclear at this time what 2 represents. When this field is set to zero, the client seems to treat the target_content_id as a pseudo-array of 8 bytes that indicate the party's yes or no votes for ready checks.
        unk2: u8,
        update_status: PartyUpdateStatus,
        unk3: u8, // TODO: Usually 2? What is this?
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        execute_name: String,
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 3)] // empty
        target_name: String,
    },
    PartyList {
        #[br(count = PartyMemberEntry::NUM_ENTRIES)]
        #[brw(pad_size_to = PartyMemberEntry::NUM_ENTRIES * PartyMemberEntry::SIZE)]
        members: Vec<PartyMemberEntry>,
        party_id: u64,
        party_chatchannel: ChatChannel,
        leader_index: u8,
        #[brw(pad_after = 6)]
        member_count: u8,
    },
    PartyMemberPositions(PartyMemberPositions),
    /// The main scenario quest underway, for the Scenario Guide: the client's handler puts it (and nothing else) in
    /// the guide. Retail sent it as a main scenario quest was taken (1,386 of 1,388 times) and at login or as another was
    /// done with one underway, never for any other quest (601 taken; 390 Chronofoil captures up to 2026-12-30.) A quest
    /// that isn't in the ScenarioTree sheet stops the guide: it neither follows the class nor drops a finished quest until
    /// the next of these packets or a login.
    AcceptQuest {
        /// Row ID - 65535
        quest_id: u32,
        /// The main scenario quest completed last, 0 as one is taken.
        last_completed: u32,
    },
    UpdateQuest {
        // TODO: index into what?
        #[brw(pad_after = 3)]
        index: u8,
        #[brw(pad_after = 4)] // seems empty
        quest: ActiveQuest,
    },
    FinishQuest {
        /// Row ID - 65535
        quest_id: u16,
        flag1: u8,
        #[brw(pad_after = 4)]
        flag2: u8,
    },
    /// Fork: the smallest of the family (one or two markers), which upstream doesn't name.
    UpdateMapMarkers2(#[brw(args { max_params: 2 } )] MapMarkers),
    UpdateMapMarkers4(#[brw(args { max_params: 4 } )] MapMarkers),
    UpdateMapMarkers8(#[brw(args { max_params: 8 } )] MapMarkers),
    UpdateMapMarkers16(#[brw(args { max_params: 16 } )] MapMarkers),
    UpdateMapMarkers32(#[brw(args { max_params: 32 } )] MapMarkers),
    QuestTracker(QuestTracker),
    HouseList(HouseList),
    HousingWardInfo(HousingWardInfo),
    EstateProfile(EstateProfile),
    PlotAcquireInfo(PlotAcquireInfo),
    HousingEstateGreeting(HousingEstateGreeting),
    SupportDeskNotification {
        unk1: [u8; 16],
    },
    /// The Scenario Guide's main scenario step (fork: retail's layout, Bob's Chronofoil captures b8432613, c99fe374 and
    /// cc62ad94: sent at login and as each main scenario quest is completed, not when one is accepted.)
    ScenarioGuide {
        /// The main scenario quest completed last (quest IDs are Row ID - 65536.) The client shows its ScenarioTree
        /// row's Addon text when it has one: A Hero in the Making's is "Select a Grand Company".
        last_completed: u32,
        /// The quests that follow it, up to three (the three Grand Companies' The Company You Keep after A Hero in the
        /// Making), the rest zero. The next job quest is automatically determined.
        #[brw(pad_after = 2)]
        next_quests: [u16; 3],
        /// Each next quest's IssuerLocation (a Level row), where the map centres on.
        #[brw(pad_after = 8)] // always empty on retail
        issuer_locations: [u32; 3],
    },
    LegacyQuestList {
        #[br(count = COMPLETED_LEGACY_QUEST_BITMASK_SIZE)]
        #[brw(pad_size_to = COMPLETED_LEGACY_QUEST_BITMASK_SIZE)]
        bitmask: Vec<u8>,
    },
    DirectorVars {
        /// ID of this director.
        handler_id: HandlerId,
        flag: u8,
        branch: u8,
        data: [u8; 10],
        unk1: u16,
        unk2: u16,
        unk3: u16,
        unk4: u16,
    },
    UnkDirector1 {
        unk: [u8; 32],
    },
    PartyMemberPortraits {
        unk: [u8; 184],
    },
    FieldMarkerPreset(WaymarkPreset),
    DeleteObject {
        /// Index into the client-side object spawn pool.
        #[brw(pad_after = 7)] // padding
        spawn_index: u8,
    },
    GoldSaucerInformation {
        unk: [u8; 40],
    },
    ClearContentFinder {
        unk: [u8; 16],
    },
    TrustInformation(TrustInformation),
    DutySupportInformation(DutySupportInformation),
    /// The adventurer plate's portrait (the reply to `ClientTriggerCommand::OpenPortraitsWindow`), as the client
    /// sent it in `ClientZoneIpcData::SetAdventurerPlatePortrait`. The client copies it into CharaCard's
    /// CurrentBannerData (FFXIVClientStructs' BannerData): first byte set when there is one, then the expression,
    /// lighting, pose, camera, background, frame and decoration.
    PortraitsInformation {
        #[br(count = ADVENTURER_PLATE_PORTRAIT_SIZE)]
        #[brw(pad_size_to = ADVENTURER_PLATE_PORTRAIT_SIZE)]
        #[brw(pad_after = 4)]
        portrait: Vec<u8>,
    },
    /// Loot (Bob's Chronofoil captures): `kind` 3 an item obtained directly (who, item, count), 9 gil (amount), 0 a
    /// need/greed roll and 1 its winner (who, 1 need / 2 greed, roll, item, count), 7 someone cast a lot, 2 and 8
    /// can't obtain (self, item, count, reason.)
    LootMessage {
        kind: u32,
        params: [u32; 7],
    },
    /// A Mini Cactpot ticket just bought (fork: Bob's Chronofoil capture deaf7e28, the three of 2026-10-29): the broker's
    /// handler, two zero bytes, 19 and 23 (the payout table's length and the last sum, as retail sent them), the day it's
    /// for, the cell already showing (row, column, its number), then what each sum of a line pays, 6 to 24. Until
    /// 2026-10-30 the 19 and 23 came before the two zeros, and the client never opened the ticket (Bob's bundle
    /// 20261030-102912: stuck in the broker's talk.)
    /// Sent as Air Force One ends, before its result (fork: Bob's Chronofoil captures deaf7e28 and 2c98f9e8, the same 40
    /// bytes both times though the scores weren't; what it says isn't known.)
    RideShootingEnd {
        unk: [u8; 40],
    },
    /// Walks the player towards an actor whatever they do, until `ForcedMoveEnd` (fork: opcode 132 on 2026.10.16, Bob's
    /// Chronofoil captures of Haukke Manor, 2026-11-02 and -03): what a Seduced status does. Retail sent `[4, the boss]`
    /// to each player Lady Amandine's Beguiling Mist (28643) hit, and their client walked them to her at about 3.5 yalms
    /// a second. The client's handler stores `speed` as a float and the target in its movement controller.
    ForcedMoveTowards {
        speed: u8,
        #[brw(pad_before = 3)]
        target_id: ObjectId,
    },
    /// Ends `ForcedMoveTowards`, giving the player their controls back (fork: opcode 166 on 2026.10.16, 3.0 s after it
    /// on retail; 8 bytes of zeros.)
    ForcedMoveEnd {
        unk: [u8; 8],
    },
    /// What a FATE stands at (fork): the answer to ClientTrigger 812 as the client comes into it (0.05 to 0.07 s
    /// later), and sent to those in it with each of its enemies' Defeated, which is what moves the client's progress
    /// (29 kills in Bob's capture 76e7c0c8, each with one; the FateUpdates every 1.33 s alone didn't on Kawari: Bob's
    /// marks of 2026-12-19.) The Fate row, its progress in percent, and how many enemies it is to defeat: 15 for FATE
    /// 555's fifteen and for 267, 12 for 321, 332 and 560, 1 for 322, 561 and 637, 0 for 334, 370, 556, 562 and 642
    /// (Bob's Chronofoil captures, 14 FATEs; which of those are boss FATEs and which have nothing to defeat is read
    /// off the numbers, not checked against the FATEs.) Then how many are left of what it is to keep whole, and a byte
    /// at 13 (5 for 267, 1 for 332 and 560; 0 for 555), not known. The rest was zeros.
    FateStatus {
        fate_id: u16,
        progress: u8,
        enemies: u8,
        /// How many are left of what the FATE is to keep whole (FATE 466's four, Bob's capture d38c4cc8 of 2026-12-30.)
        #[brw(pad_after = 8)]
        left_whole: u8,
        /// Not known: a FATE's is the same every time (`fate_schedule::own_byte`.)
        #[brw(pad_after = 2)]
        own: u8,
    },
    /// Sent to a player with the Defeated of the first enemy of a FATE they defeat, ahead of that kill's `FateStatus`
    /// (fork: Bob's capture 76e7c0c8, once in each of his two runs of FATE 555): the Fate row, then zeros. Taken to
    /// be the FATE counting them in.
    FateTakingPart {
        #[brw(pad_after = 14)]
        fate_id: u16,
    },
    /// Starts a chocobo porter's ride (fork: Bob's Chronofoil captures cc62ad94, 1fac2416 and 2528a32d, all nine rides):
    /// the ChocoboTaxi row and, taken to be its Location (retail's 25 and 3792350, 56 and 3686766, 57 and 4011314), the
    /// row's Location column. The client rides the route itself and says where it is (`ChocoboTaxiCheckpoint`) and when
    /// it's there (`ChocoboTaxiArrived`.)
    ChocoboTaxiStart {
        taxi: u32,
        #[brw(pad_after = 8)]
        location: u32,
    },
    LotteryDailyBoard {
        handler_id: HandlerId,
        #[brw(pad_before = 2)]
        payouts_len: u8,
        last_sum: u8,
        day: u32,
        row: u32,
        column: u32,
        number: u32,
        #[brw(pad_after = 36)]
        payouts: [u32; 19],
    },
    /// The chocobo companion's name as the server took it, sent right before resuming the event that asked for it
    /// (fork: Bob's Chronofoil captures 0845b9a2 and bab8c255, My Little Chocobo: 0, then the name.)
    CompanionName {
        unk: u8,
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 7)]
        name: String,
    },
    /// Sent before every RetainerState and after a retainer's containers (Bob's 2026-10-18 capture): zeros, or
    /// `market_changed` 1 before sending away a retainer whose market listings changed.
    RetainerStateNotice {
        unk: u32,
        market_changed: u32,
    },
    /// The answer to `OpenDutySupportFor`: the duty (DawnContent) the Duty Support window opens at, then 0 (Bob's
    /// Chronofoil capture of 2026-10-23, at Sastasha's entrance: 200, 0.)
    DutySupportContent {
        dawn_content_id: u32,
        unk: u32,
    },
    /// The gathering points' phases: one byte per phase slot, picking which of a point's positions the client shows
    /// (the phase modulo how many it has; QuestManager +0x7AC, read by 7.57 `0x140E8E8F0`.) Retail sends it once at
    /// login, with values 0-5 that differ every time (Bob's Chronofoil captures: 42 logins.)
    GatheringPointPhases {
        phases: [u8; 160],
    },
    /// What each progress and quality action would do now, for the Synthesis window (Bob's Chronofoil capture of
    /// 2026-10-24: before the window opens and after every step; 7.57's handler hands it to agent 0x178.)
    CraftingActionPreviews {
        #[brw(pad_after = 4)]
        actions: [CraftingActionPreview; 21],
    },
    /// A recipe made for the first time: one byte of the completed recipes bitmask (`CraftingLog`'s), which the
    /// client stores as is (7.57's handler at 0x140B52C90; Bob's Chronofoil capture of 2026-10-24: recipe 3812 sent
    /// index 476, value 0x08.)
    RecordCraftingLog {
        /// Index into the bitmask.
        index: u16,
        /// The byte's new value.
        #[brw(pad_after = 5)] // unused
        value: u8,
    },
    /// How many gathers in a row at this node have succeeded so far (1, 2, 3…; 0 when the node's window closes. Bob's
    /// Chronofoil capture of 2026-10-24; 7.57's HandleGatheringSuccessfulChainCountPacket.)
    GatheringChainCount {
        #[brw(pad_after = 4)]
        count: u32,
    },
    /// One page of the glamour dresser (400 of its 800 items; the client asks with ClientTrigger 2350 and retail sent
    /// pages 0 and 1. 7.57 copies them into MirageManager's PrismBoxItemIds and stains.) HQ items are their ID +
    /// 1,000,000.
    GlamourDresser {
        page: u32,
        item_ids: [u32; 400],
        stain0: [u8; 400],
        #[brw(pad_after = 4)]
        stain1: [u8; 400],
    },
    /// The 20 glamour plates (the client asks with ClientTrigger 2356; MirageManager's GlamourPlates.)
    GlamourPlates {
        plates: [GlamourPlate; 20],
    },
    /// One glamour plate after the client saved it (`ClientZoneIpcData::SaveGlamourPlate`): its index, then the plate.
    GlamourPlateUpdated {
        index: u32,
        #[brw(pad_after = 4)]
        plate: GlamourPlate,
    },
    /// The armoire's contents: one bit per Cabinet row stored (row 204 is byte 25's bit 4; Bob's capture of
    /// 2026-10-24, where it went to 0 once he'd withdrawn it.) The answer to ClientTrigger 423.
    ArmoireContents {
        stored: [u8; 136],
    },
    /// Sent with `ArmoireContents` (the answer to ClientTrigger 427): retail's was 1 and zeros, meaning unknown.
    ArmoireInfo {
        unk1: u32,
        #[br(count = 500)]
        #[bw(pad_size_to = 500)]
        unk2: Vec<u8>,
    },
    /// One Hunting Log (the client's MonsterNoteManager rank info): all twelve at login, and the one a kill counted for
    /// after it (Bob's Chronofoil captures; docs/src/fork/hunting-log.md.)
    HuntingLog {
        /// -1 at login, 0 after a kill.
        unk1: i32,
        /// The rank being worked on (0-4; 5 when finished.)
        rank: u8,
        /// Which log (ClassJob's MonsterNote.)
        index: u8,
        /// Kills of each of the rank's ten entries' four targets.
        #[brw(pad_after = 2)]
        counts: [u8; 40],
        /// Five bits an entry: each target done, then the entry.
        completed: u64,
        /// A bit per rank, cleared for each rank opened (all set while the log is locked.) The Rogue's log has only its
        /// low byte.
        #[brw(pad_after = 4)]
        rank_mask: u32,
    },
    /// One slot of the gathering points' phases changes (7.57's handler writes the byte to QuestManager +0x7AC.)
    GatheringPointPhase {
        slot: u8,
        #[brw(pad_after = 6)]
        phase: u8,
    },
    /// A retainer is called or sent away at a summoning bell, or hired.
    RetainerState(RetainerState),
    /// The character's retainers for the marketboard's listings.
    PlayerRetainerInfo(PlayerRetainerInfo),
    /// The asking price of one item a retainer has on the market.
    ItemMarketBoardInfo(ItemMarketBoardInfo),
    /// How many items a retainer has on the market.
    ItemMarketBoardSummary(ItemMarketBoardSummary),
    /// A retainer's sale history.
    RetainerSaleHistory(RetainerSaleHistory),
    /// The completed achievements, the reply to `ClientTriggerCommand::RequestAchievements` (FFXIVClientStructs'
    /// AchievementsPacket; the client's handler copies it into its Achievement state and marks it loaded.)
    Achievements {
        /// Achievement Excel sheet rows, lowest bit first.
        #[br(count = ACHIEVEMENT_BITMASK_SIZE)]
        #[brw(pad_size_to = ACHIEVEMENT_BITMASK_SIZE)]
        completed: Vec<u8>,
        /// The last five completed, newest first.
        history: [u16; 5],
        /// Copied by the client next to its near-completion data; unknown.
        #[brw(pad_after = 6)]
        unk: [u8; 26],
    },
    InitializeObfuscation {
        unk_before: [u8; 6],
        /// Zero means "no obsfucation" (not really, but functionally yes.)
        /// To enable obsfucation, you need to set this to a constant that changes every patch. See lib.rs for the constant.
        obsfucation_mode: u8,
        /// First seed used in deobsfucation on the client side.
        seed1: u8,
        /// Second seed used in deobsfucation on the client side.
        seed2: u8,
        #[brw(pad_before = 3)] // seems empty
        /// Third seed used in deobsfucation on the client side.
        seed3: u32,
    },
    StrategyBoardReceivedAck {
        /// The client ID of the player who received the board.
        content_id: u64,
        #[brw(pad_after = 4)] // Seems to be empty/always zeroes
        /// Unknown, possibly a result value. Observed as 1.
        unk: u32,
    },
    ContentRouletteBonuses {
        #[brw(pad_after = 5)] // empty
        bonuses: [u8; 11],
    },
    StrategyBoard {
        /// The content id of the sending player.
        content_id: u64,
        /// The strategy board data.
        board_data: StrategyBoard,
    },
    StrategyBoardUpdate(StrategyBoardUpdate),
    EndStrategyBoardSession {
        unk: [u8; 16], // Always zeroes?
    },
    WaymarkUpdate {
        /// The id number of this waymark. 0 = A, 1 = B, and so on.
        id: u8,
        #[brw(pad_after = 2)] // Empty/always zeroes?
        /// The placement mode of this waymark.
        placement_mode: WaymarkPlacementMode,
        /// The waymark's position in the world.
        pos: WaymarkPosition,
    },
    FreeCompanyHierarchy {
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        leader_name: String,

        #[br(count = 16)]
        #[brw(pad_size_to = 16 * FcHierarchy::SIZE)]
        hierarchy_list: Vec<FcHierarchy>,
    },
    FreeCompanyShortMessage {
        /// The content id of the requested character.
        content_id: u64,
        /// A value the client sends, repeated back to the client.
        sequence: u32,
        /// A 32-bit Unix timestamp indicating when the message was last updated.
        time_last_updated: u32,
        #[brw(pad_size_to = 96)]
        #[br(count = 96)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 8)] // Empty/zeroes
        /// The requested character's FC short message.
        short_message: String,
    },
    FreeCompanyHeader {
        /// The company's ID number. It can also be found in SocialList responses.
        company_id: u64,
        /// The company's crest ID number. Presumably used in places where the company logo is shown.
        crest_id: u64,
        /// Unknown purpose. Possibly for rankings on the Lodestone?
        company_points: u64,
        /// How many company credits the company has to spend on purchases (actions, misc. items, etc.).
        company_credits: u64,
        /// The company's standing with the Grand Company they're allied to.
        reputation: u32,
        /// The amount of points required to rank up.
        next_point: u32,
        /// How many points the company has towards their next rank up.
        current_point: u32,
        /// How many members the company has in total.
        total_members: u16,
        /// How many members in the company are currently online.
        online_members: u16,
        /// The Grand Company this fc is aligned with.
        gc_id: GrandCompany,
        /// The company's current rank (out of 30).
        fc_rank: u8,
        #[brw(pad_size_to = 22)]
        #[br(count = 22)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        /// The company's full name.
        company_name: String,
        #[brw(pad_size_to = 6)]
        #[br(count = 6)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 2)] // Empty/zeroes
        /// The company's short tag.
        company_tag: String,
    },
    FreeCompanyActivityList {
        unk: [u8; 528],
    },
    UnkContentFinder2 {
        /// Index into the ContentFinderCondition Excel sheet.
        content_finder_condition_id: u32,
        unk: [u8; 12],
    },
    Playtime {
        #[brw(pad_after = 4)] // Empty/zeroes
        /// The character's total cumulative playtime, measured in minutes.
        duration: u32,
    },
    Countdown {
        /// The account id of the character that started the countdown.
        account_id: u64,
        /// The content id of the character that started the countdown.
        content_id: u64,
        /// The actor id of the character that started the countdown.
        starter_actor_id: ObjectId,
        unk: u16, // Could be a u8 with padding? Seems to always be 0x5B.
        /// The duration of the countdown in seconds.
        #[brw(pad_after = 3)]
        duration: u16,
        /// The name of the character that started the countdown.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 5)]
        starter_name: String,
    },
    DirectorPopupMessage {
        /// The actor id of who's saying the text. Unused, as the client does not use it past reading it.
        actor_id: ObjectTypeId,
        /// Should be the ID of the instance's director.
        handler_id: HandlerId,
        /// Index into the BNPCName Excel sheet.
        npc_name: u32,
        /// Index into the InstanceContentTextData Excel sheet.
        /// This value has to be in this InstanceContent's range of InstanceContentTextDataObjectiveStart and InstanceContentTextDataObjectiveEnd. If not, the client will crash.
        text_data_id: u32,
        duration_msecs: u32,
        /// The icon/image that shows on the top left
        icon: u32,
        /// What kind of object the speaker (npc_name) is, as `ObjectKind`'s first byte (2 for a BattleNpc, as retail
        /// sends it in quest battles.) Used when resolving npc_name. A single byte: `ObjectKind::BattleNpc` would
        /// also write its sub kind and make the packet a byte too long.
        kind: u8,
        /// The appearance of the text box.
        style: u8,
        /// Amount of parameters to be read. Max value is 2.
        #[brw(pad_after = 1)] // padding
        params_count: u8,
        param1: u32,
        param2: u32,
    },
    DirectorSetupMapEffects64(#[brw(args { max_params: 64 } )] MapEffects),
    DirectorSetupMapEffects128(#[brw(args { max_params: 128 } )] MapEffects),
    DirectorMapEffect {
        /// Should be the ID of the instance's director.
        handler_id: HandlerId,
        /// The new state of this map effect. Also used as a fallback if `timeline_id` doesn't work.
        /// Note that this seems to be an arbitrary value, it needs to be different than the current state - otherwise the current animation restarts?
        state: u16,
        /// Which timeline_id to start playing. This is an index into `timeline_indices` of the SGB.
        timeline_id: u16,
        /// The index of the map effect item to change.
        #[brw(pad_after = 7)] // padding, not read by the client
        index: u8,
    },
    FurnitureList(FurnitureList),
    OwnedHousing(OwnedHousing),
    UpdateFittingShop {
        /// Corresponds to the DisplayId column in the FittingShopCategoryItem Excel sheet.
        #[brw(pad_after = 8)] // empty
        display_ids: [u8; 8],
    },
    UnkSocialResponse {
        #[br(count = 80)]
        #[brw(pad_size_to = 80)]
        unk: Vec<u8>,
    },
    PlayerClassInfo {
        #[brw(pad_after = 3)]
        classjob_id: u8,
        class_level: u16,
        current_level: u16,
    },
    EnmityList(EnmityList),
    HaterList(HaterList),
    DuelInformation {
        account_id: u64,
        /// The opponent's content ID.
        opponent_content_id: u64,
        /// The opponent's object ID.
        opponent_object_id: ObjectId,
        world_id: u16,
        unk1: u16,
        unk2: u8,
        /// The name of the opponent.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 7)] // empty
        opponent_name: String,
    },
    /// A page of a marketboard search (the reply to `RequestMarketBoardItems`.)
    MarketBoardItems {
        /// The items on this page, up to `MARKETBOARD_ITEMS_PER_PAGE`.
        #[br(count = MARKETBOARD_ITEMS_PER_PAGE)]
        #[brw(pad_size_to = MARKETBOARD_ITEMS_PER_PAGE * MarketBoardItem::SIZE)]
        items: Vec<MarketBoardItem>,
        /// Where the next page starts, 0 if this is the last.
        next_index: u32,
        /// 0, or 0x70000001 with no items (retail answered a search like that twice in a row, then normally.)
        error: u32,
        /// The request's, sent back.
        start_index: u32,
        request_id: u8,
        #[brw(pad_after = 2)] // empty
        kind: u8,
    },
    EffectResultBasic {
        /// How many actors are covered by this packet.
        count: u32,
        /// See ActionResult for more details.
        global_sequence: u32,
        target_id: ObjectId,
        current_hp: u32,
        unk3: u32,
        unk4: u32,
    },
    AoeEffect8(#[brw(args { max_targets: 8 } )] AoeEffect),
    ActorCast {
        /// Usually the same as `action_id`.
        spell_id: u16,
        /// What kind of action is being cast.
        action_type: ActionType,
        /// Omen Delay is for the extra effects that appear when casting, usually telegraphs, like Titan's Landslide line. If you increase that value, the line that usually immediately shows in front of him is delayed.
        omen_delay: u8,
        /// Index into the Action Excel sheet.
        action_id: u32,
        /// Cast time in seconds.
        cast_time: f32,
        /// The target of this cast.
        target: ObjectId,
        /// The cast's rotation.
        #[br(map = read_quantized_rotation)]
        #[bw(map = write_quantized_rotation)]
        rotation: f32,
        /// If true, shows special VFX around the cast bar to show that's interruptible (it currently pulsates.) This is only applicable for other targets.
        #[br(map = read_bool_from::<u16>)]
        #[bw(map = write_bool_as::<u16>)]
        interruptible: bool,
        /// Only used when ActionCategory is 11.
        ballista_entity_id: ObjectId,
        /// Position of the caster.
        #[brw(pad_after = 2)] // empty
        #[br(map = read_packed_position)]
        #[bw(map = write_packed_position)]
        position: Position,
    },
    SearchPlayersResult {
        /// The number of results found after a player search.
        #[brw(pad_after = 4)] // empty
        num_results: u32, // TODO: this might be only an u16 or an u8, since the search results window only shows up to 200 players.
    },
    FriendGroupIcon(FriendGroupIconInfo),
    DeepDungeonParty {
        /// Refers to the player actors in your party, including yourself.
        entity_ids: [ObjectId; 4],
        room_indices: [u8; 4],
    },
    DeepDungeonChests {
        types: [u8; 16],
        room_indices: [u8; 16],
    },
    DeepDungeonSetup {
        bonus_loot_item_id: u32,
        unk1: u8,
        unk2: u8,
        weapon_level: u8,
        armor_level: u8,
        return_progress: u8,
        passage_progress: u8,
        synced_gear_level: u8,
        hoard_count: u8,
        unk3: u8,
        unk4: u8,
        gimmick_effect_id_current: u8,
        gimmick_effect_id_next: u8,
        unk5: [u8; 8],
    },
    DeepDungeonMap {
        layout_initialization_type: u8,
        deep_dungeon_status_id: u8,
        deep_dungeon_ban_id: u8,
        deep_dungeon_danger_id: u8,
        unk1: u8,
        unk2: u8,
        map_data: [DeepDungeonRoomFlag; 25],
    },
    ExamineCharacterInformation {
        unk1: [u8; 640],
        /// The requested player's name.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        name: String,
        unk2: [u8; 272],
    },
    OtherSearchInfo {
        /// The requested player's content ID.
        content_id: u64,
        unk1: [u8; 26], // seems empty but not 100%
        /// The requested player's home world. Index into the World Excel sheet.
        world_id: u16,
        /// The requested player's search comment.
        #[brw(pad_size_to = SHORT_COMMENT_MAX_LENGTH)]
        #[br(count = SHORT_COMMENT_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        comment: String,
        unk2: [u8; 156], // also seems empty
        /// The requested player's Grand Company rank.
        grand_company_rank: u8,
        unk3: [u8; 2], // probably also empty
        /// The requested player's class levels.
        classjob_levels: [(u16, u16); AVAILABLE_CLASSJOBS],
    },
    SetPlayerCustomizeData(CustomizeData),
    CrossworldLinkshellsEx {
        #[brw(pad_before = 8)] // Seems to be empty/zeroes
        #[br(count = CrossworldLinkshellEx::COUNT)]
        #[brw(pad_size_to = CrossworldLinkshellEx::COUNT * CrossworldLinkshellEx::SIZE)]
        linkshells: Vec<CrossworldLinkshellEx>,
    },
    CrossworldLinkshellMemberList {
        linkshell_id: u64,
        #[brw(pad_after = 2)] // Seems to be empty/zeroes
        sequence: u16,
        next_index: u16,
        current_index: u16,
        #[br(count = CWLSMemberListEntry::COUNT)]
        #[brw(pad_size_to = CWLSMemberListEntry::COUNT * CWLSMemberListEntry::SIZE)]
        members: Vec<CWLSMemberListEntry>,
    },
    SpawnTreasure(SpawnTreasure),
    OpenedTreasure {
        unk1: u32,
        unk2: u32,
        unk3: u32,
        unk4: u32,
        entity_id: ObjectId,
        unk6: u32,
    },
    TreasureFadeOut {
        unk1: u32,
        unk2: u32,
    },
    /// An opened coffer's loot, to the party (Bob's Chronofoil capture of Sastasha, 2026-10-22): how many items, the
    /// seconds left to roll (300 on opening, three times) and the items.
    LootList {
        treasure_id: ObjectId,
        count: u32,
        time_left: [f32; 3],
        items: [u32; 16],
        unk: u32,
    },
    /// One item of an opened coffer (the same capture): sent after `LootList`, and again when the player opens the
    /// coffer themselves (`opened` 1, the time left then.) `serial` counts the duty's loot from the first (retail's
    /// started at 0x3e in one run); `bonus` was set only on Aetherial Brass Wristlets (random stats, perhaps.)
    LootItem {
        treasure_id: ObjectId,
        item_id: u32,
        unk1: u32,
        time_left: f32,
        time_total: [f32; 2],
        /// 1 in every one seen.
        unk2: u8,
        unk3: u8,
        slot: u8,
        unique: u8,
        unk4: u8,
        /// 1, 1 in every one seen.
        unk5: [u8; 2],
        opened: u8,
        unk6: u32,
        serial: u32,
        unk7: u32,
        bonus: [u16; 4],
        unk8: u32,
    },
    /// Keybound Brawler's bonus gauge (Connor's Chronofoil captures, 64,734 of them): `held` 1 as a word lands, 0 when
    /// it starts to drain 0.535 s later; `gauge` 0 to 10,000; `time` the server's clock in milliseconds, from which
    /// the client drains it by itself.
    KeyboundGauge {
        #[brw(pad_after = 4)]
        held: u32,
        #[brw(pad_after = 4)]
        gauge: u32,
        time: u64,
    },
    /// 8 zero bytes retail sends right before the PrepareZoning into Keybound Brawler's duty and out of it (the same
    /// captures: after the way out's EventFinish and Condition, 223 of 223, and before each zone change into the
    /// duty). It isn't the game's own: the client hands it to one of its social-list proxies (number 8; 7.58's
    /// handler at 0x18DB303 calls the same function as the party's and the friend list's packets), so it has
    /// nothing to do with the HUD. Named before that was known.
    KeyboundOver {
        unk: u64,
    },
    /// Keybound Brawler's set-up, the server's answer to the client's director trigger `0x10000001 [1]` as it loads
    /// (the same captures, once a run, right before the director's `0x10000009`): the places no player has (4 less
    /// the players), then 6, 12743016 and 12743021 in every one, a number that differs each run, the barrier's HP
    /// (40,000) and the server's clock in milliseconds. The client asks for the director's variables (client trigger
    /// 801) only after it.
    KeyboundSetup {
        empty_places: u32,
        unk1: u32,
        first: u32,
        last: u32,
        seed: u32,
        #[brw(pad_after = 16)]
        barrier: u32,
        time: u64,
    },
    /// Keybound Brawler's result window (the same captures, once a run): what the player won, each of the four
    /// players' place (1 the highest score) and score, then their content IDs and account IDs (as SpawnPlayer's);
    /// places without a player are zeros.
    KeyboundResult {
        /// 1 in every one.
        unk1: u32,
        /// The MGC (item 52322) and how many.
        currency_item: u32,
        currency: u32,
        /// The Keybound Coffer (item 52450) and how many.
        coffer_item: u32,
        coffers: u32,
        mgp: u32,
        places: [u8; 4],
        #[brw(pad_after = 4)]
        scores: [u32; 4],
        content_ids: [u64; 4],
        #[brw(pad_after = 128)]
        account_ids: [u64; 4],
    },
    /// One category of the Challenge Log, the answer to client trigger 310 (Bob's Chronofoil capture 7a4214b7,
    /// 2026-11-17: categories 1 to 5 and 8, 80 bytes each): the category, then 76 bytes that were zeros for a
    /// character who had just unlocked it (its entries' progress isn't read yet.)
    ChallengeLogCategory {
        #[brw(pad_after = 76)]
        category: u32,
    },
    /// The beasts a Beastmaster has, a bit each: bit N is the XBMPet sheet's row N + 1. Bob's Chronofoil capture 811cb228
    /// (2026-12-26): none as Strangers in the Wood (5490) unlocked the class, then the first bit in answer to client
    /// trigger 2421 (`RequestBeasts`), sent as the Cu Sith Gourd taught him row 1.
    Beasts {
        learned: [u8; BEASTS_BITMASK_SIZE],
    },
    /// (FrameEnder fork.) A quest's effect on the player begins: the QuestEffect sheet's row (QuestEffectDefine's for the
    /// quest), then 0. Sleigh Bells Ring's (334) came right after the Mount packet that puts the player on its sleigh, for
    /// both characters of Bob's Chronofoil captures 0b3334f2 and 1e72789c (2026-12-29.)
    QuestEffectStart {
        effect: u32,
        unk: u32,
    },
    /// (FrameEnder fork.) And is over: the same row, then 0, between the last step's notice and the quest's update.
    QuestEffectEnd {
        effect: u32,
        unk: u32,
    },
    /// What retail sends as a quest takes what was handed over in a key-item trade (NpcTrade with
    /// NPC_TRADE_INVENTORY_MODE_EVENT): 0, 18 and 48 zero bytes every time, before the step's notice or the reward's
    /// inventory packets (captures 7a4214b7, three trades, and 0cafbf61, eight.) What the client does with it isn't
    /// known.
    NpcTradeTaken {
        unk1: u32,
        /// 18 in every one.
        #[brw(pad_after = 48)]
        unk2: u32,
    },
    /// (FrameEnder fork.) An NPC rushes to somewhere, for everyone round it: the way it faces, how long it takes, 2, and
    /// where to. Retail's six (Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of 2026-12-25) came 0.63 s
    /// after the action whose effect took their NPC to its target (`TargetEffectKind::RushToTarget`), the time the
    /// way's length at the Attract row's speed, and its ActorMove to the same spot 0.1 s after it was over.
    NpcRush {
        #[br(map = read_quantized_rotation)]
        #[bw(map = write_quantized_rotation)]
        #[brw(pad_after = 2)]
        rotation: f32,
        duration: f32,
        /// 2 in all six.
        unk1: u16,
        #[br(map = read_packed_position)]
        #[bw(map = write_packed_position)]
        position: Position,
    },
    /// (FrameEnder fork.) Several actors play an ActionTimeline row each, in the same moment: ten of them, `0xE0000000` and 0
    /// for none. In the Keeper of the Lake each of the six who bring Einhander's tanks sent one as it let its tank go, itself
    /// leaving (4573) and the tank coming down (4561) (Bob's Chronofoil capture a65853e2, seventeen of them.)
    ActionTimelineSync {
        actors: [ObjectId; 10],
        #[brw(pad_after = 4)]
        timelines: [u16; 10],
    },
    /// The answer to the player's `LootRoll` (the same capture): `result` 1 with the `roll` (need or greed), 4 passed,
    /// 8 refused (a unique item they had already.)
    LootRollResult {
        treasure_id: ObjectId,
        slot: u32,
        result: u8,
        roll: u8,
        #[brw(pad_after = 4)]
        unk: u16,
    },
    /// Who won an item of a coffer (the same capture): the winner and their roll, `ObjectId(0xE0000000)` and 0 when
    /// everyone passed. Retail's three bytes after the slot held part of the winner's ID; zeros here.
    LootResult {
        treasure_id: ObjectId,
        slot: u8,
        unk: [u8; 3],
        winner: ObjectId,
        roll: u32,
    },
    /// Who first attacked this actor (the packet's source): its "claim". Retail sends it to everyone nearby the
    /// moment an actor first takes a hostile action, just before that action's EffectResult (an enemy hit by a player,
    /// a player hit by an enemy), and sends it again cleared when the fight is over for it. The same ID is in
    /// CommonSpawn's `combat_tagger_id` for those who see the actor spawn later. Bob's Chronofoil captures, 2026-10-14
    /// to 17 (about 1,100 of them in the Central Shroud and Thanalan).
    FirstAttack {
        /// 1: tagged by `combat_tagger`; 0: cleared (the tagger 0); 2: seen between NPCs in duties (unknown).
        kind: u32,
        unk2: u32,
        combat_tagger: ObjectId,
        unk3: u32,
    },
    UnkFate {
        /// Index into the FATE Excel sheet.
        fate_id: u32,
        unk1: u32,
        /// When the FATE was spawned. The game uses this to determine how much time is left in the FATE.
        start_timestamp: u32,
        unk3: u32,
        /// In seconds.
        time_limit: u32,
        unk5: u32,
    },
    CrossRealmListings(CrossRealmListings),
    CrossRealmListingsOverview {
        unk: [u8; 48],
    },
    CrossRealmListingInformation {
        /// The unique ID for this listing.
        listing_id: u64,
        unk: [u8; 456],
    },
    CWLinkshellNameAvailability {
        unk1: u8, // TODO: What is this? Seems to be always 1.
        /// If the desired name was available or not.
        result: CWLSNameAvailability,
        /// The desired name.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 6)]
        name: String,
    },
    NewCrossworldLinkshell {
        /// The CWLS's id number and ChatChannel information.
        ids: CWLSCommonIdentifiers,
        unk_timestamp1: u32, // Unknown 32-bit Unix timestamp, likely the cwls's creation time.
        unk_timestamp2: u32, // Seems to be the same timestamp repeated? Might be the member's join time?
        /// The member's rank in the cross-world linkshell, and the linkshell's name.
        common: CWLSCommon,
    },
    RetainerInfo {
        /// The inventory sequence (every RetainerInfo in a list has the same one, then RetainerInfoEnd.)
        sequence: u32,
        unk2: u32,
        /// Unique ID for this retainer. Zero for an empty slot of the list.
        retainer_id: u64,
        /// Which of the character's ten slots this is.
        index: u8,
        #[brw(pad_after = 2)] // appears empty
        /// How many of their inventory slots are filled.
        item_count: u8,
        /// The amount of gil in their possession.
        gil: u32,
        /// How many items they have on the market.
        market_item_count: u8,
        /// Their town (FFXIVClientStructs' RetainerManager.RetainerTown: 1 Limsa Lominsa, 2 Gridania, 3 Ul'dah...)
        town: u8,
        classjob_id: u8,
        level: u8,
        /// When their market listings end (Unix time), 0 with nothing on the market.
        market_expire: u32,
        /// Index into the RetainerTask Excel sheet, their venture.
        venture_id: u32,
        /// When their venture is done (Unix time.)
        venture_complete: u32,
        /// If set to zero, it shows "contract suspended". 1 on retail.
        available: u32,
        unk11: u8,
        /// The name of this retainer.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 3)]
        name: String,
    },
    RetainerInfoEnd {
        /// The same sequence as the RetainerInfos before it.
        sequence: u32,
        /// How many RetainerInfos came before it: 10 for the whole list, 1 for one retainer.
        entry_count: u8,
        /// How many retainers the character may hire (2 on retail without extra retainers.)
        max_retainers: u8,
        /// 1 on retail.
        #[brw(pad_after = 1)]
        unk1: u8,
        unk2: u32,
        /// 0xFFFFFFFF on retail.
        unk3: u32,
        /// 0xFFFFFFFF on retail.
        unk4: u32,
        /// 0xFFFF on retail.
        unk5: u32,
    },
    CrossworldLinkshellDisbanded {
        // The linkshell's id.
        linkshell_id: u64,
        /// The linkshell's name.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        name: String,
    },
    CrossworldLinkshellMemberLeft {
        /// The linkshell this player is leaving.
        linkshell_id: u64,
        /// The initiator's content id.
        execute_content_id: u64,
        /// The target's content id.
        target_content_id: u64,
        /// Their home world id.
        target_homeworld_id: u16,
        unk1: u8, // Always 1? Changing it does seemingly nothing.
        /// The target's reason for leaving.
        reason_for_leaving: CWLSLeaveReason,
        /// Their name.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 4)] // Seems to be empty/zeroes
        character_name: String,
    },
    CrossworldLinkshellRenamed {
        /// The linkshell this player is renaming.
        linkshell_id: u64,
        /// The content id of the character renaming this LS.
        content_id: u64,
        /// Their home world id.
        home_world_id: u16,
        unk1: u8, // Always 1?
        unk2: u8, // TODO: This might just be padding, or part of a u16?
        /// Their name.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        character_name: String,
        /// The linkshell's new name.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 4)] // Seems to be empty/zeroes
        new_linkshell_name: String,
    },
    CrossworldLinkshellMemberRank {
        /// The linkshell this action is taking place on.
        linkshell_id: u64,
        /// The initiator's content id.
        execute_content_id: u64,
        /// The target's content id.
        target_content_id: u64,
        /// The target's home world id.
        home_world_id: u16,
        unk1: u8, // Always 1?
        /// The rank assigned to the target.
        #[brw(pad_after = 1)] // Seems to be empty/zeroes
        permission_rank: CWLSPermissionRank,
        /// The target's name.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 3)] // Seems to be empty/zeroes
        target_name: String,
    },
    CrossworldLinkshellInvite(CrossworldLinkshellInvite),
    /// This one is sent to the joining player.
    CrossworldLinkshellJoinedSelf {
        common_ids: CWLSCommonIdentifiers,
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        linkshell_name: String,
    },
    /// This one is sent to everyone else, not to the joining player.
    CrossworldLinkshellJoined2 {
        /// The linkshell being joined.
        linkshell_id: u64,
        /// The joining player's content id.
        content_id: u64,
        /// The joining player's home world id.
        home_world_id: u16,
        unk1: u8, // Yet another always 1?
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 5)]
        target_name: String,
    },
    MailboxStatus {
        /// The amount of letters still pending when the player's mailbox is full. Also affects the Delivery Moogle NPC's dialogue (caps at i32::MAX, making this an i32).
        letters_sent_back: i32,
        /// The amount of items sent by friends that have yet to be taken from letters.
        attachments_counter: u16,
        /// The total amount of new mail, displayed as a small white envelope in the server info bar (caps at 99 in the bar). Also mentioned by the Delivery Moogle when they inform the player about how many letters they have.
        unread_counter: u8,
        /// The amount of mail from friends the player has in their mailbox.
        friend_counter: u8,
        /// The amount of reward mail the player has in their mailbox. Reward mail is mail sent by the system that has cash shop items, etc., attached.
        reward_counter: u8,
        /// The amount of system mail from GMs the player in their mailbox.
        system_counter: u8,
        /// If set, the player's info bar will display that they have new mail from a GM/the system.
        #[br(map = read_bool_from::<u8>)]
        #[bw(map = write_bool_as::<u8>)]
        has_gm_mail: bool,
        /// If set, the player's info bar will display that they have new mail from the support desk. This has higher priority than has_gm_mail.
        #[br(map = read_bool_from::<u8>)]
        #[bw(map = write_bool_as::<u8>)]
        #[brw(pad_after = 4)] // Seemingly empty/zeroes, setting it does nothing noticeable
        has_support_message: bool,
    },
    MailboxPreview {
        /// The letters sent on this iteration. This is part of a series of exchanges like all the other lists in FF14.
        #[brw(pad_size_to = LetterPreview::SIZE * LetterPreview::COUNT)]
        #[br(count = LetterPreview::COUNT)]
        letters: Vec<LetterPreview>,
        /// The next batch of 5 letters' index, if applicable. If there are no more letters, it's set to zero.
        next_index: u8,
        /// The current batch of 5 letters' index.
        current_index: u8,
        #[brw(pad_after = 5)] // Probably just padding, it was observed as all 0s.
        unk: u8,
    },
    Letter(Letter),
    LetterUpdate {
        /// The letter-related action the client just took. This is the literal client opcode corresponding to sending/deleting letters, or taking attachments.
        mail_action: u32, // TODO: This might just be u16 since it's an opcode?
        unk1: u32, // Probably just padding, seems to always be 0.
        /// When deleting a letter, the sender's content id. When sending a letter, zeroes.
        sender_content_id: u64,
        /// When deleting a letter, the letter's timestamp. When sending a letter, zeroes.
        timestamp: u32,
        updated_items: [AttachedItemInfo; MAX_MAIL_ATTACHMENTS_STORAGE],
        unk2: [u8; 4], // Unknown, seems to be nothing but padding.
    },
    ShowLinkshellError {
        /// The LogMessage sheet row index to display to the client.
        #[brw(pad_after = 2)] // Seems to be empty/zeroes
        log_message: u16,
        /// Unknown. Has data and doesn't appear to be a timestamp, actor id, or content id.
        #[brw(pad_after = 16)] // Seems to be empty/zeroes
        unk: u32,
    },
    HousingInteriorDetails(HousingInteriorDetails),
    ApartmentList(ApartmentList),
    FriendRemoved {
        #[brw(pad_after = 4)] // Seems to be empty/zeroes
        content_id: u64,
        unk1: u8, // Always 1?
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        #[brw(pad_after = 3)] // Seems to be empty/zeroes
        name: String,
    },
    NpcYell {
        /// Unknown purpose.
        object_id: ObjectTypeId,
        /// Index into ENpcResident Excel sheet.
        name_id: u32,
        /// Index into the NpcYell Excel sheet.
        npc_yell_id: u32,
        /// First generic parameter.
        param1: u32,
        /// Second generic parameter.
        param2: u32,
        /// Third generic parameter.
        param3: u32,
        /// Fourth generic parameter.
        param4: u32,
    },
    InteriorFurniturePlaced {
        /// Which storage the furniture was placed into.
        storage_id: ContainerType,
        /// Which slot the furniture was placed into.
        slot: u16,
        /// The low 12 bits of the row number on the HousingFurniture sheet for this furniture. The row to that sheet can be obtained from the AdditionalData column on the Item Excel sheet. When the client receives this value, it then ORs it with 0x30000 to recreate the row number.
        item_id: u16,
        unk1: u16, // Always 1? Changing it seems to have no visible effect so far.
        /// The furniture's dye/stain.
        stain: u8,
        unk2: [u8; 3],
        /// The furniture's rotation. This is only used when placing furniture from the storeroom to ensure the furniture's front faces the player.
        rotation: f32,
        /// The furniture's position.
        position: Position,
        unk3: [u8; 4],
    },
    ExteriorFurniturePlaced {
        /// Likely the plot upon which this furniture was placed.
        plot_index: u8,
        /// The item slot the furniture was placed into.
        slot: u8,
        unk1: [u8; 2], // Likely just padding
        /// The low 12 bits of the row number on the HousingYardObject sheet for this furniture. The row to that sheet can be obtained from the AdditionalData column on the Item Excel sheet. When the client receives this value, it then ORs it with 0x20000 to recreate the row number.
        item_id: u16,
        unk2: u16, // Observed as zeroes
        /// The furniture's dye/stain.
        stain: u8,
        unk3: [u8; 3], // Likely just padding
        /// The furniture's rotation. This is only used when placing furniture from the storeroom to ensure the furniture's front faces the player.
        rotation: f32,
        /// The furniture's position.
        position: Position,
        unk4: u32, // Observed as zeroes
    },
    Mogpendium(Mogpendium),
    PlayerName {
        /// Content ID of the player in question.
        content_id: u64,
        /// Name of the player requested.
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        name: String,
    },
    EorzeanTimeOffset {
        offset: i64, // TODO: Not 100% sure this is an i64, but setting it to negative values does make the time to go back to an extent.
    },
    FurnitureTranslatedForObserver(FurnitureTranslatedForObserver),
    SharedFATEInformation {
        /// The page index, starting from zero.
        page: u8,
        /// How many FATEs were done for each zone.
        fate_count: [u8; 6],
        /// How many FATEs are needed to max rank in this zone.
        #[brw(pad_after = 3)] // not used
        fate_count_maximum: [u8; 6],
    },
    UnkDirector2 {
        unk: [u8; 24],
    },
    StatusEffectListDouble {
        // Fork: 744, retail's size (`fork_opcodes.yml`'s `corrects_size`.)
        unk: [u8; 744],
    },
    StatusEffectListPlayerDouble {
        unk: [u8; 720],
    },
    UnkJobGauge {
        unk: [u8; 8],
    },
    UpdateRecastTimes {
        unk: [u8; 640],
    },
    /// Another character's (or your own) adventurer plate, answering RequestAdventurerPlate. CharaCardPacket in
    /// FFXIVClientStructs; checked against a retail capture of Bob's plate being edited (2026-10-20).
    AdventurerPlate {
        /// The free company crest (CrestData); 0 without one.
        crest: u64,
        /// The character's account (as in their spawn); retail sends it.
        account_id: u64,
        content_id: u64,
        actor_id: ObjectId,
        /// 2 on retail.
        unk5: u32,
        world_id: u16,
        /// The level of the class/job they're on.
        favored_class_level: u16,
        /// The class/job they're on.
        favored_class: u8,
        /// The character's sex (0 male, 1 female), as in their customize data.
        sex: u8,
        grand_company: GrandCompany,
        grand_company_rank: u8,
        /// What the plate shows (CharaCardData), as the client last saved it.
        chara_card: CharaCardData,
        /// When the plate was last saved (Unix seconds), 0 if it never was. The client sends it back with its next
        /// UpdateAdventurerPlate.
        timestamp: u32,
        /// The search comment (SearchComment, 193 bytes).
        #[brw(pad_size_to = 193)]
        #[br(count = 193)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        comment: String,
        #[brw(pad_size_to = CHAR_NAME_MAX_LENGTH)]
        #[br(count = CHAR_NAME_MAX_LENGTH)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        name: String,
        /// The free company's name (22 bytes); empty without one.
        #[brw(pad_after = 1)] // empty
        #[brw(pad_size_to = 22)]
        #[br(count = 22)]
        #[br(map = read_string)]
        #[bw(map = write_string)]
        free_company: String,
    },
    RecordGatheringLog {
        /// Index into the bitmask.
        index: u8,
        /// New value at this index.
        #[brw(pad_after = 6)] // unused
        value: u8,
    },
    RecruitingPartyCount {
        unk1: [u8; 968], // not exactly sure what this is yet...
    },
    OccultCrescentSetup {
        unk1: [u8; 160],
    },
    SpectatorList {
        object_ids: [ObjectId; 8],
        #[brw(pad_after = 3)] // padding
        unk1: u8,
    },
    MarketBoardHistory(MarketBoardHistory),
    /// A page of an item's listings (the reply to `RequestMarketBoardOffers`.)
    MarketBoardOfferings {
        /// Up to `MARKETBOARD_LISTINGS_PER_PAGE`.
        #[br(count = MARKETBOARD_LISTINGS_PER_PAGE)]
        #[brw(pad_size_to = MARKETBOARD_LISTINGS_PER_PAGE * MarketBoardListing::SIZE)]
        listings: Vec<MarketBoardListing>,
        /// Where the next page starts, 0 if this is the last.
        next_index: u8,
        /// The request's, sent back.
        start_index: u8,
        #[brw(pad_after = 5)] // not used, padding
        request_id: u8,
    },
    /// Sent when an item is opened (`ReuqestMarketBoardItem`), before its history.
    MarketBoardHits {
        unk1: u32,
        /// How many listings the item has (retail shows at most 100.)
        hits: u32,
    },
    ZoneDiceRollResult(ZoneDiceRollResult),
    SearchFellowshipsNoResults {
        #[brw(pad_before = 4, pad_after = 16)]
        err_code: u32, // Name is assumed, observed as 0x01240C89. Changing this to an incorrect value seems to make the client wait for more results (the UI window acts as if it's waiting with a spinner)?
    },
    SearchFellowshipsResults {
        #[brw(pad_before = 4)] // Seems to always be zeroes/padding
        unk1: u32, // Seems to always be 0xFFFF_FFFF
        sequence_end: u32, // Is typically 0xFFFF_FFFF, but seems to change to 0x28 as the final value when a number of FellowshipFinderResults have been sent. If only one is sent, it stays at 0xFFFF_FFFF and sequence_current will be 0. More research is needed for this.
        /// The current sequence value, so the client knows which packet this is so far. If it's set to 0, the client won't expect more to be coming (the appropriate page arrows in the Finder window will be disabled).
        sequence_current: u32,
        /// The actual Fellowship result items.
        #[br(count = 4)]
        #[brw(pad_size_to = 4 * 376)]
        fellowships: Vec<FellowshipSearchInfo>,
    },
    UpdateMapMarkersForWardDivision(UpdateMapMarkersForWardDivision),
    PlotPriceInfo {
        /// The price of the plot in question.
        plot_price: u32,
        /// The next time at which the price will decrease during FCFS purchase periods (deprecated/unused since Endwalker).
        next_devaluation_timestamp: u32,
    },
    UpdateLandData {
        #[brw(pad_after = 7)]
        estate_type: crate::common::EstateType, // Values 3 and 5 are not valid in this context
        #[brw(pad_after = 4)]
        land_data: crate::common::LandData,
    },
    /// A marketboard purchase went through: the reply to `ClientZoneIpcData::BuyMarketBoardItem`, after the gil and the
    /// item's inventory updates. (The fork's `MarketBoardPurchase` until upstream named it.)
    BoughtMarketBoardItem(BoughtMarketBoardItem),
    UnkTripleTriad {
        handler_id: HandlerId,
        unk1: [u8; 36],
    },
    UpdateHouse(UpdateHouse),
    HousingEstateName(HousingEstateName),
    HousingEstateGuestAccessSettings(HousingEstateGuestAccessSettings),
    HousingEstateTenants(HousingEstateTenants),
    HousingEstateTags(HousingEstateTags),
    HousingEstateRightsholders(HousingEstateRightsholders),
    LogMessageTextParameters(LogMessageTextParameters),
    LogMessageTargetTextParameters(LogMessageTargetTextParameters),
}

#[cfg(test)]
mod tests {
    use crate::common::test_opcodes;

    use super::*;

    // Ensure that the IPC data size as reported matches up with what we write
    #[test]
    fn server_zone_ipc_sizes() {
        test_opcodes::<ServerZoneIpcSegment>();
    }

    /// Retail's Mini Cactpot ticket and Out on a Limb swing, byte for byte (Bob's Chronofoil capture deaf7e28.)
    #[test]
    fn gold_saucer_layouts() {
        use binrw::BinWrite;

        let write = |data: ServerZoneIpcData| {
            let mut cursor = std::io::Cursor::new(Vec::new());
            data.write_le(&mut cursor).unwrap();
            cursor.into_inner()
        };
        let board = write(ServerZoneIpcData::LotteryDailyBoard {
            handler_id: HandlerId(0x250000),
            payouts_len: 19,
            last_sum: 23,
            day: 4813,
            row: 1,
            column: 1,
            number: 2,
            payouts: [
                10000, 36, 720, 360, 80, 252, 108, 72, 54, 180, 72, 180, 119, 36, 306, 1080, 144,
                1800, 3600,
            ],
        });
        assert_eq!(board.len(), 136);
        assert_eq!(
            &board[..28],
            &[
                0x00, 0x00, 0x25, 0x00, 0x00, 0x00, 0x13, 0x17, 0xcd, 0x12, 0, 0, 1, 0, 0, 0, 1, 0,
                0, 0, 2, 0, 0, 0, 0x10, 0x27, 0, 0
            ]
        );
        let swing = write(ServerZoneIpcData::EventResume16(EventResume {
            handler_id: HandlerId(0x240006),
            scene: 14,
            resume_id: 24,
            params: vec![1, 2, 1, 121592, 4792, 0, 0, 0, 0],
        }));
        assert_eq!(swing.len(), 72);
        assert_eq!(
            &swing[..16],
            &[6, 0, 0x24, 0, 0x0e, 0, 0x18, 9, 1, 0, 0, 0, 2, 0, 0, 0]
        );
    }

    /// A gearset's move and its finish as retail sent them, word for word (Bob's Chronofoil capture d3379099: the
    /// cane from the armoury into the main hand, the gladius back.)
    #[test]
    fn gearset_transaction_layout() {
        use crate::common::BASE_INVENTORY_ACTION;
        use binrw::BinWrite;

        let write = |data: ServerZoneIpcData| {
            let mut cursor = std::io::Cursor::new(Vec::new());
            data.write_le(&mut cursor).unwrap();
            cursor
                .into_inner()
                .chunks(4)
                .map(|word| u32::from_le_bytes(word.try_into().unwrap()))
                .collect::<Vec<u32>>()
        };
        let player = ObjectId(0x1002b65e);
        let transaction = write(ServerZoneIpcData::InventoryTransaction {
            sequence: 0x84482,
            operation_type: ItemOperationKind::Exchange,
            src_actor_id: player,
            src_storage_id: ContainerType::Equipped,
            src_container_index: 0,
            src_stack: 1,
            src_item_id: 0x7dd,
            dst_actor_id: player,
            dst_storage_id: ContainerType::ArmoryWeapon,
            dst_storage_high: 0,
            dst_container_index: 6,
            dst_stack: 1,
            dst_item_id: 0x641,
        });
        assert_eq!(
            transaction,
            [
                0x84482,
                // 0xf2 on 2026.10.16 (the capture's version), where the base was 234.
                BASE_INVENTORY_ACTION + 8,
                0x1002b65e,
                0x3e8,
                0,
                1,
                0x7dd,
                0x1002b65e,
                0xdac,
                6,
                1,
                0x641
            ]
        );
        let finish = write(ServerZoneIpcData::InventoryTransactionFinish {
            sequence: 0x84482,
            sequence_repeat: 0x84482,
            operation_type: ItemOperationKind::EquipMannequin,
            unk1: 0,
            packet_count: 0xc,
            unk2: 0,
            unk3: 0,
        });
        // 0xfc and 0x17a on 2026.10.16.
        assert_eq!(
            finish,
            [0x84482, 0x84482, BASE_INVENTORY_ACTION + 18, 0xc00]
        );
        let finish = write(ServerZoneIpcData::InventoryTransactionFinish {
            sequence: 0x73266,
            sequence_repeat: 0x73266,
            operation_type: ItemOperationKind::GearsetGlamour,
            unk1: 0,
            packet_count: 0xc,
            unk2: 0,
            unk3: 0,
        });
        assert_eq!(finish[2], BASE_INVENTORY_ACTION + 144);
    }

    /// Where the client's handler (HandleAchievementsPacket) reads each part.
    #[test]
    fn achievements_layout() {
        use binrw::BinWrite;

        let mut completed = vec![0; ACHIEVEMENT_BITMASK_SIZE];
        completed[0] = 0b10;
        let data = ServerZoneIpcData::Achievements {
            completed,
            history: [1, 2, 3, 4, 5],
            unk: [0; 26],
        };
        let mut cursor = std::io::Cursor::new(Vec::new());
        data.write_le(&mut cursor).unwrap();
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 552);
        assert_eq!(bytes[0], 0b10);
        assert_eq!(&bytes[0x1FE..0x202], &[1, 0, 2, 0]);
    }

    /// Where each part of AdventurerPlate lands, as retail sent Bob's plate (Chronofoil capture of 2026-10-20; its
    /// layout and numbers, with made-up IDs and text): account at 8, content ID at 16, sex at 0x25, the search comment at 0xE8, the
    /// name at 0x1A9 and the free company at 0x1C9, 480 bytes in all.
    #[test]
    fn adventurer_plate_layout() {
        use binrw::BinWrite;

        let data = ServerZoneIpcData::AdventurerPlate {
            crest: 0,
            account_id: 0x0102_0304_0506_0708,
            content_id: 0x0040_0011_2233_4455,
            actor_id: ObjectId(0x1000_0001),
            unk5: 2,
            world_id: 57,
            favored_class_level: 88,
            favored_class: 24,
            sex: 1,
            grand_company: GrandCompany::Flames,
            grand_company_rank: 10,
            chara_card: CharaCardData::default(),
            timestamp: 1_792_546_070,
            comment: "c".to_string(),
            name: "n".to_string(),
            free_company: "f".to_string(),
        };
        let mut cursor = std::io::Cursor::new(Vec::new());
        data.write_le(&mut cursor).unwrap();
        let bytes = cursor.into_inner();
        assert_eq!(bytes.len(), 480);
        assert_eq!(bytes[8], 0x08);
        assert_eq!(
            &bytes[0x10..0x18],
            &[0x55, 0x44, 0x33, 0x22, 0x11, 0x00, 0x40, 0x00]
        );
        assert_eq!(
            &bytes[0x1C..0x28],
            &[2, 0, 0, 0, 57, 0, 88, 0, 24, 1, 3, 10]
        );
        assert_eq!(&bytes[0xE4..0xE8], &1_792_546_070u32.to_le_bytes());
        assert_eq!(bytes[0xE8], b'c');
        assert_eq!(bytes[0x1A9], b'n');
        assert_eq!(bytes[0x1C9], b'f');
    }

    /// FirstAttack as retail sent it (Bob's Chronofoil capture of 2026-10-17): an enemy claimed by player 0x10065441.
    #[test]
    fn first_attack_layout() {
        use binrw::BinWrite;

        let data = ServerZoneIpcData::FirstAttack {
            kind: 1,
            unk2: 0,
            combat_tagger: ObjectId(0x10065441),
            unk3: 0,
        };
        let mut cursor = std::io::Cursor::new(Vec::new());
        data.write_le(&mut cursor).unwrap();
        assert_eq!(
            cursor.into_inner(),
            [1, 0, 0, 0, 0, 0, 0, 0, 0x41, 0x54, 0x06, 0x10, 0, 0, 0, 0]
        );
    }

    /// A coffer's loot packets as retail sent them (Bob's Chronofoil capture of Sastasha, 2026-10-22; the coffer's
    /// and the winner's IDs made up): its list of two items, the first item, a Greed roll of 33 answered, and the
    /// winner with 44.
    #[test]
    fn loot_layouts() {
        use binrw::BinWrite;

        fn write(data: ServerZoneIpcData) -> Vec<u8> {
            let mut cursor = std::io::Cursor::new(Vec::new());
            data.write_le(&mut cursor).unwrap();
            cursor.into_inner()
        }
        let coffer = ObjectId(0x4000_1234);
        let mut items = [0; 16];
        items[0] = 2684;
        items[1] = 4096;
        let list = write(ServerZoneIpcData::LootList {
            treasure_id: coffer,
            count: 2,
            time_left: [300.0; 3],
            items,
            unk: 0,
        });
        assert_eq!(list.len(), 88);
        assert_eq!(
            &list[..28],
            &hex("34120040 02000000 00009643 00009643 00009643 7c0a0000 00100000")[..]
        );
        let item = write(ServerZoneIpcData::LootItem {
            treasure_id: coffer,
            item_id: 2684,
            unk1: 0,
            time_left: 300.0,
            time_total: [300.0; 2],
            unk2: 1,
            unk3: 0,
            slot: 0,
            unique: 1,
            unk4: 0,
            unk5: [1, 1],
            opened: 0,
            unk6: 0,
            serial: 0x3e,
            unk7: 0,
            bonus: [0; 4],
            unk8: 0,
        });
        assert_eq!(
            item,
            hex("34120040 7c0a0000 00000000 00009643 00009643 00009643 01000001 00010100 00000000 3e000000
                 00000000 00000000 00000000 00000000")
        );
        let answer = write(ServerZoneIpcData::LootRollResult {
            treasure_id: coffer,
            slot: 0,
            result: 1,
            roll: 0x21,
            unk: 0,
        });
        assert_eq!(answer, hex("34120040 00000000 01210000 00000000"));
        let result = write(ServerZoneIpcData::LootResult {
            treasure_id: coffer,
            slot: 0,
            unk: [0; 3],
            winner: ObjectId(0x1000_0001),
            roll: 44,
        });
        assert_eq!(result, hex("34120040 00000000 01000010 2c000000"));
    }

    /// Retail's Challenge Log category 2 for a character who had just unlocked it, and what it sent as a quest took
    /// a key item handed over, byte for byte (Bob's Chronofoil capture 7a4214b7, 2026-11-17.)
    #[test]
    fn challenge_log_and_trade_layouts() {
        use binrw::BinWrite;

        let write = |data: ServerZoneIpcData| {
            let mut cursor = std::io::Cursor::new(Vec::new());
            data.write_le(&mut cursor).unwrap();
            cursor.into_inner()
        };
        let mut category = vec![0u8; 80];
        category[0] = 2;
        assert_eq!(
            write(ServerZoneIpcData::ChallengeLogCategory { category: 2 }),
            category
        );
        let mut taken = vec![0u8; 56];
        taken[4] = 0x12;
        assert_eq!(
            write(ServerZoneIpcData::NpcTradeTaken { unk1: 0, unk2: 18 }),
            taken
        );
    }

    /// Sleigh Bells Ring's effect as retail began and ended it, byte for byte (Bob's Chronofoil captures 0b3334f2 and
    /// 1e72789c.)
    #[test]
    fn a_quest_s_effect_as_retail_sent_it() {
        use binrw::BinWrite;
        for data in [
            ServerZoneIpcData::QuestEffectStart {
                effect: 334,
                unk: 0,
            },
            ServerZoneIpcData::QuestEffectEnd {
                effect: 334,
                unk: 0,
            },
        ] {
            let mut cursor = std::io::Cursor::new(Vec::new());
            data.write_le(&mut cursor).unwrap();
            assert_eq!(cursor.into_inner(), hex("4e010000 00000000"));
        }
    }

    /// Retail's two lists of beasts, byte for byte: none, then the Cu Sith (Bob's Chronofoil capture 811cb228.)
    #[test]
    fn the_beasts_as_retail_sent_them() {
        use binrw::BinWrite;
        let write = |learned: [u8; BEASTS_BITMASK_SIZE]| {
            let mut cursor = std::io::Cursor::new(Vec::new());
            ServerZoneIpcData::Beasts { learned }
                .write_le(&mut cursor)
                .unwrap();
            cursor.into_inner()
        };
        let mut learned = [0; BEASTS_BITMASK_SIZE];
        assert_eq!(write(learned), hex("00000000 00000000 00000000 00000000"));
        learned[0] = 1;
        assert_eq!(write(learned), hex("01000000 00000000 00000000 00000000"));
    }

    /// One of the seventeen of Bob's Chronofoil capture a65853e2: the bird with 4573, its tank with 4561.
    #[test]
    fn two_animations_together_as_retail_sent_them() {
        use binrw::BinWrite;
        let mut actors = [ObjectId(0xE000_0000); 10];
        actors[0] = ObjectId(0x4000_F71A);
        actors[1] = ObjectId(0x4000_F714);
        let mut timelines = [0; 10];
        timelines[..2].copy_from_slice(&[4573, 4561]);
        let mut cursor = std::io::Cursor::new(Vec::new());
        ServerZoneIpcData::ActionTimelineSync { actors, timelines }
            .write_le(&mut cursor)
            .unwrap();
        assert_eq!(
            cursor.into_inner(),
            hex(
                "1af70040 14f70040 000000e0 000000e0 000000e0 000000e0 000000e0 000000e0 000000e0 \
                 000000e0 dd11d111 00000000 00000000 00000000 00000000 00000000"
            )
        );
    }

    /// Retail's first NpcRush of Bob's Chronofoil capture 5458beb9: 20 yalms in 1.33 s.
    #[test]
    fn a_rush_as_retail_sent_it() {
        use binrw::BinWrite;
        let bytes = hex("a8430000 aaaaaa3f 0200 6765 6f89 846d");
        let rotation = 0x43a8 as f32 / 65535.0 * std::f32::consts::TAU - std::f32::consts::PI;
        let at = |packed: u16| packed as f32 * 2000.0 / 65535.0 - 1000.0;
        let mut cursor = std::io::Cursor::new(Vec::new());
        ServerZoneIpcData::NpcRush {
            rotation,
            // (20 yalms at 15 a second, as retail rounded it.)
            duration: f32::from_bits(0x3faa_aaaa),
            unk1: 2,
            position: Position(glam::Vec3A::new(at(0x6567), at(0x896f), at(0x6d84))),
        }
        .write_le(&mut cursor)
        .unwrap();
        // (The packing may round a place's last bit the other way.)
        let written = cursor.into_inner();
        assert_eq!(written.len(), bytes.len());
        assert_eq!(written[2..10], bytes[2..10]);
        for index in [0, 10, 12, 14] {
            let read = |data: &[u8]| u16::from_le_bytes([data[index], data[index + 1]]) as i32;
            assert!((read(&written) - read(&bytes)).abs() <= 1, "{index}");
        }
    }

    fn hex(bytes: &str) -> Vec<u8> {
        let bytes: String = bytes.split_whitespace().collect();
        (0..bytes.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&bytes[i..i + 2], 16).unwrap())
            .collect()
    }

    /// A retainer's entry in the bell's list and the end of the list, as retail sent them (Bob's Chronofoil capture of
    /// 2026-09-15; the retainer's name replaced): miner level 49 from Limsa Lominsa, 130 items, 242,668 gil, 12 items
    /// on the market.
    #[test]
    fn retainer_info_layout() {
        use binrw::BinWrite;

        let data = ServerZoneIpcData::RetainerInfo {
            sequence: 0x118,
            unk2: 0,
            retainer_id: 0x0078_0017_4aa7_db83,
            index: 0,
            item_count: 0x82,
            gil: 0x0003_b3ec,
            market_item_count: 12,
            town: 1,
            classjob_id: 16,
            level: 49,
            market_expire: 0x6abf_d9bc,
            venture_id: 0,
            venture_complete: 0,
            available: 1,
            unk11: 0,
            name: "Abc".to_string(),
        };
        let mut cursor = std::io::Cursor::new(Vec::new());
        data.write_le(&mut cursor).unwrap();
        let mut expected = hex(
            "18010000 00000000 83dba74a 17007800 00820000 ecb30300 0c011031 bcd9bf6a 00000000 00000000 01000000 00",
        );
        expected.extend_from_slice(b"Abc");
        expected.resize(80, 0);
        assert_eq!(cursor.into_inner(), expected);

        let data = ServerZoneIpcData::RetainerInfoEnd {
            sequence: 0x118,
            entry_count: 10,
            max_retainers: 2,
            unk1: 1,
            unk2: 0,
            unk3: u32::MAX,
            unk4: u32::MAX,
            unk5: 0xffff,
        };
        let mut cursor = std::io::Cursor::new(Vec::new());
        data.write_le(&mut cursor).unwrap();
        assert_eq!(
            cursor.into_inner(),
            hex("18010000 0a020100 00000000 ffffffff ffffffff ffff0000")
        );
    }
}

/// One glamour plate (7.57's MirageManager.GlamourPlate): an item and two stains for each of its 12 slots (main hand,
/// off hand, head, body, hands, legs, feet, earrings, necklace, bracelets, right ring, left ring.)
#[binrw]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GlamourPlate {
    pub item_ids: [u32; 12],
    pub stain0: [u8; 12],
    pub stain1: [u8; 12],
}

/// One action's line in `CraftingActionPreviews`.
#[binrw]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CraftingActionPreview {
    /// The class's CraftAction row.
    pub action_id: u32,
    /// Its progress efficiency now (potency times the buffs, %), 0x8000 set when that isn't its usual potency.
    pub progress_efficiency: u16,
    /// The same for quality.
    pub quality_efficiency: u16,
    /// The progress and quality it would add now.
    pub progress: u32,
    pub quality: u32,
    /// 0 usable, 1 not learnt yet, 2 not enough CP, 3 not usable now (first step only, needs Inner Quiet, a Good condition…).
    pub state: u32,
}
