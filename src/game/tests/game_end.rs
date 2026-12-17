//! Written from specs/09-turn.md, part 6: the end of the game, and teams that give up.

use super::*;

#[test]
fn a_running_turn_ends_at_once_when_only_one_side_is_left() {
    let mut game = in_turn(&[0, 1, 0]);
    hurt(&mut game, 1, 100);
    // Everything was still. There is no pause and no retreat.
    let ended = game.advance(&NOTHING);
    assert_eq!((ended.phase(), ended.shown_health(1)), (Phase::BetweenTurns, 100));
    // The damage is still shown, and the dead still die.
    let dying = until(ended, |game| game.world().character(1).state == State::Dying);
    assert_eq!((dying.phase(), dying.shown_health(1)), (Phase::BetweenTurns, 0));
    let over = until(dying, |game| game.phase() == Phase::GameOver);
    assert_eq!(over.world().bodies.graves().count(), 1);
    assert_eq!((over.teams_left(), over.player()), (vec![0], None));
    let later = play(over, keys(JUMP), 300);
    assert_eq!(later.phase(), Phase::GameOver);
    assert_eq!(later.world().character(0).state, State::Standing);
}

#[test]
fn the_retreat_ends_too_once_the_game_is_decided_and_still() {
    let mut retreat = in_retreat(in_turn(&[0, 1]));
    hurt(&mut retreat, 1, 100);
    let (frames, ended) = frames_until(retreat, |game| !game.phase().is_turn());
    assert!(frames <= 12);
    assert_eq!(until(ended, |game| game.phase() == Phase::GameOver).teams_left(), [0]);
}

#[test]
fn teams_that_play_together_win_together() {
    for allied in [true, false] {
        let alliances = if allied { vec![vec![2, 0]] } else { Vec::new() };
        let mut game = in_turn_with(&[0, 1, 2], TurnRules { alliances, ..RULES });
        hurt(&mut game, 1, 100);
        let later = until(game.advance(&SKIP), |game| {
            is_next_wait(game) || game.phase() == Phase::GameOver
        });
        assert_eq!(later.phase() == Phase::GameOver, allied);
        assert_eq!(later.teams_left(), [0, 2]);
    }
}

#[test]
fn nobody_wins_if_all_die() {
    let mut game = in_turn(&[0, 1]);
    hurt(&mut game, 0, 100);
    hurt(&mut game, 1, 100);
    let over = until(game, |game| game.phase() == Phase::GameOver);
    assert_eq!(over.teams_left(), []);
    assert_eq!(over.world().bodies.graves().count(), 2);
}

#[test]
fn a_game_is_not_over_while_the_world_is_busy() {
    let game = in_turn(&[0, 1]).advance(&keys(JUMP));
    let mut jumping = until(game, |game| player(game).state == State::Jumping);
    hurt(&mut jumping, 1, 100);
    assert_eq!(jumping.advance(&NOTHING).phase(), Phase::Running);
}

#[test]
fn a_team_that_surrenders_is_no_side_any_more() {
    let waiting = until(game_with(&[0, 1], RULES), is_next_wait);
    for (game, team) in
        [(waiting.clone(), 0), (waiting.clone(), 1), (start_turn(waiting.clone()), 0)]
    {
        let mut game = game;
        game.surrender(team);
        let ended = game.advance(&NOTHING);
        assert!(!is_next_wait(&ended) && !ended.phase().is_turn());
        let over = until(ended, |game| game.phase() == Phase::GameOver);
        assert_eq!(over.teams_left(), [1 - team]);
        // Its characters are still there.
        assert_eq!(over.world().character(team).health, 100);
    }
}

#[test]
fn a_game_goes_on_without_the_team_that_surrendered_while_two_sides_are_left() {
    let mut game = in_turn(&[0, 1, 2, 0]);
    game.surrender(0);
    let ended = game.advance(&NOTHING);
    assert_eq!(ended.phase(), Phase::BetweenTurns);
    assert_eq!(players_of(ended.clone(), 4), [1, 2, 1, 2]);

    // Its turn is also taken away while it waits for a key. Nobody waits for its second character.
    let mut waiting = until_wait_of(in_turn(&[0, 1, 2, 0]), 3);
    waiting.surrender(0);
    assert_eq!(players_of(waiting.advance(&NOTHING), 3), [1, 2, 1]);
    let mut running = in_turn(&[0, 1, 2, 0]);
    (1..3).for_each(|number| running.flow.careers[number].starting_state = None);
    running.surrender(0);
    assert_eq!(running.advance(&NOTHING).world().unrest, 100);
}
