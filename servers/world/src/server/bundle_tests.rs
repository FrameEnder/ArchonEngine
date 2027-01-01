//! What Bob's bundles showed, kept as tests (docs/src/fork/testing.md): each puts the bundle's situation into a
//! `TestWorld` and checks what the fix made the server do, so the fix stays. Named by what he wrote, with the
//! bundle. Only what needs none of the game's data fits here.

use std::time::Duration;

use glam::Vec3A;

use kawari::{
    common::{CharacterMode, HandlerType, ObjectId, WarpType},
    ipc::zone::{
        ActionType, ActorControlCategory, Condition, ServerZoneIpcData, TargetEffect,
        TargetEffectKind,
    },
};

use crate::{
    FromServer,
    server::{
        action::{
            STATUS_RAISED, cannot_be_hurt, end_statuses_a_hit_ends, ends_a_cast, ends_protection,
            keep_for_the_dead, pay_action_tolls, toll_as_an_action_begins, toll_as_an_action_lands,
            toss_target, tossed_by,
        },
        actor::{NetworkedActor, NpcState, kill_actor},
        director::{duty_flags_due, engage_npc, ready_to_begin, waits_for_its_opening, won},
        modifiers,
        npc_behavior::{CastAim, cast_aim, out_of_the_fight, retail_cast_aim, unnoticed},
        party::{own_cutscene_state, own_status_icon, tell_cutscene_state},
        party_bot,
        test_world::{TestWorld, control_from, packet_from},
    },
};

const PLAYER: u32 = 0x1000_0001;
const BOT: u32 = 0x4000_0011;
const ENEMY: u32 = 0x4000_0021;
const CURE_II: u32 = 135;

/// Bundle 20261110-141944, "it all sees me as casting": the player fell 1.5 s into a Cure II, the cast's task went
/// with the rest of theirs, and nothing ever took Casting off, so after the wipe's reset the client refused every
/// action. Retail's Condition at a death mid-cast has no Casting, and no CancelCast comes.
#[test]
fn a_player_who_dies_mid_cast_stops_casting() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 4.0, 290.0]);
    world.casting(player, CURE_II, Duration::from_millis(500), player);
    assert_eq!(world.casts_queued(player), 1);
    world.sent(player);

    world
        .instance
        .find_actor_mut(player)
        .unwrap()
        .get_common_spawn_mut()
        .health_points = 0;
    kill_actor(world.network.clone(), &mut world.instance, player);

    let sent = world.sent(player);
    assert!(
        sent.iter()
            .any(|m| matches!(m, FromServer::ToggleCondition(Condition::Casting, false))),
        "Casting is taken off as they die: {sent:?}"
    );
    assert!(
        !sent.iter().any(|m| matches!(
            m,
            FromServer::ActorControlSelf(ActorControlCategory::CancelCast { .. })
        )),
        "retail sends no CancelCast for a cast a death cut short"
    );
    assert_eq!(world.casts_queued(player), 0, "the cast never lands");
    assert_eq!(
        world
            .instance
            .find_actor(player)
            .unwrap()
            .get_common_spawn()
            .mode,
        CharacterMode::Dead
    );
}

/// The Porta Decumana's long casts never land: the fight stops its boss's 29435 19.0 s into its 32.7 s (ActorControl
/// 15 `[537, 1, 29435, 0]` in both of Connor's and Bob's runs, Chronofoil captures af05916c and 9ba7d981), and the
/// four of base 14590's 28989 with `[540, 1, 28989, 1]` as they fall. `director:stop_cast` (`cut_cast_short`.)
#[test]
fn a_cast_the_fight_stops_never_lands() {
    use crate::server::action::{CAST_STOPPED, cut_cast_short};
    const LONG_CAST: u32 = 29435;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 4.0, 290.0]);
    let enemy = world.enemy(ENEMY, [3.0, 4.0, 288.0], 9000);
    world.casting(enemy, LONG_CAST, Duration::from_secs(30), enemy);
    assert_eq!(world.casts_queued(enemy), 1);
    world.sent(player);

    let stopped = cut_cast_short(
        world.network.clone(),
        &mut world.instance,
        enemy,
        CAST_STOPPED,
    );

    assert_eq!(stopped, vec![LONG_CAST]);
    assert_eq!(world.casts_queued(enemy), 0, "the cast never lands");
    let sent = world.sent(player);
    assert!(
        sent.iter().any(|m| matches!(
            m,
            FromServer::ActorControl(
                _,
                ActorControlCategory::CancelCast {
                    unk1: 537,
                    unk2: 1,
                    action_id: LONG_CAST,
                    ..
                }
            )
        )),
        "everyone near sees the cast stopped, as retail's [537, 1, action]: {sent:?}"
    );
    // Nothing being cast: nothing sent.
    assert!(
        cut_cast_short(
            world.network.clone(),
            &mut world.instance,
            enemy,
            CAST_STOPPED
        )
        .is_empty()
    );
}

/// Bundle 20261110-141944, "on reset the party list broke": at a wipe the Duty Finder's bots were taken away
/// (DeleteActor) and spawned again, which retail does to Duty Support's members and never to a party's players
/// (three wipes in parties of players: each member moved with an ActorSetPos of the player's own warp type, their
/// mode back to normal, alive and whole.)
#[test]
fn a_player_npc_goes_back_at_a_wipe_without_leaving() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 4.0, 306.0]);
    let bot = world.player_npc(BOT, player, [3.0, 4.0, 250.0]);
    let enemy = world.enemy(ENEMY, [3.0, 4.0, 248.0], 9000);
    // The bot fell fighting; the enemy still hates it.
    if let Some(NetworkedActor::Npc {
        spawn,
        state,
        enmity,
        ..
    }) = world.instance.find_actor_mut(bot)
    {
        spawn.common.health_points = 0;
        spawn.common.mode = CharacterMode::Dead;
        *state = NpcState::Dead;
        enmity.insert(ObjectId(ENEMY), 50);
    }
    world.instance.party_bots.get_mut(&bot).unwrap().dead_since = Some(std::time::Instant::now());
    world.sent(player);

    party_bot::back_to_the_start(&world.network.clone(), &mut world.instance, bot, player);

    let sent = world.sent(player);
    assert!(
        !sent
            .iter()
            .any(|m| matches!(m, FromServer::DeleteActor(..) | FromServer::ActorSpawn(..))),
        "it's neither taken away nor spawned again: {sent:?}"
    );
    assert!(
        sent.iter().any(|m| packet_from(m, bot, |data| matches!(
            data,
            ServerZoneIpcData::ActorSetPos(set) if matches!(set.warp_type, WarpType::Event) && set.arg == 2
        ))),
        "it's moved as retail moved a party member: {sent:?}"
    );
    assert!(
        sent.iter()
            .any(|m| control_from(m, bot, |category| matches!(
                category,
                ActorControlCategory::ZoneIn {
                    warp_finish_anim: 1,
                    ..
                }
            ))),
        "it shows the arrival: {sent:?}"
    );
    let Some(NetworkedActor::Npc {
        spawn,
        state,
        enmity,
        ..
    }) = world.instance.find_actor(bot)
    else {
        panic!("the bot is still in the instance");
    };
    assert_eq!(
        (spawn.common.health_points, spawn.common.mode),
        (spawn.common.max_health_points, CharacterMode::Normal)
    );
    assert_eq!(*state, NpcState::Follow);
    assert!(enmity.is_empty());
    // Beside the player, at the start.
    assert!((spawn.common.position.0.z - 306.0).abs() < 5.0);
    assert!(world.instance.party_bots[&bot].dead_since.is_none());
    // The enemy is untouched by this (the wipe's own reset sends it home.)
    assert!(world.instance.find_actor(enemy).is_some());
}

/// Bob's mark of 2026-11-20 in Castrum Meridianum, "the player NPCS are standing in the air not to mention they do not
/// respect the interior lock of the starting ring barrier": at the wipe every bot went back to one spot behind the
/// player, at the circle's edge, and walked out through it. Each goes to its corner of the diamond round the player
/// (retail's Duty Support members came back in theirs, inside the circle), facing their way.
#[test]
fn player_npcs_go_back_to_their_places_in_the_diamond() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 4.0, 306.0]);
    let tank = world.player_npc(BOT, player, [3.0, 4.0, 250.0]);
    let other = world.player_npc(BOT + 1, player, [9.0, 4.0, 250.0]);
    // Their corners as `update_party` worked them out: the tank 2.0 ahead, the other 1.0 ahead and 1.72 aside.
    world.instance.party_bots.get_mut(&tank).unwrap().diamond = Some((2.0, 0.0));
    world.instance.party_bots.get_mut(&other).unwrap().diamond = Some((1.0, 1.72));
    let facing = world.instance.find_actor(player).unwrap().rotation();

    party_bot::back_to_the_start(&world.network.clone(), &mut world.instance, tank, player);
    party_bot::back_to_the_start(&world.network.clone(), &mut world.instance, other, player);

    let at = |id| world.instance.find_actor(id).unwrap().position().0;
    let (sin, cos) = facing.sin_cos();
    let tank_at = at(tank);
    assert!(
        (tank_at.x - 2.0 * sin).abs() < 0.01 && (tank_at.z - (306.0 + 2.0 * cos)).abs() < 0.01,
        "{tank_at}"
    );
    let other_at = at(other);
    assert!(
        (other_at.x - (sin + 1.72 * cos)).abs() < 0.01
            && (other_at.z - (306.0 + cos - 1.72 * sin)).abs() < 0.01,
        "{other_at}"
    );
    // Within 2.3 yalms of the player, not on one spot.
    for spot in [tank_at, other_at] {
        assert!(Vec3A::new(spot.x, 0.0, spot.z - 306.0).length() < 2.3);
    }
    assert!(tank_at.distance(other_at) > 1.0);
    assert_eq!(world.instance.find_actor(tank).unwrap().rotation(), facing);
}

/// Bundle 20261110-182408, "isgebind's aoes are showing in the middle rather than their intended targeted areas":
/// the helpers' Sheets of Ice (1024, placed on the ground) were cast at each of the party, and their ActorCasts
/// carried the helper's own position and the target's ID. Retail's carry the spot and no target; a cast on someone
/// carries their position and their ID.
#[test]
fn a_cast_is_aimed_where_its_target_stands() {
    let member = ObjectId(BOT);
    let spot = glam::Vec3A::new(17.75, 0.05, -253.44);
    let (target, position) = cast_aim(CastAim::Ground, member, spot);
    assert_eq!(
        target,
        ObjectId::default(),
        "placed on the ground: no target"
    );
    assert_eq!(position.0, spot);
    let (target, position) = cast_aim(CastAim::Target, member, spot);
    assert_eq!((target, position.0), (member, spot));
}

/// Bundle 20261110-182408, "tornado doesn't throw character in air when ran into": retail's whirlwind hit tossed
/// whoever it caught where they stood (ActorControl 220, GimmickJump row 64, the toss's number in the duty.)
#[test]
fn a_whirlwind_tosses_whoever_it_hits() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [44.79, 4.0, -72.57]);
    let watcher = world.player(PLAYER + 1, [40.0, 4.0, -77.0]);
    let toss = TargetEffect(TargetEffectKind::SummonPet {
        unk: [64, 0, 0, 0, 0, 173, 0],
    });
    // A pet's summoning (the same kind of effect, no row) tosses nobody.
    let pet = TargetEffect(TargetEffectKind::SummonPet {
        unk: [0, 0, 0, 0, 128, 157, 0],
    });
    assert_eq!(tossed_by(std::slice::from_ref(&pet)), None);
    assert_eq!(tossed_by(&[pet, toss]), Some(64));
    world.sent(player);
    world.sent(watcher);

    toss_target(
        &mut world.network.lock(),
        &mut world.instance,
        player,
        &[pet],
    );
    assert!(world.sent(player).is_empty());
    for number in 1..=2 {
        toss_target(
            &mut world.network.lock(),
            &mut world.instance,
            player,
            &[toss],
        );
        let landing = |category: &ActorControlCategory| {
            matches!(category, ActorControlCategory::ExecuteGimmickJump {
                landing_position_x, landing_position_z, gimmick_jump_type: 64, unk1, ..
            } if (*landing_position_x - 44.79).abs() < 0.01
                && (*landing_position_z + 72.57).abs() < 0.01
                && *unk1 == number)
        };
        let own = world.sent(player);
        assert!(
            own.iter()
                .any(|m| matches!(m, FromServer::ActorControlSelf(category) if landing(category))),
            "the one hit is tossed where they stand: {own:?}"
        );
        let seen = world.sent(watcher);
        assert!(
            seen.iter().any(|m| control_from(m, player, landing)),
            "and everyone sees it: {seen:?}"
        );
    }
}

/// Bob, 2026-11-10: "characters do not take damage for the next indeterminate time after a revive if they stand still,
/// and do not use actions for that period of time". Status 418 (Transcendent) was given at a raise and did nothing:
/// a raised player or bot took every hit. Now no damage reaches whoever has it, their first action takes it off, and
/// a raised bot uses no action while it lasts (it still moves: moving doesn't end it.)
#[test]
fn someone_just_raised_takes_no_damage_until_they_act() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 4.0, 290.0]);
    let bot = world.player_npc(BOT, player, [2.0, 4.0, 290.0]);
    for id in [player, bot] {
        let actor = world.instance.find_actor_mut(id).unwrap();
        assert!(
            !cannot_be_hurt(actor),
            "nothing protects them before the raise"
        );
        actor
            .status_effects_mut()
            .unwrap()
            .add(STATUS_RAISED, 0, 5.0, ObjectId(0xE000_0000));
        assert!(cannot_be_hurt(world.instance.find_actor(id).unwrap()));
    }
    let bot_statuses = world
        .instance
        .find_actor(bot)
        .unwrap()
        .status_effects()
        .unwrap();
    assert!(
        modifiers::holds_actions(bot_statuses),
        "a raised bot uses no action"
    );
    assert!(!modifiers::is_rooted(bot_statuses), "but it moves");

    world.sent(player);
    ends_protection(&world.network, &mut world.instance, player);
    assert!(!cannot_be_hurt(world.instance.find_actor(player).unwrap()));
    let sent = world.sent(player);
    assert!(
        sent.iter().any(|message| matches!(
            message,
            FromServer::ActorControlSelf(ActorControlCategory::LoseEffect { effect_id, .. })
                if *effect_id == STATUS_RAISED as u32
        )),
        "they see it end: {sent:?}"
    );
}

/// Bob's mark in Castrum Meridianum, 2026-11-21: "enemies are not suppose to leave the wall barrier and allies are
/// still struggling to enter the black efts boss arena". The first boss's four noticed the party at the room's door,
/// 11 s before their boss, and walked out after it; retail's five were pulled together as the player came in, and none
/// went more than 10.7 yalms from the middle. A room's NPC notices only whoever is inside, and a chase stops short of
/// its edge (`Room`); the way in is a map effect's barrier, gone when map effect 1 takes it down.
#[test]
fn a_boss_rooms_enemies_keep_to_it() {
    use crate::server::instance::{ROOM_MARGIN, Room};
    let room = Room {
        middle: Vec3A::new(11.8, 70.2, -38.6),
        radius: 24.0,
        members: [9060841, 9169252].into_iter().collect(),
    };
    // The party at the door (where Kawari's four went after them) isn't in it; 7 yalms inside the line is.
    let door = Vec3A::new(34.7, 71.7, -46.4);
    assert!(!room.holds(door));
    assert!(room.holds(Vec3A::new(27.0, 71.0, -44.0)));
    // After someone at the door, a member goes no further than a yalm inside the edge, on the way there.
    let goal = room.keep_inside(door);
    let out = Vec3A::new(goal.x - 11.8, 0.0, goal.z + 38.6).length();
    assert!((out - (24.0 - ROOM_MARGIN)).abs() < 0.01, "{goal:?}");
    assert_eq!(goal.y, door.y);
    // Someone inside: there.
    let inside = Vec3A::new(20.0, 70.5, -40.0);
    assert_eq!(room.keep_inside(inside), inside);
    // The way in comes down with map effect 1 (timeline 2, state 1), as the five before the room fall.
    assert!(crate::map_effect_barriers::takes_down(1043, 1, 2, 1));
}

/// Bob's run of Castrum Meridianum, 2026-11-22 (harness capture zone-1795359118): "allies and boss left the damn arena",
/// "Magitek Vanguard F-1 … needs to be in center of arena for his large area of effect attack", "walls are still
/// blocking NPCS". Dodging out past the Vanguard's ring (28782, 12.5 to 30 from the middle), three bots walked through
/// its arena's east side (held at x = 6) after their 2 s, and it chased them out, casting from 30 yalms off the middle;
/// retail's walked to the middle in 3 s and never moved again (capture 281f92fb).
#[test]
fn castrum_meridianums_vanguard_holds_its_middle_and_nobody_walks_through_its_walls() {
    use crate::server::npc_behavior::{holds_spot, joins_directly};
    // Its timeline fights from the middle (`fights_from`).
    let timeline: kawari::common::Timeline = serde_json::from_str(
        &std::fs::read_to_string("../../resources/timelines/CastrumMeridianumBoss2_14541.json")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(timeline.fights_from, Some([-13.0, 70.1, 31.0]));
    // While fighting someone it goes to its spot, not to them; walking home after the fight, home.
    let middle = Vec3A::new(-13.0, 70.1, 31.0);
    assert_eq!(
        holds_spot(
            &timeline,
            &crate::server::actor::NpcTarget::Actor(ObjectId(7))
        ),
        Some(middle)
    );
    let home = crate::server::actor::NpcTarget::Position(Vec3A::new(-14.1, 70.1, 25.1));
    assert_eq!(holds_spot(&timeline, &home), None);

    // A wall the navmesh goes round stops a walker: from the east side's inside (x = 6) to the courtyard past it, the
    // navmesh's way is round by the door, many times the distance.
    let inside = Vec3A::new(6.0, 70.1, 14.0);
    let outside = Vec3A::new(8.0, 70.1, 14.0);
    let round_by_the_door = [
        Vec3A::new(-13.0, 70.1, 50.0),
        Vec3A::new(-13.0, 70.1, 60.0),
        Vec3A::new(8.0, 70.1, 40.0),
        outside,
    ];
    assert!(!joins_directly(inside, outside, &round_by_the_door));
    // Nor where the navmesh has no way there at all.
    assert!(!joins_directly(inside, outside, &[]));
    // A bump the navmesh doesn't have (its way goes straight on) lets it on.
    assert!(joins_directly(inside, outside, &[outside]));

    // Its floor as a shape (Boss Mod's arena): the bots stay on it, 0.5 in from its edge.
    let floor = crate::server::director::ArenaFloor {
        x: -13.0,
        z: 31.0,
        half_x: 20.0,
        half_z: 20.0,
        round: false,
    };
    let arena = crate::server::dodge::Arena::from_floor(&floor);
    assert!(arena.holds(Vec3A::new(6.0, 70.1, 14.0)));
    assert!(!arena.holds(Vec3A::new(8.0, 70.1, 14.0)));
    assert!(
        !arena.holds(Vec3A::new(2.5, 70.1, 8.2)),
        "where a bot went in Bob's run"
    );
    // Out past the ring (30 from the middle) is off the floor everywhere, so the bots dodge into the hole instead.
    assert!(!arena.holds(Vec3A::new(-13.0 + 30.5, 70.1, 31.0)));
}

/// Bob's mark of 2026-11-23 in Castrum Meridianum: "reinforcements from the black eft fight don't auto aggro when
/// spawned like in retail", and his correction: an add that appears has pulled no one, so it goes by the party's
/// enmity, whoever holds the most (the tank, its stance), not by whom the boss happens to face. Retail's three waves
/// each went for the tank the moment they appeared (14 of 14, capture 281f92fb); now each takes on the party's enmity
/// on the boss (`director:join_fight`, `fight_enmity_of`): the most is the top, the rest keep their standing.
#[test]
fn a_bosss_wave_takes_on_the_partys_enmity() {
    use crate::server::director::fight_enmity_of;
    let mut world = TestWorld::new();
    let healer = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let tank = world.player(PLAYER + 1, [3.0, 0.0, 3.0]);
    let boss = world.enemy(ENEMY, [10.0, 0.0, -40.0], 61542);
    // Holding none yet: the player.
    assert_eq!(
        fight_enmity_of(&world.instance, boss.0),
        vec![(healer, 300)]
    );
    // The tank holds the most, though the boss faces the healer (a mechanic, a taunt wearing off): the wave goes for
    // the tank, the healer second.
    if let Some(NetworkedActor::Npc { spawn, enmity, .. }) = world.instance.find_actor_mut(boss) {
        spawn.common.target_id.object_id = healer;
        enmity.insert(tank, 9000);
        enmity.insert(healer, 2500);
    }
    let mut taken = fight_enmity_of(&world.instance, boss.0);
    taken.sort_by_key(|(_, amount)| std::cmp::Reverse(*amount));
    assert_eq!(taken, vec![(tank, 9000), (healer, 2500)]);
}

/// Bob's marks of 2026-11-23 in Castrum Meridianum: "enemies with tethers between eachother should all be alerted and
/// aggro'd when a enemy with a tether connected to them is aggro'd", "I had to manually aggro each". The lines are the
/// client's own for a link family (SpawnNpc's `link_family`, `link_range`, `max_links`); retail's two families there
/// went for the party each at one moment (capture 281f92fb: family 1, five, limit 4, range 50, at 33.8 s; family 2,
/// six, limit 5, at 41.0 s). Kawari sent the families but never pulled them together.
#[test]
fn a_link_family_is_pulled_together() {
    use crate::server::npc_behavior::{LinkMember, link_target};
    let player = ObjectId(0x1000_0001);
    // Family 2's first pulled, at (141, -61); another of it at (133, -66), 9.4 yalms off.
    let first = LinkMember {
        family: 2,
        position: Vec3A::new(141.0, 91.4, -61.0),
        target: player,
    };
    let other = Vec3A::new(133.0, 91.4, -66.0);
    assert_eq!(link_target(&[first], 2, 50, 5, other), Some(player));
    // Not another family's, nor one with none.
    let family_1 = LinkMember {
        family: 1,
        position: Vec3A::new(184.0, 94.2, -89.0),
        target: player,
    };
    assert_eq!(link_target(&[family_1], 2, 50, 5, other), None);
    assert_eq!(link_target(&[first], 0, 50, 5, other), None);
    // Not beyond the family's range.
    assert_eq!(link_target(&[first], 2, 5, 5, other), None);
    // Not once the first and `max_links` others are fighting.
    let six: Vec<LinkMember> = (0..6)
        .map(|_| LinkMember {
            family: 2,
            position: Vec3A::new(141.0, 91.4, -61.0),
            target: player,
        })
        .collect();
    assert_eq!(link_target(&six, 2, 50, 5, other), None);
    assert_eq!(link_target(&six[..5], 2, 50, 5, other), Some(player));
}

/// Bob, 2026-11-22: "I legit saw him cast targetted support inside a thermobaric strike". The Magitek Vanguard F-1's
/// Targeted Support marks were still down 0.5 and 1.0 s into its Hypercharge: its timeline and its script's helpers
/// each kept their own half-second clock. Each attack now holds its timeline until its helpers' have landed
/// (`director:hold_timeline`, `content/w1d4_re.lua`); a hold already longer stays.
#[test]
fn a_bosss_next_attack_waits_for_its_helpers_to_land() {
    use crate::server::director::hold_timeline_until;
    let mut held = std::collections::HashMap::new();
    let now = std::time::Instant::now();
    let vanguard = ObjectId(370689582);
    hold_timeline_until(&mut held, vanguard, now + Duration::from_secs_f32(8.7));
    // A shorter hold (Hypercharge's own 4.7 s) doesn't cut Targeted Support's short.
    hold_timeline_until(&mut held, vanguard, now + Duration::from_secs_f32(4.7));
    assert_eq!(held[&vanguard], now + Duration::from_secs_f32(8.7));
    // A longer one lengthens it.
    hold_timeline_until(&mut held, vanguard, now + Duration::from_secs_f32(12.2));
    assert_eq!(held[&vanguard], now + Duration::from_secs_f32(12.2));
}

/// Bob's run of Castrum Meridianum, 2026-11-21: "the area of effect data … not even attached to the enemy". Retail
/// placed 29174 (BNpcBase 14573's 2.7 s cast, named to no one) on the caster's own spot in all five of its retail runs;
/// Kawari aimed it at the caster's target, 3 to 4 yalms off. An area retail placed on the ground at the caster is cast
/// there (`ground_at_caster`); one placed where its target stood (Cape Westwind's helpers' 28865) still goes there.
#[test]
fn an_area_retail_put_on_its_caster_is_cast_there() {
    use crate::server::npc_behavior::{cast_spot, retail_ground_at_caster};
    let caster = Vec3A::new(55.8, 75.2, -49.8);
    let target = Vec3A::new(52.2, 74.8, -51.5);
    assert_eq!(retail_cast_aim(29174, Some(7)), CastAim::Ground);
    assert!(retail_ground_at_caster(29174));
    assert_eq!(cast_spot(29174, caster, target), caster);
    // Retail's other ground areas of the same duty went where someone stood (29182, 29184): as before.
    assert!(!retail_ground_at_caster(29182));
    assert_eq!(cast_spot(29182, caster, target), target);
    assert_eq!(cast_spot(28865, caster, target), target);
    // And the same run: "the enemies aren't waiting to cast their area of effect action before moving". A cast
    // chosen on a tick the NPC took a step waits for the next (it stands then); an instant action doesn't wait.
    assert!(!crate::server::npc_behavior::begins_now(true, 2700));
    assert!(crate::server::npc_behavior::begins_now(false, 2700));
    assert!(crate::server::npc_behavior::begins_now(true, 0));
    // Its ActorCast names no one and gives the caster's spot (`cast_aim`.)
    assert_eq!(
        cast_aim(
            CastAim::Ground,
            ObjectId(7),
            cast_spot(29174, caster, target)
        ),
        (ObjectId::default(), kawari::common::Position(caster))
    );
}

/// Bundle 20261111-072219, "some of the enemies didn't have their AOEs correctly set" (quest battle 86): Kawari aimed
/// every cast at the enemy's target, where retail's NPCs cast 866 on themselves (437 of 437 casts) and 1070 and 1304 at
/// no one. Each action's aim is retail's (`resources/data/cast_aims.json`); one not seen goes by its CastType.
#[test]
fn an_npc_cast_is_aimed_as_retails_was() {
    assert_eq!(retail_cast_aim(866, Some(2)), CastAim::Caster);
    assert_eq!(retail_cast_aim(1070, Some(1)), CastAim::Ground);
    assert_eq!(retail_cast_aim(1304, None), CastAim::Ground);
    assert_eq!(retail_cast_aim(999_999, Some(7)), CastAim::Ground);
    assert_eq!(retail_cast_aim(999_999, Some(2)), CastAim::Target);
    assert_eq!(retail_cast_aim(999_999, None), CastAim::Target);
    // Since 2026-11-18 the table has the captures of 2026-11-16 and 2026-11-17 as well: Cape Westwind's helpers' rows
    // (28865) name no one, as retail's (Kawari's named the helper), its circles (28869) the helper itself.
    assert_eq!(retail_cast_aim(28865, Some(2)), CastAim::Ground);
    assert_eq!(retail_cast_aim(28869, Some(2)), CastAim::Caster);
    // And retail's omen delays: 28869's marker comes 5.5 s into its 7.7 s cast; nearly every action's at once.
    assert_eq!(crate::server::npc_behavior::retail_omen_delay(28869), 55);
    assert_eq!(crate::server::npc_behavior::retail_omen_delay(28787), 20);
    assert_eq!(crate::server::npc_behavior::retail_omen_delay(28865), 0);
    // And the landing names no one either (retail's AoeEffect8 for 28865: 0xE0000000), where the director had the
    // helper use it on itself; a player's own, or an NPC's aimed at someone, still names its target.
    let helper = ObjectId(0x4000_EAB3);
    assert!(!crate::server::action::aimed_at_someone(
        helper,
        true,
        28865,
        Some(2)
    ));
    assert!(crate::server::action::aimed_at_someone(
        helper,
        true,
        28869,
        Some(2)
    ));
    assert!(crate::server::action::aimed_at_someone(
        helper,
        false,
        28865,
        Some(2)
    ));
    assert!(!crate::server::action::aimed_at_someone(
        ObjectId(0xE000_0000),
        false,
        133,
        Some(2)
    ));
}

/// Bundle 20261111-072219, "not all of the sirens effects are being replicated": a heal landed on someone already
/// dead. Nothing lands on the dead but a raise's offer.
#[test]
fn nothing_but_a_raise_lands_on_the_dead() {
    let mut effects = vec![
        TargetEffect(TargetEffectKind::Heal {
            unk1: [0; 5],
            amount: 500,
        }),
        TargetEffect(TargetEffectKind::GainEffect {
            unk1: 0,
            unk2: 0,
            param: 0,
            unk3: 0,
            effect_id: 148,
            duration: 60.0,
        }),
    ];
    keep_for_the_dead(&mut effects);
    assert_eq!(effects.len(), 1);
    assert!(matches!(
        effects[0].0,
        TargetEffectKind::GainEffect { effect_id: 148, .. }
    ));
}

/// Bundle 20261111-072219, "not all of the sirens effects are being replicated": retail's talker of quest battle 86
/// drew its weapon, went red and targeted its foe as the fight began, and put its weapon away after (Bob's Chronofoil
/// captures); Kawari's never did. `engage_npc` sends what retail's did.
#[test]
fn an_npc_engages_and_disengages_as_retails_did() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let enemy = world.enemy(ENEMY, [5.0, 0.0, 0.0], 1000);
    let helper = world.enemy(BOT, [8.0, 0.0, 0.0], 1000);
    world.sent(player);
    engage_npc(
        &mut world.network.lock(),
        &mut world.instance,
        enemy,
        Some(helper),
    );
    let sent = world.sent(player);
    assert!(
        sent.iter()
            .any(|message| control_from(message, enemy, |category| matches!(
                category,
                ActorControlCategory::ToggleWeapon { shown: true, .. }
            )))
    );
    assert!(
        sent.iter()
            .any(|message| control_from(message, enemy, |category| matches!(
                category,
                ActorControlCategory::SetBattle { battle: true }
            )))
    );
    assert!(sent.iter().any(|message| matches!(message,
        FromServer::ActorControlTarget(from, target, ActorControlCategory::SetTarget)
            if *from == enemy && target.object_id == helper)));
    assert_eq!(
        world
            .instance
            .find_actor(enemy)
            .unwrap()
            .get_common_spawn()
            .target_id
            .object_id,
        helper
    );
    engage_npc(&mut world.network.lock(), &mut world.instance, enemy, None);
    let sent = world.sent(player);
    assert!(
        sent.iter()
            .any(|message| control_from(message, enemy, |category| matches!(
                category,
                ActorControlCategory::ToggleWeapon { shown: false, .. }
            )))
    );
    assert!(
        sent.iter()
            .any(|message| control_from(message, enemy, |category| matches!(
                category,
                ActorControlCategory::SetBattle { battle: false }
            )))
    );
}

/// Bundle 20261111-112150, "the battle was playing out while I was in a cutscene … so long as even a single party
/// member is viewing a cutscene there should be a ring that keeps other party members waiting": the duty began for
/// whoever finished its opening first. It waits for every player (`Instance::awaiting_commence`, which holds its
/// enemies and the party's bots), then begins for all; someone coming in later gets it alone.
#[test]
fn a_duty_begins_when_everyone_has_seen_its_opening() {
    let mut world = TestWorld::new();
    let first = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let second = world.player(PLAYER + 1, [2.0, 0.0, 0.0]);
    world.instance.awaiting_commence = true;
    assert_eq!(ready_to_begin(&mut world.instance, first), None);
    assert!(world.instance.awaiting_commence);
    let (to, first_time) = ready_to_begin(&mut world.instance, second).unwrap();
    assert!(first_time && to.contains(&first) && to.contains(&second));
    assert!(!world.instance.awaiting_commence);
    let late = world.player(PLAYER + 2, [4.0, 0.0, 0.0]);
    assert_eq!(
        ready_to_begin(&mut world.instance, late),
        Some((vec![late], false))
    );
}

/// Retail's duties began 2 s after the last opening's end, not with it (36 of 47 in Bob's Chronofoil captures, the rest
/// waiting for someone else): meanwhile everyone waits.
#[test]
fn a_duty_begins_two_seconds_after_its_opening() {
    use crate::server::director::due_to_begin;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let seen = std::time::Instant::now();
    world.instance.awaiting_commence = true;
    assert_eq!(due_to_begin(&mut world.instance, seen), None);
    world.instance.commences_at = Some(seen + std::time::Duration::from_secs(2));
    let one_later = seen + std::time::Duration::from_secs(1);
    assert_eq!(due_to_begin(&mut world.instance, one_later), None);
    assert!(world.instance.awaiting_commence);
    let two_later = seen + std::time::Duration::from_secs(2);
    assert_eq!(
        due_to_begin(&mut world.instance, two_later),
        Some((vec![player], true))
    );
    assert!(!world.instance.awaiting_commence);
    assert_eq!(due_to_begin(&mut world.instance, two_later), None);
}

/// Bundle 20261111-194208, "notorious bigs battle starts during cut-scene this should never happen": a quest battle's
/// NPCs, spawned with whom they hate (Biggs' archers on the player, his side on them), fought through the opening and
/// put the player in combat before it began. A quest battle waits for its opening as a duty does
/// (`waits_for_its_opening`), its NPCs out of the fight until then (`out_of_the_fight`: no target, stance or hater
/// list, so no InCombat), and it begins when the player has seen it (retail: scene 60000 7.3 s in, the first blow 2 s
/// later, Bob's Chronofoil capture 689b15da.)
#[test]
fn a_quest_battle_waits_for_its_opening() {
    assert!(waits_for_its_opening(HandlerType::QuestBattle));
    assert!(waits_for_its_opening(HandlerType::InstanceContent));

    let mut world = TestWorld::new();
    // Made as a quest battle's instance is (the wait was set only for duties' until 2026-11-12, Bob's bundle
    // 20261112-185310: this test set it by hand, so it passed while the server's quest battles never waited.) Its
    // NPCs come out after, from the director's onSetup.
    crate::server::prepare_quest_battle_instance(&mut world.instance);
    assert!(world.instance.awaiting_commence);
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let archer = world.enemy(ENEMY, [5.0, 0.0, 5.0], 2000);
    if let Some(NetworkedActor::Npc { enmity, state, .. }) = world.instance.find_actor_mut(archer) {
        enmity.insert(player, 100);
        *state = NpcState::Hate;
    }
    assert!(out_of_the_fight(&world.instance, archer, &NpcState::Hate));

    // The opening is over: the fight is on.
    assert_eq!(
        ready_to_begin(&mut world.instance, player),
        Some((vec![player], true))
    );
    assert!(!out_of_the_fight(&world.instance, archer, &NpcState::Hate));
}

/// Bob, on the known issues: "if something doesn't exist implement it". Retail tells a player's party that they're
/// watching a cutscene, and when they've finished (ActorControl 519 `[them, 3]`, then `[them, 1]`, from them; the Howling
/// Eye's party, Bob's Chronofoil capture 09ecf8e7.) The player's own comes from their connection
/// (`own_cutscene_state`), so the server sends a player alone nothing.
#[test]
fn a_player_s_cutscene_is_told() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    tell_cutscene_state(&mut world.network.lock(), player, true);
    tell_cutscene_state(&mut world.network.lock(), player, false);
    assert!(!world.sent(player).iter().any(|message| matches!(
        message,
        FromServer::ActorControlSelf(ActorControlCategory::SetPartyMemberCutsceneFlags { .. })
            | FromServer::ActorControl(_, ActorControlCategory::SetPartyMemberCutsceneFlags { .. })
    )));
}

/// Bob, on Gaius standing in the Praetorium after his cutscene: Kawari Witness showed retail's client hiding the
/// cutscene's ENpcs (render flags 0x2000800) as each cutscene began, and Kawari's never did. Retail's player heard their
/// 519 and 504 as ActorControls from themselves before the EventScene (Bob's Chronofoil capture 35e30205, in a party);
/// Kawari sent them as ActorControlSelf after it. Alone, retail's 519 was ActorControlSelf (71045ef2); its 504 never was
/// (none in 123 captures.)
#[test]
fn a_player_s_own_cutscene_controls_are_retail_s() {
    use kawari::ipc::zone::{OnlineStatus, ServerZoneIpcData};
    let player = ObjectId(0x1234);
    let flags = |data: &ServerZoneIpcData| match data {
        ServerZoneIpcData::ActorControl(control) => (false, control.category.clone()),
        ServerZoneIpcData::ActorControlSelf(control) => (true, control.category.clone()),
        other => panic!("{other:?}"),
    };
    let start = ActorControlCategory::SetPartyMemberCutsceneFlags {
        actor_id: player,
        unk2: 3,
    };
    let end = ActorControlCategory::SetPartyMemberCutsceneFlags {
        actor_id: player,
        unk2: 1,
    };
    assert_eq!(
        flags(&own_cutscene_state(player, true, true)),
        (false, start.clone())
    );
    assert_eq!(
        flags(&own_cutscene_state(player, true, false)),
        (false, end)
    );
    assert_eq!(
        flags(&own_cutscene_state(player, false, true)),
        (true, start)
    );
    assert_eq!(
        flags(&own_status_icon(OnlineStatus::ViewingCutscene)),
        (
            false,
            ActorControlCategory::SetStatusIcon {
                icon: OnlineStatus::ViewingCutscene
            }
        )
    );
}

/// Bob, on the known issues: a key item thrown on the ground (Rock of Rancor's firesand) had its cast bar without
/// retail's Casting condition (Condition 4 with the ActorCast, off with the effect, as for any event item's cast: Bob's
/// Chronofoil captures da3b6285 and 10108225). Its landing ends the cast; the event it then starts on what it landed on
/// isn't one.
#[test]
fn a_thrown_key_item_s_bar_is_a_cast() {
    use crate::server::task::QueuedTaskData;
    use kawari::{common::ObjectTypeId, ipc::zone::ActionRequest};
    let throw = |landed_on| QueuedTaskData::EventItemOnGround {
        request: ActionRequest::default(),
        position: Default::default(),
        landed_on,
    };
    assert!(ends_a_cast(&throw(None)));
    assert!(!ends_a_cast(&throw(Some(ObjectTypeId::default()))));
}

