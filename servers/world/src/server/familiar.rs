//! The Beastmaster's beasts: which enemies can be captured and how likely, the Battlehorns that call them, and the familiar
//! that comes, follows and fights beside its master and does what it's told. See `docs/src/fork/beastmaster.md`.
//!
//! The packets, their order and their times are from Bob's Chronofoil capture 65d51be7 (2026-12-29: two captures that
//! failed and one that didn't, four summonings of two beasts, a zone change, five fights at levels 3 and 4.) What no capture
//! has (everything past level 4) is the game's own texts and sheets and the wikis', and said where it is.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use kawari::{
    common::{ObjectId, ObjectTypeId, ObjectTypeKind, STRIKING_DUMMY_NAME_ID},
    config::get_config,
    ipc::zone::{
        ActionRequest, ActionType, ActorControlCategory, BattleNpcSubKind, CharacterDataFlag,
        CommonSpawn, Condition, DisplayFlag, ObjectKind, SpawnNpc, TargetEffectKind,
    },
};
use parking_lot::Mutex;

use crate::{
    ClientId, FromServer, GameData, ToServer,
    lua::{EffectsBuilder, GaugeField, GaugeOp, PeriodicKind, PeriodicSpec},
    server::{
        WorldServer,
        action::{apply_gauge_ops, knocked_back_to, party_of, throw_npc},
        actor::{
            NetworkedActor, NpcState, create_npc_common_spawn, update_actor_hp_mp,
            update_actor_hp_mp_after_hit,
        },
        companion,
        effect::{gain_effect_instance, lose_effect_instance, send_effects_list},
        instance::Instance,
        instinct::{HEARTS, Instinct, MOONSTALKER, SUNSTRIDER, WAVERING_HEART, WAVERS_FOR, WINDOW},
        landings::{self, Arriving, Landing},
        modifiers,
        network::{DestinationNetwork, NetworkState},
        npc_behavior::set_auto_attack_due,
        pet,
        task::QueuedTaskData,
    },
};

pub const CLASSJOB_BEASTMASTER: u8 = 43;

/// How many beasts there are (the XBMPet sheet's rows, from 1.)
pub const BEASTS: u8 = 50;
/// The familiar of row N is BNpcBase 18915 + N under BNpcName 14406 + N (all fifty in the sheets; the capture's two.)
pub const FAMILIAR_BASE: u32 = 18915;
const FAMILIAR_NAME: u32 = 14406;
/// Its Trick is action 44933 + 2N and its Tempered Release the next one (the Pet sheet's first two abilities), and all of
/// them have Aetheric Burst.
const TRICKS: u32 = 44933;
pub const AETHERIC_BURST: u32 = 44934;

/// Each beast's auto-attack and kin (the XBMPet sheet's Action and Classification: 1 Beastkin, 2 Vilekin, 3 Cloudkin, 4
/// Seedkin, 5 Wavekin, 6 Scalekin, 7 Soulkin, 8 Ashkin), and its Trick's affinity (its text: 1 Volant, 2 Rampant, 3 Durant,
/// 4 Eldritch.)
const KINDS: [(u32, u8, u8); BEASTS as usize] = [
    (45187, 1, 2), // Cu Sith
    (48643, 1, 2), // squirrel
    (45188, 1, 2), // lamb
    (48648, 5, 3), // pugil
    (49696, 1, 2), // opo-opo
    (48647, 3, 4), // dodo
    (48645, 7, 4), // coblyn
    (45187, 2, 2), // diremite
    (49695, 5, 3), // megalocrab
    (45187, 2, 1), // wespe
    (48646, 3, 1), // vulture
    (45188, 4, 2), // mandragora
    (49692, 8, 4), // geshunpest
    (45187, 6, 2), // puk
    (48648, 5, 3), // crab
    (45186, 2, 3), // mantis
    (49689, 8, 4), // slime
    (45186, 7, 3), // dullahan
    (49689, 3, 1), // bat
    (49697, 4, 1), // flying trap
    (48644, 6, 3), // ziz
    (45187, 4, 2), // sabotender
    (48647, 7, 4), // golem
    (45187, 3, 3), // apkallu
    (49692, 6, 4), // adamantoise
    (45188, 1, 2), // buffalo
    (48644, 5, 3), // uragnite
    (49694, 2, 4), // worm
    (49691, 7, 2), // spriggan
    (45188, 1, 2), // goobbue
    (45188, 5, 4), // gigantoad
    (45187, 3, 1), // colibri
    (48645, 1, 4), // coeurl
    (48644, 6, 3), // raptor
    (49691, 6, 2), // drake
    (48647, 4, 4), // treant
    (45186, 2, 2), // antling
    (45186, 1, 2), // chimera
    (45188, 4, 2), // morbol
    (49693, 8, 1), // ghost
    (48648, 5, 3), // salamander
    (45187, 6, 3), // cobra
    (45186, 6, 3), // hydra
    (49693, 2, 1), // damselfly
    (49694, 8, 4), // rotting goobbue
    (49698, 3, 1), // zu
    (49690, 7, 3), // ice golem
    (49695, 5, 3), // Karlabos
    (45187, 4, 4), // rafflesia
    (48645, 1, 4), // behemoth
];

/// The one that leaves with its Tempered Release: the wespe's Final Sting.
const WESPE: u8 = 10;
/// Its HP is this share of its master's: 120 of 130 at level 3, 129 of 140 at 4, the sabotender's and the Cu Sith's alike.
const HP_SHARE: f32 = 0.922;
const MP: u16 = 10000;

/// Its auto-attacks: the first in the instant its master strikes (five fights of five), the next 1.3 to 1.4 s after (1.30,
/// 1.42, 1.42; 1.02 and 0.66 where the fight ended them sooner), then one every 3 s or so: 3.0 and 3.1 s, as the author of the
/// client's gauge measured them. None of the capture's fights lasted to a third.
const SECOND_SWING_AFTER: Duration = Duration::from_millis(1380);
const SWINGS_EVERY: f32 = 3.05;
/// What each gives its TP gauge from 8, Wild Heart II (the same measurements, and Icy Veins.)
const TP_A_SWING: i16 = 12;
const FAMILIAR_TP_LEVEL: u8 = 8;
/// How near what it attacks it gets (its auto-attacks reach 5 or 25 yalms by the Action sheet.)
const ATTACK_RANGE: f32 = 3.0;
/// It acts this long after it's told to (measured by the MagitekRoutine project.)
const OBEYS_AFTER: Duration = Duration::from_millis(200);

/// Out of battle a twentieth of its health comes back each half second.
const RESTS_BY: u32 = 20;

/// "Interest Captured" on the enemy, "Capturing Interest" on the one who used Capture, 120 s each.
const INTEREST_CAPTURED: u16 = 4626;
const CAPTURING_INTEREST: u16 = 4624;
const INTEREST_LASTS: f32 = 120.0;

/// One with Nature, from the summoning (level 18) till it's spent on Tempered Release or Borrow.
pub const ONE_WITH_NATURE: u16 = 4601;
const ONE_WITH_NATURE_LEVEL: u8 = 18;
/// Lingering Vantage, spent on a Parting Blow.
const LINGERING_VANTAGE: u16 = 4614;
/// The kinships Borrow gives, by kin: 4602 to 4609 last 90 s, and 4644 to 4651 hold while the familiar is out ("Expiration
/// timer is halted while your familiar is summoned.") The Status sheet has the two sets under the same names; that this is
/// what the second is for is a guess.
const KINSHIPS: u16 = 4601;
const KINSHIPS_HELD: u16 = 4643;
const KINSHIP_LASTS: f32 = 90.0;

/// The Battlehorns' actions and their recast (the recast groups 4, 5 and 6), which begins as the familiar leaves in battle:
/// 90 s (the wikis: no capture has it.)
const HORNS: [u32; 3] = [44881, 44892, 44894];
const HORN_GROUPS: u32 = 4;
const HORN_RECAST: u32 = 9000;
/// The levels from which a summoning makes Tempered Release and Borrow ready again, and their recast groups.
const READY_AGAIN: [(u8, u32); 2] = [(30, 7), (34, 8)];

/// Gauge's answers (LogMessage rows): no pact can be forged with it; too strong; already befriended; and from the least
/// likely to the surest.
const LOG_NO_PACT: u32 = 11217;
const LOG_TOO_STRONG: u32 = 11443;
const LOG_BEFRIENDED: u32 = 11425;
const LOG_ODDS: [u32; 5] = [11218, 11219, 11220, 11221, 11222];

/// ActorControlSelf after a familiar is gone or changed, unnamed: 1509 `[2876, its master, it]` on everyone.
const FAMILIAR_LEFT: u32 = 1509;
const FAMILIAR_LEFT_ARG: u32 = 2876;
/// As a familiar comes into view, 0.8 s after its spawn: ActorControl 36 with this timeline.
const APPEARS_WITH: u32 = 14874;
/// Coming along to another zone instead: 267 `[0]` and 54 `[1]`.
const CAME_ALONG: u32 = 267;
const NAME_SHOWN: u32 = 54;

/// What the action scripts ask for (`effects:capture()` and the rest.)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BeastOrder {
    /// Gauge: how likely a capture is.
    Gauge,
    /// Capture: the target's marked.
    Capture,
    /// A Battlehorn, from 1.
    Battlehorn(u8),
    Trick,
    Release,
    PartingBlow,
    /// The familiar's kinship.
    Borrow,
    /// An instinctual skill of the Beastmaster's own: its affinity and the potency it had.
    Instinct {
        affinity: u8,
        potency: u16,
    },
}

/// What the zone connection keeps of a character's beasts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bestiary {
    /// Bit N is beast N + 1.
    pub learned: Vec<u8>,
    /// The beasts on the three Battlehorns, 0 for none.
    pub horns: [u8; 3],
}

