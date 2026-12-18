//! The numbers of specs/10, "Flames".

use super::*;
use crate::character::Facing;
use crate::land::tests::{flat_floor, land_where};

const FRAME: i32 = 1000;

fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

/// The next few numbers of the sequence, as the flame will draw them.
fn draws(random: Random, count: usize) -> Vec<u32> {
    let mut random = random;
    (0..count).map(|_| random.draw(FRAME)).collect()
}

fn keg_flame(position: Vector, velocity: Vector) -> Flame {
    Flame::new(FlameStart::new(OF_KEG, position, velocity), &mut Random::after(5), FRAME)
}

/// Lying on the floor of the worked examples, which begins in row 177.
fn lying() -> Flame {
    keg_flame(pixels(100, 176), Vector::ZERO)
}

#[test]
fn a_new_flame_takes_its_burn_rate_from_the_second_of_two_draws() {
    let random = Random::after(12345);
    let second = draws(random, 2)[1];
    let mut drawn = random;
    let flame = Flame::new(FlameStart::new(OF_KEG, Vector::ZERO, Vector::ZERO), &mut drawn, FRAME);
    // 65536000 / (5000 * 50) is 262.
    assert_eq!(flame.burn_rate, 262 + (second % 65536) as i32 / 500);
    assert_eq!(drawn, Random::after(draws(random, 2)[1]));
    assert_eq!(
        (flame.strength, flame.spawn_clock, flame.burn_store, flame.cool_down),
        (65535, 0, 0, 0)
    );
    assert_eq!((flame.moving, flame.landed, flame.children, flame.side), (true, false, 15, 0));
}

#[test]
fn a_burn_time_of_nothing_counts_as_one_millisecond() {
    static QUICK: FlameRecord = FlameRecord { burn_time: 0, ..*OF_KEG };
    let mut random = Random::after(0);
    let flame = Flame::new(FlameStart::new(&QUICK, Vector::ZERO, Vector::ZERO), &mut random, FRAME);
    assert!(flame.burn_rate >= 65536000 / 50);
}

#[test]
fn a_flame_at_rest_on_land_does_not_move_or_draw() {
    let mut flame = lying();
    let mut random = Random::after(99);
    assert!(!flame.fall(&flat_floor(), &Rules::default(), &mut random, FRAME));
    assert_eq!((flame.position, random), (lying().position, Random::after(99)));
}

#[test]
fn a_flame_in_the_air_falls_twice_as_fast_drifts_by_chance_and_loses_a_tenth_of_its_speed() {
    let rules = Rules { wind: Fixed::from_units(1000), ..Rules::default() };
    let random = Random::after(4242);
    let [first, second] = draws(random, 2)[..] else { unreachable!() };
    let chance = |drawn: u32| (drawn % 65536) as i32 - 32768;
    let mut flame = keg_flame(pixels(100, 50), vector(65536, 0));
    let mut drawn = random;
    assert!(flame.fall(&flat_floor(), &rules, &mut drawn, FRAME));
    let keep = |speed: i32| ((i64::from(speed) * 58982) >> 16) as i32;
    let velocity = vector(keep(65536 + 1000 + chance(first)), keep(2 * 15728 + chance(second)));
    assert_eq!(flame.velocity, velocity);
    // Nothing is in the way: it goes the whole way, but for the last 36 units of the frame.
    let part = |speed: Fixed| speed.scaled_by(Fixed::from_units(65500));
    let expected = pixels(100, 50) + Vector::new(part(velocity.x), part(velocity.y));
    assert_eq!(flame.position, expected);
}

#[test]
fn a_flame_that_meets_land_stops_at_the_last_free_point() {
    let mut flame = keg_flame(pixels(100, 170), vector(0, 10 * 65536));
    let mut random = Random::after(1);
    assert!(flame.fall(&flat_floor(), &Rules::default(), &mut random, FRAME));
    assert_eq!(flame.position.y.pixel(), 176);
    assert_eq!((flame.velocity, flame.landed), (Vector::ZERO, true));
}

#[test]
fn the_cool_down_runs_down_by_twenty_milliseconds_a_frame() {
    let mut flame = Flame { cool_down: 30, ..lying() };
    flame.cool_off();
    assert_eq!(flame.cool_down, 10);
    flame.cool_off();
    assert_eq!(flame.cool_down, 0);
}

#[test]
fn a_flame_rests_in_one_frame_of_sixteen() {
    let flame = lying();
    // 15 children: frame 1 is the one, and every sixteenth after it.
    let resting: Vec<i32> = (0..40).filter(|&frame| !flame.can_touch(frame)).collect();
    assert_eq!(resting, [1, 17, 33]);
    assert!(!Flame { cool_down: 20, ..lying() }.can_touch(2));
}

#[test]
fn a_strong_flame_reaches_further() {
    let flame = lying();
    // 65535 * 15 + 327680 units: just over 20 pixels.
    let reach = 65535 * 15 + 327680;
    let at = |x: i32, y: i32| flame.reaches(flame.position + vector(x, y));
    assert!(at(reach - 1, -(reach - 1)));
    assert!(!at(reach, 0) && !at(0, -reach));
    let weak = Flame { strength: 0, ..lying() };
    assert!(!weak.reaches(weak.position + vector(327680, 0)));
    assert!(weak.reaches(weak.position + vector(327679, 0)));
}

