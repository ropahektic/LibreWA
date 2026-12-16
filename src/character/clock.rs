//! The clocks that time a crouch, a landing and getting up.
//!
//! Rules: specs/03-standing-walking-jumping.md, "Clocks"; those after a weapon in 08.

use crate::fixed::Fixed;

/// What a running clock measures, and so how fast it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockKind {
    Crouch,
    LandShort,
    LandLong,
    /// A landing that nothing in milestones 1 and 2 starts. A run may begin inside it.
    LandGentle,
    GetUp,
    GetUpLong,
    GetUpHard,
    /// Runs in the jump after a weapon was used in the air, for as long as it takes. Nothing starts
    /// it yet, but a run may begin inside it.
    JumpAfterFire,
    /// The landing from such a jump.
    LandAfterFire,
}

/// Measures how far a crouch, landing or getting-up has come: from 0.0 to 1.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    pub kind: ClockKind,
    pub elapsed: Fixed,
}

impl Clock {
    pub fn start(kind: ClockKind) -> Clock {
        Clock { kind, elapsed: Fixed::ZERO }
    }

    pub fn advance(&mut self) {
        self.elapsed += self.kind.step();
    }

    pub fn is_finished(self) -> bool {
        self.elapsed >= Fixed::ONE
    }
}

impl ClockKind {
    /// How much the clock grows per frame. So many whole steps fall just short of 1.0: the clock is
    /// finished one step later.
    fn step(self) -> Fixed {
        // Its quotients, rounded down, are all the clock steps that specs 03 and 08 list.
        const BELOW_ONE: i32 = 65500;
        Fixed::from_units(BELOW_ONE / self.steps_before_last())
    }

    fn steps_before_last(self) -> i32 {
        match self {
            ClockKind::LandShort | ClockKind::LandGentle => 12,
            ClockKind::LandLong | ClockKind::LandAfterFire => 18,
            ClockKind::Crouch => 20,
            ClockKind::JumpAfterFire => 22,
            ClockKind::GetUp => 44,
            ClockKind::GetUpLong => 72,
            ClockKind::GetUpHard => 98,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clocks_run_as_fast_as_the_spec_says() {
        use ClockKind::*;
        let kinds = [Crouch, LandShort, LandLong, LandGentle, GetUp, GetUpLong, GetUpHard];
        let steps = kinds.map(|kind| kind.step().units());
        assert_eq!(steps, [3275, 5458, 3638, 5458, 1488, 909, 668]);
        assert_eq!([JumpAfterFire, LandAfterFire].map(|kind| kind.step().units()), [2977, 3638]);
    }
}
