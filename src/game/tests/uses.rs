//! Written from specs/09-turn.md, parts 1, 2 and 6: the clock, uses of weapons, the retreat and skipping.

use super::*;

#[test]
fn the_turn_ends_in_the_frame_its_clock_runs_out() {
    // The key that began the turn came before the clock of its frame.
    let begun = in_turn(&[0, 1]);
    assert_eq!(begun.clock(), 399);
    let last = play(begun, NOTHING, 398);
    assert_eq!((last.clock(), last.phase()), (1, Phase::Running));
    let ended = last.advance(&NOTHING);
    // No pause came before, and nobody is picked yet.
    assert_eq!((ended.phase(), ended.player()), (Phase::BetweenTurns, None));
}

#[test]
fn a_use_freezes_the_clock_or_at_least_outlasts_it() {
    for use_freezes_clock in [true, false] {
        let rules = TurnRules { use_freezes_clock, turn_time: 60, ..RULES };
        let game = in_turn_with(&[0, 1], rules).advance(&select(Weapon::LAUNCHER));
        let game = play(game, NOTHING, 49);
        assert_eq!(game.clock(), 9);
        let charging = play(game, keys(FIRE), 30);
        assert_eq!(charging.phase(), Phase::Running);
        assert_eq!(player(&charging).state, State::Charging);
        assert_eq!(charging.clock(), if use_freezes_clock { 9 } else { 0 });
        // The shot is finished, and its retreat is as long as ever.
        let release = Controls { fire_release: true, ..Controls::NONE };
        let retreat =
            until(charging.advance(&keys(release)), |game| game.phase() != Phase::Running);
        assert_eq!(retreat.phase(), Phase::Retreat { frames_left: 150 });
        assert_eq!(retreat.clock(), if use_freezes_clock { 9 } else { 0 });
    }
}

#[test]
fn the_clock_goes_on_once_a_rope_shot_holds() {
    let land = land_where(|_, row| row >= 177 || row <= 60);
    let game = start_turn(Game::new(world_of(&[0, 1], land), RULES));
    let game = game.advance(&select(Weapon::Rope));
    let aim_up = keys(Controls { up: true, ..Controls::NONE });
    let shot = play(game, aim_up, 64).advance(&keys(FIRE));
    assert_eq!(player(&shot).state, State::RopeShot);
    let clock = shot.clock();
    let (frames, attached) = frames_until(shot, |game| player(game).state == State::Rope);
    assert!(frames > 1);
    // In the frame in which it takes hold, the use is over already.
    assert_eq!(attached.clock(), clock - 1);
    let hanging = play(attached, NOTHING, 5);
    assert_eq!((hanging.phase(), hanging.clock()), (Phase::Running, clock - 6));
}

#[test]
fn the_retreat_begins_when_the_shooter_is_done_and_does_not_wait_for_the_projectile() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::LAUNCHER));
    let up = keys(Controls { up: true, ..Controls::NONE });
    let charged = play(play(game, up, 40), keys(FIRE), 40);
    let release = Controls { fire_release: true, ..Controls::NONE };
    let mut game = charged.advance(&keys(release));
    while game.phase() == Phase::Running {
        assert!(player(&game).weapon_in_use);
        assert_eq!(game.weapon(), Weapon::LAUNCHER);
        // From the key until the retreat, selects do nothing.
        game = game.advance(&select(Weapon::Rope));
    }
    assert_eq!(game.phase(), Phase::Retreat { frames_left: 150 });
    assert_eq!((game.weapon(), player(&game).state), (Weapon::None, State::Standing));
    assert_eq!(game.world().projectiles().count(), 1);
}

#[test]
fn in_the_retreat_the_player_moves_but_uses_nothing() {
    let retreat = in_retreat(in_turn(&[0, 1]));
    assert_eq!(retreat.phase(), Phase::Retreat { frames_left: 150 });
    let clock = retreat.clock();
    let fired = play(retreat.clone(), keys(FIRE), 3);
    assert_eq!(player(&fired).state, State::Standing);
    let selected = retreat.clone().advance(&select(Weapon::LAUNCHER));
    assert_eq!(selected.weapon(), Weapon::None);
    let jumped = retreat.clone().advance(&keys(JUMP));
    assert_eq!(player(&jumped).state, State::Crouch);
    let walked = play(retreat, keys(RIGHT), 10);
    assert_eq!((player(&walked).state, walked.clock()), (State::Walking, clock));
}

