//! Boxes that lie on the land until the player picks them up, by coming near or by touching one in flight.
//! What they give is the game's affair; here only which box is taken, when, and what it holds.
//!
//! Rules: specs/10-weapons.md, "Block C".

use crate::character::{Character, State};
use crate::fixed::Fixed;
use crate::random::Random;
use crate::vector::Vector;

/// Nearer than this both ways, the player takes a box.
const NEAR: Fixed = Fixed::from_pixels(32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupplyBox {
    /// Its number among all boxes, which stays when others are taken.
    pub number: usize,
    /// On a whole pixel.
    pub position: Vector,
    /// What it holds, by its place in the settings' list, if that is already known.
    pub holds: Option<usize>,
}

/// A box taken in the latest frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pickup {
    pub number: usize,
    pub by: usize,
    pub holds: Option<usize>,
}

/// Only the player picks up boxes, and only while it is in control of itself.
pub fn picks_up(character: &Character, has_turn: bool) -> bool {
    use State::*;
    let is_knocked = matches!(
        character.state,
        Sliding | Tumbling | Blown | Skimmed | GettingUp | Dying | Drowning
    );
    has_turn && !is_knocked
}

impl SupplyBox {
    pub fn is_near(&self, position: Vector) -> bool {
        let Vector { x, y } = self.position - position;
        x.abs() < NEAR && y.abs() < NEAR
    }

    /// What it turns out to hold when it is taken. A box whose contents are left to chance draws them from
    /// the weights of the settings, if there are any.
    pub fn open(&self, weights: &[i32], random: &mut Random, frame: i32) -> Option<usize> {
        if self.holds.is_some() || weights.is_empty() {
            return self.holds;
        }
        Some(chosen_by_weight(weights, random.draw(frame)))
    }
}

/// The first thing whose share of the weights, counted from the start of the list, passes the draw.
pub fn chosen_by_weight(weights: &[i32], drawn: u32) -> usize {
    let point = i64::from(drawn / 256 % 65536);
    let sum: i64 = weights.iter().map(|&weight| i64::from(weight)).sum();
    let mut running = 0;
    for (index, &weight) in weights.iter().enumerate() {
        running += i64::from(weight);
        if sum > 0 && running * 65536 / sum > point {
            return index;
        }
    }
    weights.len() - 1
}

#[cfg(test)]
mod tests;
