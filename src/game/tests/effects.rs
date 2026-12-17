//! Written from specs/09-turn.md, parts 2b and 6: the effects of a turn and the wind.

use super::*;

#[test]
fn a_turn_brings_the_wind_it_was_given_unless_it_is_the_first_of_its_character() {
    let mut game = in_turn(&[0, 1]);
    game.set_next_wind(Fixed::from_units(1872));
    let wind = |game: &Game| game.world().rules.wind.units();
    let second = until(game.advance(&SKIP), is_next_wait);
    assert_eq!((second.player(), wind(&second)), (Some(1), 0));
    let third = until(second.advance(&SKIP), is_next_wait);
    assert_eq!((third.player(), wind(&third)), (Some(0), 1872));
    let fourth = until(third.advance(&SKIP), is_next_wait);
    assert_eq!((fourth.player(), wind(&fourth)), (Some(1), 1872));
}

/// The gravity, and how many times the usual damage is done.
fn effects(game: &Game) -> (i32, i32) {
    (game.world().rules.gravity.units(), game.world().rules.damage_factor)
}

const NO_EFFECTS: (i32, i32) = (15728, 1);

/// The end of a turn whose player has halved the gravity and doubled the damage.
fn after_turn_with_effects(teams: &[usize]) -> Game {
    let mut game = in_turn(teams);
    game.halve_gravity();
    game.double_damage();
    assert_eq!(effects(&game), NO_EFFECTS);
    let game = game.advance(&NOTHING);
    assert_eq!(effects(&game), (7864, 2));
    out_of_time(play(game, NOTHING, 20))
}

#[test]
fn doubled_damage_ends_one_frame_before_the_next_start_wait_and_halved_gravity_after_it() {
    let ended = after_turn_with_effects(&[0, 1]);
    let last = play(ended, NOTHING, 11);
    assert_eq!(effects(&last), (7864, 2));
    let due = last.advance(&NOTHING);
    assert!(is_between_turns(&due));
    assert_eq!(effects(&due), (7864, 1));
    let waiting = due.advance(&NOTHING);
    assert!(is_next_wait(&waiting));

    // The first frame with the turn ends it. After a start by itself that is the frame after it.
    let by_key = start_turn(waiting.clone());
    assert_eq!(effects(&by_key), NO_EFFECTS);
    let by_itself = until(waiting, |game| game.phase().is_turn());
    assert_eq!(effects(&by_itself), (7864, 1));
    assert_eq!(effects(&by_itself.advance(&NOTHING)), NO_EFFECTS);
}

#[test]
fn the_effects_of_a_turn_do_not_come_back_with_the_next_turn_of_the_team() {
    let again = until_wait_of(after_turn_with_effects(&[0, 1]), 0);
    let again = start_turn(again);
    assert_eq!(effects(&again), NO_EFFECTS);
    assert_eq!(effects(&play(again, NOTHING, 5)), NO_EFFECTS);
}

#[test]
fn the_effects_of_a_turn_end_with_the_first_death_after_it() {
    let mut game = in_turn(&[0, 1, 1, 1]);
    game.halve_gravity();
    game.double_damage();
    let mut game = play(game, NOTHING, 2);
    hurt(&mut game, 2, 100);
    // A death in the pause of the turn itself does not end them.
    let mut resumed = until(until(game, is_paused), |game| game.phase() == Phase::Running);
    assert!(!resumed.world().bodies.is_present(2));
    assert_eq!(effects(&resumed), (7864, 2));

    hurt(&mut resumed, 1, 100);
    let mut dying = out_of_time(resumed);
    while dying.world().character(1).state != State::Dying {
        // The frame in which it begins to die still moves everything with half of the gravity.
        assert_eq!(effects(&dying), (7864, 2));
        dying = dying.advance(&NOTHING);
    }
    assert_eq!(effects(&dying), NO_EFFECTS);
}

#[test]
fn nobody_can_change_the_world_between_turns() {
    let mut game = game_with(&[0, 1], RULES);
    game.halve_gravity();
    game.double_damage();
    assert_eq!(effects(&play(game, NOTHING, 5)), NO_EFFECTS);
}