impl Bestiary {
    pub fn has(&self, beast: u8) -> bool {
        let bit = beast.saturating_sub(1) as usize;
        self.learned
            .get(bit / 8)
            .is_some_and(|byte| byte & (1 << (bit % 8)) != 0)
    }
}

/// A familiar that's out.
#[derive(Debug, Clone)]
struct Out {
    beast: u8,
    /// Its horn, from 1.
    horn: u8,
    pet_id: u32,
    /// Its actor (none on the way between two zones.)
    actor: Option<ObjectId>,
    /// Its level and its master's maximum HP as it was made: it follows both.
    level: u8,
    master_hp: u32,
}

/// A Beastmaster, by their actor.
#[derive(Debug, Clone, Default)]
pub struct Beastmaster {
    bestiary: Bestiary,
    out: Option<Out>,
    instinct: Instinct,
    /// The kinship borrowed: its kin and the horn it came from.
    kinship: Option<(u8, u8)>,
}

/// An enemy marked by Capture, whose success is decided as it falls.
#[derive(Debug, Clone, Copy)]
pub struct Interest {
    pub beast: u8,
    pub chance: f32,
    until: Instant,
}

/// The chance of a capture: an enemy above one's level never; otherwise the lower its health as Capture is used and the
/// further below one's level, the better.
///
/// The game says only that ("inversely proportional to the target's HP", "increases if the target is a lower level than
/// you"), and nobody has published numbers: this is a guess. It gives what's gone of its health, 5 % more for each level
/// below, and never less than 5 %; so a cactuar at 34 % of its health at Bob's own level is 66 %, which Gauge called
/// "should be easy", the fourth of its five answers. (Of his three captures the two that failed were of enemies two levels
/// above him.)
pub fn chance(health_share: f32, level: u8, enemy_level: u8) -> f32 {
    if enemy_level > level {
        return 0.0;
    }
    let below = (level - enemy_level) as f32;
    (1.0 - health_share.clamp(0.0, 1.0) + 0.05 * below).clamp(0.05, 1.0)
}

/// What Gauge says of a chance: a fifth of the scale each.
fn odds_message(chance: f32) -> u32 {
    LOG_ODDS[((chance * 5.0) as usize).min(LOG_ODDS.len() - 1)]
}

/// What Gauge answers.
pub fn gauge_message(
    beast: Option<u8>,
    bestiary: &Bestiary,
    health_share: f32,
    level: u8,
    enemy_level: u8,
) -> u32 {
    let Some(beast) = beast else {
        return LOG_NO_PACT;
    };
    if bestiary.has(beast) {
        return LOG_BEFRIENDED;
    }
    if enemy_level > level {
        return LOG_TOO_STRONG;
    }
    odds_message(chance(health_share, level, enemy_level))
}

/// The beast an enemy's model (ModelChara's Type, Model and Base) is, of these familiars' (`GameData::beast_of`): the same
/// model, the one with the same Base first.
pub fn same_beast(enemy: (u8, u16, u8), familiars: &[(u8, (u8, u16, u8))]) -> Option<u8> {
    let of_its_model =
        |(_, familiar): &&(u8, (u8, u16, u8))| (familiar.0, familiar.1) == (enemy.0, enemy.1);
    familiars
        .iter()
        .filter(of_its_model)
        .find(|(_, familiar)| familiar.2 == enemy.2)
        .or_else(|| familiars.iter().find(of_its_model))
        .map(|(beast, _)| *beast)
}

fn send_self(network: &mut NetworkState, owner: ObjectId, category: ActorControlCategory) {
    network.send_to_by_actor_id(
        owner,
        FromServer::ActorControlSelf(category),
        DestinationNetwork::ZoneClients,
    );
}

fn unknown(category: u32, params: [u32; 3]) -> ActorControlCategory {
    ActorControlCategory::Unknown {
        category,
        param1: params[0],
        param2: params[1],
        param3: params[2],
        param4: 0,
        param5: 0,
    }
}

/// What the owner's client is told of its pet: SetupPet, then SetPetParameters.
fn setup_pet(network: &mut NetworkState, owner: ObjectId, pet_id: u32, actor: ObjectId) {
    send_self(
        network,
        owner,
        ActorControlCategory::SetupPet {
            owner_id: owner,
            pet_id,
            pet_actor_id: actor,
            unk2: 1,
            unk3: 1,
        },
    );
    pet_parameters(network, owner, pet_id);
}

fn pet_parameters(network: &mut NetworkState, owner: ObjectId, pet_id: u32) {
    send_self(
        network,
        owner,
        ActorControlCategory::SetPetParameters {
            pet_id,
            unk2: 2,
            unk3: 5,
            unk4: 7,
        },
    );
}

fn has_status(instance: &Instance, actor: ObjectId, status: u16) -> bool {
    instance
        .find_actor(actor)
        .and_then(NetworkedActor::status_effects)
        .is_some_and(|effects| effects.get(status).is_some())
}

fn is_fighting(instance: &Instance, player: ObjectId) -> bool {
    matches!(instance.find_actor(player), Some(NetworkedActor::Player { conditions, .. })
        if conditions.has_condition(Condition::InCombat))
}

/// The familiar as retail spawned it (BNpcBase, BNpcName, the Pet row, its master's level, flags 0x40020.)
fn familiar_spawn(base: SpawnNpc, owner: ObjectId, master: &CommonSpawn, out: &Out) -> SpawnNpc {
    let hp = familiar_hp(master.max_health_points);
    SpawnNpc {
        common: CommonSpawn {
            base_id: FAMILIAR_BASE + out.beast as u32,
            name_id: FAMILIAR_NAME + out.beast as u32,
            level: master.level,
            health_points: hp,
            max_health_points: hp,
            pet_id: out.pet_id,
            owner_id: owner,
            object_kind: ObjectKind::BattleNpc(BattleNpcSubKind::Pet),
            // (Retail's 0x20 with it, Kawari's INVISIBLE, is left out: nothing seen afterwards would show it.)
            display_flags: DisplayFlag::UNK2,
            position: master.position,
            rotation: master.rotation,
            max_resource_points: MP,
            resource_points: MP,
            ..base.common
        },
        character_data_flags: CharacterDataFlag::from_bits_retain(1),
        normal_scaling: true,
        link_range: 20,
        ..base
    }
}

fn familiar_hp(master: u32) -> u32 {
    ((master as f32 * HP_SHARE).round() as u32).max(1)
}

/// Spawns the familiar that's out beside its master, in their instance.
fn spawn(
    data: &mut WorldServer,
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    owner: ObjectId,
    came_along: bool,
) {
    spawn_with(
        data,
        network,
        owner,
        came_along,
        |instance, actor, master, out| {
            let mut game_data = game_data.lock();
            let base = create_npc_common_spawn(
                &mut game_data,
                FAMILIAR_BASE + out.beast as u32,
                FAMILIAR_NAME + out.beast as u32,
                Some(1),
                master.level as u32,
            );
            let spawn = familiar_spawn(base, owner, master, out);
            instance.insert_npc(actor, spawn, &get_config(), &mut game_data);
        },
    );
}

/// `spawn`, its actor made by `insert` (which reads the game's data.)
fn spawn_with(
    data: &mut WorldServer,
    network: &Arc<Mutex<NetworkState>>,
    owner: ObjectId,
    came_along: bool,
    insert: impl FnOnce(&mut Instance, ObjectId, &CommonSpawn, &Out),
) {
    let Some(out) = data
        .beastmasters
        .get(&owner)
        .and_then(|master| master.out.clone())
    else {
        return;
    };
    let Some(instance) = data.find_actor_instance_mut(owner) else {
        return;
    };
    let Some(NetworkedActor::Player {
        spawn: master,
        parameters,
        ..
    }) = instance.find_actor(owner)
    else {
        return;
    };
    let (master, parameters) = (master.common.clone(), parameters.clone());
    let actor_id = Instance::generate_actor_id();
    {
        let mut network = network.lock();
        setup_pet(&mut network, owner, out.pet_id, actor_id);
    }
    apply_gauge_ops(
        network,
        instance,
        owner,
        &[GaugeOp::Set(GaugeField::Battlehorn, out.horn as i16)],
    );
    insert(instance, actor_id, &master, &out);
    if let Some(NetworkedActor::Npc {
        timeline,
        state,
        parameters: own,
        ..
    }) = instance.find_actor_mut(actor_id)
    {
        timeline.autoattack_action_id = KINDS[out.beast as usize - 1].0;
        timeline.attack_range = ATTACK_RANGE;
        timeline.rotation = None;
        timeline.auto_attack = Some(kawari::common::AutoAttackClock {
            every: SWINGS_EVERY,
            first: Some(0.0),
            second: None,
            after: Default::default(),
        });
        // It hits as hard as its master: its actions' potencies are worked out with their stats.
        *own = parameters;
        *state = NpcState::Follow;
    }
    instance.insert_task(
        ClientId::default(),
        actor_id,
        Duration::from_secs_f32(crate::server::director::PET_APPEARS_AFTER),
        QueuedTaskData::FamiliarAppears { came_along },
    );
    if let Some(out) = data
        .beastmasters
        .get_mut(&owner)
        .and_then(|master| master.out.as_mut())
    {
        out.actor = Some(actor_id);
        out.level = master.level;
        out.master_hp = master.max_health_points;
    }
    tracing::info!(
        "{owner}'s familiar (beast {}) came as {actor_id}",
        out.beast
    );
}

/// Just spawned, it comes into view.
pub(super) fn appears(
    network: &mut NetworkState,
    instance: &Instance,
    actor: ObjectId,
    came_along: bool,
) {
    let shown = if came_along {
        [unknown(CAME_ALONG, [0; 3]), unknown(NAME_SHOWN, [1, 0, 0])]
    } else {
        [
            ActorControlCategory::Appear {
                fade_in: true,
                action_timeline: APPEARS_WITH,
            },
            unknown(NAME_SHOWN, [1, 0, 0]),
        ]
    };
    for category in shown {
        network.send_ac_in_range_instance(instance, actor, category);
    }
}