#[test]
fn a_touch_pushes_away_from_the_flame_and_a_little_more_up_or_down() {
    let flame = Flame { velocity: vector(800, -16), ..lying() };
    // Straight to the right of the point 8 pixels above the character: the unit vector is (65536, 0).
    let place = flame.position + pixels(30, 8);
    assert_eq!(flame.push_on(place), vector(100 + 65536, -2 + 19660));
    let above = flame.position + pixels(0, -30);
    assert_eq!(flame.push_on(above), vector(100, -2 - 65536 - 19660));
}

#[test]
fn a_touched_character_slides_and_loses_one_point() {
    let flame = lying();
    let mut character = Character::standing_at(flame.position + pixels(30, 8), Facing::Left);
    flame.touch(&mut character, &Rules::default());
    assert_eq!((character.state, character.health), (State::Sliding, 99));
    assert_eq!(character.velocity, vector(65536, 19660));
    let doubled = Rules { damage_factor: 2, ..Rules::default() };
    flame.touch(&mut character, &doubled);
    assert_eq!(character.health, 97);
}

#[test]
fn after_a_touch_the_flame_waits_and_a_lasting_one_pays() {
    let random = Random::after(777);
    let drawn = draws(random, 1)[0];
    let costs = FireRules { hit_cost: 3, ..FireRules::default() };
    let mut flame = lying();
    flame.after_touch(&mut random.clone(), FRAME, &costs);
    assert_eq!((flame.cool_down, flame.strength), ((drawn % 128) as i32 + 100, 65535));
    let mut lasting = Flame { record: OF_FIRE_BOTTLE, ..lying() };
    lasting.after_touch(&mut random.clone(), FRAME, &costs);
    assert_eq!(lasting.strength, 65535 - 3 * lasting.burn_rate);
}

#[test]
fn after_its_spawn_gap_a_flame_sets_one_going_on_each_side() {
    let land = flat_floor();
    let mut flame = Flame { velocity: vector(-7, 401), ..lying() };
    let mut random = Random::after(31);
    // 100 milliseconds are five frames.
    for _ in 0..4 {
        assert!(flame.spread(&land, &mut random, FRAME).is_empty());
    }
    let before = random;
    let children = flame.spread(&land, &mut random, FRAME);
    let [left, right] = draws(before, 2)[..] else { unreachable!() };
    let beside = |drawn: u32| (drawn % 4) as i32 + 3;
    assert_eq!(children.len(), 2);
    assert_eq!(children[0].position, pixels(100 - beside(left), 176));
    assert_eq!(children[1].position, pixels(100 - beside(left) + beside(right), 176));
    assert_eq!([children[0].side, children[1].side], [-1, 1]);
    assert_eq!(children[0].velocity, vector(-5, 300));
    assert_eq!((children[0].children, children[0].record), (14, OF_KEG));
    assert_eq!((flame.spawn_clock, flame.children), (-1, 0));
    assert!(flame.spread(&land, &mut random, FRAME).is_empty());
}

#[test]
fn a_child_looks_up_to_six_rows_higher_for_room_and_else_turns_the_other_way() {
    // A wall from column 103 on, up to row 171: the seventh row tried is free.
    let land = land_where(|column, row| row >= 177 || column >= 103 && row >= 171);
    let start = FlameStart { side: 1, ..FlameStart::new(OF_KEG, pixels(100, 176), Vector::ZERO) };
    let mut placed = start;
    placed.place_beside(&land, &mut Random::after(8), FRAME);
    assert_eq!(placed.position.y.pixel(), 170);
    assert_eq!(placed.side, 1);
    let walled = land_where(|column, row| row >= 177 || column >= 103 && row >= 160);
    let mut placed = start;
    placed.place_beside(&walled, &mut Random::after(8), FRAME);
    assert_eq!((placed.position, placed.side), (start.position, -1));
}

#[test]
fn only_a_flame_that_does_not_last_dies_down_and_only_while_still() {
    let mut flame = lying();
    flame.die_down(true);
    assert_eq!(flame.strength, 65535);
    flame.die_down(false);
    assert_eq!(flame.strength, 65535 - flame.burn_rate);
    let mut lasting = Flame { record: OF_FIRE_BOTTLE, ..lying() };
    lasting.die_down(false);
    assert_eq!(lasting.strength, 65535);
}

#[test]
fn a_flame_is_gone_without_strength_or_in_the_water() {
    let rules = Rules { water_row: 176, ..Rules::default() };
    assert!(!lying().is_gone(&Rules::default()));
    assert!(lying().is_gone(&rules));
    assert!(Flame { strength: 0, ..lying() }.is_gone(&Rules::default()));
}

