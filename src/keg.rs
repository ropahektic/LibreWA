//! Kegs: they lie on the land, stand in everybody's way, and go off when a blast reaches them. They leave
//! flames.
//!
//! Rules: specs/10-weapons.md, "Kegs" and "Flames".

use crate::blast::{Blast, LaidFate};
use crate::flame::{self, FlameStart};
use crate::rules::Rules;
use crate::unrecorded::KEG_WATER_DAMPING;
use crate::vector::Vector;
use crate::water;

const DAMAGE: i32 = 50;
const STRENGTH: i32 = 100;
/// The pixels a frame that its flames fly off at, across and down alike.
const FLAME_SPEED: i32 = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keg {
    pub position: Vector,
    /// Pixels per frame. Only the water moves a keg so far.
    pub velocity: Vector,
    pub in_water: bool,
    /// A blast has reached it, and it goes off the next time it acts.
    pub is_set_off: bool,
    pub place_in_order: i32,
}

impl Keg {
    pub fn lying_at(position: Vector) -> Keg {
        Keg {
            position,
            velocity: Vector::ZERO,
            in_water: false,
            is_set_off: false,
            place_in_order: 0,
        }
    }

    /// Whether others have to wait for it.
    pub fn is_active(&self) -> bool {
        self.in_water || self.is_set_off
    }

    pub fn fly(&mut self, rules: &Rules) {
        self.in_water |= self.position.y.pixel() > rules.water_row;
        if self.in_water {
            self.velocity = water::sunk(self.velocity, KEG_WATER_DAMPING);
            self.position = self.position.saturating_add(self.velocity);
        }
    }

    pub fn act(&self, rules: &Rules) -> LaidFate {
        if self.position.y.pixel() >= rules.kill_row {
            LaidFate::Sinks
        } else if self.is_set_off && !self.in_water {
            let Keg { position: center, .. } = *self;
            LaidFate::GoesOff(Blast { center, damage: DAMAGE, strength: STRENGTH, factor: 1 })
        } else {
            LaidFate::Stays
        }
    }

    /// What it leaves burning after its blast: four flames that fly off along the diagonals, the upper
    /// two first.
    pub fn flames(&self) -> [FlameStart; 4] {
        [(-1, -1), (1, -1), (-1, 1), (1, 1)].map(|(right, down)| {
            let velocity = Vector::ZERO.offset_pixels(right * FLAME_SPEED, down * FLAME_SPEED);
            FlameStart::new(flame::OF_KEG, self.position, velocity)
        })
    }
}