/// Whether this actor is someone's familiar.
pub fn is_familiar(instance: &Instance, actor: ObjectId) -> bool {
    matches!(instance.find_actor(actor), Some(NetworkedActor::Npc { spawn, .. })
        if spawn.common.owner_id.is_valid()
            && (FAMILIAR_BASE + 1..=FAMILIAR_BASE + BEASTS as u32).contains(&spawn.common.base_id))
}

/// The familiar goes ("Away", Parting Blow, another called, the horn given to another beast, its master fallen or of
/// another class): its horn's recast begins if they're in battle.
pub(super) fn leaves(
    data: &mut WorldServer,
    network: &Arc<Mutex<NetworkState>>,
    owner: ObjectId,
) -> bool {
    let Some(master) = data.beastmasters.get_mut(&owner) else {
        return false;
    };
    let Some(out) = master.out.take() else {
        return false;
    };
    let kinship = master.kinship;
    let Some(instance) = data.find_actor_instance_mut(owner) else {
        return true;
    };
    let fighting = is_fighting(instance, owner);
    if let Some(actor) = out.actor {
        let mut network = network.lock();
        pet::dismiss_one(&mut network, instance, owner, actor, u16::MAX as u32);
        network.send_ac_in_range_instance(
            instance,
            actor,
            unknown(FAMILIAR_LEFT, [FAMILIAR_LEFT_ARG, owner.0, actor.0]),
        );
        if fighting {
            send_self(
                &mut network,
                owner,
                ActorControlCategory::SetCooldownTimerMax {
                    cooldown_group: HORN_GROUPS + out.horn as u32 - 2,
                    action_id: HORNS[out.horn as usize - 1],
                    milliseconds: HORN_RECAST,
                },
            );
        }
    }
    apply_gauge_ops(
        network,
        instance,
        owner,
        &[GaugeOp::Set(GaugeField::Battlehorn, 0)],
    );
    if has_status(instance, owner, ONE_WITH_NATURE) {
        lose_effect_instance(network.clone(), instance, owner, ONE_WITH_NATURE);
    }
    // The kinship it lent runs out from now.
    if let Some((kin, _)) = kinship
        && has_status(instance, owner, KINSHIPS_HELD + kin as u16)
    {
        lose_effect_instance(network.clone(), instance, owner, KINSHIPS_HELD + kin as u16);
        gain_effect_instance(
            network.clone(),
            ClientId::default(),
            instance,
            owner,
            KINSHIPS + kin as u16,
            0,
            KINSHIP_LASTS,
            owner,
            true,
        );
    }
    true
}

/// `leaves`, if `familiar` is still the one that's out (Parting Blow, Final Sting: it goes with its attack.)
pub(super) fn leaves_if_its_out(
    data: &mut WorldServer,
    network: &Arc<Mutex<NetworkState>>,
    owner: ObjectId,
    familiar: ObjectId,
) {
    if data
        .beastmasters
        .get(&owner)
        .and_then(|master| master.out.as_ref())
        .is_some_and(|out| out.actor == Some(familiar))
    {
        leaves(data, network, owner);
    }
}

/// Its master leaves the instance (a zone change, logging out): its actor goes, and it comes again where they arrive.
pub(super) fn owner_left(data: &mut WorldServer, network: &mut NetworkState, owner: ObjectId) {
    let Some(actor) = data
        .beastmasters
        .get_mut(&owner)
        .and_then(|master| master.out.as_mut())
        .and_then(|out| out.actor.take())
    else {
        return;
    };
    if let Some(instance) = data.find_actor_instance_mut(actor) {
        network.remove_actor(instance, actor);
    }
}

/// A Battlehorn sounded: whoever's out goes, and the horn's beast comes.
fn summon(
    data: &mut WorldServer,
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    owner: ObjectId,
    horn: u8,
) {
    let Some(beast) = data
        .beastmasters
        .get(&owner)
        .and_then(|master| master.bestiary.horns.get(horn as usize - 1).copied())
        .filter(|beast| (1..=BEASTS).contains(beast))
    else {
        tracing::warn!("{owner} sounded Battlehorn {horn}, which has no beast");
        return;
    };
    let Some(pet_id) = game_data.lock().get_beast_pet(beast as u32) else {
        return;
    };
    leaves(data, network, owner);
    pet_parameters(&mut network.lock(), owner, pet_id);
    if let Some(master) = data.beastmasters.get_mut(&owner) {
        master.out = Some(Out {
            beast,
            horn,
            pet_id,
            actor: None,
            level: 0,
            master_hp: 0,
        });
    }
    spawn(data, network, game_data, owner, false);

    let Some(instance) = data.find_actor_instance_mut(owner) else {
        return;
    };
    let level = level_of(instance, owner);
    if level >= ONE_WITH_NATURE_LEVEL {
        give(
            instance,
            owner,
            owner,
            HORNS[horn as usize - 1],
            ONE_WITH_NATURE,
            0.0,
        );
    }
    let mut network = network.lock();
    for (from, group) in READY_AGAIN {
        if level >= from {
            send_self(
                &mut network,
                owner,
                ActorControlCategory::SetCooldownTimer {
                    cooldown_group: group - 1,
                    unk1: 0,
                    unk2: 0,
                },
            );
        }
    }
}

fn level_of(instance: &Instance, actor: ObjectId) -> u8 {
    instance
        .find_actor(actor)
        .map_or(0, |actor| actor.get_common_spawn().level)
}

/// A status that isn't among its action's effects, landing as they do (retail's Capture and Battlehorns show none.)
fn give(
    instance: &mut Instance,
    from: ObjectId,
    to: ObjectId,
    action: u32,
    status: u16,
    seconds: f32,
) {
    let mut landing = Landing::new(from, 0, to);
    landing.announced = true;
    landing.statuses.push(Arriving {
        status,
        strength: 0,
        param: 0,
        duration: seconds,
    });
    landings::send(instance, to, ActionType::Action, action, landing);
}

/// The familiar does `action`, on whom it's for.
fn obey(
    instance: &mut Instance,
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    actor: ObjectId,
    action: u32,
    target: ObjectId,
) {
    let cast = game_data
        .lock()
        .get_casttime(action)
        .map_or(0.0, |(_, milliseconds)| milliseconds as f32 / 1000.0);
    if cast > 0.0 {
        companion::cast(instance, &mut network.lock(), actor, action, target, cast);
        return;
    }
    let rotation = instance
        .find_actor(actor)
        .map(|actor| actor.rotation())
        .unwrap_or_default();
    instance.insert_task(
        ClientId::default(),
        actor,
        OBEYS_AFTER,
        QueuedTaskData::CastAction {
            request: ActionRequest {
                action_id: action,
                action_type: ActionType::Action,
                rotation1: rotation,
                target: ObjectTypeId {
                    object_id: target,
                    object_type: ObjectTypeKind::None,
                },
                ..Default::default()
            },
            interruptible: false,
        },
    );
}

