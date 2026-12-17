//! Kegs: they lie on the land, stand in everybody's way, and go off when a blast reaches them. The flames
//! that they leave are not there yet.
//!
//! Rules: specs/10-weapons.md, "Kegs".

use crate::blast::{Blast, LaidFate};
use crate::rules::Rules;
use crate::unrecorded::KEG_WATER_DAMPING;
use crate::vector::Vector;
use crate::water;

const DAMAGE: i32 = 50;
const STRENGTH: i32 = 100;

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
}
