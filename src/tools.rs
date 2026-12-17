//! Tools that hurt nobody and need a place on the map: jumping to it, and laying a beam there. The player
//! puts the place down before the fire key.
//!
//! Rules: specs/10-weapons.md, "Block T". Picking another character is a matter of the turn, in
//! `game/pick.rs`.

use crate::bodies::Bodies;
use crate::character::{Character, State};
use crate::controls::Weapon;
use crate::fixed::Fixed;
use crate::land::Land;
use crate::rules::Rules;
use crate::unrecorded::free_place_near;
use crate::vector::Vector;

/// Frames from the press until a jump to another place begins, less the one in which it does.
pub(crate) const WAIT_BEFORE_JUMP: i32 = 21;
/// The jump is over when these steps have come to 1.0: in the 101st frame. Halfway, in the 51st, the
/// character changes places.
const JUMP_STEP: Fixed = Fixed::from_units(655);
const HALFWAY: Fixed = Fixed::ratio(1, 2);

/// The shape of a beam, lying at one of its angles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeamPicture {
    width: i32,
    height: i32,
    /// Row by row from the top left.
    solid: Vec<bool>,
}

impl BeamPicture {
    /// `solid` has to hold whole rows of `width` pixels.
    pub fn new(width: i32, solid: Vec<bool>) -> BeamPicture {
        let height = if width == 0 { 0 } else { solid.len() as i32 / width };
        BeamPicture { width, height, solid }
    }

    fn top_at(&self, center: Vector) -> i32 {
        center.y.pixel() - self.height / 2
    }

    /// The columns and rows of its pixels on the map.
    fn pixels(&self, center: Vector) -> impl Iterator<Item = (i32, i32)> + '_ {
        let (left, top) = (center.x.pixel() - self.width / 2, self.top_at(center));
        let solid = self.solid.iter().enumerate().filter(|(_, is_solid)| **is_solid);
        solid.map(move |(index, _)| {
            let index = index as i32;
            (left + index % self.width, top + index / self.width)
        })
    }

    fn fits(&self, center: Vector, bodies: &Bodies, land: &Land, rules: &Rules) -> bool {
        let is_free = |(column, row)| {
            land.is_on_map(column, row)
                && !land.is_solid(column, row)
                && !bodies.cover(Vector::ZERO.offset_pixels(column, row))
        };
        self.top_at(center) + self.height - 1 <= rules.water_row && self.pixels(center).all(is_free)
    }
}

/// Where the point that the player has put down really is. `None` if this weapon has no use for it or it is
/// refused.
pub(crate) fn target_at(
    point: Vector,
    weapon: Weapon,
    land: &Land,
    rules: &Rules,
) -> Option<Vector> {
    match weapon {
        Weapon::JumpTo => {
            free_place_near(point, land).filter(|&place| can_jump_to(place, land, rules))
        }
        Weapon::Beam => Some(point),
        _ => None,
    }
}

fn can_jump_to(place: Vector, land: &Land, rules: &Rules) -> bool {
    place.y.pixel() < rules.kill_row && !land.blocks(place)
}

/// Whether a press of the fire key has any effect as far as the target goes.
pub(crate) fn accepts_target(
    weapon: Weapon,
    character: &Character,
    bodies: &Bodies,
    land: &Land,
    rules: &Rules,
) -> bool {
    let is_good = |is_good: &dyn Fn(Vector) -> bool| character.target.is_some_and(is_good);
    match weapon {
        Weapon::JumpTo => is_good(&|place| can_jump_to(place, land, rules)),
        Weapon::Beam => is_good(&|center| {
            let picture = rules.beam_pictures.get(character.beam_picture);
            is_in_beam_range(character.position, center, rules)
                && picture.is_some_and(|picture| picture.fits(center, bodies, land, rules))
        }),
        _ => true,
    }
}

fn is_in_beam_range(from: Vector, center: Vector, rules: &Rules) -> bool {
    let apart = |one: Fixed, other: Fixed| (one.pixel() - other.pixel()).abs();
    let distance = apart(from.x, center.x) + apart(from.y, center.y);
    rules.beam_range == 0 || distance <= rules.beam_range
}

/// The beam becomes land.
pub(crate) fn lay_beam(character: &mut Character, land: &mut Land, rules: &Rules) {
    let picture = rules.beam_pictures.get(character.beam_picture);
    if let (Some(center), Some(picture)) = (character.target.take(), picture) {
        picture.pixels(center).for_each(|(column, row)| land.fill(column, row));
    }
}

/// The wait before the jump is over. If the place is no longer free, nothing has been used.
pub(crate) fn begin_jump(character: &mut Character, land: &Land, rules: &Rules) {
    if character.target.is_some_and(|place| can_jump_to(place, land, rules)) {
        character.jump_progress = Fixed::ZERO;
        character.enter(State::JumpingTo);
    } else {
        character.target = None;
        character.enter(State::Aiming);
    }
}

/// One frame of the jump.
pub(crate) fn jump_on(character: &mut Character) {
    let was_halfway = character.jump_progress > HALFWAY;
    character.jump_progress += JUMP_STEP;
    if character.jump_progress > HALFWAY && !was_halfway {
        if let Some(place) = character.target.take() {
            character.position = place;
            // The ground of the old place does not hold it here.
            character.resting = false;
        }
    }
    if character.jump_progress >= Fixed::ONE {
        character.stand();
    }
}

#[cfg(test)]
mod tests;