/// Bob, on the known issues: retail gives Jog (4209, +20 % speed) when Sprint runs out, out of combat, from the
/// player with no end, and takes it away (LoseEffect `[4209, 20, the player]`) when they act or are fought (Bob's
/// Chronofoil captures: 126 Jogs, 20.2 s after a Sprint.)
#[test]
fn sprint_leaves_jog_until_the_player_acts() {
    use crate::server::effect::{STATUS_JOG, jog_ends, sprint_ran_out};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let jog = |world: &TestWorld| {
        world
            .instance
            .find_actor(player)
            .and_then(|actor| actor.status_effects())
            .and_then(|effects| effects.get(STATUS_JOG))
    };
    sprint_ran_out(world.network.clone(), &mut world.instance, player);
    let given = jog(&world).expect("Jog after Sprint");
    assert_eq!((given.param, given.duration), (20, 0.0));
    assert_eq!(given.source_actor_id, player);

    jog_ends(world.network.clone(), &mut world.instance, player);
    assert!(jog(&world).is_none());
    assert!(world.sent(player).iter().any(|message| matches!(
        message,
        FromServer::ActorControlSelf(ActorControlCategory::LoseEffect {
            effect_id: 4209,
            unk2: 20,
            source_actor_id,
        }) if *source_actor_id == player
    )));

    // Being fought: no Jog.
    let enemy = world.enemy(ENEMY, [5.0, 0.0, 5.0], 1000);
    if let Some(NetworkedActor::Npc { enmity, .. }) = world.instance.find_actor_mut(enemy) {
        enmity.insert(player, 1);
    }
    sprint_ran_out(world.network.clone(), &mut world.instance, player);
    assert!(jog(&world).is_none());
}

/// Bob, on the known issues: retail ticks all of a target's HoTs as one (ActorControl 1540, status 0, their total) and
/// its MP restored over time as ActorControl 23 `[0, 11, amount, the target]` (Bob's Chronofoil captures: 785, Lucid
/// Dreaming's 550); Kawari sent one tick per effect, each on its own timer, and nothing for MP.
#[test]
fn a_target_s_over_time_effects_tick_together() {
    use crate::lua::{PeriodicKind, PeriodicSpec};
    use crate::server::periodic::{add_periodic_effect, periodic_tick};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let healer = world.player(PLAYER + 1, [2.0, 0.0, 0.0]);
    if let Some(actor) = world.instance.find_actor_mut(player) {
        actor.get_common_spawn_mut().health_points = 100;
        let effects = actor.status_effects_mut().unwrap();
        effects.add(158, 0, 15.0, player);
        effects.add(150, 0, 18.0, healer);
        effects.add(1204, 0, 21.0, player);
    }
    let spec = |effect_id, kind, amount| PeriodicSpec {
        effect_id,
        kind,
        amount,
        on_self: false,
    };
    add_periodic_effect(
        &mut world.instance,
        player,
        player,
        &spec(158, PeriodicKind::Heal, 100),
    );
    add_periodic_effect(
        &mut world.instance,
        player,
        healer,
        &spec(150, PeriodicKind::Heal, 200),
    );
    add_periodic_effect(
        &mut world.instance,
        player,
        player,
        &spec(1204, PeriodicKind::RestoreMp, 550),
    );
    // All three tick together, now.
    let ticks: Vec<_> = world
        .instance
        .periodic_effects
        .iter()
        .map(|effect| effect.next_tick)
        .collect();
    assert!(ticks.iter().all(|tick| *tick == ticks[0]));
    for effect in &mut world.instance.periodic_effects {
        effect.next_tick = std::time::Instant::now() - Duration::from_millis(1);
    }
    periodic_tick(world.network.clone(), &mut world.instance);

    let sent = world.sent(player);
    let heals: Vec<u32> = sent
        .iter()
        .filter_map(|message| match message {
            FromServer::ActorControlSelf(ActorControlCategory::HotDot {
                status_id: 0,
                amount,
                source_actor_id,
                ..
            }) if *source_actor_id == player => Some(*amount),
            _ => None,
        })
        .collect();
    assert_eq!(heals.len(), 1, "one tick for both HoTs");
    assert!(
        (285..=315).contains(&heals[0]),
        "100 and 200, ±5 % each: {}",
        heals[0]
    );
    assert!(sent.iter().any(|message| matches!(
        message,
        FromServer::ActorControlSelf(ActorControlCategory::FloatingNumberVFX {
            unk1: 0,
            kind: 11,
            amount: 550,
            object_id,
        }) if *object_id == player
    )));
}

/// Cape Westwind (InstanceContent 5060; Bob's Chronofoil capture 667a68c5): its boss's health stopped at 1 twice,
/// 380 to 1 and 525 to 1 under the player's hits, and he went on to the next part of the fight; only in the last
/// part did he fall. `director:set_health_floor` holds an NPC there (`Instance::health_floors`), damage over time
/// included.
#[test]
fn a_director_s_floor_holds_an_npc_s_health() {
    use crate::server::periodic::{add_status_tick, periodic_tick};

    let mut world = TestWorld::new();
    world.player(PLAYER, [0.0, 0.0, 0.0]);
    let boss = world.enemy(0x4000_0002, [2.0, 0.0, 0.0], 380);
    world.instance.health_floors.insert(boss, 1);
    if let Some(actor) = world.instance.find_actor_mut(boss) {
        actor
            .status_effects_mut()
            .unwrap()
            .add(18, 0, 0.0, ObjectId::default());
    }
    add_status_tick(&mut world.instance, boss, 18, 5000);
    let tick = |world: &mut TestWorld| {
        for effect in &mut world.instance.periodic_effects {
            effect.next_tick = std::time::Instant::now() - Duration::from_millis(1);
        }
        periodic_tick(world.network.clone(), &mut world.instance);
        world
            .instance
            .find_actor(boss)
            .map(|actor| actor.get_common_spawn().health_points)
    };
    assert_eq!(tick(&mut world), Some(1));
    assert_eq!(tick(&mut world), Some(1));

    // The last part: no floor, and he falls.
    world.instance.health_floors.remove(&boss);
    assert_eq!(tick(&mut world).unwrap_or(0), 0);
}

/// The Howling Eye (Hard)'s two sisters went at 1 HP, not by dying: untargetable, faded and gone, with the statuses they
/// were to Garuda (Bob's Chronofoil capture f7428381 of 2026-12-30.) A director is told as one it holds at a floor
/// comes down to it (`onHealthFloor`), once, and again if it sets the floor again.
#[test]
fn a_director_hears_of_an_npc_at_its_health_floor() {
    use crate::server::director::{DirectorData, tell_health_floors};

    let mut world = TestWorld::new();
    let sister = world.enemy(0x4000_0002, [2.0, 0.0, 0.0], 9786);
    let director = DirectorData::default();
    director
        .lua
        .0
        .load("told = {} function onHealthFloor(d, layout, actor) table.insert(told, actor) end")
        .exec()
        .unwrap();
    world.instance.directors.push(director);
    world.instance.health_floors.insert(sister, 1);
    let told = |world: &mut TestWorld| {
        tell_health_floors(&mut world.instance);
        world.instance.directors[0]
            .lua
            .0
            .load("return told")
            .eval::<Vec<u32>>()
            .unwrap()
    };
    assert!(told(&mut world).is_empty());
    if let Some(actor) = world.instance.find_actor_mut(sister) {
        actor.get_common_spawn_mut().health_points = 1;
    }
    assert_eq!(told(&mut world), vec![sister.0]);
    assert_eq!(told(&mut world), vec![sister.0]);
}

/// The Navel (Hard) with two (Bob's Chronofoil capture 1fe61bf6 of 2026-12-30): his Paladin in a granite gaol, Titan turned
/// to the Sage and his Tumults hit the Sage alone; both in one, he swung at no one for 19 s, and only the gaols' own
/// Granite Sepulchre (1477) reached them.
#[test]
fn one_in_a_granite_gaol_is_left_be() {
    use crate::StatusEffects;
    use crate::server::{modifiers, npc_behavior::most_hated};
    use std::collections::{HashMap, HashSet};

    let mut statuses = StatusEffects::default();
    assert!(!modifiers::passes_by(&statuses, 1361));
    statuses.add(modifiers::GRANITE_GAOL, 0, 0.0, ObjectId::default());
    assert!(modifiers::passes_by(&statuses, 1361));
    assert!(!modifiers::passes_by(&statuses, 1477));

    let (paladin, sage) = (ObjectId(1), ObjectId(2));
    let enmity = HashMap::from([(paladin, 100), (sage, 20)]);
    let hated = |gaoled: &[ObjectId]| {
        let gaoled: HashSet<ObjectId> = gaoled.iter().copied().collect();
        most_hated(&enmity, &gaoled, Some(paladin))
    };
    assert_eq!(hated(&[]), Some(paladin));
    assert_eq!(hated(&[paladin]), Some(sage));
    assert_eq!(hated(&[sage]), Some(paladin));
    assert_eq!(hated(&[paladin, sage]), Some(paladin));
}

/// Her green tether's Rehabilitation (279) gave Garuda 2408 to 2604 every 3 s from no one (ActorControl 1540; the same
/// capture): a director's status with less than nothing a tick heals, and no higher than whole.
#[test]
fn a_directors_status_can_heal() {
    use crate::server::periodic::{add_status_tick, periodic_tick};

    let mut world = TestWorld::new();
    world.player(PLAYER, [0.0, 0.0, 0.0]);
    let garuda = world.enemy(0x4000_0001, [2.0, 0.0, 0.0], 231_819);
    if let Some(actor) = world.instance.find_actor_mut(garuda) {
        actor
            .status_effects_mut()
            .unwrap()
            .add(279, 0, 0.0, ObjectId::default());
        actor.get_common_spawn_mut().health_points = 100_000;
    }
    add_status_tick(&mut world.instance, garuda, 279, -2510);
    for effect in &mut world.instance.periodic_effects {
        effect.next_tick = std::time::Instant::now() - Duration::from_millis(1);
    }
    periodic_tick(world.network.clone(), &mut world.instance);
    let now = world
        .instance
        .find_actor(garuda)
        .unwrap()
        .get_common_spawn()
        .health_points;
    assert!((102_300..=102_700).contains(&now), "{now}");
}

/// Heart of the Forest (quest battle 76; Bob's Chronofoil capture 667a68c5, three runs): the one who prays loses
/// health every 3 s under status 324, ActorControl 1541 `[0, 1763-1940, 0xE0000000, 0xFFFFFFFF]`, from the director's
/// own status (`director:gain_effect`'s tick), and no longer once the status is off.
#[test]
fn a_director_s_status_ticks_from_no_one() {
    use crate::server::periodic::{add_status_tick, periodic_tick};

    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let prayer = world.enemy(0x4000_0001, [2.0, 0.0, 0.0], 50688);
    if let Some(actor) = world.instance.find_actor_mut(prayer) {
        actor
            .status_effects_mut()
            .unwrap()
            .add(324, 0, 0.0, ObjectId::default());
    }
    add_status_tick(&mut world.instance, prayer, 324, 1850);
    let due = |world: &mut TestWorld| {
        for effect in &mut world.instance.periodic_effects {
            effect.next_tick = std::time::Instant::now() - Duration::from_millis(1);
        }
    };
    due(&mut world);
    periodic_tick(world.network.clone(), &mut world.instance);
    let left = world
        .instance
        .find_actor(prayer)
        .unwrap()
        .get_common_spawn()
        .health_points;
    assert!((50688 - 1943..=50688 - 1757).contains(&left), "{left}");
    assert!(world.sent(player).iter().any(|message| matches!(
        message,
        FromServer::ActorControl(
            from,
            ActorControlCategory::DamageFlyingText {
                unk1: 0,
                amount: 1757..=1943,
                source_actor_id,
                unk4: u32::MAX,
            },
        ) if *from == prayer && *source_actor_id == ObjectId::default()
    )));

    // The status off (a new wave's larger tick is given with it again): nothing more of the old one.
    if let Some(actor) = world.instance.find_actor_mut(prayer) {
        actor.status_effects_mut().unwrap().remove(324);
    }
    due(&mut world);
    periodic_tick(world.network.clone(), &mut world.instance);
    assert!(world.instance.periodic_effects.is_empty());
    assert_eq!(
        world
            .instance
            .find_actor(prayer)
            .unwrap()
            .get_common_spawn()
            .health_points,
        left
    );
}

/// Bob, on the known issues: barriers (Galvanize...) took no damage, and retail's EffectResult tells what's left of a
/// target's barriers as a share of their maximum HP (7,270 results in Bob's Chronofoil captures.) A barrier takes the
/// damage first, one used up loses its status, and the share is what's left.
#[test]
fn a_barrier_takes_the_damage_first() {
    use crate::server::barrier::{absorb_and_break, grant, share};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    if let Some(actor) = world.instance.find_actor_mut(player) {
        actor
            .status_effects_mut()
            .unwrap()
            .add(297, 0, 30.0, player);
    }
    // 250 of their 1000 HP.
    grant(&mut world.instance, player, 297, 250);
    assert_eq!(share(&mut world.instance, player), 25);
    assert_eq!(
        absorb_and_break(
            world.network.clone(),
            &mut world.instance,
            player,
            100,
            kawari::ipc::zone::DamageType::Magic
        ),
        0
    );
    assert_eq!(share(&mut world.instance, player), 15);
    // The rest of it, and 50 through; Galvanize is gone.
    assert_eq!(
        absorb_and_break(
            world.network.clone(),
            &mut world.instance,
            player,
            200,
            kawari::ipc::zone::DamageType::Magic
        ),
        50
    );
    assert_eq!(share(&mut world.instance, player), 0);
    let gone = world
        .instance
        .find_actor(player)
        .and_then(|actor| actor.status_effects())
        .is_some_and(|effects| effects.get(297).is_none());
    assert!(gone);
    // A barrier whose status has gone holds nothing.
    grant(&mut world.instance, player, 297, 500);
    assert_eq!(
        absorb_and_break(
            world.network.clone(),
            &mut world.instance,
            player,
            100,
            kawari::ipc::zone::DamageType::Magic
        ),
        100
    );
}

/// Bob, on the known issues: a won quest battle's last DirectorVars, as its closing scene ends, is sequence 0xFE with
/// the last data byte's 0x80 set (every one of 32 won runs of 27 battles in Bob's Chronofoil captures; a lost one's 0xFE
/// has it clear.) Kawari left the sequence the script had set (Into a Copper Hell's 5.)
#[test]
fn a_won_quest_battle_ends_as_retail_s() {
    let (mut sequence, mut data) = (5, [0u8; 10]);
    won(&mut sequence, &mut data);
    assert_eq!(sequence, 0xFE);
    assert_eq!(data, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80]);
}

/// Known issues, Into a Copper Hell: retail's pugilist (BNpcBase 960) said line 1351 with its first Snap Punch (56)
/// and 1352 with its second, an ActorControl 73 from it in the same instant as the ActionEffect, and nothing with the
/// rest (seven runs in Bob's Chronofoil captures); Kawari never sent one. Its shipped timeline says so.
#[test]
fn an_npc_shouts_with_its_actions_as_retail_s_did() {
    use crate::server::action::npc_shout;
    let timeline: kawari::common::Timeline = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../resources/timelines/IntoACopperHellPugilist_960.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let mut world = TestWorld::new();
    world.player(PLAYER, [0.0, 0.0, 0.0]);
    let pugilist = world.enemy(ENEMY, [5.0, 0.0, 5.0], 1844);
    if let Some(NetworkedActor::Npc { timeline: own, .. }) = world.instance.find_actor_mut(pugilist)
    {
        *own = timeline;
    }
    let said: Vec<_> = (0..4)
        .map(|_| npc_shout(&mut world.instance, pugilist, 56))
        .collect();
    assert_eq!(said, [Some(1351), Some(1352), None, None]);
    // Its other actions say nothing.
    assert_eq!(npc_shout(&mut world.instance, pugilist, 53), None);
}

/// Bob, 2026-11-21: "enemies and allies don't always follow the policy of facing the target of their attack unless
/// their doing AOE's". A single-target action goes out turned to its target, whichever way its user faced, and an NPC
/// or party bot stays turned to it.
#[test]
fn an_attack_faces_its_target() {
    use crate::server::action::facing_towards;
    use std::f32::consts::{FRAC_PI_2, PI};
    let at = glam::Vec3A::new(10.0, 0.0, 10.0);
    assert_eq!(
        facing_towards(at, glam::Vec3A::new(10.0, 0.0, 15.0)),
        Some(0.0)
    );
    assert_eq!(
        facing_towards(at, glam::Vec3A::new(15.0, 2.0, 10.0)),
        Some(FRAC_PI_2)
    );
    assert_eq!(
        facing_towards(at, glam::Vec3A::new(5.0, 0.0, 10.0)),
        Some(-FRAC_PI_2)
    );
    assert!(
        (facing_towards(at, glam::Vec3A::new(10.0, 0.0, 5.0))
            .unwrap()
            .abs()
            - PI)
            .abs()
            < 1e-6
    );
    // On the same spot (height aside): no way to face.
    assert_eq!(facing_towards(at, glam::Vec3A::new(10.0, 3.0, 10.0)), None);
}

/// Known issues, Brayflox's Longstop and others: retail's duty director set its event 0x40000007 `[0, 1]` 300 s and
/// `[1, 1]` 900 s after DutyCommence in every run that lasted that long (65 and 20 in Bob's Chronofoil captures); Kawari
/// never sent either. Each goes once.
#[test]
fn a_duty_s_time_flags_come_when_retail_s_did() {
    use std::time::Duration;
    assert!(duty_flags_due(Duration::from_secs(299), 0).is_empty());
    assert_eq!(duty_flags_due(Duration::from_secs(300), 0), [0]);
    assert!(duty_flags_due(Duration::from_secs(600), 0b01).is_empty());
    assert_eq!(duty_flags_due(Duration::from_secs(900), 0b01), [1]);
    // An unrestricted party's second was set as it began.
    assert_eq!(duty_flags_due(Duration::from_secs(300), 0b10), [0]);
    assert!(duty_flags_due(Duration::from_secs(1000), 0b11).is_empty());
}

/// Known issues, coffers: retail sent an opened coffer's SpawnTreasure again to someone coming back into range while
/// its items were rolled for, with the time left and its items (41 in Bob's Chronofoil captures), and deleted it 1 s
/// after it faded; Kawari's came back closed, even after fading.
#[test]
fn an_opened_coffer_comes_back_opened() {
    use crate::server::{ClientState, loot::show_opened, network::NetworkState};
    use kawari::ipc::zone::SpawnTreasure;
    use std::time::Instant;
    let mut world = TestWorld::new();
    let coffer = ObjectId(0x4000_e2a7);
    world
        .instance
        .insert_treasure(coffer, SpawnTreasure::default());
    let opened = Instant::now() - Duration::from_secs(75);
    show_opened(&mut world.instance, coffer, &[3034], opened);
    let actor = world.instance.find_actor(coffer).unwrap();
    let Some(FromServer::TreasureSpawn(spawn)) =
        NetworkState::spawn_existing_actor_message(&mut ClientState::default(), coffer, actor)
    else {
        panic!("no SpawnTreasure");
    };
    // Retail's, 74.8 s after it opened: 225.2 left of 300.
    assert!((spawn.countdown_time - 225.0).abs() < 1.0);
    assert_eq!(
        (spawn.countdown_start_time, spawn.claim_time),
        (300.0, 300.0)
    );
    assert_eq!(spawn.item_count, 1);
    assert_eq!(spawn.lootable_item_ids[..2], [3034, 0]);
}

/// Bundle 20261111-125206, "Garudo attacks the pillar that's not right": an NPC that can't be targeted (the Howling
/// Eye's monoliths, display flags 0x40208) is never noticed by an enemy; retail's Garuda chose a player or a Duty
/// Support member every time. One a director made untargetable isn't either.
#[test]
fn an_untargetable_npc_is_never_noticed() {
    let mut world = TestWorld::new();
    world.player(PLAYER, [0.0, 0.0, 0.0]);
    let monolith = world.enemy(ENEMY, [5.0, 0.0, 5.0], 7800);
    let other = world.enemy(ENEMY + 1, [6.0, 0.0, 6.0], 7800);
    let hidden = world.enemy(ENEMY + 2, [7.0, 0.0, 7.0], 7800);
    if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(monolith) {
        spawn.common.display_flags = kawari::ipc::zone::DisplayFlag::from_bits_retain(0x40208);
    }
    world.instance.untargetable_npcs.insert(hidden);
    let unseen = unnoticed(&world.instance);
    assert!(unseen.contains(&monolith) && unseen.contains(&hidden));
    assert!(!unseen.contains(&other));
}

/// Bob's test of Cape Westwind, 2026-11-18: his Holy killed five of the boss's twelve helpers (44 HP, held by the
/// director where they cast his rows), which retail's area actions never touch. A held NPC spawned without the HOSTILE
/// flag is a director's helper, and one made untargetable is out of reach; a held enemy (the four before they're let
/// go) and any other are hit as ever.
#[test]
fn a_players_area_action_leaves_a_directors_helper_alone() {
    use crate::server::action::beyond_area_actions;
    use kawari::ipc::zone::CharacterDataFlag;
    let mut world = TestWorld::new();
    world.player(PLAYER, [0.0, 0.0, 0.0]);
    let helper = world.enemy(ENEMY, [2.0, 0.0, 2.0], 44);
    let held = world.enemy(ENEMY + 1, [3.0, 0.0, 3.0], 2501);
    let hidden = world.enemy(ENEMY + 2, [4.0, 0.0, 4.0], 24609);
    let passive = world.enemy(ENEMY + 3, [5.0, 0.0, 5.0], 300);
    for (id, flags) in [(helper, 1), (held, 3), (hidden, 3), (passive, 1)] {
        if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(id) {
            spawn.character_data_flags = CharacterDataFlag::from_bits_retain(flags);
        }
    }
    world.instance.held_npcs.insert(helper);
    world.instance.held_npcs.insert(held);
    world.instance.untargetable_npcs.insert(hidden);
    let beyond =
        |id| beyond_area_actions(&world.instance, id, world.instance.find_actor(id).unwrap());
    assert!(beyond(helper));
    assert!(beyond(hidden));
    assert!(!beyond(held));
    assert!(!beyond(passive));
}

/// Bob's run of 2026-11-24 in the Praetorium: his tank bot attacked one of the launchers (BNpcBase 6358, battalion 4 as
/// the enemies, no HOSTILE flag) and everyone's areas caught it till it died; retail's ten took no hit in five runs.
/// A zone's launcher is beyond the players' area actions and no bot's foe; an enemy beside it is hit as ever.
#[test]
fn nobody_fights_a_launcher() {
    use crate::server::action::beyond_area_actions;
    use crate::server::launcher::is_launcher;
    let mut world = TestWorld::new();
    world.instance.zone.id = 1044;
    world.player(PLAYER, [0.0, 0.0, 0.0]);
    let launcher = world.enemy(ENEMY, [2.0, 0.0, 2.0], 2589);
    let enemy = world.enemy(ENEMY + 1, [3.0, 0.0, 3.0], 6472);
    for (id, layout) in [(launcher, 9082875), (enemy, 9081969)] {
        if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(id) {
            spawn.common.layout_id = layout;
        }
    }
    {
        let instance = &world.instance;
        let actor = |id| instance.find_actor(id).unwrap();
        assert!(is_launcher(instance, actor(launcher)));
        assert!(!is_launcher(instance, actor(enemy)));
        assert!(beyond_area_actions(instance, launcher, actor(launcher)));
        assert!(!beyond_area_actions(instance, enemy, actor(enemy)));
    }
    // Another zone's NPC of that layout is no launcher.
    world.instance.zone.id = 1043;
    let instance = &world.instance;
    assert!(!is_launcher(
        instance,
        instance.find_actor(launcher).unwrap()
    ));
}

/// Cape Westwind's boss with his shield up (statuses 680 and 2195 after his 28866; `director:guard_front`): retail's
/// blocked the hit from straight in front for nothing and let the ones from 46° off and more through (Bob's and
/// Connor's Chronofoil captures, four runs). Kawari's took every hit, and the counter that answers one never came.
#[test]
fn a_guard_takes_a_hit_from_in_front() {
    use crate::server::action::{BLOCKED_FOR_NOTHING, guards_against, shown_to_a_guard};
    use kawari::ipc::zone::{TargetEffect, TargetEffectKind};
    let mut world = TestWorld::new();
    // He faces +Z (rotation 0); one player stands in front of him, one 50 degrees off, one behind.
    let front = world.player(PLAYER, [0.5, 0.0, 5.0]);
    let side = world.player(
        PLAYER + 1,
        [
            50f32.to_radians().sin() * 5.0,
            0.0,
            50f32.to_radians().cos() * 5.0,
        ],
    );
    let behind = world.player(PLAYER + 2, [0.0, 0.0, -5.0]);
    let boss = world.enemy(ENEMY, [0.0, 0.0, 0.0], 24609);
    if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(boss) {
        spawn.common.rotation = 0.0;
    }
    // No guard: nothing is blocked.
    assert!(!guards_against(&world.instance, boss, front));
    world.instance.front_guards.insert(boss, 45f32.to_radians());
    assert!(guards_against(&world.instance, boss, front));
    assert!(!guards_against(&world.instance, boss, side));
    assert!(!guards_against(&world.instance, boss, behind));
    // What the blocked hit shows: retail's eight bytes in the damage's place, the combo kept, no status.
    let combo = TargetEffect(TargetEffectKind::ExecuteCombo {
        sequence: 0,
        unk2: 0,
        unk3: 0,
        unk4: 0,
        unk5: 128,
        action_id: 25811,
    });
    let stun = TargetEffect(TargetEffectKind::GainEffect {
        unk1: 0,
        unk2: 0,
        param: 0,
        unk3: 0,
        effect_id: 2,
        duration: 4.0,
    });
    let hit = TargetEffect(TargetEffectKind::Damage {
        damage_kind: Default::default(),
        damage_type: kawari::ipc::zone::DamageType::Magic,
        damage_element: kawari::ipc::zone::DamageElement::Unaspected,
        bonus_percent: 0,
        unk3: 0,
        unk4: 0,
        amount: 442,
    });
    let shown = shown_to_a_guard(&[hit, stun, combo]);
    assert_eq!(shown.len(), 2);
    assert!(matches!(
        shown[0].0,
        TargetEffectKind::Block { amount: 0, .. }
    ));
    let mut bytes = std::io::Cursor::new(Vec::new());
    binrw::BinWrite::write_le(&TargetEffect(BLOCKED_FOR_NOTHING), &mut bytes).unwrap();
    assert_eq!(bytes.into_inner(), [0x06, 0, 0, 0x9C, 0, 0, 0, 0]);
}

/// Bob's test of Cape Westwind, 2026-11-18 ("the timing of the AOE damage isn't exactly right"): retail's boss stood
/// through the animation lock of each action he cast on himself (never moving sooner in four runs), Kawari's walked
/// off as it landed. The lock keeps it where it stands; a short one doesn't, and a director's longer hold stays.
/// (Only a cast on itself asks: `action.rs` where the effect goes out.)
#[test]
fn an_npc_stands_through_its_actions_lock() {
    use crate::server::action::stand_through_lock;
    let mut world = TestWorld::new();
    world.player(PLAYER, [0.0, 0.0, 0.0]);
    let boss = world.enemy(ENEMY, [2.0, 0.0, 2.0], 24609);
    let now = std::time::Instant::now();
    stand_through_lock(&mut world.instance, boss, 0.1, now);
    assert!(!world.instance.rooted_npcs.contains_key(&boss));
    stand_through_lock(&mut world.instance, boss, 3.1, now);
    assert_eq!(
        world.instance.rooted_npcs[&boss],
        now + std::time::Duration::from_secs_f32(3.1)
    );
    // A shorter one after it doesn't let him go sooner, nor does any lock end a director's hold.
    stand_through_lock(&mut world.instance, boss, 2.1, now);
    assert_eq!(
        world.instance.rooted_npcs[&boss],
        now + std::time::Duration::from_secs_f32(3.1)
    );
    let held = now + std::time::Duration::from_secs(3600);
    world.instance.rooted_npcs.insert(boss, held);
    stand_through_lock(&mut world.instance, boss, 5.1, now);
    assert_eq!(world.instance.rooted_npcs[&boss], held);
}

/// Bob's test of Cape Westwind, 2026-11-18 ("Imperial adds ... didn't attack for awhile"): his Holy gave the four its
/// Stun in full every 2.5 s, 273 s to 307 s into the server's capture, where retail's four showed "no effect" every
/// time. What the action's packet shows is what the enemy took: the status, the status for less, or effect 55 with
/// the status's ID; a party member's is never touched.
#[test]
fn an_enemy_takes_a_stun_as_retails_did() {
    use crate::server::action::status_as_taken;
    use kawari::ipc::zone::{TargetEffect, TargetEffectKind};
    let mut world = TestWorld::new();
    world.player(PLAYER, [0.0, 0.0, 0.0]);
    let add = world.enemy(ENEMY, [2.0, 0.0, 2.0], 2501);
    let other = world.enemy(ENEMY + 1, [3.0, 0.0, 3.0], 2501);
    for (id, base) in [(add, 14582), (other, 1)] {
        if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(id) {
            spawn.common.base_id = base;
        }
    }
    let stun = TargetEffect(TargetEffectKind::GainEffect {
        unk1: 0,
        unk2: 0,
        param: 0,
        unk3: 0,
        effect_id: 2,
        duration: 4.0,
    });
    assert!(matches!(
        status_as_taken(&mut world.instance, add, stun).0,
        TargetEffectKind::StatusNoEffect { effect_id: 2, .. }
    ));
    assert!(matches!(
        status_as_taken(&mut world.instance, other, stun).0,
        TargetEffectKind::GainEffect { effect_id: 2, duration, .. } if duration == 4.0
    ));
    // The player's own (an enemy's Stun on them) is as it was.
    assert!(matches!(
        status_as_taken(&mut world.instance, ObjectId(PLAYER), stun).0,
        TargetEffectKind::GainEffect { duration, .. } if duration == 4.0
    ));
    // And the "no effect" goes out as retail's eight bytes did.
    let refused = TargetEffect(TargetEffectKind::StatusNoEffect {
        unk: [0; 5],
        effect_id: 2,
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    binrw::BinWrite::write_le(&refused, &mut bytes).unwrap();
    assert_eq!(bytes.into_inner(), [0x37, 0, 0, 0, 0, 0, 0x02, 0]);
}

/// Bob's bundle 20261112-195353 (Notorious Biggs): retail's boss left the fighter it fought, walked 3.4-4.1 s to
/// whoever its 1068 was for and cast it from 9.1-10.5 yalms (four runs); Kawari's cast it on the fighter wherever
/// everyone was. An action out of reach waits for the walk, comes once within reach, and is given up when its target
/// is gone or after `PENDING_ACTION_PATIENCE`.
#[test]
fn an_npc_walks_into_reach_before_its_action() {
    use crate::server::npc_behavior::{PendingAction, pending_action_ready};
    use kawari::common::{TimepointData, TimepointFacing, TimepointTarget};
    use std::collections::HashMap;
    use std::time::{Duration, Instant};
    let timeline: kawari::common::Timeline = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../resources/timelines/QB62Boss_1652.json"
        ))
        .unwrap(),
    )
    .unwrap();
    // The shipped boss walks for its 1068, on anyone but the one it fights.
    let data = timeline
        .timepoints
        .iter()
        .map(|point| point.data.clone())
        .find(|data| {
            matches!(
                data,
                TimepointData::Action {
                    action_id: 1068,
                    ..
                }
            )
        })
        .unwrap();
    assert!(matches!(
        data,
        TimepointData::Action {
            target: TimepointTarget::Other,
            facing: TimepointFacing::Target,
            reach: Some(reach),
            ..
        } if (9.0..=10.5).contains(&reach)
    ));
    let escort = ObjectId(0x4000_0001);
    let pending = |since| {
        Some(PendingAction {
            data: data.clone(),
            on: escort,
            reach: 9.5,
            since,
        })
    };
    let mut positions = HashMap::new();
    // Retail's: the boss by the fighter, the escort 33 yalms off down the slope.
    positions.insert(escort, glam::Vec3A::new(-506.0, 278.4, 192.0));
    let mut waiting = pending(Instant::now());
    let here = glam::Vec3A::new(-501.0, 289.6, 160.4);
    assert!(pending_action_ready(&mut waiting, here, &positions).is_none());
    assert!(waiting.is_some(), "still on its way");
    // Within its reach (retail's stopped 9.3-9.6 yalms off.)
    let there = glam::Vec3A::new(-504.2, 282.5, 184.0);
    let (used, on) = pending_action_ready(&mut waiting, there, &positions).unwrap();
    assert_eq!((used, on), (data.clone(), escort));
    assert!(waiting.is_none());
    // Given up: too long, or the one it's for gone.
    let mut stale = pending(Instant::now() - Duration::from_secs(11));
    assert!(pending_action_ready(&mut stale, here, &positions).is_none());
    assert!(stale.is_none());
    let mut gone = pending(Instant::now());
    assert!(pending_action_ready(&mut gone, here, &HashMap::new()).is_none());
    assert!(gone.is_none());
}

/// Bob's bundle 20261112-195353 (Notorious Biggs): retail's escort stopped 3.0-3.7 yalms from the small enemies and
/// 5.5-5.7 from the big ones (1655, 1657), the fighter and conjurer likewise (four runs); Kawari's `attack_range` is
/// measured to a player-sized target, and its NPCs stood as near a big one. A bigger target is reached from its edge.
#[test]
fn a_big_target_is_reached_from_further_off() {
    use crate::server::npc_behavior::reach_for_size;
    // A player, an NPC of unknown size, or one no bigger than a player: its range as it is.
    assert_eq!(reach_for_size(3.5, None), 3.5);
    assert_eq!(reach_for_size(3.5, Some(0.4)), 3.5);
    // Two yalms more of hitbox than a player's: two yalms further off, where retail's escort stood.
    let big = reach_for_size(3.5, Some(2.5));
    assert!((5.4..=5.7).contains(&big), "{big}");
}

/// Bob's bundle 20261112-223259 (blank entries in the journal): `mark_quest_completed(464)` (26 quest scripts mark
/// another done by its number) marked quest 0 instead, so the journal showed a quest with no name and 464, 708, 717,
/// 718 and the rest stayed unfinished. A number is kept as it is, and a character hit by it is put right at login.
#[test]
fn a_quest_marked_done_by_its_number_is_that_quest() {
    use crate::common::adjust_quest_id;
    use crate::zone_connection::quest::repair_quests_marked_as_zero;
    use kawari::constants::COMPLETED_QUEST_BITMASK_SIZE;
    assert_eq!(adjust_quest_id(464), 464);
    assert_eq!(adjust_quest_id(65536 + 464), 464);
    assert_eq!(adjust_quest_id(65536), 0);

    // Bob's character: Close to Home (3856) and its successors done, 0 marked by the bug, 708 never.
    let mut completed = crate::bitmask::QuestBitmask::<COMPLETED_QUEST_BITMASK_SIZE>::default();
    for quest in [0, 3856, 3857, 3858, 709] {
        completed.set(quest);
    }
    assert!(repair_quests_marked_as_zero(&mut completed));
    assert!(!completed.contains(0));
    for quest in [708, 717, 718] {
        assert!(completed.contains(quest), "{quest}");
    }
    // Not the ones whose quest isn't done.
    assert!(!completed.contains(733));
    // Nothing to do the second time.
    assert!(!repair_quests_marked_as_zero(&mut completed));
}

/// Bob's mark of 2026-12-02 in the Waking Sands ("waking sands is on the wrong layer phase", no quest open): the
/// server sent layer filter 92223, The Ultimate Weapon's (4522) from sequence 7, though he had finished it. 92224
/// waits for 524, which retail finishes with 4522; his character finished 4522 before the script did that
/// (2026-11-29), so it never had 524. The pair is in `quests_finished_with.json` now and a character is caught up
/// with that table at login.
#[test]
fn a_character_from_before_a_quest_pair_was_known_gets_it_at_login() {
    use crate::layer_filters::filter_key;
    use crate::zone_connection::quest::{catch_up_finished_with, finished_with};
    use kawari::constants::COMPLETED_QUEST_BITMASK_SIZE;
    const WAKING_SANDS: u16 = 212;

    // His character's main scenario as the harness gave it: through 4522, with 1036 (4521's pair) but not 524.
    let mut completed = crate::bitmask::QuestBitmask::<COMPLETED_QUEST_BITMASK_SIZE>::default();
    for quest in [
        245, 517, 518, 519, 520, 521, 522, 876, 1036, 1037, 4521, 4522,
    ] {
        completed.set(quest);
    }
    let key = |completed: &crate::bitmask::QuestBitmask<COMPLETED_QUEST_BITMASK_SIZE>| {
        filter_key(WAKING_SANDS, |quest, _, _| completed.contains(quest))
    };
    assert_eq!(key(&completed), 92223);

    let marked = catch_up_finished_with(&mut completed);
    assert!(marked.contains(&524), "{marked:?}");
    assert!(completed.contains(524));
    // Retail's key once 524 is done (ActorSetPos after its FinishQuest; ZoneInit at later visits, capture 9a97b234.)
    assert_eq!(key(&completed), 92224);
    // Only the pairs of quests that are done: 3871 isn't, so 1003 stays.
    assert_eq!(finished_with(3871), vec![1003]);
    assert!(!completed.contains(1003));
    // Nothing the second time.
    assert!(catch_up_finished_with(&mut completed).is_empty());
}

/// Bob's mark of 2026-12-10 in The Whorleater (Hard) (server capture zone-1796928844, "this fight is well and
/// thuroughly broken like nothing before"): kawari-navimesh panicked on the barge (no list.pcb), the instance had no
/// navmesh, and `npc_behavior` did nothing without one: from the pull Leviathan cast nothing and the seven bots stood
/// where they'd walked. A duty's NPCs act without a navmesh (paths straight there: `Navmesh::find_path`); the open
/// world's stand still as before.
#[test]
fn a_duty_fights_on_without_a_navmesh() {
    use crate::server::npc_behavior::runs_without_navmesh;
    const THE_WHORLEATER_HARD: u16 = 72;
    assert!(runs_without_navmesh(THE_WHORLEATER_HARD));
    assert!(!runs_without_navmesh(0));
}

