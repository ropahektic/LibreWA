//! The first part of a frame: gravity, the move, and coming to rest. On the rope, the swing takes
//! the place of gravity and the move.
//!
//! Rules: specs/02-flight-and-contact.md.

use crate::angle::FULL_TURN_LENGTH;
use crate::bodies::Bodies;
use crate::character::Character;
use crate::contact;
use crate::controls::Orders;
use crate::fixed::Fixed;
use crate::obstacles::{Obstacle, Obstacles};
use crate::rope::swing::swing;
use crate::sweep::{move_until_contact, MAX_CONTACTS_PER_FRAME};
use crate::vector::Vector;
use crate::world::Scene;

/// A resting body is looked at again every this many frames, in case its ground is gone.
const WAKE_INTERVAL: i32 = 13;
/// In flight a character looks like a rolling ball of 16 pixels radius.
const BALL_CIRCUMFERENCE: Fixed = Fixed::from_pixels(16).scaled_by(FULL_TURN_LENGTH);
/// The downward pull of the water on a sinking body.
const WATER_PULL: Fixed = Fixed::from_units(19660);

/// Moves the character with this number through one frame. It may run into others and set them
/// going. Of the `orders` only those who have the turn matter here.
pub fn fly(bodies: &mut Bodies, number: usize, orders: &[Orders], scene: &Scene) {
    use crate::character::State;
    let bystanders = bodies.bystanders(number);
    let character = &mut bodies.characters[number];
    if character.resting && !character.is_moving() && !is_wake_up_frame(character, scene) {
        return;
    }
    character.resting = false;

    // A drowning character sinks without hitting anything.
    if character.state == State::Drowning {
        water_step(character);
        character.position = character.position + character.velocity;
        sink_to_kill_line(character, scene);
        character.velocity = character.velocity.limited_to(scene.rules.speed_cap);
        character.resting = !character.is_moving();
        return;
    }

    // The water flag is kept from the previous frame if already in water (08, "Drowning", step 3).
    // Otherwise, check whether the character has entered the water this frame.
    if !character.in_water {
        character.in_water = character.position.y.pixel() >= scene.rules.water_row;
    }

    if let Some(mut chain) = character.rope.chain.take() {
        swing(character, &mut chain, &bystanders, scene);
        character.rope.chain = Some(chain);
    } else if character.in_water {
        water_step(character);
        travel_in_water(bodies, number, scene);
        roll(&mut bodies.characters[number]);
    } else {
        fall(character, &Obstacles::from(character.position, scene.land, &bystanders), scene);
        travel(bodies, number, orders, scene);
        roll(&mut bodies.characters[number]);
    }

    let bystanders = bodies.bystanders(number);
    let character = &mut bodies.characters[number];
    sink_to_kill_line(character, scene);
    character.velocity = character.velocity.limited_to(scene.rules.speed_cap);

    let obstacles = Obstacles::from(character.position, scene.land, &bystanders);
    if character.velocity.is_zero() && obstacles.support(character.position) {
        character.gravity_applied = false;
    }
    character.resting = !character.is_moving();
}

fn is_wake_up_frame(character: &Character, scene: &Scene) -> bool {
    scene.frame.wrapping_add(character.list_position) % WAKE_INTERVAL == 0
}

/// Gravity pulls on everything except a body that stands still on the ground or on somebody's head.
fn fall(character: &mut Character, obstacles: &Obstacles, scene: &Scene) {
    let held_by_ground = character.velocity.is_zero() && obstacles.support(character.position);
    character.gravity_applied = !held_by_ground;
    if !held_by_ground {
        character.velocity.y += scene.rules.gravity;
    }
}

/// Covers the frame's distance. After a contact, the rest of the frame goes on at the new speed.
fn travel(bodies: &mut Bodies, number: usize, orders: &[Orders], scene: &Scene) {
    let mut time_left = Fixed::ONE;
    for _ in 0..MAX_CONTACTS_PER_FRAME {
        let bystanders = bodies.bystanders(number);
        let character = &mut bodies.characters[number];
        let obstacles = Obstacles::from(character.position, scene.land, &bystanders);
        let (position, velocity) = (&mut character.position, character.velocity);
        let obstacle_at = |place| obstacles.at(place);
        let Some((face, obstacle)) =
            move_until_contact(position, velocity, &mut time_left, obstacle_at)
        else {
            return;
        };
        match obstacle {
            Obstacle::Land => contact::respond(character, face, &obstacles, scene),
            Obstacle::Character(struck) => {
                let has_turn = orders[struck].situation.has_turn;
                let (mover, other) = bodies.pair_mut(number, struck);
                contact::run_into(mover, other, has_turn, face, &obstacles, scene);
            }
        }
        bodies.regroup(number);
        if let Obstacle::Character(struck) = obstacle {
            bodies.regroup(struck);
        }
    }
}