#[test]
fn the_retreat_ends_with_a_pause_and_then_the_turn_ends_in_another_frame() {
    let retreat = in_retreat(in_turn(&[0, 1]));
    let last = play(retreat, keys(RIGHT), 149);
    assert_eq!(last.phase(), Phase::Retreat { frames_left: 1 });
    let paused = last.advance(&keys(RIGHT));
    assert_eq!(paused.phase(), Phase::RetreatOver);
    // Keys do nothing any more.
    let place = player(&paused).position;
    let ended = paused.advance(&keys(RIGHT));
    assert!(!ended.phase().is_turn());
    assert_eq!(ended.world().character(0).position, place);
}

#[test]
fn a_use_in_a_jump_or_from_the_rope_begins_the_retreat_in_the_frame_of_the_key() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::Described(QUICK_WEAPON)));
    let jumping = until(game.advance(&keys(JUMP)), |game| player(game).state == State::Jumping);
    let used = jumping.advance(&keys(FIRE));
    assert_eq!(used.phase(), Phase::Retreat { frames_left: 150 });
    assert_eq!((used.weapon(), player(&used).state), (Weapon::None, State::Jumping));

    let game = on_rope(&[0, 1], TurnEndHold::Nobody, 0).advance(&select(Weapon::LAUNCHER));
    let used = game.advance(&keys(FIRE));
    assert_eq!(used.phase(), Phase::Retreat { frames_left: 200 });
    assert_eq!((used.weapon(), player(&used).state), (Weapon::None, State::Rope));
    assert_eq!(used.world().projectiles().count(), 1);
}

#[test]
fn the_retreat_allows_to_let_go_and_to_shoot_the_rope_again() {
    let game = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    let used = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    let let_go = used.advance(&keys(JUMP));
    assert_eq!(player(&let_go).state, State::RopeFall);
    let shot = let_go.advance(&keys(FIRE));
    assert!(player(&shot).rope.shot_flying);
    assert!(matches!(shot.phase(), Phase::Retreat { .. }));
}

#[test]
fn the_rope_alone_is_no_use_that_ends_the_attack() {
    let game = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    assert_eq!(game.phase(), Phase::Running);
    let let_go = game.advance(&keys(JUMP));
    let again = let_go.advance(&keys(FIRE));
    assert!(player(&again).rope.shot_flying);
    assert_eq!(play(again, NOTHING, 5).phase(), Phase::Running);
}

/// The phase after the use of a weapon with this entry, on the ground or on the rope.
fn phase_after_use(sequel: Option<Sequel>, on_the_rope: bool) -> Phase {
    let weapon = Weapon::Described(QUICK_WEAPON);
    let mut game =
        if on_the_rope { on_rope(&[0, 1], TurnEndHold::Nobody, 0) } else { in_turn(&[0, 1]) };
    game.flow.rules.sequels.extend(sequel.map(|sequel| (weapon, sequel)));
    let fired = game.advance(&select(weapon)).advance(&keys(FIRE));
    until(fired, |game| !player(game).weapon_in_use).phase()
}

#[test]
fn the_retreat_is_the_longest_that_the_weapon_the_settings_and_the_rope_ask_for() {
    let frames = |frames_left| Phase::Retreat { frames_left };
    let retreat = |at_least| Some(Sequel::Retreat { at_least });
    let on_the_ground = [None, retreat(149), retreat(170), retreat(300)];
    assert_eq!(
        on_the_ground.map(|sequel| phase_after_use(sequel, false)),
        [150, 150, 170, 300].map(frames)
    );
    assert_eq!(
        on_the_ground.map(|sequel| phase_after_use(sequel, true)),
        [200, 200, 200, 300].map(frames)
    );
}

