use diesel::prelude::*;
use kawari::{
    common::{CharacterMode, ClientLanguage, EquipDisplayFlag, ObjectId, Position},
    constants::{
        ACHIEVEMENT_BITMASK_SIZE, ACHIEVEMENT_HISTORY_SIZE, ACTIVE_HELP_BITMASK_SIZE,
        ADVENTURE_BITMASK_SIZE, ADVENTURER_PLATE_PORTRAIT_SIZE, ADVENTURER_PLATE_SIZE,
        AETHER_CURRENT_BITMASK_SIZE, AETHER_CURRENT_COMP_FLG_SET_BITMASK_SIZE,
        AETHERYTE_UNLOCK_BITMASK_SIZE, BEAST_TRIBE_ARRAY_SIZE, BEASTS_BITMASK_SIZE,
        BUDDY_EQUIP_BITMASK_SIZE, CAUGHT_FISH_BITMASK_SIZE, CAUGHT_SPEARFISH_BITMASK_SIZE,
        CHOCOBO_TAXI_STANDS_BITMASK_SIZE, COMPLETED_LEGACY_QUEST_BITMASK_SIZE,
        COMPLETED_LEVEQUEST_BITMASK_SIZE, COMPLETED_QUEST_BITMASK_SIZE,
        COMPLETED_RECIPES_BITMASK_SIZE, CRYSTALLINE_CONFLICT_ARRAY_SIZE,
        CUTSCENE_SEEN_BITMASK_SIZE, DUNGEON_ARRAY_SIZE, FRAMERS_KIT_BITMASK_SIZE,
        FRONTLINE_ARRAY_SIZE, GATHERED_GATHERING_ITEMS_BITMASK_SIZE, GLASSES_STYLES_BITMASK_SIZE,
        GUILDHEST_ARRAY_SIZE, MAP_DISCOVERY_BITMASK_SIZE, MASKED_CARNIVALE_ARRAY_SIZE,
        MINION_BITMASK_SIZE, MISC_CONTENT_ARRAY_SIZE, MOUNT_BITMASK_SIZE,
        ORCHESTRION_ROLL_BITMASK_SIZE, ORNAMENT_BITMASK_SIZE, RAID_ARRAY_SIZE,
        SPECIAL_CONTENT_ARRAY_SIZE, TITLE_UNLOCK_BITMASK_SIZE, TRIAL_ARRAY_SIZE,
        TRIPLE_TRIAD_CARDS_BITMASK_SIZE, UNLOCK_BITMASK_SIZE, UNLOCKED_MAP_MARKERS_BITMASK_SIZE,
        UNLOCKED_SECRET_RECIPE_BOOKS_BITMASK_SIZE,
    },
    ipc::zone::{GameMasterRank, OnlineStatus, SocialListUILanguages},
};

use crate::{
    AchievementCounters, ActiveQuests, Bitmask, BuddyBarding, BuddyLevels, CharaMake,
    ClassExperience, ClassLevels, FavoriteAetherytes, GlassesIds, GrandCompanyRanks, HuntingLogs,
    InstanceQuery, PartyMembers, PlayerCurrencies, QuestBitmask, SharedFates,
};

