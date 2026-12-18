//! Written from specs/10-weapons.md, "Block X".

use super::*;
use crate::character::Facing;
use crate::land::tests::{flat_floor, land_where};

const FRAME: i32 = 40;

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

/// The lowest row in which a character fits at this column.
fn resting_row(land: &Land, column: i32) -> i32 {
    (0..400).find(|&row| land.blocks(pixels(column, row + 1))).unwrap()
}

fn cutter_at(position: Vector, facing: Facing, aim: GroundAim) -> Character {
    let mut character =
        Character { aim, weapon_in_use: true, ..Character::standing_at(position, facing) };
    start_cutter(&mut character);
    character
}

fn borer_at(position: Vector, facing: Facing) -> Character {
    let mut character =
        Character { weapon_in_use: true, ..Character::standing_at(position, facing) };
    start_borer(&mut character);
    character
}

#[test]
fn the_cutter_starts_on_its_whole_pixel_with_the_full_time() {
    let position = Vector::new(Fixed::from_units(100 * 65536 + 40000), Fixed::from_pixels(170));
    let cutter = cutter_at(position, Facing::Right, GroundAim::LEVEL);
    assert_eq!(cutter.position, pixels(100, 170));
    let expected = Digging { time: 5000, progress: 0, base: Fixed::from_pixels(100), count: 0 };
    assert_eq!((cutter.digging, cutter.state), (expected, State::Cutting));
}

#[test]
fn the_slope_comes_from_the_aim_in_steps_of_256() {
    // (2 * 24576 - 65536) / 3 + 16384 = 10923, down to 10752; for 40960, 21845 down to 21760.
    assert_eq!(slope(GroundAim::from_units(24576)), Angle::from_units(10752).cos());
    assert_eq!(slope(GroundAim::LEVEL), Angle::from_units(16384).cos());
    assert_eq!(slope(GroundAim::from_units(40960)), Angle::from_units(21760).cos());
    assert_eq!(slope_of_cut(slope(GroundAim::from_units(24576))), Slope::Down);
    assert_eq!(slope_of_cut(slope(GroundAim::LEVEL)), Slope::Level);
    assert_eq!(slope_of_cut(slope(GroundAim::from_units(40960))), Slope::Up);
}

#[test]
fn the_drop_of_a_frame_is_four_fifths_of_9_pixels_times_3932() {
    // mul(65536, 589824) = 589824; mul(589824, 3932) = 35388; 4 * 35388 / 5 = 28310.
    assert_eq!(drop_per_frame(Fixed::ONE), Fixed::from_units(28310));
    assert_eq!(drop_per_frame(-Fixed::ONE), Fixed::from_units(-28310));
    assert_eq!(drop_per_frame(Fixed::ZERO), Fixed::ZERO);
}

#[test]
fn a_cutter_step_goes_3932_times_9_units_forward_and_hits_12_pixels_ahead_of_that() {
    let aim = GroundAim::from_units(24576);
    let mut cutter = cutter_at(pixels(100, 170), Facing::Left, aim);
    let step = cutter_step(&mut cutter);
    let down = drop_per_frame(slope(aim));
    let spot = Vector::new(
        Fixed::from_pixels(100) - Fixed::from_units(35388),
        Fixed::from_pixels(170) + down,
    );
    assert_eq!(step.spot, spot);
    assert_eq!(step.cut, Cut::Cutter { facing: Facing::Left, slope: Slope::Down });
    let push = Vector::new(
        -Angle::from_units(2730).sin().fraction_of(30, 10),
        -Angle::from_units(2730).cos().fraction_of(30, 10),
    );
    let center = spot.offset_pixels(-12, 0);
    assert_eq!(step.hit, CloseHit::new(center, 12, 25, Damage::Points(15), push));
    assert_eq!((cutter.digging.progress, cutter.digging.count), (3932, 0));
}

#[test]
fn each_whole_stretch_begins_again_from_where_the_character_is() {
    let land = flat_floor();
    let row = resting_row(&land, 100);
    let mut cutter = cutter_at(pixels(100, row), Facing::Right, GroundAim::LEVEL);
    let mut places = vec![];
    for _ in 0..17 {
        let step = cutter_step(&mut cutter);
        follow_cut(&mut cutter, step.spot, &land);
        places.push(cutter.position.x.units() - Fixed::from_pixels(100).units());
    }
    // Sixteen frames make 62912 of a stretch; the seventeenth passes 65536 and starts a new one at the
    // place of the sixteenth, 1308 into it.
    assert_eq!(places[15], 62912 * 9);
    assert_eq!(places[16], 62912 * 9 + 1308 * 9);
    let expected = Digging {
        time: 5000 - 17 * 20,
        progress: 17 * 3932,
        base: Fixed::from_pixels(100) + Fixed::from_units(62912 * 9),
        count: 1,
    };
    assert_eq!(cutter.digging, expected);
    assert_eq!(cutter.position.y, Fixed::from_pixels(row));
}

#[test]
fn the_cutter_settles_by_rules_of_its_own_on_the_floor_below_the_new_spot() {
    let land = flat_floor();
    let rest = resting_row(&land, 101);
    // From the height of the new spot above the floor to where the character ends up.
    for (height, ends_up) in [(0, 0), (1, 1), (2, 2), (3, 2), (4, 2), (5, 2)] {
        let mut cutter = cutter_at(pixels(100, rest), Facing::Right, GroundAim::LEVEL);
        follow_cut(&mut cutter, pixels(101, rest - height), &land);
        assert_eq!(cutter.position, pixels(101, rest - ends_up), "{height} pixels up");
        assert_eq!(cutter.state, State::Cutting);
    }
}

