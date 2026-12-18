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

/// Whether the use of a weapon ends the attack, as 10 lists it ("Which weapons end the attack"). The
/// tools that move the character and the pick leave the turn as it is; the jump-to ends it at once;
/// everything that hurts ends it after a retreat, a weapon with several shots after the last one.
/// `None` for a weapon that the list does not name.
pub fn listed_sequel(weapon: Weapon) -> Option<Sequel> {
    use Weapon as W;
    let sequel = match weapon {
        W::None | W::Rope | W::SpringRope | W::Glider | W::Thruster | W::PickCharacter => {
            Sequel::TurnGoesOn
        }
        W::JumpTo => Sequel::TurnEnds,
        W::Thrown(_)
        | W::Trap
        | W::TwinGun
        | W::Burst(_)
        | W::Arrow
        | W::Swing
        | W::Uppercut
        | W::Chop
        | W::Cutter
        | W::Borer
        | W::Beam
        | W::Strike(_) => Sequel::Retreat { at_least: 0 },
        W::JumpWeapon | W::Described(_) | W::Other => return None,
    };
    Some(sequel)
}

impl TurnRules {
    /// The settings' own entry first, then 10's list.
    pub(super) fn sequel_of(&self, weapon: Weapon) -> Sequel {
        let entry = self.sequels.iter().find(|(of, _)| *of == weapon).map(|&(_, sequel)| sequel);
        entry.or_else(|| listed_sequel(weapon)).unwrap_or_else(|| usual_sequel(weapon))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weapon_record::BIG_BOUNCER;

    #[test]
    fn the_tools_that_move_a_character_leave_the_turn_as_it_is() {
        let rules = TurnRules {
            turn_time: 0,
            retreat_time: 0,
            rope_retreat_time: 0,
            start_wait: 0,
            use_freezes_clock: false,
            hurt_keeps_turn: false,
            sequels: vec![(Weapon::Glider, Sequel::TurnEnds)],
            sides: Vec::new(),
        };
        for tool in [Weapon::SpringRope, Weapon::Thruster, Weapon::PickCharacter] {
            assert_eq!(rules.sequel_of(tool), Sequel::TurnGoesOn);
        }
        assert_eq!(rules.sequel_of(Weapon::JumpTo), Sequel::TurnEnds);
        let retreat = Sequel::Retreat { at_least: 0 };
        for weapon in [Weapon::Thrown(BIG_BOUNCER), Weapon::Beam, Weapon::Swing, Weapon::Other] {
            assert_eq!(rules.sequel_of(weapon), retreat);
        }
        // The settings come first.
        assert_eq!(rules.sequel_of(Weapon::Glider), Sequel::TurnEnds);
    }
}
