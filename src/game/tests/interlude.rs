//! Written from specs/05-columns.md, "Start values": they are all that a game needs to go on.

use super::*;

/// What the game remembers, as the top of a case would tell it.
fn interlude_of(game: &Game) -> Interlude {
    let flow = &game.flow;
    let health = |number: usize| game.world.character(number).health;
    let total = |team: usize| {
        let members = (0..flow.careers.len()).filter(|&it| game.world.character(it).team == team);
        members.map(|it| game.shown_health(it)).sum::<i32>()
    };
    let mut by_health: Vec<usize> = (0..flow.teams.len()).collect();
    by_health.sort_by_key(|&team| std::cmp::Reverse(total(team)));
    let bar_place = |team| by_health.iter().position(|&other| other == team);
    let team_past = |(number, team): (usize, &Team)| TeamPast {
        last_player: team.last_player,
        bar_place: bar_place(number),
        usable_weapons: team.usable_weapons.clone().unwrap_or_default(),
    };
    let character_past = |(number, career): (usize, &Career)| CharacterPast {
        last_weapon: career.last_weapon,
        is_as_at_start: career.starting_state.is_some(),
        sick_dose: game.world.character(number).sick_dose,
        open_damage: game.shown_health(number) - health(number),
        displayed_health: Some(game.displayed_health(number)),
    };
    Interlude {
        clock: game.clock(),
        latest_team: Some(flow.team),
        next_side: flow.order.next_side,
        last_teams: flow.order.last_teams.clone(),
        teams: flow.teams.iter().enumerate().map(team_past).collect(),
        characters: flow.careers.iter().enumerate().map(character_past).collect(),
        largest_total: 200,
        worst_loss: Some(TeamLoss { team: 1, points: 30 }),
        has_displayed: false,
        full_gravity: flow.full_gravity,
        turn_message: flow.has_attacked,
    }
}

/// Plays both games with the same input for long enough for a few turns, and compares them all the way.
fn play_alike(mut one: Game, mut other: Game) {
    for frame in 0..1500 {
        let input = if frame % 400 == 399 { SKIP } else { NOTHING };
        (one, other) = (one.advance(&input), other.advance(&input));
        assert_eq!((one.phase(), one.player()), (other.phase(), other.player()), "frame {frame}");
        assert_eq!((one.clock(), one.weapon()), (other.clock(), other.weapon()));
        assert_eq!(one.world(), other.world(), "frame {frame}");
    }
}

#[test]
fn a_game_taken_up_between_turns_goes_on_as_it_would_have() {
    let mut game = in_later_turn(&[0, 1, 0, 1]).advance(&select(Weapon::LAUNCHER));
    let launcher = Selection { weapon: Weapon::LAUNCHER, raised_when_idle: true, aim: None };
    (0..2).for_each(|team| game.set_usable_weapons(team, vec![launcher]));
    game.set_sick_dose(2, 5);
    // The bar of team 1 has to move down, and somebody has to die.
    hurt(&mut game, 1, 30);
    hurt(&mut game, 3, 100);
    let ended = out_of_time(game);
    let taken_up = Game::take_up(ended.world.clone(), RULES, interlude_of(&ended));
    play_alike(ended, taken_up);
}

#[test]
fn a_game_taken_up_knows_who_has_not_had_a_turn_yet() {
    let ended = out_of_time(in_turn(&[0, 0, 1, 1]));
    let taken_up = Game::take_up(ended.world.clone(), RULES, interlude_of(&ended));
    play_alike(ended, taken_up);
}

#[test]
fn half_gravity_outlasts_the_taking_up_of_a_game() {
    let mut game = in_later_turn(&[0, 1]);
    game.halve_gravity();
    let ended = out_of_time(game.advance(&NOTHING));
    let full = ended.flow.full_gravity;
    assert_eq!(ended.world().rules.gravity, full.fraction_of(1, 2));
    let taken_up = Game::take_up(ended.world.clone(), RULES, interlude_of(&ended));
    let begun = until(taken_up, |game| game.phase() == Phase::Running);
    assert_eq!(begun.advance(&NOTHING).world().rules.gravity, full);
}