/// Bob's mark of 2026-12-10 (server capture zone-1796920177, no quest open after All Due Respect, 3882): "Minfilia is
/// suppose to provide the quest the sea rises but this minfilia is not the right one, and Yugiri, Kasasagi, and Kikyo
/// are all still here". Retail finishes 1353, 1354 and 1355 with 3882 (captures b38956c9, f2d61844, 61c4da16) and the
/// Rising Stones' key 98267 is given once 1355 is done; the pair wasn't in `quests_finished_with.json`, so the key
/// stayed at 98265 (3882's last step).
#[test]
fn the_rising_stones_move_on_once_all_due_respect_is_done() {
    use crate::layer_filters::filter_key;
    use crate::zone_connection::quest::{catch_up_finished_with, finished_with};
    use kawari::constants::COMPLETED_QUEST_BITMASK_SIZE;
    const RISING_STONES: u16 = 351;

    assert_eq!(finished_with(3882), vec![1353, 1354, 1355]);
    // The other steps between the Rising Stones' first visit and The Sea Rises (1356), from the same captures.
    assert_eq!(finished_with(3879), vec![1345]);
    assert_eq!(finished_with(3880), vec![1348]);
    assert_eq!(finished_with(3881), vec![1349, 1350, 1351]);
    assert_eq!(finished_with(1356), vec![1357]);
    // Shock and Awe and Reap the Whirlwind, in Connor's af05916c and Bob's three captures of 2026-12-14 alike.
    assert_eq!(finished_with(3883), vec![1444]);
    assert_eq!(finished_with(3884), vec![1445]);
    // Guardian of Eorzea, his capture 440a1109 of 2026-12-15.
    assert_eq!(finished_with(1456), vec![1454, 1455]);

    // His character as the mark left it: 3878 to 3882 done, nothing open.
    let mut completed = crate::bitmask::QuestBitmask::<COMPLETED_QUEST_BITMASK_SIZE>::default();
    for quest in [1193, 1346, 1347, 1352, 3878, 3879, 3880, 3881, 3882] {
        completed.set(quest);
    }
    let key = |completed: &crate::bitmask::QuestBitmask<COMPLETED_QUEST_BITMASK_SIZE>| {
        filter_key(RISING_STONES, |quest, _, _| completed.contains(quest))
    };
    assert_eq!(key(&completed), 98265);
    let marked = catch_up_finished_with(&mut completed);
    for quest in [1345, 1348, 1349, 1350, 1351, 1353, 1354, 1355] {
        assert!(marked.contains(&quest), "{quest} in {marked:?}");
    }
    // Retail's key after 3882's FinishQuest (ActorSetPos, the three captures.)
    assert_eq!(key(&completed), 98267);
}

/// Bob's mark of 2026-12-10, the login after the fix above ("I had to reset the solar to fix it", server capture
/// zone-1796925766): the login ZoneInit still carried 98265, because its key was picked before `send_quest_information`
/// caught the completed quests up; the QuestCompleteList right after it had 1355, and only the ActorSetPos at the
/// Solar's door (warp 71) carried 98267. There's no zone connection to log in with in the tests, so this reads
/// `change_zone`: the catch-up has to come before the ZoneInit's key.
#[test]
fn the_login_zone_init_picks_its_layer_key_after_the_quests_are_caught_up() {
    let source = include_str!("../zone_connection/zone.rs");
    let catch_up = source
        .find("self.bring_completed_quests_up_to_date()")
        .expect("change_zone catches the completed quests up");
    let key = source
        .find("transition_territory_filter_key: self.layer_filter_key(new_zone_id)")
        .expect("the ZoneInit's key");
    assert!(
        catch_up < key,
        "the ZoneInit's key is picked before the catch-up"
    );
    let quest = include_str!("../zone_connection/quest.rs");
    let body = &quest[quest
        .find("pub fn bring_completed_quests_up_to_date")
        .unwrap()..];
    let body = &body[..body.find("\n    }").unwrap()];
    assert!(
        body.contains("catch_up_finished_with") && body.contains("repair_quests_marked_as_zero")
    );
}

/// Bob's report and bundle of 2026-11-13: with Drowning Out the Voices (1001) and Acting the Part (1002) both underway,
/// 1001 stayed on the Main Scenario Guide once done. Fool Me Twice (1004) after it also waits on Dressed for Conquest
/// (3871, after 1002), so nothing was available after 1001 and no guide was sent. Retail (Bob's Chronofoil capture
/// da424662) sent 1001 as completed last and 1002 as next.
#[test]
fn a_split_main_scenario_moves_on_to_its_other_branch() {
    use crate::scenario_guide::{GuideQuest, scenario_guide_step};
    use std::collections::HashSet;
    let quest = |id: u32, previous: &[u32], sort: u16| GuideQuest {
        id,
        previous: previous.to_vec(),
        order: (0, sort),
        ..Default::default()
    };
    let quests = [
        quest(986, &[984], 1),
        quest(1001, &[986], 2),
        quest(1002, &[986], 3),
        quest(3871, &[1002], 4),
        quest(1004, &[1001, 3871], 5),
    ];
    // 1002 accepted, not done: still available as far as the guide goes (accepting changes nothing on retail).
    let done = |id: u32| [984, 986, 1001].contains(&id);
    let available: HashSet<u32> = [1002].into();
    assert_eq!(
        scenario_guide_step(&quests, done, &available),
        Some((1001, vec![1002]))
    );
}

/// Bob's bundle 20261114-024122: he left Cid's workshop before accepting Every Little Thing She Does Is Magitek (1005),
/// and Slafborn's "go back in?" did nothing: the transcribed script answered him only in sequence 3, where Connor's
/// capture saw it. The client asks the same question (scenes 2, 4, 51) before the quest is accepted, in sequence 1 and
/// in 255; `quest_travel.json` gives each its scene and retail's ride, which Travel.lua answers.
#[test]
fn slafborn_takes_you_back_in_before_the_quest_is_accepted() {
    let entries = crate::quest_travel::entries(1005).expect("1005 has its rides");
    let slafborn = entries
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["actor"] == 1006530)
        .expect("Slafborn's");
    assert_eq!(slafborn["scenes"]["0"], 2, "before it's accepted");
    assert_eq!(slafborn["move"][1], 156, "into Cid's workshop (Mor Dhona)");
}

/// Going over Escape from Castrum Centri's battle against retail's packets (2026-11-14): ActorControl 503 went to
/// the player as each enemy put them on its list, numbered from 0 (the signifer as the battle commenced, the eques
/// 1.15 s after the player's first hit on it, the optio...), before the HaterList that had it; Kawari sent none. The
/// count goes round after 25, and an enemy still on the list isn't told again.
#[test]
fn each_enemy_that_joins_the_list_is_numbered() {
    use kawari::ipc::zone::{Hater, HaterList};
    let list = |actors: &[u32]| HaterList {
        count: actors.len() as u32,
        list: actors
            .iter()
            .map(|actor| Hater {
                actor_id: ObjectId(*actor),
                enmity: 100,
            })
            .collect(),
    };
    let mut next = 0;
    let first = list(&[ENEMY]);
    assert_eq!(
        super::enemy_list_joins(None, &first, &mut next),
        [(0, ObjectId(ENEMY))]
    );
    let second = list(&[ENEMY, ENEMY + 1, ENEMY + 2]);
    assert_eq!(
        super::enemy_list_joins(Some(&first), &second, &mut next),
        [(1, ObjectId(ENEMY + 1)), (2, ObjectId(ENEMY + 2))]
    );
    assert!(super::enemy_list_joins(Some(&second), &second, &mut next).is_empty());
    // One that left and comes back joins again; 25 is followed by 0.
    next = 25;
    assert_eq!(
        super::enemy_list_joins(Some(&list(&[])), &first, &mut next),
        [(25, ObjectId(ENEMY))]
    );
    assert_eq!(next, 0);
    // As it goes out: [503, index, enemy].
    let mut bytes = std::io::Cursor::new(Vec::new());
    binrw::BinWrite::write_le(
        &ActorControlCategory::EnemyListJoin {
            index: 3,
            enemy: ObjectId(0x4001_BF39),
        },
        &mut bytes,
    )
    .unwrap();
    assert_eq!(
        bytes.into_inner()[..12],
        [0xF7, 0x01, 0, 0, 3, 0, 0, 0, 0x39, 0xBF, 0x01, 0x40]
    );
}

/// The same going-over: a player's pet came into view 0.8 s after it was summoned in retail (spawned with display
/// flags 0x40028, then Appear with timeline 142 and SetTargetable; 338 summonings), and Kawari's was simply there.
/// One with no layout ID is brought into view by its actor.
#[test]
fn a_summoned_pet_comes_into_view() {
    use crate::server::director::{PET_APPEAR_TIMELINE, PendingAppearance, update_appearances};
    use kawari::ipc::zone::DisplayFlag;
    use std::time::Instant;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let pet = world.enemy(ENEMY, [1.0, 0.0, 1.0], 500);
    if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(pet) {
        spawn.common.display_flags = DisplayFlag::INVISIBLE | DisplayFlag::UNK2 | DisplayFlag::UNK1;
    }
    world.instance.untargetable_npcs.insert(pet);
    let summoned = Instant::now();
    world.instance.pending_appearances.push(PendingAppearance {
        at: summoned + Duration::from_millis(800),
        layout_id: 0,
        action_timeline: PET_APPEAR_TIMELINE,
        actor: Some(pet),
        fade_in: true,
        targetable: true,
        after_shown: None,
    });
    world.sent(player);
    // Not yet.
    update_appearances(
        &mut world.network.lock(),
        &mut world.instance,
        summoned + Duration::from_millis(500),
    );
    assert!(world.sent(player).is_empty());
    update_appearances(
        &mut world.network.lock(),
        &mut world.instance,
        summoned + Duration::from_millis(800),
    );
    let sent = world.sent(player);
    assert!(sent.iter().any(|message| control_from(message, pet, |c| {
        matches!(
            c,
            ActorControlCategory::Appear {
                fade_in: true,
                action_timeline: 142
            }
        )
    })));
    assert!(sent.iter().any(|message| control_from(message, pet, |c| {
        matches!(c, ActorControlCategory::SetTargetable { targetable: true })
    })));
    assert!(!world.instance.untargetable_npcs.contains(&pet));
    let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor(pet) else {
        panic!("the pet is there");
    };
    assert!(spawn.common.display_flags.is_empty());
}

/// Bob's mark of 2026-11-15, in Escape from Castrum Centri's battle: "the magitek vanguard h-1 should be invulnerable
/// untill the requisite magitek field generator is destroyed". The hits on it did show "Invincible", but Thunder
/// (144) still left its damage over time (status 161), which took 226 and 218 a tick off it behind its generator. On
/// retail an attack on a target that can't be hurt showed effect 7 (and the combo's 27) and no status, 1,270 times.
#[test]
fn an_attack_leaves_no_status_on_one_that_can_t_be_hurt() {
    use crate::server::action::shown_to_the_invulnerable;
    use kawari::ipc::zone::{
        DamageElement, DamageKind, DamageType, TargetEffect, TargetEffectKind,
    };
    let damage = TargetEffect(TargetEffectKind::Damage {
        damage_kind: DamageKind::default(),
        damage_type: DamageType::Magic,
        damage_element: DamageElement::Unaspected,
        bonus_percent: 0,
        unk3: 0,
        unk4: 0,
        amount: 466,
    });
    let status = TargetEffect(TargetEffectKind::GainEffect {
        unk1: 0,
        unk2: 0,
        param: 0,
        unk3: 0,
        effect_id: 161,
        duration: 18.0,
    });
    let combo = TargetEffect(TargetEffectKind::ExecuteCombo {
        sequence: 0,
        unk2: 0,
        unk3: 0,
        unk4: 0,
        unk5: 128,
        action_id: 144,
    });
    let kinds = |effects: &[TargetEffect]| -> Vec<u8> {
        effects
            .iter()
            .map(|effect| match effect.0 {
                TargetEffectKind::Invincible => 7,
                TargetEffectKind::GainEffect { .. } => 14,
                TargetEffectKind::ExecuteCombo { .. } => 27,
                TargetEffectKind::Damage { .. } => 3,
                _ => 0,
            })
            .collect()
    };
    // Thunder on a shielded vanguard: retail's (7, 27).
    let (shown, statuses_gone) = shown_to_the_invulnerable(&[damage, status, combo], true);
    assert_eq!(kinds(&shown), [7, 27]);
    assert!(statuses_gone);
    // A status alone from the other side doesn't land either.
    let (shown, statuses_gone) = shown_to_the_invulnerable(&[status], true);
    assert!(shown.is_empty());
    assert!(statuses_gone);
    // A friend's on someone just raised (who can't be hurt either) does.
    let (shown, statuses_gone) = shown_to_the_invulnerable(&[status], false);
    assert_eq!(kinds(&shown), [14]);
    assert!(!statuses_gone);
}

/// Bob's mark of 2026-11-15 ("I'm taking far too much damage, and/or not healing enough back", quest battle 65
/// through the harness): a signifer cast Fire at the player for 500 to 720 every 4 to 8 s and nothing else, 8,285
/// in the run where retail's four did 4,051 (his Chronofoil capture d1c46dff, the lost run). Its rotation had Fire
/// first with no `every`, so Fire was always the first one ready. Now every action waits its own time, at retail's
/// pace, with retail's amounts.
#[test]
fn the_signifers_cast_more_than_fire() {
    let timeline: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../resources/timelines/QB65Signifer_2171.json"
    ))
    .unwrap();
    let rotation = &timeline["rotation"];
    assert_eq!(rotation["pace"].as_f64(), Some(5.5));
    let actions = rotation["actions"].as_array().unwrap();
    assert!(actions.len() >= 12);
    let mut a_minute = 0.0;
    for action in actions {
        let every = action["every"].as_f64().unwrap_or_else(|| {
            panic!(
                "{}: no `every`, so it's cast whenever nothing else is ready",
                action["action"]
            )
        });
        assert!(every >= 30.0, "{}", action["action"]);
        a_minute += 60.0 / every;
    }
    // About eleven actions a minute, as retail's (113 in 603 s.)
    assert!((10.5..12.0).contains(&a_minute), "{a_minute}");
    let fire = timeline["recorded_amounts"]["141"]["players"]
        .as_f64()
        .unwrap();
    assert!((330.0..370.0).contains(&fire));
}

/// The quest battle prompt's difficulty (the same mark: retail's win of quest battle 65 was a retry at Very Easy
/// with the Echo, which Kawari never gave): only Very Easy, and only after a loss.
#[test]
fn an_easier_quest_battle_comes_after_a_loss() {
    use crate::{QUEST_BATTLE_VERY_EASY, quest_battle_difficulty};
    assert_eq!(quest_battle_difficulty(0, QUEST_BATTLE_VERY_EASY), 0);
    assert_eq!(
        quest_battle_difficulty(1, QUEST_BATTLE_VERY_EASY),
        QUEST_BATTLE_VERY_EASY
    );
    assert_eq!(quest_battle_difficulty(3, 0), 0);
    // Easy is in no capture: Normal.
    assert_eq!(quest_battle_difficulty(1, 1), 0);
}

/// Don't Let the Cat out of the Bag (863), Bob's Chronofoil capture 651981e7 (2026-11-16): the quest's bag, used on a
/// hecatoncheir, takes it: 0.63 s after the quest's event the NPC's mode goes to dead with ActorControl 14 and an
/// EffectResult at 0 HP, and it's deleted 0.49 s later, with no Defeated and nothing counted as a kill.
#[test]
fn a_battle_npc_a_key_item_took_goes_without_being_defeated() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 4.0, 290.0]);
    let enemy = world.enemy(ENEMY, [3.0, 4.0, 288.0], 3000);
    world.sent(player);

    crate::server::actor::capture_battle_npc(&world.network, &mut world.instance, enemy, false);

    let Some(NetworkedActor::Npc { spawn, state, .. }) = world.instance.find_actor(enemy) else {
        panic!("it's still there until its despawn");
    };
    assert_eq!(*state, NpcState::Dead);
    assert_eq!(spawn.common.health_points, 0);
    assert_eq!(spawn.common.mode, CharacterMode::Dead);
    let sent = world.sent(player);
    assert!(sent.iter().any(|m| matches!(
        m,
        FromServer::ActorControl(from, ActorControlCategory::Kill { animation_id: 0 }) if *from == enemy
    )));
    assert!(sent.iter().any(|m| matches!(
        m,
        FromServer::PacketSegment(segment, from)
            if *from == enemy && matches!(&segment.data, ServerZoneIpcData::EffectResult(result) if result.health_points == 0)
    )));
    assert!(
        !sent.iter().any(|m| matches!(
            m,
            FromServer::ActorControl(_, ActorControlCategory::Defeated { .. })
                | FromServer::BattleNpcKilled { .. }
        )),
        "it wasn't defeated: {sent:?}"
    );
    // Its despawn is queued, and nothing that says who defeated it.
    assert!(world.instance.queued_tasks.iter().any(|task| matches!(
        task.data,
        crate::server::QueuedTaskData::DeadDespawn { actor_id, .. } if actor_id == enemy
    )));
    assert!(!world.instance.queued_tasks.iter().any(|task| matches!(
        task.data,
        crate::server::QueuedTaskData::SendDefeated { .. }
    )));
    // A second call does nothing.
    crate::server::actor::capture_battle_npc(&world.network, &mut world.instance, enemy, false);
    assert!(world.sent(player).is_empty());
}

/// The Gifted (1192), Bob's Chronofoil capture a6893e03 (2026-12-02): he fell twice to the last ambush, and each time
/// the ambushers still standing faded as he did (ActorControl 607 `[itself, 1, 0]`) and were deleted 1.06 s later,
/// undefeated; walking back in brought all four out again. Here they stayed, hurt, and weren't brought out again.
#[test]
fn a_fallen_player_s_quest_enemies_leave() {
    use crate::server::actor::{QUEST_ENEMY_GONE_AFTER, kill_actor};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 4.0, 290.0]);
    let other = world.player(PLAYER + 1, [1.0, 4.0, 290.0]);
    let ambusher = world.enemy(ENEMY, [3.0, 4.0, 288.0], 1812);
    let someone_elses = world.enemy(ENEMY + 1, [3.0, 4.0, 289.0], 1812);
    let wild = world.enemy(ENEMY + 2, [3.0, 4.0, 291.0], 1812);
    for (npc, owner) in [(ambusher, player), (someone_elses, other)] {
        if let Some(NetworkedActor::Npc { spawn, enmity, .. }) = world.instance.find_actor_mut(npc)
        {
            spawn.common.owner_id = owner;
            // Quest 53's first (Bob's Chronofoil capture afa76146.)
            spawn.common.layout_id = 5045807;
            enmity.insert(owner, 1);
        }
        world.instance.quest_spawned_npcs.insert(npc);
    }
    world.sent(player);

    kill_actor(world.network.clone(), &mut world.instance, player);
    let sent = world.sent(player);
    // Their connection hears theirs is out no more (the range that brought it out answers again), once.
    let gone = sent
        .iter()
        .filter(|message| matches!(message, FromServer::QuestEnemyGone(5045807)))
        .count();
    assert_eq!(gone, 1);

    let out_of_it = |world: &TestWorld, npc| match world.instance.find_actor(npc) {
        Some(NetworkedActor::Npc { state, .. }) => *state == NpcState::Dead,
        _ => panic!("it's still there until its despawn"),
    };
    assert!(out_of_it(&world, ambusher));
    assert!(!out_of_it(&world, someone_elses));
    assert!(!out_of_it(&world, wild));
    assert!(!world.instance.quest_spawned_npcs.contains(&ambusher));
    assert!(world.instance.quest_spawned_npcs.contains(&someone_elses));
    // Faded, and gone 1.06 s later with nothing to come back.
    let faded = sent.iter().any(|message| {
        control_from(message, ambusher, |category| {
            matches!(category, ActorControlCategory::FadeOut { actor, kind: 1, .. } if *actor == ambusher)
        })
    });
    assert!(faded);
    assert!(world.instance.queued_tasks.iter().any(|task| {
        matches!(
            task.data,
            crate::server::QueuedTaskData::DeadDespawn { actor_id, respawn_layout_id: None } if actor_id == ambusher
        )
    }));
    assert_eq!(QUEST_ENEMY_GONE_AFTER.as_millis(), 1060);
}

/// Shocking Discoveries (805), Bob's Chronofoil capture b58bf0d5 (2026-11-23): the quest's ITEM0 used on a zu egg takes
/// it quietly, ActorControl 607 with the quest's event and its DeleteActor 1.11 s later, nothing between: no Kill, no
/// EffectResult (`event_item_effects.json`'s `quiet`).
#[test]
fn a_battle_npc_a_key_item_took_quietly_is_only_gone() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 4.0, 290.0]);
    let egg = world.enemy(ENEMY, [3.0, 4.0, 288.0], 750);
    world.sent(player);
    crate::server::actor::capture_battle_npc(&world.network, &mut world.instance, egg, true);
    let Some(NetworkedActor::Npc { state, .. }) = world.instance.find_actor(egg) else {
        panic!("it's still there until its despawn");
    };
    assert_eq!(*state, NpcState::Dead);
    assert!(world.sent(player).is_empty());
    assert!(world.instance.queued_tasks.iter().any(|task| matches!(
        task.data,
        crate::server::QueuedTaskData::DeadDespawn { actor_id, .. } if actor_id == egg
    )));
}

/// Those fighting a boss FATE's boss are told what the FATE stands at with every percent it loses, as it loses it
/// (retail's FATEs 586 and 493 in Bob's captures 651981e7 and 7ec954a9), and that they take part once it has fallen,
/// before the FATE's state 5. Kawari told everyone every 1.33 s and nobody more; FATE 555's client showed no progress
/// with that alone.
#[test]
fn those_who_fight_a_boss_fate_are_told_each_percent() {
    use crate::server::fate::{FateInstance, boss_news, tell_taking_part};
    use kawari::common::FateState;
    const FATE: u32 = 586;
    const LAYOUT: u32 = 4306103;

    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [80.0, 55.0, -465.0]);
    let boss = world.enemy(ENEMY, [82.6, 55.5, -467.7], 20240);
    if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(boss) {
        spawn.common.layout_id = LAYOUT;
        spawn.common.fate_id = FATE as u16;
    }
    world.instance.fates.push(FateInstance {
        fate_id: FATE,
        fate_state: FateState::Running,
        boss: Some(LAYOUT),
        boss_seen: true,
        ..Default::default()
    });
    world.instance.fate_participants.insert(FATE, vec![player]);

    let hurt = |world: &mut TestWorld, health: u32| {
        world
            .instance
            .find_actor_mut(boss)
            .unwrap()
            .get_common_spawn_mut()
            .health_points = health;
        boss_news(&mut world.instance)
    };
    // Nothing at its full health, nothing for less than a percent, once for each percent after.
    assert!(hurt(&mut world, 20240).is_empty());
    assert!(hurt(&mut world, 20100).is_empty());
    assert_eq!(hurt(&mut world, 20037), [(FATE, (1, 1))]);
    assert!(hurt(&mut world, 20037).is_empty());
    assert_eq!(hurt(&mut world, 15180), [(FATE, (25, 1))]);
    assert_eq!(hurt(&mut world, 0), [(FATE, (100, 1))]);
    assert!(hurt(&mut world, 0).is_empty());

    world.sent(player);
    for told in [1, 0] {
        tell_taking_part(&mut world.network.lock(), &mut world.instance, FATE);
        assert_eq!(world.sent(player).len(), told);
    }
}

/// A FATE's place stays empty for a while when it ends, then another of its group comes, not the same one
/// (`fate_schedule`; Bob's captures of 2026-12-30 have Coerthas's 498 and 499 take turns for three hours.) One a GM
/// began meanwhile keeps the place.
#[test]
fn another_fate_of_the_group_takes_the_place() {
    use crate::fate_schedule::FateGroup;
    use crate::server::fate::{FateInstance, leaves_its_place, next_of_group};

    let mut world = TestWorld::new();
    world.instance.fate_groups = vec![
        FateGroup {
            places: 1,
            fates: vec![500, 508],
            last: None,
        },
        FateGroup {
            places: 1,
            fates: vec![498, 499],
            last: None,
        },
    ];
    let coming = |world: &TestWorld| -> Vec<(usize, Duration)> {
        let now = std::time::Instant::now();
        world
            .instance
            .queued_tasks
            .iter()
            .filter_map(|task| match task.data {
                crate::server::QueuedTaskData::NextFate { group } => {
                    Some((group, task.point.saturating_duration_since(now)))
                }
                _ => None,
            })
            .collect()
    };
    leaves_its_place(&mut world.instance, 498);
    let next = coming(&world);
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].0, 1);
    assert!(next[0].1 <= Duration::from_mins(9));
    assert_eq!(next_of_group(&world.instance, 1), Some(499));

    world.instance.fates.push(FateInstance {
        fate_id: 499,
        ..Default::default()
    });
    assert_eq!(next_of_group(&world.instance, 1), None);

    // One in no group here brings nothing.
    leaves_its_place(&mut world.instance, 603);
    assert_eq!(coming(&world).len(), 1);
}

/// One that waits for someone to begin it ends after ten minutes; begun, it has its time limit from then, and the
/// ten minutes' end is gone.
#[test]
fn a_fate_nobody_begins_ends_after_ten_minutes() {
    use crate::fate_schedule::WAITS_FOR_ITS_START;
    use crate::server::fate::{FateInstance, ends_after, internally_start_fate};
    use kawari::common::{FATE_TIME_LIMIT, FateState};
    const FATE: u32 = 486;

    let mut world = TestWorld::new();
    world.instance.fates.push(FateInstance {
        fate_id: FATE,
        fate_state: FateState::Preparing,
        ..Default::default()
    });
    let ends = |world: &TestWorld| -> Vec<Duration> {
        let now = std::time::Instant::now();
        world
            .instance
            .queued_tasks
            .iter()
            .filter(|task| {
                matches!(
                    task.data,
                    crate::server::QueuedTaskData::EndFate { fate_id: FATE }
                )
            })
            .map(|task| task.point.saturating_duration_since(now))
            .collect()
    };
    ends_after(&mut world.instance, FATE, WAITS_FOR_ITS_START);
    assert_eq!(ends(&world).len(), 1);
    assert!(ends(&world)[0] <= WAITS_FOR_ITS_START);
    internally_start_fate(&mut world.instance, FATE);
    let after = ends(&world);
    assert_eq!(after.len(), 1);
    assert!(after[0] > WAITS_FOR_ITS_START && after[0] <= FATE_TIME_LIMIT);
}

/// FATE 586, Bob's Chronofoil capture 651981e7 (2026-11-16; "586 was the one implement that"): one enemy, and the
/// FATE's progress is the health it has lost, told every 1.33 s; when it falls the FATE's state goes to 5 with its
/// Defeated, 7 and 10 a second later, 0 6.5 s after that.
#[test]
fn a_boss_fate_follows_its_boss_s_health() {
    use crate::server::fate::{
        BOSS_PROGRESS_EVERY, FateInstance, boss_progress, boss_tick, send_fate_updates,
    };
    use kawari::common::FateState;
    const FATE: u32 = 586;
    const LAYOUT: u32 = 4306103;

    // Retail's numbers: 20240 HP; whole percent, rounded down; 100 only at none.
    assert_eq!(boss_progress(20240, 20240), 0);
    assert_eq!(boss_progress(20038, 20240), 0);
    assert_eq!(boss_progress(20037, 20240), 1);
    assert_eq!(boss_progress(15180, 20240), 25);
    assert_eq!(boss_progress(1, 20240), 99);
    assert_eq!(boss_progress(0, 20240), 100);

    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [80.0, 55.0, -465.0]);
    let boss = world.enemy(ENEMY, [82.6, 55.5, -467.7], 20240);
    if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(boss) {
        spawn.common.layout_id = LAYOUT;
        spawn.common.fate_id = FATE as u16;
    }
    world.instance.fates.push(FateInstance {
        fate_id: FATE,
        fate_state: FateState::Running,
        boss: Some(LAYOUT),
        ..Default::default()
    });
    world.sent(player);
    let progress = |world: &mut TestWorld| -> Vec<u32> {
        world
            .sent(player)
            .iter()
            .filter_map(|m| match m {
                FromServer::ActorControlSelf(ActorControlCategory::FateUpdate {
                    fate_id: FATE,
                    progress,
                    ..
                }) => Some(*progress),
                _ => None,
            })
            .collect()
    };
    let mut tick = |world: &mut TestWorld, now: std::time::Instant| {
        let updates = boss_tick(&mut world.instance, now);
        send_fate_updates(&mut world.network.lock(), &mut world.instance, updates);
    };
    let start = std::time::Instant::now();

    // Told at once, then not again until 1.33 s on, changed or not.
    tick(&mut world, start);
    assert_eq!(progress(&mut world), [0]);
    world
        .instance
        .find_actor_mut(boss)
        .unwrap()
        .get_common_spawn_mut()
        .health_points = 15180;
    tick(&mut world, start + Duration::from_millis(700));
    assert!(progress(&mut world).is_empty());
    tick(&mut world, start + BOSS_PROGRESS_EVERY);
    assert_eq!(progress(&mut world), [25]);
    tick(&mut world, start + BOSS_PROGRESS_EVERY * 2);
    assert_eq!(progress(&mut world), [25]);

    // It falls: 100 without waiting for the next turn, and the FATE's end queued as retail's came.
    world
        .instance
        .find_actor_mut(boss)
        .unwrap()
        .get_common_spawn_mut()
        .health_points = 0;
    tick(
        &mut world,
        start + BOSS_PROGRESS_EVERY * 2 + Duration::from_millis(100),
    );
    assert_eq!(progress(&mut world), [100]);
    let queued: Vec<String> = world
        .instance
        .queued_tasks
        .iter()
        .filter_map(|task| match &task.data {
            crate::server::QueuedTaskData::FateState {
                fate_id: FATE,
                state,
            } => Some(format!("{state:?}")),
            crate::server::QueuedTaskData::EndFate { fate_id: FATE } => Some("end".to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(queued.len(), 3, "{queued:?}");
    assert!(queued.contains(&"Ending".to_string()) && queued.contains(&"end".to_string()));
    assert!(queued.contains(&"Unk0".to_string()));
    // And nothing more once it's at 100.
    tick(&mut world, start + BOSS_PROGRESS_EVERY * 5);
    assert!(progress(&mut world).is_empty());
}

/// Bob's second test of Cape Westwind, 2026-11-18 ("still teleporting to ring end and ring center"): 5.5 s after
/// beginning 28868 in the arena's middle the boss was on the player's own spot, 13.9 yalms off, in one ActorMove (the
/// server's capture, 85.8 s in.) An NPC that doesn't move this tick (held by its director or an action's lock, or
/// casting) isn't taken further along its path either: only the pass that moves it asked, so its whole path was
/// behind it when it was let go.
#[test]
fn an_npc_that_stands_still_gets_no_further_along_its_path() {
    use crate::server::npc_behavior::stands_still;
    let now = std::time::Instant::now();
    let second = Duration::from_secs(1);
    // Held (`busy_bnpc`, `root_bnpc`, an action's lock, a status.)
    assert!(stands_still(true, None, now));
    assert!(!stands_still(false, None, now));
    // In a cast (28868; its auto-attack is 6499), and for a moment after its bar.
    assert!(stands_still(false, Some((now + second, false)), now));
    assert!(stands_still(
        false,
        Some((now - Duration::from_millis(300), false)),
        now
    ));
    assert!(!stands_still(false, Some((now - second, false)), now));
    // An auto-attack's swing holds no one once it's swung.
    assert!(!stands_still(false, Some((now, true)), now));
}

/// Bob's second and third tests of Cape Westwind ("he is showing his boss aoe in the right spot then shooting it in
/// the wrong spot", "attack still doesn't perfectly align with aoe"): kept in the middle while the four were out, the
/// boss never turned, so 28874's marker (the cast's own rotation) lay towards the player and he swung the way he'd
/// been left facing. Retail sends an ActorMove with the cast's facing with every ActorCast; so does `face_for_cast`,
/// whatever facing the NPC is taken to have (it had already been given the cast's, which is why a first version
/// that compared the two sent nothing.)
#[test]
fn an_npc_turns_to_its_cast() {
    use crate::server::npc_behavior::face_for_cast;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let boss = world.enemy(ENEMY, [2.0, 0.0, 2.0], 24609);
    if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(boss) {
        spawn.common.rotation = -2.8;
    }
    world.sent(player);
    face_for_cast(&mut world.network.lock(), &mut world.instance, boss, -2.8);
    let moves: Vec<f32> = world
        .sent(player)
        .into_iter()
        .filter_map(|message| match message {
            FromServer::ActorMove(id, _, rotation, ..) if id == boss => Some(rotation),
            _ => None,
        })
        .collect();
    assert_eq!(moves, vec![-2.8]);
}

/// Bob's third test of Cape Westwind ("boss is using melee when he shouldn't"): kneeling in the middle with the four
/// out, the boss auto-attacked whoever stood by him. Retail's didn't once there, nor in his last part, in six runs.
/// A director stops an NPC's auto-attacks (`director:hold_attacks`); the rest of what it does goes on.
#[test]
fn a_director_stops_an_npcs_auto_attacks() {
    use crate::server::npc_behavior::auto_attacks;
    let mut world = TestWorld::new();
    let boss = world.enemy(ENEMY, [2.0, 0.0, 2.0], 24609);
    assert!(auto_attacks(world.instance.attacks_held.contains(&boss)));
    world.instance.attacks_held.insert(boss);
    assert!(!auto_attacks(world.instance.attacks_held.contains(&boss)));
}

/// Bob's second test of Cape Westwind ("another circle end to circle middle teleport"): the boss's leap (28872)
/// landed as an ActionEffect1 naming himself, and all Bob saw of it was the move to the middle a second later.
/// Retail's is an AoeEffect8 with no targets, its animation at no one and its position the middle
/// (`director:aim_action`.) What makes an action one of those:
#[test]
fn a_leap_lands_on_no_one() {
    use crate::server::action::{aimed_at_someone, lands_on_no_one};
    const BOSS: ObjectId = ObjectId(ENEMY);
    // 28872 is in `cast_aims.json`'s "none" since this: an NPC's use of it on itself isn't aimed at anyone.
    let aimed = aimed_at_someone(BOSS, true, 28872, None);
    assert!(!aimed);
    assert!(lands_on_no_one(true, aimed, false, true, true));
    // And Castrum Meridianum's last boss's 28788 since 2026-11-23 (Bob's mark: "the same leap issue that cape westwind's
    // boss had"): retail's an AoeEffect8 at no one, six of six in capture 281f92fb.
    assert!(!aimed_at_someone(BOSS, true, 28788, None));
    // Not a player's action, an area (its own packet already), one on someone, or one that does something.
    assert!(!lands_on_no_one(false, aimed, false, true, true));
    assert!(!lands_on_no_one(true, aimed, true, true, true));
    assert!(!lands_on_no_one(true, aimed, false, false, true));
    assert!(!lands_on_no_one(true, aimed, false, true, false));
    // Nor his 28875, which he casts on the player.
    assert!(!lands_on_no_one(
        true,
        aimed_at_someone(ObjectId(PLAYER), true, 28875, None),
        false,
        false,
        false
    ));
}

/// Bob's second test of Cape Westwind ("third stage chain doesn't work in anyway like it should it should pull you to
/// him, and freeze you in place only to attack"). The chain's status (3134) is one that holds a player where they
/// stand (retail's condition 43 with it, Bob's Chronofoil capture 178b0de0); others aren't.
#[test]
fn the_chains_status_holds_a_player_in_place() {
    use crate::server::modifiers::is_held_in_place;
    let mut statuses = crate::StatusEffects::default();
    assert!(!is_held_in_place(&statuses));
    statuses.add(2194, 0, 0.0, ObjectId(ENEMY));
    assert!(!is_held_in_place(&statuses));
    statuses.add(3134, 0, 0.0, ObjectId(ENEMY));
    assert!(is_held_in_place(&statuses));
    statuses.remove(3134);
    assert!(!is_held_in_place(&statuses));
}

/// The chain's pull is the Attract sheet's row and nothing else (Cape Westwind's helper's 28880): an action that does
/// no damage can't miss, whatever the levels (the helper is level 1), so the pull always comes. A hit that misses
/// still takes its pull or push with it.
#[test]
fn only_a_hit_can_miss() {
    use crate::server::action::roll_npc_hit;
    let pull = TargetEffect(TargetEffectKind::Attract {
        unk: [0; 5],
        attract_id: 17,
    });
    for _ in 0..50 {
        let mut effects = vec![pull];
        roll_npc_hit(&mut effects, 1.0, 100);
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].0, pull.0);
    }
    let mut effects = vec![
        TargetEffect(TargetEffectKind::Damage {
            damage_kind: Default::default(),
            damage_type: Default::default(),
            damage_element: Default::default(),
            bonus_percent: 0,
            unk3: 0,
            unk4: 0,
            amount: 100,
        }),
        pull,
    ];
    roll_npc_hit(&mut effects, 1.0, 100);
    assert_eq!(effects.len(), 1);
    assert_eq!(effects[0].0, TargetEffectKind::Miss);
}

/// Bob's mark of 2026-11-23 in Castrum Meridianum: "thermobaric strike is doing no damage when it should". Its 28779 is
/// a helper's, level 1 (retail's as Kawari's), so a level 50 player was 49 above it and 40 % of its hits missed (7 of
/// 12 that run). Retail's helpers hit as the duty's enemies: Thermobaric Strike 8 of 8 (capture 281f92fb), helpers'
/// attacks on players 79 levels above 888 of 924. In a synced duty each side counts at the duty's level.
#[test]
fn a_helper_hits_as_the_dutys_level() {
    use crate::server::action::{levels_for_a_miss, npc_miss_percent};
    let mut world = TestWorld::new();
    world.instance.synced_level = Some(50);
    let (player, helper) = levels_for_a_miss(&world.instance, 50, 1);
    assert_eq!((player, helper), (50, 50));
    assert_eq!(npc_miss_percent(player, helper), 2);
    // A higher player synced down; an enemy above the sync keeps its level.
    assert_eq!(levels_for_a_miss(&world.instance, 90, 1), (50, 50));
    assert_eq!(levels_for_a_miss(&world.instance, 50, 52), (50, 52));
    // Unsynced (the open world, a duty above the player): as they are.
    world.instance.synced_level = None;
    assert_eq!(levels_for_a_miss(&world.instance, 50, 1), (50, 1));
}

/// Bob's mark of 2026-11-23 in Castrum Meridianum: "cid is staionary he should move to a specific location wait for us
/// then begin moving to target the field generator". At the generator retail's Cid hit it every 2.05 s, each a Miss
/// (266 in four runs), its health untouched: `director:show_attacks` (`only_shown`), for him on it and no one else.
#[test]
fn a_shown_attack_is_only_shown() {
    use crate::server::action::only_shown;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let cid = world.enemy(ENEMY, [0.0, 0.0, 3.0], 258900);
    let generator = world.enemy(ENEMY + 1, [0.0, 0.0, 6.0], 2589);
    world.instance.shown_attacks.insert((cid, generator));
    assert!(only_shown(&world.instance, cid, generator));
    assert!(!only_shown(&world.instance, cid, player));
    assert!(!only_shown(&world.instance, generator, cid));
}

/// Bob's marks of 2026-11-25 at the Praetorium's hangar: "the player bots did not follow me here", and its armour
/// refused him. The hangar object moved him up (`director:warp_players`), and the server kept him on the first boss's
/// floor: the client sends no position until it moves, and he stood still, so his bots were put back beside where he
/// had been and the armour (which works from the hangar's floor) said no. The server has him where it sent him now.
#[test]
fn a_player_a_director_moves_is_where_it_moved_them() {
    use crate::server::director::warp_player_within;
    let mut world = TestWorld::new();
    let leader = world.player(PLAYER, [175.67, 76.0, 2.68]);
    let to = Vec3A::new(146.86, 102.0, -37.53);
    warp_player_within(
        &mut world.instance,
        &mut world.network.lock(),
        leader,
        kawari::common::Position(to),
        2.654,
    );
    let at = world.instance.find_actor(leader).unwrap().position().0;
    assert_eq!(at, to);
}

