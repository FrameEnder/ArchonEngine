//! Fall damage, as retail deals it (Bob's Chronofoil captures: 49 falls that hurt and 470 landings that didn't, levels
//! 6 to 88). The client says when the player leaves the ground (UpdatePositionHandler's MoveAnimationState
//! LeavingCollision) and lands (EnteringCollision); the drop is how far below the last spot they stood on they landed.
//! Ten yalms or more hurts (9.99 never did, 10.0 did), by the player's maximum HP: 10 % at 10 yalms and 0.228 % more
//! for each square yalm past it (`10 + 0.228 × (drop − 10)²` %, within 1.2 % of all 19 falls whose height was
//! measured, 4 % at most), and out of combat never below 1 HP (retail's 272 of 273 and 33,381 of 33,382 after the
//! highest falls); in combat a fall can kill (a long-time player's note, Bob, 2026-10-28).
//! Retail showed it with ActorControl 45 (the damage, 1) from the player, then their StatusEffectList.
//! A mounted player is hurt as one on foot is (since 2026-11-18): Connor's capture e834e436 has one, mounted (mode 4),
//! down 12 yalms for 241, and no capture has a mounted drop of 10 yalms that didn't hurt; Kawari spared the mounted,
//! and Bob rode off a cliff in the Central Shroud, 39.6 yalms, for nothing ("no fall damage from cliff".)
//! **A flight is no fall** (since 2026-12-24): a mount takes off with a jump (the ground left, as for any jump) and from
//! then on every move has the animation type's 0x01 until it's down again, with no landing told: retail's 92 flights in
//! Bob's captures (10,410 moves with it; 84 began with a jump, none ended in EnteringCollision.) Kawari kept the height
//! the first one took off from (312.0, Camp Dragonhead), and a hop down 0.9 yalms 60 minutes later was a fall of 100.2
//! that killed him (his mark of 2026-12-24.)

use std::sync::Arc;

use parking_lot::Mutex;

use kawari::{
    common::{CharacterMode, JumpState, MoveAnimationState, MoveAnimationType, ObjectId, Position},
    ipc::zone::{ActorControlCategory, Condition},
};

use crate::{
    FromServer,
    server::{
        actor::{NetworkedActor, kill_actor},
        effect::send_effects_list,
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
    },
};

/// How far a fall has to drop to hurt, in yalms.
pub const FALL_DAMAGE_FROM: f32 = 10.0;
/// What a fall of `FALL_DAMAGE_FROM` takes, in percent of the maximum HP, and how much more each square yalm past it.
const FALL_DAMAGE_BASE_PERCENT: f32 = 10.0;
const FALL_DAMAGE_PER_SQUARE_YALM: f32 = 0.228;
/// ActorControl 45's second value (retail's, every fall but two at level 87.)
const FALL_DAMAGE_UNK: u32 = 1;

/// Where a player stood last and, while they're in the air, where they left the ground from.
#[derive(Debug, Default, Clone, Copy)]
pub struct FallState {
    grounded_y: Option<f32>,
    from_y: Option<f32>,
}

/// Whether a landing hurts at all: not the dead, and not a gimmick's jump (its own landing.) The mounted as anyone.
pub fn landing_hurts(dead: bool, gimmick_jump: bool) -> bool {
    !dead && !gimmick_jump
}

/// Whether the client's move is one of a mount in flight (the animation type's 0x01.)
pub fn is_flying(anim_type: MoveAnimationType) -> bool {
    anim_type.contains(MoveAnimationType::UNKNOWN)
}

impl FallState {
    /// The next move the client told of: how far they fell, if it's a landing.
    pub fn moved(
        &mut self,
        y: f32,
        anim_type: MoveAnimationType,
        anim_state: MoveAnimationState,
        jump_state: JumpState,
    ) -> Option<f32> {
        if is_flying(anim_type) {
            // The jump was a take-off. Should they drop out of the air, it's from here.
            self.from_y = None;
            self.grounded_y = Some(y);
            return None;
        }
        match anim_state {
            MoveAnimationState::LeavingCollision if self.from_y.is_none() => {
                self.from_y = Some(self.grounded_y.unwrap_or(y));
                return None;
            }
            MoveAnimationState::EnteringCollision => {
                self.grounded_y = Some(y);
                return self.from_y.take().map(|from| from - y);
            }
            _ => {}
        }
        if self.from_y.is_none()
            && anim_state == MoveAnimationState::None
            && jump_state == JumpState::NoneOrFalling
        {
            self.grounded_y = Some(y);
        }
        None
    }
}

