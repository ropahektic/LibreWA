//! What can be in the way of a moving character: land, and other characters on their feet.
//!
//! Rules: specs/08-bodies-after-the-shot.md.

use crate::land::Land;
use crate::outline::{Outline, BOX, CHARACTER, KEG, PROJECTILE};
use crate::vector::Vector;
use crate::world::Scene;

/// Somebody who stands in the way: a character's number and where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bystander {
    pub number: usize,
    pub position: Vector,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstacle {
    Land,
    Keg,
    /// The box with this place in the scene's list.
    Box(usize),
    /// The character with this number.
    Character(usize),
}

/// Everything that can stop one character on one stretch of its way.
#[derive(Clone, Debug)]
pub struct Obstacles<'a> {
    land: &'a Land,
    bystanders: Vec<Bystander>,
    kegs: Vec<Vector>,
    /// With their places in the scene's list.
    boxes: Vec<(usize, Vector)>,
}

impl<'a> Obstacles<'a> {
    /// For a character that sets off from `start`. Whoever overlaps it there does not count, or the
    /// two would never come apart.
    pub fn from(start: Vector, land: &'a Land, bystanders: &[Bystander]) -> Obstacles<'a> {
        let is_apart = |other: &&Bystander| !CHARACTER.meets(start, &CHARACTER, other.position);
        let bystanders = bystanders.iter().filter(is_apart).copied().collect();
        Obstacles { land, bystanders, kegs: Vec::new(), boxes: Vec::new() }
    }

    /// The same with everything that the character can see.
    pub fn in_scene(start: Vector, scene: &Scene<'a>, bystanders: &[Bystander]) -> Obstacles<'a> {
        let kegs = kegs_apart_from(start, &CHARACTER, scene.kegs);
        let boxes = scene.boxes.iter().copied().enumerate();
        let boxes = boxes.filter(|&(_, lying)| !CHARACTER.meets(start, &BOX, lying)).collect();
        Obstacles { kegs, boxes, ..Obstacles::from(start, scene.land, bystanders) }
    }

    /// Where this character stands in the way, if it does.
    pub fn place_of(&self, number: usize) -> Option<Vector> {
        self.bystanders.iter().find(|other| other.number == number).map(|other| other.position)
    }

    /// Takes a box out of the way that has been picked up.
    pub fn remove_box(&mut self, index: usize) {
        self.boxes.retain(|&(other, _)| other != index);
    }

    /// Takes somebody out of the way who is no longer on its feet.
    pub fn remove(&mut self, number: usize) {
        self.bystanders.retain(|other| other.number != number);
    }

    /// What a character at `place` would touch. Land and kegs come before anybody who stands there too.
    pub fn at(&self, place: Vector) -> Option<Obstacle> {
        if self.land.blocks(place) {
            return Some(Obstacle::Land);
        }
        if self.kegs.iter().any(|&keg| CHARACTER.meets(place, &KEG, keg)) {
            return Some(Obstacle::Keg);
        }
        let touches_box = |&&(_, lying): &&(usize, Vector)| CHARACTER.meets(place, &BOX, lying);
        if let Some(&(index, _)) = self.boxes.iter().find(touches_box) {
            return Some(Obstacle::Box(index));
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

/// Everything that can stop a thrown body or a trap on one stretch of its way: land, characters whatever
/// they do, and kegs.
pub struct Blockers<'a> {
    land: &'a Land,
    characters: Vec<Vector>,
    kegs: Vec<Vector>,
}

impl<'a> Blockers<'a> {
    /// For a body that sets off from `start`. What overlaps it there does not stop it.
    pub fn from(start: Vector, characters: &[Vector], scene: &Scene<'a>) -> Blockers<'a> {
        let is_apart = |&&place: &&Vector| !PROJECTILE.meets(start, &CHARACTER, place);
        Blockers {
            land: scene.land,
            characters: characters.iter().filter(is_apart).copied().collect(),
            kegs: kegs_apart_from(start, &PROJECTILE, scene.kegs),
        }
    }

    pub fn block(&self, place: Vector) -> bool {
        let touches = |outline: &Outline, places: &[Vector]| {
            places.iter().any(|&other| PROJECTILE.meets(place, outline, other))
        };
        self.land.overlaps(&PROJECTILE, place)
            || touches(&CHARACTER, &self.characters)
            || touches(&KEG, &self.kegs)
    }
}

fn kegs_apart_from(start: Vector, outline: &Outline, kegs: &[Vector]) -> Vec<Vector> {
    kegs.iter().filter(|&&keg| !outline.meets(start, &KEG, keg)).copied().collect()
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
