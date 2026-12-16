//! Taking off at the end of a crouch.
//!
//! Rules: specs/03-standing-walking-jumping.md.

use crate::angle::Angle;
use crate::character::{Character, JumpKind, State};
use crate::fixed::Fixed;
use crate::vector::Vector;

/// The speed of every jump, 4.5 pixels per frame (294912); only its direction differs, and the
/// second back jump stretches it.
const LAUNCH_SPEED: Fixed = Fixed::PIXEL.fraction_of(9, 2);

/// Launch angles above the horizon: 10922 and 14563.
const FORWARD_ANGLE: Angle = Angle::from_degrees(60);
const BACK_ANGLE: Angle = Angle::from_degrees(80);
/// The second back jump goes up at a little over 86 degrees: 15728.
const DOUBLE_BACK_JUMP_ANGLE: Angle = Angle::of_turn(24, 100);
const HOP_ANGLE: Angle = Angle::QUARTER_TURN;

/// Adds the jump's speed and starts the flight. The character first moves in the next frame.
pub fn take_off(character: &mut Character) {
    character.velocity = character.velocity + launch_velocity(character);
    character.enter(State::Jumping);
}

fn launch_velocity(character: &Character) -> Vector {
    let forward = |angle| {
        let (across, up) = launch(angle);
        Vector::new(character.facing.toward(across), -up)
    };
    let backward = |angle| {
        let Vector { x, y } = forward(angle);
        Vector::new(-x, y)
    };
    match character.jump_kind {
        JumpKind::Forward => forward(FORWARD_ANGLE),
        JumpKind::Back => backward(BACK_ANGLE),
        JumpKind::Hop if character.double_back_jump => {
            let Vector { x, y } = backward(DOUBLE_BACK_JUMP_ANGLE);
            Vector::new(x.fraction_of(3, 2), y.fraction_of(4, 3))
        }
        JumpKind::Hop => forward(HOP_ANGLE),
    }
}

/// The horizontal and the upward part of a launch.
fn launch(angle: Angle) -> (Fixed, Fixed) {
    (LAUNCH_SPEED.scaled_by(angle.cos()), LAUNCH_SPEED.scaled_by(angle.sin()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Facing;

    fn launch_of(jump_kind: JumpKind, double_back_jump: bool, facing: Facing) -> (i32, i32) {
        let mut jumper = Character::standing_at(Vector::ZERO, facing);
        jumper.jump_kind = jump_kind;
        jumper.double_back_jump = double_back_jump;
        take_off(&mut jumper);
        assert_eq!(jumper.state, State::Jumping);
        (jumper.velocity.x.units(), jumper.velocity.y.units())
    }

    #[test]
    fn each_jump_has_its_launch_speed() {
        use {Facing::*, JumpKind::*};
        assert_eq!(launch_of(Forward, false, Right), (147465, -255384));
        assert_eq!(launch_of(Forward, false, Left), (-147465, -255384));
        assert_eq!(launch_of(Back, false, Right), (-51223, -290425));
        assert_eq!(launch_of(Hop, true, Right), (-27796, -392429));
        assert_eq!(launch_of(Hop, true, Left), (27796, -392429));
        assert_eq!(launch_of(Hop, false, Right), (0, -294912));
    }
}
