//! The settings of the turn. No value is standard: every game brings its own.
//!
//! Rules: specs/09-turn.md, part 6.

use crate::controls::Weapon;
use crate::unrecorded::{retreat_from_rope, usual_sequel};

pub const FRAMES_PER_SECOND: i32 = 50;

/// All times are in frames. What becomes of a rope at the end of a turn is in [`crate::RopeRules`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnRules {
    pub turn_time: i32,
    /// How long a character may at least still run away after a weapon that leaves time for that.
    pub retreat_time: i32,
    /// The same after a use from the rope, whatever the weapon leaves.
    pub rope_retreat_time: i32,
    /// How long a turn waits for the first key of its player.
    pub start_wait: i32,
    /// The clock stands still during the use of a weapon. If not, it runs on, but the turn does not end
    /// before the use is over.
    pub use_freezes_clock: bool,
    /// A character that loses health may play on.
    pub hurt_keeps_turn: bool,
    /// What the use of each weapon means for the turn, for those that have an entry.
    pub sequels: Vec<(Weapon, Sequel)>,
    /// The side of each team, by the number of the team. Teams of one side play together, and the turns go
    /// round the sides by their numbers. If it is empty, every team is a side of its own.
    pub sides: Vec<usize>,
}

/// What comes after the use of a weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sequel {
    /// As after a tool that does no damage.
    TurnGoesOn,
    /// The turn is over without a retreat, which is the same as one of a single frame.
    TurnEnds,
    /// The turn ends after a retreat. Some weapons allow more time for it than others.
    Retreat { at_least: i32 },
}

impl TurnRules {
    pub(super) fn sequel_of(&self, weapon: Weapon) -> Sequel {
        let entry = self.sequels.iter().find(|(of, _)| *of == weapon);
        entry.map_or_else(|| usual_sequel(weapon), |&(_, sequel)| sequel)
    }

    /// The length of the retreat after a use. `None` if the turn simply goes on.
    pub(super) fn retreat_frames(&self, sequel: Sequel, from_rope: bool) -> Option<i32> {
        let on_the_ground = match sequel {
            Sequel::TurnGoesOn => return None,
            Sequel::TurnEnds => 1,
            Sequel::Retreat { at_least } => at_least.max(self.retreat_time),
        };
        Some(if from_rope {
            retreat_from_rope(on_the_ground, self.rope_retreat_time)
        } else {
            on_the_ground
        })
    }

    /// The number of the side a team plays on.
    pub(super) fn side_of(&self, team: usize) -> usize {
        self.sides.get(team).copied().unwrap_or(team)
    }
}
