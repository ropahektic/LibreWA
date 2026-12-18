//! Written from specs/09-turn.md, part 4: the damage display, the deaths, and how long everything takes.

use super::*;

#[test]
fn a_death_in_the_pause_is_over_before_the_turn_goes_on() {
    let mut game = in_turn(&[0, 1, 1]);
    hurt(&mut game, 2, 100);
    let dying = until(game, |game| game.world().character(2).state == State::Dying);
    assert_eq!(dying.phase(), Phase::DamagePause);
    let resumed = until(dying, |game| game.phase() == Phase::Running);
    assert!(!resumed.world().bodies.is_present(2) && resumed.world().is_settled());
    assert_eq!(resumed.player(), Some(0));
    assert!(resumed.world().bodies.graves().all(|grave| grave.resting));
}

#[test]
fn the_pause_waits_for_the_end_of_a_use_and_for_whoever_is_on_the_rope() {
    let mut charging = in_turn(&[0, 1]).advance(&select(Weapon::LAUNCHER)).advance(&keys(FIRE));
    hurt(&mut charging, 1, 30);
    charging.world.unrest = 0;
    assert_eq!(charging.advance(&NOTHING).phase(), Phase::Running);

    let mut hanging = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    hurt(&mut hanging, 1, 30);
    let hanging = play(hanging, NOTHING, 40);
    assert_eq!((hanging.phase(), player(&hanging).state), (Phase::Running, State::Rope));
}

#[test]
fn damage_in_the_retreat_waits_for_its_end() {
    let mut retreat = in_retreat(in_turn(&[0, 1]));
    hurt(&mut retreat, 1, 30);
    let last = play(retreat, NOTHING, 149);
    assert!(last.world().is_settled());
    assert_eq!((last.phase(), last.shown_health(1)), (Phase::Retreat { frames_left: 1 }, 100));
    let next = until(last, is_next_wait);
    assert_eq!((next.player(), next.shown_health(1)), (Some(1), 70));
}

#[test]
fn the_next_start_wait_begins_one_frame_after_the_first_still_one() {
    let frames_to_wait = |game: Game| {
        let ended = out_of_time(game);
        frames_until(ended, is_next_wait).0
    };
    assert_eq!(frames_to_wait(in_later_turn(&[0, 1])), 100 + 1);
    // It is shorter while somebody has not played, or is waiting for its next turn.
    assert_eq!(frames_to_wait(in_turn(&[0, 1])), 12 + 1);
    let mut game = in_later_turn(&[0, 1]);
    game.world.character_mut(1).state = State::Waiting;
    assert_eq!(frames_to_wait(game), 36 + 1);
}

#[test]
fn whoever_moves_after_the_turn_cuts_the_wait_to_12_frames_from_then_on() {
    let jumping = until(in_later_turn(&[0, 1]).advance(&keys(JUMP)), |game| {
        player(game).state == State::Jumping
    });
    let ended = out_of_time(jumping);
    let landed = until(ended, |game| game.world().character(0).state == State::Standing);
    // Landing became standing in the latest frame, so the one before was the last active one. The
    // frames after it count down from 11, the 12th is still, and the one after it sets up the turn.
    assert_eq!(frames_until(landed, is_next_wait).0, 11 + 1);
}

#[test]
fn damage_to_a_bystander_pauses_the_turn_until_it_has_been_shown_for_100_frames() {
    let mut game = in_turn(&[0, 1]);
    hurt(&mut game, 1, 30);
    assert_eq!(game.shown_health(1), 100);
    let paused = game.advance(&NOTHING);
    assert_eq!((paused.phase(), paused.shown_health(1)), (Phase::DamagePause, 100));
    let clock = paused.clock();
    // The clock stands still, and keys do nothing.
    let shown = paused.advance(&keys(JUMP));
    assert_eq!((shown.phase(), shown.shown_health(1)), (Phase::DamagePause, 70));
    assert_eq!(shown.world().character(0).state, State::Standing);
    let (frames, resumed) = frames_until(shown, |game| game.phase() != Phase::DamagePause);
    assert_eq!(frames, 100);
    assert_eq!((resumed.phase(), resumed.player()), (Phase::Running, Some(0)));
    assert_eq!(resumed.clock(), clock);
    assert_eq!(play(resumed, NOTHING, 5).phase(), Phase::Running);
}