/// What an action's script asked for, once its results are out.
#[allow(clippy::too_many_arguments)]
pub(super) fn carry_out(
    data: &Arc<Mutex<WorldServer>>,
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    from_id: ClientId,
    owner: ObjectId,
    action: u32,
    target: ObjectId,
    damage: u32,
    order: BeastOrder,
) {
    let mut data = data.lock();
    let data = &mut *data;
    match order {
        BeastOrder::Gauge => {
            let bestiary = data
                .beastmasters
                .get(&owner)
                .map(|master| master.bestiary.clone())
                .unwrap_or_default();
            let Some(instance) = data.find_actor_instance(owner) else {
                return;
            };
            let level = level_of(instance, owner);
            let Some(enemy) = instance
                .find_actor(target)
                .map(|actor| actor.get_common_spawn().clone())
            else {
                return;
            };
            let beast = game_data.lock().beast_of(enemy.base_id);
            let log_message = gauge_message(
                beast,
                &bestiary,
                health_share(&enemy, 0),
                level,
                enemy.level,
            );
            send_self(
                &mut network.lock(),
                owner,
                ActorControlCategory::LogMessageActorNumber {
                    log_message,
                    actor_id: target,
                    value: 0,
                },
            );
        }
        BeastOrder::Capture => {
            let Some(instance) = data.find_actor_instance_mut(owner) else {
                return;
            };
            let level = level_of(instance, owner);
            let Some(enemy) = instance
                .find_actor(target)
                .filter(|_| damage > 0)
                .map(|actor| actor.get_common_spawn().clone())
            else {
                return;
            };
            if let Some(beast) = game_data.lock().beast_of(enemy.base_id) {
                // Its health as Capture was used: before its own hit.
                let chance = chance(health_share(&enemy, damage), level, enemy.level);
                let now = Instant::now();
                instance
                    .interests
                    .retain(|_, interest| now < interest.until);
                instance.interests.insert(
                    (target, owner),
                    Interest {
                        beast,
                        chance,
                        until: now + Duration::from_secs_f32(INTEREST_LASTS),
                    },
                );
            }
            give(
                instance,
                owner,
                target,
                action,
                INTEREST_CAPTURED,
                INTEREST_LASTS,
            );
            give(
                instance,
                owner,
                owner,
                action,
                CAPTURING_INTEREST,
                INTEREST_LASTS,
            );
        }
        BeastOrder::Battlehorn(horn) => {
            if (1..=3).contains(&horn) {
                summon(data, network, game_data, owner, horn);
            }
        }
        BeastOrder::Trick | BeastOrder::Release | BeastOrder::PartingBlow => {
            let Some((beast, familiar)) = data
                .beastmasters
                .get(&owner)
                .and_then(|master| master.out.as_ref())
                .and_then(|out| Some((out.beast, out.actor?)))
            else {
                return;
            };
            let Some(instance) = data.find_actor_instance_mut(owner) else {
                return;
            };
            let gauge = |instance: &Instance, field| match instance.find_actor(owner) {
                Some(NetworkedActor::Player { job_gauge, .. }) => job_gauge.get(field),
                _ => 0,
            };
            // What it's told to attack, else what its master fights or it does.
            let foe = [
                Some(target),
                instance
                    .find_actor(owner)
                    .map(|actor| actor.get_common_spawn().target_id.object_id),
                instance
                    .find_actor(familiar)
                    .map(|actor| actor.get_common_spawn().target_id.object_id),
            ]
            .into_iter()
            .flatten()
            .find(|id| {
                *id != owner
                    && *id != familiar
                    && instance.find_actor(*id).is_some_and(|actor| {
                        matches!(actor, NetworkedActor::Npc { .. })
                            && actor.get_common_spawn().health_points > 0
                    })
            });
            match order {
                BeastOrder::Trick => {
                    let Some(foe) = foe else {
                        return;
                    };
                    let spent = gauge(instance, GaugeField::FamiliarTp);
                    apply_gauge_ops(
                        network,
                        instance,
                        owner,
                        &[
                            GaugeOp::Set(GaugeField::FamiliarTp, 0),
                            GaugeOp::Set(GaugeField::FamiliarTpUsed, spent),
                        ],
                    );
                    let trick = TRICKS + 2 * beast as u32;
                    obey(instance, network, game_data, familiar, trick, foe);
                    let affinity = KINDS[beast as usize - 1].2;
                    // 500 to 1,250 for most (450 to 1,500 for some: their scripts; the combo's is by the usual one.)
                    let potency = 500 + 5 * (spent - 100).clamp(0, 150) as u16;
                    instinct(data, network, from_id, owner, foe, affinity, potency, true);
                }
                BeastOrder::Release => {
                    let release = TRICKS + 1 + 2 * beast as u32;
                    let range = game_data
                        .lock()
                        .get_action_info(release)
                        .map_or(0, |info| info.range);
                    // (One with no reach is round itself, for its party or its enemies.)
                    let on = if range == 0 { Some(familiar) } else { foe };
                    if let Some(on) = on {
                        obey(instance, network, game_data, familiar, release, on);
                        if beast == WESPE {
                            let lands = landings::after(ActionType::Action, release, false);
                            instance.insert_task(
                                ClientId::default(),
                                owner,
                                OBEYS_AFTER + lands,
                                QueuedTaskData::FamiliarLeaves { familiar },
                            );
                        }
                    }
                }
                _ => {
                    if let Some(foe) = foe {
                        // It leaves with it: the burst lands first.
                        obey(instance, network, game_data, familiar, AETHERIC_BURST, foe);
                    }
                    if has_status(instance, owner, LINGERING_VANTAGE) {
                        instance.insert_task(
                            ClientId::default(),
                            owner,
                            OBEYS_AFTER + Duration::from_millis(100),
                            QueuedTaskData::LoseStatusEffect {
                                effect_id: LINGERING_VANTAGE,
                                effect_param: 0,
                                effect_source_actor_id: owner,
                            },
                        );
                    }
                    instance.insert_task(
                        ClientId::default(),
                        owner,
                        OBEYS_AFTER + landings::after(ActionType::Action, AETHERIC_BURST, false),
                        QueuedTaskData::FamiliarLeaves { familiar },
                    );
                }
            }
        }
        BeastOrder::Borrow => {
            let Some(master) = data.beastmasters.get_mut(&owner) else {
                return;
            };
            let Some(out) = &master.out else {
                return;
            };
            let (kin, horn) = (KINDS[out.beast as usize - 1].1, out.horn);
            let before = master.kinship.replace((kin, horn));
            let Some(instance) = data.find_actor_instance_mut(owner) else {
                return;
            };
            // One at a time.
            if let Some((other, _)) = before {
                for status in [KINSHIPS + other as u16, KINSHIPS_HELD + other as u16] {
                    if has_status(instance, owner, status) {
                        lose_effect_instance(network.clone(), instance, owner, status);
                    }
                }
            }
            gain_effect_instance(
                network.clone(),
                ClientId::default(),
                instance,
                owner,
                KINSHIPS_HELD + kin as u16,
                0,
                0.0,
                owner,
                true,
            );
            apply_gauge_ops(
                network,
                instance,
                owner,
                &[GaugeOp::Set(
                    GaugeField::Kinship,
                    (kin as i16) << 4 | horn as i16,
                )],
            );
        }
        BeastOrder::Instinct { affinity, potency } => {
            instinct(
                data, network, from_id, owner, target, affinity, potency, false,
            );
        }
    }
}

/// How much of its health an enemy has, `more` added to it.
fn health_share(enemy: &CommonSpawn, more: u32) -> f32 {
    (enemy.health_points + more) as f32 / enemy.max_health_points.max(1) as f32
}

/// The levels from which completing a combo gives an instinct: the Beastmaster's own (Mastered, Wild Heart III) and the
/// familiar's (Natural, Wild Heart IV.)
const MASTERED_LEVEL: u8 = 28;
const NATURAL_LEVEL: u8 = 40;

/// An instinctual skill was used, the Beastmaster's or their familiar's: its heart, or the combo it completes.
#[allow(clippy::too_many_arguments)]
fn instinct(
    data: &mut WorldServer,
    network: &Arc<Mutex<NetworkState>>,
    from_id: ClientId,
    owner: ObjectId,
    target: ObjectId,
    affinity: u8,
    potency: u16,
    by_familiar: bool,
) {
    let now = Instant::now();
    let Some(master) = data.beastmasters.get_mut(&owner) else {
        return;
    };
    let was = master.instinct.affinity(now);
    let wavering = master.instinct.is_wavering(now);
    let combo = master.instinct.used(affinity, now);
    let Some(instance) = data.find_actor_instance_mut(owner) else {
        return;
    };
    match combo {
        Some(combo) => {
            if was != 0 {
                lose_effect_instance(network.clone(), instance, owner, HEARTS + was as u16);
            }
            gain_effect_instance(
                network.clone(),
                ClientId::default(),
                instance,
                owner,
                WAVERING_HEART,
                0,
                WAVERS_FOR.as_secs_f32(),
                owner,
                true,
            );
            let level = level_of(instance, owner);
            let mut ops = vec![GaugeOp::Set(
                GaugeField::ComboPotency,
                (potency as f32 * combo.multiplier).round() as i16,
            )];
            if by_familiar && level >= NATURAL_LEVEL {
                ops.push(GaugeOp::Add(GaugeField::NaturalInstinct, 1));
            } else if !by_familiar && level >= MASTERED_LEVEL {
                ops.push(GaugeOp::Add(GaugeField::MasteredInstinct, 1));
            }
            apply_gauge_ops(network, instance, owner, &ops);
            instance.insert_task(
                from_id,
                owner,
                WAVERS_FOR,
                QueuedTaskData::InstinctCombo {
                    target,
                    action: combo.action,
                    leaves: combo.leaves,
                },
            );
        }
        None if !wavering => {
            gain_effect_instance(
                network.clone(),
                ClientId::default(),
                instance,
                owner,
                HEARTS + affinity as u16,
                0,
                WINDOW.as_secs_f32(),
                owner,
                true,
            );
            instance.insert_task(from_id, owner, WINDOW, QueuedTaskData::InstinctFades);
        }
        None => {}
    }
    show_instinct(data, network, owner);
}

/// A combo's hit is due: its action, on an enemy still standing, and what it leaves.
pub(super) fn combo_lands(
    data: &mut WorldServer,
    network: &Arc<Mutex<NetworkState>>,
    from_id: ClientId,
    owner: ObjectId,
    target: ObjectId,
    action: u32,
    leaves: u8,
) {
    let Some(instance) = data.find_actor_instance_mut(owner) else {
        return;
    };
    let standing = instance
        .find_actor(target)
        .is_some_and(|actor| actor.get_common_spawn().health_points > 0);
    if standing {
        let rotation = instance
            .find_actor(owner)
            .map(|actor| actor.rotation())
            .unwrap_or_default();
        instance.insert_task(
            from_id,
            owner,
            Duration::ZERO,
            QueuedTaskData::CastAction {
                request: ActionRequest {
                    action_id: action,
                    action_type: ActionType::Action,
                    rotation1: rotation,
                    target: ObjectTypeId {
                        object_id: target,
                        object_type: ObjectTypeKind::None,
                    },
                    ..Default::default()
                },
                interruptible: false,
            },
        );
        if matches!(leaves, SUNSTRIDER | MOONSTALKER) {
            gain_effect_instance(
                network.clone(),
                ClientId::default(),
                instance,
                owner,
                HEARTS + leaves as u16,
                0,
                WINDOW.as_secs_f32(),
                owner,
                true,
            );
            instance.insert_task(from_id, owner, WINDOW, QueuedTaskData::InstinctFades);
            if let Some(master) = data.beastmasters.get_mut(&owner) {
                master.instinct.landed(leaves, Instant::now());
            }
        }
    }
    show_instinct(data, network, owner);
}

/// The gauge's compass as it is now.
pub(super) fn show_instinct(
    data: &mut WorldServer,
    network: &Arc<Mutex<NetworkState>>,
    owner: ObjectId,
) {
    let Some([state, affinity, chain]) = data
        .beastmasters
        .get(&owner)
        .map(|master| master.instinct.gauge(Instant::now()))
    else {
        return;
    };
    if let Some(instance) = data.find_actor_instance_mut(owner) {
        apply_gauge_ops(
            network,
            instance,
            owner,
            &[
                GaugeOp::Set(GaugeField::Instinct, state),
                GaugeOp::Set(GaugeField::Affinity, affinity),
                GaugeOp::Set(GaugeField::InstinctChain, chain),
            ],
        );
    }
}