/// Turns the figure like a ball that rolls along at the character's speed. A body that mostly rises
/// or falls still spins a little, so that it does not hang stiffly in the air.
fn roll(character: &mut Character) {
    let Vector { x, y } = character.velocity;
    let least = y.abs().fraction_of(1, 3);
    let rolling_speed = if x.abs() >= least {
        x
    } else if x < Fixed::ZERO {
        -least
    } else {
        least
    };
    character.rotation = character.rotation.turned_by(rolling_speed.divided_by(BALL_CIRCUMFERENCE));
}

/// The water damps velocity and pulls down. This replaces gravity for characters in the water.
fn water_step(character: &mut Character) {
    let d = character.water_damping;
    character.velocity.x = character.velocity.x.scaled_by(d);
    character.velocity.y = character.velocity.y.scaled_by(d) + WATER_PULL;
    character.gravity_applied = false;
}

/// Moves the character through water for one frame, without hitting anything.
fn travel_in_water(bodies: &mut Bodies, number: usize, scene: &Scene) {
    let character = &mut bodies.characters[number];
    character.position = character.position + character.velocity;
    // Also check if fallen to kill line.
    sink_to_kill_line(character, scene);
}

/// A body at or below the kill line is held there and marked as in water.
fn sink_to_kill_line(character: &mut Character, scene: &Scene) {
    if character.position.y.pixel() >= scene.rules.kill_row {
        character.position.y = Fixed::from_pixels(scene.rules.kill_row);
        character.in_water = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Facing, State};
    use crate::land::tests::flat_floor;
    use crate::rules::Rules;

    const FLOOR: i32 = 11206655;

    fn at(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    fn fly_over_floor(character: &mut Character, frame: i32) {
        let (land, rules) = (flat_floor(), Rules::default());
        let list_position = character.list_position;
        let mut bodies = Bodies::new(vec![character.clone()]);
        bodies.characters[0].list_position = list_position;
        let scene = Scene { frame, land: &land, rules: &rules };
        fly(&mut bodies, 0, &[Orders::default()], &scene);
        *character = bodies.characters.remove(0);
    }

    #[test]
    fn a_slide_loses_speed_to_friction() {
        let mut slider = Character::standing_at(at(40763392, FLOOR), Facing::Right);
        slider.state = State::Sliding;
        slider.velocity = at(199580, 0);
        fly_over_floor(&mut slider, 1);
        assert_eq!(slider.position, at(40957609, FLOOR));
        assert_eq!(slider.velocity, at(191595, 0));
        assert_eq!(slider.state, State::Sliding);
    }

    #[test]
    fn a_standing_character_comes_to_rest_and_stays_there() {
        let start = at(6553600, FLOOR);
        let mut character = Character::standing_at(start, Facing::Right);
        fly_over_floor(&mut character, 1);
        assert!(character.resting && !character.is_moving());
        assert_eq!(character.position, start);
    }

    #[test]
    fn a_resting_body_notices_missing_ground_only_on_its_wake_up_frame() {
        let mut character = Character::standing_at(at(6553600, 6553600), Facing::Right);
        character.resting = true;
        character.list_position = 3;
        fly_over_floor(&mut character, 22);
        assert!(character.resting);
        fly_over_floor(&mut character, 23);
        assert!(!character.resting);
        assert_eq!(character.velocity, at(0, 15728));
    }

    #[test]
    fn the_figure_rolls_with_its_speed() {
        let turn_at = |x, y| {
            let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
            character.velocity = at(x, y);
            roll(&mut character);
            character.rotation.units()
        };
        assert_eq!(BALL_CIRCUMFERENCE, Fixed::from_units(6588384));
        assert_eq!(turn_at(199860, 30826), 1988);
        assert_eq!(turn_at(0, 31456), 104);
        assert_eq!(turn_at(-27796, -376701), -1249);
    }

    #[test]
    fn speed_is_capped_after_the_move() {
        let mut character = Character::standing_at(at(6553600, 0), Facing::Right);
        character.state = State::Blown;
        character.velocity = at(-3000000, 0);
        fly_over_floor(&mut character, 1);
        assert_eq!(character.position.x, Fixed::from_units(6553600 - 3000000));
        assert_eq!(character.velocity.x, Fixed::from_units(-2097152));
    }
}
