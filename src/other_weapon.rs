//! How a weapon without rules of its own is aimed and used. What its shot does is not known, so
//! nothing leaves it.
//!
//! Rules: specs/05-columns.md, "How an `other` weapon is aimed and used".

use crate::aim::GroundAim;
use crate::character::{Character, State};
use crate::controls::Vertical;
use crate::fixed::Fixed;

/// A held key moves the aim by a wide step once in so many frames.
const FRAMES_PER_WIDE_STEP: i32 = 16;

/// What the up and down keys do to the aim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AimStep {
    /// Nothing at all: they do not even raise the weapon.
    NoAim,
    /// They raise the weapon, and leave the aim as it is.
    Still,
    /// They move it a little in every frame, as with the rope.
    Notch,
    /// They move it by so many units now and then, and it only takes multiples of that.
    Wide(i32),
}

/// So many frames each of the two keys still has to wait before it takes another wide step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AimPauses {
    up: i32,
    down: i32,
}

impl AimPauses {
    /// A frame begins. Whether a key is held does not matter.
    pub fn run_down(&mut self) {
        self.up = (self.up - 1).max(0);
        self.down = (self.down - 1).max(0);
    }

    /// Whether the key may take a step. If so, its next pause begins.
    fn take_step(&mut self, key: Vertical) -> bool {
        let pause = match key {
            Vertical::Up => &mut self.up,
            Vertical::Down => &mut self.down,
        };
        let is_over = *pause == 0;
        if is_over {
            *pause = FRAMES_PER_WIDE_STEP;
        }
        is_over
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OtherWeapon {
    /// Tells weapons apart that are the same in all the rest.
    pub number: usize,
    /// Where it can be aimed. If both are the same, the aim does not move.
    pub lowest_aim: GroundAim,
    pub highest_aim: GroundAim,
    pub aim_step: AimStep,
    /// Holding the fire key charges it. If not, it fires on the press.
    pub is_charged: bool,
    /// Power gained per frame of charging, or all the power of a press.
    pub power: Fixed,
    /// How many rows the character shows the state after the shot. Below 0 nobody knows, which counts
    /// as 0.
    pub rows_after_shot: i32,
    /// It can be used in a jump.
    pub works_in_jump: bool,
    /// Up and down still move the aim while it is in use, until the character is free again.
    pub is_aimed_in_use: bool,
    /// Whoever selects it gets an aim within its range at once, whatever it is doing. Otherwise only
    /// raising the weapon changes the aim.
    pub select_clamps: bool,
}

impl OtherWeapon {
    /// The aim that a select leaves to somebody with this one. It is not rounded: only raising does that.
    pub fn aim_at_select(&self, aim: GroundAim) -> GroundAim {
        if self.select_clamps {
            aim.max(self.lowest_aim).min(self.highest_aim)
        } else {
            aim
        }
    }

    /// What becomes of this aim when the weapon is raised or has been moved.
    pub fn settle(&self, aim: GroundAim) -> GroundAim {
        match self.aim_step {
            AimStep::NoAim | AimStep::Still => aim,
            AimStep::Notch => aim.settled_within(self.lowest_aim, self.highest_aim),
            AimStep::Wide(step) => aim.on_nearest(step).max(self.lowest_aim).min(self.highest_aim),
        }
    }

    /// A frame with up or down held, for somebody who may aim.
    pub fn move_aim(&self, character: &mut Character, key: Vertical) {
        let is_using_it = character.state.is_using_weapon();
        if is_using_it && !self.is_aimed_in_use {
            return;
        }
        let is_raised = character.state == State::Aiming || is_using_it;
        let units = match self.aim_step {
            AimStep::NoAim => return,
            AimStep::Still => 0,
            AimStep::Notch => {
                if !is_raised {
                    character.aim = self.settle(character.aim);
                }
                GroundAim::NOTCH
            }
            // Settling first would lead elsewhere: a wide step starts from the aim as it was.
            AimStep::Wide(step) => {
                if !character.aim_pauses.take_step(key) {
                    // A key that waits still raises the weapon.
                    if !is_raised {
                        character.raise_described(self);
                    }
                    return;
                }
                step
            }
        };
        if !is_raised {
            character.enter(State::Aiming);
        }
        character.aim = self.settle(character.aim.moved(key, units));
    }
}

#[cfg(test)]
mod tests;
