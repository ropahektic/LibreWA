//! Written from specs/09-turn.md, part 2: the start of a turn, the weapon it brings, and the wait of its
//! clock.

use super::*;

#[test]
fn a_turn_starts_with_a_wait_in_which_only_its_clock_stands_still() {
    let waiting = until(game_with(&[0, 1], RULES), is_next_wait);
    assert_eq!(waiting.phase(), Phase::StartWait { frames_left: 250 });
    assert!(waiting.phase().is_turn() && waiting.phase().allows_weapons());
    assert_eq!((waiting.player(), waiting.clock()), (Some(0), 400));
    // The turn began after the character's step, so the count of its idle frames begins in the next one.
    assert_eq!(player(&waiting).idle_frames, 0);
    let last = play(waiting, NOTHING, 249);
    assert_eq!(last.phase(), Phase::StartWait { frames_left: 1 });
    assert_eq!((player(&last).idle_frames, last.clock()), (249, 400));
    // The clock counts in the frame in which the wait ends.
    let running = last.advance(&NOTHING);
    assert_eq!(running.phase(), Phase::Running);
    assert_eq!((player(&running).idle_frames, running.clock()), (250, 399));
}

#[test]
fn the_first_key_ends_the_wait_and_has_its_effect() {
    let mut waiting = until(game_with(&[0, 1], RULES), is_next_wait);
    waiting.world.character_mut(0).idle_frames = 1999;
    let selected = waiting.clone().advance(&select(Weapon::Launcher));
    assert_eq!((selected.phase(), selected.weapon()), (Phase::Running, Weapon::Launcher));
    assert_eq!((player(&selected).state, player(&selected).idle_frames), (State::Aiming, 1));
    let jumping = waiting.clone().advance(&keys(JUMP));
    let walking = waiting.clone().advance(&keys(RIGHT));
    assert_eq!(player(&jumping).state, State::Crouch);
    assert_eq!(player(&walking).state, State::Walking);
    for game in [selected, jumping, walking] {
        assert_eq!((game.phase(), game.clock()), (Phase::Running, 399));
    }

    // Letting go of a key is not pressing one.
    let release = Controls { fire_release: true, ..Controls::NONE };
    assert!(is_next_wait(&waiting.advance(&keys(release))));
}

#[test]
fn the_start_of_a_turn_ends_the_second_way_of_standing() {
    let mut ended = out_of_time(in_turn(&[0, 1]));
    ended.world.character_mut(1).state = State::Waiting;
    let waiting = until(ended, is_next_wait);
    assert_eq!((waiting.player(), player(&waiting).state), (Some(1), State::Standing));
}

#[test]
fn only_the_player_obeys_and_only_in_its_turn() {
    let before = game_with(&[0, 1], RULES);
    let untouched = before.world.character(0).clone();
    let after = before.advance(&keys(JUMP));
    assert_eq!(after.world.character(0).state, untouched.state);
    let walked = play(in_turn(&[0, 1]), keys(RIGHT), 20);
    assert!(walked.world.character(0).position.x > untouched.position.x);
    assert_eq!(walked.world.character(1).state, State::Standing);
}

#[test]
fn every_turn_starts_with_the_last_weapon_of_the_character_itself() {
    let game = in_turn(&[0, 1, 0]).advance(&select(Weapon::Launcher)).advance(&SKIP);
    // Neither the other team nor the team mate has chosen any.
    for number in [1, 2] {
        assert_eq!(until_wait_of(game.clone(), number).weapon(), Weapon::None);
    }
    // Nobody raises it for that: the character does so once it has been idle for 25 frames, whether the
    // clock runs or not.
    let waiting = until_wait_of(game, 0);
    assert_eq!((waiting.weapon(), player(&waiting).state), (Weapon::Launcher, State::Standing));
    let (frames, aiming) = frames_until(waiting, |game| player(game).state == State::Aiming);
    assert_eq!((frames, is_next_wait(&aiming)), (25, true));
}

