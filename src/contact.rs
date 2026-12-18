//! What hitting something does to a character: land, bounce, slide on, or crash. Other characters
//! may be set going by it.
//!
//! Rules: specs/02-flight-and-contact.md; knocks and fall damage in specs/08-bodies-after-the-shot.md.

mod blows;

pub use blows::{run_into, Blow};

use crate::character::{Character, Facing, State};
use crate::fixed::Fixed;
use crate::obstacles::Obstacles;
use crate::sweep::Face;
use crate::vector::Vector;
use crate::world::Scene;
use blows::make_room;

/// A jumper that still rises faster than this slides up along a wall instead of landing at it.
const RISING: Fixed = Fixed::from_pixels(-1);
/// Contacts this hard (plus one frame of gravity) can end a fall on the spot.
const HARD_LANDING_SPEED: Fixed = Fixed::from_pixels(8);
/// How many steps of speed above a harmless fall cost one point of health. The fall damage of the
/// rules says how many such steps there are in a pixel per frame.
const SPEED_PER_HEALTH_POINT: i32 = 18;
/// A fall is steep when it was never faster sideways than this part of its downward speed.
const STEEPNESS: i32 = 20;
/// Bodies that keep this much sideways speed after a contact tumble; slower ones slide.
const TUMBLE_SPEED: Fixed = Fixed::from_pixels(5);
/// Slower than this (26214) sideways, a contact does not turn the character round.
pub const TURNING_SPEED: Fixed = Fixed::ratio(4, 10);
/// Contacts leave the facing alone for this many frames after turning it, or a character bouncing
/// between two walls would flicker.
const TURN_PAUSE: i32 = 10;

/// What a contact involves besides the mover.
pub struct Around<'a> {
    pub obstacles: Obstacles<'a>,
    pub scene: &'a Scene<'a>,
    /// What the mover does to others, by their numbers. They feel it after the contact.
    pub blows: Vec<(usize, Blow)>,
}

/// Changes speed and state after touching land, or something as solid, with `face`. The character
/// is already at the place of contact.
pub fn respond(character: &mut Character, face: Face, around: &mut Around) {
    lose_grip(character);
    match character.state {
        State::Jumping | State::Falling | State::Gliding => end_jump(character, face, around),
        State::Sliding | State::Tumbling | State::Blown | State::Skimmed => {
            crash(character, face, around)
        }
        _ => {
            rebound(character, face, around);
            turn_with_motion(character, around.scene);
        }
    }
}

/// Any contact ends what a character was doing with its rope.
fn lose_grip(character: &mut Character) {
    character.end_shot();
    character.rope.end_by_contact();
    if character.state == State::RopeFall {
        character.tumble();
    }
}

/// Jumps and short falls end on their feet wherever there is ground.
fn end_jump(character: &mut Character, face: Face, around: &mut Around) {
    let supported = around.obstacles.support(character.position);
    let lands = match face {
        Face::Top => return character.stop(),
        Face::Bottom => supported || !around.scene.rules.landing_needs_support,
        Face::Left | Face::Right => supported && character.velocity.y > RISING,
    };
    if lands {
        character.land(character.velocity.y);
        character.stop();
        return;
    }
    rebound(character, face, around);
    if character.state == State::Falling {
        turn_with_motion(character, around.scene);
    }
}

/// Bodies without control bounce on as a slide or a tumble until they run out of speed.
fn crash(character: &mut Character, face: Face, around: &mut Around) {
    let scene = around.scene;
    remember_contact_speed(character);
    if !face.is_side() {
        hurt_by_fall(character, scene);
    }
    if is_steep_hard_landing(character, scene) {
        character.stop();
        character.get_up_from_hard_landing();
        return;
    }
    rebound(character, face, around);
    choose_flight_after_contact(character, face, scene);
    turn_with_motion(character, scene);
}

fn remember_contact_speed(character: &mut Character) {
    let hardest = &mut character.hardest_contact;
    hardest.x = hardest.x.max(character.velocity.x.abs());
    hardest.y = hardest.y.max(character.velocity.y.abs());
}

/// What a fall costs grows with the speed above that of a harmless one. Only land hurts, never
/// another character.
fn hurt_by_fall(character: &mut Character, scene: &Scene) {
    let harmless = HARD_LANDING_SPEED + scene.rules.gravity - Fixed::from_units(1);
    let excess = character.velocity.y.abs() - harmless;
    if character.fall_hurt != 0 {
        let cost = Fixed::from_units(character.fall_hurt).scaled_by(excess).units();
        let damage = cost.div_euclid(SPEED_PER_HEALTH_POINT) + 1;
        character.lose_health(damage * scene.rules.damage_factor);
    }
}

/// A fall straight down at high speed ends on the spot, without a bounce.
fn is_steep_hard_landing(character: &Character, scene: &Scene) -> bool {
    let downward = character.velocity.y;
    downward >= scene.rules.gravity + HARD_LANDING_SPEED
        && character.hardest_contact.x < downward.fraction_of(1, STEEPNESS).abs()
}

/// Fast bodies tumble on, slower ones slide. Bumping the head changes nothing.
fn choose_flight_after_contact(character: &mut Character, face: Face, scene: &Scene) {
    if face == Face::Top && !scene.rules.head_contact_changes_tumble {
        return;
    }
    let fast = character.velocity.x.abs() >= TUMBLE_SPEED;
    if !(fast && scene.rules.fast_contact_tumbles) {
        character.enter(State::Sliding);
    } else if character.state != State::Tumbling {
        character.tumble();
    }
}

/// The plain physical response, the same for every state but for one thing: a jumping character
/// bounces off small edges that the others step over.
fn rebound(character: &mut Character, face: Face, around: &mut Around) {
    let rules = around.scene.rules;
    let Vector { x, y } = character.velocity;
    if !face.is_side() {
        character.velocity =
            Vector::new(x.scaled_by(rules.full_friction()), -y.scaled_by(rules.floor_bounce));
    } else if matches!(character.state, State::Jumping | State::Uppercut)
        || !step_over_edge(character, face, around)
    {
        character.velocity =
            Vector::new(-x.scaled_by(rules.wall_bounce), y.scaled_by(rules.full_friction()));
    }
    if character.velocity.x.abs() + character.velocity.y.abs() < rules.stop_threshold {
        character.stop();
    }
}

/// Goes on over (or under) an edge of one pixel. Returns whether that was possible.
fn step_over_edge(character: &mut Character, face: Face, around: &mut Around) -> bool {
    let ahead = if character.velocity.x >= Fixed::ZERO { 1 } else { -1 };
    for place in [-1, 1].map(|down| character.position.offset_pixels(ahead, down)) {
        if make_room(character, place, face, around) {
            character.position = place;
            character.velocity.x =
                character.velocity.x.scaled_by(around.scene.rules.step_friction());
            character.resting = false;
            return true;
        }
    }
    false
}

/// Faces the way the character moves after a contact.
fn turn_with_motion(character: &mut Character, scene: &Scene) {
    if scene.frame.wrapping_sub(character.turned_by_contact_at) <= TURN_PAUSE {
        return;
    }
    if let Some(direction) = direction_of_motion(character) {
        character.facing = direction;
        character.turned_by_contact_at = scene.frame;
    }
}

/// The side a character clearly moves to, if any.
pub fn direction_of_motion(character: &Character) -> Option<Facing> {
    if character.velocity.x < -TURNING_SPEED {
        Some(Facing::Left)
    } else if character.velocity.x > TURNING_SPEED {
        Some(Facing::Right)
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