#[test]
fn the_shown_health_moves_a_tenth_of_the_way_from_the_frame_after_the_display() {
    let mut game = in_turn(&[0, 1]);
    hurt(&mut game, 1, 25);
    let shown = frames_until(game, |game| game.shown_health(1) == 75).1;
    assert_eq!(shown.displayed_health(1).units(), 6553600);
    let mut settled = frames_until(shown, |game| game.displayed_health(1).units() == 4915200).1;
    // The recorded steps of 09, part 4, from 75 points to 50.
    hurt(&mut settled, 1, 25);
    let mut moving = frames_until(settled, |game| game.shown_health(1) == 50).1;
    assert_eq!(moving.displayed_health(1).units(), 4915200);
    let mut steps = Vec::new();
    while moving.displayed_health(1) != Fixed::from_pixels(50) {
        moving = moving.advance(&NOTHING);
        steps.push(moving.displayed_health(1).units());
    }
    assert_eq!(&steps[..3], [4751300, 4603791, 4471033]);
    assert_eq!((steps.len(), steps[29]), (31, 3345756));
}

#[test]
fn an_attack_that_hurts_nobody_brings_a_message_before_the_next_turn() {
    let frames_to_next_wait = |game: Game| {
        let ended = until(game, is_between_turns);
        let random = ended.world().random;
        let (frames, next) = frames_until(ended, is_next_wait);
        (frames, next.world().random != random)
    };
    let (attacked, drawn) = frames_to_next_wait(in_retreat(in_later_turn(&[0, 1])));
    let (skipped, not_drawn) = frames_to_next_wait(in_later_turn(&[0, 1]).advance(&SKIP));
    assert_eq!((attacked - skipped, drawn, not_drawn), (100, true, false));
    // Unlike a display, the message counts down.
    let ended = until(in_retreat(in_later_turn(&[0, 1])), is_between_turns);
    let message = until(ended, |game| game.world().unrest == 100);
    assert_eq!(message.advance(&NOTHING).world().unrest, 99);
}

#[test]
fn after_the_turn_comes_the_damage_then_one_death_after_the_other_and_then_the_next_turn() {
    let mut game = in_later_turn(&[0, 1, 1, 1]);
    hurt(&mut game, 1, 100);
    hurt(&mut game, 3, 100);
    let ended = out_of_time(game);
    let is_dying =
        |number: usize| move |game: &Game| game.world().character(number).state == State::Dying;
    // The damage comes first, with all characters still there. The panel for it has to come back first, as
    // the player has pressed a key.
    let (frames, shown) = frames_until(ended, |game| game.shown_health(1) == 0);
    assert_eq!((frames, shown.shown_health(3)), (100 + 20, 0));
    // The hold is over after 100 frames, and the leftmost begins to die when it acts in the next.
    let (frames, first) = frames_until(shown, is_dying(1));
    assert_eq!(frames, 100 + 1);
    assert_eq!(first.world().character(3).state, State::Standing);
    let (frames, gone) = frames_until(first, |game| !game.world().bodies.is_present(1));
    assert_eq!(frames, 86);
    let resting = until(gone, |game| game.world().bodies.graves().all(|grave| grave.resting));
    // The grave has moved until the frame before this one.
    let (frames, second) = frames_until(resting, is_dying(3));
    assert_eq!(frames, 11 + 1);
    let next = until(second, is_next_wait);
    assert_eq!((next.player(), next.world().bodies.graves().count()), (Some(2), 2));
}

/// The frames from the damage display until the next step, which is the pause's end here.
fn frames_of_display(teams: &[usize], damage: &[(usize, i32)]) -> usize {
    let mut game = in_later_turn(teams);
    damage.iter().for_each(|&(number, damage)| hurt(&mut game, number, damage));
    let shown = game.advance(&NOTHING).advance(&NOTHING);
    let (number, damage) = damage[0];
    assert_eq!(shown.shown_health(number), 100 - damage);
    frames_until(shown, |game| game.phase() != Phase::DamagePause).0
}

#[test]
fn every_swap_of_the_teams_after_the_damage_takes_17_more_frames() {
    // Equal teams are in the order of their numbers. The last one keeps its place; one before it falls
    // behind all that come after it.
    assert_eq!(frames_of_display(&[0, 1, 2], &[(2, 30)]), 100);
    assert_eq!(frames_of_display(&[0, 1, 2], &[(1, 30)]), 100 + 17);
    assert_eq!(frames_of_display(&[0, 1, 2, 3], &[(1, 30)]), 100 + 2 * 17);
}