/// What a fall of `drop` yalms takes from someone with `max_hp` and `hp` now (0: nothing): out of combat it leaves
/// them 1 HP at least, in combat it can take everything.
pub fn fall_damage(drop: f32, max_hp: u32, hp: u32, in_combat: bool) -> u32 {
    if drop < FALL_DAMAGE_FROM || hp == 0 {
        return 0;
    }
    let past = drop - FALL_DAMAGE_FROM;
    let percent = FALL_DAMAGE_BASE_PERCENT + FALL_DAMAGE_PER_SQUARE_YALM * past * past;
    let damage = (max_hp as f32 * percent / 100.0).round() as u32;
    if in_combat {
        damage.min(hp)
    } else {
        damage.min(hp - 1)
    }
}

/// A player moved: follows their jumps and falls, and hurts them when they land far enough below where they left.
pub fn player_moved(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    position: Position,
    anim_type: MoveAnimationType,
    anim_state: MoveAnimationState,
    jump_state: JumpState,
) {
    let state = instance.falls.entry(actor_id).or_default();
    if let Some(drop) = state.moved(position.0.y, anim_type, anim_state, jump_state) {
        hurt(network, instance, actor_id, drop);
    }
}

fn hurt(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    drop: f32,
) {
    let Some(NetworkedActor::Player {
        spawn,
        executing_gimmick_jump,
        conditions,
        ..
    }) = instance.find_actor_mut(actor_id)
    else {
        return;
    };
    let common = &mut spawn.common;
    // Already down, or a gimmick's jump (its own landing): nothing happens.
    if !landing_hurts(common.mode == CharacterMode::Dead, *executing_gimmick_jump) {
        return;
    }
    let in_combat = conditions.has_condition(Condition::InCombat);
    let damage = fall_damage(
        drop,
        common.max_health_points,
        common.health_points,
        in_combat,
    );
    if damage == 0 {
        return;
    }
    common.health_points -= damage;
    tracing::info!("{actor_id} fell {drop:.1} yalms and took {damage}");
    network.lock().send_in_range_inclusive_instance(
        actor_id,
        instance,
        FromServer::ActorControl(
            actor_id,
            ActorControlCategory::FallDamage {
                damage,
                unk: FALL_DAMAGE_UNK,
            },
        ),
        DestinationNetwork::ZoneClients,
    );
    send_effects_list(network.clone(), instance, actor_id);
    if instance
        .find_actor(actor_id)
        .is_some_and(|actor| actor.get_common_spawn().health_points == 0)
    {
        kill_actor(network.clone(), instance, actor_id);
    }
}

#[cfg(test)]
mod tests {
    use kawari::ipc::zone::ServerZoneIpcData;

    use super::*;
    use crate::server::{
        actor::update_actor_hp_mp,
        test_world::{TestWorld, packet_from},
    };

    #[test]
    fn as_retails_falls() {
        // Bob's captures: 9.99 yalms nothing, 10.0 yalms 3511 of 35118.
        assert_eq!(fall_damage(9.99, 35118, 35118, false), 0);
        assert_eq!(fall_damage(10.0, 35118, 35118, false), 3512);
        // 20.58 yalms: 250 of 715 on retail.
        assert!((fall_damage(20.58, 715, 715, false) as i32 - 250).abs() <= 10);
        // 28.87 yalms: 245 of 273.
        assert!((fall_damage(28.87, 273, 273, false) as i32 - 245).abs() <= 6);
        // Out of combat never below 1 HP; in combat it can kill.
        assert_eq!(fall_damage(40.0, 273, 273, false), 272);
        assert_eq!(fall_damage(40.0, 273, 1, false), 0);
        assert_eq!(fall_damage(40.0, 273, 273, true), 273);
    }

    const NONE: MoveAnimationType = MoveAnimationType::empty();
    const RUN: (MoveAnimationState, JumpState) =
        (MoveAnimationState::None, JumpState::NoneOrFalling);

