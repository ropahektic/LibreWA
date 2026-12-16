//! What the player asks for in a frame, and what the keys that act at once do.
//!
//! Rules: specs/03-standing-walking-jumping.md.

use crate::bazooka::{press_trigger, release_trigger};
use crate::character::{Character, Facing, JumpKind, State};
use crate::projectile::Projectile;
use crate::rope::keys::let_go;
use crate::rope::shot::fire;
use crate::rules::Rules;

/// The input events of one character in one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub face_left: bool,
    pub face_right: bool,
    /// Walk and crouch without turning round this frame.
    pub no_turn: bool,
    pub fire: bool,
    /// The fire key went up.
    pub fire_release: bool,
    /// How often the jump key was pressed. Twice is not the same as once.
    pub jumps: u32,
    pub back_jumps: u32,
}

impl Controls {
    /// No key is touched.
    pub const NONE: Controls = Controls {
        left: false,
        right: false,
        up: false,
        down: false,
        face_left: false,
        face_right: false,
        no_turn: false,
        fire: false,
        fire_release: false,
        jumps: 0,
        back_jumps: 0,
    };

    /// The direction held. Holding both is like holding neither.
    pub fn direction(&self) -> Option<Facing> {
        match (self.left, self.right) {
            (true, false) => Some(Facing::Left),
            (false, true) => Some(Facing::Right),
            _ => None,
        }
    }