#[test]
fn a_death_comes_after_the_swaps() {
    let mut game = in_later_turn(&[1, 0, 1, 0, 0]);
    // 300 against 200 become 190 against 200.
    hurt(&mut game, 1, 100);
    hurt(&mut game, 3, 10);
    let shown = until(game, |game| game.shown_health(1) == 0);
    let is_dying = |game: &Game| game.world().character(1).state == State::Dying;
    assert_eq!(frames_until(shown, is_dying).0, 100 + 17 + 1);
}

#[test]
fn only_a_bar_that_moves_for_more_than_88_frames_outlasts_the_message() {
    let frames_to_death = |damage| {
        // Two characters lose this much of the 200 that the largest team has.
        let mut game = in_later_turn(&[0, 0, 1, 1]);
        hurt(&mut game, 2, 100);
        hurt(&mut game, 3, damage);
        let shown = until(game, |game| game.shown_health(2) == 0);
        let is_dying = |game: &Game| game.world().character(2).state == State::Dying;
        frames_until(shown, is_dying).0
    };
    assert_eq!(frames_to_death(76), 100 + 1);
    // The bar moves for 89 frames. The 12 after the last of them reach one frame further.
    assert_eq!(frames_to_death(78), 100 + 1 + 1);
}

/// The frames from a display, which is not the first of the game, until the next step. The player's team
/// 0 has 300, team 1 has 100 and team 2 has 99, so nothing swaps when that one dies. Characters 3 and 4
/// are teams 1 and 2. Each list is the damage of one frame, and whoever drowns is gone at once.
fn frames_of_later_display(damage: [&[(usize, i32)]; 2], drowned: Option<usize>) -> usize {
    let mut game = in_later_turn(&[0, 0, 0, 1, 2]);
    hurt(&mut game, 4, 1);
    let first = until(game, is_paused);
    let mut game = until(first, |game| game.phase() == Phase::Running);
    for hits in damage {
        hits.iter().for_each(|&(number, damage)| hurt(&mut game, number, damage));
        if let Some(number) = drowned {
            game.world.character_mut(number).state = State::Drowning;
            game.world.bodies.remove_character(number);
        }
        game = game.advance(&NOTHING);
    }
    // The panel has left since the first key of the turn.
    let game = play(game, NOTHING, 20);
    let victim = damage[0][0].0;
    assert_eq!(game.shown_health(victim), game.world().character(victim).health);
    let is_dying = |game: &Game| game.world().characters().any(|one| one.state == State::Dying);
    frames_until(game, |game| is_dying(game) || game.phase() == Phase::Running).0
}

#[test]
fn nothing_is_said_about_a_team_that_the_damage_has_wiped_out() {
    // The world is active for 72 frames, longer than the bar moves: 33 frames, for 99 of the largest 300.
    // The 12th frame after them is still, and the death begins in the next one.
    assert_eq!(frames_of_later_display([&[(4, 99)], &[]], None), 72 + 12 + 1);
    // The player's team was hurt too, or the victim drowned: then there is a message. The one who drowned has
    // a line of text as well, of 60 frames.
    assert_eq!(frames_of_later_display([&[(1, 10), (4, 99)], &[]], None), 100 + 1);
    assert_eq!(frames_of_later_display([&[(4, 99)], &[]], Some(4)), 100 + 60);
}

#[test]
fn the_message_goes_by_the_team_that_took_the_largest_single_loss_of_the_turn_first() {
    let with_message = 100 + 1;
    let without = 72 + 12 + 1;
    // Another team that was hurt less does not count, before or after.
    assert_eq!(frames_of_later_display([&[(3, 98)], &[(4, 99)]], None), without);
    assert_eq!(frames_of_later_display([&[(4, 99)], &[(3, 98)]], None), without);
    // Several smaller losses do not add up.
    assert_eq!(frames_of_later_display([&[(3, 98), (3, 1), (4, 99)], &[]], None), without);
    // Of equal ones the first counts, in one frame as in two.
    assert_eq!(frames_of_later_display([&[(3, 99), (4, 99)], &[]], None), with_message);
    assert_eq!(frames_of_later_display([&[(4, 99)], &[(3, 99)]], None), without);
}

