//! Clouds that drift up with the wind and grow until they are gone, and make sick whoever is inside them.
//!
//! Rules: specs/10-weapons.md, "Block C", "Sickness".

use crate::fixed::Fixed;
use crate::random::Random;
use crate::vector::Vector;

/// Each frame a cloud rises by this much more, then loses part of its speed.
const LIFT: Fixed = Fixed::from_units(9830);
const KEEP: Fixed = Fixed::from_units(62259);
/// A cloud is gone when its age gets to 1.0.
const LIFETIME: i32 = 65536;
/// Its age rate is a 200th of a draw, and at least this.
const LEAST_RATE: i32 = 983;
const RATE_PARTS: i32 = 200;
/// It makes sick in every 11th frame, within a reach that grows with age.
const SICKENING_FRAMES: i32 = 11;
const LEAST_REACH: i32 = 13;
const GROWTH: i32 = 22;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cloud {
    pub position: Vector,
    pub velocity: Vector,
    /// From 0 to 65536.
    pub age: i32,
    pub rate: i32,
}

/// The settings of clouds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloudRules {
    /// The lift comes before the move up, not after it.
    pub rise_first: bool,
    /// What a cloud takes from the sick in each sickness step.
    pub dose: i32,
}

impl Default for CloudRules {
    fn default() -> CloudRules {
        CloudRules { rise_first: true, dose: 5 }
    }
}

impl Cloud {
    /// A new cloud draws how fast it ages.
    pub fn new(position: Vector, velocity: Vector, random: &mut Random, frame: i32) -> Cloud {
        let rate = (random.draw(frame) % 65536) as i32 / RATE_PARTS + LEAST_RATE;
        Cloud { position, velocity, age: 0, rate }
    }

    /// One frame: it moves, rises, is stirred by chance and the wind, slows down and ages.
    pub fn drift(&mut self, wind: Fixed, rise_first: bool, random: &mut Random, frame: i32) {
        self.position.x += self.velocity.x;
        if rise_first {
            self.velocity.y -= LIFT;
            self.position.y += self.velocity.y;
        } else {
            self.position.y += self.velocity.y;
            self.velocity.y -= LIFT;
        }
        let stir = |drawn: u32, extra: i32| ((drawn % 65536) as i32 - 32768 + extra) / 2;
        let across = stir(random.draw(frame), wind.units());
        let up = stir(random.draw(frame), 0);
        self.velocity.x += Fixed::from_units(across);
        self.velocity.y += Fixed::from_units(up);
        self.velocity.x = self.velocity.x.scaled_by(KEEP);
        self.age += self.rate;
        self.velocity.y = self.velocity.y.scaled_by(KEEP);
    }

    pub fn is_gone(&self) -> bool {
        self.age >= LIFETIME
    }

    /// Whether it makes sick in this frame.
    pub fn sickens_in(frame: i32) -> bool {
        frame % SICKENING_FRAMES == 0
    }

    /// How far it reaches, in whole pixels across and down together.
    pub fn reach(&self) -> i32 {
        GROWTH * self.age / LIFETIME + LEAST_REACH
    }

    /// Whether somebody at `position` is inside it, counted in whole pixels.
    pub fn reaches(&self, position: Vector) -> bool {
        let reach = self.reach();
        let across = (position.x.pixel() - self.position.x.pixel()).abs();
        let down = (position.y.pixel() - self.position.y.pixel()).abs();
        across + down <= reach
    }
}

#[cfg(test)]
mod tests;