#[test]
fn the_first_key_of_a_turn_already_finds_the_last_weapon() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::Launcher)).advance(&SKIP);
    let mut waiting = until_wait_of(game, 0);
    let chosen = waiting.clone().advance(&select(Weapon::Rope));
    assert_eq!((chosen.weapon(), player(&chosen).state), (Weapon::Rope, State::Aiming));
    waiting.world.character_mut(0).state = State::Aiming;
    assert_eq!(player(&waiting.advance(&keys(FIRE))).state, State::Charging);
}

#[test]
fn somebody_whose_last_weapon_is_used_up_gets_the_first_one_that_its_team_can_use() {
    let held = |weapon| Selection { weapon, raised_when_idle: true, aim: None };
    let weapon_at_start = |usable: &[Weapon]| {
        let mut game = in_turn(&[0, 1]).advance(&select(Weapon::Launcher)).advance(&SKIP);
        game.set_usable_weapons(0, usable.iter().map(|&weapon| held(weapon)).collect());
        until_wait_of(game, 0).weapon()
    };
    let described = Weapon::Described(QUICK_WEAPON);
    assert_eq!(weapon_at_start(&[described, Weapon::Rope]), described);
    assert_eq!(weapon_at_start(&[described, Weapon::Launcher]), Weapon::Launcher);
    assert_eq!(weapon_at_start(&[]), Weapon::None);

    // The same goes for somebody who has never chosen any.
    let mut game = game_with(&[0, 1], RULES);
    game.set_usable_weapons(0, vec![held(Weapon::Rope), held(Weapon::Launcher)]);
    assert_eq!(until(game, is_next_wait).weapon(), Weapon::Rope);
}

#[test]
fn a_weapon_that_the_game_picks_does_not_become_the_last_one_chosen() {
    let held = |weapon| Selection { weapon, raised_when_idle: true, aim: None };
    let mut game = in_turn(&[0, 1]).advance(&select(Weapon::Launcher)).advance(&SKIP);
    game.set_usable_weapons(0, vec![held(Weapon::Rope)]);
    let mut waiting = until_wait_of(game, 0);
    assert_eq!(waiting.weapon(), Weapon::Rope);
    waiting.set_usable_weapons(0, vec![held(Weapon::Rope), held(Weapon::Launcher)]);
    assert_eq!(until_wait_of(waiting.advance(&SKIP), 0).weapon(), Weapon::Launcher);
}

#[test]
fn a_select_in_the_last_frame_of_a_turn_acts_before_the_weapon_is_put_away() {
    let mut game = play(in_turn(&[0, 1]), NOTHING, 10);
    game.flow.clock = 1;
    game.world.character_mut(0).aim = GroundAim::from_units(24576);
    let ended = game.advance(&select(Weapon::Rope));
    assert_eq!((ended.phase(), ended.weapon()), (Phase::BetweenTurns, Weapon::None));
    let character = ended.world().character(0);
    assert_eq!((character.state, character.idle_frames), (State::Standing, 1));
    assert_eq!(character.aim, GroundAim::LEVEL);
    assert_eq!(until_wait_of(ended, 0).weapon(), Weapon::Rope);
}

#[test]
fn the_weapon_at_the_start_of_a_turn_brings_the_aim_into_its_range_if_it_clamps() {
    for (select_clamps, aim) in [(true, 50000), (false, 60000)] {
        let highest_aim = GroundAim::from_units(50000);
        let weapon = Weapon::Described(OtherWeapon { highest_aim, select_clamps, ..QUICK_WEAPON });
        let mut game = in_turn(&[0, 1]).advance(&select(weapon)).advance(&SKIP);
        game.world.character_mut(0).aim = GroundAim::from_units(60000);
        let waiting = until_wait_of(game, 0);
        assert_eq!(waiting.weapon(), weapon);
        assert_eq!((player(&waiting).state, player(&waiting).aim.units()), (State::Standing, aim));
    }
}
