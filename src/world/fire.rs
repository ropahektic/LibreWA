//! Flames and the planes of strikes in the world: when they take their steps, and what they do to the rest.
//!
//! Rules: specs/10-weapons.md, "Block F".

use super::{stirred, World};
use crate::character::State;
use crate::flame::{Flame, FlameStart};
use crate::unrecorded::cries_out;

/// What a cry of pain draws.
const DRAWS_OF_CRY: i32 = 1;

impl World {
    /// Every flame takes its step, in the order in which they began to burn. Those that they set going take
    /// theirs in the same frame. The world waits for flames that move.
    pub(super) fn burn(&mut self) {
        self.burnt.clear();
        let mut index = 0;
        while index < self.flames.len() {
            self.step_flame(index);
            index += 1;
        }
        self.flames.retain(|flame| !flame.is_out);
        if self.flames.iter().any(|flame| flame.moving) {
            self.unrest = stirred(self.unrest);
        }
    }

    fn step_flame(&mut self, index: usize) {
        let frame = self.frame;
        let flame = &mut self.flames[index];
        if flame.is_out {
            return;
        }
        let has_moved = flame.fall(&self.land, &self.rules, &mut self.random, frame);
        flame.cool_off();
        if flame.can_touch(frame) {
            self.touch_somebody(index);
        }
        let children = self.flames[index].spread(&self.land, &mut self.random, frame);
        for child in children {
            self.light(child, Some(index));
        }
        let flame = &mut self.flames[index];
        flame.die_down(has_moved);
        if flame.is_gone(&self.rules) {
            flame.is_out = true;
            return;
        }
        flame.finish_step(&mut self.land, &mut self.random, frame);
    }

    /// The first character in the movement order that the flame reaches is touched. Nobody is hurt by two
    /// flames in one frame, but the second still waits as after a touch.
    fn touch_somebody(&mut self, index: usize) {
        let flame = self.flames[index].clone();
        let characters = &self.bodies.characters;
        let reached = |&number: &usize| flame.reaches(characters[number].position);
        let Some(number) = self.bodies.moving_characters().find(reached) else {
            return;
        };
        if !self.burnt.contains(&number) {
            self.burnt.push(number);
            let character = &mut self.bodies.characters[number];
            if !matches!(character.state, State::Dying | State::Drowning) {
                flame.touch(character, &self.rules);
                self.cry_out(number);
            }
            self.note_losses(number);
            self.bodies.regroup(number);
        }
        self.flames[index].after_touch(&mut self.random, self.frame, &self.rules.fire);
    }

    fn cry_out(&mut self, number: usize) {
        let last_cry = self.hurt_sounds.iter().find(|(who, _)| *who == number).map(|&(_, at)| at);
        if !cries_out(last_cry, self.frame) {
            return;
        }
        self.random.skip(DRAWS_OF_CRY, self.frame);
        self.hurt_sounds.retain(|(who, _)| *who != number);
        self.hurt_sounds.push((number, self.frame));
    }

    /// A flame begins to burn. Where too many already do, the oldest goes out to make room; if that is the
    /// one that sets this one going, it goes out at the end of its own step, and no longer takes up room.
    pub(super) fn light(&mut self, start: FlameStart, maker: Option<usize>) {
        let takes_room = |flame: &Flame| !flame.is_out && !flame.goes_out_after_step;
        let burning = self.flames.iter().filter(|flame| takes_room(flame)).count();
        if burning >= self.rules.fire.cap {
            if let Some(oldest) = self.flames.iter().position(takes_room) {
                let oldest_flame = &mut self.flames[oldest];
                if Some(oldest) == maker {
                    oldest_flame.goes_out_after_step = true;
                } else {
                    oldest_flame.is_out = true;
                }
            }
        }
        let flame = Flame::new(start, &mut self.random, self.frame);
        self.flames.push(flame);
    }

    /// Every plane flies on, and lets its drops fall. The world waits for those still on their way.
    pub(super) fn fly_planes(&mut self) {
        let frame = self.frame;
        let drops: Vec<_> = self.planes.iter_mut().filter_map(|plane| plane.fly(frame)).collect();
        drops.into_iter().for_each(|drop| self.bodies.add_projectile(drop));
        self.planes.retain(|plane| !plane.is_done());
        if !self.planes.is_empty() {
            self.unrest = stirred(self.unrest);
        }
    }

    /// The end of a turn wears down the flames that last.
    pub fn end_turn_for_fire(&mut self) {
        let rules = self.rules.fire;
        self.flames.iter_mut().for_each(|flame| flame.tire(&rules));
    }
}
