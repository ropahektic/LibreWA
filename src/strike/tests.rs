//! The numbers of specs/10, "The strikes".

use super::*;
use crate::weapon_record::{OnContact, BOUNCER, LAUNCHER};

const GRAVITY: Fixed = Fixed::from_units(15728);

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

/// The frames, counted from the one in which the strike was used, and the places of all drops.
fn drops(record: &'static StrikeRecord, target: Vector, direction: Facing) -> Vec<(i32, Vector)> {
    let mut plane = Plane::set_out(record, target, direction, GRAVITY, 0);
    let mut made = Vec::new();
    for frame in 0..200 {
        if let Some(drop) = plane.fly(frame) {
            assert_eq!(drop.record, record.drop);
            made.push((frame, drop.position));
        }
    }
    made
}

#[test]
fn a_drop_goes_sideways_by_a_twenty_fifth_of_the_speed() {
    assert_eq!(BOMB_STRIKE.step().units(), 262144);
}

#[test]
fn the_lead_is_how_far_a_drop_goes_sideways_on_its_way_down() {
    let step = BOMB_STRIKE.step();
    assert_eq!(fall_lead(step, Fixed::from_pixels(-208), GRAVITY), Fixed::ZERO);
    assert_eq!(fall_lead(step, Fixed::from_pixels(-300), GRAVITY), Fixed::ZERO);
    // One frame down already gets there.
    assert_eq!(fall_lead(step, Fixed::from_units(-13631488 + 1), GRAVITY).units(), 262144);
    // After n frames a drop has fallen 15728 * n * (n + 1) / 2: 3 frames 94368, 4 frames 157280.
    let lead = |units| fall_lead(step, Fixed::from_units(-13631488 + units), GRAVITY).units();
    assert_eq!([lead(94368), lead(94369), lead(157280)], [3 * 262144, 4 * 262144, 4 * 262144]);
}

#[test]
fn the_reach_is_half_the_row_of_drops_and_the_lead_but_at_least_four_thirds_of_the_spacing() {
    let reach_at =
        |record, row| Plane::set_out(record, pixels(500, row), Facing::Right, GRAVITY, 0).reach;
    // Above the plane there is no lead: 5 * 32 / 2 pixels.
    assert_eq!(reach_at(BOMB_STRIKE, -300).units(), 80 * 65536);
    assert_eq!(reach_at(FIRE_STRIKE, -300).units(), 120 * 65536);
    static SHORT: StrikeRecord = StrikeRecord { count: 1, ..*BOMB_STRIKE };
    // Half of 32 pixels is less than 42, four thirds of 32 rounded down.
    assert_eq!(reach_at(&SHORT, -300).units(), 42 * 65536);
    let lead = fall_lead(BOMB_STRIKE.step(), Fixed::from_pixels(300), GRAVITY);
    assert_eq!(reach_at(BOMB_STRIKE, 300), Fixed::from_pixels(80) + lead);
}

#[test]
fn the_plane_comes_from_1024_pixels_behind_the_target() {
    let start = |direction| Plane::set_out(BOMB_STRIKE, pixels(500, 100), direction, GRAVITY, 7).x;
    assert_eq!([start(Facing::Right), start(Facing::Left)], [pixels(-524, 0).x, pixels(1524, 0).x]);
}

#[test]
fn drops_fall_from_the_frame_after_the_use_one_a_frame_as_far_apart_as_the_spacing() {
    // With the target above the plane the reach is 80 pixels: the plane, 32 pixels a frame from 1024 pixels
    // away, begins at 64 pixels before the target, in its 31st frame.
    let made = drops(BOMB_STRIKE, pixels(500, -300), Facing::Right);
    let expected: Vec<_> = (0..5).map(|n| (31 + n, pixels(436 + 32 * n, -208))).collect();
    assert_eq!(made, expected);
    let made = drops(BOMB_STRIKE, pixels(500, -300), Facing::Left);
    let expected: Vec<_> = (0..5).map(|n| (31 + n, pixels(564 - 32 * n, -208))).collect();
    assert_eq!(made, expected);
}

#[test]
fn a_drop_starts_at_the_plane_with_its_sideways_speed() {
    let mut plane = Plane::set_out(FIRE_STRIKE, pixels(0, -300), Facing::Left, GRAVITY, 0);
    let drop = (0..100).find_map(|frame| plane.fly(frame)).unwrap();
    assert_eq!(drop.velocity, Vector::new(Fixed::from_units(-262144), Fixed::ZERO));
    assert_eq!((drop.fuse, drop.record.flame), (500, Some(crate::flame::OF_FIRE_STRIKE)));
    assert!(plane.drops_made == 1 && !plane.is_done());
}

#[test]
fn the_plane_is_done_after_its_last_drop() {
    let mut plane = Plane::set_out(BOMB_STRIKE, pixels(0, -300), Facing::Right, GRAVITY, 0);
    let count = (0..200).filter_map(|frame| plane.fly(frame)).count();
    assert_eq!((count, plane.is_done()), (5, true));
}

#[test]
fn the_drops_have_the_values_of_the_table() {
    let values = |record: &StrikeRecord| {
        let drop = record.drop;
        (record.count, record.spacing, record.speed, drop.damage, drop.strength, drop.height_offset)
    };
    assert_eq!(values(BOMB_STRIKE), (5, 32, 100, 30, 115, 50));
    assert_eq!(values(FIRE_STRIKE), (5, 48, 100, 15, 40, 0));
    assert_eq!(values(LETTER_STRIKE), (5, 32, 100, 50, 100, 0));
    assert_eq!(values(BOUNCING_STRIKE), (5, 32, 100, 30, 100, 0));
    assert_eq!(values(FLOCK_STRIKE), (5, 32, 100, 50, 100, 0));
    let settings = NOTHING_SET;
    let fuses = STRIKES.map(|record| record.drop.fuse_at_start(settings));
    assert_eq!(fuses, [9000, 500, 20000, 9000, 9000]);
    for record in [BOMB_STRIKE, FIRE_STRIKE] {
        assert_eq!((record.drop.wind_share, record.drop.on_contact), (0, OnContact::GoesOff));
        assert_eq!(record.drop.air_keep, LAUNCHER.air_keep);
    }
    let letter = LETTER_STRIKE.drop;
    assert_eq!(
        (letter.air_keep, letter.wind_share, letter.gravity_share, letter.sway),
        (90, 70, 100, 100)
    );
    for (record, floor, landings) in [(BOUNCING_STRIKE, 45875, 5), (FLOCK_STRIKE, 32768, 2)] {
        assert_eq!(record.drop.floor_bounce(settings).units(), floor);
        assert_eq!(record.drop.landings(), Some(landings));
        let OnContact::Bounces(bounce) = record.drop.on_contact else { panic!() };
        assert_eq!((bounce.friction_share, bounce.sideways_turn), (30, 50));
    }
    assert_eq!(BOUNCER.landings(), None);
}

#[test]
fn every_strike_is_found_by_its_name() {
    for record in STRIKES {
        assert_eq!(StrikeRecord::named(record.name), Some(record));
    }
    assert_eq!(StrikeRecord::named("launcher"), None);
}
