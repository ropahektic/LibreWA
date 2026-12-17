//! The rope: shot at land, swung on, wrapped round corners, and let go.
//!
//! - [`shot`]: firing, and the shot until it sticks or misses.
//! - [`chain`]: the shape of a rope that hangs from land.
//! - [`swing`]: the flight part of a frame for a character on the rope.
//! - [`keys`]: what the direction keys do on the rope, and letting go.
//!
//! Rules: specs/04-rope.md.

pub mod chain;
pub mod keys;
pub mod shot;
pub mod swing;

use crate::angle::Angle;
use crate::rules::Rules;
use chain::Chain;
use shot::Shot;

/// Everything a character carries that has to do with the rope only, whether it uses it or not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RopeGear {
    /// The latest shot. It stays here after it has stuck or missed, and letting go of the rope
    /// points it where the next one goes.
    pub shot: Shot,
    /// The shot is on its way.
    pub shot_flying: bool,
    /// The rope the character hangs on.
    pub chain: Option<Chain>,
    /// Left or right was held at the latest look at the keys: the next hit throws the character
    /// back twice as fast.
    pub pushing: bool,
    /// The rope has stuck this turn, and no contact with land has ended that since.
    pub attached_this_turn: bool,
    /// How often the rope may still stick. A negative number means as often as you like.
    pub shots_left: i32,
    /// A weapon was used from the rope this turn. Until weapons are enabled again, there is no new
    /// shot after letting go.
    pub weapon_used: bool,
}

impl RopeGear {
    /// Sends a shot off. The first one of a turn also counts out the turn's shots.
    fn start_shot(&mut self, direction: Angle, rules: &Rules) {
        if !self.attached_this_turn {
            let allowed = rules.rope.extra_shots;
            self.shots_left = if allowed >= 0 { allowed + 1 } else { allowed };
        }
        self.shot = Shot::start(direction, rules.rope.reach);
        self.shot_flying = true;
    }

    /// Touching land (other than while swinging) ends this go with the rope: the next shot is a
    /// first one again.
    pub fn end_by_contact(&mut self) {
        self.shots_left = 0;
        self.attached_this_turn = false;
    }
}