#[derive(Insertable, Identifiable, Queryable, Selectable, AsChangeset, Debug, Default, Clone)]
#[diesel(table_name = super::schema::character)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(primary_key(content_id))]
pub struct Character {
    pub content_id: i64,
    pub service_account_id: i64,
    pub actor_id: ObjectId,
    pub gm_rank: GameMasterRank,
    pub name: String,
    pub time_played_minutes: i64,
    pub warrior_of_light: i32,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::classjob)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct ClassJob {
    pub content_id: i64,
    pub current_class: i32,
    pub levels: ClassLevels,
    pub exp: ClassExperience,
    pub first_class: i32,
    pub rested_exp: i32,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::customize)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Customize {
    pub content_id: i64,
    pub chara_make: CharaMake,
    pub city_state: i32,
    pub remake_mode: i32,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::quest)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Quest {
    pub content_id: i64,
    pub completed: QuestBitmask<COMPLETED_QUEST_BITMASK_SIZE>,
    pub active: ActiveQuests,
    pub completed_legacy: Bitmask<COMPLETED_LEGACY_QUEST_BITMASK_SIZE>,
    pub unlocked_map_markers: Bitmask<UNLOCKED_MAP_MARKERS_BITMASK_SIZE>,
    pub completed_levequests: Bitmask<COMPLETED_LEVEQUEST_BITMASK_SIZE>,
    pub gathered_gathering_items: QuestBitmask<GATHERED_GATHERING_ITEMS_BITMASK_SIZE>,
    pub shared_fates: SharedFates,
    /// The recipes made at least once, by recipe ID (the Crafting Log's completion marks.)
    pub completed_recipes: QuestBitmask<COMPLETED_RECIPES_BITMASK_SIZE>,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::aetheryte)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Aetheryte {
    pub content_id: i64,
    pub unlocked: Bitmask<AETHERYTE_UNLOCK_BITMASK_SIZE>,
    pub homepoint: i32,
    pub favorite_aetherytes: FavoriteAetherytes,
    pub free_aetheryte: i32,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::volatile)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Volatile {
    pub content_id: i64,
    pub position: Position,
    pub rotation: f64,
    pub zone_id: i32,
    pub query: InstanceQuery,
    pub display_flags: EquipDisplayFlag,
    pub title: i32,
    pub is_online: bool,
    pub client_language: ClientLanguage,
    pub mode: CharacterMode,
    pub mode_arg: i32,
    pub current_mount: i32,
    /// The adventurer plate's portrait, as the client sent it (empty if it never did.)
    pub portrait: Bitmask<ADVENTURER_PLATE_PORTRAIT_SIZE>,
    /// The adventurer plate (CharaCardData), as the client last saved it (empty if it never did.)
    pub adventurer_plate: Bitmask<ADVENTURER_PLATE_SIZE>,
    /// When the client last saved the adventurer plate (Unix seconds, 0 if it never did.)
    pub adventurer_plate_saved: i64,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::inventory)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Inventory {
    pub content_id: i64,
    pub contents: crate::inventory::Inventory,
    // Not technically part of the "Inventory"-inventory
    pub equipped_glasses_ids: GlassesIds,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::aether_current)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct AetherCurrent {
    pub content_id: i64,
    pub comp_flg_set: Bitmask<AETHER_CURRENT_COMP_FLG_SET_BITMASK_SIZE>,
    pub unlocked: Bitmask<AETHER_CURRENT_BITMASK_SIZE>,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::companion)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Companion {
    pub content_id: i64,
    pub unlocked_equip: Bitmask<BUDDY_EQUIP_BITMASK_SIZE>,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::content)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Content {
    pub content_id: i64,
    pub unlocked_special_content: Bitmask<SPECIAL_CONTENT_ARRAY_SIZE>,
    pub unlocked_raids: Bitmask<RAID_ARRAY_SIZE>,
    pub unlocked_dungeons: Bitmask<DUNGEON_ARRAY_SIZE>,
    pub unlocked_guildhests: Bitmask<GUILDHEST_ARRAY_SIZE>,
    pub unlocked_trials: Bitmask<TRIAL_ARRAY_SIZE>,
    pub unlocked_crystalline_conflicts: Bitmask<CRYSTALLINE_CONFLICT_ARRAY_SIZE>,
    pub unlocked_frontlines: Bitmask<FRONTLINE_ARRAY_SIZE>,
    pub cleared_raids: Bitmask<RAID_ARRAY_SIZE>,
    pub cleared_dungeons: Bitmask<DUNGEON_ARRAY_SIZE>,
    pub cleared_guildhests: Bitmask<GUILDHEST_ARRAY_SIZE>,
    pub cleared_trials: Bitmask<TRIAL_ARRAY_SIZE>,
    pub cleared_crystalline_conflicts: Bitmask<CRYSTALLINE_CONFLICT_ARRAY_SIZE>,
    pub cleared_frontlines: Bitmask<FRONTLINE_ARRAY_SIZE>,
    pub cleared_masked_carnivale: Bitmask<MASKED_CARNIVALE_ARRAY_SIZE>,
    pub unlocked_misc_content: Bitmask<MISC_CONTENT_ARRAY_SIZE>,
    pub cleared_misc_content: Bitmask<MISC_CONTENT_ARRAY_SIZE>,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::unlock)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Unlock {
    pub content_id: i64,
    pub unlocks: Bitmask<UNLOCK_BITMASK_SIZE>,
    pub seen_active_help: Bitmask<ACTIVE_HELP_BITMASK_SIZE>,
    pub minions: Bitmask<MINION_BITMASK_SIZE>,
    pub mounts: Bitmask<MOUNT_BITMASK_SIZE>,
    pub orchestrion_rolls: Bitmask<ORCHESTRION_ROLL_BITMASK_SIZE>,
    pub cutscene_seen: Bitmask<CUTSCENE_SEEN_BITMASK_SIZE>,
    pub ornaments: Bitmask<ORNAMENT_BITMASK_SIZE>,
    pub caught_fish: Bitmask<CAUGHT_FISH_BITMASK_SIZE>,
    pub caught_spearfish: Bitmask<CAUGHT_SPEARFISH_BITMASK_SIZE>,
    pub adventures: Bitmask<ADVENTURE_BITMASK_SIZE>,
    pub triple_triad_cards: Bitmask<TRIPLE_TRIAD_CARDS_BITMASK_SIZE>,
    pub glasses_styles: Bitmask<GLASSES_STYLES_BITMASK_SIZE>,
    pub chocobo_taxi_stands: Bitmask<CHOCOBO_TAXI_STANDS_BITMASK_SIZE>,
    pub titles: Bitmask<TITLE_UNLOCK_BITMASK_SIZE>,
    /// Which parts of which maps have been discovered, see `MAP_DISCOVERY_BITMASK_SIZE`.
    pub map_discovery: Bitmask<MAP_DISCOVERY_BITMASK_SIZE>,
    /// Completed achievements (Achievement sheet rows), see `ACHIEVEMENT_BITMASK_SIZE`.
    pub achievements: Bitmask<ACHIEVEMENT_BITMASK_SIZE>,
    /// The last five achievements completed, newest first, as little-endian u16s.
    pub achievement_history: Bitmask<ACHIEVEMENT_HISTORY_SIZE>,
    /// The counters "do this N times" achievements count, by their Key (see `zone_connection/achievement.rs`.)
    pub achievement_counters: AchievementCounters,
    /// The achievements whose item has been claimed (`ZoneConnection::claim_achievement_reward`.)
    pub achievement_rewards: Bitmask<ACHIEVEMENT_BITMASK_SIZE>,
    /// The currencies the client counts outside the inventory (Achievement Certificates), see `player_currency.rs`.
    pub player_currencies: PlayerCurrencies,
    /// The Hunting Log's progress, a log at a time (only those begun; see `hunting_log.rs`.)
    pub hunting_log: HuntingLogs,
    /// The Gold Saucer's lotteries: today's Mini Cactpot tickets, the week's Jumbo Cactpot (see `gold_saucer.rs`.)
    pub gold_saucer: crate::gold_saucer::GoldSaucerState,
    /// The rank with each allied society, a byte a society (see `zone_connection/allied_society.rs`.)
    pub allied_society_ranks: Bitmask<BEAST_TRIBE_ARRAY_SIZE>,
    /// The beasts a Beastmaster has: bit N is the XBMPet sheet's row N + 1 (`ZoneConnection::send_beasts`.)
    pub beasts: Bitmask<BEASTS_BITMASK_SIZE>,
    /// The secret recipe books learned: bit N is the SecretRecipeBook sheet's row N.
    pub secret_recipe_books: Bitmask<UNLOCKED_SECRET_RECIPE_BOOKS_BITMASK_SIZE>,
    /// The framer's kits learned, by their items' AdditionalData.
    pub framers_kits: Bitmask<FRAMERS_KIT_BITMASK_SIZE>,
    /// The beasts on a Beastmaster's three Battlehorns, a byte each (the XBMPet sheet's rows, 0 for none.)
    pub battlehorns: Bitmask<3>,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::mentor)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Mentor {
    pub content_id: i64,
    pub version: i32,
    pub is_battle: i32,
    pub is_trade: i32,
    pub is_novice: i32,
    pub is_returner: i32,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::search_info)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct SearchInfo {
    pub content_id: i64,
    pub online_status: OnlineStatus,
    pub comment: String,
    pub selected_languages: SocialListUILanguages,
}

