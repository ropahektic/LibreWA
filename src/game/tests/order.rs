//! Written from specs/09-turn.md, part 1: who is next, and a turn as a whole.

use super::*;

#[test]
fn teams_take_turns_and_so_do_the_characters_of_each_team() {
    assert_eq!(players_of(game_with(&[0, 0, 1, 1, 1], RULES), 7), [0, 2, 1, 3, 0, 4, 1]);
}

#[test]
fn the_dead_and_teams_without_anybody_are_passed_over() {
    let mut game = game_with(&[0, 0, 0, 1, 2], RULES);
    for number in [1, 3] {
        game.world.bodies.remove_character(number);
    }
    assert_eq!(players_of(game, 5), [0, 4, 2, 4, 0]);
    let mut nobody = game_with(&[0], RULES);
    nobody.world.bodies.remove_character(0);
    assert_eq!(nobody.advance(&NOTHING).phase(), Phase::GameOver);
}

#[test]
fn a_shot_at_a_bystander_goes_through_every_phase_of_the_turn() {
    // At full power the shot flies level and hits the next character, 150 pixels away.
    let aiming = in_turn(&[0, 1]).advance(&select(Weapon::Launcher));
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
        let game = play(in_turn(&[0, 1, 0]), keys(RIGHT), 30).advance(&select(Weapon::Launcher));
        play(play(game, keys(FIRE), 80), NOTHING, 900)
    };
    assert_eq!(run(), run());
}
