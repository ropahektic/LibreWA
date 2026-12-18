//! The arrow: it flies straight, hurts whoever it meets first, and stays in the land if it meets that.
//!
//! Rules: specs/10-weapons.md, "Block A". The shape that it turns with its flight, and the one that it
//! leaves in the land, are still open: both are in `unrecorded.rs`.

use crate::aim::GroundAim;
use crate::character::{Character, State};
use crate::fixed::Fixed;
use crate::land::Land;
use crate::obstacles::{Bystander, Obstacle};
use crate::outline::{Outline, CHARACTER, PIXEL};
use crate::projectile::{LOST_DISTANCE, WATER_DAMPING};
use crate::rope::keys::lose_hold;
use crate::rules::Rules;
use crate::sweep::{move_until_contact, MAX_CONTACTS_PER_FRAME};
use crate::unrecorded::turned_arrow;
use crate::vector::Vector;
use crate::water;
use crate::world::Scene;

pub const SHOTS_PER_USE: i32 = 2;
pub const LOWEST_AIM: GroundAim = GroundAim::from_units(16384);
pub const HIGHEST_AIM: GroundAim = GroundAim::from_units(49152);

/// In pixels along the aim: where it starts, and how far it flies in a frame.
const MUZZLE: i32 = 6;
const SPEED: i32 = 20;
const DAMAGE: i32 = 15;
/// What somebody gets of the speed of the arrow that hits.
const PART_OF_PUSH: i32 = 4;

/// So many pixels beside the map or above it, it begins to fall, and twice as fast as others.
const ASTRAY_BESIDE_MAP: i32 = 64;
const ASTRAY_ABOVE_MAP: i32 = 2048;
pub const GRAVITY_WHEN_ASTRAY: i32 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrow {
    /// The number of the character that has shot it.
    pub shooter: usize,
    pub position: Vector,
    /// Pixels per frame.
    pub velocity: Vector,
    pub in_water: bool,
    /// It has left the map for good, and gravity has it.
    pub is_astray: bool,
    /// What it ran into in the latest frame. It goes no further then.
    pub touched: Option<Obstacle>,
    pub place_in_order: i32,
}

/// What becomes of an arrow at the end of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowFate {
    FliesOn,
    /// It is gone, and has done nothing.
    Vanishes,
    /// It hits the character with this number, and is gone.
    Hits(usize),
    /// It becomes a part of the land.
    Sticks,
}

impl Arrow {
    /// Leaves the shooter in `direction`, a vector of length 1.
    pub fn shot(shooter: usize, from: Vector, direction: Vector) -> Arrow {
        Arrow {
            shooter,
            position: from + direction.times(MUZZLE),
            velocity: direction.times(SPEED),
            in_water: false,
            is_astray: false,
            touched: None,
            place_in_order: 0,
        }
    }

    /// What comes of it in the frame in which it is made, before it ever flies. `others` are all characters
    /// in the order in which they move.
    pub fn leave_bow(&self, characters: &[Bystander], land: &Land) -> ArrowFate {
        if land.overlaps(self.outline(), self.position) {
            return ArrowFate::Hits(self.shooter);
        }
        let others = characters.iter().filter(|other| other.number != self.shooter);
        if let Some(number) = self.covered(others) {
            ArrowFate::Hits(number)
        } else if land.overlaps(&PIXEL, self.position) {
            ArrowFate::Vanishes
        } else {
            ArrowFate::FliesOn
        }
    }

    /// Moves through one frame. In the air it is no wider than a pixel.
    pub fn fly(&mut self, characters: &[Bystander], scene: &Scene) {
        let rules = scene.rules;
        let was_in_water = std::mem::take(&mut self.in_water);
        let under_water = self.position.y.pixel() > rules.water_row;
        if under_water && (was_in_water || !self.skim(characters, scene)) {
            // From here on it meets nothing any more.
            self.velocity = water::sunk(self.velocity, WATER_DAMPING);
            self.in_water = true;
            self.position = self.position.saturating_add(self.velocity);
        } else {
            if self.is_astray {
                self.velocity.y += rules.gravity.times(GRAVITY_WHEN_ASTRAY);
            }
            self.travel(characters, scene);
        }
        if !self.in_water && self.position.y.pixel() >= rules.kill_row {
            self.position.y = Fixed::from_pixels(rules.kill_row);
            self.in_water = true;
        }
        self.velocity = self.velocity.limited_to(rules.speed_cap);
    }

