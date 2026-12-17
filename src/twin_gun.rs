//! The twin gun: two shots a use, each along a straight line that is at its end at once. No body flies.
//!
//! Rules: specs/10-weapons.md, "Block G".

use crate::blast::Blast;
use crate::bodies::Bodies;
use crate::character::{Character, State};
use crate::controls::Weapon;
use crate::fixed::Fixed;
use crate::land::Land;
use crate::rope::keys::lose_hold;
use crate::rules::Rules;
use crate::vector::Vector;

pub const SHOTS_PER_USE: i32 = 2;
/// Firing has two parts, and the shot leaves in the frame after both.
const FRAMES_OF_WAIT: i32 = 20;
const FRAMES_OF_FIRE: i32 = 25;
pub(crate) const WAIT_BEFORE_SHOT: i32 = FRAMES_OF_WAIT + FRAMES_OF_FIRE;
pub(crate) const WAIT_AFTER_SHOT: i32 = 10;

pub(crate) const DRAWS_OF_SHOT: i32 = 3;
pub(crate) const DRAWS_OF_MISS: i32 = 2;

/// The line is this many pixels long.
const RANGE: i32 = 32767;
/// It only meets characters that are further ahead than this, and nearer to it than that.
const LEAST_DISTANCE: Fixed = Fixed::from_pixels(10);
const WIDTH: Fixed = Fixed::from_pixels(16);

const DAMAGE: i32 = 25;
/// Around the place it meets, everybody in a square is hit. Half its side is the damage in pixels, but
/// never less than this.
const SMALLEST_REACH: i32 = 16;
/// So near, distance does not count yet.
const FULL_DAMAGE_DISTANCE: i32 = 4;
/// At this distance from there on, no damage would be left.
const FADING_DISTANCE: i32 = 50;
/// Of the line's direction, in percent of a thirtieth of a pixel per frame.
const PUSH: i32 = 100;
const PUSH_PARTS: i32 = 30;

/// Where a shot ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Impact {
    pub place: Vector,
    pub met: Met,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Met {
    Land,
    /// The character with this number.
    Character(usize),
}

/// Which part of firing somebody is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FiringPart {
    Wait,
    Fire,
}

impl FiringPart {
    /// How long it still is to the shot when so many frames are left of this part: the reverse of
    /// [`firing_part`].
    pub fn wait_before_shot(self, frames_left: i32) -> i32 {
        match self {
            FiringPart::Wait => frames_left + FRAMES_OF_FIRE,
            FiringPart::Fire => frames_left,
        }
    }
}

/// The part of firing the twin gun that the character is in, and how many frames are left of it.
pub fn firing_part(character: &Character) -> Option<(FiringPart, i32)> {
    if character.state != State::Firing || character.shot_weapon != Weapon::TwinGun {
        return None;
    }
    let frames_left = character.wait_before_shot;
    Some(if frames_left >= FRAMES_OF_FIRE {
        (FiringPart::Wait, frames_left - FRAMES_OF_FIRE)
    } else {
        (FiringPart::Fire, frames_left)
    })
}

/// What a line from this character in `direction`, a vector of one pixel, meets first. If it gets to a
/// character and to land at the same time, it is the character.
pub fn first_in_line(
    bodies: &Bodies,
    shooter: usize,
    direction: Vector,
    land: &Land,
) -> Option<Impact> {
    let start = bodies.characters[shooter].position;
    let character = nearest_character(bodies, shooter, direction);
    let range = character.map_or(RANGE + 1, |(distance, _)| distance);
    let is_in_land = |&distance: &i32| {
        let place = start + direction.times(distance);
        land.is_solid(place.x.pixel(), place.y.pixel())
    };
    let met_land = (0..range).find(is_in_land).map(|distance| (distance, Met::Land));
    let met_character = character.map(|(distance, number)| (distance, Met::Character(number)));
    let (distance, met) = met_land.or(met_character)?;
    Some(Impact { place: start + direction.times(distance), met })
}

/// The character nearest to the shooter along the line, with its distance in whole pixels. Of equally
/// near ones it is the first in the movement order.
fn nearest_character(bodies: &Bodies, shooter: usize, direction: Vector) -> Option<(i32, usize)> {
    let place = bodies.characters[shooter].position;
    let start = Vector::new(place.x.first_in_pixel(), place.y.first_in_pixel());
    let distance_to = |number: usize| {
        let Vector { x, y } = bodies.characters[number].position - start;
        let along = x.scaled_by(direction.x) + y.scaled_by(direction.y);
        let across = (y.scaled_by(direction.x) - x.scaled_by(direction.y)).abs();
        let is_met = along > LEAST_DISTANCE && across < WIDTH && along.pixel() < RANGE;
        is_met.then_some((along.pixel(), number))
    };
    let others = bodies.moving_characters().filter(|&number| number != shooter);
    others.filter_map(distance_to).min_by_key(|&(distance, _)| distance)
}

/// The hole is that of a blast, but what it does to characters is not.
pub fn dig_hole(place: Vector, factor: i32, land: &mut Land) {
    Blast { center: place, damage: DAMAGE, strength: 0, factor }.dig(land);
}

/// Hurts this character and pushes it along the line, if it is in the square around the `impact`. A
/// shooter is pushed back. Returns the damage before the factor, or `None` if it is out of reach.
pub fn strike(
    character: &mut Character,
    is_shooter: bool,
    impact: Vector,
    direction: Vector,
    rules: &Rules,
) -> Option<i32> {
    let is_out_of_reach = matches!(character.state, State::Dying | State::Drowning);
    let Vector { x, y } = character.position - impact;
    let reach = Fixed::from_pixels(SMALLEST_REACH.max(DAMAGE * rules.damage_factor));
    if is_out_of_reach || x.abs() >= reach || y.abs() >= reach {
        return None;
    }
    let damage = damage_at((x.abs() + y.abs()).pixel());
    let push = |part: Fixed| part.fraction_of(PUSH, PUSH_PARTS);
    let push = Vector::new(push(direction.x), push(direction.y));
    let velocity = character.velocity;
    character.velocity = if is_shooter { velocity - push } else { velocity + push };
    if character.state == State::Rope {
        lose_hold(character, rules);
    }
    character.tumble();
    character.lose_health(damage * rules.damage_factor);
    Some(damage)
}

/// The damage so many whole pixels away, both ways added up. With doubled damage the corners of the square
/// are so far out that the rule would give less than nothing.
fn damage_at(distance: i32) -> i32 {
    let counted = distance - FULL_DAMAGE_DISTANCE;
    let counted = if counted < FULL_DAMAGE_DISTANCE { 0 } else { counted };
    ((FADING_DISTANCE - counted) * DAMAGE / FADING_DISTANCE).max(0)
}

#[cfg(test)]
mod tests;