/// The familiar's master, if this is one.
pub fn master_of(instance: &Instance, actor: ObjectId) -> Option<ObjectId> {
    is_familiar(instance, actor)
        .then(|| {
            instance
                .find_actor(actor)
                .map(|actor| actor.get_common_spawn().owner_id)
        })
        .flatten()
}

/// `amount` of `who`'s health comes back, shown as a number over them as a heal over time's is.
pub(super) fn restore(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    who: ObjectId,
    from: ObjectId,
    amount: u32,
) {
    let Some(actor) = instance.find_actor_mut(who) else {
        return;
    };
    let common = actor.get_common_spawn_mut();
    if amount == 0 || common.health_points == 0 {
        return;
    }
    common.health_points = (common.health_points + amount).min(common.max_health_points);
    network.lock().send_ac_in_range_inclusive_instance(
        instance,
        who,
        ActorControlCategory::HotDot {
            status_id: 0,
            amount,
            source_actor_id: from,
            critical: 0,
        },
    );
    update_actor_hp_mp(network.clone(), instance, who);
}

/// More of `who`'s health goes, down to `floor`, shown as a number of its own.
fn hurt(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    who: ObjectId,
    from: ObjectId,
    amount: u32,
    floor: u32,
) {
    let Some(actor) = instance.find_actor_mut(who) else {
        return;
    };
    actor.add_enmity(from, amount);
    let common = actor.get_common_spawn_mut();
    if common.health_points <= floor || common.name_id == STRIKING_DUMMY_NAME_ID {
        return;
    }
    common.health_points = common.health_points.saturating_sub(amount).max(floor);
    network.lock().send_ac_in_range_inclusive_instance(
        instance,
        who,
        ActorControlCategory::DamageFlyingText {
            unk1: 0,
            amount,
            source_actor_id: from,
            unk4: 0,
        },
    );
    update_actor_hp_mp_after_hit(network.clone(), instance, who);
}

/// TP Vileskin gives for each block (its text.)
const TP_A_BLOCK: i16 = 12;
/// And Scaleskin once its barrier is used up.
const SCALESKIN: u16 = 4623;
const TP_FOR_SCALESKIN: i16 = 85;

pub(super) fn after_a_block(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    who: ObjectId,
) {
    if has_status(instance, who, modifiers::VILESKIN) {
        apply_gauge_ops(
            network,
            instance,
            who,
            &[GaugeOp::Add(GaugeField::Tp, TP_A_BLOCK)],
        );
    }
}

pub(super) fn after_a_barrier(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    who: ObjectId,
    status: u16,
) {
    if status == SCALESKIN {
        apply_gauge_ops(
            network,
            instance,
            who,
            &[GaugeOp::Add(GaugeField::Tp, TP_FOR_SCALESKIN)],
        );
    }
}

/// Doom, as a familiar gives it, and how long it takes.
const DOOM: u16 = 4594;
const DOOM_TAKES: f32 = 5.0;
/// Life Siphon, and how much of the damage its bearer deals heals them, in percent (the Status sheet's number for it.)
const LIFE_SIPHON: u16 = 4123;
const SIPHONED: u32 = 25;
/// Keen Edge, which familiars don't get, and what it costs its bearer a tick, in thousandths of their maximum HP (its text
/// only says it does: a guess.)
const KEEN_EDGE: u16 = 4848;
const KEEN_EDGE_COSTS: u32 = 10;
/// Enemies of this rank and up (BNpcBase's: duties' bosses) aren't felled by a familiar's Doom or Tail Screw. (Their texts
/// only leave out those above their master's level: a guess.)
const BOSS_RANK: u8 = 2;

/// An action went off, its results out: what it asks of the Beastmaster's beasts, what a familiar's does besides
/// (`EffectsBuilder`), a familiar's swing's TP, and the familiar sent at once at what its master strikes.
#[allow(clippy::too_many_arguments)]
pub(super) fn after_action(
    data: &Arc<Mutex<WorldServer>>,
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    from_id: ClientId,
    actor: ObjectId,
    request: &ActionRequest,
    reach: u8,
    landed_on: &[ObjectId],
    effects: &EffectsBuilder,
) {
    let (action, target) = (request.action_id, request.target.object_id);
    let damage: u32 = effects
        .effects
        .iter()
        .filter_map(|effect| match effect.0 {
            TargetEffectKind::Damage { amount, .. } if !landed_on.is_empty() => Some(amount as u32),
            _ => None,
        })
        .sum();
    for order in effects.beasts.iter().copied() {
        carry_out(
            data, network, game_data, from_id, actor, action, target, damage, order,
        );
    }
    let mut data = data.lock();
    let data = &mut *data;
    if let Some(instance) = data.find_actor_instance_mut(actor) {
        what_it_does_besides(
            network, game_data, instance, actor, action, reach, landed_on, damage, effects,
        );
    }
    if damage == 0 {
        return;
    }
    let is_swing = KINDS.iter().any(|(auto, ..)| *auto == action);
    if let Some(instance) = data.find_actor_instance_mut(actor)
        && let Some(owner) = master_of(instance, actor)
    {
        if is_swing && level_of(instance, owner) >= FAMILIAR_TP_LEVEL {
            apply_gauge_ops(
                network,
                instance,
                owner,
                &[GaugeOp::Add(GaugeField::FamiliarTp, TP_A_SWING)],
            );
        }
        return;
    }

    let Some((familiar, swing)) = data
        .beastmasters
        .get(&actor)
        .and_then(|master| master.out.as_ref())
        .and_then(|out| Some((out.actor?, KINDS[out.beast as usize - 1].0)))
    else {
        return;
    };
    let Some(instance) = data.find_actor_instance_mut(actor) else {
        return;
    };
    let standing = instance.find_actor(target).is_some_and(|enemy| {
        matches!(enemy, NetworkedActor::Npc { .. }) && enemy.get_common_spawn().health_points > 0
    });
    let near = match (instance.find_actor(familiar), instance.find_actor(target)) {
        (Some(familiar), Some(target)) => {
            familiar.position().0.distance(target.position().0) <= ATTACK_RANGE + 2.0
        }
        _ => false,
    };
    let Some(NetworkedActor::Npc { enmity, .. }) = instance.find_actor_mut(familiar) else {
        return;
    };
    if !enmity.is_empty() || !standing {
        return;
    }
    enmity.insert(target, 1);
    if near {
        companion::cast(instance, &mut network.lock(), familiar, swing, target, 0.0);
        set_auto_attack_due(instance, familiar, Instant::now() + SECOND_SWING_AFTER);
    }
}

/// See `after_action`.
#[allow(clippy::too_many_arguments)]
fn what_it_does_besides(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    actor: ObjectId,
    action: u32,
    reach: u8,
    landed_on: &[ObjectId],
    damage: u32,
    effects: &EffectsBuilder,
) {
    let master = master_of(instance, actor);
    // Whose gauge and health it feeds.
    let owner = master.unwrap_or(actor);
    let level = level_of(instance, owner);

    // Statuses for its master and their party, and the familiar itself.
    if !effects.party_statuses.is_empty() || effects.party_cleanse {
        let middle = instance.find_actor(actor).map(|actor| actor.position().0);
        let mut party = vec![owner];
        party.extend(party_of(&network.lock(), owner));
        let members: Vec<ObjectId> = instance
            .party_bots
            .iter()
            .filter(|(_, bot)| bot.in_party && party.contains(&bot.leader))
            .map(|(id, _)| *id)
            .collect();
        party.extend(members);
        party.extend(master.map(|_| actor));
        let mut seen = Vec::new();
        for id in party {
            let within = id == owner
                || instance
                    .find_actor(id)
                    .zip(middle)
                    .is_some_and(|(who, at)| {
                        who.get_common_spawn().health_points > 0
                            && who.position().0.distance(at) <= reach as f32
                    });
            if seen.contains(&id) || !within {
                continue;
            }
            seen.push(id);
            let mut landing = Landing::new(actor, 0, id);
            landing.announced = true;
            for (status, strength, duration) in effects.party_statuses.iter().copied() {
                if status == KEEN_EDGE {
                    if is_familiar(instance, id) {
                        continue;
                    }
                    let most = instance
                        .find_actor(id)
                        .map_or(0, |who| who.get_common_spawn().max_health_points);
                    landing.periodic.push(PeriodicSpec {
                        effect_id: KEEN_EDGE,
                        kind: PeriodicKind::Damage,
                        amount: most * KEEN_EDGE_COSTS / 1000,
                        on_self: false,
                    });
                }
                landing.statuses.push(Arriving {
                    status,
                    strength,
                    param: 0,
                    duration,
                });
            }
            landings::send(instance, id, ActionType::Action, action, landing);
            if effects.party_cleanse {
                take_one_off(network, game_data, instance, id, true);
            }
        }
    }

    // One of their own side's drains.
    if has_status(instance, actor, LIFE_SIPHON) {
        restore(network, instance, actor, actor, damage * SIPHONED / 100);
    }
    if effects.master_absorbs > 0 {
        let share = damage * effects.master_absorbs as u32 / 100;
        restore(network, instance, owner, actor, share);
    }

    for hit in landed_on.iter().copied().filter(|id| *id != actor) {
        let Some(enemy) = instance.find_actor(hit) else {
            continue;
        };
        if !matches!(enemy, NetworkedActor::Npc { .. }) {
            continue;
        }
        let common = enemy.get_common_spawn();
        if common.health_points == 0 {
            continue;
        }
        let (base, enemy_level, health) = (common.base_id, common.level, common.health_points);
        if let Some((status, more)) = effects.more_on
            && enemy
                .status_effects()
                .is_some_and(|statuses| statuses.get(status).is_some())
        {
            hurt(network, instance, hit, actor, more, 0);
        }
        if let Some((field, amount)) = effects.strips
            && take_one_off(network, game_data, instance, hit, false)
        {
            apply_gauge_ops(network, instance, owner, &[GaugeOp::Add(field, amount)]);
        }
        if effects.throws != 0.0 && game_data.lock().get_bnpc_rank(base) < BOSS_RANK {
            throw(instance, &mut game_data.lock(), actor, hit, effects.throws);
        }
        let can_fall = (effects.doom > 0 || effects.hp_to_a_digit > 0)
            && enemy_level <= level
            && game_data.lock().get_bnpc_rank(base) < BOSS_RANK;
        if can_fall && fastrand::u8(..100) < effects.doom {
            let mut landing = Landing::new(actor, 0, hit);
            landing.announced = true;
            landing.statuses.push(Arriving {
                status: DOOM,
                strength: 0,
                param: 0,
                duration: DOOM_TAKES,
            });
            landings::send(instance, hit, ActionType::Action, action, landing);
            instance.insert_task(
                ClientId::default(),
                hit,
                landings::after(ActionType::Action, action, false)
                    + Duration::from_secs_f32(DOOM_TAKES)
                    - DOOM_BEFORE_ITS_END,
                QueuedTaskData::DoomFalls { by: actor },
            );
        }
        if can_fall && health > 9 && fastrand::u8(..100) < effects.hp_to_a_digit {
            let left = fastrand::u32(1..10);
            hurt(network, instance, hit, actor, health - left, left);
        }
    }
}

