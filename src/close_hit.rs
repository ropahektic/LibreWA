//! Hits that reach only what is right beside the character, through a box in front of it: the swing, the
//! uppercut and the chop, and later the tools that dig.
//!
//! Rules: specs/10-weapons.md, "Block H".

use crate::angle::Angle;
use crate::character::{Character, State};
use crate::fixed::Fixed;
use crate::rope::keys::lose_hold;
use crate::rules::Rules;
use crate::vector::Vector;

/// From the press, the uppercut leaves the ground in this frame, and the chop hits in that one.
pub(crate) const FRAMES_TO_UPPERCUT: i32 = 19;
const FRAMES_TO_CHOP: i32 = 51;
/// The chop's use ends this many frames after the press: the character is chopping until then, with no
/// after_shot or shot_done.
pub(crate) const FRAMES_OF_CHOP: i32 = 94;
/// What is left of the chop in the frame in which it hits, before that frame counts.
pub(crate) const CHOP_LEFT_AT_HIT: i32 = FRAMES_OF_CHOP - FRAMES_TO_CHOP;

/// One frame of the chop, which the press has started: firing in the frame of the press, then chopping.
/// Returns the hit in its frame.
pub(crate) fn chop_on(character: &mut Character) -> Option<CloseHit> {
    if character.wait_before_shot < FRAMES_OF_CHOP {
        character.enter(State::Chopping);
    }
    if character.wait_before_shot <= 0 {
        character.stand();
        return None;
    }
    character.wait_before_shot -= 1;
    (character.wait_before_shot + 1 == CHOP_LEFT_AT_HIT).then(|| CloseHit::chop(character))
}

/// Six pixels a frame up.
const UPPERCUT_TAKE_OFF: Fixed = Fixed::from_pixels(-6);
/// The uppercut pushes a twelfth of a turn up from level, forward.
const UPPERCUT_PUSH_ANGLE: Angle = Angle::from_units(5461);
/// The chop pushes ten pixels a frame down.
const CHOP_PUSH: Fixed = Fixed::from_pixels(10);

/// Pushes count in tenths of a pixel per frame along their direction.
const PUSH_PARTS: i32 = 10;

/// The swing's aim reaches this high.
pub const SWING_HIGHEST_AIM: i32 = 55705;
pub(crate) const SWING_WAIT_AFTER_SHOT: i32 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage {
    Points(i32),
    /// The larger half of its health is left to whoever is hit, and of 1 nothing.
    HalfOfHealth,
}

/// One hit, as a box round its middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloseHit {
    pub center: Vector,
    /// Half the width and half the height of the box.
    pub reach: Vector,
    pub damage: Damage,
    pub push: Vector,
    /// Whoever it hits gets hurt by its next hard landing, as after a fall (08, "Every kind of hit, and k").
    pub hurts_landing: bool,
}

impl CloseHit {
    /// A box of `across` by `down` whole pixels each way.
    pub(crate) fn new(
        center: Vector,
        across: i32,
        down: i32,
        damage: Damage,
        push: Vector,
    ) -> Self {
        let reach = Vector::new(Fixed::from_pixels(across), Fixed::from_pixels(down));
        CloseHit { center, reach, damage, push, hurts_landing: false }
    }

    fn hurting_landing(self) -> CloseHit {
        CloseHit { hurts_landing: true, ..self }
    }

    /// The swing, along the aim.
    pub fn swing(character: &Character) -> CloseHit {
        let direction = character.aim.direction(character.facing);
        let push = Vector::new(
            direction.sin().fraction_of(125, PUSH_PARTS),
            direction.cos().fraction_of(125, PUSH_PARTS),
        );
        let ahead = Vector::new(character.facing.toward(Fixed::from_pixels(26)), Fixed::ZERO);
        CloseHit::new(character.position + ahead, 26, 30, Damage::Points(30), push)
            .hurting_landing()
    }

    /// One frame of the uppercut while it rises.
    pub fn uppercut(character: &Character) -> CloseHit {
        let push = Vector::new(
            character.facing.toward(UPPERCUT_PUSH_ANGLE.sin().fraction_of(75, PUSH_PARTS)),
            -UPPERCUT_PUSH_ANGLE.cos().fraction_of(75, PUSH_PARTS),
        );
        let ahead = Vector::new(character.facing.toward(Fixed::from_pixels(8)), Fixed::ZERO);
        CloseHit::new(character.position + ahead, 16, 30, Damage::Points(30), push)
            .hurting_landing()
    }

    pub fn chop(character: &Character) -> CloseHit {
        let ahead = Vector::new(character.facing.toward(Fixed::from_pixels(20)), Fixed::ZERO);
        let push = Vector::new(Fixed::ZERO, CHOP_PUSH);
        CloseHit::new(character.position + ahead, 28, 30, Damage::HalfOfHealth, push)
    }

    /// Whether this character is inside the box.
    pub fn reaches(&self, position: Vector) -> bool {
        let Vector { x, y } = position - self.center;
        x.abs() < self.reach.x && y.abs() < self.reach.y
    }

    /// Hurts and pushes this character, if it can be hit and is inside the box. Returns the damage before
    /// the factor.
    pub fn strike(&self, character: &mut Character, rules: &Rules) -> Option<i32> {
        if !can_be_hit(character) || !self.reaches(character.position) {
            return None;
        }
        let damage = match self.damage {
            Damage::Points(points) => points,
            Damage::HalfOfHealth => (character.health / 2).max(1),
        };
        character.velocity = character.velocity + self.push;
        if character.state == State::Rope {
            lose_hold(character, rules);
        }
        character.tumble();
        if self.hurts_landing {
            character.fall_hurt = rules.fall_damage;
        }
        character.lose_health(damage * rules.damage_factor);
        Some(damage)
    }
}

/// Whoever moves is passed over, so that the later frames of the uppercut do not hit again whom the first
/// one sent off.
fn can_be_hit(character: &Character) -> bool {
    let is_out_of_reach =
        matches!(character.state, State::Dying | State::Drowning | State::Thrusting);
    !is_out_of_reach && !character.is_moving()
}

/// The uppercut leaves the ground.
pub(crate) fn take_off(character: &mut Character) {
    character.velocity = Vector::new(Fixed::ZERO, UPPERCUT_TAKE_OFF);
    character.enter(State::Uppercut);
}

/// Where the rising uppercut cuts the land: in its own column, where it will be in the next frame.
pub(crate) fn uppercut_cut_place(character: &Character) -> Vector {
    let Vector { x, y } = character.position;
    Vector::new(x.first_in_pixel(), (y + character.velocity.y).first_in_pixel())
}

#[cfg(test)]
mod tests;
