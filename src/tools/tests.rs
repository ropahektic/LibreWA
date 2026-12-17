use super::*;
use crate::character::Facing;
use crate::controls::{Controls, Orders, Situation};
use crate::land::tests::{flat_floor, land_where};
use crate::world::World;

const FIRE: Controls = Controls { fire: true, ..Controls::NONE };

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

/// Puts down a place.
fn point_at(column: i32, row: i32) -> Controls {
    Controls { target: Some(pixels(column, row)), ..Controls::NONE }
}

/// Character 0 at column 500 and another one at column 600, on the same floor. Beam 0 is 5 pixels wide and 2
/// high with one corner missing, beam 1 is as narrow as a pixel.
fn world_on(land: Land) -> World {
    let character = |column| Character::standing_at(pixels(column, 170), Facing::Right);
    let flat = [false, true, true, true, true, true, true, true, true, true];
    let beam_pictures = vec![BeamPicture::new(5, flat.into()), BeamPicture::new(1, vec![true; 3])];
    let rules = Rules { beam_pictures, kill_row: 390, water_row: 380, ..Rules::default() };
    World::new(rules, land, vec![character(500), character(600)])
}

fn play(world: World, weapon: Weapon, controls: Controls, frames: usize) -> World {
    let situation =
        Situation { has_turn: true, weapon, weapons_enabled: true, ..Situation::default() };
    let orders = [Orders { controls, situation }, Orders::default()];
    (0..frames).fold(world, |world, _| world.advance(&orders))
}

fn after_press(world: World, weapon: Weapon, place: Controls) -> World {
    play(play(world, weapon, place, 1), weapon, FIRE, 1)
}

/// How many frames the character stays in the state that it is in.
fn frames_in_state(mut world: World) -> (usize, World) {
    let state = world.character(0).state;
    for frames in 1..500 {
        world = play(world, Weapon::JumpTo, Controls::NONE, 1);
        if world.character(0).state != state {
            return (frames, world);
        }
    }
    panic!("it stays {state:?} for good");
}

#[test]
fn a_jump_to_another_place_takes_21_frames_and_then_101() {
    let world = after_press(world_on(flat_floor()), Weapon::JumpTo, point_at(300, 170));
    assert_eq!(world.character(0).state, State::Firing);
    let (frames, world) = frames_in_state(world);
    assert_eq!((frames, world.character(0).state), (21, State::JumpingTo));
    let (frames, world) = frames_in_state(world);
    assert_eq!((frames, world.character(0).state), (101, State::Standing));
    assert_eq!(world.character(0).position, pixels(300, 170));
    assert!(!world.character(0).weapon_in_use);
}

#[test]
fn halfway_through_the_jump_the_character_changes_places() {
    let world = after_press(world_on(flat_floor()), Weapon::JumpTo, point_at(300, 170));
    let before = play(world, Weapon::JumpTo, Controls::NONE, 21 + 50);
    // 50 steps of 655 are 32750, just short of half.
    assert_eq!(before.character(0).jump_progress.units(), 32750);
    assert_eq!(before.character(0).position, pixels(500, 170));
    let after = play(before, Weapon::JumpTo, Controls::NONE, 1);
    assert_eq!(after.character(0).position, pixels(300, 170));
    assert!(after.character(0).velocity.is_zero());
    assert_eq!(after.character(0).state, State::JumpingTo);
}

#[test]
fn nobody_jumps_without_a_place_or_into_land_or_below_the_kill_line() {
    let press = |place| {
        let pressed = after_press(world_on(flat_floor()), Weapon::JumpTo, place);
        (pressed.character(0).state, pressed.character(0).weapon_in_use)
    };
    assert_eq!(press(Controls::NONE), (State::Standing, false));
    assert_eq!(press(point_at(300, 171)), (State::Standing, false));
    assert_eq!(press(point_at(-50, 390)), (State::Standing, false));
    assert_eq!(press(point_at(-50, 389)), (State::Firing, true));
}