    /// As other projectiles do.
    fn skim(&mut self, characters: &[Bystander], scene: &Scene) -> bool {
        let Some(velocity) = water::skimmed(self.velocity, water::PROJECTILE_SKIM) else {
            return false;
        };
        let surface = Vector::new(self.position.x, Fixed::from_pixels(scene.rules.water_row));
        if touched_at(surface, &apart_from(self.position, characters), scene.land).is_some() {
            return false;
        }
        (self.position, self.velocity) = (surface, velocity);
        true
    }

    /// A contact takes none of its speed, and the rest of the frame still presses it on.
    fn travel(&mut self, characters: &[Bystander], scene: &Scene) {
        let mut time_left = Fixed::ONE;
        for _ in 0..MAX_CONTACTS_PER_FRAME {
            let in_the_way = apart_from(self.position, characters);
            let touched = |place| touched_at(place, &in_the_way, scene.land);
            let contact =
                move_until_contact(&mut self.position, self.velocity, &mut time_left, touched);
            let Some((_, obstacle)) = contact else {
                return;
            };
            self.touched.get_or_insert(obstacle);
        }
    }

    pub fn act(&mut self, characters: &[Bystander], land: &Land, rules: &Rules) -> ArrowFate {
        self.is_astray |= self.has_gone_astray(land);
        let is_lost = (self.position.x.pixel() - land.width() / 2).abs() >= LOST_DISTANCE;
        if is_lost || self.position.y.pixel() >= rules.kill_row {
            return ArrowFate::Vanishes;
        }
        if self.in_water {
            return ArrowFate::FliesOn;
        }
        if let Some(Obstacle::Character(number)) = self.touched {
            return ArrowFate::Hits(number);
        }
        if let Some(number) = self.covered(characters) {
            ArrowFate::Hits(number)
        } else if self.touched.is_some() || land.overlaps(self.outline(), self.position) {
            ArrowFate::Sticks
        } else if land.overlaps(&PIXEL, self.position) {
            ArrowFate::Vanishes
        } else {
            ArrowFate::FliesOn
        }
    }

    fn has_gone_astray(&self, land: &Land) -> bool {
        let Vector { x, y } = self.position;
        let beside_map = x < Fixed::from_pixels(-ASTRAY_BESIDE_MAP)
            || x > Fixed::from_pixels(land.width() + ASTRAY_BESIDE_MAP);
        let goes_straight_up_or_down = self.velocity.x == Fixed::ZERO;
        beside_map || goes_straight_up_or_down && y < Fixed::from_pixels(-ASTRAY_ABOVE_MAP)
    }

    /// The shape that hits, which turns with the flight.
    fn outline(&self) -> &'static Outline {
        turned_arrow(self.velocity)
    }

    /// The first of these characters that the arrow is in.
    fn covered<'a>(&self, characters: impl IntoIterator<Item = &'a Bystander>) -> Option<usize> {
        let outline = self.outline();
        let is_covered =
            |other: &&Bystander| outline.meets(self.position, &CHARACTER, other.position);
        characters.into_iter().find(is_covered).map(|other| other.number)
    }

    /// Hurts and pushes the character that it hits. A shooter is pushed the other way. Returns whether
    /// there was anything to hit.
    pub fn hit(&self, character: &mut Character, is_shooter: bool, rules: &Rules) -> bool {
        if matches!(character.state, State::Dying | State::Drowning) {
            return false;
        }
        let Vector { x, y } = self.velocity;
        let push = Vector::new(x.fraction_of(1, PART_OF_PUSH), y.fraction_of(1, PART_OF_PUSH));
        let velocity = character.velocity;
        character.velocity = if is_shooter { velocity - push } else { velocity + push };
        if character.state == State::Rope {
            lose_hold(character, rules);
        }
        character.enter(State::Blown);
        character.lose_health(DAMAGE * rules.damage_factor);
        true
    }
}

/// Whoever is where the arrow comes from does not stop it.
fn apart_from(start: Vector, characters: &[Bystander]) -> Vec<Bystander> {
    let is_apart = |other: &&Bystander| !PIXEL.meets(start, &CHARACTER, other.position);
    characters.iter().filter(is_apart).copied().collect()
}

fn touched_at(place: Vector, characters: &[Bystander], land: &Land) -> Option<Obstacle> {
    if land.overlaps(&PIXEL, place) {
        return Some(Obstacle::Land);
    }
    let is_touched = |other: &&Bystander| PIXEL.meets(place, &CHARACTER, other.position);
    characters.iter().find(is_touched).map(|other| Obstacle::Character(other.number))
}

#[cfg(test)]
mod tests;