/// Bob's mark of 2026-11-23 in Castrum Meridianum: "player NPCs didn't go with me on teleport normally on duties like
/// this if a character is teleported then every character is teleported". The cutscene before the last room sent him
/// in (`director:warp_players`) and left his bots outside its walls. Now each goes with him, to its corner of the
/// diamond round where he's sent (`party_bot::spots_beside`, `warp_beside`).
#[test]
fn a_players_bots_go_with_them_when_a_director_sends_them_on() {
    use crate::server::party_bot::{spots_beside, warp_beside};
    let mut world = TestWorld::new();
    let leader = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let first = world.player_npc(PLAYER + 10, leader, [-74.0, 0.0, -39.7]);
    let second = world.player_npc(PLAYER + 11, leader, [-74.1, 0.0, -37.6]);
    let to = Vec3A::new(-83.9, 0.0, -37.1);
    let spots = spots_beside(&world.instance, leader, to, 3.14);
    assert_eq!(spots.len(), 2);
    for (_, spot) in &spots {
        assert!(spot.distance(to) <= 4.0, "{spot}");
    }
    warp_beside(
        &mut world.network.lock(),
        &mut world.instance,
        leader,
        to,
        3.14,
    );
    for bot in [first, second] {
        let at = world.instance.find_actor(bot).unwrap().position().0;
        assert!(at.distance(to) <= 4.0, "{at}");
    }
}

/// Bob's Praetorium run of 2026-11-25 on `23467df9a`: Kawari sent the director's variables with the ZoneInit, before
/// the client had loaded (the script's `set_sequence(1)` at setup); retail's first came after the client's
/// EnterTerritoryEvent, when it asked for them (ReadyForDirectorVars), in all three runs read. A director's variables go
/// only to players who have asked (`Instance::vars_ready`.)
#[test]
fn a_directors_variables_wait_for_the_client_to_ask() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [149.5, 187.0, 0.4]);
    assert!(world.instance.vars_ready().is_empty());
    world.instance.director_vars_ready.insert(player);
    assert_eq!(world.instance.vars_ready(), vec![player]);
}

/// Bob, on Gaius still standing after cutscene 280 (2026-11-25): retail numbers what the server spawns from
/// 0x40000000 (Gaius 0x400024A1, capture 35e30205); Kawari's random IDs put two of the Praetorium's event objects in
/// the client's own range (0xE0000000 and up).
#[test]
fn actor_ids_are_retail_s() {
    use crate::server::instance::Instance;
    let ids: Vec<u32> = (0..1000).map(|_| Instance::generate_actor_id().0).collect();
    assert!(
        ids.iter()
            .all(|id| id & 0xF000_0000 == 0x4000_0000 && *id != 0x4000_0000)
    );
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), ids.len());
}

/// Bob, on Gaius still in the Praetorium after cutscene 280 ("the server must send something at some point ... that
/// WOULD show in the packets from Chronofoil"): it did. 2.4 s into cutscene 280 retail's SpawnNpc for one of the first
/// boss's helpers took Gaius's spawn index (5) with no DeleteActor before it; the client put the helper in his place
/// and Gaius was gone as the cutscene ended (capture 35e30205; the helpers went the same way at 543.8 s.) An NPC let go
/// unseen tells no one, and the next spawn takes its index.
#[test]
fn an_npc_let_go_unseen_is_replaced_by_the_next_spawn() {
    use crate::server::network::NetworkState;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    world.enemy(ENEMY, [1.0, 0.0, 0.0], 100);
    let gaius = world.enemy(ENEMY + 1, [2.0, 0.0, 0.0], 100);
    world.enemy(ENEMY + 2, [3.0, 0.0, 0.0], 100);
    world.sent(player);
    let mut network = world.network.lock();
    network.let_go_unseen(&mut world.instance, gaius);
    drop(network);
    assert!(world.instance.find_actor(gaius).is_none());
    assert!(world.sent(player).is_empty());

    let helper = ObjectId(ENEMY + 3);
    let actor = world.instance.find_actor(ObjectId(ENEMY)).unwrap().clone();
    let mut network = world.network.lock();
    let state = &mut network.clients.values_mut().next().unwrap().1;
    let index = |state: &mut crate::server::ClientState, id| {
        match NetworkState::spawn_existing_actor_message(state, id, &actor) {
            Some(FromServer::ActorSpawn(_, crate::common::SpawnKind::Npc(spawn))) => {
                spawn.common.spawn_index
            }
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(index(state, helper), 2);
    assert_eq!(index(state, ObjectId(ENEMY + 4)), 4);
}

/// Bob's mark of 2026-11-26: the Praetorium's cermet blast door "is treated as an enemy npc rather then a stationary
/// door". Retail spawned it onto its SharedGroup (gimmick 4189149) and it never moved or turned (no ActorMove in its
/// fight, capture 35e30205); Kawari's walked and turned 18 times. One spawned onto a layout object stays as it is.
#[test]
fn an_npc_on_a_layout_object_never_turns() {
    use crate::server::npc_behavior::{attached_to_layout, face_for_cast};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let door = world.enemy(ENEMY, [5.0, 0.0, 0.0], 34951);
    assert!(!attached_to_layout(
        world.instance.find_actor(door).unwrap()
    ));
    if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(door) {
        spawn.gimmick_id = 4189149;
    }
    assert!(attached_to_layout(world.instance.find_actor(door).unwrap()));
    world.sent(player);
    face_for_cast(&mut world.network.lock(), &mut world.instance, door, 1.0);
    assert_eq!(
        world
            .instance
            .find_actor(door)
            .unwrap()
            .get_common_spawn()
            .rotation,
        0.0
    );
    assert!(world.sent(player).is_empty());
}

/// Bob's mark of 2026-11-26: "the proto ultima unit should not be moving around like it is it should stay in place".
/// Retail's four arm units (14566) sent no ActorMove from spawn to fall (capture 35e30205); their timeline says so
/// (`fixed`), and one that's fixed stays put.
#[test]
fn a_fixed_npc_stays_put() {
    use crate::server::npc_behavior::{face_for_cast, stays_put};
    let timeline: kawari::common::Timeline = serde_json::from_str(
        &std::fs::read_to_string("../../resources/timelines/PraetoriumEnemy_14566.json").unwrap(),
    )
    .unwrap();
    assert!(timeline.fixed);
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let unit = world.enemy(ENEMY, [5.0, 0.0, 0.0], 12116);
    assert!(!stays_put(world.instance.find_actor(unit).unwrap()));
    if let Some(NetworkedActor::Npc { timeline: own, .. }) = world.instance.find_actor_mut(unit) {
        *own = timeline;
    }
    assert!(stays_put(world.instance.find_actor(unit).unwrap()));
    world.sent(player);
    face_for_cast(&mut world.network.lock(), &mut world.instance, unit, 1.0);
    assert!(world.sent(player).is_empty());
}

/// Bob's mark of 2026-11-26: the bots weren't "effected by the knockback of augmented suffering". Retail threw its
/// party 12 yalms (Knockback row 156) 0.84-1.02 s after the AoeEffect8, and showed each thrown one to the others with
/// an ActorMove flagged KNOCKBACK as they set off and an unflagged one where they landed (capture 35e30205). A thrown
/// NPC does nothing on its own until it lands.
#[test]
fn a_knockback_throws_an_npc() {
    use crate::server::action::{KNOCKBACK_DELAY, Knockback, knocked_back_to, update_knockbacks};
    use kawari::common::MoveAnimationType;
    use std::time::Instant;
    // Straight away from the source, its distance across the ground.
    let to = knocked_back_to(
        glam::Vec3A::new(0.0, 5.0, 0.0),
        glam::Vec3A::new(3.0, 0.0, 4.0),
        0.0,
        12.0,
    );
    assert!((to - glam::Vec3A::new(3.0 + 7.2, 0.0, 4.0 + 9.6)).length() < 1e-4);
    // On the source: the way it faces.
    let to = knocked_back_to(glam::Vec3A::ZERO, glam::Vec3A::ZERO, 0.0, 12.0);
    assert!((to - glam::Vec3A::new(0.0, 0.0, 12.0)).length() < 1e-4);

    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let bot = world.enemy(ENEMY, [1.0, 0.0, 1.0], 500);
    let hit = Instant::now();
    let landing = glam::Vec3A::new(1.0, 0.0, 13.0);
    world.instance.knockbacks.push(Knockback {
        actor: bot,
        starts: hit + KNOCKBACK_DELAY,
        lands: hit + KNOCKBACK_DELAY + Duration::from_millis(600),
        to: landing,
        rotation: 0.0,
        started: false,
        rush: None,
        kind: Default::default(),
    });
    world.sent(player);
    let moves = |world: &mut TestWorld| -> Vec<MoveAnimationType> {
        world
            .sent(player)
            .into_iter()
            .filter_map(|message| match message {
                FromServer::ActorMove(id, at, _, flag, ..) if id == bot => {
                    assert!((at.0 - landing).length() < 1e-4);
                    Some(flag)
                }
                _ => None,
            })
            .collect()
    };
    update_knockbacks(&mut world.network.lock(), &mut world.instance, hit);
    assert!(moves(&mut world).is_empty());
    update_knockbacks(
        &mut world.network.lock(),
        &mut world.instance,
        hit + KNOCKBACK_DELAY,
    );
    assert_eq!(moves(&mut world), vec![MoveAnimationType::KNOCKBACK]);
    assert_eq!(
        world
            .instance
            .find_actor(bot)
            .map(|actor| actor.position().0),
        Some(landing)
    );
    update_knockbacks(
        &mut world.network.lock(),
        &mut world.instance,
        hit + KNOCKBACK_DELAY + Duration::from_millis(600),
    );
    assert_eq!(moves(&mut world), vec![MoveAnimationType::empty()]);
    assert!(world.instance.knockbacks.is_empty());
}

/// Bob's marks of 2026-11-26 ("bots gaining aggro on boss not resetting properly", "resetting was a complete
/// failure"): after the wipe a Death Claw (0x4000009E) was still there, 80 s on, and the director's focus on it still
/// held, so the reset party ran back to the boss's room after it. Every NPC of a layout is found (the claws are all one),
/// and one taken away is no one's focus.
#[test]
fn a_layouts_every_npc_goes_and_takes_the_focus_with_it() {
    const CLAW: u32 = 9054848;
    let mut world = TestWorld::new();
    let _player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let claws: Vec<ObjectId> = (0..2)
        .map(|n| {
            let claw = world.enemy(ENEMY + n, [n as f32, 0.0, 0.0], 500);
            if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(claw) {
                spawn.common.layout_id = CLAW;
            }
            claw
        })
        .collect();
    let mut found = world.instance.find_npcs(CLAW);
    found.sort_by_key(|id| id.0);
    let mut expected = claws.clone();
    expected.sort_by_key(|id| id.0);
    assert_eq!(found, expected);
    world.instance.party_focus.push(claws[1]);
    for claw in &claws {
        world
            .network
            .lock()
            .remove_actor(&mut world.instance, *claw);
    }
    assert!(world.instance.find_npcs(CLAW).is_empty());
    assert!(world.instance.party_focus.is_empty());
}

/// Bob's mark of 2026-11-26 ("regen is staying on in rare cases when it reaches 0") and his word that "all statuses
/// are stripped when you die save for one ... related to being revived": a bot fell 4.1 s into an 18 s Regen, its death
/// cancelled every task of its own, Regen's end with them, and it got up with Regen for good (listed at 0.0 s). Retail
/// (his captures' 22 deaths): every timed status gone from the list at the death, no LoseEffect, the permanent ones
/// kept. Now a death strips its statuses and their ends, keeping Weakness (the raise's, with its end) and those that
/// never run out (IsPermanent, without the game data here); its other tasks go.
#[test]
fn a_death_strips_its_statuses() {
    use crate::server::task::QueuedTaskData;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let bot = world.player_npc(ENEMY, player, [1.0, 0.0, 1.0]);
    if let Some(effects) = world
        .instance
        .find_actor_mut(bot)
        .and_then(|actor| actor.status_effects_mut())
    {
        effects.add(158, 0, 18.0, player);
        effects.add(43, 0, 100.0, bot);
        effects.add(1050, 0, 0.0, bot);
    }
    for (id, seconds) in [(158, 14), (43, 96)] {
        world.instance.insert_task(
            Default::default(),
            bot,
            Duration::from_secs(seconds),
            QueuedTaskData::LoseStatusEffect {
                effect_id: id,
                effect_param: 0,
                effect_source_actor_id: player,
            },
        );
    }
    world.instance.insert_task(
        Default::default(),
        bot,
        Duration::from_secs(30),
        QueuedTaskData::ResetCombo,
    );
    world
        .instance
        .find_actor_mut(bot)
        .unwrap()
        .get_common_spawn_mut()
        .health_points = 0;
    world.sent(player);
    kill_actor(world.network.clone(), &mut world.instance, bot);
    let effects = world
        .instance
        .find_actor(bot)
        .and_then(|actor| actor.status_effects())
        .unwrap();
    let mut left: Vec<u16> = effects.ids().collect();
    left.sort();
    assert_eq!(left, vec![43, 1050]);
    let own: Vec<_> = world
        .instance
        .queued_tasks
        .iter()
        .filter(|task| task.from_actor_id == bot)
        .map(|task| &task.data)
        .collect();
    assert_eq!(own.len(), 1, "{own:?}");
    assert!(matches!(
        own[0],
        QueuedTaskData::LoseStatusEffect { effect_id: 43, .. }
    ));
    let sent = world.sent(player);
    assert!(
        !sent.iter().any(|m| matches!(
            m,
            FromServer::ActorControl(_, ActorControlCategory::LoseEffect { .. })
        )),
        "retail sent no LoseEffect at a death: {sent:?}"
    );
}

/// Bob's mark of 2026-11-26 in the Praetorium ("the battle is stalled after the death of the phantom gaius's"): the
/// script's `actor_use_action(BOSS3, …)` names the boss by layout ID, and the director looked only for an actor of that
/// ID, so its 28496, 28497, 28499 and 28500 were never used ("Failed to find actor 9055066 for ActorUseAction!").
/// Any actor by its actor ID, else a battle NPC by its layout.
#[test]
fn a_directors_action_names_its_npc_by_layout_too() {
    use crate::server::director::actor_or_bnpc;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let boss = world.enemy(ENEMY, [2.0, 0.0, 2.0], 93255);
    if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(boss) {
        spawn.common.layout_id = 9055066;
    }
    assert_eq!(actor_or_bnpc(&world.instance, 9055066), Some(boss));
    assert_eq!(actor_or_bnpc(&world.instance, boss.0), Some(boss));
    assert_eq!(actor_or_bnpc(&world.instance, player.0), Some(player));
    assert_eq!(actor_or_bnpc(&world.instance, 9055067), None);
}

/// Bob's mark of 2026-11-26 ("bots did not wait for all players to leave the cutscene before attacking"): after
/// cutscene 118 the director moved him to the last room (PrepareZoning, his ZoneIn 5.1 s later), and the boss came and
/// the bots fought it while he was still loading. Everyone waits while a player a director moved is arriving, at most
/// `ARRIVAL_PATIENCE`; and a director's cutscene ends for its script once the last player it went to has finished it.
#[test]
fn everyone_waits_for_a_player_arriving_and_a_cutscene_ends_with_the_last() {
    use crate::server::director::{ARRIVAL_PATIENCE, last_to_finish};
    let mut world = TestWorld::new();
    let one = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let two = world.player(PLAYER + 1, [1.0, 0.0, 0.0]);
    assert!(!world.instance.everyone_waits());
    world
        .instance
        .arriving
        .insert(one, std::time::Instant::now() + ARRIVAL_PATIENCE);
    assert!(world.instance.everyone_waits());
    world.instance.arriving.remove(&one);
    assert!(!world.instance.everyone_waits());
    // One that never came in stops nobody past its patience.
    world
        .instance
        .arriving
        .insert(one, std::time::Instant::now() - Duration::from_secs(1));
    assert!(!world.instance.everyone_waits());

    world.instance.cutscene_watchers = [one, two].into();
    assert!(!last_to_finish(&mut world.instance, one));
    assert!(last_to_finish(&mut world.instance, two));
    // A scene not of the director's cutscene ends at once; one whose other watcher left ends with the last here.
    assert!(last_to_finish(&mut world.instance, one));
    world.instance.cutscene_watchers = [one, ObjectId(0x1000_0099)].into();
    assert!(last_to_finish(&mut world.instance, one));
}

/// Bob's run of 2026-11-27 (the Praetorium's last boss): "the DPS of the bots are terrible and inefficient". Four things
/// it showed, each kept here:
/// * the Dancer's steps and finishes are no player actions of their own, so the bot never knew them: it used Standard
///   Step and stood 15 s each time (84 s of the first part's 145): `is_followup` lets its rotation have them;
/// * the four's hitbox put the melee bots past `View:in_melee`'s 6 yalms middle to middle while at their edge: Unmend
///   31 times, Harpe 32: `rotation_distance` measures from the edge;
/// * one of the four at its floor (1 HP) or untargetable is no use to hit: `worth_attacking`;
/// * a tank with nothing after it goes for the director's focus with the rest, and provokes none whose attacks the
///   director holds.
#[test]
fn party_bots_fight_as_experts() {
    use crate::server::npc_behavior::rotation_distance;
    use crate::server::party_bot::{is_followup, worth_attacking};
    // Emboite (no player action, Dancer's, level 15) for a level 50 Dancer; not a player action, PvP, another job's or
    // one past its level.
    assert!(is_followup(false, false, 15, 38, 38, 38, 50));
    assert!(!is_followup(true, false, 15, 38, 38, 38, 50));
    assert!(!is_followup(false, true, 15, 38, 38, 38, 50));
    assert!(!is_followup(false, false, 15, 31, 38, 38, 50));
    assert!(!is_followup(false, false, 60, 38, 38, 38, 50));
    assert!(!is_followup(false, false, 15, -1, 38, 38, 50));

    // At a 4.5 yalm hitbox's edge plus 3: in melee; a player-sized one's distance as before.
    assert!(rotation_distance(7.5, 4.5) <= 6.0);
    assert_eq!(rotation_distance(5.0, 0.5), 5.0);
    assert_eq!(rotation_distance(1.0, 4.5), 0.0);

    let mut world = TestWorld::new();
    world.player(PLAYER, [0.0, 0.0, 0.0]);
    let phantom = world.enemy(ENEMY, [2.0, 0.0, 2.0], 7715);
    assert!(worth_attacking(&world.instance, phantom, 7715));
    world.instance.health_floors.insert(phantom, 1);
    assert!(worth_attacking(&world.instance, phantom, 2));
    assert!(!worth_attacking(&world.instance, phantom, 1));
    world.instance.health_floors.clear();
    world.instance.untargetable_npcs.insert(phantom);
    assert!(!worth_attacking(&world.instance, phantom, 7715));
}

/// Bob, 2026-11-27: "they would also try their best to use distance attacks if they can't get in close": a melee bot
/// kept off its target uses what reaches from where it stands (`BOT_ROTATION_REACH`), and only that (`out_of_reach`):
/// a weaponskill (Range -1, 3 yalms between the edges) from its target's edge plus a player's hitbox and the allowance,
/// Unmend (20) from 15, never past it; one on itself (0) anywhere.
#[test]
fn a_bot_kept_off_uses_what_reaches() {
    use crate::server::npc_behavior::rotation_distance;
    use crate::server::party_bot::{action_reach, out_of_reach};
    assert_eq!(action_reach(-1), Some(3.0));
    assert_eq!(action_reach(0), None);
    assert_eq!(action_reach(20), Some(20.0));
    // Standing at a 4.5 hitbox's edge plus 3 (`attack_range` + hitbox): a weaponskill reaches.
    assert!(!out_of_reach(-1, rotation_distance(7.5, 4.5)));
    // Dodged out to 12 yalms from a player-sized one's middle: no weaponskill, Unmend.
    assert!(out_of_reach(-1, rotation_distance(12.0, 0.5)));
    assert!(!out_of_reach(20, rotation_distance(12.0, 0.5)));
    assert!(out_of_reach(20, rotation_distance(30.0, 0.5)));
    assert!(!out_of_reach(0, 100.0));
}

/// Bob's mark of 2026-11-27 in the Praetorium, "Cea Moloyn is doing nothing": the Machinist bot's weaponskills (the
/// sheet's Range -1, its gun's) were taken as a melee weapon's 3 yalms, and from its 6.7-10 yalms it only auto-attacked
/// for 29 s after Hypercharge. A gun's -1 is 25; a melee weapon's stays 3, and an action's own range stays its own.
#[test]
fn a_ranged_bot_s_weaponskills_reach_as_far_as_its_gun() {
    use crate::server::npc_behavior::rotation_distance;
    use crate::server::party_bot::{out_of_reach, weapon_range};
    assert_eq!(weapon_range(-1, true), 25);
    assert_eq!(weapon_range(-1, false), -1);
    assert_eq!(weapon_range(12, true), 12);
    assert_eq!(weapon_range(0, true), 0);
    // Split Shot at the mark's 6.7 yalms from the boss: in reach for the gun, not for a sword.
    let there = rotation_distance(6.7, 0.5);
    assert!(!out_of_reach(weapon_range(-1, true), there));
    assert!(out_of_reach(weapon_range(-1, false), there));
}

/// Retail's Porta Decumana helpers' 28511 and 28542 land on the whole party, wherever they are: the player first, then
/// the three Duty Support members as they came, each a target with the action's ExecuteCombo (Bob's 9ba7d981 and
/// 6320ae56). Bob, 2026-11-27: build what retail shows instead of noting that Kawari can't yet. Those down and enemies
/// aren't in it.
#[test]
fn an_npc_s_action_on_the_whole_party_names_every_member() {
    use crate::server::action::whole_party;
    let mut world = TestWorld::new();
    let player = world.player(1, [0.0, 4.0, 250.0]);
    let second = world.player_npc(3, player, [40.0, 4.0, 250.0]);
    let first = world.player_npc(2, player, [3.0, 4.0, 250.0]);
    let down = world.player_npc(4, player, [5.0, 4.0, 250.0]);
    let enemy = world.enemy(5, [1.0, 4.0, 251.0], 1000);
    if let Some(actor) = world.instance.find_actor_mut(down) {
        actor.get_common_spawn_mut().health_points = 0;
    }
    let party = whole_party(&world.instance);
    let mut bots = vec![first, second];
    bots.sort_by_key(|id| id.0);
    assert_eq!(party, [vec![player], bots].concat());
    assert!(!party.contains(&enemy) && !party.contains(&down));
}

/// Bob's ask of 2026-11-28 to compare the Porta Decumana's second boss's pull with retail's: retail's enemies taking
/// the fight up drew, went into battle and showed their target in that order (34 of 34 in his Recorder exports), and
/// turning to someone else mid-fight only showed the new target (15 of 15: that boss turning to the Duty Support tank
/// 1.03 s after the player pulled him). Kawari sent SetTarget first, and all three at every change of target.
#[test]
fn an_enemy_draws_before_it_shows_its_target_and_only_turns_after() {
    use crate::server::npc_behavior::show_target_taken;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let tank = world.player_npc(BOT, player, [2.0, 0.0, 0.0]);
    let boss = world.enemy(ENEMY, [10.0, 0.0, 0.0], 244634);
    world.sent(player);
    let kind = |message: &FromServer| match message {
        FromServer::ActorControl(from, ActorControlCategory::ToggleWeapon { shown: true, .. })
            if *from == boss =>
        {
            Some("weapon".to_string())
        }
        FromServer::ActorControl(from, ActorControlCategory::SetBattle { battle: true })
            if *from == boss =>
        {
            Some("battle".to_string())
        }
        FromServer::ActorControlTarget(from, target, ActorControlCategory::SetTarget)
            if *from == boss =>
        {
            Some(format!("target {}", target.object_id.0))
        }
        _ => None,
    };
    show_target_taken(
        &mut world.network.lock(),
        &world.instance,
        boss,
        player,
        true,
    );
    let pulled: Vec<String> = world.sent(player).iter().filter_map(kind).collect();
    assert_eq!(
        pulled,
        ["weapon", "battle", &format!("target {}", player.0)]
    );
    show_target_taken(
        &mut world.network.lock(),
        &world.instance,
        boss,
        tank,
        false,
    );
    let turned: Vec<String> = world.sent(player).iter().filter_map(kind).collect();
    assert_eq!(turned, [format!("target {}", tank.0)]);
}

/// Bob's mark of 2026-11-28 in the Porta Decumana ("all was entombed in the granite and the end of the titan phase
/// didn't end correctly with titan being summoned to die instantly then the Garuda phase didn't start correctly"): the
/// bots had killed the three that stand unseen in the middle within 27 s of the pull, so Titan was dead when his going
/// came and Garuda when her part began. A director's quiet `set_targetable(who, false, true)` keeps the party's bots
/// and every area action off one (retail's three were never named by an action, Bob's Chronofoil captures 9ba7d981 and
/// 6320ae56). And the gaol (3249) holds the party's NPCs as it holds the player: untargetable while it's on them.
#[test]
fn the_unseen_and_the_gaoled_are_left_alone() {
    use crate::server::action::beyond_area_actions;
    use crate::server::party_bot::worth_attacking;
    use crate::server::party_incapacitation_changes;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let bot = world.player_npc(BOT, player, [2.0, 0.0, 0.0]);
    let titan = world.enemy(ENEMY, [10.0, 0.0, 0.0], 2589);
    assert!(worth_attacking(&world.instance, titan, 2589));
    world.instance.untargetable_npcs.insert(titan);
    let actor = world.instance.find_actor(titan).unwrap();
    assert!(beyond_area_actions(&world.instance, titan, actor));
    assert!(!worth_attacking(&world.instance, titan, 2589));

    if let Some(statuses) = world
        .instance
        .find_actor_mut(bot)
        .and_then(|actor| actor.status_effects_mut())
    {
        statuses.add(crate::server::modifiers::PORTA_DECUMANA_GAOL, 0, 0.0, titan);
    }
    assert_eq!(
        party_incapacitation_changes(&mut world.instance),
        [(bot, true)]
    );
    assert!(crate::server::npc_behavior::cannot_be_targeted(
        &world.instance,
        bot
    ));
    assert!(party_incapacitation_changes(&mut world.instance).is_empty());
    if let Some(statuses) = world
        .instance
        .find_actor_mut(bot)
        .and_then(|actor| actor.status_effects_mut())
    {
        statuses.remove(crate::server::modifiers::PORTA_DECUMANA_GAOL);
    }
    assert_eq!(
        party_incapacitation_changes(&mut world.instance),
        [(bot, false)]
    );
    assert!(!crate::server::npc_behavior::cannot_be_targeted(
        &world.instance,
        bot
    ));
}

/// Bob's marks of 2026-11-28 in the Porta Decumana ("when garuda was downed the ultima weapon should have lost it's
/// shield effect", and the fight's parts out of step): the first boss's 28993, 28994 and 28995, which take a status
/// off him as each primal goes, called `effects:lose_effect(STATUS)` with no stack count, a Lua error that stopped the
/// world's tick each time (the server's log: "panicked handling the tick", four times that run). The count is 0 when
/// it isn't given, and each script takes its status off.
#[test]
fn the_porta_decumana_s_boss_takes_his_statuses_off() {
    use crate::lua::EffectsBuilder;
    use kawari::ipc::zone::TargetEffectKind;
    for (action, status) in [(28993u32, 3009u16), (28994, 3010), (28995, 3011)] {
        let lua = mlua::Lua::new();
        let constructor = lua
            .create_function(|_, ()| Ok(EffectsBuilder::default()))
            .unwrap();
        lua.globals().set("EffectsBuilder", constructor).unwrap();
        let path = format!(
            "{}/../../resources/scripts/actions/289/PortaDecumanaBoss_{action}.lua",
            env!("CARGO_MANIFEST_DIR")
        );
        lua.load(std::fs::read_to_string(&path).unwrap())
            .exec()
            .unwrap();
        let do_action: mlua::Function = lua.globals().get("doAction").unwrap();
        let effects: EffectsBuilder = do_action
            .call((mlua::Value::Nil, false, action))
            .unwrap_or_else(|error| panic!("{action}: {error}"));
        assert!(
            effects.effects.iter().any(|effect| matches!(
                effect.0,
                TargetEffectKind::LoseEffect { effect_id, .. } if effect_id == status
            )),
            "{action} takes {status} off"
        );
    }
}

/// Bob's mark of 2026-11-28 in the Porta Decumana ("the attack ultima never went off would have wiped the party if it
/// did"): the second boss's 29024 asked for 9999999, the Lua damage took a u16, and the script's error left the cast
/// with nothing at its end (the same in the last battle's 29565, which is to fell the player.) The amount goes out as
/// retail's did (its high byte and the flag, `damage_fields`), and what it lands for is all of it.
#[test]
fn damage_past_a_u16_lands_whole() {
    use crate::lua::EffectsBuilder;
    use kawari::ipc::zone::{DAMAGE_PAST_U16, DamageType, TargetEffectKind, damage_amount};
    for path in [
        "290/PortaDecumanaBoss_29024.lua",
        "295/QB5061Helper_29565.lua",
    ] {
        let lua = mlua::Lua::new();
        let constructor = lua
            .create_function(|_, ()| Ok(EffectsBuilder::default()))
            .unwrap();
        lua.globals().set("EffectsBuilder", constructor).unwrap();
        lua.globals()
            .set("DAMAGE_TYPE_MAGIC", DamageType::Magic)
            .unwrap();
        let path = format!(
            "{}/../../resources/scripts/actions/{path}",
            env!("CARGO_MANIFEST_DIR")
        );
        lua.load(std::fs::read_to_string(&path).unwrap())
            .exec()
            .unwrap();
        let do_action: mlua::Function = lua.globals().get("doAction").unwrap();
        let mut effects: EffectsBuilder = do_action
            .call((mlua::Value::Nil, false))
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        let TargetEffectKind::Damage {
            amount, unk3, unk4, ..
        } = effects.effects[0].0
        else {
            panic!("{path}: no damage");
        };
        // Retail's 9999999: 0x98, 0x40, 0x967F (Bob's Chronofoil capture 9ba7d981.)
        assert_eq!((amount, unk3, unk4), (0x967F, 0x98, DAMAGE_PAST_U16));
        assert_eq!(damage_amount(amount, unk3, unk4), 9_999_999);
        // Nothing takes any of it off: not the roll of an NPC's hit, nor what the one hit has up.
        crate::server::action::roll_npc_hit(&mut effects.effects, 0.4, 0);
        crate::server::modifiers::apply_hit_on_player(
            &mut effects.effects,
            &[1195],
            &[1191],
            19,
            None,
        );
        let TargetEffectKind::Damage {
            amount, unk3, unk4, ..
        } = effects.effects[0].0
        else {
            panic!("{path}: no damage left");
        };
        assert_eq!(damage_amount(amount, unk3, unk4), 9_999_999);
    }
    // An ordinary amount is as it was.
    assert_eq!(kawari::ipc::zone::damage_fields(65_535), (65_535, 0, 0));
    assert_eq!(kawari::ipc::zone::damage_fields(708), (708, 0, 0));
}

/// Bob's mark of 2026-11-28 in The Ultimate Weapon's last battle ("even simple floor attacks are not being displayed
/// like Dark Thunder"): the seven objects the helpers' 29329 leave are one EObj, none in the layout. A director names
/// one of them by where it is, or all of them (`WhichEObj`).
#[test]
fn a_director_names_one_of_an_eobj_s_objects_by_its_spot() {
    use crate::server::director::WhichEObj;
    use kawari::common::Position;
    use kawari::ipc::zone::SpawnObject;
    let mut world = TestWorld::new();
    let mut ids = Vec::new();
    for (x, z) in [(-704.0, 480.0), (-708.0, 470.0), (-694.0, 484.0)] {
        let object = SpawnObject {
            base_id: 2012984,
            entity_id: crate::server::instance::Instance::generate_actor_id(),
            position: Position(glam::Vec3A::new(x, -185.53, z)),
            ..Default::default()
        };
        ids.push(object.entity_id);
        world
            .instance
            .insert_object(object.entity_id, object, String::default());
    }
    let near = WhichEObj::Nearest(Position(glam::Vec3A::new(-695.1, -185.53, 482.0)));
    assert_eq!(near.of(&world.instance, 2012984), [ids[2]]);
    let mut all = WhichEObj::All.of(&world.instance, 2012984);
    all.sort_by_key(|id| id.0);
    ids.sort_by_key(|id| id.0);
    assert_eq!(all, ids);
    assert_eq!(WhichEObj::One.of(&world.instance, 2012984).len(), 1);
    assert!(WhichEObj::All.of(&world.instance, 2012827).is_empty());
}

/// Bob's marks of 2026-11-28 in The Ultimate Weapon's last battle ("lahabrea cutscene broken not displaying at all how
/// it should", "warrior of light not displayed at all how they was in retail"): what retail's actions through its
/// middle carried, which Kawari's scripts left empty or gave differently. The boss's 29753, 29754, 29787 and 29343
/// carry their own number as a combo's (29754 kind 73 first); the ally's 29344 kind 50, then status 3123 with
/// parameter 25 (150 and 100 before it), which doubles the player's maximum HP (his Chronofoil captures 9ba7d981,
/// 6320ae56 and 50e72631.)
#[test]
fn the_last_battle_s_middle_carries_retail_s_effects() {
    use crate::lua::EffectsBuilder;
    use kawari::ipc::zone::TargetEffectKind;
    let run = |path: &str| -> Vec<TargetEffectKind> {
        let lua = mlua::Lua::new();
        let constructor = lua
            .create_function(|_, ()| Ok(EffectsBuilder::default()))
            .unwrap();
        lua.globals().set("EffectsBuilder", constructor).unwrap();
        let path = format!(
            "{}/../../resources/scripts/actions/{path}",
            env!("CARGO_MANIFEST_DIR")
        );
        lua.load(std::fs::read_to_string(&path).unwrap())
            .exec()
            .unwrap();
        let do_action: mlua::Function = lua.globals().get("doAction").unwrap();
        let effects: EffectsBuilder = do_action
            .call((mlua::Value::Nil, false))
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        effects.effects.iter().map(|effect| effect.0).collect()
    };
    for path in [
        "297/QB5061Boss_29753.lua",
        "297/QB5061Boss_29787.lua",
        "293/QB5061Boss_29343.lua",
    ] {
        assert!(
            matches!(
                run(path)[..],
                [TargetEffectKind::ExecuteCombo { unk5: 128, .. }]
            ),
            "{path}"
        );
    }
    assert!(matches!(
        run("297/QB5061Boss_29754.lua")[..],
        [
            TargetEffectKind::Unknown73 {
                unk: [0, 0, 0, 0, 0x80],
                value: 6
            },
            TargetEffectKind::ExecuteCombo { .. }
        ]
    ));
    assert!(matches!(
        run("293/QB5061Ally_29344.lua")[..],
        [
            TargetEffectKind::Unknown50 {
                unk: [0, 0, 0, 0, 0],
                value: 1
            },
            TargetEffectKind::GainEffect {
                unk1: 150,
                unk2: 100,
                param: 25,
                effect_id: 3123,
                ..
            }
        ]
    ));
    assert_eq!(crate::server::modifiers::max_hp_multiplier(&[3123]), 2.0);
    assert_eq!(crate::server::modifiers::max_hp_multiplier(&[2999]), 1.0);
}

/// Bob's run of The Ultimate Weapon's last battle of 2026-11-28 against his three retail runs of it ("fight is broken,
/// and not retail like enough"): every one of retail's NPC actions that named a target closed that target's effects
/// with the action's own number as a combo's, and none of Kawari's did. An enemy's action does; a player's doesn't.
/// And a status an action spares the bearers of another (the boss's 29340 gave 3122 only before the ally's 3123) is
/// named by the script.
#[test]
fn an_npc_s_action_closes_with_its_own_number() {
    use crate::lua::EffectsBuilder;
    use kawari::ipc::zone::{ActionRequest, ActionType};
    let mut world = TestWorld::new();
    let player = world.player(0x1000_0001, [0.0, 0.0, 0.0]);
    let enemy = world.enemy(9161273, [0.0, 0.0, 3.0], 1000);
    let request = ActionRequest {
        action_type: ActionType::Action,
        action_id: 29340,
        ..Default::default()
    };
    assert!(crate::server::action::closes_with_its_number(
        &world.instance,
        enemy,
        &request
    ));
    assert!(!crate::server::action::closes_with_its_number(
        &world.instance,
        player,
        &request
    ));
    // The script's side of the sparing.
    let lua = mlua::Lua::new();
    let constructor = lua
        .create_function(|_, ()| Ok(EffectsBuilder::default()))
        .unwrap();
    lua.globals().set("EffectsBuilder", constructor).unwrap();
    lua.globals()
        .set("DAMAGE_TYPE_MAGIC", kawari::ipc::zone::DamageType::Magic)
        .unwrap();
    lua.load("function magicalDamage() return 100 end")
        .exec()
        .unwrap();
    let path = format!(
        "{}/../../resources/scripts/actions/293/QB5061Boss_29340.lua",
        env!("CARGO_MANIFEST_DIR")
    );
    lua.load(std::fs::read_to_string(&path).unwrap())
        .exec()
        .unwrap();
    let do_action: mlua::Function = lua.globals().get("doAction").unwrap();
    let effects: EffectsBuilder = do_action.call((mlua::Value::Nil, false)).unwrap();
    assert_eq!(effects.spared, [(3122, 3123)]);
    assert!(matches!(
        effects.effects[0].0,
        kawari::ipc::zone::TargetEffectKind::GainEffect {
            unk1: 0xE2,
            unk2: 0xEC,
            param: 1,
            effect_id: 3122,
            ..
        }
    ));
}

/// Bob's run of The Ultimate Weapon's last battle of 2026-11-29 (thirteen marks; 1300 s against retail's 457 to
/// 528). The ally's 29344 is for someone at 0 HP, and landed as its closing effect alone (so no 3123, no doubled HP);
/// 3123 is two and a half times the damage dealt as well; the helper's 29758 knocks back (Knockback row 106).
#[test]
fn the_last_battle_s_ally_reaches_the_fallen_and_its_blessing_multiplies_damage() {
    use crate::lua::EffectsBuilder;
    use kawari::ipc::zone::{DamageType, TargetEffectKind};
    let run = |path: &str| -> EffectsBuilder {
        let lua = mlua::Lua::new();
        let constructor = lua
            .create_function(|_, ()| Ok(EffectsBuilder::default()))
            .unwrap();
        lua.globals().set("EffectsBuilder", constructor).unwrap();
        lua.globals()
            .set("DAMAGE_TYPE_MAGIC", DamageType::Magic)
            .unwrap();
        lua.load("function magicalDamage() return 100 end")
            .exec()
            .unwrap();
        let path = format!(
            "{}/../../resources/scripts/actions/{path}",
            env!("CARGO_MANIFEST_DIR")
        );
        lua.load(std::fs::read_to_string(&path).unwrap())
            .exec()
            .unwrap();
        let do_action: mlua::Function = lua.globals().get("doAction").unwrap();
        do_action.call((mlua::Value::Nil, false)).unwrap()
    };
    assert!(run("293/QB5061Ally_29344.lua").for_the_fallen);
    assert!(!run("297/QB5061Helper_29758.lua").for_the_fallen);
    assert!(
        run("297/QB5061Helper_29758.lua")
            .effects
            .iter()
            .any(|effect| matches!(
                effect.0,
                TargetEffectKind::Knockback {
                    knockback_id: 106,
                    ..
                }
            ))
    );
    use crate::server::modifiers::damage_dealt_multiplier;
    assert_eq!(damage_dealt_multiplier(&[3123], DamageType::Magic), 2.5);
    assert_eq!(damage_dealt_multiplier(&[3123], DamageType::Slashing), 2.5);
    // (With a healer's quest battle status, which a quest's solo duty gives too now.)
    assert!((damage_dealt_multiplier(&[1041, 3123], DamageType::Magic) - 3.25).abs() < 0.001);
}

/// Thornmarch (Hard), Bob's Chronofoil capture a6893e03 (2026-12-02): each of the seven lay where it fell (Kill,
/// SetMode `[2]`, Defeated 2.05 s on; no fade and no DeleteActor), and 6.1 s after the last fell all seven were up,
/// SetMode `[1]` with 25760 of 25760 in their status lists. Kawari faded and took away every NPC that fell.
#[test]
fn an_npc_its_director_has_lie_where_it_falls_can_be_raised() {
    use crate::server::actor::{kill_actor, raise_npc};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 10.0]);
    let moogle = world.enemy(ENEMY, [0.0, 0.0, -6.0], 25760);
    let other = world.enemy(ENEMY + 1, [6.0, 0.0, 3.0], 25760);
    world.instance.lies_fallen.insert(moogle);
    for npc in [moogle, other] {
        if let Some(NetworkedActor::Npc { spawn, enmity, .. }) = world.instance.find_actor_mut(npc)
        {
            spawn.common.health_points = 0;
            enmity.insert(player, 1);
        }
        kill_actor(world.network.clone(), &mut world.instance, npc);
    }
    let fades = |world: &TestWorld, npc| {
        world.instance.queued_tasks.iter().any(|task| {
            matches!(task.data, crate::server::QueuedTaskData::DeadFadeOut { actor_id, .. } if actor_id == npc)
        })
    };
    assert!(!fades(&world, moogle));
    assert!(fades(&world, other));
    // Not up while it stands.
    assert!(!raise_npc(
        world.network.clone(),
        &mut world.instance,
        player
    ));
    world.sent(player);

    assert!(raise_npc(
        world.network.clone(),
        &mut world.instance,
        moogle
    ));
    let Some(NetworkedActor::Npc {
        state,
        enmity,
        spawn,
        ..
    }) = world.instance.find_actor(moogle)
    else {
        panic!("it lay there");
    };
    assert_eq!(*state, NpcState::Wander);
    assert!(enmity.is_empty());
    assert_eq!(spawn.common.health_points, 25760);
    let up = world.sent(player).iter().any(|message| {
        control_from(message, moogle, |category| {
            matches!(
                category,
                ActorControlCategory::SetMode {
                    mode: CharacterMode::Normal,
                    ..
                }
            )
        })
    });
    assert!(up);
    assert!(!raise_npc(
        world.network.clone(),
        &mut world.instance,
        moogle
    ));
}