/// How fast a familiar throws or draws an enemy (yalms a second: what retail's thrown players went, `knock_back_npc`; its
/// Knockback row isn't known, only the 15 yalms its text says), and how far from it one drawn in stops.
const THROW_SPEED: f32 = 20.0;
const DRAWN_TO: f32 = 2.0;

/// `hit` goes `yalms` away from `from`, or all the way to it if that's less than nothing.
fn throw(
    instance: &mut Instance,
    game_data: &mut GameData,
    from: ObjectId,
    hit: ObjectId,
    yalms: f32,
) {
    let (Some(source), Some(target)) = (instance.find_actor(from), instance.find_actor(hit)) else {
        return;
    };
    let (source, here) = (source.position().0, target.position().0);
    let facing = target.rotation();
    let distance = if yalms < 0.0 {
        -(source.distance(here) - DRAWN_TO).max(0.0)
    } else {
        yalms
    };
    let to = knocked_back_to(source, here, facing, distance);
    throw_npc(instance, game_data, hit, to, THROW_SPEED);
}

/// Doom fells its bearer a moment before the status would come off, so that it's still there to be seen (or cleansed.)
const DOOM_BEFORE_ITS_END: Duration = Duration::from_millis(50);

/// Doom's time is up: whoever still has it falls.
pub(super) fn doom_falls(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    who: ObjectId,
    by: ObjectId,
) {
    let Some(actor) = instance.find_actor(who) else {
        return;
    };
    let health = actor.get_common_spawn().health_points;
    if actor
        .status_effects()
        .is_some_and(|statuses| statuses.get(DOOM).is_some())
    {
        hurt(network, instance, who, by, health, 0);
    }
}

/// One status off someone, a `harmful` one or a beneficial one, if they have any that can be taken.
fn take_one_off(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    who: ObjectId,
    harmful: bool,
) -> bool {
    let status = {
        let mut game_data = game_data.lock();
        instance
            .find_actor(who)
            .and_then(NetworkedActor::status_effects)
            .and_then(|statuses| {
                statuses.ids().find(|id| {
                    crate::gamedata::is_harmful_status(*id) == harmful
                        && game_data.is_dispellable(*id)
                })
            })
    };
    if let Some(status) = status {
        lose_effect_instance(network.clone(), instance, who, status);
    }
    status.is_some()
}

/// An enemy marked by Capture fell to (or beside) `player`: the beast, if the pact is forged. The marks on it end.
pub(super) fn captured(
    instance: &mut Instance,
    enemy: ObjectId,
    player: ObjectId,
    roll: f32,
) -> Option<u8> {
    let interest = instance.interests.remove(&(enemy, player))?;
    instance.insert_task(
        ClientId::default(),
        player,
        Duration::ZERO,
        QueuedTaskData::LoseStatusEffect {
            effect_id: CAPTURING_INTEREST,
            effect_param: 0,
            effect_source_actor_id: player,
        },
    );
    (Instant::now() < interest.until && roll < interest.chance).then_some(interest.beast)
}

/// Process the Beastmaster's messages; returns true if the message was only for this.
pub(super) fn handle_messages(
    data: Arc<Mutex<WorldServer>>,
    network: Arc<Mutex<NetworkState>>,
    game_data: Arc<Mutex<GameData>>,
    msg: &ToServer,
) -> bool {
    match msg {
        ToServer::SetBestiary(owner, bestiary) => {
            let mut data = data.lock();
            let master = data.beastmasters.entry(*owner).or_default();
            master.bestiary = bestiary.clone();
            // The horn it came by was given to another beast, or none: it goes.
            let gone = master
                .out
                .as_ref()
                .is_some_and(|out| bestiary.horns[out.horn as usize - 1] != out.beast);
            if gone {
                leaves(&mut data, &network, *owner);
            }
            true
        }
        ToServer::ZoneIn(_, owner, _) => {
            let mut data = data.lock();
            if data
                .beastmasters
                .get(owner)
                .is_some_and(|master| master.out.as_ref().is_some_and(|out| out.actor.is_none()))
            {
                spawn(&mut data, &network, &game_data, *owner, true);
            }
            false
        }
        ToServer::Disconnected(_, owner) => {
            let mut data = data.lock();
            owner_left(&mut data, &mut network.lock(), *owner);
            data.beastmasters.remove(owner);
            false
        }
        _ => false,
    }
}