#[test]
fn the_turn_goes_on_after_a_tool_that_does_no_damage() {
    for on_the_rope in [false, true] {
        assert_eq!(phase_after_use(Some(Sequel::TurnGoesOn), on_the_rope), Phase::Running);
    }
}

#[test]
fn only_what_was_fired_holds_up_the_end_of_the_retreat() {
    // The shot is still in the air when the short retreat is over.
    let rules = TurnRules { retreat_time: 5, ..RULES };
    let game = in_turn_with(&[0, 1], rules).advance(&select(Weapon::LAUNCHER));
    let up = keys(Controls { up: true, ..Controls::NONE });
    let charged = play(play(game, up, 40), keys(FIRE), 40);
    let release = Controls { fire_release: true, ..Controls::NONE };
    let mut game = until(charged.advance(&keys(release)), |game| {
        !game.phase().is_turn() || { game.phase() == Phase::RetreatOver }
    });
    let mut frames = 0;
    while game.world().projectiles().count() == 1 {
        assert_eq!(game.phase(), Phase::RetreatOver);
        game = game.advance(&NOTHING);
        frames += 1;
    }
    assert!(frames > 20);
    // It went off in this very frame.
    assert_eq!((game.phase(), game.world().blasts.len()), (Phase::BetweenTurns, 1));

    // Whoever jumps does not hold it up.
    let last = play(in_retreat(in_turn(&[0, 1])), NOTHING, 149 - 20);
    let paused = until(last.advance(&keys(JUMP)), |game| game.phase() == Phase::RetreatOver);
    assert_eq!(player(&paused).state, State::Jumping);
    let ended = paused.advance(&NOTHING);
    assert_eq!(ended.phase(), Phase::BetweenTurns);
    assert_eq!(ended.world().character(0).state, State::Jumping);
}

#[test]
fn a_weapon_without_a_retreat_pauses_the_turn_one_frame_after_its_use_and_ends_it_in_the_next() {
    let rules =
        TurnRules { sequels: vec![(Weapon::Described(QUICK_WEAPON), Sequel::TurnEnds)], ..RULES };
    let used = in_retreat(in_turn_with(&[0, 1], rules));
    assert_eq!((used.phase(), used.weapon()), (Phase::Retreat { frames_left: 1 }, Weapon::None));
    let paused = used.advance(&NOTHING);
    assert_eq!(paused.phase(), Phase::RetreatOver);
    assert_eq!(paused.advance(&NOTHING).phase(), Phase::BetweenTurns);
}

#[test]
fn skipping_ends_the_turn_in_the_next_frame_without_a_retreat_or_a_pause() {
    let aiming = in_turn(&[0, 1, 2]).advance(&select(Weapon::LAUNCHER));
    let clock = aiming.clock();
    let mut skipped = aiming.advance(&SKIP);
    assert_eq!((skipped.phase(), skipped.clock()), (Phase::Running, clock));
    // It is a use: nothing else can begin, and no damage interrupts it.
    hurt(&mut skipped, 1, 10);
    let ended = skipped.advance(&keys(Controls { fire: true, ..JUMP }));
    assert_eq!((ended.phase(), ended.clock()), (Phase::BetweenTurns, clock));
    assert_eq!((ended.weapon(), ended.world().character(0).state), (Weapon::None, State::Standing));
    // The team is still in the game, and the weapon is still the one it chose last.
    assert_eq!(ended.teams_left(), [0, 1, 2]);
    assert_eq!(start_turn(until_wait_of(ended, 0)).weapon(), Weapon::LAUNCHER);
}

#[test]
fn nobody_skips_the_turn_during_a_shot() {
    let charging = in_turn(&[0, 1]).advance(&select(Weapon::LAUNCHER)).advance(&keys(FIRE));
    let later = play(charging, SKIP, 5);
    assert_eq!((later.phase(), player(&later).state), (Phase::Running, State::Charging));
}