/// You Have Selected Regicide's escort (Bob's marks of 2026-12-03: the ambushers went for him, and Kuplo Kopp for
/// them): a quest's escort stands until its owner is further than it stops from them, never hates anyone, stands and
/// calls out while something is after it, and what was after it turns on its owner when it falls
/// (`server/escort.rs`; retail's in Bob's Chronofoil capture a6893e03 and Connor's af05916c.)
#[test]
fn a_quest_s_escort_follows_and_never_fights() {
    use crate::{common::EscortLines, server::escort};
    use std::time::{Duration, Instant};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 3.0]);
    let kuplo = world.enemy(ENEMY, [0.0, 0.0, 0.0], 3883);
    let ambusher = world.enemy(ENEMY + 1, [10.0, 0.0, 0.0], 2589);
    let lines = EscortLines {
        follow: vec![1937, 1939, 1938],
        far: 1940,
        ambushed: 1941,
        ambushed_timeline: 768,
        fight: vec![1942, 1943, 1944],
        fight_timeline: 954,
    };
    let start = Instant::now();
    world
        .instance
        .escorts
        .insert(kuplo, escort::Escort::new(player, 4515258, lines, start));
    let lines_of = |sent: &[FromServer]| -> Vec<u32> {
        sent.iter()
            .filter_map(|message| match message {
                FromServer::PacketSegment(segment, _) => match &segment.data {
                    ServerZoneIpcData::NpcYell { npc_yell_id, .. } => Some(*npc_yell_id),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    };
    let mut turn = |world: &mut TestWorld, seconds: f32| {
        escort::update_with(
            &world.network,
            &mut world.instance,
            start + Duration::from_secs_f32(seconds),
            &mut |_| 2359,
        );
    };
    let state_of = |world: &TestWorld| match world.instance.find_actor(kuplo) {
        Some(NetworkedActor::Npc { state, enmity, .. }) => (state.clone(), enmity.len()),
        _ => panic!("he's there"),
    };

    // He waits 5.8 s where he came, held, saying nothing.
    turn(&mut world, 1.0);
    assert!(world.instance.held_npcs.contains(&kuplo));
    assert!(lines_of(&world.sent(player)).is_empty());
    // Then his first line; his owner is within 4 yalms, so he stands.
    turn(&mut world, 5.9);
    assert_eq!(lines_of(&world.sent(player)), vec![1937]);
    turn(&mut world, 6.0);
    assert!(world.instance.held_npcs.contains(&kuplo));

    // The owner walks off: at his next look he follows, in their footsteps and by his own steps (`server/follow.rs`:
    // Bob's marks of 2026-12-03, he stopped at a gate his owner had walked through), held all the while.
    if let Some(actor) = world.instance.find_actor_mut(player) {
        actor.get_common_spawn_mut().position.0.z = 12.0;
    }
    turn(&mut world, 7.6);
    turn(&mut world, 8.0);
    let z_of = |world: &TestWorld| {
        world
            .instance
            .find_actor(kuplo)
            .map(|actor| actor.position().0.z)
            .unwrap_or_default()
    };
    assert!(world.instance.held_npcs.contains(&kuplo));
    assert!((2.3..=2.5).contains(&z_of(&world)), "{}", z_of(&world));
    assert!(
        world.sent(player).iter().any(|message| {
            matches!(message, FromServer::ActorMove(actor, ..) if *actor == kuplo)
        })
    );
    // Walking after them doesn't put him on their enemy list (Bob, 2026-12-03: he was on it.)
    assert!(crate::server::npc_behavior::out_of_the_fight(
        &world.instance,
        kuplo,
        &NpcState::Follow
    ));
    // On, never back (Bob's mark of 2026-12-04: back and forth over a stretch walked both ways), to 2.8 yalms from
    // them, where he stands again.
    turn(&mut world, 8.5);
    assert!((5.3..=5.5).contains(&z_of(&world)), "{}", z_of(&world));
    turn(&mut world, 9.0);
    turn(&mut world, 9.5);
    turn(&mut world, 10.0);
    assert!((9.14..=9.21).contains(&z_of(&world)), "{}", z_of(&world));
    world.sent(player);

    // Something comes after him: he stands, draws, says his line 0.66 s on, and hates no one back.
    if let Some(NetworkedActor::Npc { enmity, .. }) = world.instance.find_actor_mut(ambusher) {
        enmity.insert(kuplo, 1);
    }
    if let Some(NetworkedActor::Npc { enmity, state, .. }) = world.instance.find_actor_mut(kuplo) {
        enmity.insert(ambusher, 100);
        *state = NpcState::Hate;
    }
    turn(&mut world, 12.0);
    assert!(world.instance.held_npcs.contains(&kuplo));
    assert_eq!(state_of(&world), (NpcState::Follow, 0));
    let sent = world.sent(player);
    assert!(sent.iter().any(|message| {
        control_from(message, kuplo, |category| {
            matches!(category, ActorControlCategory::SetBattle { battle: true })
        })
    }));
    turn(&mut world, 12.7);
    assert_eq!(lines_of(&world.sent(player)), vec![1941]);
    // Every 8.64 s the next of his fight lines, 0.58 s after its ActionTimeline; none of his lines of the way.
    turn(&mut world, 20.75);
    turn(&mut world, 21.4);
    turn(&mut world, 29.4);
    turn(&mut world, 30.0);
    assert_eq!(lines_of(&world.sent(player)), vec![1942, 1943]);

    // The ambusher falls: he sheathes, says his first line and follows on.
    world.instance.actors.remove(&ambusher);
    turn(&mut world, 32.0);
    let sent = world.sent(player);
    assert_eq!(lines_of(&sent), vec![1937]);
    assert!(sent.iter().any(|message| {
        control_from(message, kuplo, |category| {
            matches!(category, ActorControlCategory::SetBattle { battle: false })
        })
    }));

    // He falls to another: it turns on his owner, and he's an escort no more.
    let other = world.enemy(ENEMY + 2, [1.0, 0.0, 9.0], 2589);
    if let Some(NetworkedActor::Npc { enmity, .. }) = world.instance.find_actor_mut(other) {
        enmity.insert(kuplo, 1);
    }
    escort::fell(&mut world.instance, kuplo);
    assert!(world.instance.escorts.is_empty());
    let Some(NetworkedActor::Npc { enmity, .. }) = world.instance.find_actor(other) else {
        panic!("it's there");
    };
    assert_eq!(enmity.get(&player), Some(&1));
    assert!(!enmity.contains_key(&kuplo));
}

/// Thornmarch (Hard) gone over again (Bob, 2026-12-04: "scruitinize every detail"). Vulnerability Up (1789) was one
/// whatever they had, and made no difference to what they took: retail's counted up (the effect and the status
/// carried 1, 2, 3 in Bob's Chronofoil capture a6893e03), and a Samurai with one took 1.20 times the others' from the
/// next two hits on everyone.
#[test]
fn vulnerability_up_counts_up_and_each_is_a_fifth_more() {
    use crate::server::action::status_as_taken;
    use crate::server::modifiers::{VULNERABILITY_UP, counted_taken_multiplier};
    use kawari::ipc::zone::DamageType;
    use kawari::ipc::zone::{TargetEffect, TargetEffectKind};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let given = TargetEffect(TargetEffectKind::GainEffect {
        unk1: 20,
        unk2: 0,
        param: 1,
        unk3: 0,
        effect_id: VULNERABILITY_UP,
        duration: 60.0,
    });
    for count in 1..=3 {
        let TargetEffectKind::GainEffect { param, unk1, .. } =
            status_as_taken(&mut world.instance, player, given).0
        else {
            panic!("not a status");
        };
        assert_eq!((param, unk1), (count, 20));
        world
            .instance
            .find_actor_mut(player)
            .and_then(|actor| actor.status_effects_mut())
            .unwrap()
            .add(VULNERABILITY_UP, param, 60.0, ObjectId(0));
    }
    let mut statuses = crate::StatusEffects::default();
    assert_eq!(counted_taken_multiplier(&statuses, DamageType::Magic), 1.0);
    for (count, times) in [(1, 1.2), (3, 1.6)] {
        statuses.add(VULNERABILITY_UP, count, 60.0, ObjectId(0));
        assert!((counted_taken_multiplier(&statuses, DamageType::Magic) - times).abs() < 0.001);
    }
}

/// The same going over: Thornmarch (Hard)'s king's 29206 fell on the second on his enmity list both times (the other
/// tank, at 20 and 54 to the first's 100), not on the one he was hitting; the script had it on his target. A
/// director's script is told an NPC's second (`info[layout].second_id`.)
#[test]
fn a_director_hears_the_second_an_npc_hates() {
    use crate::server::director::second_hated;
    let mut world = TestWorld::new();
    let first = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let second = world.player(PLAYER + 1, [1.0, 0.0, 0.0]);
    let third = world.player(PLAYER + 2, [2.0, 0.0, 0.0]);
    let king = world.enemy(ENEMY, [0.0, 0.0, 3.0], 335016);
    let hates = |world: &mut TestWorld, amounts: &[(ObjectId, u32)]| {
        if let Some(NetworkedActor::Npc { enmity, .. }) = world.instance.find_actor_mut(king) {
            enmity.clear();
            enmity.extend(amounts.iter().copied());
        }
        second_hated(&world.instance, world.instance.find_actor(king).unwrap())
    };
    assert_eq!(hates(&mut world, &[]), 0);
    assert_eq!(hates(&mut world, &[(first, 100)]), 0);
    assert_eq!(
        hates(&mut world, &[(first, 100), (second, 54), (third, 14)]),
        second.0
    );
    // One who's fallen isn't counted.
    if let Some(actor) = world.instance.find_actor_mut(second) {
        actor.get_common_spawn_mut().health_points = 0;
    }
    assert_eq!(
        hates(&mut world, &[(first, 100), (second, 54), (third, 14)]),
        third.0
    );
}

/// Bob's marks of 2026-12-04 at You Have Selected Regicide's barrier threshold ("the interaction with the Barrier
/// Threshold is non functional", "you shouldn't be able to interact with this unless kuplo kopp is nearby"): the
/// escort's owner hears where it is (`player:escort_within`), its lines come under its own name when their rows have
/// none (retail's NpcYells had 2359, ours 0), and sent away it fades, gets ActorControl 105 1.02 s on and is gone
/// after that, as retail's was in Bob's capture a6893e03 and Connor's af05916c.
#[test]
fn a_quest_s_escort_says_where_it_is_and_fades_when_sent_away() {
    use crate::{common::EscortLines, server::escort};
    use std::time::{Duration, Instant};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 3.0]);
    let kuplo = world.enemy(ENEMY, [0.0, 0.0, 0.0], 3883);
    if let Some(actor) = world.instance.find_actor_mut(kuplo) {
        actor.get_common_spawn_mut().name_id = 2359;
    }
    let lines = EscortLines {
        follow: vec![1937],
        ..Default::default()
    };
    let start = Instant::now();
    world
        .instance
        .escorts
        .insert(kuplo, escort::Escort::new(player, 4515258, lines, start));
    let mut turn = |world: &mut TestWorld, seconds: f32| {
        escort::update_with(
            &world.network,
            &mut world.instance,
            start + Duration::from_secs_f32(seconds),
            &mut |_| 0,
        );
    };

    // Where he is, once while he stands.
    turn(&mut world, 1.0);
    turn(&mut world, 2.0);
    let told: Vec<_> = world
        .sent(player)
        .into_iter()
        .filter_map(|message| match message {
            FromServer::QuestEscortAt(layout, position) => Some((layout, position.0.z)),
            _ => None,
        })
        .collect();
    assert_eq!(told, vec![(4515258, 0.0)]);
    // His line under his own name.
    turn(&mut world, 5.9);
    assert!(world.sent(player).iter().any(|message| matches!(
        message,
        FromServer::PacketSegment(segment, _) if matches!(
            segment.data,
            ServerZoneIpcData::NpcYell { name_id: 2359, npc_yell_id: 1937, .. }
        )
    )));

    // Sent away: he fades at once and is nobody's escort (nothing a quest brings out now goes for him.)
    escort::dismiss(
        &mut world.network.lock(),
        &mut world.instance,
        player,
        start + Duration::from_secs_f32(7.0),
    );
    assert!(world.sent(player).iter().any(|message| {
        control_from(message, kuplo, |category| {
            matches!(
                category,
                ActorControlCategory::FadeOut {
                    kind: 1,
                    unk: 0,
                    time: 100,
                    ..
                }
            )
        })
    }));
    assert_eq!(escort::of(&world.instance, player), None);
    // Still there a second on, with nothing more; then ActorControl 105, and gone.
    turn(&mut world, 8.0);
    assert!(world.instance.find_actor(kuplo).is_some());
    assert!(world.sent(player).is_empty());
    turn(&mut world, 8.05);
    assert!(world.sent(player).iter().any(|message| {
        control_from(message, kuplo, |category| {
            matches!(
                category,
                ActorControlCategory::Unknown { category: 105, .. }
            )
        })
    }));
    turn(&mut world, 8.2);
    assert!(world.instance.find_actor(kuplo).is_none());
    assert!(world.instance.escorts.is_empty());
}

/// Bob, 2026-12-05, of Thornmarch (Hard)'s pool, comets and rings: "the bots aren't told to leave the puddle, dodge the
/// tracking AoEs, or move in and out of the rings ... do fix this I want to try making the bots as intelligent as
/// possible". What a director names on the ground (`director:hazard`, `Instance::hazards`) is kept out of for as long
/// as it's there: a walk after someone in it stops at its edge, and one past it goes round (`dodge::keep_out`,
/// `party_bot::round_hazards`; the leaving itself is `dodge::Hazard::danger`, among the dangers.)
#[test]
fn the_party_s_walks_keep_out_of_what_lies_on_the_ground() {
    use crate::server::{dodge, party_bot::round_hazards};
    use std::time::{Duration, Instant};
    let mut world = TestWorld::new();
    let now = Instant::now();
    // The pool: 8 yalms round where 14626 stood, from its cast until it's hidden.
    world.instance.hazards.push(dodge::Hazard {
        key: 2002791,
        centre: Vec3A::new(0.0, 0.0, 0.0),
        radius: 8.0,
        until: now + Duration::from_secs_f32(20.63),
    });
    let hazards = dodge::hazards(&world.instance, now);
    assert_eq!(hazards.len(), 1);
    let from = Vec3A::new(0.0, 0.0, 14.0);
    // After the king in its middle: its edge, on the side come from.
    let goal = dodge::keep_out(Vec3A::new(0.0, 0.0, 1.0), from, &hazards);
    assert!((goal.z - 9.1).abs() < 0.01, "{goal}");
    // To the tower across it: round, no leg within its edge.
    let tower = Vec3A::new(0.0, 0.0, -12.5);
    let way = round_hazards(&world.instance.navmesh, None, &hazards, from, vec![tower]);
    assert!(way.len() > 2 && way.last() == Some(&tower), "{way:?}");
    let mut at = from;
    for point in &way {
        for step in 0..=10 {
            let on = at.lerp(*point, step as f32 / 10.0);
            assert!(!hazards[0].holds(on, 0.0), "{on} of {way:?}");
        }
        at = *point;
    }
    // Hidden: it's nothing any more.
    assert!(dodge::hazards(&world.instance, now + Duration::from_secs(21)).is_empty());
}

/// Bob's mark of 2026-12-05 at Thornmarch (Hard)'s third call: "the meteor part of it doesn't go off right ... the blue
/// circle stays ... it's that multi-layer AOE I keep dying on". His capture (zone-1796484543, both runs): the Duty
/// Finder's bots never went to the towers (`party_positions` was for Duty Support's members only, `party_npc`), each
/// tower showed nobody in it (map effect timeline 64, the blue ring) as they stepped out of the rings' markers, and
/// all four landed empty: four 29195 on everyone with 14622's first ring, 3721 to 0. A cue for everyone
/// (`PartyCue::everyone`) is taken by every bot; one without is still Duty Support's alone.
#[test]
fn a_cue_for_everyone_is_the_duty_finder_bots_too() {
    use crate::server::dodge::{AUTHORED_REACTION_SECONDS, PartyCue, RoleSpots, authored_spot};
    use std::time::Instant;
    let now = Instant::now();
    let cue = |everyone| PartyCue {
        spots: RoleSpots(vec![("tank".to_string(), glam::Vec2::new(0.0, -12.5))]),
        from: now,
        until: now + Duration::from_secs_f32(16.3),
        react: AUTHORED_REACTION_SECONDS,
        everyone,
    };
    let towers = cue(true);
    let lanes = cue(false);
    // A Player NPC (not Duty Support's) takes the towers' cue, and its spot.
    let taken = PartyCue::for_bot(Some(&towers), false);
    assert!(taken.is_some());
    let spot = authored_spot(&[], taken, &[], "tank", 0, now).map(|(at, _, _)| at);
    assert_eq!(spot, Some(glam::Vec2::new(0.0, -12.5)));
    // Not a Duty Support cue (the Stone Vigil's lanes): it goes by the shapes there, as players did.
    assert!(PartyCue::for_bot(Some(&lanes), false).is_none());
    // Duty Support's members take both.
    assert!(PartyCue::for_bot(Some(&lanes), true).is_some());
    assert!(PartyCue::for_bot(Some(&towers), true).is_some());
}

/// The Path Infernal's duty (Bob's Chronofoil capture d9454551 of 2026-12-06): an attack that lands while the player
/// has their dodge's status (3709) leaves its own effect on them and nothing else, and the director hears (`[27]`
/// alone in retail's results, then ActorControl 1543 from the player.) The helpers' scripts say so, the warnings and
/// the attacks they warn of are heard as they land (a helper has no layout ID), and the player's dodge gives the
/// status and ends the moment to dodge.
#[test]
fn a_dodged_attack_leaves_only_itself() {
    use crate::lua::EffectsBuilder;
    use crate::server::action::evaded_effects;
    use kawari::ipc::zone::{DamageType, TargetEffectKind};
    let evaded = evaded_effects(35044);
    assert_eq!(evaded.len(), 1);
    assert!(matches!(
        evaded[0].0,
        TargetEffectKind::ExecuteCombo {
            action_id: 35044,
            unk5: 128,
            ..
        }
    ));

    let lua = mlua::Lua::new();
    let constructor = lua
        .create_function(|_, ()| Ok(EffectsBuilder::default()))
        .unwrap();
    lua.globals().set("EffectsBuilder", constructor).unwrap();
    lua.globals()
        .set("DAMAGE_TYPE_MAGIC", DamageType::Magic)
        .unwrap();
    lua.globals()
        .set("DAMAGE_TYPE_BLUNT", DamageType::Blunt)
        .unwrap();
    lua.globals()
        .set("DAMAGE_TYPE_UNIQUE", DamageType::Unique)
        .unwrap();
    lua.load("function magicalDamage() return 100 end")
        .exec()
        .unwrap();
    let run = |folder: &str, script: &str| -> EffectsBuilder {
        let path = format!(
            "{}/../../resources/scripts/actions/{folder}/{script}.lua",
            env!("CARGO_MANIFEST_DIR")
        );
        lua.load(std::fs::read_to_string(&path).unwrap())
            .exec()
            .unwrap();
        let do_action: mlua::Function = lua.globals().get("doAction").unwrap();
        do_action.call((mlua::Value::Nil, false)).unwrap()
    };
    // What must be dodged: evaded with 3709, and heard when it lands.
    for (folder, script) in [
        ("350", "PathInfernalHelper_35044"),
        ("350", "PathInfernalHelper_35051"),
        ("360", "PathInfernalHelper_36051"),
        ("350", "PathInfernalHelper_35054"),
        ("350", "PathInfernalHelper_35090"),
    ] {
        let effects = run(folder, script);
        assert_eq!(effects.evaded_with, Some(3709), "{script}");
        assert!(effects.heard, "{script}");
    }
    // What can be stepped out of is evaded the same way, and nobody waits to hear of it.
    let spot = run("360", "PathInfernalHelper_36050");
    assert_eq!(spot.evaded_with, Some(3709));
    assert!(!spot.heard);
    // The warnings: status 3787 for 2.0 s, heard.
    for script in [
        "PathInfernalHelper_35045",
        "PathInfernalHelper_35052",
        "PathInfernalHelper_35055",
        "PathInfernalHelper_35091",
    ] {
        let warning = run("350", script);
        assert!(warning.heard, "{script}");
        assert!(warning.evaded_with.is_none(), "{script}");
        assert!(matches!(
            warning.effects[0].0,
            TargetEffectKind::GainEffect {
                effect_id: 3787,
                duration: 2.0,
                ..
            }
        ));
    }
    // The dodge itself: 3709 on the player for 2.0 s, 3711 gone.
    let dodge = run("339", "PathInfernalPlayer_33997");
    assert!(matches!(
        dodge.effects[0].0,
        TargetEffectKind::GainEffectSelf {
            effect_id: 3709,
            duration: 2.0,
            ..
        }
    ));
    assert_eq!(dodge.consumed_effects, [3711]);
}

/// The Whorleater (Hard) (Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09): Leviathan's head
/// under status 478 turns shots back (an Archer's auto-attack: `[28, 6]`, `[27, 2163]` and 562 water damage on the
/// Archer, between the hit and the combo marker), his tail under 477 turns spells back; a spell on the head isn't.
#[test]
fn leviathans_parts_turn_the_wrong_attacks_back() {
    use crate::server::action::reflect_attack;
    use kawari::ipc::zone::{DamageElement, DamageKind, DamageType};

    let mut world = TestWorld::new();
    let archer = world.player(PLAYER, [0.0, 0.0, 10.0]);
    let head = world.enemy(0x4000_0002, [0.0, 0.0, -19.6], 258511);
    let tail = world.enemy(0x4000_0003, [14.6, 0.0, -13.0], 258511);
    for (part, status) in [(head, 478), (tail, 477)] {
        world
            .instance
            .find_actor_mut(part)
            .unwrap()
            .status_effects_mut()
            .unwrap()
            .add(status, 100, 0.0, part);
    }
    let class_job = |world: &mut TestWorld, job: u8| {
        world
            .instance
            .find_actor_mut(archer)
            .unwrap()
            .get_common_spawn_mut()
            .classjob_id = job;
    };
    {
        let common = world
            .instance
            .find_actor_mut(archer)
            .unwrap()
            .get_common_spawn_mut();
        common.max_health_points = 5000;
        common.health_points = 5000;
    }
    let hit = |damage_type: DamageType| {
        vec![
            TargetEffect(TargetEffectKind::Damage {
                damage_kind: DamageKind::default(),
                damage_type,
                damage_element: DamageElement::Unaspected,
                bonus_percent: 0,
                unk3: 0,
                unk4: 0,
                amount: 120,
            }),
            TargetEffect(TargetEffectKind::ExecuteCombo {
                sequence: 0,
                unk2: 0,
                unk3: 0,
                unk4: 0,
                unk5: 0,
                action_id: 8,
            }),
        ]
    };
    let health = |world: &TestWorld| {
        world
            .instance
            .find_actor(archer)
            .unwrap()
            .get_common_spawn()
            .health_points
    };

    // An Archer's shot (auto-attack 8) on the head.
    class_job(&mut world, 5);
    let mut effects = hit(DamageType::Piercing);
    reflect_attack(&mut world.instance, archer, head, 8, None, &mut effects);
    assert_eq!(effects.len(), 5);
    assert!(matches!(
        effects[1].0,
        TargetEffectKind::Unknown {
            magic: 28,
            value: 6,
            ..
        }
    ));
    assert!(matches!(
        effects[2].0,
        TargetEffectKind::ExecuteCombo {
            action_id: 2163,
            ..
        }
    ));
    assert!(matches!(
        effects[3].0,
        TargetEffectKind::Damage {
            amount: 562,
            unk4: 0xA0,
            ..
        }
    ));
    assert!(matches!(
        effects[4].0,
        TargetEffectKind::ExecuteCombo { action_id: 8, .. }
    ));
    assert_eq!(health(&world), 5000 - 562);

    // The same shot on the tail, and a Thaumaturge's spell (reach 25) on the head: nothing turned back.
    let mut effects = hit(DamageType::Piercing);
    reflect_attack(&mut world.instance, archer, tail, 8, None, &mut effects);
    assert_eq!(effects.len(), 2);
    class_job(&mut world, 7);
    let mut effects = hit(DamageType::Magic);
    reflect_attack(
        &mut world.instance,
        archer,
        head,
        142,
        Some(25),
        &mut effects,
    );
    assert_eq!(effects.len(), 2);
    // That spell on the tail is (472.)
    let mut effects = hit(DamageType::Magic);
    reflect_attack(
        &mut world.instance,
        archer,
        tail,
        142,
        Some(25),
        &mut effects,
    );
    assert!(matches!(
        effects[3].0,
        TargetEffectKind::Damage { amount: 472, .. }
    ));
    assert_eq!(health(&world), 5000 - 562 - 472);
}

/// The Whorleater (Hard): Leviathan's head and tail have one health (`director:share_health`), whichever is hit; the
/// captures' samples of the two agreed whenever both were seen.
#[test]
fn leviathans_head_and_tail_share_their_health() {
    use crate::server::action::share_health;

    let mut world = TestWorld::new();
    world.player(PLAYER, [0.0, 0.0, 10.0]);
    let head = world.enemy(0x4000_0002, [0.0, 0.0, -19.6], 258511);
    let tail = world.enemy(0x4000_0003, [14.6, 0.0, -13.0], 258511);
    world.instance.shared_health.push((head, tail));
    let set = |world: &mut TestWorld, who: ObjectId, hp: u32| {
        world
            .instance
            .find_actor_mut(who)
            .unwrap()
            .get_common_spawn_mut()
            .health_points = hp;
    };
    let health = |world: &TestWorld, who: ObjectId| {
        world
            .instance
            .find_actor(who)
            .unwrap()
            .get_common_spawn()
            .health_points
    };
    set(&mut world, tail, 200_000);
    share_health(world.network.clone(), &mut world.instance, tail);
    assert_eq!(health(&world, head), 200_000);
    set(&mut world, head, 150_000);
    share_health(world.network.clone(), &mut world.instance, head);
    assert_eq!(health(&world, tail), 150_000);
    // An NPC with no partner is left alone.
    let other = world.enemy(0x4000_0004, [0.0, 0.0, 0.0], 6317);
    share_health(world.network.clone(), &mut world.instance, other);
    assert_eq!(health(&world, other), 6317);
}

/// The Whorleater (Hard)'s barge knocks everyone along it as Leviathan comes up (the Knockback sheet's rows 31 and 32,
/// direction 1: the way the knocker faces, turned 0 or 180 degrees; Bob's Chronofoil captures of 2026-12-09): a bot is
/// thrown north by 1938's row 32 from a knocker facing south, south by 1937's row 31.
#[test]
fn the_barge_knocks_everyone_the_way_its_knocker_faces() {
    use crate::server::action::knocked_along;

    let here = Vec3A::new(3.0, 0.0, 2.0);
    let north = knocked_along(0.0, 180, here, 25.0);
    assert!(
        (north.x - 3.0).abs() < 0.01 && (north.z - (2.0 - 25.0)).abs() < 0.01,
        "{north:?}"
    );
    let south = knocked_along(0.0, 0, here, 25.0);
    assert!(
        (south.x - 3.0).abs() < 0.01 && (south.z - 27.0).abs() < 0.01,
        "{south:?}"
    );
}

/// Bob's mark of 2026-12-13 (server capture zone-1797154305): "Through the Maelstrom is still in my Quest Log as an
/// active quest despite it being completed, and turned in". He had it (1363) in journal slot 0 and Legacy of Allag
/// (1709) in slot 1. Finishing 1363, Kawari moved 1709 up to slot 0 and sent the whole journal again
/// (QuestActiveList: 1709, then 29 empty slots); the client kept 1363 in slot 0, where the list had another quest,
/// and emptied slot 1, so it showed the finished quest and had lost the one underway. Retail never sends that list
/// after login: it empties the one slot (UpdateQuest with nothing in it, then FinishQuest), leaves every other
/// quest in its slot (62 of 417 emptied below a slot in use, none moved), and puts the next quest accepted in the
/// first empty slot (418 of 418, 50 of them into such a gap; 70 Chronofoil captures.)
#[test]
fn a_finished_quest_leaves_the_others_in_their_journal_slots() {
    use crate::zone_connection::PersistentQuest;
    use crate::zone_connection::quest::{clear_quest_slot, place_quest, tracked_slots};
    let quest = |id| PersistentQuest {
        id,
        sequence: 255,
        variables: [0; 6],
        accept_class_job: 24,
    };
    let ids = |journal: &Vec<PersistentQuest>| journal.iter().map(|q| q.id).collect::<Vec<_>>();
    let tracked = |journal: &Vec<PersistentQuest>| {
        tracked_slots(journal)
            .iter()
            .filter(|slot| slot.active)
            .map(|slot| slot.quest_index)
            .collect::<Vec<_>>()
    };

    let mut journal = Vec::new();
    assert_eq!(place_quest(&mut journal, quest(1363)), 0);
    assert_eq!(place_quest(&mut journal, quest(1709)), 1);
    // Through the Maelstrom done: its slot is empty, Legacy of Allag still in slot 1 (what the client has too.)
    clear_quest_slot(&mut journal, 0);
    assert_eq!(ids(&journal), vec![0, 1709]);
    assert_eq!(tracked(&journal), vec![1]);
    // The Great Divide, accepted next, takes the gap.
    assert_eq!(place_quest(&mut journal, quest(1442)), 0);
    assert_eq!(ids(&journal), vec![1442, 1709]);
    assert_eq!(tracked(&journal), vec![0, 1]);
    // The last slot emptied isn't kept, nor the gaps before it then.
    assert_eq!(place_quest(&mut journal, quest(1200)), 2);
    clear_quest_slot(&mut journal, 1);
    clear_quest_slot(&mut journal, 2);
    assert_eq!(ids(&journal), vec![1442]);
    clear_quest_slot(&mut journal, 0);
    assert!(journal.is_empty());
    // (A slot that isn't there: nothing.)
    clear_quest_slot(&mut journal, 4);
    assert!(journal.is_empty());
    // Only five are tracked, the first five in use.
    for id in 1..=7 {
        place_quest(&mut journal, quest(id));
    }
    clear_quest_slot(&mut journal, 1);
    assert_eq!(tracked(&journal), vec![0, 2, 3, 4, 5]);
}

/// Bob's run of The Whorleater (Hard) on 2026-12-12 (the first of builds 1a75e63 to 9249800; server capture
/// zone-1797067401), read with `npc-audit 281 --run` and against retail's packets action by action:
///
/// * "the action effect to slam on the barge doesn't move anyone like it does in retail": the barge's knock (1938,
///   1937) is a Knockback and nothing else on all eight of the party (AoeEffect8, 111 of 112 in 14 uses, as far as
///   25.2 yalms from the knocker), where the Action row has no area: Kawari's knocker threw itself, twice. It's a
///   circle round its user now (`action_areas.json`'s `circles`), and a throw is an attack (`is_hostile_effect`,
///   tested in `action.rs`.)
/// * Leviathan's head swung once in 140 s and his tail twice (retail's 107 and 126 in seven pulls): `fixed` took
///   them out of the pass that notes where each NPC's target stands, so nothing was ever in their reach
///   (`target_place`.)
/// * "unexpected wipe despite no trigger justifying it": Bob's own character fell (HP 0 as 1860 landed for 1371 on
///   his 941), the one player, so the wipe was the rule's. He was at 941 of 3721 because the healer's last heal was
///   19.7 s before: with the head and the tail both under nothing was "fighting the party", and the bots stood as
///   after a fight (`heals_between`.)
#[test]
fn the_whorleaters_knock_swings_and_heals_under_the_barge() {
    use crate::gamedata::{ActionInfo, AreaShape};
    use crate::server::action::in_area;
    use crate::server::npc_behavior::{stays_put, target_place};
    use crate::server::party_bot::heals_between;

    // The knock: everyone aboard.
    let areas: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string("../../resources/data/action_areas.json").unwrap(),
    )
    .unwrap();
    for action in ["1937", "1938"] {
        assert_eq!(areas["circles"][action].as_f64(), Some(60.0), "{action}");
    }
    let knock = ActionInfo {
        cast_type: 2,
        effect_range: 60,
        range: 0,
        can_target_hostile: true,
        primary_cost_type: 0,
        primary_cost_value: 0,
        x_axis_modifier: 0,
        cone_angle: 90.0,
        donut_hole: 0.5,
    };
    let shape = knock.area_shape().unwrap();
    assert!(matches!(
        shape,
        AreaShape::Circle {
            on_target: false,
            ..
        }
    ));
    let knocker = glam::Vec3A::new(-1.21, 0.03, -3.32);
    // (Retail's furthest: 25.2 yalms off, at the barge's far end.)
    for at in [[-14.5, -17.2], [-6.8, 17.4], [13.0, 7.1]] {
        let at = glam::Vec3A::new(at[0], 0.0, at[1]);
        assert!(in_area(shape, knocker, 0.0, knocker, at, 0.0));
    }

    // His swings: one that stays put has its target's place noted all the same.
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [3.0, 0.0, -10.0]);
    let head = world.enemy(ENEMY, [0.03, 0.0, -19.64], 2663);
    if let Some(NetworkedActor::Npc {
        timeline,
        navmesh_target,
        ..
    }) = world.instance.find_actor_mut(head)
    {
        *timeline = whorleater_timeline("Head_2663");
        *navmesh_target = Some(crate::server::actor::NpcTarget::Actor(player));
    }
    let instance = &world.instance;
    let actor = instance.find_actor(head).unwrap();
    assert!(stays_put(actor));
    let place = target_place(actor, |id| {
        instance
            .find_actor(id)
            .map(|target| target.get_common_spawn().position.0)
    });
    assert_eq!(place, Some((player, glam::Vec3A::new(3.0, 0.0, -10.0))));
    // (After no one, or after someone who's gone: nothing to note.)
    assert_eq!(target_place(actor, |_| None), None);
    assert_eq!(
        target_place(instance.find_actor(player).unwrap(), |_| Some(
            glam::Vec3A::ZERO
        )),
        None
    );

    // The healer, with nothing to hit and the fight not over: its heal on the lowest below its line, or its area
    // heal when enough are hurt; nothing when it may not (not a healer, its last heal not done, busy, no such fight.)
    let patient = ObjectId(PLAYER);
    assert_eq!(
        heals_between(true, None, Some(24284), Some(patient)),
        Some((24284, Some(patient), false))
    );
    assert_eq!(
        heals_between(true, Some(24286), Some(24284), Some(patient)),
        Some((24286, None, true))
    );
    assert_eq!(heals_between(true, None, Some(24284), None), None);
    assert_eq!(heals_between(true, None, None, Some(patient)), None);
    assert_eq!(
        heals_between(false, Some(24286), Some(24284), Some(patient)),
        None
    );
}