    /// The same for up and down.
    pub fn vertical(&self) -> Option<Vertical> {
        match (self.up, self.down) {
            (true, false) => Some(Vertical::Up),
            (false, true) => Some(Vertical::Down),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vertical {
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weapon {
    #[default]
    None,
    Rope,
    Bazooka,
    /// The one that can be used in a jump. Only what that does to the jump is known so far.
    JumpWeapon,
    Other,
}

/// What the game around the character allows it to do right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Situation {
    pub has_turn: bool,
    pub turn_paused: bool,
    pub weapon: Weapon,
    /// The selected weapon is one that a character with nothing to do holds up.
    pub weapon_raised_when_idle: bool,
    pub weapons_enabled: bool,
    /// Set when the rope is not simulated but somebody else says whether a shot is flying, as
    /// recorded runs without rope data do. The fire key then does nothing to the rope.
    pub recorded_shot: Option<bool>,
    /// The character may turn but not walk or jump.
    pub input_locked: bool,
    /// The turn is paused when this frame ends.
    pub turn_pauses: bool,
    /// This character is the next to die, and begins to when it acts in this frame.
    pub starts_dying: bool,
    /// The turn is over when this frame ends.
    pub turn_ends: bool,
}

/// Everything one character is told for one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Orders {
    pub controls: Controls,
    pub situation: Situation,
}

/// Applies the events that act at once: facing, the jump keys and the fire key. Held direction keys
/// have their effect later in the frame, in [`crate::behaviour`].
///
/// Returns the projectile that the fire key sent off, if it did.
pub fn obey(character: &mut Character, orders: &Orders, rules: &Rules) -> Option<Projectile> {
    let Orders { controls, situation } = orders;
    if gives_something_to_do(controls, situation) {
        character.idle_frames = 0;
    }
    if controls.face_left {
        character.facing = Facing::Left;
    }
    if controls.face_right {
        character.facing = Facing::Right;
    }
    // A locked character can still let go of the rope.
    if character.state == State::Rope {
        if controls.jumps > 0 {
            let_go(character, rules);
        }
    } else if !situation.input_locked {
        for _ in 0..controls.jumps {
            press_jump(character, controls);
        }
        for _ in 0..controls.back_jumps {
            press_back_jump(character, controls);
        }
    }
    if controls.fire && situation.recorded_shot.is_none() {
        fire(character, orders, rules);
    }
    if controls.fire && situation.weapon == Weapon::JumpWeapon && character.state == State::Jumping
    {
        character.use_weapon_in_jump();
    }
    let projectile = controls.fire.then(|| press_trigger(character, controls, situation));
    if controls.fire_release {
        release_trigger(character);
    }
    projectile.flatten()
}

fn gives_something_to_do(controls: &Controls, situation: &Situation) -> bool {
    let moves = controls.left || controls.right || controls.jumps > 0 || controls.back_jumps > 0;
    let aims = situation.weapons_enabled && (controls.up || controls.down);
    moves || aims || controls.fire || controls.face_left || controls.face_right
}

/// Jump is a forward jump; pressed again during the crouch, it becomes a jump backward.
fn press_jump(character: &mut Character, controls: &Controls) {
    if character.state.is_idle() {
        prepare_jump(character, JumpKind::Forward, controls);
    } else if character.state == State::Crouch {
        character.jump_kind = JumpKind::Back;
    }
}

/// Back jump is a hop straight up; pressed again during the crouch, it becomes the second back jump.
fn press_back_jump(character: &mut Character, controls: &Controls) {
    if character.state.is_idle() {
        prepare_jump(character, JumpKind::Hop, controls);
    } else if character.state == State::Crouch && character.jump_kind == JumpKind::Hop {
        character.double_back_jump = true;
    }
}

fn prepare_jump(character: &mut Character, kind: JumpKind, controls: &Controls) {
    character.jump_kind = kind;
    character.double_back_jump = false;
    character.crouch();
    if let (Some(direction), false) = (controls.direction(), controls.no_turn) {
        character.facing = direction;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Clock, ClockKind};
    use crate::vector::Vector;

    const JUMP: Controls = Controls { jumps: 1, ..NOTHING };
    const BACK_JUMP: Controls = Controls { back_jumps: 1, ..NOTHING };
    const NOTHING: Controls = Controls::NONE;

    fn press(character: &mut Character, controls: Controls) {
        obey(character, &Orders { controls, situation: Situation::default() }, &Rules::default());
    }

    fn jump_after(presses: &[Controls]) -> (JumpKind, bool) {
        let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
        for &controls in presses {
            press(&mut character, controls);
        }
        assert_eq!(character.state, State::Crouch);
        (character.jump_kind, character.double_back_jump)
    }

    #[test]
    fn the_jump_keys_combine_into_four_jumps() {
        assert_eq!(jump_after(&[JUMP]), (JumpKind::Forward, false));
        assert_eq!(jump_after(&[JUMP, JUMP]), (JumpKind::Back, false));
        assert_eq!(jump_after(&[BACK_JUMP]), (JumpKind::Hop, false));
        assert_eq!(jump_after(&[BACK_JUMP, BACK_JUMP]), (JumpKind::Hop, true));
        assert_eq!(jump_after(&[BACK_JUMP, JUMP]), (JumpKind::Back, false));
        assert_eq!(jump_after(&[JUMP, BACK_JUMP]), (JumpKind::Forward, false));
    }

    #[test]
    fn a_crouch_turns_to_the_held_direction() {
        let facing_after = |controls| {
            let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
            press(&mut character, controls);
            character.facing
        };
        assert_eq!(facing_after(Controls { left: true, ..JUMP }), Facing::Left);
        assert_eq!(facing_after(Controls { left: true, right: true, ..JUMP }), Facing::Right);
        assert_eq!(facing_after(Controls { left: true, no_turn: true, ..JUMP }), Facing::Right);
    }

    #[test]
    fn only_a_jumper_with_the_right_weapon_uses_it_in_the_air() {
        let fire = Controls { fire: true, ..NOTHING };
        let after_fire = |state, weapon| {
            let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
            character.state = state;
            let situation = Situation { weapon, weapons_enabled: true, ..Situation::default() };
            obey(&mut character, &Orders { controls: fire, situation }, &Rules::default());
            (character.state, character.clock)
        };
        let started = Some(Clock::start(ClockKind::JumpAfterFire));
        assert_eq!(after_fire(State::Jumping, Weapon::JumpWeapon), (State::Jumping, started));
        for weapon in [Weapon::None, Weapon::Rope, Weapon::Bazooka, Weapon::Other] {
            assert_eq!(after_fire(State::Jumping, weapon), (State::Jumping, None));
        }
        for state in [State::Standing, State::Falling, State::Tumbling, State::RopeFall] {
            assert_eq!(after_fire(state, Weapon::JumpWeapon), (state, None));
        }
    }

    #[test]
    fn locked_input_ignores_the_jump_keys() {
        let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
        let situation = Situation { input_locked: true, ..Situation::default() };
        obey(&mut character, &Orders { controls: JUMP, situation }, &Rules::default());
        assert_eq!(character.state, State::Standing);
    }
}