#[derive(Insertable, Identifiable, Queryable, Selectable, AsChangeset, Debug, Default, Clone)]
#[diesel(table_name = super::schema::friends)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(primary_key(id))]
pub struct Friends {
    // Fake ID because diesel doesn't support tables without primary IDs
    pub id: i64,
    pub content_id: i64,
    pub friend_content_id: i64,
    pub group_icon: i32,
    pub invite_time: i64,
    pub is_pending: i32,
}

#[derive(Insertable, Queryable, Selectable, AsChangeset, Debug, Default, Clone)]
#[diesel(table_name = super::schema::party)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(primary_key(id))]
pub struct Party {
    pub id: i64,
    pub leader_content_id: i64,
    pub members: PartyMembers,
}

#[derive(Insertable, Queryable, Selectable, AsChangeset, Debug, Default, Clone)]
#[diesel(table_name = super::schema::linkshells)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(primary_key(id))]
pub struct Linkshells {
    pub id: i64,
    pub name: String,
    pub creation_time: i64,
    pub is_crossworld: bool,
}

#[derive(Insertable, Identifiable, Queryable, Selectable, AsChangeset, Debug, Default, Clone)]
#[diesel(table_name = super::schema::linkshell_members)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(primary_key(id))]
pub struct LinkshellMembers {
    // Fake ID because diesel doesn't support tables without primary IDs
    pub id: i64,
    pub content_id: i64,
    pub linkshell_id: i64,
    pub invite_time: i64,
    pub rank: i32,
}

