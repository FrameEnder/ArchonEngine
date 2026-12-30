use std::time::Instant;

use kawari::{
    common::{HandlerId, ObjectId, ObjectTypeId, Position},
    ipc::zone::{ActionRequest, ServerZoneIpcSegment},
};

use crate::ClientId;

#[derive(Debug, Clone)]
pub enum QueuedTaskData {
    CastAction {
        request: ActionRequest,
        /// Currently means if it has a cast bar.
        interruptible: bool,
    },
    /// A player's action lands on these event NPCs and objects of the layout (`FromServer::ActionOnEventObject`.)
    ActionOnEventObjects {
        action: u32,
        targets: Vec<kawari::common::ObjectTypeId>,
    },
    /// An NPC begins an action its director wanted while its last one was still going (`npc_behavior::own_action_over`.)
    NpcActs { action: u32, target: ObjectId },
    /// An NPC's cast of its own begins (`npc_behavior::begin_action`), once its last action and its step are over.
    NpcBegins {
        request: ActionRequest,
        cast_time: f32,
    },
    LoseStatusEffect {
        effect_id: u16,
        effect_param: u16,
        effect_source_actor_id: ObjectId,
    },
    /// A familiar just spawned comes into view (`familiar::appears`), or `came_along` to another zone.
    FamiliarAppears { came_along: bool },
    /// The Beastmaster's familiar leaves after its Aetheric Burst or Final Sting, if it's still this one.
    FamiliarLeaves { familiar: ObjectId },
    /// A Beastmaster's combo hits (`instinct.rs`): its action, on whom, and what it leaves.
    InstinctCombo {
        target: ObjectId,
        action: u32,
        leaves: u8,
    },
    /// A Beastmaster's affinity (or their combos in a row) may have run out: the gauge again.
    InstinctFades,
    /// Doom a familiar gave: whoever has it still falls.
    DoomFalls { by: ObjectId },
    /// An NPC that used its dying action dies now (`Timeline::dying_action`.)
    FinishDying,
    /// Tell everyone nearby an actor was defeated, and by whom (ActorControl Defeated, 2 s after it died, as retail.)
    SendDefeated {
        actor_id: ObjectId,
        killer: ObjectId,
    },
    /// A battle NPC a key item took (`event_item_effects.json`'s `captures`) goes: `actor::capture_battle_npc`.
    /// (`quietly`: gone without being shown defeated, `event_item_effects::Effects::quiet`.)
    Captured { actor_id: ObjectId, quietly: bool },
    /// Fade out a dead actor.
    DeadFadeOut {
        actor_id: ObjectId,
        respawn_layout_id: Option<u32>,
    },
    /// Despawn a dead actor.
    DeadDespawn {
        actor_id: ObjectId,
        respawn_layout_id: Option<u32>,
    },
    /// Complete a director's EventAction (row `id`) on `target`
    CastEventAction { target: ObjectId, id: u32 },
    /// Complete a quest's EventAction (its progress bar, EventAction row `id`), which moving, an enemy's attack or
    /// paralysis can interrupt (`Instance::interrupt_event_action`.)
    QuestEventAction { id: u32 },
    /// A key item thrown or placed on the ground (`action::start_event_item_on_ground`): its cast bar ends (`landed_on`
    /// None), then, if it landed on an event object, that object's quest event starts.
    EventItemOnGround {
        request: ActionRequest,
        position: Position,
        landed_on: Option<ObjectTypeId>,
    },
    /// Make a fish bite.
    FishBite,
    /// A player an action walks towards `towards` (`EffectsBuilder::walk_to_caster`): `from_actor_id`, the player, is
    /// sent `ForcedMoveTowards` and shown in `pose` (ActorControl 82) to everyone near.
    WalkToCaster {
        towards: ObjectId,
        speed: u8,
        pose: u32,
    },
    /// The end of `WalkToCaster`: `ForcedMoveEnd`, and the pose undone (82 with 0) if there was one.
    WalkToCasterEnd { pose: u32 },
    /// Seal a boss wall.
    SealBossWall { id: u32, place_name: u32 },
    /// A battle NPC's action landed on players (not missed or dodged): the director hears of it as the hit lands
    /// (`onActionLanded`: the clay golems' Sand Breath and True Grit, whose second line comes only when they hit.)
    ActionLanded {
        layout_id: u32,
        action_id: u32,
        players: u32,
        /// Who cast it (the callback's fifth argument: several helpers share layout 0.)
        caster: ObjectId,
        /// The NPCs with a layout ID it landed on (`onActionLandedOnNpcs`: Chasing Shadows' Yda and Papalymo shout
        /// when the boss's 863 first lands on them.)
        npcs: Vec<u32>,
    },
    /// A battle NPC's action was evaded by `from_actor_id` with a status (`EffectsBuilder::evaded_with`): the
    /// director hears of it as the hit would have landed (`onActionEvaded`.)
    ActionEvaded {
        layout_id: u32,
        action_id: u32,
        caster: ObjectId,
    },
    /// A player's action whose script asked for the director to hear of it (`EffectsBuilder::heard`), from the player
    /// (`onPlayerAction`): the Path Infernal's duty's 34515, whose first use ends the hints to use it.
    PlayerAction { action_id: u32 },
    /// Generically send a packet segment, only used for `do_change_zone`. Don't abuse this as a generic task, you almost certainly want to create a new variant.
    PacketSegment { segment: ServerZoneIpcSegment },
    /// A fashion accessory comes out (`action::ornament_arrives`.)
    OrnamentArrives { id: u32 },
    /// A mount appearing under `from_actor_id` (its Mount packet), sent to everyone near, itself too (`action.rs`.)
    MountArrives { segment: ServerZoneIpcSegment },
    /// An action's result as its hit lands (EffectResultBasic), sent to everyone near `from_actor_id`, the target.
    EffectResultLands { segment: ServerZoneIpcSegment },
    /// What an action gave `from_actor_id` (statuses, ticks, barriers) lands (`landings::land`.)
    StatusesLand {
        landing: Box<crate::server::landings::Landing>,
    },
    /// Used by directors since its tough to fit this into the director logic.
    WarpToPopRange { zone_id: u16, id: u32 },
    /// Reset a player's action combo status.
    ResetCombo,
    /// An NPC leaves its battle stance, if it still has nothing to fight.
    SheatheWeapon,
    /// Respawn a new mob.
    RespawnMob { layout_id: u32 },
    /// Ends a FATE.
    EndFate { fate_id: u32 },
    /// Brings out one of a horde FATE's enemies (`fate::bring_out`): its first, or one for a defeated one.
    /// (`base_id`: which of its layout's BNpcBases, for one that has several; 0 for one that hasn't.)
    FateBringOut {
        fate_id: u32,
        layout_id: u32,
        base_id: u32,
    },
    /// One of a FATE's own side comes (`fate_cast::own_side_comes`): its place in `FateInstance::own_side`.
    FateOwnSideComes {
        fate_id: u32,
        group: usize,
        index: usize,
    },
    /// A FATE that was getting ready runs (`fate_schedule::prologue`.)
    BeginFate { fate_id: u32 },
    /// One of a horde FATE's enemies has been defeated (`fate::horde_defeat`), as its Defeated goes out.
    FateDefeat {
        fate_id: u32,
        layout_id: u32,
        base_id: u32,
    },
    /// One of a FATE's own side has fallen, as its Defeated goes out (`fate_cast::own_side_falls`.)
    FateOwnSideFalls { fate_id: u32, layout_id: u32 },
    /// A failed FATE's enemies still standing leave (`fate::FAILED_ENEMIES_LEAVE_AFTER`.)
    FateEnemiesLeave { fate_id: u32 },
    /// Another FATE of one of the zone's groups comes (`Instance::fate_groups`, by its index), if its place is empty.
    NextFate { group: usize },
    /// Tells everyone here a FATE's state (FateInit): a boss FATE's 5 as its boss falls and 0 after it's over
    /// (`fate::BOSS_ENDING_AFTER`.)
    FateState {
        fate_id: u32,
        state: kawari::common::FateState,
    },
    /// Terminates a director.
    TerminateDirector { handler_id: HandlerId },
    /// An NPC's leap lands it beside `target` (`npc_behavior::NPC_LEAPS`.)
    LeapTo { target: ObjectId, short_of: f32 },
}

#[derive(Debug, Clone)]
pub struct QueuedTask {
    pub point: Instant,
    pub from_id: ClientId,
    pub from_actor_id: ObjectId,
    pub data: QueuedTaskData,
}

impl PartialEq for QueuedTask {
    fn eq(&self, other: &Self) -> bool {
        self.point == other.point
            && self.from_id == other.from_id
            && self.from_actor_id == other.from_actor_id
    }
}
