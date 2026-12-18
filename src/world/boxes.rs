//! Boxes and clouds in the world: who takes a box and when, what it holds, and whom a cloud makes sick.
//!
//! Rules: specs/10-weapons.md, "Block C".

use super::World;
use crate::boxes::{self, Pickup};
use crate::cloud::Cloud;
use crate::vector::Vector;

impl World {
    pub(super) fn box_positions(&self) -> Vec<Vector> {
        self.boxes.iter().map(|lying| lying.position).collect()
    }

    /// The boxes that a character touched in its flight, by their places in the list of the frame.
    pub(super) fn take_boxes(&mut self, number: usize, touched: &[usize]) {
        let numbers: Vec<usize> = touched.iter().map(|&index| self.boxes[index].number).collect();
        for box_number in numbers {
            self.take_box(number, box_number);
        }
    }

    /// After the move of its behaviour step, the player takes every box near enough.
    pub(super) fn take_near_boxes(&mut self, number: usize, has_turn: bool) {
        let character = &self.bodies.characters[number];
        if !boxes::picks_up(character, has_turn) {
            return;
        }
        let near = self.boxes.iter().filter(|lying| lying.is_near(character.position));
        let numbers: Vec<usize> = near.map(|lying| lying.number).collect();
        for box_number in numbers {
            self.take_box(number, box_number);
        }
    }

    /// The box is gone at once, and opened.
    fn take_box(&mut self, by: usize, number: usize) {
        let Some(index) = self.boxes.iter().position(|lying| lying.number == number) else {
            return;
        };
        let taken = self.boxes.remove(index);
        let holds = taken.open(&self.rules.box_weights, &mut self.random, self.frame);
        self.pickups.push(Pickup { number, by, holds });
    }

    /// Clouds drift one after the other, and in some frames make sick whoever they reach.
    pub(super) fn run_clouds(&mut self) {
        let wind = self.rules.wind;
        let rise_first = self.rules.clouds.rise_first;
        for cloud in &mut self.clouds {
            cloud.drift(wind, rise_first, &mut self.random, self.frame);
        }
        self.clouds.retain(|cloud| !cloud.is_gone());
        if !Cloud::sickens_in(self.frame) {
            return;
        }
        for index in 0..self.clouds.len() {
            self.make_sick(self.clouds[index]);
        }
    }

    /// Whoever was well draws once on falling sick.
    fn make_sick(&mut self, cloud: Cloud) {
        let dose = self.rules.clouds.dose;
        for number in self.bodies.acting() {
            let character = &mut self.bodies.characters[number];
            if !cloud.reaches(character.position) {
                continue;
            }
            if character.sick_dose == 0 {
                self.random.skip(1, self.frame);
            }
            character.sick_dose = dose;
        }
    }
}