#[test]
fn the_losses_of_an_earlier_turn_do_not_count_for_the_message() {
    let mut game = in_later_turn(&[0, 0, 0, 1, 2]);
    hurt(&mut game, 3, 99);
    hurt(&mut game, 4, 1);
    let mut next = start_turn(out_of_time(game));
    assert_eq!(next.player(), Some(3));
    hurt(&mut next, 4, 99);
    let shown = until(next, |game| game.shown_health(4) == 0);
    let is_dying = |game: &Game| game.world().character(4).state == State::Dying;
    // Teams 1 and 2 swap places in between.
    assert_eq!(frames_until(shown, is_dying).0, 72 + 12 + 17 + 1);
}

#[test]
fn the_largest_total_is_the_largest_of_the_whole_game() {
    let frames_to_death = |health_gained| {
        let mut game = in_later_turn(&[0, 0, 0, 1, 1, 1, 2]);
        // It only grows: what is gained counts, and what is lost again does not matter.
        game.world.character_mut(1).health += health_gained;
        let mut game = game.advance(&NOTHING);
        assert_eq!(game.shown_health(1), 100 + health_gained);
        // In small parts, so that the team hurt most is the one that dies later.
        (0..4).for_each(|_| hurt(&mut game, 1, health_gained / 4));
        hurt(&mut game, 6, 1);
        let first = until(game, is_paused);
        let mut game = until(first, |game| game.phase() == Phase::Running);
        (3..6).for_each(|number| hurt(&mut game, number, 100));
        let shown = until(game, |game| game.shown_health(3) == 0);
        let is_dying = |game: &Game| game.world().character(3).state == State::Dying;
        frames_until(shown, is_dying).0
    };
    // Nothing is said about the 300 that team 1 loses. Its bar takes 100 frames for them, or 75 if the
    // largest total was 400, and then changes places with that of team 2.
    assert_eq!(frames_to_death(0), 100 + 12 + 17 + 1);
    assert_eq!(frames_to_death(100), 75 + 12 + 17 + 1);
}

#[test]
fn only_the_first_damage_to_be_shown_waits_for_the_panel_to_come_back() {
    let frames_to_display = |game: Game| {
        let (health, shown) = (game.world().character(1).health, game.shown_health(1));
        assert!(shown > health);
        frames_until(game, |game| game.shown_health(1) == health).0
    };
    // The first frame pauses the turn, and the next one shows the damage. The panel leaves 50 frames after
    // the first key, and that was in the latest frame.
    let begun = in_turn(&[0, 1, 1]);
    for (frames_since_key, frames) in [(47, 2), (48, 2 + 20), (300, 2 + 20)] {
        let mut game = play(begun.clone(), NOTHING, frames_since_key);
        hurt(&mut game, 1, 30);
        assert_eq!(frames_to_display(game), frames, "{frames_since_key}");
    }
    let mut game = play(begun, NOTHING, 60);
    hurt(&mut game, 1, 30);
    let mut game = until(until(game, is_paused), |game| game.phase() == Phase::Running);
    hurt(&mut game, 1, 10);
    assert_eq!(frames_to_display(game), 2);

    // Without any key it is in view for the whole turn, and after the turn.
    let mut game = until(in_later_turn(&[0, 1]).advance(&SKIP), is_next_wait);
    game = until(game, |game| game.phase() == Phase::Running);
    hurt(&mut game, 0, 30);
    let ended = out_of_time(game);
    assert_eq!(frames_until(ended, |game| game.shown_health(0) == 70).0, 100);
}

#[test]
fn a_sickness_takes_its_dose_before_each_turn_but_never_kills() {
    /// The health it leaves, and the frames from there to the next turn.
    fn after_dose(mut game: Game, dose: i32) -> (i32, usize) {
        game.set_sick_dose(1, dose);
        let ended = out_of_time(game);
        let is_weak = |game: &Game| game.world().character(1).health < 100;
        let (frames, weakened) = frames_until(ended, is_weak);
        assert_eq!((frames, weakened.shown_health(1)), (100, 100));
        assert!(is_between_turns(&weakened));
        let (frames, waiting) = frames_until(weakened, is_next_wait);
        let health = waiting.world().character(1).health;
        assert_eq!(waiting.shown_health(1), health);
        (health, frames)
    }
    // The next frame shows it, without a message. If a key was pressed in the turn, the panel has to come
    // back first.
    let with_key = in_later_turn(&[0, 1]);
    let without_key = until(with_key.clone().advance(&SKIP), is_next_wait);
    let without_key = until(without_key, |game| game.phase() == Phase::Running);
    assert_eq!(after_dose(without_key, 5), (95, 1 + 72 + 12));
    assert_eq!(after_dose(with_key.clone(), 5), (95, 1 + 20 + 72 + 12));
    // Nobody is left with less than 1, and the bar moves for 99 frames.
    assert_eq!(after_dose(with_key.clone(), 200), (1, 1 + 20 + 99 + 12));
    assert_eq!(frames_until(out_of_time(with_key), is_next_wait).0, 100 + 1);
}

