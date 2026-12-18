//! Written from specs/10-weapons.md, "Block W".

use super::*;
use crate::land::tests::land_where;
use crate::rules::Rules;

const FRAME: i32 = 10;

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

fn on_floor(record: &'static WalkRecord, facing: Facing) -> Walk {
    Walk { on_floor: true, ..Walk::new(record, facing) }
}

/// One step from (100, 174), which is right on a floor that begins in row 177 where there is one.
fn step(
    walk: &mut Walk,
    land: &Land,
    rules: &Rules,
    random: &mut Random,
) -> (Outcome, Vector, Vector) {
    let mut position = pixels(100, 174);
    let scene = Scene { frame: FRAME, land, rules, kegs: &[], boxes: &[] };
    let (outcome, speed) = walk.step(&mut position, &[], &scene, random);
    (outcome, position, speed)
}

/// The speed of a jump with the draw that this sequence makes next.
fn jump_speed(random: Random, angle: i32, strength: i32, sign: i32) -> Vector {
    let drawn = (random.clone().draw(FRAME) % 65536) as i32;
    let speed = Fixed::from_units((drawn + 163840) * strength * 2 / 100);
    let angle = Angle::from_units(angle * 65536 / 360);
    Vector::new(angle.sin().scaled_by(speed).times(sign), -angle.cos().scaled_by(speed))
}

#[test]
fn a_step_is_a_100th_of_two_pixels_for_each_point_of_the_record() {
    let floor = land_where(|_, row| row >= 177);
    let rules = Rules::default();
    let (outcome, place, _) =
        step(&mut on_floor(WALKER, Facing::Right), &floor, &rules, &mut Random::default());
    assert_eq!((outcome, place), (Outcome::Walks, pixels(102, 174)));
    let (_, place, _) =
        step(&mut on_floor(RARER_WALKER, Facing::Left), &floor, &rules, &mut Random::default());
    // 33 * 131072 / 100 is 43253.76.
    assert_eq!(place, pixels(100, 174) - Vector::new(Fixed::from_units(43253), Fixed::ZERO));
}

#[test]
fn a_walker_climbs_up_to_four_pixels_and_follows_the_floor_down_as_far() {
    let rules = Rules::default();
    let up = land_where(|column, row| row >= 177 || column >= 103 && row >= 174);
    let (outcome, place, _) =
        step(&mut on_floor(WALKER, Facing::Right), &up, &rules, &mut Random::default());
    assert_eq!((outcome, place), (Outcome::Walks, pixels(102, 171)));
    let down = land_where(|column, row| if column >= 99 { row >= 180 } else { row >= 177 });
    let (outcome, place, _) =
        step(&mut on_floor(WALKER, Facing::Right), &down, &rules, &mut Random::default());
    assert_eq!((outcome, place.y.pixel()), (Outcome::Walks, 177));
}

#[test]
fn a_wall_turns_the_walker_round_and_it_jumps_back() {
    let rules = Rules::default();
    let wall = land_where(|column, row| row >= 177 || column >= 103 && row >= 172);
    let random = Random::after(77);
    let mut walk = on_floor(WALKER, Facing::Right);
    let mut drawn = random;
    let (outcome, place, speed) = step(&mut walk, &wall, &rules, &mut drawn);
    assert_eq!((outcome, place, walk.facing), (Outcome::Jumps, pixels(100, 174), Facing::Left));
    assert_eq!(speed, jump_speed(random, 25, 100, -1));
    assert!(!walk.on_floor);
}

#[test]
fn a_rarer_walker_turns_at_a_wall_but_does_not_jump() {
    let rules = Rules::default();
    let wall = land_where(|column, row| row >= 177 || column >= 103 && row >= 172);
    let mut walk = on_floor(RARER_WALKER, Facing::Right);
    let mut random = Random::after(77);
    // Its small step only meets the wall from column 99.5 on.
    let scene = Scene { frame: FRAME, land: &wall, rules: &rules, kegs: &[], boxes: &[] };
    let mut position = pixels(99, 174) + Vector::new(Fixed::from_units(40000), Fixed::ZERO);
    let (outcome, _) = walk.step(&mut position, &[], &scene, &mut random);
    assert_eq!((outcome, walk.facing, random), (Outcome::Walks, Facing::Left, Random::after(77)));
}

#[test]
fn a_herd_walker_goes_off_at_a_wall() {
    let rules = Rules::default();
    let wall = land_where(|column, row| row >= 177 || column >= 103 && row >= 172);
    let mut walk = on_floor(HERD_WALKER, Facing::Right);
    let (outcome, _, _) = step(&mut walk, &wall, &rules, &mut Random::default());
    assert_eq!((outcome, walk.facing), (Outcome::GoesOff, Facing::Right));
}

