//! What the end of a turn or a pause does to a character.

use super::*;

#[test]
fn the_end_of_the_turn_ends_aiming_and_every_shot() {
    use State::*;
    let after_turn_end = |state: State| {
        let mut character = standing_in_row_170();
        (character.state, character.weapon_in_use) = (state, state.is_shooting());
        character.rope.shot_flying = state == RopeShot;
        let situation = Situation { turn_ends: true, ..with_rope(Controls::NONE).situation };
        react_to_turn(&mut character, &situation, &Rules::default());
        assert!(!character.rope.shot_flying);
        (character.state, character.weapon_in_use)
    };
    for state in [Charging, Firing, AfterShot, ShotDone, RopeShot, Aiming] {
        assert_eq!(after_turn_end(state), (Standing, false), "{state:?}");
    }
    for state in [Waiting, Walking, Crouch, Jumping, Landing, Falling, Dying] {
        assert_eq!(after_turn_end(state), (state, false), "{state:?}");
    }
}

#[test]
fn the_end_of_a_turn_may_clear_the_rope_mark_but_a_pause_does_not() {
    let mut character = standing_in_row_170();
    character.state = State::RopeFall;
    character.rope.attached_this_turn = true;
    let paused = Situation { turn_pauses: true, ..Situation::default() };
    react_to_turn(&mut character, &paused, &Rules::default());
    assert_eq!(character.state, State::RopeFall);
    assert!(character.rope.attached_this_turn);
    let ended = Situation { turn_ends: true, ..Situation::default() };
    let mut lasting = Rules::default();
    for hold in [TurnEndHold::Swingers, TurnEndHold::Everybody] {
        lasting.rope.turn_end_hold = hold;
        react_to_turn(&mut character, &ended, &lasting);
        assert!(character.rope.attached_this_turn);
    }
    react_to_turn(&mut character, &ended, &Rules::default());
    assert!(!character.rope.attached_this_turn);
}

#[test]
fn the_end_of_a_turn_on_the_rope_depends_on_the_hold_and_on_moving() {
    let after_turn = |turn_end_hold, velocity| {
        let mut character = standing_in_row_170();
        character.state = State::Rope;
        character.velocity = velocity;
        character.rotation = Angle::from_units(61548);
        let anchor = character.position.offset_pixels(0, -100);
        character.rope.chain = Chain::straight(anchor, Fixed::from_pixels(100), Angle::ZERO);
        character.rope.attached_this_turn = true;
        let mut rules = Rules::default();
        rules.rope.turn_end_hold = turn_end_hold;
        let ended = Situation { turn_ends: true, ..Situation::default() };
        react_to_turn(&mut character, &ended, &rules);
        assert_eq!(character.velocity, velocity);
        let mark = character.rope.attached_this_turn;
        assert_eq!(mark, turn_end_hold != TurnEndHold::Nobody);
        let on_rope = character.rope.chain.is_some();
        (character.state, on_rope, character.rotation.units(), character.fall_hurt)
    };
    // The speed recorded in w089 as its turn ended.
    let swing = Vector::new(Fixed::from_units(-404581), Fixed::from_units(166674));
    let held = (State::Rope, true, 61548, 0);
    assert_eq!(after_turn(TurnEndHold::Nobody, swing), (State::Tumbling, false, 0, 50));
    assert_eq!(after_turn(TurnEndHold::Swingers, swing), held);
    assert_eq!(after_turn(TurnEndHold::Everybody, swing), held);
    for hold in [TurnEndHold::Nobody, TurnEndHold::Swingers] {
        let (state, on_rope, _, _) = after_turn(hold, Vector::ZERO);
        assert_eq!((state, on_rope), (State::Standing, false));
    }
    assert_eq!(after_turn(TurnEndHold::Everybody, Vector::ZERO), held);
}