#[test]
fn only_whoever_is_still_as_at_the_start_waits_for_its_first_turn() {
    use State::*;
    let unrest_after_turn = |state, health| {
        let mut game = in_later_turn(&[0, 1, 1]);
        game.flow.careers[2].starting_state = Some(Standing);
        let character = game.world.character_mut(2);
        (character.state, character.health) = (state, health);
        if state != Standing {
            // In the air, so that it does not stand again at once.
            character.position.y = Fixed::from_pixels(100);
            character.resting = false;
        }
        out_of_time(game).world().unrest
    };
    assert_eq!(unrest_after_turn(Standing, 100), 12);
    assert_eq!(unrest_after_turn(Standing, 0), 12);
    for state in [Dying, Drowning, Tumbling] {
        assert_eq!(unrest_after_turn(state, 0), 100);
    }

    // Whoever has got up again is not as at the start any more, and its first turn may bring a wind.
    let mut game = in_turn(&[0, 1]);
    game.set_next_wind(Fixed::from_units(1872));
    let faller = game.world.character_mut(1);
    (faller.state, faller.resting) = (Falling, false);
    faller.position.y = Fixed::from_pixels(160);
    let mut up = until(game.advance(&NOTHING), |game| game.world().character(1).state == Standing);
    up.flow.clock = 1;
    let ended = up.advance(&NOTHING);
    assert_eq!(ended.world().unrest, 100);
    let waiting = until(ended, is_next_wait);
    assert_eq!((waiting.player(), waiting.world().rules.wind.units()), (Some(1), 1872));

    // A wait for a first turn goes before somebody who is waiting for its next turn.
    let mut game = in_later_turn(&[0, 1, 1]);
    game.flow.careers[2].starting_state = Some(Standing);
    game.world.character_mut(1).state = Waiting;
    assert_eq!(out_of_time(game).world().unrest, 12);
}

#[test]
fn a_whole_side_changes_places_in_one_swap_after_the_teams_inside_it() {
    /// The frames from the damage display until the turn goes on. Teams 0 and 1 play against 2 and 3.
    fn frames_of_display(damage: &[(usize, i32)], team_out: Option<usize>) -> usize {
        let rules = TurnRules { sides: vec![0, 0, 1, 1], ..RULES };
        let mut game = in_turn_with(&[0, 1, 2, 3], rules);
        game.flow.careers.iter_mut().for_each(|career| career.starting_state = None);
        team_out.into_iter().for_each(|team| game.surrender(team));
        damage.iter().for_each(|&(number, damage)| hurt(&mut game, number, damage));
        let shown = game.advance(&NOTHING).advance(&NOTHING);
        assert_eq!(shown.shown_health(damage[0].0), 100 - damage[0].1);
        frames_until(shown, |game| game.phase() != Phase::DamagePause).0
    }
    // Both teams of the first side move down at once. In the second case team 2 falls behind team 3 first.
    assert_eq!(frames_of_display(&[(1, 30)], None), 100 + 17);
    assert_eq!(frames_of_display(&[(1, 30), (2, 10)], None), 100 + 17 + 17);
    // Team 1 alone has less than teams 2 and 3, but its side has more than theirs.
    assert_eq!(frames_of_display(&[(1, 30), (2, 20), (3, 20)], None), 100);
    // A team that is out of the game does not count for its side.
    assert_eq!(frames_of_display(&[(1, 30)], Some(3)), 100);
}

#[test]
fn the_next_turn_waits_60_frames_for_the_line_about_somebody_who_has_died() {
    let mut game = in_later_turn(&[0, 1, 1]);
    hurt(&mut game, 1, 100);
    let gone = until(out_of_time(game), |game| !game.world().bodies.is_present(1));
    // The line begins in the first still frame. The one after its end is that of the sick, and then the next
    // turn begins.
    let still = until(gone, |game| game.world().is_settled());
    let (frames, next) = frames_until(still, is_next_wait);
    assert_eq!((frames, next.player()), (60 + 1, Some(2)));
}