#[test]
fn at_an_edge_each_does_what_its_record_says() {
    let rules = Rules::default();
    let edge = land_where(|column, row| row >= 177 && column <= 96);
    let random = Random::after(5);
    // The walker has no edge values: it jumps with those of the wall.
    let mut walk = on_floor(WALKER, Facing::Right);
    let (outcome, place, speed) = step(&mut walk, &edge, &rules, &mut random.clone());
    assert_eq!(
        (outcome, place, speed),
        (Outcome::Jumps, pixels(102, 174), jump_speed(random, 25, 100, 1))
    );
    // The rarer walker jumps with its edge values.
    let mut walk = on_floor(RARER_WALKER, Facing::Right);
    let (outcome, _, speed) = step(&mut walk, &edge, &rules, &mut random.clone());
    assert_eq!((outcome, speed), (Outcome::Jumps, jump_speed(random, 45, 25, 1)));
    assert!(!walk.on_floor);
}

#[test]
fn a_walker_does_not_walk_into_the_water() {
    let rules = Rules { water_row: 174, ..Rules::default() };
    let floor = land_where(|_, row| row >= 177);
    let mut walk = on_floor(RARER_WALKER, Facing::Right);
    let (outcome, place, _) = step(&mut walk, &floor, &rules, &mut Random::default());
    // Its wall angle is 0: the wish to jump comes to nothing.
    assert_eq!((outcome, place.y), (Outcome::Walks, Fixed::from_pixels(173)));
}

#[test]
fn a_walker_that_jumps_at_walls_looks_ahead_and_needs_room_above() {
    let rules = Rules::default();
    // A wall 50 pixels ahead, too high to climb.
    let ahead = land_where(|column, row| row >= 177 || column >= 150);
    let random = Random::after(9);
    let mut walk = on_floor(WALKER, Facing::Right);
    let (outcome, place, speed) = step(&mut walk, &ahead, &rules, &mut random.clone());
    assert_eq!(
        (outcome, place, speed),
        (Outcome::Jumps, pixels(102, 174), jump_speed(random, 25, 100, 1))
    );
    // A roof 40 pixels up leaves no room.
    let roofed = land_where(|column, row| row >= 177 || column >= 150 || row <= 130);
    let mut walk = on_floor(WALKER, Facing::Right);
    let (outcome, ..) = step(&mut walk, &roofed, &rules, &mut random.clone());
    assert_eq!(outcome, Outcome::Walks);
}

#[test]
fn a_jump_takes_one_draw_for_its_strength() {
    let random = Random::after(1234);
    let mut drawn = random;
    let mut walk = on_floor(WALKER, Facing::Left);
    let speed = walk.jump(OWNERS_JUMP, &mut drawn, FRAME);
    assert_eq!(speed, jump_speed(random, 40, 25, -1));
    assert_eq!(drawn, Random::after(random.clone().draw(FRAME)));
    assert!(!walk.on_floor);
}

#[test]
fn the_jump_strength_follows_the_worked_numbers() {
    // A draw of 0 mod 65536 gives m = 163840 * 25 * 2 / 100 = 81920; 40 degrees are 7281 units.
    let angle = Angle::from_units(40 * 65536 / 360);
    assert_eq!(angle, Angle::from_units(7281));
    let m = Fixed::from_units(81920);
    let mut walk = on_floor(WALKER, Facing::Right);
    let mut random = Random::after(0);
    let speed = walk.jump(OWNERS_JUMP, &mut random, FRAME);
    let drawn = (Random::after(0).draw(FRAME) % 65536) as i32;
    let m_drawn = Fixed::from_units((drawn + 163840) * 50 / 100);
    assert_eq!(speed, Vector::new(angle.sin().scaled_by(m_drawn), -angle.cos().scaled_by(m_drawn)));
    assert!(m_drawn >= m);
}

#[test]
fn a_flying_walker_takes_off_straight_up_and_is_let_go_with_a_third_of_its_speed() {
    let mut walk = on_floor(WALKER, Facing::Right);
    let mut velocity = Vector::ZERO;
    walk.take_off_or_let_go(&mut velocity);
    assert_eq!((walk.heading, walk.on_floor, velocity), (Some(Angle::ZERO), false, Vector::ZERO));
    assert_eq!(walk.flying_speed(false), Some(pixels(0, -8)));
    assert_eq!(walk.flying_speed(true), Some(pixels(0, -4)));
    walk.turn(1);
    walk.turn(-3);
    assert_eq!(walk.heading, Some(Angle::from_units(-2 * 1456)));
    let mut velocity = Vector::new(Fixed::from_units(-30001), Fixed::from_units(600));
    walk.take_off_or_let_go(&mut velocity);
    assert_eq!((walk.heading, walk.released), (None, true));
    assert_eq!(velocity, Vector::new(Fixed::from_units(-10000), Fixed::from_units(200)));
    assert!(!walk.walks());
}

#[test]
fn the_records_have_the_values_of_the_table() {
    let values = |record: &WalkRecord| {
        (
            record.step,
            record.edge.angle,
            record.edge.strength,
            record.wall.angle,
            record.wall.strength,
        )
    };
    assert_eq!(values(WALKER), (100, 0, 0, 25, 100));
    assert_eq!(values(RARER_WALKER), (33, 45, 25, 0, 100));
    assert_eq!(values(HERD_WALKER), (100, 45, 25, -1, 100));
}
