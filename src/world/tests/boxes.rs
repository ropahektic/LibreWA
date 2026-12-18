//! Written from specs/10-weapons.md, "Block C": boxes and clouds among characters.

use super::*;
use crate::boxes::{Pickup, SupplyBox};
use crate::cloud::Cloud;
use crate::random::Random;

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

fn with_box(character: Character, column: i32, row: i32) -> World {
    let mut world = world_with(flat_floor(), character);
    world.boxes.push(SupplyBox { number: 4, position: pixels(column, row), holds: Some(2) });
    world
}

fn frame(world: World, has_turn: bool) -> World {
    let situation = Situation { has_turn, ..Situation::default() };
    world.advance(&[Orders { controls: Controls::NONE, situation }])
}

#[test]
fn the_player_takes_a_box_within_32_pixels() {
    let world = frame(with_box(standing_at(500), 531, 170), true);
    assert_eq!(world.pickups, [Pickup { number: 4, by: 0, holds: Some(2) }]);
    assert!(world.boxes.is_empty());
    let world = frame(with_box(standing_at(500), 532, 170), true);
    assert!(world.pickups.is_empty() && world.boxes.len() == 1);
}

#[test]
fn nobody_else_takes_a_box() {
    let world = frame(with_box(standing_at(500), 510, 170), false);
    assert!(world.pickups.is_empty() && world.boxes.len() == 1);
}

#[test]
fn a_box_touched_in_flight_is_taken_and_the_flight_goes_on_at_the_same_speed() {
    // Far from the box, flying fast at it: the flight pass meets it before the behaviour step could.
    let flier = Character {
        state: State::Jumping,
        velocity: pixels(20, 0),
        ..Character::standing_at(pixels(400, 100), Facing::Right)
    };
    let world = frame(with_box(flier, 425, 100), true);
    assert_eq!(world.pickups, [Pickup { number: 4, by: 0, holds: Some(2) }]);
    let character = world.character(0);
    assert_eq!(character.velocity.x, Fixed::from_pixels(20));
    // It does not stop at the box (409). From the point of contact on, the path may be off the straight
    // line by about a pixel.
    assert!((character.position.x - Fixed::from_pixels(420)).abs() < Fixed::from_pixels(2));
}

#[test]
fn whoever_does_not_take_a_box_meets_it_as_land() {
    let flier = Character {
        state: State::Jumping,
        velocity: pixels(20, 0),
        ..Character::standing_at(pixels(400, 100), Facing::Right)
    };
    let world = frame(with_box(flier, 425, 100), false);
    assert!(world.pickups.is_empty());
    let character = world.character(0);
    // It stops at the box's left side, 12 + 4 pixels from its middle, or bounces back from there.
    assert!(character.position.x <= Fixed::from_pixels(425 - 16));
    assert!(character.velocity.x <= Fixed::ZERO);
}

#[test]
fn a_cloud_makes_sick_in_every_11th_frame_and_the_newly_sick_draw_once() {
    let mut world = world_with(flat_floor(), standing_at(500));
    world.frame = 110;
    world.random = Random::after(99);
    let cloud = Cloud { position: pixels(500, 170), velocity: Vector::ZERO, age: 0, rate: 1000 };
    world.clouds.push(cloud);
    let world = frame(world, false);
    assert_eq!(world.frame, 111);
    assert_eq!(world.character(0).sick_dose, 5);
    // The cloud's two draws, and the one of the newly sick.
    let mut expected = Random::after(99);
    for _ in 0..3 {
        expected.draw(110);
    }
    assert_eq!(world.random, expected);
    // Already sick, nobody draws again.
    let mut again = world_with(flat_floor(), standing_at(500));
    (again.frame, again.random) = (110, Random::after(99));
    again.character_mut(0).sick_dose = 5;
    again.clouds.push(cloud);
    let again = frame(again, false);
    let mut two = Random::after(99);
    two.draw(110);
    two.draw(110);
    assert_eq!(again.random, two);
}
