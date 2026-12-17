//! Written from specs/09-turn.md, part 2: the start of a turn and the weapon it brings.

use super::*;

#[test]
fn the_start_wait_runs_its_full_time_and_then_the_turn_starts_by_itself() {
    let waiting = until(game_with(&[0, 1], RULES), is_next_wait);
    assert_eq!(waiting.phase(), Phase::StartWait { frames_left: 250 });
    let last = play(waiting, NOTHING, 249);
    assert_eq!(last.phase(), Phase::StartWait { frames_left: 1 });
    assert_eq!((player(&last).idle_frames, last.clock()), (0, 400));
    let begun = last.advance(&NOTHING);
    // It began only after the character's step: no idle frame and no tick of the clock yet.
    assert_eq!(begun.phase(), Phase::Running);
    assert_eq!((player(&begun).idle_frames, begun.clock()), (0, 400));
    let next = begun.advance(&NOTHING);
    assert_eq!((player(&next).idle_frames, next.clock()), (1, 399));
}

#[test]
fn a_key_starts_the_turn_before_it_has_its_effect() {
    let mut waiting = until(game_with(&[0, 1], RULES), is_next_wait);
    waiting.world.character_mut(0).idle_frames = 1999;
    let begun = waiting.clone().advance(&select(Weapon::Launcher));
    assert_eq!((begun.phase(), begun.weapon()), (Phase::Running, Weapon::Launcher));
    assert_eq!((player(&begun).state, player(&begun).idle_frames), (State::Aiming, 1));
    let jumping = waiting.clone().advance(&keys(JUMP));
    assert_eq!(player(&jumping).state, State::Crouch);
    let walking = waiting.clone().advance(&keys(RIGHT));
    assert_eq!(player(&walking).state, State::Walking);

    // Letting go of a key is not pressing one.
    let release = Controls { fire_release: true, ..Controls::NONE };
    assert!(is_next_wait(&waiting.advance(&keys(release))));
}

#[test]
fn a_start_of_either_kind_ends_the_second_way_of_standing() {
    for input in [NOTHING, keys(Controls { face_right: true, ..Controls::NONE })] {
        let mut waiting = until(game_with(&[0, 1], RULES), is_next_wait);
        waiting = play(waiting, NOTHING, 249);
        waiting.world.character_mut(0).state = State::Waiting;
        let begun = waiting.advance(&input);
        assert_eq!((begun.phase(), player(&begun).state), (Phase::Running, State::Standing));
    }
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
        let begun = until(until_wait_of(game.clone(), number), |game| game.phase().is_turn());
        assert_eq!((begun.player(), begun.weapon()), (Some(number), Weapon::None));
    }
    let waiting = until_wait_of(game, 0);
    assert_eq!(waiting.weapon(), Weapon::None);

    // It comes after the step if the turn starts by itself, and before the key otherwise. Nobody raises
    // it for that: the character does so once it has been idle for 25 frames.
    let by_itself = until(waiting.clone(), |game| game.phase().is_turn());
    let key = Controls { face_right: true, ..Controls::NONE };
    let by_key = waiting.advance(&keys(key));
    for (begun, idle) in [(by_itself, 0), (by_key, 1)] {
        assert_eq!(begun.weapon(), Weapon::Launcher);
        assert_eq!((player(&begun).state, player(&begun).idle_frames), (State::Standing, idle));
        let (frames, _) = frames_until(begun, |game| player(game).state == State::Aiming);
        assert_eq!(frames, 25 - idle as usize);
    }
}

#[test]
fn the_key_that_starts_a_turn_already_finds_the_last_weapon() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::Launcher)).advance(&SKIP);
    let mut waiting = until_wait_of(game, 0);
    waiting.world.character_mut(0).state = State::Aiming;
    let begun = waiting.clone().advance(&keys(FIRE));
    assert_eq!(player(&begun).state, State::Charging);
    // A select of the player still comes after the game's own, and raises the weapon.
    waiting.world.character_mut(0).state = State::Standing;
    let begun = waiting.advance(&select(Weapon::Rope));
    assert_eq!((begun.weapon(), player(&begun).state), (Weapon::Rope, State::Aiming));
}

#[test]
fn somebody_whose_last_weapon_is_used_up_gets_another_for_one_turn() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::Launcher)).advance(&SKIP);
    let mut waiting = until_wait_of(game, 0);
    let rope = Selection { weapon: Weapon::Rope, raised_when_idle: true, aim: None };
    waiting.set_weapon_instead(rope);
    let begun = start_turn(waiting);
    assert_eq!(begun.weapon(), Weapon::Rope);
    let next = start_turn(until_wait_of(begun.advance(&SKIP), 0));
    assert_eq!(next.weapon(), Weapon::Launcher);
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
    assert_eq!(start_turn(until_wait_of(ended, 0)).weapon(), Weapon::Rope);
}

#[test]
fn the_weapon_at_the_start_of_a_turn_brings_the_aim_into_its_range_if_it_clamps() {
    for (select_clamps, aim) in [(true, 50000), (false, 60000)] {
        let highest_aim = GroundAim::from_units(50000);
        let weapon = Weapon::Described(OtherWeapon { highest_aim, select_clamps, ..QUICK_WEAPON });
        let game = in_turn(&[0, 1]).advance(&select(weapon)).advance(&SKIP);
        let mut waiting = until_wait_of(game, 0);
        waiting.world.character_mut(0).aim = GroundAim::from_units(60000);
        let by_itself = until(waiting.clone(), |game| game.phase().is_turn());
        for begun in [start_turn(waiting), by_itself] {
            assert_eq!(begun.weapon(), weapon);
            assert_eq!((player(&begun).state, player(&begun).aim.units()), (State::Standing, aim));
        }
    }
}
