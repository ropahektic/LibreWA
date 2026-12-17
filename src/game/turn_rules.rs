//! The settings of the turn. No value is standard: every game brings its own.
//!
//! Rules: specs/09-turn.md, part 6.

use crate::controls::Weapon;
use crate::unrecorded::usual_sequel;

pub const FRAMES_PER_SECOND: i32 = 50;

/// All times are in frames. What becomes of a rope at the end of a turn is in [`crate::RopeRules`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnRules {
    pub turn_time: i32,
    /// How long a character may at least still run away after using a weapon.
    pub retreat_time: i32,
    /// The same after a use from the rope.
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
    /// Teams that play together. All others play for themselves.
    pub alliances: Vec<Vec<usize>>,
}

/// What comes after the use of a weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sequel {
    /// As after a tool that does no damage.
    TurnGoesOn,
    /// The turn is over without a retreat.
    TurnEnds,
    /// The turn ends after a retreat. Some weapons allow more time for it than others.
    Retreat { at_least: i32 },
}

impl TurnRules {
    pub(super) fn sequel_of(&self, weapon: Weapon) -> Sequel {
        let entry = self.sequels.iter().find(|(of, _)| *of == weapon);
        entry.map_or_else(|| usual_sequel(weapon), |&(_, sequel)| sequel)
    }

    /// The length of a retreat that the weapon wants to last `at_least` this long.
    pub(super) fn retreat_frames(&self, at_least: i32, from_rope: bool) -> i32 {
        let frames = at_least.max(self.retreat_time);
        if from_rope {
            frames.max(self.rope_retreat_time)
        } else {
            frames
        }
    }

    /// The side a team plays on, as the number of its first team.
    pub(super) fn side_of(&self, team: usize) -> usize {
        let allies = self.alliances.iter().find(|teams| teams.contains(&team));
        allies.and_then(|teams| teams.iter().copied().min()).unwrap_or(team)
    }
}