#[derive(Insertable, Identifiable, Queryable, Selectable, AsChangeset, Debug, Default, Clone)]
#[diesel(table_name = super::schema::mail)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(primary_key(id))]
pub struct Mail {
    // Fake ID because diesel doesn't support tables without primary IDs
    pub id: i64,
    pub kind: i32,
    pub read: bool,
    pub timestamp: i64,
    pub recipient_content_id: i64,
    pub sender_content_id: i64,
    pub message: String,
    pub attached_items: String,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::grand_company)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct GrandCompany {
    pub content_id: i64,
    pub active_company: kawari::ipc::zone::GrandCompany,
    pub company_ranks: GrandCompanyRanks,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::buddy)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Character, foreign_key = content_id))]
#[diesel(primary_key(content_id))]
pub struct Buddy {
    pub content_id: i64,
    pub name: String,
    pub rank: i32,
    pub stars: i32,
    pub levels: BuddyLevels,
    pub exp: i32,
    pub color: i32,
    /// Skill points to spend (PlayerSetup's companion_skill_points.)
    pub skill_points: i32,
    /// The BuddyAction it was last told (3 Follow, 4 Free, 5 Defender, 6 Attacker, 7 Healer Stance.)
    pub active_command: i32,
    pub favorite_feed: i32,
    /// Its barding, as BuddyEquip rows: head, body, legs (0 for none.)
    pub barding: BuddyBarding,
}

#[derive(Insertable, Identifiable, Queryable, Selectable, AsChangeset, Debug, Default, Clone)]
#[diesel(table_name = super::schema::house)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(primary_key(house_id))]
pub struct House {
    pub house_id: i64,
    pub owner_id: i64,
    pub is_free_company: bool,
    pub is_locked: bool,
    pub house_type: i32,
    pub house_name: String,
    pub house_greeting: String,
    pub appeal_tags: String,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::house_exterior)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(House, foreign_key = house_id))]
#[diesel(primary_key(house_id))]
pub struct HouseExterior {
    pub house_id: i64,
    pub details: String,
    pub inventory: String,
    pub storeroom: String,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::house_interior)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(House, foreign_key = house_id))]
#[diesel(primary_key(house_id))]
pub struct HouseInterior {
    pub house_id: i64,
    pub orchestrion_song: i32,
    pub house_style: i32,
    pub details: String,
    pub inventory: String,
    pub storeroom: String,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::house_ban_list)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(House, foreign_key = house_id))]
#[diesel(primary_key(house_id))]
pub struct HouseBanList {
    pub house_id: i64,
    pub account_id: i64,
    pub banned_until: i64,
}

#[derive(
    Insertable,
    Identifiable,
    Queryable,
    Selectable,
    Associations,
    AsChangeset,
    Debug,
    Default,
    Clone,
)]
#[diesel(table_name = super::schema::house_shared_tenants)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(House, foreign_key = house_id))]
#[diesel(primary_key(house_id))]
pub struct HouseSharedTenants {
    pub house_id: i64,
    pub account_id: i64,
    pub permissions: i64,
}