#[test]
fn giving_up_on_the_rope_leaves_no_retreat_and_goes_by_the_rule_of_the_rope() {
    let after = |hold, surrenders| {
        let game = on_rope(&[0, 1, 2], hold, 200000);
        let ended = if surrenders {
            let mut pressed = game.advance(&NOTHING);
            pressed.surrender(0);
            pressed.advance(&NOTHING)
        } else {
            game.advance(&SKIP).advance(&NOTHING)
        };
        assert_eq!(ended.phase(), Phase::BetweenTurns);
        assert_eq!(ended.teams_left().contains(&0), !surrenders);
        ended.world().character(0).state
    };
    for surrenders in [false, true] {
        assert_eq!(after(TurnEndHold::Nobody, surrenders), State::Tumbling);
        assert_eq!(after(TurnEndHold::Everybody, surrenders), State::Rope);
    }
}

#[test]
fn from_the_rope_a_use_leaves_the_retreat_of_the_rope_at_least() {
    let retreat = Phase::Retreat { frames_left: 200 };
    assert_eq!(phase_after_use(Some(Sequel::TurnEnds), true), retreat);
    // It is no more than the least length: the one of the ground stays if it is longer.
    let mut game = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    game.flow.rules.rope_retreat_time = 100;
    let used = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    assert_eq!(used.phase(), Phase::Retreat { frames_left: 150 });
}

/// A shot of the twin gun from its press on, up to the frame in which the shooter is free again.
fn shoot_twin_gun(game: Game) -> Game {
    let shooting = game.advance(&keys(FIRE));
    assert_eq!(player(&shooting).state, State::Firing);
    until(shooting, |game| !player(game).weapon_in_use)
}

#[test]
fn the_first_shot_of_the_twin_gun_pauses_the_turn_until_the_world_is_still() {
    let mut game = in_later_turn(&[0, 1]).advance(&select(Weapon::TwinGun));
    let clock = game.clock();
    // It goes straight up and meets nothing. The pause begins in its own frame, 45 after the press.
    game.world.character_mut(0).aim = GroundAim::STRAIGHT_UP;
    let firing = play(game.advance(&keys(FIRE)), NOTHING, 44);
    assert_eq!((firing.phase(), player(&firing).state), (Phase::Running, State::Firing));
    let shot = firing.advance(&NOTHING);
    assert_eq!((shot.phase(), player(&shot).state), (Phase::DamagePause, State::AfterShot));
    // 12 frames later nobody is busy any more, but keys do nothing yet.
    let between = play(shot, NOTHING, 12);
    assert_eq!((between.phase(), between.weapon()), (Phase::DamagePause, Weapon::TwinGun));
    assert_eq!((player(&between).state, between.clock()), (State::Aiming, clock));
    // The frame before was the last active one.
    let waiting = play(between, keys(RIGHT), 10);
    assert_eq!((player(&waiting).state, waiting.phase()), (State::Aiming, Phase::DamagePause));
    let still = waiting.advance(&NOTHING);
    assert_eq!((still.phase(), still.clock()), (Phase::Running, clock));
    assert_eq!(still.clone().advance(&NOTHING).clock(), clock - 1);
    let walked = play(still, keys(RIGHT), 30);
    assert!(player(&walked).position.x > Fixed::from_pixels(100));
    let after = shoot_twin_gun(walked);
    assert_eq!(
        (after.phase(), after.weapon()),
        (Phase::Retreat { frames_left: 150 }, Weapon::None)
    );
    assert_eq!(player(&after).state, State::Standing);
}

#[test]
fn damage_of_the_first_shot_of_two_is_dealt_with_before_the_clock_runs_again() {
    let mut game = in_later_turn(&[0, 1]).advance(&select(Weapon::TwinGun));
    let clock = game.clock();
    game.world.character_mut(0).aim = GroundAim::LEVEL;
    let between = shoot_twin_gun(game);
    assert_eq!(between.world().character(1).health, 75);
    let paused = until(between, is_paused);
    let resumed = until(paused, |game| !is_paused(game));
    assert_eq!((resumed.phase(), resumed.clock()), (Phase::Running, clock));
    assert_eq!((resumed.shown_health(1), resumed.weapon()), (75, Weapon::TwinGun));
    assert_eq!(resumed.advance(&NOTHING).clock(), clock - 1);
}