/// Sastasha's trash had no timelines until 2026-12-11 (`questkit npc-audit 1036`: "no timeline, though retail's
/// used..."): every one swung 870 every 3 s and nothing else, where retail's used a weaponskill every 7 to 13 s (9, 31
/// or 97), 872 or 873 for some, 1038 its 2.2 s cast 588 once a fight and 1036 status 125 on itself (101). Each has
/// one now, from the 5 captures' lives.
#[test]
fn sastashas_trash_fights_as_retails_did() {
    let timeline = |base: u32| -> kawari::common::Timeline {
        serde_json::from_str(
            &std::fs::read_to_string(format!(
                "../../resources/timelines/SastashaTrash_{base}.json"
            ))
            .unwrap(),
        )
        .unwrap()
    };
    for (base, auto, action, every) in [
        (981, 870, 9, 10.7),
        (983, 870, 31, 8.6),
        (984, 873, 97, 7.6),
        (1036, 873, 97, 8.6),
        (1038, 870, 588, 120.0),
    ] {
        let timeline = timeline(base);
        assert_eq!(timeline.autoattack_action_id, auto, "{base}");
        let rotation = timeline.rotation.as_ref().unwrap();
        let entry = rotation
            .actions
            .iter()
            .find(|entry| entry.action == action)
            .unwrap();
        assert_eq!(entry.every, Some(every), "{base}");
        assert!(!entry.first_uses.is_empty(), "{base}");
        assert!(timeline.recorded_amounts.contains_key(&auto), "{base}");
    }
    // Those that only swing: 872, not the default's 870.
    for base in [982, 1034, 1037] {
        assert_eq!(timeline(base).autoattack_action_id, 872);
        assert!(timeline(base).rotation.is_none());
    }
    // 1036's 101 about half the fights, once; 1038's cast keeps him standing its 2.6 s.
    let buff = timeline(1036);
    let buff = &buff.rotation.as_ref().unwrap().actions[1];
    assert_eq!(
        (buff.action, buff.every, buff.chance),
        (101, Some(120.0), Some(0.53))
    );
    assert_eq!(timeline(1038).animation_locks.get(&588), Some(&2.6));
    for script in ["001/SastashaTrash_00101.lua", "005/SastashaTrash_00588.lua"] {
        assert!(
            std::path::Path::new(&format!("../../resources/scripts/actions/{script}")).exists(),
            "{script}"
        );
    }
}

fn whorleater_timeline(base: &str) -> kawari::common::Timeline {
    serde_json::from_str(
        &std::fs::read_to_string(format!(
            "../../resources/timelines/WhorleaterHard{base}.json"
        ))
        .unwrap(),
    )
    .unwrap()
}

/// Bob's run of 2026-12-10 (The Whorleater (Hard)): "so many mistakes with the bosses positioning, and how it moves".
/// Retail's Leviathan, head and tail, sent no ActorMove in seven pulls (Bob's Chronofoil captures 1890bb0c, 2f153964
/// and a992d4c2), struck whoever he fought anywhere on the barge (26.6 and 29.2 yalms off), carried locks of 2.1 with
/// his auto-attacks and swung on a clock of his own (5.08 s; 2.1 after the pull, 2.54 after 2165, 11.0 after 1860, the
/// tail's 2.63 after 2164); Kawari's head walked onto the barge after the bots, turning all the while, and swung every
/// 3 s from 9 s in with a lock of 0.1. The Gyre Spumes never moved and burst as they fell.
#[test]
fn leviathan_stays_put_and_swings_on_retails_clock() {
    let head = whorleater_timeline("Head_2663");
    let tail = whorleater_timeline("Tail_2694");
    for (part, timeline) in [("head", &head), ("tail", &tail)] {
        assert!(timeline.fixed, "{part}");
        assert!(timeline.attack_range >= 29.2, "{part}");
        assert_eq!(
            timeline.auto_attack.as_ref().map(|clock| clock.every),
            Some(5.08),
            "{part}"
        );
        assert_eq!(
            timeline.animation_locks.get(&timeline.autoattack_action_id),
            Some(&2.1),
            "{part}"
        );
    }
    let clock = head.auto_attack.as_ref().unwrap();
    assert_eq!(clock.first, Some(2.1));
    assert_eq!(clock.after.get(&2165), Some(&2.54));
    assert_eq!(clock.after.get(&1860), Some(&11.0));
    assert_eq!(
        tail.auto_attack.as_ref().unwrap().after.get(&2164),
        Some(&2.63)
    );
    for (action, lock) in [
        (1855, 3.1),
        (1858, 3.1),
        (1860, 5.1),
        (1867, 3.1),
        (1872, 10.1),
        (1876, 3.1),
        (2165, 0.6),
    ] {
        assert_eq!(head.animation_locks.get(&action), Some(&lock), "{action}");
    }
    let spume = whorleater_timeline("GyreSpume_2693");
    assert!(spume.fixed);
    let dying = spume.dying_action.as_ref().unwrap();
    assert_eq!((dying.action, dying.death_after), (1871, 3.02));
}

/// The clock's swing goes off when it's due, to the task tick, not on the half-second tick after: retail's 5.08 s.
#[test]
fn an_auto_attack_on_retails_clock_swings_when_due() {
    use crate::server::npc_behavior::swing_in;
    use std::time::Instant;
    let now = Instant::now();
    let tick = Duration::from_millis(500);
    assert_eq!(swing_in(None, now, tick), None);
    assert_eq!(
        swing_in(Some(now + Duration::from_millis(300)), now, tick),
        Some(Duration::from_millis(300))
    );
    assert_eq!(
        swing_in(Some(now + Duration::from_millis(700)), now, tick),
        None
    );
    assert_eq!(
        swing_in(Some(now - Duration::from_millis(200)), now, tick),
        Some(Duration::ZERO)
    );
}

/// His own actions put his next swing off (2.54 s after 2165), and his director's word on it (`auto_attack_in`) calls
/// off a swing already on its way: retail's 1867 came alone 5.08 s after his last swing, in its place.
#[test]
fn leviathans_actions_and_director_set_his_next_swing() {
    use crate::server::npc_behavior::{auto_attack_after_action, set_auto_attack_due};
    use crate::server::task::QueuedTaskData;
    use kawari::{
        common::ObjectTypeId,
        ipc::zone::{ActionRequest, ActionType},
    };
    use std::time::Instant;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let head = world.enemy(ENEMY, [0.0, 0.0, -19.6], 258511);
    if let Some(NetworkedActor::Npc { timeline, .. }) = world.instance.find_actor_mut(head) {
        *timeline = whorleater_timeline("Head_2663");
    }
    let now = Instant::now();
    auto_attack_after_action(&mut world.instance, head, 2165, now);
    assert_eq!(
        world.instance.auto_attack_due.get(&head).copied(),
        Some(now + Duration::from_secs_f32(2.54))
    );
    // (One with nothing of its own leaves the clock be.)
    auto_attack_after_action(
        &mut world.instance,
        head,
        1876,
        now + Duration::from_secs(1),
    );
    assert_eq!(
        world.instance.auto_attack_due.get(&head).copied(),
        Some(now + Duration::from_secs_f32(2.54))
    );
    world.instance.insert_task(
        crate::ClientId::default(),
        head,
        Duration::from_millis(300),
        QueuedTaskData::CastAction {
            request: ActionRequest {
                action_id: 1853,
                action_type: ActionType::Action,
                target: ObjectTypeId {
                    object_id: player,
                    ..Default::default()
                },
                ..Default::default()
            },
            interruptible: false,
        },
    );
    let later = Instant::now() + Duration::from_secs(4);
    set_auto_attack_due(&mut world.instance, head, later);
    assert_eq!(
        world.instance.auto_attack_due.get(&head).copied(),
        Some(later)
    );
    assert!(world.instance.find_tasks(head).is_empty());
}

/// A Gyre Spume at 0 HP bursts first (SetMode `[2, 2]`, its own 1871) and dies 3.02 s after, as retail's 28 did;
/// Kawari's died at once and a hidden helper burst for it.
#[test]
fn a_gyre_spume_bursts_as_it_falls_and_dies_after() {
    use crate::server::actor::kill_actor;
    use crate::server::task::QueuedTaskData;
    use kawari::common::CharacterMode;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let spume = world.enemy(ENEMY, [-8.0, 0.0, -13.0], 8129);
    if let Some(NetworkedActor::Npc {
        timeline,
        spawn,
        enmity,
        ..
    }) = world.instance.find_actor_mut(spume)
    {
        *timeline = whorleater_timeline("GyreSpume_2693");
        spawn.common.health_points = 0;
        enmity.insert(player, 1);
    }
    world.sent(player);
    kill_actor(world.network.clone(), &mut world.instance, spume);
    assert!(world.instance.dying.contains(&spume));
    let sent = world.sent(player);
    assert!(sent.iter().any(|message| control_from(message, spume, |c| {
        matches!(
            c,
            ActorControlCategory::SetMode {
                mode: CharacterMode::Dead,
                mode_arg: 2
            }
        )
    })));
    assert!(
        !sent.iter().any(|message| control_from(message, spume, |c| {
            matches!(c, ActorControlCategory::Kill { .. })
        }))
    );
    let tasks = world.instance.find_tasks(spume);
    assert!(tasks.iter().any(|task| matches!(&task.data,
        QueuedTaskData::CastAction { request, .. } if request.action_id == 1871 && request.target.object_id == spume)));
    let dies = tasks
        .iter()
        .find(|task| matches!(task.data, QueuedTaskData::FinishDying))
        .expect("its death to come");
    let after = dies
        .point
        .saturating_duration_since(std::time::Instant::now());
    assert!(
        after > Duration::from_millis(2900) && after <= Duration::from_millis(3020),
        "{after:?}"
    );
    // Its death, when it comes.
    kill_actor(world.network.clone(), &mut world.instance, spume);
    assert!(!world.instance.dying.contains(&spume));
    assert!(
        world
            .sent(player)
            .iter()
            .any(|message| control_from(message, spume, |c| {
                matches!(c, ActorControlCategory::Kill { .. })
            }))
    );
}

/// Retail's wavetooth Sahagin cast 2214 (range 25) at its target 18 to 22 yalms off as it came, standing for each
/// cast; Kawari's walked all the way to the tank first. What reaches from where it stands is what it may use.
#[test]
fn an_enemy_casts_what_reaches_from_where_it_stands() {
    use crate::server::npc_behavior::reaching_rotation;
    let rotation = whorleater_timeline("Wavetooth_2691").rotation.unwrap();
    // The Action sheet's ranges (the harness, 2026-12-10): 2214 25, 1875 0 (round itself), 1865 50.
    let range = |action| match action {
        2214 => 25,
        1865 => 50,
        _ => 0,
    };
    let from = |distance| -> Vec<u32> {
        reaching_rotation(&rotation, range, distance, 0.5, 0.5)
            .actions
            .iter()
            .map(|entry| entry.action)
            .collect()
    };
    assert_eq!(from(20.0), vec![2214, 1865]);
    assert_eq!(from(40.0), vec![1865]);
    assert!(from(60.0).is_empty());
}

/// Retail's Leviathan's body (The Whorleater (Hard)'s 2695) appeared at once (Appear `[0, 0]`) and untargetable.
#[test]
fn an_npc_can_appear_without_a_fade_and_stay_untargetable() {
    use crate::server::director::{PendingAppearance, update_appearances};
    use std::time::Instant;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let body = world.enemy(ENEMY, [-7.0, 0.0, -19.7], 252867);
    world.instance.untargetable_npcs.insert(body);
    let now = Instant::now();
    world.instance.pending_appearances.push(PendingAppearance {
        at: now,
        layout_id: 0,
        action_timeline: 0,
        actor: Some(body),
        fade_in: false,
        targetable: false,
        after_shown: None,
    });
    world.sent(player);
    update_appearances(&mut world.network.lock(), &mut world.instance, now);
    let sent = world.sent(player);
    assert!(sent.iter().any(|message| control_from(message, body, |c| {
        matches!(
            c,
            ActorControlCategory::Appear {
                fade_in: false,
                action_timeline: 0
            }
        )
    })));
    assert!(!sent.iter().any(|message| control_from(message, body, |c| {
        matches!(c, ActorControlCategory::SetTargetable { .. })
    })));
    assert!(world.instance.untargetable_npcs.contains(&body));
}

/// Bob's run of 2026-12-10: two tank bots in stance took Leviathan's head from each other every 1.5 s (18 SetTargets
/// to retail's 2 a pull); retail's off-tank stayed at 4 to 7 % of the top. One tank's stance doesn't count on an enemy
/// another tank of its party holds, and it leaves that one to them.
#[test]
fn a_tank_bot_leaves_another_tanks_enemy_to_them() {
    use crate::server::action::off_tank_on;
    use crate::server::party_bot::{BotRole, held_by_another_tank};
    use std::collections::HashSet;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let main = world.player_npc(PLAYER + 1, player, [0.0, 0.0, -10.0]);
    let off = world.player_npc(PLAYER + 2, player, [2.0, 0.0, -10.0]);
    for bot in [main, off] {
        world.instance.party_bots.get_mut(&bot).unwrap().role = BotRole::Tank;
    }
    let head = world.enemy(ENEMY, [0.0, 0.0, -19.6], 258511);
    if let Some(NetworkedActor::Npc { enmity, .. }) = world.instance.find_actor_mut(head) {
        enmity.insert(main, 1000);
        enmity.insert(off, 60);
    }
    assert!(off_tank_on(&world.instance, off, head));
    assert!(!off_tank_on(&world.instance, main, head));
    let tanks: HashSet<_> = [main, off].into_iter().collect();
    assert!(held_by_another_tank(Some(main), off, &tanks));
    assert!(!held_by_another_tank(Some(main), main, &tanks));
    assert!(!held_by_another_tank(Some(player), off, &tanks));
    assert!(!held_by_another_tank(None, off, &tanks));
}

/// A director's Appear counts from when the NPC's spawn reached the clients (retail's adds 0.80 s after their SpawnNpc,
/// Leviathan's tail 0.62 to 0.93): Kawari's counted from the director's spawn on the half-second tick, its adds came
/// 0.5 s after their SpawnNpc, and its tail's Appear went before its SpawnNpc and was lost (Bob's run of 2026-12-10.)
#[test]
fn a_directors_appear_waits_for_the_spawn_to_go_out() {
    use crate::server::director::{PendingAppearance, update_appearances};
    use std::time::Instant;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let tail = world.enemy(ENEMY, [14.6, 0.0, -13.0], 258511);
    world.instance.untargetable_npcs.insert(tail);
    let now = Instant::now();
    world.instance.pending_appearances.push(PendingAppearance {
        at: now,
        layout_id: 0,
        action_timeline: 142,
        actor: Some(tail),
        fade_in: true,
        targetable: true,
        after_shown: Some(Duration::from_secs_f32(0.63)),
    });
    world.sent(player);
    let appeared = |world: &mut TestWorld| {
        world.sent(player).iter().any(|message| {
            control_from(message, tail, |c| {
                matches!(c, ActorControlCategory::Appear { .. })
            })
        })
    };
    // Not sent to anyone yet: it waits.
    update_appearances(&mut world.network.lock(), &mut world.instance, now);
    assert!(!appeared(&mut world));
    // Sent 0.3 s ago: not yet.
    world
        .instance
        .shown_at
        .insert(tail, now - Duration::from_millis(300));
    update_appearances(&mut world.network.lock(), &mut world.instance, now);
    assert!(!appeared(&mut world));
    // 0.63 s after it went out.
    update_appearances(
        &mut world.network.lock(),
        &mut world.instance,
        now + Duration::from_millis(340),
    );
    assert!(appeared(&mut world));
    assert!(world.instance.pending_appearances.is_empty());
}

/// The Striking Tree (Hard), built from Bob's Chronofoil capture a36714ff of 2026-12-15 (no run of his on the server
/// yet): what its fight needed of the server that wasn't there. Ramuh's 2281 ties two of the party with Causality
/// (514), and each action either uses costs them 600, shown by an ActorControl 1541 `[514, 600, 0xE0000000,
/// 0xFFFFFFFF]` from them (69 of 69): `Instance::action_tolls`, paid where an action begins; the toll is over once
/// the status is gone, and a party bot with it holds its actions (the capturing player's own under it felled them
/// twice.) His 2280's Terror (66) keeps its bearer from moving or acting, and went as his helpers' 2277 or 2278 or
/// his own 2274 landed on them (seven of seven; an arbiter's 2282 on one ended nothing): `Instance::hit_ends`.
#[test]
fn causality_costs_an_action_and_his_lightning_ends_terror() {
    const CAUSALITY: u16 = 514;
    const TERROR: u16 = 66;
    let hp_of = |world: &TestWorld, id: ObjectId| {
        world
            .instance
            .find_actor(id)
            .unwrap()
            .get_common_spawn()
            .health_points
    };
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 4.0, 290.0]);
    let bot = world.player_npc(BOT, player, [2.0, 4.0, 290.0]);
    for id in [player, bot] {
        let actor = world.instance.find_actor_mut(id).unwrap();
        actor.get_common_spawn_mut().health_points = 5000;
        actor
            .status_effects_mut()
            .unwrap()
            .add(CAUSALITY, 0, 0.0, ObjectId(0xE000_0000));
        world.instance.action_tolls.insert((id, CAUSALITY), 600);
    }
    assert!(
        modifiers::holds_actions(
            world
                .instance
                .find_actor(bot)
                .unwrap()
                .status_effects()
                .unwrap()
        ),
        "a bot under Causality uses no action"
    );

    world.sent(player);
    pay_action_tolls(&world.network, &mut world.instance, player);
    assert_eq!(hp_of(&world, player), 4400, "600 with the action");
    assert_eq!(hp_of(&world, bot), 5000, "and only its user's");
    let shown = world
        .sent(player)
        .iter()
        .map(|message| format!("{message:?}"))
        .any(|text| {
            text.contains("DamageFlyingText")
                && text.contains("unk1: 514")
                && text.contains("amount: 600")
        });
    assert!(shown, "shown as retail's 1541 [514, 600]");

    // A cast pays as its bar starts (retail's 600 came with the ActorCast, also for a cast cancelled after) and not
    // again as it lands; an instant pays with its use, also the same spell after a cast of it was cancelled.
    toll_as_an_action_begins(&world.network, &mut world.instance, player, 119, true);
    assert_eq!(hp_of(&world, player), 3800, "at the bar's start");
    toll_as_an_action_lands(&world.network, &mut world.instance, player, 119);
    assert_eq!(hp_of(&world, player), 3800, "once a cast");
    toll_as_an_action_begins(&world.network, &mut world.instance, player, 119, true);
    assert_eq!(hp_of(&world, player), 3200, "a cancelled cast had paid");
    toll_as_an_action_begins(&world.network, &mut world.instance, player, 119, false);
    toll_as_an_action_lands(&world.network, &mut world.instance, player, 119);
    assert_eq!(hp_of(&world, player), 2600, "an instant with its use");
    world
        .instance
        .find_actor_mut(player)
        .unwrap()
        .get_common_spawn_mut()
        .health_points = 4400;

    // The status gone (one of the pair has Surge Protection): the next action is free, and the toll forgotten.
    world
        .instance
        .find_actor_mut(player)
        .unwrap()
        .status_effects_mut()
        .unwrap()
        .remove(CAUSALITY);
    pay_action_tolls(&world.network, &mut world.instance, player);
    assert_eq!(hp_of(&world, player), 4400);
    assert!(
        !world
            .instance
            .action_tolls
            .contains_key(&(player, CAUSALITY))
    );
    assert!(world.instance.action_tolls.contains_key(&(bot, CAUSALITY)));

    // Terror: nothing of its bearer's until it ends, and it ends with a hit of the actions the director named.
    world
        .instance
        .find_actor_mut(bot)
        .unwrap()
        .status_effects_mut()
        .unwrap()
        .add(TERROR, 0, 40.0, ObjectId(0xE000_0000));
    let statuses = world
        .instance
        .find_actor(bot)
        .unwrap()
        .status_effects()
        .unwrap();
    assert!(modifiers::is_incapacitated(statuses));
    assert!(modifiers::is_rooted(statuses));
    world.instance.hit_ends.insert(2278, vec![TERROR]);
    let losing_terror = |world: &TestWorld| {
        world
            .instance
            .queued_tasks
            .iter()
            .filter(|task| {
                task.from_actor_id == bot
                    && matches!(
                        task.data,
                        crate::server::task::QueuedTaskData::LoseStatusEffect { effect_id, .. }
                            if effect_id == TERROR
                    )
            })
            .count()
    };
    end_statuses_a_hit_ends(&mut world.instance, bot, 2282);
    assert_eq!(losing_terror(&world), 0, "an arbiter's 2282 ends nothing");
    end_statuses_a_hit_ends(&mut world.instance, bot, 2278);
    assert_eq!(losing_terror(&world), 1, "his helper's 2278 does");
    end_statuses_a_hit_ends(&mut world.instance, player, 2278);
    assert_eq!(losing_terror(&world), 1, "on its bearer only");
}

/// As an NPC dies mid-cast retail sends CancelCast `[540, 1, action, 1]` for most and `[541, ...]` for some
/// (`cast_cut_codes.json`): The Striking Tree (Hard)'s Ramuh (2987), fallen mid-storm in Bob's Chronofoil capture
/// c121cda7 of 2026-12-15, his five helpers casting with him (2988) and ten of his arbiters (2989) sent 541; the
/// Copperbell Mines' second boss (the 540 the server always sent) didn't.
#[test]
fn a_caster_dying_cuts_its_cast_with_retails_number_for_it() {
    use crate::server::actor::cast_cut_at_death;
    for base in [2987, 2988, 2989] {
        assert_eq!(cast_cut_at_death(base), 541, "base {base}");
    }
    assert_eq!(cast_cut_at_death(1038), 540);
    assert_eq!(cast_cut_at_death(0), 540);
}

/// Retail's PrepareZoning by the warp's type (every one in Bob's Chronofoil captures, counted with the housing capture
/// b7cee495 of 2026-12-16): a ferry or a quest's move hides the character, a zone line doesn't and never fades, the
/// aethernet fades out with VFX 112, and 0x08 is there whenever the territory changes. Until then every warp but
/// Teleport, Return, a ticket and a porter's ride went out with nothing hidden and no flags.
#[test]
fn prepare_zoning_looks_as_retail_s_for_its_warp_type() {
    use crate::WarpInfo;
    use crate::server::zone::{ZoningLook, prepare_zoning_look, zoning_look};
    use kawari::common::WarpType;
    use kawari::ipc::zone::{PlayerVisibility, PrepareZoningFlag as Flag};

    let look = |hidden: u8, fade_out_length, flags: u8, vfx_id| ZoningLook {
        player_visibility: PlayerVisibility::from_repr(hidden).unwrap(),
        fade_out_length,
        flags: Flag::from_bits_retain(flags),
        vfx_id,
    };
    let zoning_look = |warp_type, same_zone| zoning_look(warp_type, same_zone).unwrap();
    // A ferry skipper into a ward (0x08), and from ward to ward (the same territory: 0).
    assert_eq!(zoning_look(WarpType::Normal, false), look(1, 1, 0x08, 0));
    assert_eq!(zoning_look(WarpType::Normal, true), look(1, 1, 0x00, 0));
    // A zone line into a ward, and the zone line's menu to another ward.
    assert_eq!(
        zoning_look(WarpType::Translate, false),
        look(0, 255, 0x08, 0)
    );
    assert_eq!(
        zoning_look(WarpType::Translate, true),
        look(0, 255, 0x00, 0)
    );
    // A city's aetheryte to its residential district, and an aethernet shard within a city.
    assert_eq!(
        zoning_look(WarpType::TownTranslate, false),
        look(2, 1, 0x0A, 112)
    );
    assert_eq!(
        zoning_look(WarpType::TownTranslate, true),
        look(2, 1, 0x02, 112)
    );
    // Teleport and Return, as before.
    assert_eq!(zoning_look(WarpType::Teleport, true), look(1, 1, 0x02, 0));
    assert_eq!(zoning_look(WarpType::Return, false), look(1, 1, 0x0A, 0));
    // Back from the dead, in a duty and home from the field.
    assert_eq!(
        zoning_look(WarpType::Resurrection, true),
        look(2, 1, 0x02, 113)
    );
    assert_eq!(
        zoning_look(WarpType::Resurrection, false),
        look(2, 1, 0x0A, 113)
    );
    // Into a duty and out of it.
    assert_eq!(
        zoning_look(WarpType::EnterInstanceContent, false),
        look(1, 1, 0x09, 0)
    );
    assert_eq!(
        zoning_look(WarpType::LeaveInstanceContent, false),
        look(1, 1, 0x0B, 0)
    );

    // Upstream's warps say their look themselves (Lua's WarpBuilder): taken at their word, but 0x08 still goes by the
    // territory. Upstream's aethernet says 0x02 whatever the destination; retail's had 0x0A to another territory.
    let aethernet = WarpInfo {
        warp_type: WarpType::TownTranslate,
        vfx_id: 112,
        player_visibility: PlayerVisibility::FadeOut,
        flags: Flag::UNK2,
        ..Default::default()
    };
    assert_eq!(
        prepare_zoning_look(&aethernet, false),
        look(2, 1, 0x0A, 112)
    );
    assert_eq!(prepare_zoning_look(&aethernet, true), look(2, 1, 0x02, 112));
    // Upstream's zone line says 0x08 always; from ward to ward it isn't there.
    let zone_line = WarpInfo {
        warp_type: WarpType::Translate,
        fade_out_length: 255,
        flags: Flag::PRESERVE_COMPANION,
        ..Default::default()
    };
    assert_eq!(prepare_zoning_look(&zone_line, true), look(0, 255, 0x00, 0));
    // A warp that names only its type gets the type's look.
    let teleport = WarpInfo {
        warp_type: WarpType::Teleport,
        ..Default::default()
    };
    assert_eq!(prepare_zoning_look(&teleport, false), look(1, 1, 0x0A, 0));
}

/// Retail sends a PrepareZoning into and out of a duty or quest battle (253 of each in Bob's captures); the server
/// sent none.
#[test]
fn a_duty_s_entry_and_exit_are_prepared() {
    use crate::server::zone::send_content_prepare_zoning;
    use kawari::common::WarpType;

    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    world.sent(player);
    send_content_prepare_zoning(&mut world.network.lock(), player, 379, true);
    send_content_prepare_zoning(&mut world.network.lock(), player, 156, false);
    let sent: Vec<(u16, u8, u8)> = world
        .sent(player)
        .iter()
        .filter_map(|message| match message {
            FromServer::PacketSegment(segment, _) => match &segment.data {
                ServerZoneIpcData::PrepareZoning(zoning) => Some((
                    zoning.territory_type_id,
                    zoning.warp_type as u8,
                    zoning.player_visibility as u8,
                )),
                _ => None,
            },
            _ => None,
        })
        .collect();
    // Quest battle 89's, in Bob's capture 440a1109: 379 on the way in, 156 with 0x8000 on the way out.
    assert_eq!(
        sent,
        vec![
            (379, WarpType::EnterInstanceContent as u8, 1),
            (156 | 0x8000, WarpType::LeaveInstanceContent as u8, 1)
        ]
    );
}

/// A scene's return of three or four results came in as a yield until upstream's opcode fix (merged 2026-12-16):
/// the fork's handlers written against that still get it in `on_yield`, upstream's get it in `on_return`.
#[test]
fn the_fork_s_handlers_take_a_return_of_four_as_the_yield_it_was() {
    use crate::EventHandler;
    assert!(crate::GatheringEventHandler {}.takes_returns_of_four_as_yields());
    assert!(crate::MaterializeEventHandler.takes_returns_of_four_as_yields());
    assert!(!crate::ShopEventHandler.takes_returns_of_four_as_yields());
}

/// Bob's marks of 2026-12-16 on `15ad6a3`: at Mist's and the Goblet's zone lines the residential menu opened, and
/// choosing a ward did nothing. Everything the server sent was retail's but EventStart's flags (0 for retail's 1) and
/// the condition; the client never sent its ZoneJump.
#[test]
fn the_residential_menu_s_event_starts_with_retail_s_flag() {
    use crate::zone_connection::event_start_flags;
    use kawari::common::{HandlerId, HandlerType};
    use kawari::ipc::zone::EventType;

    let menu = HandlerId::new(HandlerType::ExitRange, 1);
    // At a zone line (the client walks in) and nested in a ferry skipper's or an aetheryte's event.
    assert_eq!(event_start_flags(menu, EventType::WithinRange), 1);
    assert_eq!(event_start_flags(menu, EventType::Nest), 1);
    // A quest's range and a talk keep 0.
    let quest = HandlerId::new(HandlerType::Quest, 53);
    assert_eq!(event_start_flags(quest, EventType::WithinRange), 0);
    assert_eq!(event_start_flags(quest, EventType::Talk), 0);
}

/// Bob's mark of 2026-12-16 (Shirogane, his plot): the estate hall's entrance couldn't be used. The server stood it at
/// the centre of the plot's range, 21.3 yalms over the door; retail's stand on the ground (the Goblet's first plot at
/// (-72, 40, -108), its range's centre at (-72.24, 47.59, -107.70): capture b7cee495 and Bob's server's spawns.)
#[test]
fn a_plot_s_entrance_stands_where_the_sheet_says() {
    use super::zone::plot_entrance;
    use glam::Vec3A;

    // The Goblet's first plot and Shirogane's seventh: the sheet's spot under the range's centre.
    let goblet = plot_entrance(
        Vec3A::new(-72.24, 47.59, -107.70),
        Some([-72.0, 40.0, -108.0]),
    );
    assert_eq!(goblet, Vec3A::new(-72.0, 40.0, -108.0));
    let shirogane = plot_entrance(Vec3A::new(49.97, 31.30, 143.95), Some([50.0, 10.0, 144.0]));
    assert_eq!(shirogane.y, 10.0);
    // The Lavender Beds' eleventh, where the two agree.
    let beds = plot_entrance(Vec3A::new(52.0, 5.0, 132.0), Some([52.0, 5.0, 132.0]));
    assert_eq!(beds, Vec3A::new(52.0, 5.0, 132.0));
    // No row, or a row that isn't this range's spot: the range.
    let range = Vec3A::new(52.0, 5.0, 132.0);
    assert_eq!(plot_entrance(range, None), range);
    assert_eq!(plot_entrance(range, Some([0.0, 0.0, 0.0])), range);
}

/// Bob's mark of 2026-12-16: a garden furnishing bought and placed an hour before was gone after a restart, from the
/// plot and from his bags. Upstream kept a house's furnishings in the session alone. What is saved for a house (its
/// placed items, where each stands, its storeroom) has to come back as it was, and a furnishing taken back or put in
/// the storeroom has to stand nowhere.
#[test]
fn a_house_s_furnishings_outlast_the_session() {
    use crate::inventory::{HousingInventory, Item, StoredFurnishings};
    use kawari::common::{ContainerType, Position};

    let lantern = Item {
        quantity: 1,
        item_id: 6594,
        ..Default::default()
    };
    let spot = Position(glam::Vec3A::new(52.5, 10.0, 121.0));

    let mut house = HousingInventory::default();
    house.exterior[0].slots[3] = lantern;
    house.set_placed(ContainerType::HousingExteriorPlacedItems, 3, spot, 1.5);
    house.exterior_storeroom[0].slots[0] = lantern;
    house.interior[1].slots[7] = lantern;
    house.set_placed(ContainerType::HousingInteriorPlacedItems2, 7, spot, 0.0);

    // The garden's column holds the garden's alone, and reads back from its text.
    let (garden, storeroom) = house.stored(false);
    assert_eq!(garden.placed.len(), 1);
    let garden = StoredFurnishings::from_column(&serde_json::to_string(&garden).unwrap());
    let standing = garden.standing();
    assert_eq!(standing.len(), 1);
    assert_eq!(standing[0].0, 3);
    assert_eq!(standing[0].1.item_id, 6594);
    assert_eq!(standing[0].2.position, spot);
    assert_eq!(standing[0].2.rotation, 1.5);

    // The interior's slot is counted through its containers, 50 to each.
    let (interior, interior_storeroom) = house.stored(true);
    assert_eq!(interior.standing()[0].0, 57);

    // A new session takes both up again.
    let mut next = HousingInventory::default();
    next.restore(false, garden, storeroom);
    next.restore(true, interior, interior_storeroom);
    assert_eq!(next.exterior[0].slots[3].item_id, 6594);
    assert_eq!(next.exterior_storeroom[0].slots[0].item_id, 6594);
    assert_eq!(next.interior[1].slots[7].item_id, 6594);
    assert_eq!(next.placed.len(), 2);

    // Moved: one place for it, the new one. Taken back: none.
    next.set_placed(
        ContainerType::HousingExteriorPlacedItems,
        3,
        Position::default(),
        0.0,
    );
    assert_eq!(next.stored(false).0.placed.len(), 1);
    next.clear_placed(ContainerType::HousingExteriorPlacedItems, 3);
    assert!(next.stored(false).0.standing().is_empty());

    // A house never furnished (upstream's empty column) has nothing, and its containers are whole.
    let mut empty = HousingInventory::default();
    empty.restore(false, StoredFurnishings::from_column("[]"), Vec::new());
    assert_eq!(empty.exterior[0].slots.len(), 50);
    assert!(empty.placed.is_empty());
}

/// Where each plot's garden lies among a division's 1,500 FurnitureList entries, as retail's lists for the Lavender
/// Beds had them (capture b7cee495): 40 entries to a small plot, 60 to a medium one, 80 to a large one.
#[test]
fn a_ward_s_garden_furnishings_lie_plot_by_plot() {
    use crate::database::garden_block;
    use kawari::ipc::zone::PlotSize::{Large, Medium, Small};

    let sizes = [Large, Small, Medium, Small];
    assert_eq!(garden_block(&sizes, 0), (0, 80));
    assert_eq!(garden_block(&sizes, 1), (80, 40));
    assert_eq!(garden_block(&sizes, 2), (120, 60));
    assert_eq!(garden_block(&sizes, 3), (180, 40));
    // A division's 18 small, 9 medium and 3 large plots fill the 15 lists.
    let division: Vec<_> = [vec![Small; 18], vec![Medium; 9], vec![Large; 3]].concat();
    let (start, length) = garden_block(&division, 29);
    assert_eq!(start + length, crate::database::WARD_FURNITURE);
}

/// FATE 555 (Southern Thanalan), Bob's Chronofoil capture 76e7c0c8 (2026-12-19; "a failure, and success of this FATE,
/// and respawn timer as well"): fifteen enemies in all, five standing at once, each defeated one followed by another
/// of its layout until the fifteen have come; the progress is the share defeated (6, 13, 20 ... 93, 100), told every
/// 1.33 s, and the FATE ends with the last one's Defeated: state 5 0.1 s later, 7 and 10 1.1 s later, 0 6.5 s after.
#[test]
fn a_horde_fate_counts_its_enemies_as_they_are_defeated() {
    use crate::server::fate::{
        BOSS_PROGRESS_EVERY, FATE_GONE_AFTER, FateHorde, FateInstance, HORDE_ENDED_AFTER,
        HORDE_ENDING_AFTER, HORDE_REPLACED_AFTER, horde_defeat, horde_tick, scattered,
    };
    use kawari::common::{FateState, Position};
    const FATE: u32 = 555;
    const STANDING: [u32; 5] = [4492735, 4492735, 4492739, 4492739, 4492745];

    // Retail's progress for each of the fifteen.
    let mut horde = FateHorde {
        total: 15,
        standing: STANDING.to_vec(),
        brought_out: 5,
        ..Default::default()
    };
    let mut seen = Vec::new();
    let mut followed = 0;
    for _ in 0..15 {
        followed += horde.defeat();
        seen.push(horde.progress());
    }
    assert_eq!(
        seen,
        [6, 13, 20, 26, 33, 40, 46, 53, 60, 66, 73, 80, 86, 93, 100]
    );
    // Ten followers for the five that stood first, both times; the last five defeated had none.
    assert_eq!(followed, 10);
    assert!(horde.done());

    let mut world = TestWorld::new();
    world.instance.fates.push(FateInstance {
        fate_id: FATE,
        fate_state: FateState::Running,
        horde: Some(FateHorde {
            total: 15,
            standing: STANDING.to_vec(),
            brought_out: 5,
            ..Default::default()
        }),
        ..Default::default()
    });
    let queued = |world: &TestWorld| -> Vec<(String, Duration)> {
        let now = std::time::Instant::now();
        let mut tasks: Vec<(String, Duration)> = world
            .instance
            .queued_tasks
            .iter()
            .filter_map(|task| {
                let what = match &task.data {
                    crate::server::QueuedTaskData::FateBringOut {
                        fate_id: FATE,
                        layout_id,
                        ..
                    } => {
                        format!("another of {layout_id}")
                    }
                    crate::server::QueuedTaskData::FateState {
                        fate_id: FATE,
                        state,
                    } => {
                        format!("state {}", *state as u8)
                    }
                    crate::server::QueuedTaskData::EndFate { fate_id: FATE } => "end".to_string(),
                    _ => return None,
                };
                Some((what, task.point.saturating_duration_since(now)))
            })
            .collect();
        tasks.sort_by_key(|(_, after)| *after);
        tasks
    };
    let near = |after: Duration, wanted: Duration| {
        after <= wanted && wanted - after < Duration::from_millis(50)
    };

    // The progress is told at once and every 1.33 s after, changed or not.
    let start = std::time::Instant::now();
    assert_eq!(horde_tick(&mut world.instance, start), [(FATE, 0)]);
    assert!(horde_tick(&mut world.instance, start + Duration::from_millis(700)).is_empty());
    assert_eq!(
        horde_tick(&mut world.instance, start + BOSS_PROGRESS_EVERY),
        [(FATE, 0)]
    );

    // One of layout 4492739 is defeated: another of that layout 5.2 s later, and 6 at the next telling.
    horde_defeat(&mut world.instance, FATE, 4492739, 0);
    let tasks = queued(&world);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].0, "another of 4492739");
    assert!(near(tasks[0].1, HORDE_REPLACED_AFTER));
    assert_eq!(
        horde_tick(&mut world.instance, start + BOSS_PROGRESS_EVERY * 2),
        [(FATE, 6)]
    );

    // The other fourteen: ten followers in all, and with the last the FATE's end.
    world.instance.queued_tasks.clear();
    for _ in 0..13 {
        horde_defeat(&mut world.instance, FATE, 4492735, 0);
    }
    assert_eq!(queued(&world).len(), 9);
    world.instance.queued_tasks.clear();
    horde_defeat(&mut world.instance, FATE, 4492745, 0);
    let tasks = queued(&world);
    assert_eq!(
        tasks
            .iter()
            .map(|(what, _)| what.as_str())
            .collect::<Vec<_>>(),
        ["state 5", "end", "state 0"]
    );
    assert!(near(tasks[0].1, HORDE_ENDING_AFTER));
    assert!(near(tasks[1].1, HORDE_ENDED_AFTER));
    assert!(near(tasks[2].1, HORDE_ENDED_AFTER + FATE_GONE_AFTER));
    // Its 100 is told once (retail's came 0.5 s after the state 5), and nothing after.
    assert_eq!(
        horde_tick(&mut world.instance, start + BOSS_PROGRESS_EVERY * 3),
        [(FATE, 100)]
    );
    assert!(horde_tick(&mut world.instance, start + BOSS_PROGRESS_EVERY * 4).is_empty());
    // One more (a straggler's Defeated) changes nothing.
    world.instance.queued_tasks.clear();
    horde_defeat(&mut world.instance, FATE, 4492745, 0);
    assert!(queued(&world).is_empty());

    // Where one comes: within its scatter of the layout's spot (retail's were within 9.3 yalms of their middle), at
    // the spot itself with none.
    let spot = Position(glam::Vec3A::new(-233.5, 7.9, 217.0));
    assert_eq!(scattered(spot, 0.0, (0.7, 0.3), None), spot);
    for roll in [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 0.25),
        (0.25, 0.5),
        (1.0, 0.99),
    ] {
        let at = scattered(spot, 9.0, roll, None);
        let across = (at.0.x - spot.0.x).hypot(at.0.z - spot.0.z);
        assert!(across <= 9.001, "{roll:?} came {across} away");
        assert_eq!(at.0.y, spot.0.y);
    }
    let edge = scattered(spot, 9.0, (1.0, 0.0), None);
    assert!((edge.0.x - (spot.0.x + 9.0)).abs() < 0.001);
    // Evenly over the disc: half of them within 0.71 of its radius.
    let half = scattered(spot, 9.0, (0.5, 0.0), None);
    assert!(((half.0.x - spot.0.x) - 9.0 * 0.5f32.sqrt()).abs() < 0.001);
}

