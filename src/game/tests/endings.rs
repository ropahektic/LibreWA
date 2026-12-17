//! Written from specs/09-turn.md, part 2: how a turn ends, and what that does to whoever is on the rope.

use super::*;

/// What the character on the rope is doing after the pause of its retreat, and after the turn.
fn after_retreat_on_rope(hold: TurnEndHold, speed: i32, health: i32) -> (State, State) {
    let game = on_rope(&[0, 1], hold, 0);
    let used = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    let mut last = play(used, NOTHING, 199);
    let hanger = last.world.character_mut(0);
    hanger.velocity.x = Fixed::from_units(speed);
    hanger.gravity_applied = speed != 0;
    if health == 0 {
        // Otherwise the loss itself would end the turn.
        last.flow.rules.hurt_keeps_turn = true;
        last.world.character_mut(0).health = 0;
    }
    let paused = last.advance(&NOTHING);
    assert_eq!(paused.phase(), Phase::RetreatOver);
    let ended = paused.clone().advance(&NOTHING);
    (paused.world().character(0).state, ended.world().character(0).state)
}

#[test]
fn the_end_of_the_retreat_takes_a_swinger_off_the_rope_unless_the_rope_outlasts_turns() {
    use State::*;
    let swing = 200000;
    assert_eq!(after_retreat_on_rope(TurnEndHold::Nobody, swing, 100), (Falling, Falling));
    for hold in [TurnEndHold::Swingers, TurnEndHold::Everybody] {
        assert_eq!(after_retreat_on_rope(hold, swing, 100), (Rope, Rope));
        assert_eq!(after_retreat_on_rope(hold, swing, 0).0, Falling);
    }
}

#[test]
fn whoever_falls_off_the_rope_at_the_end_of_the_retreat_lands_and_does_not_slide() {
    use State::*;
    let game = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    let used = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    let mut game = play(used, NOTHING, 199);
    game.world.character_mut(0).velocity.x = Fixed::from_units(200000);
    let mut states = vec![Rope];
    while states.last() != Some(&Standing) {
        game = game.advance(&NOTHING);
        let state = game.world().character(0).state;
        if states.last() != Some(&state) {
            states.push(state);
        }
    }
    assert_eq!(states, [Rope, Falling, Landing, Standing]);
}

#[test]
fn the_clock_running_out_on_the_rope_ends_the_turn_without_a_pause() {
    let after = |hold, speed| {
        let mut game = on_rope(&[0, 1], hold, speed);
        game.flow.clock = 1;
        let ended = game.advance(&NOTHING);
        assert_eq!(ended.phase(), Phase::BetweenTurns);
        ended.world().character(0).state
    };
    assert_eq!(after(TurnEndHold::Nobody, 200000), State::Tumbling);
    assert_eq!(after(TurnEndHold::Swingers, 200000), State::Rope);
    assert_eq!(after(TurnEndHold::Everybody, 200000), State::Rope);
}

#[test]
fn being_hurt_ends_the_turn_at_once_unless_the_settings_keep_it() {
    for hurt_keeps_turn in [true, false] {
        let game = in_turn_with(&[0, 1], TurnRules { hurt_keeps_turn, ..RULES });
        let mut game = game.advance(&select(Weapon::LAUNCHER)).advance(&keys(FIRE));
        assert_eq!(player(&game).state, State::Charging);
        game.world.character_mut(0).health -= 1;
        let after = game.advance(&NOTHING);
        assert_eq!(after.phase().is_turn(), hurt_keeps_turn);
        if !hurt_keeps_turn {
            // No retreat, and no pause before it.
            assert_eq!(after.world().character(0).state, State::Standing);
            assert_eq!(after.weapon(), Weapon::None);
        }
    }
}

#[test]
fn drowning_ends_the_turn_at_once_or_if_the_settings_keep_it_when_the_player_is_gone() {
    for hurt_keeps_turn in [false, true] {
        let rules = TurnRules { hurt_keeps_turn, ..RULES };
        let mut game = in_turn_with(&[0, 1, 2], rules);
        game.world.rules.water_row = 150;
        let sinker = game.world.character_mut(0);
        (sinker.resting, sinker.state) = (false, State::Falling);
        let mut after = until(game, |game| game.world().character(0).state == State::Drowning);
        assert_eq!(after.phase().is_turn(), hurt_keeps_turn);
        after.world.bodies.remove_character(0);
        assert_eq!(after.advance(&NOTHING).phase(), Phase::BetweenTurns);
    }
}

