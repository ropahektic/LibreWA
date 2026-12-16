//! What can be in the way of a moving character: land, and other characters on their feet.
//!
//! Rules: specs/08-bodies-after-the-shot.md.

use crate::land::Land;
use crate::outline::CHARACTER;
use crate::vector::Vector;

/// Somebody who stands in the way: a character's number and where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bystander {
    pub number: usize,
    pub position: Vector,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstacle {
    Land,
    /// The character with this number.
    Character(usize),
}

/// Everything that can stop one character on one stretch of its way.
#[derive(Clone, Debug)]
pub struct Obstacles<'a> {
    land: &'a Land,
    bystanders: Vec<Bystander>,
}

impl<'a> Obstacles<'a> {
    /// For a character that sets off from `start`. Whoever overlaps it there does not count, or the
    /// two would never come apart.
    pub fn from(start: Vector, land: &'a Land, bystanders: &[Bystander]) -> Obstacles<'a> {
        let is_apart = |other: &&Bystander| !CHARACTER.meets(start, &CHARACTER, other.position);
        Obstacles { land, bystanders: bystanders.iter().filter(is_apart).copied().collect() }
    }

    /// Where this character stands in the way, if it does.
    pub fn place_of(&self, number: usize) -> Option<Vector> {
        self.bystanders.iter().find(|other| other.number == number).map(|other| other.position)
    }

    /// Takes somebody out of the way who is no longer on its feet.
    pub fn remove(&mut self, number: usize) {
        self.bystanders.retain(|other| other.number != number);
    }

    /// What a character at `place` would touch. Land comes before anybody who stands there too.
    pub fn at(&self, place: Vector) -> Option<Obstacle> {
        if self.land.blocks(place) {
            return Some(Obstacle::Land);
        }
        let touched = |other: &&Bystander| CHARACTER.meets(place, &CHARACTER, other.position);
        self.bystanders.iter().find(touched).map(|other| Obstacle::Character(other.number))
    }

    pub fn block(&self, place: Vector) -> bool {
        self.at(place).is_some()
    }

    /// Whether a character at `place` has something to stand on directly under it.
    pub fn support(&self, place: Vector) -> bool {
        self.block(place.offset_pixels(0, 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::tests::flat_floor;

    fn at(column: i32, row: i32) -> Vector {
        Vector::ZERO.offset_pixels(column, row)
    }

    #[test]
    fn characters_touch_where_their_outlines_share_a_pixel() {
        let land = flat_floor();
        let obstacles = Obstacles::from(
            at(100, 100),
            &land,
            &[Bystander { number: 3, position: at(200, 170) }],
        );
        // At their widest, both reach 4 pixels to the side; 16 rows make a character.
        assert_eq!(obstacles.at(at(192, 170)), Some(Obstacle::Character(3)));
        assert_eq!(obstacles.at(at(191, 170)), None);
        assert_eq!(obstacles.at(at(200, 155)), Some(Obstacle::Character(3)));
        assert_eq!(obstacles.at(at(200, 154)), None);
        assert!(obstacles.support(at(200, 154)));
        assert_eq!(obstacles.at(at(200, 171)), Some(Obstacle::Land));
    }

    #[test]
    fn a_character_does_not_get_stuck_in_another() {
        let land = flat_floor();
        let others = [195, 209]
            .map(|column| Bystander { number: column as usize, position: at(column, 170) });
        let obstacles = Obstacles::from(at(200, 170), &land, &others);
        assert_eq!(obstacles.at(at(196, 170)), None);
        assert_eq!(obstacles.at(at(201, 170)), Some(Obstacle::Character(209)));
    }
}