/// Bob's marks of 2026-12-19 on FATE 555 as it was first built: "Dapper Zombies aren't doing their pose animations",
/// "no dialogue pop ups are showing which should be showing randomly for each dapper zombie during combat with the
/// player", "fate not progressing when killing Dapper Zombies" (the server's FateUpdates had gone from 0 to 40.)
/// Retail (capture 76e7c0c8): each enemy struck a pose once in its fight, an NpcYell with its action timeline and
/// nothing else for 6.6 s; their SpawnNpc named Behavior 30344 (the client's idle animations); and each ClientTrigger
/// 812 was answered with what the FATE stood at.
#[test]
fn a_fate_555_enemy_poses_once_and_the_fate_says_what_it_stands_at() {
    use crate::server::fate::{FateHorde, FateInstance};
    use crate::server::npc_behavior::{POSED, pose_messages, strike_pose};
    use kawari::common::{PoseLine, Timeline, TimepointData};
    use kawari::ipc::zone::{ServerZoneIpcData, ServerZoneIpcSegment};

    for (name, autoattack) in [("Fate555_2390", 871), ("Fate555_2391", 870)] {
        let path = format!(
            "{}/../../resources/timelines/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let timeline: Timeline =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(timeline.autoattack_action_id, autoattack);
        assert!(timeline.from_pull);
        // Two ways to the one pose: its health at 1390 of 1891 or under, or ten seconds into the fight.
        let poses: Vec<_> = timeline
            .timepoints
            .iter()
            .filter(|point| matches!(point.data, TimepointData::Pose { .. }))
            .collect();
        assert_eq!(poses.len(), 2);
        let below = poses[0].hp_below.unwrap();
        assert!(1390.0 / 1891.0 * 100.0 <= below && below < 1393.0 / 1891.0 * 100.0);
        // Ten seconds after it is first hit, not ten into its fight (Bob's marks of 2026-12-19: one that came out
        // onto him posed 10.5 s later, before he had touched it; retail's two that were on him first, for 14 and
        // 19 s, posed 10.3 and 5.6 s after his first hit.)
        assert_eq!((poses[1].hp_below, poses[1].struck_for), (None, Some(10.0)));
        assert!(timeline.points_between(0.0, 60.0).is_empty());
        for pose in poses {
            let TimepointData::Pose { lines, holds } = &pose.data else {
                unreachable!()
            };
            // Retail's pairs, and its 6.6 s to the next action (a tick's half second in hand.)
            assert_eq!(
                lines
                    .iter()
                    .map(|line| (line.yell, line.timeline))
                    .collect::<Vec<_>>(),
                [(1983, 1025), (1984, 1030), (1985, 1028)]
            );
            assert_eq!(*holds, 6.5);
        }
    }

    // Once a fight: the second to come due isn't struck; the next fight's is (the bits are cleared with the pull.)
    let mut done = 0b101;
    assert!(strike_pose(&mut done));
    assert_eq!(done, 0b101 | POSED);
    assert!(!strike_pose(&mut done));
    done = 0;
    assert!(strike_pose(&mut done));

    // The line under the enemy's name, then its action timeline, both from it.
    let zombie = ObjectId(0x4004_97F5);
    let [yell, timeline] = pose_messages(
        zombie,
        2332,
        PoseLine {
            yell: 1985,
            timeline: 1028,
        },
        64,
    );
    let FromServer::PacketSegment(segment, from) = yell else {
        panic!("the line isn't a packet");
    };
    assert_eq!(from, zombie);
    let ServerZoneIpcData::NpcYell {
        object_id,
        name_id,
        npc_yell_id,
        param1,
        ..
    } = segment.data
    else {
        panic!("the line isn't an NpcYell");
    };
    assert_eq!(
        (object_id.object_id, name_id, npc_yell_id, param1),
        (zombie, 2332, 1985, 64)
    );
    assert!(matches!(
        timeline,
        FromServer::ActorControl(from, ActorControlCategory::PlayActionTimeline { timeline_id: 1028 })
            if from == zombie
    ));

    // What the FATE stands at: fifteen to defeat and the share defeated; one for a boss FATE; none otherwise.
    let mut fate = FateInstance {
        fate_id: 555,
        horde: Some(FateHorde {
            total: 15,
            defeated: 14,
            ..Default::default()
        }),
        ..Default::default()
    };
    assert_eq!(fate.status(), (93, 15));
    fate.horde.as_mut().unwrap().defeated = 15;
    assert_eq!(fate.status(), (100, 15));
    let boss = FateInstance {
        fate_id: 586,
        progress: 7,
        boss: Some(1),
        ..Default::default()
    };
    assert_eq!(boss.status(), (7, 1));
    assert_eq!(FateInstance::default().status(), (0, 0));
    // As retail's 16 bytes for FATE 555 at 93: `2b02 5d 0f` and zeros.
    let segment = ServerZoneIpcSegment::new(ServerZoneIpcData::FateStatus {
        fate_id: 555,
        progress: 93,
        enemies: 15,
        left_whole: 0,
        own: 0,
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    binrw::BinWrite::write_le(&segment, &mut bytes).unwrap();
    let bytes = bytes.into_inner();
    assert_eq!(
        &bytes[bytes.len() - 16..],
        &[0x2b, 0x02, 0x5d, 0x0f, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    // And FATE 466's with four objects to keep whole: `d201 28 0f 04`, a 4 at 13 (Bob's capture d38c4cc8.)
    let segment = ServerZoneIpcSegment::new(ServerZoneIpcData::FateStatus {
        fate_id: 466,
        progress: 40,
        enemies: 15,
        left_whole: 4,
        own: 4,
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    binrw::BinWrite::write_le(&segment, &mut bytes).unwrap();
    let bytes = bytes.into_inner();
    assert_eq!(
        &bytes[bytes.len() - 16..],
        &[0xd2, 0x01, 0x28, 0x0f, 4, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0]
    );
}

/// Bob's second marks on FATE 555 (2026-12-19, on `d68b8a4`): "fate still not updating progress", with the server's
/// FateUpdates at 6 and 13 for his two kills and its answer to his ClientTrigger 812 naming no enemies (he was there
/// as the FATE began, before its script's enemies had been taken up.) Retail tells each kill to those in the FATE
/// with a FateStatus in the instant of its Defeated (29 kills, 29 of them), and the first of a run with a
/// FateTakingPart before it.
#[test]
fn a_horde_fate_tells_each_kill_to_those_in_it() {
    use crate::server::fate::{FateHorde, FateInstance, LuaFateTask, horde_defeat, horde_news};
    use kawari::common::FateState;
    use kawari::ipc::zone::{ServerZoneIpcData, ServerZoneIpcSegment};
    const FATE: u32 = 555;

    // Asked what it stands at before its first tick: its script's fifteen all the same.
    let mut fresh = FateInstance {
        fate_id: FATE,
        fate_state: FateState::Running,
        ..Default::default()
    };
    fresh.data.tasks.push(LuaFateTask::DefeatEnemies {
        total: 15,
        standing: vec![4492735],
        bases: vec![0],
        scatter: 9.0,
        comes: Default::default(),
    });
    assert_eq!(fresh.status(), (0, 15));

    let mut world = TestWorld::new();
    world.instance.fates.push(FateInstance {
        fate_id: FATE,
        fate_state: FateState::Running,
        horde: Some(FateHorde {
            total: 15,
            standing: vec![4492735],
            brought_out: 5,
            ..Default::default()
        }),
        ..Default::default()
    });
    let bob = ObjectId(0x1002_B65E);
    let other = ObjectId(0x1002_B65F);
    let kinds = |news: &[(ObjectId, ServerZoneIpcData)]| -> Vec<(ObjectId, String)> {
        news.iter()
            .map(|(player, data)| {
                let what = match data {
                    ServerZoneIpcData::FateTakingPart { fate_id: 555 } => "taking part".to_string(),
                    ServerZoneIpcData::FateStatus {
                        fate_id: 555,
                        progress,
                        enemies,
                        ..
                    } => format!("{progress} of {enemies}"),
                    other => panic!("{other:?} isn't a FATE's news"),
                };
                (*player, what)
            })
            .collect()
    };

    let said = |status: (u8, u8)| ServerZoneIpcData::FateStatus {
        fate_id: FATE as u16,
        progress: status.0,
        enemies: status.1,
        left_whole: 0,
        own: 0,
    };

    // The first kill: counted in, then 6 of the fifteen. The second: 13, and no counting in again.
    let mut told = Vec::new();
    let status = horde_defeat(&mut world.instance, FATE, 4492735, 0).unwrap();
    assert_eq!(status, (6, 15));
    assert_eq!(
        kinds(&horde_news(FATE, said(status), &[bob], &mut told)),
        [
            (bob, "taking part".to_string()),
            (bob, "6 of 15".to_string())
        ]
    );
    let status = horde_defeat(&mut world.instance, FATE, 4492735, 0).unwrap();
    assert_eq!(
        kinds(&horde_news(FATE, said(status), &[bob], &mut told)),
        [(bob, "13 of 15".to_string())]
    );
    // Someone who joins in later is counted in with their first, and both hear of every kill.
    let status = horde_defeat(&mut world.instance, FATE, 4492735, 0).unwrap();
    assert_eq!(
        kinds(&horde_news(FATE, said(status), &[bob, other], &mut told)),
        [
            (bob, "20 of 15".to_string()),
            (other, "taking part".to_string()),
            (other, "20 of 15".to_string())
        ]
    );
    // A kill that doesn't count (not its layout's FATE, or the FATE gone) tells nothing.
    assert!(horde_defeat(&mut world.instance, 554, 4492735, 0).is_none());

    // As retail's 16 bytes: `2b02` and zeros.
    let segment = ServerZoneIpcSegment::new(ServerZoneIpcData::FateTakingPart { fate_id: 555 });
    let mut bytes = std::io::Cursor::new(Vec::new());
    binrw::BinWrite::write_le(&segment, &mut bytes).unwrap();
    let bytes = bytes.into_inner();
    assert_eq!(
        &bytes[bytes.len() - 16..],
        &[0x2b, 0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
}

/// `Timepoint::struck_for`: counted from when the NPC was first seen hurt, and never before it is.
#[test]
fn a_point_waits_for_the_npc_to_have_been_hurt_that_long() {
    use crate::server::npc_behavior::struck_for;
    use std::time::{Duration, Instant};
    let now = Instant::now();
    assert!(!struck_for(None, now, 10.0));
    assert!(!struck_for(
        Some(now - Duration::from_secs_f32(9.5)),
        now,
        10.0
    ));
    assert!(struck_for(Some(now - Duration::from_secs(10)), now, 10.0));
}

/// Bob's mark of 2026-12-19 on `fe67ed2` ("killed far and above more than 15 before it showed even half progress"):
/// each of FATE 555's zombies came back 71 s after it fell, as the zone's own enemy from the same layout with no FATE
/// on it, and those counted for nothing. A FATE's enemies don't come back; the FATE brings out the next.
#[test]
fn a_fate_s_enemies_dont_come_back_as_the_zone_s() {
    use crate::server::actor::comes_back;
    // The zone's own enemy, in a zone that brings its enemies back.
    assert_eq!(comes_back(4492739, 0, false, true), Some(4492739));
    // The same layout brought out by FATE 555.
    assert_eq!(comes_back(4492739, 555, false, true), None);
    // As before: a quest's, one with no layout, a zone that doesn't.
    assert_eq!(comes_back(4492739, 0, true, true), None);
    assert_eq!(comes_back(0, 0, false, true), None);
    assert_eq!(comes_back(4492739, 0, false, false), None);
}

/// Bob's mark of 2026-12-20 on `d4f07d2`: FATE 555's zombies (level 43; the FATE's maximum is 50) were on him at
/// level 51 for 12 s before he had synced. One above a FATE's level has no part in it until synced: on retail he
/// stood among four of them at 53 for 6.4 s untouched, and two were on him within 2.1 s of his syncing.
#[test]
fn a_fate_s_enemies_leave_be_whoever_is_above_its_level() {
    use crate::server::fate::{FateInstance, beyond, beyond_fate};
    assert!(beyond(51, 50));
    assert!(!beyond(50, 50)); // synced, or simply at its maximum
    assert!(!beyond(43, 50));
    assert!(!beyond(90, 0)); // a FATE with no maximum
    let fates = [FateInstance {
        fate_id: 555,
        max_level: 50,
        ..Default::default()
    }];
    assert!(beyond_fate(&fates, 555, 51));
    assert!(!beyond_fate(&fates, 555, 50));
    // The zone's own enemies (no FATE), and a FATE that isn't here.
    assert!(!beyond_fate(&fates, 0, 90));
    assert!(!beyond_fate(&fates, 554, 90));
}

/// How the client hears of FATEs, from retail (capture 76e7c0c8): only a context for each as it comes into a zone,
/// the rest when it asks (ClientTrigger 810); a FATE that appears is announced with ActorControl, not Self. Kawari
/// sent everything at zone-in and never answered (five 810s unanswered in Bob's run of 2026-12-20.)
#[test]
fn the_client_is_told_of_fates_as_retail_tells_it() {
    use crate::server::fate::{FateInstance, fate_appears, fate_listed, fate_state_answer};
    use kawari::common::FateState;
    use kawari::ipc::zone::ActorControlCategory as Control;
    let bob = ObjectId(0x1002_B65E);
    let fate = FateInstance {
        fate_id: 555,
        fate_state: FateState::Running,
        start_timestamp: 1_797_703_688,
        ..Default::default()
    };
    let kinds = |messages: Vec<FromServer>| -> Vec<String> {
        messages
            .into_iter()
            .map(|message| match message {
                FromServer::ActorControlSelf(Control::CreateFateContext {
                    fate_id: 555, ..
                }) => "self context".to_string(),
                FromServer::ActorControlSelf(Control::FateInit { fate_state, .. }) => {
                    format!("self {fate_state:?}")
                }
                FromServer::ActorControl(to, Control::FateInit { fate_state, .. }) => {
                    assert_eq!(to, bob);
                    format!("{fate_state:?}")
                }
                FromServer::ActorControlSelf(Control::FateUpdateTargetableStatus {
                    fate_id: 555,
                }) => "self 2370".to_string(),
                FromServer::PacketSegment(..) => "times".to_string(),
                _ => panic!("not a FATE's news"),
            })
            .collect()
    };
    assert_eq!(kinds(fate_listed(&fate)), ["self context"]);
    assert_eq!(
        kinds(fate_state_answer(&fate, bob)),
        ["times", "self Running", "self 2370"]
    );
    assert_eq!(
        kinds(fate_appears(&fate, bob)),
        ["Unk1", "times", "self context", "Running"]
    );
    // One that waits to be started has no times yet.
    let waiting = FateInstance {
        fate_id: 555,
        fate_state: FateState::Preparing,
        ..Default::default()
    };
    assert_eq!(
        kinds(fate_state_answer(&waiting, bob)),
        ["self Preparing", "self 2370"]
    );
}

/// Bob's run of The Striking Tree (Hard) of 2026-12-22 ("it always results in me spending too much mana to keep them
/// alive"): the first tank stood 2.5 yalms from Ramuh's middle, inside him (hitbox 4.0), the second 1.7 yalms from
/// the first, and his attack round his target (5 yalms) landed on 1.4 to 2.1 of the party a swing where retail's
/// landed on 0.9 to 1.3. A tank stands beyond its target's edge, and a second tank off to the side of the front,
/// out of the first's five yalms.
#[test]
fn a_boss_s_tanks_stand_outside_it_and_apart() {
    use crate::server::party_bot::{BOSS_ANGLES_OFF_TANK, tank_spot_beyond};
    use crate::server::placement::boss_fight_spot;
    // What it was for the small: 2.5 from the middle. Ramuh's 4.0: a yalm off his edge (retail's 4.6 to 7.6.)
    assert_eq!(tank_spot_beyond(0.5), 2.5);
    assert_eq!(tank_spot_beyond(4.0), 5.0);

    // Ramuh at the middle facing his first tank, who stands that far in front of him.
    let ramuh = glam::Vec3A::new(0.0, 75.0, 0.0);
    let facing = 0.0_f32;
    let first = ramuh + glam::Vec3A::new(facing.sin(), 0.0, facing.cos()) * tank_spot_beyond(4.0);
    for angle in BOSS_ANGLES_OFF_TANK {
        let second = boss_fight_spot(ramuh, facing, 4.0, angle, 2.0, |_| true).unwrap();
        // 6 yalms from his middle (retail's 5.6 and 6.0), and out of the 5 yalms round the first.
        assert!((second.distance(ramuh) - 6.0).abs() < 0.01);
        assert!(
            second.distance(first) > 5.5,
            "{angle}: {}",
            second.distance(first)
        );
    }
}

/// Quest battle 89's first under his status 381 (his action 26, from his second taking the fight up): retail's swing
/// landed twice, 27 times of 27 in Bob's three captures (440a1109, 7e2f73f6, 77411363): the swing, a second entry of
/// 82 to 89 to its 108 to 121, and an entry naming action 193. Kawari's landed once, a quarter less a swing for the
/// last two thirds of the fight.
#[test]
fn a_swing_under_status_381_lands_twice() {
    use crate::server::action::sword_oath_swing;
    use kawari::ipc::zone::{DamageKind, TargetEffect, TargetEffectKind, damage_amount};
    let swing = |amount: u16, damage_kind: DamageKind| {
        vec![TargetEffect(TargetEffectKind::Damage {
            damage_kind,
            damage_type: kawari::ipc::zone::DamageType::Slashing,
            damage_element: kawari::ipc::zone::DamageElement::Unaspected,
            bonus_percent: 0,
            unk3: 0,
            unk4: 0,
            amount,
        })]
    };
    let amounts = |effects: &[TargetEffect]| -> Vec<u32> {
        effects
            .iter()
            .filter_map(|effect| match effect.0 {
                TargetEffectKind::Damage {
                    amount, unk3, unk4, ..
                } => Some(damage_amount(amount, unk3, unk4)),
                _ => None,
            })
            .collect()
    };
    // The White Mage's median swing, 113, and its second, 82 to 89.
    let mut effects = swing(113, DamageKind::default());
    sword_oath_swing(&mut effects);
    assert_eq!(amounts(&effects), [113, 82]);
    assert!(matches!(
        effects[2].0,
        TargetEffectKind::ExecuteCombo { action_id: 193, .. }
    ));
    // A critical swing's second isn't critical with it (retail's 251 came with 74, its 162 with 88.)
    let mut effects = swing(170, DamageKind::CRITICAL);
    sword_oath_swing(&mut effects);
    assert_eq!(amounts(&effects), [170, 83]);
    // A miss is a miss alone.
    let mut missed = vec![TargetEffect(TargetEffectKind::Miss)];
    sword_oath_swing(&mut missed);
    assert_eq!(missed.len(), 1);
}

/// Bob's client ran out of memory twice in Guardian of Eorzea's battle (2026-12-22; territory 379, a whole Mor Dhona):
/// with its DirectorVars the server sent UnkDirector1, DirectorSetupMapEffects64 with all 52 of the territory's map
/// effects at state 4, and UnkDirector2. Retail's quest battles get the variables alone (the three runs of this one,
/// and 14 visits of eight others); its dungeons and trials get the rest.
#[test]
fn a_quest_battle_is_sent_its_variables_and_nothing_more() {
    use crate::server::director::quest_battle_gets_vars_alone;
    use kawari::common::HandlerType;
    assert!(quest_battle_gets_vars_alone(HandlerType::QuestBattle));
    assert!(!quest_battle_gets_vars_alone(HandlerType::InstanceContent));
    assert!(!quest_battle_gets_vars_alone(HandlerType::PublicContent));
}

/// Bob's client slowed to a stall and ran out of memory in Guardian of Eorzea's quest battle four times (2026-12-22).
/// Its ZoneInit had the game festival of the fields (257); retail's into a duty has none (this battle twice, The
/// Striking Tree (Hard), and Keybound Brawler's 223 runs), the three still among the UI's.
#[test]
fn a_duty_s_zone_has_no_game_festival() {
    use crate::zone_connection::duty_has_no_game_festival;
    assert!(duty_has_no_game_festival(380)); // Guardian of Eorzea's quest battle
    assert!(duty_has_no_game_festival(77)); // The Striking Tree (Hard)
    assert!(duty_has_no_game_festival(crate::server::KEYBOUND_DUTY));
    assert!(!duty_has_no_game_festival(0)); // a field, a city
}

/// The seven watching quest battle 89 against retail's SpawnNpc (Bob's Chronofoil capture 77411363 beside his run
/// of 2026-12-22): 1009062 came in body 9082 and legs 2 with undyed feet where retail's had body 9019, legs 9 and
/// feet dyed 5; 1009063 in an undyed body where retail's was dyed 14; three others in nothing. An event NPC wears
/// its NpcEquip row's and over that its own row's.
#[test]
fn an_event_npc_wears_its_own_row_s_over_its_npc_equip() {
    use crate::gamedata::worn_over;
    use kawari::common::LegacyEquipmentModelId as Model;
    let model = |id: u16, variant: u8, stain: u8| Model { id, variant, stain };
    let own = |id: u16, variant: u8| u32::from(model(id, variant, 0));
    // 1009062's body: its own row's over the NpcEquip row's.
    assert_eq!(
        worn_over(model(9082, 1, 0), own(9019, 1), 0),
        model(9019, 1, 0)
    );
    // Its feet: the NpcEquip row's, with a dye.
    assert_eq!(worn_over(model(5, 174, 0), 0, 5), model(5, 174, 5));
    // 1009063's body: the NpcEquip row's, dyed by its own row.
    assert_eq!(worn_over(model(9082, 1, 0), 0, 14), model(9082, 1, 14));
    // Nothing of its own: as the NpcEquip row has it.
    assert_eq!(worn_over(model(2, 1, 0), 0, 0), model(2, 1, 0));
}

/// Duty Support's second wind (`second_wind.rs`), as Bob's Chronofoil captures have it: the first fall at a boss is a
/// fall; pulled again, status 2954 with how many wipes it cost, and the hit that would fell them leaves them at 1 HP,
/// 2955 on them 0.8 s later, two heals of half their HP, and whole with Transcendent 6 s after it (Snowcloak's last
/// boss, capture 44b21690 of 2026-12-23: 0.80, 2.13, 5.15 and 5.95 s.)
#[test]
fn a_boss_lost_to_is_faced_with_a_second_wind() {
    use crate::server::second_wind::{CAUGHT, SECOND_WIND, follow, lost_to};
    use std::time::Instant;
    const FENRIR: u32 = 9269515;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 40.0, 65.0]);
    let network = world.network.clone();
    let has = |world: &TestWorld, status: u16| {
        world
            .instance
            .find_actor(player)
            .and_then(|actor| actor.status_effects())
            .and_then(|effects| effects.get(status))
            .map(|effect| effect.param)
    };
    let hp = |world: &TestWorld| {
        world
            .instance
            .find_actor(player)
            .unwrap()
            .get_common_spawn()
            .health_points
    };
    let felled = |world: &mut TestWorld| {
        world
            .instance
            .find_actor_mut(player)
            .unwrap()
            .get_common_spawn_mut()
            .health_points = 0;
        kill_actor(world.network.clone(), &mut world.instance, player);
    };

    let pulled = Instant::now();
    follow(&network, &mut world.instance, &[FENRIR], pulled);
    assert_eq!(has(&world, SECOND_WIND), None, "never lost to him yet");

    // Lost to him once: caught once.
    lost_to(&network, &mut world.instance, &[FENRIR]);
    follow(&network, &mut world.instance, &[], pulled);
    assert_eq!(has(&world, SECOND_WIND), None, "not before he's pulled");
    follow(&network, &mut world.instance, &[1], pulled);
    assert_eq!(has(&world, SECOND_WIND), None, "nor for another boss");
    follow(&network, &mut world.instance, &[FENRIR], pulled);
    assert_eq!(has(&world, SECOND_WIND), Some(1));

    felled(&mut world);
    let hit = Instant::now();
    assert_eq!(hp(&world), 1);
    assert_ne!(
        world
            .instance
            .find_actor(player)
            .unwrap()
            .get_common_spawn()
            .mode,
        CharacterMode::Dead
    );
    let at = |world: &mut TestWorld, seconds: f32| {
        let network = world.network.clone();
        follow(
            &network,
            &mut world.instance,
            &[FENRIR],
            hit + Duration::from_secs_f32(seconds),
        );
    };
    at(&mut world, 0.5);
    assert_eq!(has(&world, CAUGHT), None);
    at(&mut world, 0.9);
    assert_eq!(has(&world, CAUGHT), Some(11949));
    assert_eq!(has(&world, SECOND_WIND), None);
    let statuses = world
        .instance
        .find_actor(player)
        .unwrap()
        .status_effects()
        .unwrap();
    assert!(modifiers::is_incapacitated(statuses) && modifiers::stays_targetable(statuses));
    at(&mut world, 3.0);
    assert_eq!(hp(&world), 501);
    at(&mut world, 6.0);
    assert_eq!(hp(&world), 1000);
    at(&mut world, 6.9);
    assert_eq!(has(&world, CAUGHT), None);
    assert_eq!(has(&world, STATUS_RAISED), Some(0));

    // Spent: the next is a fall. And lost to twice, they have two.
    felled(&mut world);
    assert_eq!(hp(&world), 0);
    lost_to(&network, &mut world.instance, &[FENRIR]);
    follow(&network, &mut world.instance, &[FENRIR], hit);
    assert_eq!(has(&world, SECOND_WIND), Some(2));
    // His fall takes it.
    follow(&network, &mut world.instance, &[], hit);
    assert_eq!(has(&world, SECOND_WIND), None);
}

/// Bob's mark of 2026-12-23 in Snowcloak, "door to silence not opening to key, but is interactable": the bar on the gate
/// (and on the key before it) ended and nothing came of it. The script began it on the object's EObj ID and heard its
/// end with the object's actor ID, in every dungeon since the bar was put on the actor (2026-12-09).
#[test]
fn a_door_s_bar_ends_on_the_object_the_script_began_it_on() {
    use crate::server::director::DirectorData;
    use kawari::ipc::zone::SpawnObject;
    const GATE: u32 = 2004203;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [57.0, 4.5, -47.0]);
    let gate = ObjectId(0x4000_0138);
    world.instance.insert_object(
        gate,
        SpawnObject {
            base_id: GATE,
            layout_id: 4725535,
            ..Default::default()
        },
        String::default(),
    );
    let director = DirectorData::default();
    director
        .lua
        .0
        .load(
            "function onEventActionCast(director, actor_id, target)
                if target == 2004203 then director:hide_eobj(target) end
            end",
        )
        .exec()
        .unwrap();
    world.instance.directors.push(director);
    let opened = |world: &TestWorld| world.instance.directors[0].tasks.len();
    world.instance.event_action_ended(player, gate);
    assert_eq!(opened(&world), 1, "the gate opens");
    // Another object's end isn't the gate's.
    world
        .instance
        .event_action_ended(player, ObjectId(0x4000_0139));
    assert_eq!(opened(&world), 1);
}

/// Bob's mark of 2026-12-23 in Snowcloak, "for a brief moment my party members was on my enmity list": his bots, falling
/// in behind him, had him as whom they walk to. (Bob, 2026-12-03, of an escort: the same, mended for escorts alone.)
#[test]
fn whoever_walks_with_someone_does_not_hate_them() {
    use crate::server::{actor::NpcTarget, npc_behavior::add_haters};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let bot = world.player_npc(BOT, player, [2.0, 0.0, 0.0]);
    let enemy = world.enemy(ENEMY, [5.0, 0.0, 0.0], 1000);
    let set = |world: &mut TestWorld, who: ObjectId, at: ObjectId, now: NpcState| {
        if let Some(NetworkedActor::Npc {
            state,
            navmesh_target,
            ..
        }) = world.instance.find_actor_mut(who)
        {
            *state = now;
            *navmesh_target = Some(NpcTarget::Actor(at));
        }
    };
    let haters = |world: &TestWorld| {
        let mut haters = std::collections::HashMap::new();
        add_haters(&world.instance, &mut haters);
        haters
    };
    set(&mut world, bot, player, NpcState::Follow);
    assert!(haters(&world).is_empty());
    // An enemy after him does, and so does the one a bot fights have the bot.
    set(&mut world, enemy, player, NpcState::Hate);
    set(&mut world, bot, enemy, NpcState::Hate);
    let now = haters(&world);
    assert_eq!(now.get(&player), Some(&vec![enemy]));
    assert_eq!(now.get(&enemy), Some(&vec![bot]));
}

/// The Akh Afah Amphitheatre (Hard)'s Shiva (Bob's Chronofoil capture d47efb6a of 2026-12-24): which auto-attack goes
/// with which weapon (2458 with none, 2459 with her staff's 527, 2463 with her sword's 526: 21 of 21), and what her
/// statuses do.
#[test]
fn shiva_swings_with_the_weapon_she_has() {
    use crate::server::modifiers::{
        counted_dealt_multiplier, counted_taken_multiplier, damage_dealt_multiplier,
        damage_taken_multiplier, is_incapacitated, stays_targetable,
    };
    use kawari::{common::Timeline, ipc::zone::DamageType};
    let path = format!(
        "{}/../../resources/timelines/AkhAfahHardShiva_3100.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let timeline: Timeline = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut statuses = crate::StatusEffects::default();
    assert_eq!(timeline.autoattack_with(statuses.ids()), 2458);
    statuses.add(443, 2, 0.0, ObjectId(0));
    assert_eq!(timeline.autoattack_with(statuses.ids()), 2458);
    assert!((counted_dealt_multiplier(&statuses) - 1.06).abs() < 0.001);
    assert_eq!(counted_taken_multiplier(&statuses, DamageType::Magic), 1.0);
    statuses.add(527, 0, 0.0, ObjectId(0));
    assert_eq!(timeline.autoattack_with(statuses.ids()), 2459);
    statuses.remove(527);
    statuses.add(526, 0, 0.0, ObjectId(0));
    assert_eq!(timeline.autoattack_with(statuses.ids()), 2463);
    for action in [2458, 2459, 2463] {
        assert!(timeline.is_autoattack(action));
    }
    assert!(!timeline.is_autoattack(2454));
    assert!((damage_dealt_multiplier(&[527], DamageType::Blunt) - 1.1).abs() < 0.001);
    assert!((damage_taken_multiplier(&[526], 0, false) - 0.9).abs() < 0.001);

    // Her freeze: nobody acts, and all stay targetable.
    let mut frozen = crate::StatusEffects::default();
    frozen.add(487, 1, 20.0, ObjectId(0));
    assert!(is_incapacitated(&frozen) && stays_targetable(&frozen));
}

/// An NPC's area cast on itself lands on the others in it: what it gives them ticks on them (Snowcloak's shards' and
/// Shiva's freeze ticked on nobody until 2026-12-24), a status that counts up does so on each, and what it takes off
/// goes (her 2442 breaks the freeze.)
#[test]
fn an_area_s_statuses_are_those_it_caught() {
    use crate::server::action::{count_up, given_a_status, statuses_taken_off};
    use kawari::ipc::zone::{TargetEffect, TargetEffectKind};
    let mut world = TestWorld::new();
    let first = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let second = world.player(PLAYER + 1, [1.0, 0.0, 0.0]);
    let gain = |effect_id| {
        TargetEffect(TargetEffectKind::GainEffect {
            unk1: 20,
            unk2: 0,
            param: 1,
            unk3: 0,
            effect_id,
            duration: 60.0,
        })
    };
    let lose = TargetEffect(TargetEffectKind::LoseEffect {
        param: 1,
        unk: [0; 3],
        effect_id: 487,
    });
    let miss = TargetEffect(TargetEffectKind::Miss);
    let shown = vec![(first, vec![gain(487)]), (second, vec![miss])];
    assert_eq!(given_a_status(&shown), vec![first]);
    assert!(statuses_taken_off(&shown).is_empty());
    let shown = vec![(first, vec![lose]), (second, vec![lose])];
    assert_eq!(
        statuses_taken_off(&shown),
        vec![(first, 487), (second, 487)]
    );

    // One who has a 202 takes a second, one who hasn't a first; any other status is as it was.
    world
        .instance
        .find_actor_mut(first)
        .and_then(|actor| actor.status_effects_mut())
        .unwrap()
        .add(202, 1, 60.0, ObjectId(0));
    for (who, status, expected) in [(first, 202, 2), (second, 202, 1), (first, 487, 1)] {
        let mut effect = gain(status);
        count_up(&world.instance, who, &mut effect);
        let TargetEffectKind::GainEffect { param, .. } = effect.0 else {
            panic!("not a status");
        };
        assert_eq!(param, expected, "{status}");
    }
}

/// The Reason Roaille's grappling machines (BNpcBase 3509) go to whom they seize: retail's three ways, as their
/// NpcRush gave them (Bob's Chronofoil captures 5458beb9 and 7c9fbc6d of 2026-12-25), then the packet 0.63 s after the
/// action, the place 0.1 s after the time it names, and nothing else done meanwhile.
#[test]
fn a_rush_goes_as_retail_s_did() {
    use crate::gamedata::Attract;
    use crate::server::action::update_knockbacks;
    use crate::server::rush::{begin, rush};
    use glam::Vec3A;
    use kawari::ipc::zone::ServerZoneIpcData;
    use std::time::Instant;
    // Attract row 51.
    let attract = Attract {
        max_distance: 20.0,
        speed: 15.0,
    };
    for (from, target, landed, seconds) in [
        (
            [-187.88, 72.68, -146.17],
            [-210.28, 73.78, -144.15],
            [-207.78, 73.72, -144.4],
            1.333,
        ),
        (
            [-200.82, 73.69, -151.72],
            [-217.24, 72.98, -136.34],
            [-215.41, 73.17, -138.05],
            1.333,
        ),
    ] {
        let (to, takes) = rush(Vec3A::from(from), Vec3A::from(target), attract).unwrap();
        assert!((to - Vec3A::from(landed)).length() < 0.3, "{to}");
        assert!((takes - seconds).abs() < 0.03, "{takes}");
    }
    assert!(rush(Vec3A::ZERO, Vec3A::new(2.0, 0.0, 0.0), attract).is_none());

    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 14.5]);
    let machine = world.enemy(ENEMY, [0.0, 0.0, 0.0], 1190);
    world.sent(player);
    let now = Instant::now();
    begin(&mut world.instance, machine, player, attract, now);
    assert!(world.instance.busy_npcs[&machine] > now + Duration::from_millis(1500));
    let at = |world: &mut TestWorld, millis| {
        update_knockbacks(
            &mut world.network.lock(),
            &mut world.instance,
            now + Duration::from_millis(millis),
        );
        world.sent(player)
    };
    assert!(at(&mut world, 600).is_empty());
    let sent = at(&mut world, 640);
    let [FromServer::PacketSegment(ipc, from)] = sent.as_slice() else {
        panic!("{} messages", sent.len());
    };
    assert_eq!(*from, machine);
    let ServerZoneIpcData::NpcRush {
        duration, position, ..
    } = &ipc.data
    else {
        panic!("not an NpcRush");
    };
    assert!((duration - 0.8).abs() < 0.001 && (position.0.z - 12.0).abs() < 0.001);
    assert!(at(&mut world, 1400).is_empty());
    let sent = at(&mut world, 1540);
    assert!(
        matches!(sent.as_slice(), [FromServer::ActorMove(id, to, ..)] if *id == machine && (to.0.z - 12.0).abs() < 0.001)
    );
}

/// Whom one of them holds does nothing, stays targetable, and is let go the moment it falls; someone held by another
/// stays held (609; and 279, which their healer gives its colossus.)
#[test]
fn a_hold_ends_as_its_holder_falls() {
    use crate::server::modifiers::{is_incapacitated, stays_targetable};
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let first = world.enemy(ENEMY, [1.0, 0.0, 1.0], 1190);
    let second = world.enemy(ENEMY + 1, [2.0, 0.0, 1.0], 1190);
    let captain = world.player_npc(ENEMY + 2, player, [1.0, 0.0, 0.0]);
    let other = world.player_npc(ENEMY + 3, player, [2.0, 0.0, 0.0]);
    for (held, by) in [(captain, first), (other, second)] {
        let effects = world
            .instance
            .find_actor_mut(held)
            .and_then(|actor| actor.status_effects_mut())
            .unwrap();
        effects.add(609, 0, 0.0, by);
        assert!(is_incapacitated(effects) && stays_targetable(effects));
    }
    let has = |world: &TestWorld, who| {
        world
            .instance
            .find_actor(who)
            .and_then(|actor| actor.status_effects())
            .is_some_and(|effects| effects.get(609).is_some())
    };
    kill_actor(world.network.clone(), &mut world.instance, first);
    assert!(!has(&world, captain) && has(&world, other));
}

/// The colossus's Boost (203 at 150): two and a half times, retail's 1940 for its 826.
#[test]
fn a_boost_is_its_parameter_more() {
    use crate::server::modifiers::{BOOST, boost};
    let mut statuses = crate::StatusEffects::default();
    assert_eq!(boost(&statuses), None);
    statuses.add(BOOST, 150, 30.0, ObjectId(0));
    assert_eq!(boost(&statuses), Some(2.5));
}

/// Beroald knocked back by Rebuke as he fell (quest battle 157, Bob's Chronofoil capture 5f05f877 of 2026-12-27): NpcRush
/// 0.90 s after it, 10 yalms in half a second, and the ActorMove there 0.8 s later, though it was the last hit he took.
#[test]
fn a_thrown_enemy_goes_though_it_falls() {
    use crate::server::action::{Knockback, KnockbackKind, update_knockbacks};
    use kawari::ipc::zone::ServerZoneIpcData;
    use std::time::Instant;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 14.5]);
    let boss = world.enemy(ENEMY, [0.0, 0.0, 0.0], 1190);
    let now = Instant::now();
    world.instance.knockbacks.push(Knockback {
        actor: boss,
        starts: now + Duration::from_millis(900),
        lands: now + Duration::from_millis(1700),
        to: glam::Vec3A::new(0.0, 0.0, 10.0),
        rotation: 1.0,
        started: false,
        rush: Some(0.5),
        kind: KnockbackKind::Thrown,
    });
    kill_actor(world.network.clone(), &mut world.instance, boss);
    world.sent(player);
    let at = |world: &mut TestWorld, millis| {
        update_knockbacks(
            &mut world.network.lock(),
            &mut world.instance,
            now + Duration::from_millis(millis),
        );
        world.sent(player)
    };
    let sent = at(&mut world, 910);
    assert!(
        matches!(sent.as_slice(), [FromServer::PacketSegment(ipc, from)] if *from == boss
            && matches!(ipc.data, ServerZoneIpcData::NpcRush { duration, unk1: 0, .. } if duration == 0.5))
    );
    assert!(
        matches!(at(&mut world, 1710).as_slice(), [FromServer::ActorMove(id, to, ..)] if *id == boss && to.0.z == 10.0)
    );
}

/// Minimum and Slashing Resistance Down as The Crimson Duelist's X'rhun had them (quest battle 161, Bob's Chronofoil
/// capture 5f05f877): his 220 a 22 or 23, the hound's 607 with one of 572 an 890, and only its slashing grown by 572.
#[test]
fn minimum_and_slashing_resistance_down_count_between_npcs() {
    use crate::server::modifiers::between_npcs;
    use kawari::ipc::zone::DamageType;
    let mut small = crate::StatusEffects::default();
    small.add(438, 25, 10.0, ObjectId(1));
    let none = crate::StatusEffects::default();
    let close = |value: f32, wanted: f32| assert!((value - wanted).abs() < 0.001, "{value}");
    close(between_npcs(&small, &none, DamageType::Magic), 0.1);
    close(between_npcs(&none, &small, DamageType::Slashing), 1.5);
    let mut cut = crate::StatusEffects::default();
    cut.add(572, 3, 7.2, ObjectId(1));
    close(between_npcs(&none, &cut, DamageType::Slashing), 1.36);
    close(between_npcs(&none, &cut, DamageType::Magic), 1.0);
    close(between_npcs(&none, &none, DamageType::Slashing), 1.0);
}

/// The Crimson Duelist's summoner dies of his Void Call, at 84 % of his health (quest battle 161, BNpcBase 6782, Bob's
/// Chronofoil capture 5f05f877): SetMode `[2, 2]` with it, dead 1.07 s after; any other action leaves him be.
#[test]
fn an_action_that_ends_its_user() {
    use crate::server::actor::ends_with_its_action;
    use crate::server::task::QueuedTaskData;
    let path = format!(
        "{}/../../resources/timelines/QB161Summoner_6782.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let summoner = world.enemy(ENEMY, [0.0, 0.0, 10.0], 34718);
    if let Some(NetworkedActor::Npc { timeline, .. }) = world.instance.find_actor_mut(summoner) {
        *timeline = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    }
    world.sent(player);
    let uses = |world: &mut TestWorld, action| {
        ends_with_its_action(
            &mut world.network.lock(),
            &mut world.instance,
            summoner,
            action,
        );
        world.sent(player).len()
    };
    assert_eq!(uses(&mut world, 870), 0);
    assert!(!world.instance.dying.contains(&summoner));
    assert_eq!(uses(&mut world, 7871), 1);
    assert!(world.instance.dying.contains(&summoner));
    assert_eq!(uses(&mut world, 7871), 0);
    assert!(
        world
            .instance
            .find_tasks(summoner)
            .iter()
            .any(|task| matches!(task.data, QueuedTaskData::FinishDying))
    );
}

/// Bob's Samurai never swung on its own in Master Musosai's quest battle (his server capture of 2026-12-28, zone
/// 1798472202): the client only starts auto-attacking once it's told it's in battle (ActorControl 4), which retail sends
/// with the HaterList's first enemy and takes back with its last, to the player and those near.
#[test]
fn a_player_goes_into_battle_and_leaves_it() {
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    world.sent(player);
    for battle in [true, false] {
        crate::server::set_player_battle(
            &mut world.network.lock(),
            &world.instance,
            player,
            battle,
        );
        let sent = world.sent(player);
        assert_eq!(sent.len(), 1);
        assert!(control_from(&sent[0], player, |category| *category
            == ActorControlCategory::SetBattle { battle }));
    }
}

/// Fuka makes a Samurai quicker: 0.8 s after Shifu retail sent PlayerStats with 90 for haste and 2376 for 2640 between
/// auto-attacks, and the GCD, the Iaijutsu's cast and the auto-attacks followed (2.22 for 2.46 s, 1.6 for 1.76, 2.4 for
/// 2.6; Bob's Chronofoil captures 5f05f877, df31880a and 60bb0f75). The status list tells the player's connection.
#[test]
fn haste_comes_of_the_statuses_and_their_strength() {
    use crate::server::effect::{gain_effect_of_strength, lose_effect_instance};
    use crate::server::modifiers::{haste, strength_dealt_multiplier};
    let given = |statuses: &[(u16, i8)]| {
        let mut effects = crate::StatusEffects::default();
        for (status, strength) in statuses {
            effects.add(*status, 0, 40.0, ObjectId(1));
            effects.set_strength(*status, *strength);
        }
        effects
    };
    assert_eq!(haste(&given(&[])), 100);
    assert_eq!(haste(&given(&[(1299, -10)])), 90);
    // Presence of Mind, Slow, and the two together (retail's 96 and 128.)
    assert_eq!(haste(&given(&[(157, -20)])), 80);
    assert_eq!(haste(&given(&[(9, 15)])), 115);
    assert_eq!(haste(&given(&[(9, 20), (157, -20)])), 96);
    assert_eq!(haste(&given(&[(157, -20), (9, 60)])), 128);
    // Fugetsu isn't haste: it's 10 % more damage, or 13.
    assert_eq!(haste(&given(&[(1298, 10)])), 100);
    let dealt = |strength| strength_dealt_multiplier(&given(&[(1298, strength)]));
    assert!((dealt(10) - 1.10).abs() < 1e-6 && (dealt(13) - 1.13).abs() < 1e-6);

    let mut stats = crate::zone_connection::BaseParameters {
        delay: 2640,
        ..Default::default()
    };
    stats.apply_haste(90);
    assert_eq!((stats.haste, stats.delay), (90, 2376));
    for (delay, haste, wanted) in [(3440, 80, 2752), (3440, 96, 3302), (2000, 160, 3200)] {
        let mut stats = crate::zone_connection::BaseParameters {
            delay,
            ..Default::default()
        };
        stats.apply_haste(haste);
        assert_eq!(stats.delay, wanted);
    }

    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    world.sent(player);
    let told = |world: &mut TestWorld| {
        world
            .sent(player)
            .iter()
            .filter_map(|message| match message {
                FromServer::Haste(haste) => Some(*haste),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    gain_effect_of_strength(
        world.network.clone(),
        crate::ClientId::default(),
        &mut world.instance,
        player,
        (1299, -10),
        0,
        40.0,
        player,
        true,
    );
    assert_eq!(told(&mut world), [90]);
    lose_effect_instance(world.network.clone(), &mut world.instance, player, 1299);
    assert_eq!(told(&mut world), [100]);
}

/// Which side of its target a player is on (`action::side_of`): a quarter in front, a quarter behind and one either side.
#[test]
fn a_target_s_front_flanks_and_rear() {
    use crate::server::{TargetSide, action::side_of};
    // Facing +Z (rotation 0) at the origin.
    let side = |degrees: f32| {
        let angle = degrees.to_radians();
        side_of(
            Vec3A::ZERO,
            0.0,
            Vec3A::new(angle.sin() * 3.0, 5.0, angle.cos() * 3.0),
        )
    };
    for (degrees, wanted) in [
        (0.0, TargetSide::Front),
        (44.0, TargetSide::Front),
        (-44.0, TargetSide::Front),
        (46.0, TargetSide::Flank),
        (-90.0, TargetSide::Flank),
        (134.0, TargetSide::Flank),
        (136.0, TargetSide::Rear),
        (180.0, TargetSide::Rear),
        (-136.0, TargetSide::Rear),
    ] {
        assert_eq!(side(degrees), wanted, "{degrees}");
    }
}

/// A job gauge's gains as an action's results show them (effect 62): Gekko's Getsu was `3E 02 00 00 00 80 B8 00` on
/// retail, Midare Setsugekka's Meditation above 80 `3E 01 .. FF 00`, Jolt's White and Black Mana one effect of two; a
/// Sen they have already, Kenki and what's spent show nothing (Bob's Chronofoil captures.)
#[test]
fn a_gauge_s_gains_show_in_the_results() {
    use crate::lua::{GaugeField, GaugeOp};
    use crate::server::job_gauge::JobGauge;
    use binrw::BinWrite;
    let mut gauge = JobGauge::default();
    let bytes = |gauge: &JobGauge, ops: &[GaugeOp]| {
        gauge
            .shown_gains(ops)
            .iter()
            .map(|effect| {
                let mut out = std::io::Cursor::new(Vec::new());
                effect.write_le(&mut out).unwrap();
                out.into_inner()
            })
            .collect::<Vec<_>>()
    };
    gauge.apply(GaugeOp::Set(GaugeField::Sen, 4), 50);
    let getsu = [
        GaugeOp::Set(GaugeField::Sen, 6),
        GaugeOp::Add(GaugeField::Kenki, 5),
    ];
    assert_eq!(
        bytes(&gauge, &getsu),
        [[0x3e, 2, 0, 0, 0, 0x80, 0xb8, 0].to_vec()]
    );
    gauge.apply(getsu[0], 50);
    assert!(bytes(&gauge, &getsu).is_empty());
    let midare = [
        GaugeOp::Set(GaugeField::Sen, 0),
        GaugeOp::Add(GaugeField::Meditation, 1),
    ];
    assert_eq!(
        bytes(&gauge, &midare),
        [[0x3e, 1, 0, 0, 0, 0x80, 0xff, 0].to_vec()]
    );
    let jolt = [
        GaugeOp::Add(GaugeField::WhiteMana, 2),
        GaugeOp::Add(GaugeField::BlackMana, 2),
    ];
    assert_eq!(
        bytes(&gauge, &jolt),
        [[0x3e, 2, 2, 0, 0, 0x80, 0xba, 0].to_vec()]
    );
}

/// Third Eye goes with the hit it cuts and gives 10 Kenki from 52; Tengentsu leaves its Foresight, which heals over time.
#[test]
fn a_samurai_s_guard_is_spent_on_a_hit() {
    use crate::lua::GaugeField;
    use crate::server::action::spend_on_a_hit;
    for (level, guard, kenki, foresight) in [
        (50, 1232, 0, false),
        (52, 1232, 10, false),
        (82, 3853, 10, true),
    ] {
        let mut world = TestWorld::new();
        let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
        if let Some(NetworkedActor::Player {
            spawn,
            status_effects,
            ..
        }) = world.instance.find_actor_mut(player)
        {
            spawn.common.level = level;
            spawn.common.classjob_id = 34;
            status_effects.add(guard, 10, 4.0, player);
        }
        spend_on_a_hit(&world.network, &mut world.instance, player);
        let Some(NetworkedActor::Player {
            status_effects,
            job_gauge,
            ..
        }) = world.instance.find_actor(player)
        else {
            panic!("no player");
        };
        assert!(status_effects.get(guard).is_none());
        assert_eq!(job_gauge.get(GaugeField::Kenki), kenki, "at {level}");
        assert_eq!(status_effects.get(3854).is_some(), foresight);
        assert_eq!(!world.instance.periodic_effects.is_empty(), foresight);
        // Another hit has nothing to spend.
        spend_on_a_hit(&world.network, &mut world.instance, player);
        let Some(NetworkedActor::Player { job_gauge, .. }) = world.instance.find_actor(player)
        else {
            panic!("no player");
        };
        assert_eq!(job_gauge.get(GaugeField::Kenki), kenki);
    }
}

/// Bob, 2026-12-29, of what still wasn't retail's: "Buffs land the moment you act; on retail they land up to 0.8 s
/// later." A status comes with its action's result, the action's own time after its effect (`landings.rs`), and does
/// nothing before; a counted one counts on from one still on its way; the dead get none.
#[test]
fn a_status_lands_with_its_action_s_result() {
    use crate::server::{
        landings::{self, Arriving, Landing},
        task::QueuedTaskData,
    };
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let mut landing = Landing::new(player, 77, player);
    landing.statuses.push(Arriving {
        status: 76,
        strength: 0,
        param: 0,
        duration: 20.0,
    });
    // Fight or Flight.
    landings::send(&mut world.instance, player, ActionType::Action, 20, landing);
    let has = |world: &TestWorld| {
        world
            .instance
            .find_actor(player)
            .and_then(|actor| actor.status_effects())
            .is_some_and(|effects| effects.get(76).is_some())
    };
    assert!(!has(&world), "nothing before it lands");
    let task = world
        .instance
        .queued_tasks
        .iter()
        .find(|task| matches!(task.data, QueuedTaskData::StatusesLand { .. }))
        .cloned()
        .expect("on its way");
    let left = task
        .point
        .saturating_duration_since(std::time::Instant::now())
        .as_secs_f32();
    assert!((0.55..=0.62).contains(&left), "retail's 0.62 s: {left}");
    let QueuedTaskData::StatusesLand { landing } = &task.data else {
        unreachable!()
    };
    landings::land(&world.network, &mut world.instance, player, landing);
    assert!(has(&world));
    let results: Vec<_> = world
        .sent(player)
        .into_iter()
        .filter_map(|message| match message {
            FromServer::PacketSegment(segment, _) => match segment.data {
                ServerZoneIpcData::EffectResult(result) => Some(result),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].global_sequence, 77);
    assert_eq!(results[0].statuses[0].id, 76);

    // A Vulnerability Up (202) of 2 on its way: the next one's a third.
    let mut second = Landing::new(player, 78, player);
    second.statuses.push(Arriving {
        status: 202,
        strength: 0,
        param: 2,
        duration: 10.0,
    });
    landings::send(&mut world.instance, player, ActionType::Action, 1, second);
    assert_eq!(landings::count_on_its_way(&world.instance, player, 202), 2);

    // Nothing for one who fell meanwhile.
    if let Some(actor) = world.instance.find_actor_mut(player) {
        actor.get_common_spawn_mut().health_points = 0;
        actor.status_effects_mut().unwrap().remove(76);
    }
    landings::land(&world.network, &mut world.instance, player, landing);
    assert!(!has(&world));
}

/// Bob, 2026-12-29: "Meditate gives everything at once instead of over 15 s". 10 Kenki each tick in battle, none out of
/// it, and it ends as he moves or acts, on its way or landed (`channel.rs`.)
#[test]
fn meditate_is_held() {
    use crate::lua::{GaugeField, PeriodicKind, PeriodicSpec};
    use crate::server::{
        channel::{BrokenBy, break_off},
        landings::{self, Arriving, Landing},
        periodic::{add_periodic_effect, periodic_tick},
        task::QueuedTaskData,
    };
    const MEDITATE: u16 = 1231;
    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let give = |world: &mut TestWorld| {
        world
            .instance
            .find_actor_mut(player)
            .and_then(|actor| actor.status_effects_mut())
            .unwrap()
            .add(MEDITATE, 0, 15.0, player);
    };
    let kenki = |world: &TestWorld| match world.instance.find_actor(player) {
        Some(NetworkedActor::Player { job_gauge, .. }) => job_gauge.get(GaugeField::Kenki),
        _ => 0,
    };
    let tick = |world: &mut TestWorld| {
        for effect in &mut world.instance.periodic_effects {
            effect.next_tick = std::time::Instant::now();
        }
        periodic_tick(world.network.clone(), &mut world.instance);
    };
    give(&mut world);
    add_periodic_effect(
        &mut world.instance,
        player,
        player,
        &PeriodicSpec {
            effect_id: MEDITATE,
            kind: PeriodicKind::Gauge(GaugeField::Kenki),
            amount: 10,
            on_self: true,
        },
    );
    tick(&mut world);
    assert_eq!(kenki(&world), 0, "out of battle");
    if let Some(NetworkedActor::Player { conditions, .. }) = world.instance.find_actor_mut(player) {
        conditions.set_condition(Condition::InCombat);
    }
    tick(&mut world);
    tick(&mut world);
    assert_eq!(kenki(&world), 20);

    let held = |status: u16| status == MEDITATE;
    let network = world.network.clone();
    break_off(
        &network,
        &mut world.instance,
        player,
        BrokenBy::Moving,
        held,
    );
    tick(&mut world);
    assert_eq!(kenki(&world), 20, "he moved");

    // And one he moved before it landed never comes.
    let mut landing = Landing::new(player, 5, player);
    landing.statuses.push(Arriving {
        status: MEDITATE,
        strength: 0,
        param: 0,
        duration: 15.0,
    });
    landings::send(
        &mut world.instance,
        player,
        ActionType::Action,
        7497,
        landing,
    );
    break_off(
        &network,
        &mut world.instance,
        player,
        BrokenBy::Acting,
        held,
    );
    assert!(world.instance.queued_tasks.iter().all(|task| !matches!(
        &task.data,
        QueuedTaskData::StatusesLand { landing } if !landing.statuses.is_empty()
    )));
}

/// Bob, 2026-12-29, of Master Musosai's quest battle (157): "I got KO'd by the main man without any visual reason instantly".
/// Beroald's 9503 and 9507 began in the half second his 9502 was on its way: the client had the cast bar, then the 9502's
/// effect, which ends whatever its user is casting, so neither the bar nor the area on the ground was seen (the server's
/// capture zone-1798566215: ActorCast 9507 and ActionEffect 9502 in the same instant, 393.21 s in, and 2071 on him 7 s
/// later.) Retail's began 0.57 to 0.63 s after the 9502's effect, its lock's 0.6.
#[test]
fn an_npc_begins_no_cast_before_its_last_action_is_over() {
    use crate::server::{npc_behavior::own_action_over, task::QueuedTaskData};
    use kawari::ipc::zone::ActionRequest;
    use std::time::{Duration, Instant};

    let mut world = TestWorld::new();
    let beroald = world.enemy(ENEMY, [2.0, 0.0, 2.0], 27779);
    let timeline: kawari::common::Timeline = serde_json::from_str(include_str!(
        "../../../../resources/timelines/QB157Beroald_7852.json"
    ))
    .unwrap();
    if let Some(NetworkedActor::Npc { timeline: his, .. }) = world.instance.find_actor_mut(beroald)
    {
        *his = timeline;
    }
    let now = Instant::now();
    assert_eq!(
        own_action_over(&world.instance, beroald, now),
        Duration::ZERO
    );

    // His Shield Bash is on its way: till it's out and its lock over.
    let instant = |action_id| QueuedTaskData::CastAction {
        request: ActionRequest {
            action_id,
            ..Default::default()
        },
        interruptible: false,
    };
    world.instance.insert_task(
        Default::default(),
        beroald,
        Duration::from_millis(400),
        instant(9502),
    );
    let wait = own_action_over(&world.instance, beroald, now).as_secs_f32();
    assert!((0.99..1.1).contains(&wait), "{wait}");

    // It went out: its lock alone (`execute_action` notes it.)
    world.instance.queued_tasks.clear();
    let lock_over = now + Duration::from_millis(600);
    world.instance.npc_locks.insert(beroald, lock_over);
    assert_eq!(
        own_action_over(&world.instance, beroald, now),
        Duration::from_millis(600)
    );
    assert_eq!(
        own_action_over(&world.instance, beroald, lock_over),
        Duration::ZERO
    );

    // Nor before the step it took is over (retail: 3 of 2,612 casts came with one, all of one action's.)
    world.instance.npc_locks.clear();
    let there = now + Duration::from_millis(134);
    world.instance.npc_arrivals.insert(beroald, there);
    assert_eq!(
        own_action_over(&world.instance, beroald, now),
        Duration::from_millis(134)
    );
    assert_eq!(
        own_action_over(&world.instance, beroald, there),
        Duration::ZERO
    );

    // And his bar runs till its end; an instant action, or a swing on its way, has none.
    let mut cast = crate::server::actor::NpcCast {
        until: now + Duration::from_secs(7),
        length: Duration::from_secs(7),
        target_position: glam::Vec3A::ZERO,
        rotation: 0.0,
        action_id: 9507,
        target: beroald,
    };
    assert_eq!(cast.bar_left(now), Duration::from_secs(7));
    assert_eq!(cast.bar_left(now + Duration::from_secs(8)), Duration::ZERO);
    cast.length = Duration::ZERO;
    assert_eq!(cast.bar_left(now), Duration::ZERO);

    // Someone else's action holds nobody.
    let other = world.enemy(ENEMY + 1, [5.0, 0.0, 2.0], 1605);
    assert_eq!(own_action_over(&world.instance, other, now), Duration::ZERO);
}

/// Master Musosai's archers all shoot as they join in, then each on a clock of its own: the second shot 0.18 to 3.0 s
/// after the first, sixteen of sixteen on retail. In Bob's run of 2026-12-29 all four shot together every 3 s.
#[test]
fn the_archers_second_shots_are_their_own() {
    let archer: kawari::common::Timeline = serde_json::from_str(include_str!(
        "../../../../resources/timelines/QB157Archer_7854.json"
    ))
    .unwrap();
    let clock = archer.auto_attack.unwrap();
    assert_eq!(clock.first, Some(0.0));
    assert_eq!(clock.second, Some([0.18, 3.0]));
    assert_eq!(clock.every, 3.03);
}

/// Sleigh Bells Ring's bell (48515) as retail showed it on those it reached: `3D`, then `1B` with the action, on an NPC, and
/// nothing on an event object (Bob's Chronofoil captures 0b3334f2 and 1e72789c, nine rings.)
#[test]
fn the_bell_s_effects_as_retail_sent_them() {
    use binrw::BinWrite;
    let bytes = |is_object| {
        let mut cursor = std::io::Cursor::new(Vec::new());
        for effect in crate::server::action::event_npc_effects(48515, is_object) {
            effect.write_le(&mut cursor).unwrap();
        }
        cursor.into_inner()
    };
    let mut npc = vec![0u8; 64];
    npc[0] = 0x3D;
    npc[8] = 0x1B;
    npc[13] = 0x80;
    npc[14..16].copy_from_slice(&48515u16.to_le_bytes());
    assert_eq!(bytes(false), npc);
    assert_eq!(bytes(true), vec![0u8; 64]);
}

/// Bob's marks of 2026-12-29 in the Central Shroud: "random wood wailer sentry wondering rather then standing guard?" and
/// "he was standing guard but seems he is set to wonder aimlessly". Layout 3869509, whose drop-in didn't say it stands: a
/// guard always does (871 sightings on retail, his among them for 942 s), and so does a spot that says so.
#[test]
fn a_guard_stands_at_its_post() {
    use crate::server::npc_behavior::stands_at_post;
    use kawari::ipc::zone::CharacterDataFlag;
    let mut world = TestWorld::new();
    let sentry = world.enemy(ENEMY, [-307.5, 63.4, -285.7], 6100);
    let monster = world.enemy(ENEMY + 1, [-280.0, 63.4, -285.7], 126);
    let still = world.enemy(ENEMY + 2, [-250.0, 63.4, -285.7], 126);
    for (id, layout_id, flags) in [
        (sentry, 3869509, CharacterDataFlag::GUARD),
        (monster, 1, CharacterDataFlag::HOSTILE),
        (still, 2, CharacterDataFlag::HOSTILE),
    ] {
        let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(id) else {
            panic!("it's there");
        };
        spawn.common.layout_id = layout_id;
        spawn.character_data_flags = flags;
    }
    world.instance.zone.stationary_npcs.insert(2);
    let stands = |id| {
        let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor(id) else {
            panic!("it's there");
        };
        stands_at_post(&world.instance.zone, spawn)
    };
    assert_eq!(
        (stands(sentry), stands(monster), stands(still)),
        (true, false, true)
    );
}

/// Bob's marks of 2026-12-31 in The Howling Eye (Hard), "razor plume doesn't spread out like in retail": Kawari's plumes,
/// hit as they came, turned on the party and never ran to the monoliths. Retail's (seven Chronofoil captures) stand till
/// they're hurt, 4.9 s at the most, then run at theirs whoever hits them, till it's gone.
#[test]
fn a_plume_stands_and_then_goes_for_its_monolith_alone() {
    use crate::server::npc_behavior::{stand_no_longer, whom_it_goes_for};
    use std::collections::{HashMap, HashSet};
    use std::time::{Duration, Instant};

    let (rock, tank) = (ObjectId(1), ObjectId(2));
    let nobody = HashSet::new();
    let mut enmity = HashMap::from([(rock, 1), (tank, 50000)]);
    let goes_for =
        |fixed, enmity: &HashMap<_, _>| whom_it_goes_for(fixed, enmity, &nobody, Some(rock));
    assert_eq!(goes_for(Some(rock), &enmity), Some(rock));
    assert_eq!(goes_for(None, &enmity), Some(tank));
    // The monolith gone, it turns to whoever has hurt it most.
    enmity.remove(&rock);
    assert_eq!(goes_for(Some(rock), &enmity), Some(tank));

    let mut world = TestWorld::new();
    let now = Instant::now();
    let plumes: Vec<ObjectId> = (0..2)
        .map(|n| world.enemy(ENEMY + n, [n as f32, 0.0, 0.0], 1915))
        .collect();
    for plume in &plumes {
        world
            .instance
            .standing_till_hit
            .insert(*plume, now + Duration::from_secs_f32(4.9));
    }
    let stands = |world: &TestWorld| {
        plumes
            .iter()
            .map(|plume| world.instance.standing_till_hit.contains_key(plume))
            .collect::<Vec<_>>()
    };
    stand_no_longer(&mut world.instance, now + Duration::from_secs(4));
    assert_eq!(stands(&world), [true, true]);
    if let Some(NetworkedActor::Npc { spawn, .. }) = world.instance.find_actor_mut(plumes[0]) {
        spawn.common.health_points -= 1;
    }
    stand_no_longer(&mut world.instance, now + Duration::from_secs(4));
    assert_eq!(stands(&world), [false, true]);
    stand_no_longer(&mut world.instance, now + Duration::from_secs(5));
    assert_eq!(stands(&world), [false, false]);
}

/// The same run: the plume put down at (22.3, -0.1), in the arena's edge, was nearest the navmesh outside the wall and ran
/// round and round on it. It goes in by the nearest spot that has a way to where it's going.
#[test]
fn one_put_in_the_arenas_edge_comes_in() {
    use crate::navmesh::way_from_the_edge;
    use glam::Vec3A;

    // The arena up to 21.5 from the middle, the strip outside it from 22.5.
    let start = Vec3A::new(22.3, 0.0, -0.1);
    let ground = |at: Vec3A| {
        let out = at.length();
        (out <= 21.5 || (22.5..=24.0).contains(&out)).then_some(at)
    };
    let monolith = Vec3A::new(7.9, 0.0, 6.3);
    let way = |from: Vec3A| (from.length() <= 21.5).then(|| vec![from, monolith]);
    let path = way_from_the_edge(start, ground, way).expect("a way in");
    assert!(path[0].length() <= 21.5 && Vec3A::distance(path[0], start) <= 1.01);
    assert_eq!(path.last(), Some(&monolith));
    assert_eq!(way_from_the_edge(start, ground, |_| None), None);
}

/// Bob's Chronofoil capture a65853e2 (2026-12-31, the Keeper of the Lake): over the line to the next deck, the line's log
/// message, the warp within the duty and Duty Support's members beside him; before, only the player was sent, and
/// nothing said.
#[test]
fn over_the_line_to_the_next_deck_with_the_party() {
    use kawari::common::{HandlerId, Position};

    let mut world = TestWorld::new();
    let player = world.player(PLAYER, [0.0, 0.0, 0.0]);
    let bot = world.player_npc(BOT, player, [3.0, 0.0, 0.0]);
    let to = Vec3A::new(100.0, 340.0, -120.0);
    crate::server::zone::send_to_spot(
        &mut world.network.lock(),
        &mut world.instance,
        player,
        Position(to),
        0.0,
        HandlerId::new(HandlerType::GimmickRect, 971),
        2407,
    );
    assert!(world.instance.arriving.contains_key(&player));
    assert!(
        world
            .instance
            .find_actor(bot)
            .unwrap()
            .position()
            .0
            .distance(to)
            < 6.0
    );
    let sent = world.sent(player);
    let packets = |is: &dyn Fn(&ServerZoneIpcData) -> bool, from| {
        sent.iter()
            .filter(|message| packet_from(message, from, is))
            .count()
    };
    assert_eq!(
        packets(
            &|data| matches!(data, ServerZoneIpcData::EventLogMessage2 { .. }),
            player
        ),
        1
    );
    assert_eq!(
        packets(
            &|data| matches!(data, ServerZoneIpcData::PrepareZoning(_)),
            player
        ),
        1
    );
    assert_eq!(
        packets(
            &|data| matches!(data, ServerZoneIpcData::ActorSetPos(_)),
            bot
        ),
        1
    );
}

/// The same capture: one of its enemies went round and round a path of its own, and thirty-one others wandered (Kawari's
/// duties' all stood still); the drop-in says which.
#[test]
fn a_patrol_goes_round_its_path() {
    use crate::server::npc_behavior::next_on_patrol;
    use kawari::common::{DropIn, DropInObjectData};
    use std::collections::HashMap;

    const WALKS: u32 = 5072833;
    let dropin: DropIn = serde_json::from_str(include_str!(
        "../../../../resources/dropins/territory_1063.json"
    ))
    .unwrap();
    let mut world = TestWorld::new();
    let zone = &mut world.instance.zone;
    let mut wander = 0;
    for object in dropin.layers.iter().flat_map(|layer| &layer.objects) {
        match &object.data {
            DropInObjectData::ServerPath(path) => {
                zone.cached_paths.insert(object.layout_id, path.clone());
            }
            DropInObjectData::BattleNpc {
                wanders, patrol, ..
            } => {
                wander += usize::from(wanders.is_some());
                if let Some(path) = patrol {
                    zone.patrols.insert(object.layout_id, *path);
                }
            }
            _ => {}
        }
    }
    assert!(wander > 0);
    let id = ObjectId(ENEMY);
    let mut at = HashMap::new();
    let round: Vec<_> = (0..8)
        .map(|_| next_on_patrol(zone, &mut at, id, WALKS).unwrap())
        .collect();
    assert_eq!(round[0], round[7]);
    assert!(round[..7].windows(2).all(|two| two[0] != two[1]));
    assert_eq!(next_on_patrol(zone, &mut at, id, WALKS + 1), None);
}

/// The same capture: the gunship's bombs over the stern took the party and eighteen of the enemies under them alike.
#[test]
fn a_bomb_takes_both_sides() {
    use crate::server::action::takes_this_side;

    let (party, enemies) = (Some(false), Some(true));
    let takes = |both, side| takes_this_side(both, None, party, side, 4);
    assert_eq!((takes(false, party), takes(false, enemies)), (true, false));
    assert_eq!((takes(true, party), takes(true, enemies)), (true, true));
    // Nobody who doesn't fight.
    assert!(!takes(true, None));
    // On its own side's enemies, whom it's at war with.
    let at_war = [false, true];
    assert!(takes_this_side(false, Some(&at_war), party, enemies, 1));
    assert!(!takes_this_side(false, Some(&at_war), party, enemies, 0));
}

/// Bob's mark of 2027-01-01 in the Navel (Hard), "player bots still being found dead when spawning into this trial":
/// the floor was known when the Duty Finder's seven came, and four of them were put 2.5 yalms behind him at the spots
/// below (his capture), past the 25 yalms the floor was said to be; 1.9 s later they were dead. (The day before's fix was
/// for bots in before the floor was known, and for the party's own.) They come in on retail's spots for its eight, each
/// another's, and stay there till he goes; and nobody falls who wasn't thrown, or stood on a ring that went.
#[test]
fn the_duty_finders_bots_come_into_the_navel_alive() {
    use crate::server::brink::{self, Brink};
    use crate::server::party_bot;
    use glam::Vec3A;
    use kawari::common::Position;
    use std::time::{Duration, Instant};

    let floor = |radius| Brink {
        x: 0.0,
        z: 0.0,
        radius,
        lost_below: -30.0,
        back: Position(Vec3A::ZERO),
    };
    let put = [
        [-1.958, 0.0, 25.554],
        [-0.739, 0.0, 26.388],
        [0.739, 0.0, 26.388],
        [1.958, 0.0, 25.554],
        [1.5, 0.0, 22.0],
        [-1.5, 0.0, 22.0],
        [0.0, 0.0, 21.5],
    ];
    let game_data =
        std::sync::Arc::new(parking_lot::Mutex::new(crate::gamedata::GameData::default()));
    for known in [false, true] {
        let mut world = TestWorld::new();
        world.instance.zone.id = 293;
        let now = Instant::now();
        brink::set(&mut world.instance, Some(floor(25.0)), now);
        let player = world.player(1, [0.0, 0.0, 24.0]);
        if known && let Some(spot) = world.instance.entrance_spot(player, true) {
            if let Some(actor) = world.instance.find_actor_mut(player) {
                actor.get_common_spawn_mut().position = spot;
            }
        }
        let bots: Vec<ObjectId> = (0..7)
            .map(|n| world.player_npc(100 + n, player, put[n as usize]))
            .collect();
        if known {
            brink::set(&mut world.instance, Some(floor(26.4)), now);
            party_bot::come_in(&mut world.instance, &mut game_data.lock(), player);
        }
        let network = world.network.clone();
        for tick in 0..8 {
            brink::update(
                &network,
                &mut world.instance,
                now + Duration::from_millis(500 * tick),
            );
        }
        let party: Vec<Vec3A> = std::iter::once(player)
            .chain(bots)
            .map(|id| {
                let actor = world.instance.find_actor(id).unwrap();
                assert!(actor.get_common_spawn().health_points > 0, "{id} died");
                actor.position().0
            })
            .collect();
        if known {
            let spots = crate::entrance_facing::entrance_spots(293);
            for spot in spots.iter().map(|spot| Vec3A::from_array(*spot)) {
                assert_eq!(party.iter().filter(|at| **at == spot).count(), 1, "{spot}");
            }
            // They stay there, he on his; off he goes, and they go with him.
            let moved = |world: &TestWorld| {
                (100..107)
                    .filter(|id| {
                        let at = world.instance.find_actor(ObjectId(*id)).unwrap().position();
                        !spots.iter().any(|spot| Vec3A::from_array(*spot) == at.0)
                    })
                    .count()
            };
            for _ in 0..4 {
                party_bot::update(&network, &game_data, &mut world.instance);
            }
            assert_eq!(moved(&world), 0);
            if let Some(actor) = world.instance.find_actor_mut(player) {
                actor.get_common_spawn_mut().position = Position(Vec3A::new(0.0, 0.0, 15.0));
            }
            for _ in 0..4 {
                party_bot::update(&network, &game_data, &mut world.instance);
            }
            assert_eq!(moved(&world), 7);
        }
    }
}

/// Bob's marks of 2027-01-01 in the Navel (Hard), "the tank keeps dying", "the fight seems to be killing the player bots more
/// then it should": as the boulders went off his party stood in the one gap they'd left with their Paladin, 5 yalms before
/// Titan (at 238 s of his capture, below), and stayed there. His Rock Buster took four of them and his Mountain Buster, four
/// seconds on, two for good. Retail's only ever hit the tanks. They go round to his sides and back, and the tank keeps
/// him off himself and turned away from them.
#[test]
fn nobody_but_the_tank_stands_before_titan() {
    use crate::server::party_bot::{self, BotRole};
    use crate::server::placement::Front;
    use glam::Vec3A;

    let game_data =
        std::sync::Arc::new(parking_lot::Mutex::new(crate::gamedata::GameData::default()));
    // As they stood at 238 s; and as Titan came down on the Paladin at 207 s, a Black Mage beside him.
    let gap = [
        [3.3, 0.0, 3.8],
        [3.3, 0.0, 4.7],
        [3.1, 0.0, 3.9],
        [3.2, 0.0, 3.5],
        [2.9, 0.0, 4.2],
    ];
    let under = [
        [-0.5, 0.0, 0.7],
        [-2.1, 0.0, 0.7],
        [4.0, 0.0, 1.0],
        [0.0, 0.0, 6.0],
        [-5.0, 0.0, 3.0],
    ];
    for at in [gap, under] {
        let mut world = TestWorld::new();
        world.instance.trial = Some(true);
        // (With no navmesh here, a duty's fight goes on walking straight.)
        world.instance.content_finder_condition_id = 60;
        let player = world.player(1, [-7.0, 0.0, -3.0]);
        let titan = world.enemy(50, [0.0, 0.0, 0.0], 300_000);
        let bots: Vec<ObjectId> = (0..5)
            .map(|n| world.player_npc(100 + n, player, at[n as usize]))
            .collect();
        for (bot, (role, range)) in bots.iter().zip([
            (BotRole::Tank, 3.0),
            (BotRole::Healer, 20.0),
            (BotRole::Dps, 20.0),
            (BotRole::Dps, 3.0),
            (BotRole::Dps, 3.0),
        ]) {
            let bot = world.instance.party_bots.get_mut(bot).unwrap();
            (bot.role, bot.attack_range) = (role, range);
        }
        if let Some(NetworkedActor::Npc {
            enmity,
            timeline,
            spawn,
            ..
        }) = world.instance.find_actor_mut(titan)
        {
            spawn.common.battalion = 4;
            spawn.character_data_flags |= kawari::ipc::zone::CharacterDataFlag::HOSTILE;
            timeline.hitbox_radius = 5.25;
            timeline.attack_range =
                crate::server::npc_behavior::reach_from_edge(timeline.attack_range, 5.25);
            assert_eq!(timeline.attack_range, 7.75);
            enmity.insert(bots[0], 1000);
            enmity.insert(bots[3], 10);
        }
        let network = world.network.clone();
        let mut haters = Default::default();
        // (Eight seconds; from the fifth on nobody but the tank is ever before him, nor the tank under him.)
        for tick in 0..16 {
            party_bot::update(&network, &game_data, &mut world.instance);
            crate::server::npc_behavior::npc_behavior(
                network.clone(),
                game_data.clone(),
                &mut world.instance,
                &mut haters,
            );
            if tick < 8 {
                continue;
            }
            let place = |id: ObjectId| world.instance.find_actor(id).unwrap().position().0;
            let tank = place(bots[0]);
            let front = Front::of(place(titan), 0.0, bots[0], tank);
            let off = |a: Vec3A| Vec3A::new(a.x, 0.0, a.z).distance(place(titan));
            assert!(off(tank) > 3.4, "the tank is under him, at {tank}");
            for bot in &bots[1..] {
                assert!(
                    !front.holds(place(*bot), 0.0),
                    "{bot} is before him at {}",
                    place(*bot)
                );
            }
        }
    }
}
