use super::*;
use crate::character::ClockKind;
use crate::land::tests::{flat_floor, land_where};
use crate::land::Land;
use crate::rules::Rules;

pub(super) fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

/// A character in `state` at the given speed, in contact with the floor of [`flat_floor`].
fn on_floor(state: State, velocity: Vector) -> Character {
    let mut character = Character::standing_at(vector(6553600, 11206655), Facing::Right);
    character.state = state;
    character.velocity = velocity;
    character
}

pub(super) fn touch(character: &mut Character, face: Face, land: &Land) {
    touch_under(&Rules::default(), character, face, land);
}

fn touch_under(rules: &Rules, character: &mut Character, face: Face, land: &Land) {
    let obstacles = Obstacles::from(character.position, land, &[]);
    let scene = Scene { kegs: &[], boxes: &[], frame: 100, land, rules };
    respond(character, face, &mut Around { obstacles, scene: &scene, blows: Vec::new() });
}

#[test]
fn a_jump_lands_on_the_floor() {
    let mut jumper = on_floor(State::Jumping, vector(147465, 393216));
    touch(&mut jumper, Face::Bottom, &flat_floor());
    assert_eq!((jumper.state, jumper.velocity), (State::Landing, Vector::ZERO));
    assert_eq!(jumper.clock.unwrap().kind, ClockKind::LandLong);
}

#[test]
fn a_jump_does_not_land_on_thin_air() {
    let mut jumper = on_floor(State::Jumping, vector(147465, 100000));
    touch(&mut jumper, Face::Bottom, &Land::empty(1000, 400));
    assert_eq!((jumper.state, jumper.velocity), (State::Jumping, vector(141565, 0)));
}

#[test]
fn bumping_the_head_stops_a_jump_in_the_air() {
    let mut jumper = on_floor(State::Jumping, vector(147465, -200000));
    touch(&mut jumper, Face::Top, &flat_floor());
    assert_eq!((jumper.state, jumper.velocity), (State::Jumping, Vector::ZERO));
}

#[test]
fn a_jumper_bounces_off_walls_while_rising() {
    let mut jumper = on_floor(State::Jumping, vector(147465, -65536));
    touch(&mut jumper, Face::Right, &flat_floor());
    // 147465 * 39321 / 65536 rounds down to 88477, and is negated after that.
    assert_eq!(jumper.velocity, vector(-88477, -62914));
    assert_eq!(jumper.state, State::Jumping);
}

#[test]
fn a_slide_steps_over_an_edge_of_one_pixel() {
    let edge = land_where(|column, row| row >= 177 || (row == 176 && column >= 103));
    let mut slider = on_floor(State::Sliding, vector(100000, 0));
    touch(&mut slider, Face::Right, &edge);
    assert_eq!(slider.position, vector(6553600 + 65536, 11206655 - 65536));
    assert_eq!(slider.velocity, vector(89997, 0));
}

#[test]
fn a_steep_hard_fall_ends_on_the_spot() {
    let falling_at = |x, y| {
        let mut faller = on_floor(State::Tumbling, vector(x, y));
        touch(&mut faller, Face::Bottom, &flat_floor());
        (faller.state, faller.hard_landing)
    };
    assert_eq!(falling_at(26999, 540016), (State::GettingUp, true));
    assert_eq!(falling_at(27000, 540016), (State::Sliding, false));
    assert_eq!(falling_at(0, 540015), (State::Sliding, false));
}

#[test]
fn a_hard_fall_hurts() {
    // The worked example of specs/08, "Fall damage".
    let mut faller = on_floor(State::Blown, vector(86002, 676304));
    (faller.fall_hurt, faller.health) = (50, 18);
    let health_after = |change: fn(&mut Character), face| {
        let mut faller = faller.clone();
        change(&mut faller);
        touch(&mut faller, face, &flat_floor());
        faller.health
    };
    assert_eq!(health_after(|_| {}, Face::Bottom), 12);
    assert_eq!(health_after(|faller| faller.health = 5, Face::Bottom), 0);
    assert_eq!(health_after(|faller| faller.fall_hurt = 0, Face::Bottom), 18);
    assert_eq!(health_after(|faller| faller.state = State::Falling, Face::Bottom), 18);
    assert_eq!(health_after(|_| {}, Face::Right), 18);
    assert_eq!(health_after(|faller| faller.velocity.y = -faller.velocity.y, Face::Top), 12);
    assert_eq!(
        health_after(|faller| faller.velocity.y = Fixed::from_units(540015), Face::Bottom),
        17
    );
    assert_eq!(
        health_after(|faller| faller.velocity.y = Fixed::from_units(540014), Face::Bottom),
        18
    );

    let before = faller.clone();
    touch(&mut faller, Face::Bottom, &flat_floor());
    assert_eq!((faller.state, faller.velocity), (State::Sliding, vector(82561, 0)));

    // While damage is doubled, the 6 points are 12.
    let mut faller = before;
    let rules = Rules { damage_factor: 2, ..Rules::default() };
    touch_under(&rules, &mut faller, Face::Bottom, &flat_floor());
    assert_eq!((faller.health, faller.velocity), (6, vector(82561, 0)));
}

#[test]
fn fast_contacts_tumble_and_slow_ones_slide() {
    let state_after = |speed| {
        let mut body = on_floor(State::Blown, vector(speed, 1000));
        touch(&mut body, Face::Bottom, &flat_floor());
        body.state
    };
    assert_eq!(state_after(400000), State::Tumbling);
    assert_eq!(state_after(300000), State::Sliding);
}

#[test]
fn a_contact_is_the_same_after_a_skim_as_after_a_blast() {
    let after = |state, face, velocity| {
        let mut body = on_floor(state, velocity);
        body.fall_hurt = 50;
        touch(&mut body, face, &flat_floor());
        body
    };
    // Sideways and fast, a slower one that hurts, and a steep hard landing.
    for velocity in [vector(400000, 1000), vector(86002, 676304), vector(0, 676304)] {
        for face in [Face::Left, Face::Right, Face::Bottom] {
            let skimmer = after(State::Skimmed, face, velocity);
            assert_ne!(skimmer.state, State::Skimmed);
            assert_eq!(skimmer, after(State::Blown, face, velocity));
        }
    }
    let bumped = after(State::Skimmed, Face::Top, vector(400000, -1000));
    assert_eq!(bumped.state, State::Skimmed);
}

#[test]
fn slow_bounces_stop() {
    let mut slider = on_floor(State::Sliding, vector(27000, 15728));
    touch(&mut slider, Face::Bottom, &flat_floor());
    assert_eq!(slider.velocity, Vector::ZERO);
}

#[test]
fn a_contact_turns_the_character_unless_one_just_did() {
    let facing_after = |turned_at| {
        let mut slider = on_floor(State::Sliding, vector(-100000, 0));
        slider.turned_by_contact_at = turned_at;
        touch(&mut slider, Face::Bottom, &flat_floor());
        (slider.facing, slider.turned_by_contact_at)
    };
    assert_eq!(facing_after(90), (Facing::Right, 90));
    assert_eq!(facing_after(89), (Facing::Left, 100));
}
