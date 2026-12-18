//! The digging tools in the world: what they hit, the land that they cut, and the random numbers of the
//! borer.
//!
//! Rules: specs/10-weapons.md, "Block X".

use super::World;
use crate::digger::{self, CutterStep};
use crate::picture::{carve, Cut};

impl World {
    /// The hit comes first, then the cut, and the character follows into the cut.
    pub(super) fn cut(&mut self, number: usize, step: CutterStep) {
        self.strike_close(number, step.hit);
        carve(step.cut, step.spot, &self.rules.cut_pictures, &mut self.land);
        digger::follow_cut(&mut self.bodies.characters[number], step.spot, &self.land);
        self.bodies.regroup(number);
    }

    pub(super) fn bore(&mut self, number: usize) {
        let character = &mut self.bodies.characters[number];
        let bite = digger::bore(character, &mut self.random, self.frame);
        self.bodies.regroup(number);
        if let Some(bite) = bite {
            carve(Cut::Borer, bite.place, &self.rules.cut_pictures, &mut self.land);
            self.strike_close(number, bite.hit);
        }
    }
}