#[test]
fn a_dying_player_keeps_the_turn_until_it_is_dead_if_the_settings_keep_it() {
    let mut game = in_turn_with(&[0, 1, 2], TurnRules { hurt_keeps_turn: true, ..RULES });
    hurt(&mut game, 0, 100);
    let dying = until(game, |game| game.world().character(0).state == State::Dying);
    assert!(dying.phase().is_turn());
    let (frames, ended) = frames_until(dying, |game| !game.phase().is_turn());
    assert_eq!((frames, ended.world().bodies.is_present(0)), (86, false));
}

/// The player has let go of the rope and falls onto the ground, with this speed to the side and down in
/// pixels. Returns the first frame in which it is in another state, or has lost the turn.
fn after_landing_from_rope([aside, down]: [i32; 2], hurt_keeps_turn: bool) -> Game {
    let mut game = in_turn_with(&[0, 1], TurnRules { hurt_keeps_turn, ..RULES });
    let faller = game.world.character_mut(0);
    (faller.state, faller.resting) = (State::RopeFall, false);
    faller.position = Vector::ZERO.offset_pixels(100, 150);
    faller.velocity = Vector::new(Fixed::from_pixels(aside), Fixed::from_pixels(down));
    until(game, |game| {
        game.world().character(0).state != State::RopeFall || !game.phase().is_turn()
    })
}

#[test]
fn a_landing_that_makes_the_player_tumble_ends_the_turn_in_that_frame_without_any_damage() {
    let hard = after_landing_from_rope([7, 7], false);
    let player = hard.world().character(0);
    assert_eq!((player.state, player.health), (State::Tumbling, 100));
    assert_eq!((hard.phase(), hard.shown_health(0)), (Phase::BetweenTurns, 100));
    assert_eq!(after_landing_from_rope([7, 7], true).phase(), Phase::Running);

    let soft = after_landing_from_rope([1, 1], false);
    assert_ne!(soft.world().character(0).state, State::Tumbling);
    assert_eq!(soft.phase(), Phase::Running);
}

#[test]
fn a_hard_landing_straight_down_keeps_the_turn_because_the_player_gets_up_in_the_same_frame() {
    let landed = after_landing_from_rope([0, 7], false);
    assert_eq!(player(&landed).state, State::GettingUp);
    assert_eq!(landed.phase(), Phase::Running);
}

#[test]
fn whoever_loses_control_loses_the_turn_but_not_whoever_slides_lands_or_falls() {
    use State::*;
    let keeps_turn = |state| {
        let mut game = in_turn(&[0, 1]);
        let character = game.world.character_mut(0);
        // High up, so that nothing changes the state in this frame.
        character.position = Vector::ZERO.offset_pixels(100, 100);
        (character.state, character.resting) = (state, false);
        let after = game.advance(&NOTHING);
        assert_eq!(after.world().character(0).state, state);
        after.phase() == Phase::Running
    };
    assert_eq!([Tumbling, Blown, Skimmed].map(keeps_turn), [false; 3]);
    assert_eq!([Sliding, Falling, Jumping, RopeFall].map(keeps_turn), [true; 4]);

    let jumped = in_turn(&[0, 1]).advance(&keys(JUMP));
    let landing = until(jumped, |game| game.world().character(0).state == Landing);
    assert_eq!(landing.phase(), Phase::Running);
}

#[test]
fn being_hurt_on_the_rope_ends_the_turn_there_as_the_clock_does() {
    let after = |hold| {
        let mut game = on_rope(&[0, 1], hold, 200000);
        hurt(&mut game, 0, 1);
        let ended = game.advance(&NOTHING);
        assert_eq!(ended.phase(), Phase::BetweenTurns);
        ended.world().character(0).state
    };
    assert_eq!(after(TurnEndHold::Nobody), State::Tumbling);
    assert_eq!(after(TurnEndHold::Everybody), State::Rope);
}

#[test]
fn the_turn_passes_also_while_the_player_still_moves() {
    let mut game =
        until(in_turn(&[0, 1]).advance(&keys(JUMP)), |game| player(game).state == State::Jumping);
    game.flow.clock = 1;
    let ended = game.advance(&NOTHING);
    assert_eq!(ended.phase(), Phase::BetweenTurns);
    assert_eq!(ended.world().character(0).state, State::Jumping);
    assert!(ended.world().character(0).velocity.x > Fixed::ZERO);
}
