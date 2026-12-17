//! The panel with the health of the teams. Nothing in it changes the world, but the game shows damage only
//! while it is in view, and waits for it.
//!
//! Rules: specs/09-turn.md, part 4, "The time from the end to the next start wait".

use crate::unrecorded::PANEL_IS_IN_VIEW_MIDWAY;

/// So long after the first key of a turn the panel leaves.
const FRAMES_AFTER_FIRST_KEY: i32 = 50;
/// So long it takes to come back: 3276 of 65536 a frame, and the rest in the last one.
const FRAMES_TO_COME_BACK: i32 = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HealthPanel {
    /// 0 while it is in view.
    frames_to_come_back: i32,
    /// `None` before the first key of the turn.
    frames_since_key: Option<i32>,
}

impl HealthPanel {
    /// In a game that is taken up between two turns.
    pub fn midway() -> HealthPanel {
        let frames_to_come_back = if PANEL_IS_IN_VIEW_MIDWAY { 0 } else { FRAMES_TO_COME_BACK };
        HealthPanel { frames_to_come_back, frames_since_key: None }
    }

    /// A frame goes by. `has_key` is whether the player has pressed a key in it.
    pub fn follow(&mut self, has_key: bool) {
        self.frames_since_key = match self.frames_since_key {
            Some(frames) => Some(frames + 1),
            None => has_key.then_some(0),
        };
        if self.frames_since_key == Some(FRAMES_AFTER_FIRST_KEY) {
            self.frames_to_come_back = FRAMES_TO_COME_BACK;
        }
    }

    /// Something is to be shown on it. Whether it can be; if not, the panel comes nearer.
    pub fn is_ready(&mut self) -> bool {
        let is_in_view = self.frames_to_come_back == 0;
        self.frames_to_come_back = (self.frames_to_come_back - 1).max(0);
        is_in_view
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_leaves_50_frames_after_the_first_key_and_takes_20_to_come_back() {
        let mut panel = HealthPanel::default();
        (0..200).for_each(|_| panel.follow(false));
        panel.follow(true);
        (0..49).for_each(|_| panel.follow(true));
        assert!(panel.is_ready());
        panel.follow(false);
        let waits = (0..100).take_while(|_| !panel.is_ready()).count();
        assert_eq!(waits, 20);
        // It stays from then on.
        (0..100).for_each(|_| panel.follow(true));
        assert!(panel.is_ready());
    }
}
