//! The lines of text about those who have died. They are shown one after the other, and the game waits until
//! the last one is gone.
//!
//! Rules: specs/09-turn.md, part 4, "The lines of text".

use crate::fixed::Fixed;

/// No more than this many wait at a time.
const MOST_LINES: usize = 20;
/// How much of itself a line gains or loses in a frame while it comes or goes: 19660.
const FADE: Fixed = Fixed::ratio(3, 10);
const MILLISECONDS_PER_FRAME: i32 = 20;

/// How far the first line in the queue has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Waiting,
    /// So much of it can be seen already.
    Coming(Fixed),
    /// For so many milliseconds it has been there.
    Shown(i32),
    /// So much of it is gone.
    Going(Fixed),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    /// How many there are, with the one that is shown.
    queued: usize,
    stage: Stage,
}

impl Lines {
    pub fn add(&mut self) {
        self.queued = (self.queued + 1).min(MOST_LINES);
    }

    /// One frame of the first line. Says whether there was one.
    pub fn show(&mut self) -> bool {
        if self.queued == 0 {
            return false;
        }
        self.stage = match self.stage {
            Stage::Waiting => Stage::Coming(Fixed::ZERO),
            Stage::Coming(seen) if seen + FADE >= Fixed::ONE => Stage::Shown(0),
            Stage::Coming(seen) => Stage::Coming(seen + FADE),
            Stage::Shown(time) if time + MILLISECONDS_PER_FRAME > self.show_time() => {
                Stage::Going(Fixed::ZERO)
            }
            Stage::Shown(time) => Stage::Shown(time + MILLISECONDS_PER_FRAME),
            Stage::Going(gone) if gone + FADE >= Fixed::ONE => {
                self.queued -= 1;
                Stage::Waiting
            }
            Stage::Going(gone) => Stage::Going(gone + FADE),
        };
        true
    }

    /// The more lines wait, the sooner each of them goes.
    fn show_time(&self) -> i32 {
        match self.queued {
            0 | 1 => 1000,
            2 => 875,
            _ => 750,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The frames that so many lines take that are there from the beginning.
    fn frames_of(lines: usize) -> usize {
        let mut queue = Lines::default();
        (0..lines).for_each(|_| queue.add());
        std::iter::from_fn(|| queue.show().then_some(())).count()
    }

    #[test]
    fn a_line_takes_60_frames_and_less_while_others_wait() {
        assert_eq!(frames_of(0), 0);
        // 1 to start, 4 to come, 51 while the time is 0 to 1000, and 4 to go.
        assert_eq!(frames_of(1), 60);
        // 44 frames for 0 to 875, then 51.
        assert_eq!(frames_of(2), 53 + 60);
        // 38 frames for 0 to 750.
        assert_eq!(frames_of(3), 47 + 53 + 60);
        assert_eq!(frames_of(25), frames_of(20));
    }

    #[test]
    fn a_line_that_is_shown_goes_sooner_once_another_one_waits() {
        let mut queue = Lines::default();
        queue.add();
        // The time is at 900 after 1, 4 and 45 frames, and 900 is past 875.
        (0..50).for_each(|_| assert!(queue.show()));
        queue.add();
        let left = std::iter::from_fn(|| queue.show().then_some(())).count();
        assert_eq!(left, 1 + 4 + 60);
    }
}