/// How many pixels around (100, 100) a burn has cleared in solid land.
fn burnt_by(flame: Flame) -> Vec<(i32, i32)> {
    let mut land = land_where(|_, _| true);
    let mut flame = Flame { position: pixels(100, 100), landed: true, ..flame };
    flame.finish_step(&mut land, &mut Random::after(0), FRAME);
    let around = (90..110).flat_map(|row| (90..110).map(move |column| (column, row)));
    around.filter(|&(column, row)| !land.is_solid(column, row)).collect()
}

#[test]
fn a_flame_burns_a_round_hole_that_shrinks_with_its_strength() {
    let sizes = [65535, 49152, 49151, 32768, 32767, 16384, 16383, 1]
        .map(|strength| burnt_by(Flame { strength, ..lying() }).len());
    assert_eq!(sizes, [32, 32, 21, 21, 12, 12, 5, 5]);
    // The largest has its middle in the fourth column and row, the smallest in the second.
    let large = burnt_by(lying());
    assert!(large.contains(&(97, 98)) && large.contains(&(102, 101)) && !large.contains(&(97, 97)));
    assert_eq!(
        burnt_by(Flame { strength: 1, ..lying() }),
        [(100, 99), (99, 100), (100, 100), (101, 100), (100, 101)]
    );
}

#[test]
fn a_flame_burns_when_it_comes_down_and_then_whenever_enough_has_built_up() {
    let mut land = land_where(|_, row| row >= 100);
    let mut flame = Flame { position: pixels(100, 99), landed: true, ..lying() };
    let mut random = Random::after(0);
    flame.finish_step(&mut land, &mut random, FRAME);
    assert!(!land.is_solid(100, 100) && !flame.moving);
    // 65535 / 40 is 1638, which comes to 65536 in the 41st frame.
    let mut land = land_where(|_, row| row >= 100);
    for _ in 0..40 {
        flame.finish_step(&mut land, &mut random, FRAME);
    }
    assert!(land.is_solid(100, 100));
    assert_eq!(flame.burn_store, 40 * 1638);
    flame.finish_step(&mut land, &mut random, FRAME);
    assert!(!land.is_solid(100, 100));
    assert_eq!(flame.burn_store, 41 * 1638 - 65536);
}

#[test]
fn a_lasting_flame_burns_nothing() {
    assert!(burnt_by(Flame { record: OF_FIRE_BOTTLE, ..lying() }).is_empty());
}

#[test]
fn the_end_of_a_step_draws_twice_and_slow_flames_stop_moving() {
    let mut land = flat_floor();
    let mut random = Random::after(3);
    let mut flame =
        Flame { velocity: vector(200000, -127679), ..keg_flame(pixels(100, 50), Vector::ZERO) };
    flame.finish_step(&mut land, &mut random, FRAME);
    assert_eq!(random, Random::after(draws(Random::after(3), 2)[1]));
    assert!(!flame.moving);
    let mut fast =
        Flame { velocity: vector(200000, -127680), ..keg_flame(pixels(100, 50), Vector::ZERO) };
    fast.finish_step(&mut land, &mut random, FRAME);
    assert!(fast.moving);
}

#[test]
fn a_blast_feeds_a_flame_and_throws_it() {
    // D 50: Q is 51 * 262144 = 13369344. Halfway, p is 25.
    let blast = Blast { center: pixels(100, 100), damage: 50, strength: 100, factor: 1 };
    let mut flame = Flame { strength: 1000, moving: false, ..lying() };
    flame.position = blast.center + vector(13369344 / 2, 0);
    flame.take_blast(&blast);
    assert_eq!(flame.strength, 1000 + 25 * 65536 / 100);
    assert_eq!(flame.velocity, vector(25 * 65536 / 2, 0));
    assert_eq!((flame.moving, flame.landed), (true, false));
    // Strength stops at 65535, and neither the middle nor the outside is reached.
    let mut full = lying();
    full.position = blast.center + vector(0, 100);
    full.take_blast(&blast);
    assert_eq!(full.strength, 65535);
    for apart in [0, 13369345] {
        let mut flame = Flame { position: blast.center + vector(apart, 0), ..lying() };
        flame.take_blast(&blast);
        assert_eq!((flame.strength, flame.velocity), (65535, Vector::ZERO));
    }
}

#[test]
fn the_end_of_a_turn_wears_down_only_what_lasts() {
    let costs = FireRules { turn_cost: 5000, ..FireRules::default() };
    let mut lasting = Flame { record: OF_FIRE_BOTTLE, ..lying() };
    lasting.tire(&costs);
    assert_eq!(lasting.strength, 60535);
    let mut keg = lying();
    keg.tire(&costs);
    assert_eq!(keg.strength, 65535);
}

#[test]
fn the_three_starts_have_the_records_of_the_spec() {
    let values = |record: &FlameRecord| {
        let FlameRecord { side, damage, burn_time, spawn_gap, children, lasting } = *record;
        (side, damage, burn_time, spawn_gap, children, lasting)
    };
    assert_eq!(values(OF_KEG), (0, 1, 5000, 100, 15, false));
    assert_eq!(values(OF_FIRE_BOTTLE), (0, 1, 4000, 100, 20, true));
    assert_eq!(values(OF_FIRE_STRIKE), (0, 1, 6250, 66, 30, false));
    assert_eq!(FireRules::default().cap, 64);
}