#[test]
fn a_place_that_is_filled_before_the_jump_begins_gives_the_use_back() {
    let mut world = after_press(world_on(flat_floor()), Weapon::JumpTo, point_at(300, 170));
    world.land.fill(300, 170);
    let (frames, world) = frames_in_state(world);
    assert_eq!((frames, world.character(0).state), (21, State::Aiming));
    assert!(!world.character(0).weapon_in_use);
    let world = play(world, Weapon::JumpTo, FIRE, 1);
    assert_eq!(world.character(0).state, State::Aiming);
}

/// The pixels in these rows round column 520 that the land has gained.
fn gained(world: &World, rows: std::ops::RangeInclusive<i32>) -> Vec<(i32, i32)> {
    let pixels = rows.flat_map(|row| (510..530).map(move |column| (column, row)));
    pixels.filter(|&(column, row)| world.land.is_solid(column, row)).collect()
}

#[test]
fn a_beam_becomes_land_three_frames_after_the_press() {
    let world = after_press(world_on(flat_floor()), Weapon::Beam, point_at(520, 100));
    assert_eq!(world.character(0).state, State::Firing);
    let world = play(world, Weapon::Beam, Controls::NONE, 2);
    assert!(world.character(0).weapon_in_use);
    assert_eq!(gained(&world, 90..=110), []);
    let world = play(world, Weapon::Beam, Controls::NONE, 1);
    assert_eq!(world.character(0).state, State::Standing);
    assert!(!world.character(0).weapon_in_use);
    // The picture begins 2 pixels to the left of its point and 1 above, and its first pixel is empty.
    let expected = [519, 520, 521, 522]
        .map(|column| (column, 99))
        .into_iter()
        .chain([518, 519, 520, 521, 522].map(|column| (column, 100)));
    assert_eq!(gained(&world, 90..=110), expected.collect::<Vec<_>>());
}

#[test]
fn the_player_chooses_the_picture_of_the_beam_before_the_fire_key() {
    let place = Controls { beam_picture: Some(1), ..point_at(520, 100) };
    let world = after_press(world_on(flat_floor()), Weapon::Beam, place);
    let world = play(world, Weapon::Beam, Controls::NONE, 3);
    assert_eq!(gained(&world, 90..=110), [(520, 99), (520, 100), (520, 101)]);
}

/// Whether a press lays the beam at this place.
fn fits(world: World, column: i32, row: i32) -> bool {
    let world = after_press(world, Weapon::Beam, point_at(column, row));
    world.character(0).state == State::Firing
}

#[test]
fn a_beam_needs_empty_pixels_on_the_map() {
    let fits_on_floor = |column, row| fits(world_on(flat_floor()), column, row);
    // The floor begins in row 177, and the target is in the lower row of the beam.
    assert!(fits_on_floor(520, 176) && !fits_on_floor(520, 177));
    assert!(fits_on_floor(2, 100) && !fits_on_floor(1, 100));
    assert!(fits_on_floor(997, 100) && !fits_on_floor(998, 100));
    assert!(fits_on_floor(520, 1) && !fits_on_floor(520, 0));
    // A solid pixel under the empty corner of the picture does not matter.
    let one_pixel = |at| world_on(land_where(move |column, row| row >= 177 || (column, row) == at));
    assert!(fits(one_pixel((518, 99)), 520, 100));
    assert!(!fits(one_pixel((519, 99)), 520, 100));
}

#[test]
fn a_beam_goes_no_lower_than_the_water_line() {
    let over_water = || world_on(land_where(|column, row| column < 700 && row >= 177));
    assert!(fits(over_water(), 800, 380) && !fits(over_water(), 800, 381));
}

#[test]
fn a_beam_fits_only_where_nobody_is() {
    // Their outlines reach 4 pixels to both sides, and the beam 2.
    for character in [500, 600] {
        assert!(!fits(world_on(flat_floor()), character + 6, 168));
        assert!(fits(world_on(flat_floor()), character + 7, 168));
    }
}

#[test]
fn a_beam_stays_within_its_range_across_and_down_together() {
    let within = |beam_range, column, row| {
        let mut world = world_on(flat_floor());
        world.rules.beam_range = beam_range;
        fits(world, column, row)
    };
    assert!(within(100, 560, 130) && !within(100, 561, 130) && !within(100, 560, 129));
    assert!(within(0, 10, 10));
}