/// Every server tick: a familiar goes with its master's fall or class, follows their level and health, goes after what they
/// fight, and a kinship that ran out leaves the gauge.
pub(super) fn update(data: &mut WorldServer, network: &Arc<Mutex<NetworkState>>) {
    let owners: Vec<ObjectId> = data.beastmasters.keys().copied().collect();
    for owner in owners {
        let Some(master) = data.beastmasters.get(&owner).cloned() else {
            continue;
        };
        if let Some((kin, _)) = master.kinship
            && let Some(instance) = data.find_actor_instance_mut(owner)
        {
            let over = instance
                .find_actor(owner)
                .and_then(NetworkedActor::status_effects)
                .is_some_and(|effects| {
                    [KINSHIPS, KINSHIPS_HELD]
                        .iter()
                        .all(|set| effects.get(set + kin as u16).is_none())
                });
            if over {
                apply_gauge_ops(
                    network,
                    instance,
                    owner,
                    &[GaugeOp::Set(GaugeField::Kinship, 0)],
                );
                if let Some(master) = data.beastmasters.get_mut(&owner) {
                    master.kinship = None;
                }
            }
        }
        let Some((out, actor)) = master.out.and_then(|out| Some((out.clone(), out.actor?))) else {
            continue;
        };
        let Some(instance) = data.find_actor_instance_mut(actor) else {
            continue;
        };
        let Some(NetworkedActor::Player {
            spawn: common,
            parameters,
            ..
        }) = instance.find_actor(owner)
        else {
            continue;
        };
        let (class, level, health, most, parameters) = (
            common.common.classjob_id,
            common.common.level,
            common.common.health_points,
            common.common.max_health_points,
            parameters.clone(),
        );
        let fallen = instance
            .find_actor(actor)
            .is_none_or(|familiar| familiar.get_common_spawn().health_points == 0);
        if class != CLASSJOB_BEASTMASTER || health == 0 || fallen {
            leaves(data, network, owner);
            continue;
        }
        let mut changed = false;
        let resting = !is_fighting(instance, owner);
        if let Some(NetworkedActor::Npc {
            spawn,
            parameters: own,
            ..
        }) = instance.find_actor_mut(actor)
        {
            *own = parameters;
            if (level, most) != (out.level, out.master_hp) {
                let hp = familiar_hp(most);
                let common = &mut spawn.common;
                common.health_points = (common.health_points as u64 * hp as u64
                    / common.max_health_points.max(1) as u64)
                    .max(1) as u32;
                common.max_health_points = hp;
                common.level = level;
                changed = true;
            }
            // Out of battle its health comes back (a guess: no familiar was hurt in the capture.)
            let common = &mut spawn.common;
            if resting && common.health_points < common.max_health_points {
                common.health_points = (common.health_points + common.max_health_points / RESTS_BY)
                    .min(common.max_health_points);
                changed = true;
            }
        }
        if changed {
            send_effects_list(network.clone(), instance, actor);
        }
        companion::assist(instance, owner, actor);
        if changed
            && let Some(out) = data
                .beastmasters
                .get_mut(&owner)
                .and_then(|master| master.out.as_mut())
        {
            out.level = level;
            out.master_hp = most;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bob's Chronofoil capture 65d51be7: Gauge on a little ladybug, on a cactuar two levels above him, on one of his own
    /// level at 20 of 59 HP, on one after he had it, and on a giant tortoise nine levels up.
    #[test]
    fn gauge_as_retail_answered() {
        let none = Bestiary::default();
        assert_eq!(gauge_message(None, &none, 1.0, 3, 3), 11217);
        assert_eq!(gauge_message(Some(22), &none, 1.0, 1, 3), 11443);
        assert_eq!(gauge_message(Some(22), &none, 20.0 / 59.0, 3, 3), 11221);
        assert_eq!(gauge_message(Some(25), &none, 1.0, 3, 12), 11443);
        // The Cu Sith and the sabotender, as the list had them: bits 0 and 21.
        let some = Bestiary {
            learned: vec![0x01, 0x00, 0x20],
            horns: [22, 0, 0],
        };
        assert!(some.has(1) && some.has(22) && !some.has(2));
        assert_eq!(gauge_message(Some(22), &some, 0.5, 3, 3), 11425);
    }

    #[test]
    fn a_capture_s_chance() {
        assert_eq!(chance(0.1, 1, 3), 0.0);
        assert_eq!(chance(1.0, 3, 3), 0.05);
        assert!(chance(0.1, 10, 10) > chance(0.5, 10, 10));
        assert!(chance(0.5, 20, 10) > chance(0.5, 10, 10));
        assert_eq!(chance(0.0, 50, 1), 1.0);
    }

    /// The capture's HP: 120 beside his 130 at level 3, 129 beside 140 at 4.
    #[test]
    fn a_familiar_s_health() {
        assert_eq!(familiar_hp(130), 120);
        assert_eq!(familiar_hp(140), 129);
    }

    #[test]
    fn fifty_beasts() {
        assert!(KINDS.iter().all(|(auto, kin, affinity)| {
            *auto > 45_000 && (1..=8).contains(kin) && (1..=4).contains(affinity)
        }));
        // Rake, Thunderbolt.
        assert_eq!(TRICKS + 2, 44935);
        assert_eq!(TRICKS + 2 * BEASTS as u32, 45033);
        assert_eq!(KINDS[0].2, 2);
        assert_eq!(KINDS[49].2, 4);
    }

    /// Every goobbue but the rotting one is beast 30, whatever its Base; a stranger to all fifty is none.
    #[test]
    fn a_beast_by_its_model() {
        let familiars = [(30, (3, 24, 1)), (45, (3, 24, 4)), (22, (3, 31, 1))];
        assert_eq!(same_beast((3, 31, 7), &familiars), Some(22));
        assert_eq!(same_beast((3, 24, 1), &familiars), Some(30));
        assert_eq!(same_beast((3, 24, 4), &familiars), Some(45));
        assert_eq!(same_beast((3, 24, 2), &familiars), Some(30));
        assert_eq!(same_beast((2, 31, 1), &familiars), None);
    }

    use crate::server::test_world::TestWorld;

    struct Field {
        world: TestWorld,
        data: Arc<Mutex<WorldServer>>,
        network: Arc<Mutex<NetworkState>>,
        game_data: Arc<Mutex<GameData>>,
        master: ObjectId,
        enemy: ObjectId,
    }

    impl Field {
        /// A Beastmaster of this level with the sabotender on their first Battlehorn, called, and an enemy.
        fn new(level: u8) -> Self {
            let mut world = TestWorld::new();
            let master = world.player(0x1001, [0.0, 0.0, 0.0]);
            let enemy = world.enemy(0x4FFF_0001, [2.0, 0.0, 0.0], 1000);
            if let Some(NetworkedActor::Player { spawn, .. }) =
                world.instance.find_actor_mut(master)
            {
                spawn.common.level = level;
                spawn.common.classjob_id = CLASSJOB_BEASTMASTER;
                spawn.common.target_id.object_id = enemy;
                spawn.common.max_health_points = 130;
                spawn.common.health_points = 130;
            }
            let mut data = WorldServer::default();
            data.instances.push(std::mem::take(&mut world.instance));
            data.beastmasters.insert(
                master,
                Beastmaster {
                    bestiary: Bestiary {
                        learned: vec![0x01, 0x00, 0x20],
                        horns: [22, 0, 0],
                    },
                    out: Some(Out {
                        beast: 22,
                        horn: 1,
                        pet_id: 69,
                        actor: None,
                        level: 0,
                        master_hp: 0,
                    }),
                    ..Default::default()
                },
            );
            let network = world.network.clone();
            let game_data = Arc::new(Mutex::new(GameData::default()));
            spawn_with(
                &mut data,
                &network,
                master,
                false,
                |instance, actor, common, out| {
                    let mut world = TestWorld::new();
                    world.enemy(actor.0, [0.0; 3], 1);
                    let mut familiar = world.instance.actors.remove(&actor).unwrap();
                    if let NetworkedActor::Npc { spawn, .. } = &mut familiar {
                        *spawn = familiar_spawn(SpawnNpc::default(), master, common, out);
                    }
                    instance.actors.insert(actor, familiar);
                },
            );
            Self {
                world,
                data: Arc::new(Mutex::new(data)),
                network,
                game_data,
                master,
                enemy,
            }
        }

        fn familiar(&self) -> Option<ObjectId> {
            self.data.lock().beastmasters[&self.master]
                .out
                .as_ref()?
                .actor
        }

        fn with<R>(&self, what: impl FnOnce(&mut Instance) -> R) -> R {
            what(
                self.data
                    .lock()
                    .find_actor_instance_mut(self.master)
                    .unwrap(),
            )
        }

        fn gauge(&self, field: GaugeField) -> i16 {
            self.with(|instance| match instance.find_actor(self.master) {
                Some(NetworkedActor::Player { job_gauge, .. }) => job_gauge.get(field),
                _ => panic!("no player"),
            })
        }

        fn set(&self, field: GaugeField, value: i16) {
            let network = self.network.clone();
            self.with(|instance| {
                apply_gauge_ops(
                    &network,
                    instance,
                    self.master,
                    &[GaugeOp::Set(field, value)],
                )
            });
        }

        fn has(&self, status: u16) -> bool {
            self.with(|instance| has_status(instance, self.master, status))
        }

        fn queued(&self, actor: ObjectId, what: impl Fn(&QueuedTaskData) -> bool) -> Option<f32> {
            self.with(|instance| {
                instance
                    .queued_tasks
                    .iter()
                    .find(|task| task.from_actor_id == actor && what(&task.data))
                    .map(|task| {
                        task.point
                            .saturating_duration_since(Instant::now())
                            .as_secs_f32()
                    })
            })
        }

        fn casts(&self, actor: ObjectId, action: u32) -> Option<f32> {
            self.queued(actor, |data| {
                matches!(data, QueuedTaskData::CastAction { request, .. } if request.action_id == action)
            })
        }

        /// An action's results are out: `after_action`, having hit the enemy for 10 if `hits`.
        fn acts(&self, actor: ObjectId, action: u32, hits: bool, mut effects: EffectsBuilder) {
            if hits {
                effects
                    .effects
                    .push(kawari::ipc::zone::TargetEffect(TargetEffectKind::Damage {
                        damage_kind: Default::default(),
                        damage_type: Default::default(),
                        damage_element: Default::default(),
                        bonus_percent: 0,
                        unk3: 0,
                        unk4: 0,
                        amount: 10,
                    }));
            }
            let request = ActionRequest {
                action_id: action,
                action_type: ActionType::Action,
                target: ObjectTypeId {
                    object_id: self.enemy,
                    object_type: ObjectTypeKind::None,
                },
                ..Default::default()
            };
            after_action(
                &self.data,
                &self.network,
                &self.game_data,
                ClientId::default(),
                actor,
                &request,
                20,
                &[self.enemy],
                &effects,
            );
        }

        fn orders(&self, action: u32, order: BeastOrder) {
            self.acts(
                self.master,
                action,
                false,
                EffectsBuilder {
                    beasts: vec![order],
                    ..Default::default()
                },
            );
        }
    }

    /// Bob's Chronofoil capture 65d51be7: his sabotender as it came (BNpcBase 18937, name 14428, Pet row 69, his level, 120
    /// HP beside his 130), the gauge with its horn, and gone again: out of battle nothing's on recast, in battle its horn is.
    #[test]
    fn a_familiar_comes_and_goes() {
        for fighting in [false, true] {
            let mut field = Field::new(3);
            let familiar = field.familiar().expect("it came");
            field.with(|instance| {
                let common = instance
                    .find_actor(familiar)
                    .unwrap()
                    .get_common_spawn()
                    .clone();
                assert_eq!(
                    (common.base_id, common.name_id, common.pet_id),
                    (18937, 14428, 69)
                );
                assert_eq!((common.level, common.max_health_points), (3, 120));
                assert_eq!(common.owner_id, field.master);
                assert!(is_familiar(instance, familiar));
                assert_eq!(master_of(instance, familiar), Some(field.master));
                if fighting
                    && let Some(NetworkedActor::Player { conditions, .. }) =
                        instance.find_actor_mut(field.master)
                {
                    conditions.set_condition(Condition::InCombat);
                }
            });
            assert_eq!(field.gauge(GaugeField::Battlehorn), 1);
            let network = field.network.clone();
            assert!(leaves(&mut field.data.lock(), &network, field.master));
            assert_eq!(field.gauge(GaugeField::Battlehorn), 0);
            assert!(field.familiar().is_none());
            assert!(!leaves(&mut field.data.lock(), &network, field.master));
            let recast =
                field
                    .world
                    .sent(field.master)
                    .into_iter()
                    .find_map(|message| match message {
                        FromServer::ActorControlSelf(
                            ActorControlCategory::SetCooldownTimerMax {
                                cooldown_group,
                                action_id,
                                milliseconds,
                            },
                        ) => Some((cooldown_group, action_id, milliseconds)),
                        _ => None,
                    });
            assert_eq!(recast, fighting.then_some((3, 44881, 9000)));
        }
    }

    /// The same capture's fights: it swings in the instant its master strikes, then 1.3 to 1.4 s after; from level 8 each
    /// swing gives Familiar TP.
    #[test]
    fn a_familiar_fights_with_its_master() {
        let field = Field::new(3);
        let familiar = field.familiar().unwrap();
        assert_eq!(field.casts(familiar, 45187), None);
        field.acts(field.master, 44879, true, EffectsBuilder::default());
        assert_eq!(field.casts(familiar, 45187), Some(0.0));
        // Only the first strike sends it.
        field.with(|instance| instance.queued_tasks.clear());
        field.acts(field.master, 44883, true, EffectsBuilder::default());
        assert_eq!(field.casts(familiar, 45187), None);
        field.acts(familiar, 45187, true, EffectsBuilder::default());
        assert_eq!(field.gauge(GaugeField::FamiliarTp), 0);

        let field = Field::new(8);
        let familiar = field.familiar().unwrap();
        for swings in 1..=2 {
            field.acts(familiar, 45187, true, EffectsBuilder::default());
            assert_eq!(field.gauge(GaugeField::FamiliarTp), 12 * swings);
        }
    }

    /// Trick spends the Familiar TP and leaves the sabotender's Rampant Heart; the Mistral Axe (Durant) after it is a
    /// Moonstalker combo for once and a half its potency, 2.22 s later.
    #[test]
    fn a_trick_and_an_axe_make_a_combo() {
        let field = Field::new(50);
        let familiar = field.familiar().unwrap();
        field.set(GaugeField::FamiliarTp, 250);
        field.orders(47093, BeastOrder::Trick);
        assert_eq!(field.gauge(GaugeField::FamiliarTp), 0);
        assert_eq!(field.gauge(GaugeField::FamiliarTpUsed), 250);
        assert!(
            field
                .casts(familiar, 44977)
                .is_some_and(|after| after <= 0.2)
        );
        assert!(field.has(4596));
        assert_eq!(field.gauge(GaugeField::Affinity), 2);

        field.orders(
            44887,
            BeastOrder::Instinct {
                affinity: 3,
                potency: 1000,
            },
        );
        assert!(!field.has(4596) && field.has(WAVERING_HEART));
        assert_eq!(field.gauge(GaugeField::Instinct), 7);
        assert_eq!(field.gauge(GaugeField::ComboPotency), 1500);
        assert_eq!(field.gauge(GaugeField::MasteredInstinct), 1);
        assert_eq!(field.gauge(GaugeField::NaturalInstinct), 0);
        let combo = field.queued(field.master, |data| {
            matches!(data, QueuedTaskData::InstinctCombo { action: 44915, leaves: 6, target } if *target == field.enemy)
        });
        assert!(combo.is_some_and(|after| (2.1..=2.22).contains(&after)));
        combo_lands(
            &mut field.data.lock(),
            &field.network,
            ClientId::default(),
            field.master,
            field.enemy,
            44915,
            6,
        );
        assert!(field.casts(field.master, 44915).is_some() && field.has(4600));
    }

    /// A marked enemy's fall gives the beast to whoever marked it, by the chance it had; another's fall, or a second one,
    /// gives none. A familiar's kill is its master's.
    #[test]
    fn an_interest_captured() {
        let field = Field::new(3);
        let mark = |chance| {
            field.with(|instance| {
                instance.interests.insert(
                    (field.enemy, field.master),
                    Interest {
                        beast: 22,
                        chance,
                        until: Instant::now() + Duration::from_secs(120),
                    },
                )
            });
        };
        let falls =
            |roll| field.with(|instance| captured(instance, field.enemy, field.master, roll));
        assert_eq!(falls(0.0), None);
        mark(0.66);
        assert_eq!(falls(0.5), Some(22));
        assert_eq!(falls(0.5), None, "it's spent");
        mark(0.66);
        assert_eq!(falls(0.7), None);
    }

    /// Borrow under One with Nature: the sabotender's Seed Kinship without a time, 90 s of it once it leaves, one at a time.
    #[test]
    fn a_kinship_borrowed() {
        let field = Field::new(50);
        field.orders(44895, BeastOrder::Borrow);
        assert!(field.has(4647) && !field.has(4605));
        assert_eq!(field.gauge(GaugeField::Kinship), 0x41);
        let network = field.network.clone();
        leaves(&mut field.data.lock(), &network, field.master);
        assert!(!field.has(4647) && field.has(4605));
        update(&mut field.data.lock(), &network);
        assert_eq!(field.gauge(GaugeField::Kinship), 0x41);
        field.with(|instance| lose_effect_instance(network.clone(), instance, field.master, 4605));
        update(&mut field.data.lock(), &network);
        assert_eq!(field.gauge(GaugeField::Kinship), 0);
    }

    /// It follows its master up a level (129 HP beside 140, as in the capture) and leaves with their class.
    #[test]
    fn a_familiar_keeps_up_with_its_master() {
        let field = Field::new(3);
        let familiar = field.familiar().unwrap();
        let set = |level: u8, most: u32, class: u8| {
            field.with(|instance| {
                let common = instance
                    .find_actor_mut(field.master)
                    .unwrap()
                    .get_common_spawn_mut();
                (common.level, common.max_health_points, common.classjob_id) = (level, most, class);
            });
            update(&mut field.data.lock(), &field.network);
        };
        set(4, 140, CLASSJOB_BEASTMASTER);
        field.with(|instance| {
            let common = instance.find_actor(familiar).unwrap().get_common_spawn();
            assert_eq!((common.level, common.max_health_points), (4, 129));
        });
        set(4, 140, 1);
        assert!(field.familiar().is_none());
    }

    /// The whole way through the action pipeline with their scripts: an axe spends its TP and lands, a familiar's Trick hits
    /// for what was spent on it, Capture leaves its target 1 HP and marks it, and an enemy's hit on Vileskin is blocked for
    /// TP.
    #[test]
    fn its_actions_go_off() {
        let lua = Arc::new(Mutex::new(crate::lua::KawariLua::new()));
        {
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../");
            let lua = lua.lock();
            let mut state = crate::lua::KawariLuaState::default();
            for (action, file) in [
                (44884, "448/AvalancheAxe_44884.lua"),
                (44880, "448/Capture_44880.lua"),
                (44977, "449/NaturalNeedles_44977.lua"),
                (45187, "451/FamiliarAutoAttack_45187.lua"),
                (47093, "470/Trick_47093.lua"),
            ] {
                let path = root.join("resources/scripts/actions").join(file);
                state
                    .action_scripts
                    .insert(action, path.to_str().unwrap().to_string());
            }
            lua.0.set_app_data(state);
            let global = std::fs::read(root.join("resources/scripts/Global.lua")).unwrap();
            lua.0.load(global).exec().unwrap();
        }
        let field = Field::new(50);
        let familiar = field.familiar().unwrap();
        let hp = |id: ObjectId| {
            field.with(|instance| {
                instance
                    .find_actor(id)
                    .unwrap()
                    .get_common_spawn()
                    .health_points
            })
        };
        field.with(|instance| {
            let mut stats = crate::zone_connection::BaseParameters::default();
            stats.physical_damage = 10;
            if let Some(NetworkedActor::Player { parameters, .. }) =
                instance.find_actor_mut(field.master)
            {
                *parameters = stats.clone();
            }
            if let Some(NetworkedActor::Npc { parameters, .. }) = instance.find_actor_mut(familiar)
            {
                *parameters = stats;
            }
            let enemy = instance
                .find_actor_mut(field.enemy)
                .unwrap()
                .get_common_spawn_mut();
            (enemy.battalion, enemy.health_points) = (4, 1000);
        });
        let uses = |actor: ObjectId, action_id: u32, target: ObjectId| {
            crate::server::action::execute_action(
                field.network.clone(),
                field.data.clone(),
                field.game_data.clone(),
                lua.clone(),
                ClientId::default(),
                actor,
                ActionRequest {
                    action_id,
                    action_type: ActionType::Action,
                    target: ObjectTypeId {
                        object_id: target,
                        object_type: ObjectTypeKind::None,
                    },
                    ..Default::default()
                },
            );
        };
        field.set(GaugeField::Tp, 250);
        uses(field.master, 44884, field.enemy);
        // 1,000 of ten a hundred, give or take its variance and a critical.
        let left = hp(field.enemy);
        assert!((850..=910).contains(&left), "{left}");
        assert_eq!(field.gauge(GaugeField::Tp), 0);
        assert_eq!(field.gauge(GaugeField::Affinity), 2);
        assert_eq!(field.casts(familiar, 45187), Some(0.0));

        field.set(GaugeField::FamiliarTp, 250);
        uses(field.master, 47093, field.enemy);
        assert!(field.casts(familiar, 44977).is_some());
        let before = hp(field.enemy);
        uses(familiar, 44977, field.enemy);
        let hit = before - hp(field.enemy);
        assert!((112..=190).contains(&hit), "1,250: {hit}");
        uses(familiar, 45187, field.enemy);
        assert_eq!(field.gauge(GaugeField::FamiliarTp), 12);

        field.with(|instance| {
            let enemy = instance.find_actor_mut(field.enemy).unwrap();
            enemy.get_common_spawn_mut().health_points = 3;
        });
        uses(field.master, 44880, field.enemy);
        assert_eq!(hp(field.enemy), 1);
        assert!(
            field
                .queued(field.enemy, |data| matches!(data,
                    QueuedTaskData::StatusesLand { landing } if landing.announced
                        && landing.statuses[0].status == INTEREST_CAPTURED))
                .is_some()
        );

        // Any script of an enemy's will do: the familiar's swing.
        field.with(|instance| {
            if let Some(NetworkedActor::Player { status_effects, .. }) =
                instance.find_actor_mut(field.master)
            {
                status_effects.add(modifiers::VILESKIN, 0, 15.0, field.master);
            }
        });
        for _ in 0..20 {
            uses(field.enemy, 45187, field.master);
        }
        let tp = field.gauge(GaugeField::Tp);
        assert!(tp > 0 && (tp % 12 == 0 || tp == 250), "{tp}");
    }

    /// The gauge's bytes, as the client reads them (retail's horn at the fifth, capture 65d51be7.)
    #[test]
    fn the_gauge_s_bytes() {
        let mut gauge = crate::server::job_gauge::JobGauge::default();
        for (field, value) in [
            (GaugeField::Tp, 113),
            (GaugeField::FamiliarTp, 48),
            (GaugeField::Battlehorn, 1),
            (GaugeField::Kinship, 0x41),
            (GaugeField::NaturalInstinct, 1),
            (GaugeField::MasteredInstinct, 2),
        ] {
            gauge.apply(GaugeOp::Set(field, value), 50);
        }
        let data = gauge.to_packet_data(CLASSJOB_BEASTMASTER);
        assert_eq!(data[..10], [0, 113, 48, 0, 1, 0, 0, 0, 0x41, 0b1001]);
    }
}
