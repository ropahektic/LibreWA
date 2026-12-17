//! Aiming from the ground, with the rope or with a weapon.
//!
//! Rules: specs/04-rope.md and specs/06-projectile.md.

use crate::angle::Angle;
use crate::character::Facing;
use crate::controls::Vertical;

/// How high a character aims, on the side it faces: 0 is straight down, 32768 level and 65536
/// straight up. (Twice as fine as an [`Angle`], since it covers only half a turn.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GroundAim(i32);

impl GroundAim {
    pub const STRAIGHT_DOWN: GroundAim = GroundAim(0);
    pub const LEVEL: GroundAim = GroundAim(32768);
    pub const STRAIGHT_UP: GroundAim = GroundAim(65536);
    /// The aim moves by this much per frame, and stops only at multiples of it: 128 notches lead from
    /// straight down to straight up.
    pub const NOTCH: i32 = GroundAim::STRAIGHT_UP.0 / 128;

    pub const fn from_units(units: i32) -> GroundAim {
        GroundAim(units)
    }

    pub const fn units(self) -> i32 {
        self.0
    }

    /// The nearest aim that is not below `floor` or past straight up.
    pub fn kept_above(self, floor: GroundAim) -> GroundAim {
        self.max(floor).min(GroundAim::STRAIGHT_UP)
    }

    /// This aim, or the next notch below it.
    pub fn on_notch(self) -> GroundAim {
        GroundAim(self.0 - self.0 % GroundAim::NOTCH)
    }

    /// Kept in range, and then down to the next notch.
    pub fn settled(self, floor: GroundAim) -> GroundAim {
        self.settled_within(floor, GroundAim::STRAIGHT_UP)
    }

    /// The same for a weapon that cannot be aimed all the way up.
    pub fn settled_within(self, lowest: GroundAim, highest: GroundAim) -> GroundAim {
        self.max(lowest).min(highest).on_notch()
    }

    /// The nearest multiple of `step`, the upper one if two are as near.
    pub fn on_nearest(self, step: i32) -> GroundAim {
        GroundAim((self.0 + step / 2).div_euclid(step) * step)
    }

    /// This aim moved by so many units, wherever that leads.
    pub fn moved(self, key: Vertical, units: i32) -> GroundAim {
        GroundAim(match key {
            Vertical::Up => self.0 + units,
            Vertical::Down => self.0 - units,
        })
    }

    /// Where a shot goes with this aim.
    pub fn direction(self, facing: Facing) -> Angle {
        const BOTH_SIDES: i32 = 2 * GroundAim::STRAIGHT_UP.0;
        Angle::from_units(match facing {
            Facing::Right => self.0 >> 1,
            Facing::Left => (BOTH_SIDES - self.0) >> 1,
        })
    }
}

impl Default for GroundAim {
    fn default() -> GroundAim {
        GroundAim::LEVEL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_aim_is_mirrored_for_the_two_sides() {
        let direction = |aim, facing| GroundAim::from_units(aim).direction(facing).units();
        assert_eq!(direction(32768, Facing::Right), 16384);
        assert_eq!(direction(49152, Facing::Left), 40960);
        assert_eq!(direction(65536, Facing::Left), 32768);
        assert_eq!(direction(65536, Facing::Right), 32768);
    }

    #[test]
    fn the_aim_settles_on_a_notch_within_its_range() {
        let settled = |units| GroundAim::from_units(units).settled(GroundAim::LEVEL).units();
        assert_eq!(settled(40000), 39936);
        assert_eq!(settled(100), 32768);
        assert_eq!(settled(70000), 65536);
    }
}