#[test]
fn over_a_drop_of_6_pixels_the_cutter_goes_back_and_stops() {
    let land = flat_floor();
    let rest = resting_row(&land, 101);
    let mut cutter = cutter_at(pixels(100, rest), Facing::Right, GroundAim::LEVEL);
    follow_cut(&mut cutter, pixels(101, rest - 6), &land);
    assert_eq!(
        (cutter.position, cutter.state, cutter.weapon_in_use),
        (pixels(100, rest), State::Standing, false)
    );
}

#[test]
fn a_cutter_that_does_not_fit_stops_and_comes_down_onto_the_floor() {
    let land = land_where(|column, row| row >= 177 || column >= 110);
    let rest = resting_row(&land, 100);
    // In the air, more than 6 pixels up: it comes down when it stops.
    let mut cutter = cutter_at(pixels(100, rest - 10), Facing::Right, GroundAim::LEVEL);
    follow_cut(&mut cutter, pixels(110, rest - 10), &land);
    assert_eq!((cutter.position, cutter.state), (pixels(100, rest), State::Standing));
    // Less than that, it stays up.
    let mut cutter = cutter_at(pixels(100, rest - 5), Facing::Right, GroundAim::LEVEL);
    follow_cut(&mut cutter, pixels(110, rest - 5), &land);
    assert_eq!((cutter.position, cutter.state), (pixels(100, rest - 5), State::Standing));
}

#[test]
fn the_cutter_stops_when_its_time_is_out() {
    let land = flat_floor();
    let rest = resting_row(&land, 100);
    let mut cutter = cutter_at(pixels(100, rest), Facing::Right, GroundAim::LEVEL);
    cutter.digging.time = 40;
    follow_cut(&mut cutter, pixels(100, rest), &land);
    assert_eq!((cutter.digging.time, cutter.state), (20, State::Cutting));
    follow_cut(&mut cutter, pixels(100, rest), &land);
    assert_eq!(
        (cutter.digging.time, cutter.state, cutter.weapon_in_use),
        (0, State::Standing, false)
    );
}

#[test]
fn a_borer_at_rest_starts_to_fall_by_one_unit_and_one_on_the_move_keeps_its_speed() {
    let borer = borer_at(pixels(100, 170), Facing::Right);
    assert_eq!(
        (borer.velocity, borer.state, borer.digging.time),
        (Vector::new(Fixed::ZERO, Fixed::from_units(1)), State::Boring, 5000)
    );
    let mut moving = Character {
        velocity: pixels(1, -2),
        ..Character::standing_at(pixels(100, 170), Facing::Left)
    };
    start_borer(&mut moving);
    assert_eq!(moving.velocity, pixels(1, -2));
}

#[test]
fn the_first_frame_of_the_borer_always_bites_with_three_more_draws() {
    let random = Random::after(31337);
    let mut draws = random;
    let [_, r2, r3, r4] = [0; 4].map(|_| draws.draw(FRAME));
    let mut borer = borer_at(pixels(100, 170), Facing::Left);
    let mut drawn = random;
    let bite = bore(&mut borer, &mut drawn, FRAME).expect("no bite");
    assert_eq!((drawn, borer.digging.time), (draws, 4980));
    let x = Fixed::from_pixels(100)
        + Fixed::from_units(((r2 % 65536) as i32 - 32768) * 3)
        + Fixed::from_pixels(2);
    let y = Fixed::from_pixels(170) + Fixed::from_units((r3 % 65536) as i32);
    assert_eq!(bite.place, Vector::new(x, y));
    let sign = if r4 / 256 % 2 == 1 { -1 } else { 1 };
    let push = Vector::new(
        Angle::from_units(10922).sin().fraction_of(30, 10).times(sign),
        -Angle::from_units(10922).cos().fraction_of(30, 10),
    );
    assert_eq!(bite.hit, CloseHit::new(bite.place, 16, 16, Damage::Points(15), push));
}

#[test]
fn later_frames_bite_when_the_draw_says_so_and_otherwise_draw_once() {
    let (mut bites, mut misses) = (0, 0);
    for seed in 0..64 {
        let mut borer = borer_at(pixels(100, 170), Facing::Right);
        borer.digging.time = 1000;
        let random = Random::after(seed);
        let mut once = random;
        let chance = once.draw(FRAME) / 65536 % 16;
        let mut drawn = random;
        let bite = bore(&mut borer, &mut drawn, FRAME);
        assert_eq!(bite.is_some(), chance < 5);
        if bite.is_none() {
            assert_eq!(drawn, once);
            misses += 1;
        } else {
            bites += 1;
        }
    }
    assert!(bites > 0 && misses > 0);
}

#[test]
fn the_borer_stands_when_its_time_is_out() {
    let mut borer = borer_at(pixels(100, 170), Facing::Right);
    borer.digging.time = 20;
    bore(&mut borer, &mut Random::after(3), FRAME);
    assert_eq!((borer.digging.time, borer.state, borer.weapon_in_use), (0, State::Standing, false));
}
