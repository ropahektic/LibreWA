//! Written from specs/09-turn.md, part 1: who is next, and a turn as a whole.

use super::*;

#[test]
fn teams_take_turns_and_so_do_the_characters_of_each_team() {
    // After four turns only character 4 has not had its first one, so its team plays twice in a row.
    assert_eq!(players_of(game_with(&[0, 0, 1, 1, 1], RULES), 7), [0, 2, 1, 3, 4, 0, 2]);
}

#[test]
fn two_teams_on_one_side_play_half_as_often_as_a_team_alone_on_its_side() {
    let rules = TurnRules { sides: vec![0, 0, 1], ..RULES };
    // Characters 2 and 3 play for the team that is alone. Everybody has had a turn after the fourth.
    assert_eq!(players_of(game_with(&[0, 1, 2, 2], rules), 8), [0, 2, 1, 3, 0, 2, 1, 3]);
}

#[test]
fn the_turns_go_round_the_sides_by_their_numbers_and_not_by_those_of_the_teams() {
    let rules = TurnRules { sides: vec![1, 0, 1], ..RULES };
    assert_eq!(players_of(game_with(&[0, 1, 2], rules), 7), [1, 0, 2, 1, 0, 1, 2]);
}

#[test]
fn teams_without_a_newcomer_wait_until_everybody_has_had_a_first_turn() {
    // Team 0 has one character and team 1 three: once 0 and 1 have played, only team 1 has newcomers.
    assert_eq!(players_of(game_with(&[0, 1, 1, 1], RULES), 7), [0, 1, 2, 3, 0, 1, 0]);
}

#[test]
fn the_dead_and_teams_without_anybody_are_passed_over() {
    let mut game = game_with(&[0, 0, 0, 1, 2], RULES);
    for number in [1, 3] {
        game.world.bodies.remove_character(number);
    }
    assert_eq!(players_of(game, 5), [0, 4, 2, 4, 0]);
    let mut nobody = world_of(&[0], flat_floor());
    nobody.bodies.remove_character(0);
    assert_eq!(Game::new(nobody, RULES).advance(&NOTHING).phase(), Phase::GameOver);
}

#[test]
fn a_shot_at_a_bystander_goes_through_every_phase_of_the_turn() {
    // At full power the shot flies level and hits the next character, 150 pixels away.
    let aiming = in_turn(&[0, 1]).advance(&select(Weapon::LAUNCHER));
    let mut game = aiming.advance(&keys(FIRE));
    let mut phases = vec![game.phase()];
    while phases.len() < 5 {
        game = game.advance(&NOTHING);
        let kind = std::mem::discriminant(&game.phase());
        if phases.last().is_none_or(|last| std::mem::discriminant(last) != kind) {
            phases.push(game.phase());
        }
    }
    let (retreat, wait) =
        (Phase::Retreat { frames_left: 150 }, Phase::StartWait { frames_left: 250 });
    let expected = [Phase::Running, retreat, Phase::RetreatOver, Phase::BetweenTurns, wait];
    assert_eq!(phases, expected);
    let health = game.world().character(1).health;
    assert!(health < 100);
    assert_eq!((game.player(), game.shown_health(1)), (Some(1), health));
    assert_eq!(game.world().character(0).health, 100);
}

#[test]
fn the_same_input_gives_the_same_game() {
    let run = || {
        let game = play(in_turn(&[0, 1, 0]), keys(RIGHT), 30).advance(&select(Weapon::LAUNCHER));
        play(play(game, keys(FIRE), 80), NOTHING, 900)
    };
    assert_eq!(run(), run());
}
