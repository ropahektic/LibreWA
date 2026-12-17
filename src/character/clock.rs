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
    /// How much the clock grows per frame: the tables of the two specs.
    fn step(self) -> Fixed {
        Fixed::from_units(match self {
            ClockKind::Crouch => 3275,
            ClockKind::LandShort | ClockKind::LandGentle => 5458,
            ClockKind::LandLong => 3638,
            ClockKind::GetUp => 1488,
            ClockKind::GetUpLong => 909,
            ClockKind::GetUpHard => 668,
            ClockKind::JumpAfterFire => 2977,
            ClockKind::LandAfterFire => 3638,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The spec counts the rows that show a state. A crouch begins before the clock's step of its first
    /// frame, like a landing, and the row of the frame in which the clock ends shows the next state. Only
    /// getting up after a slide begins after that step, and so shows one row more.
    #[test]
    fn every_clock_ends_after_as_many_frames_as_its_rows_in_the_spec_say() {
        use ClockKind::*;
        let frames = |kind| {
            let mut clock = Clock::start(kind);
            let mut frames = 0;
            while !clock.is_finished() {
                clock.advance();
                frames += 1;
            }
            frames
        };
        assert_eq!([Crouch, LandShort, LandGentle].map(frames), [20 + 1, 12 + 1, 12 + 1]);
        assert_eq!([LandLong, LandAfterFire].map(frames), [18 + 1; 2]);
        assert_eq!([GetUp, GetUpLong, GetUpHard].map(frames), [45, 73, 98 + 1]);
    }
}