    /// Bob, 2026-11-18 ("no fall damage from cliff"): he rode off a cliff in the Central Shroud, 39.6 yalms down, and
    /// took nothing, because the mounted were spared. Retail hurts them (Connor's capture e834e436: 241 for 12 yalms,
    /// mounted.)
    #[test]
    fn a_mounted_fall_hurts() {
        let mut world = TestWorld::new();
        let player = world.player(1, [0.0, 55.9, 0.0]);
        if let Some(actor) = world.instance.find_actor_mut(player) {
            actor.get_common_spawn_mut().mode = CharacterMode::Mounted;
        }
        for (y, state) in [
            (55.9, MoveAnimationState::None),
            (55.9, MoveAnimationState::LeavingCollision),
            (16.3, MoveAnimationState::EnteringCollision),
        ] {
            moved(&mut world, player, y, NONE, state, JumpState::NoneOrFalling);
        }
        assert_eq!(hp(&world, player), 1);
        // The dead and a gimmick's jump, as before.
        assert!(landing_hurts(false, false));
        assert!(!landing_hurts(true, false));
        assert!(!landing_hurts(false, true));
    }

    fn moved(
        world: &mut TestWorld,
        player: ObjectId,
        y: f32,
        anim_type: MoveAnimationType,
        anim_state: MoveAnimationState,
        jump_state: JumpState,
    ) {
        let network = world.network.clone();
        let position = Position(glam::Vec3A::new(0.0, y, 0.0));
        player_moved(
            &network,
            &mut world.instance,
            player,
            position,
            anim_type,
            anim_state,
            jump_state,
        );
    }

    fn hp(world: &TestWorld, player: ObjectId) -> u32 {
        world
            .instance
            .find_actor(player)
            .map(|actor| actor.get_common_spawn().health_points)
            .unwrap_or_default()
    }

    /// Bob's mark of 2026-12-24 ("I died from an embarressingly low fall from fall damage"): his moves in Coerthas, from
    /// the server's capture. He took off from 312.0 with a jump, flew, came down, walked, and hopped off a ledge from
    /// 212.7 to 211.8, in combat: 100.2 yalms, the server said.
    #[test]
    fn a_take_off_is_not_a_fall_that_never_ends() {
        let mut world = TestWorld::new();
        let player = world.player(1, [212.1, 312.0, -240.4]);
        if let Some(NetworkedActor::Player { conditions, .. }) =
            world.instance.find_actor_mut(player)
        {
            conditions.set_condition(Condition::InCombat);
        }
        let flying = MoveAnimationType::UNKNOWN | MoveAnimationType::STRAFING;
        let jumping = MoveAnimationType::JUMPING;
        let leaving = MoveAnimationState::LeavingCollision;
        let landing = MoveAnimationState::EnteringCollision;
        for (y, anim_type, (state, jump)) in [
            (312.0, NONE, RUN),
            (312.0, NONE, (leaving, JumpState::NoneOrFalling)),
            (
                312.5,
                NONE,
                (MoveAnimationState::None, JumpState::Ascending),
            ),
            (315.1, flying, RUN),
            (335.4, flying, RUN),
            (221.0, flying, RUN),
            (221.0, NONE, RUN),
            (212.7, NONE, RUN),
            (212.7, jumping, (leaving, JumpState::Ascending)),
            (
                211.9,
                jumping,
                (MoveAnimationState::None, JumpState::Ascending),
            ),
            (211.8, NONE, (landing, JumpState::NoneOrFalling)),
        ] {
            moved(&mut world, player, y, anim_type, state, jump);
        }
        assert_eq!(hp(&world, player), 1000);
    }

    /// His other mark ("why is my MP, and HP 0"): a fall's death goes out in a StatusEffectList, which wasn't counted as
    /// the last his client heard, so back at full HP the server took him for never having changed and sent nothing.
    #[test]
    fn one_who_fell_to_their_death_is_sent_their_hp_when_back() {
        let mut world = TestWorld::new();
        let player = world.player(1, [0.0, 100.0, 0.0]);
        let network = world.network.clone();
        update_actor_hp_mp(network.clone(), &mut world.instance, player);
        if let Some(NetworkedActor::Player { conditions, .. }) =
            world.instance.find_actor_mut(player)
        {
            conditions.set_condition(Condition::InCombat);
        }
        for (y, state) in [
            (100.0, MoveAnimationState::LeavingCollision),
            (0.0, MoveAnimationState::EnteringCollision),
        ] {
            moved(&mut world, player, y, NONE, state, JumpState::NoneOrFalling);
        }
        assert_eq!(hp(&world, player), 0);
        world.sent(player);
        crate::server::back_to_full(&network, &mut world.instance, player);
        assert!(world.sent(player).iter().any(|message| packet_from(
            message,
            player,
            |data| matches!(
                data,
                ServerZoneIpcData::UpdateHpMpTp {
                    hp: 1000,
                    mp: 10000,
                    ..
                }
            )
        )));
    }
}
