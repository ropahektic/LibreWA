//! What tells one thrown weapon from another: a record of plain values for each. How a body flies,
//! bounces and goes off is the same for all of them.
//!
//! Rules: specs/10-weapons.md, "Records".

use crate::fixed::Fixed;
use crate::unrecorded::BOUNCER_WAIT_AFTER_SHOT;

/// All shares are in percent, all times in milliseconds.
#[derive(Debug, PartialEq, Eq)]
pub struct WeaponRecord {
    /// What the columns of cases call it.
    pub name: &'static str,
    /// How far from the character it starts, in pixels along the throw.
    pub muzzle: i32,
    /// How many frames more than one the thrower stays as it is after the shot.
    pub wait_after_shot: i32,
    /// Of the world's gravity.
    pub gravity_share: i32,
    /// Of the turn's wind.
    pub wind_share: i32,
    /// Of the speed, after each frame in the air.
    pub air_keep: i32,
    pub on_contact: OnContact,
    pub fuse: Fuse,
    /// How long it still lies after its fuse has burnt down. Only time in which it does not move counts.
    pub rest_time: i32,
    /// The damage right at the center of its blast.
    pub damage: i32,
    /// How hard the blast pushes.
    pub strength: i32,
    /// How far below the body the blast is, in half percents of the damage taken as pixels.
    pub height_offset: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnContact {
    /// Touching anything sets it off.
    GoesOff,
    Bounces(Bounce),
}

/// What contacts leave of a body's speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounce {
    /// Given back by floors and ceilings.
    pub floor: FloorBounce,
    /// Given back by walls.
    pub wall: i32,
    /// Of the world's friction. At 0 a floor stops all speed along it.
    pub friction_share: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorBounce {
    Always(i32),
    /// The thrower chooses between the two.
    Setting {
        low: i32,
        high: i32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fuse {
    Always(i32),
    /// The thrower chooses it.
    Setting,
}

/// What a player has set for the weapons that leave a choice. A body takes it along when it is thrown,
/// and later changes do not reach it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThrowSettings {
    /// From 1 to 5.
    pub fuse_seconds: i32,
    pub bounces_high: bool,
}

const MILLISECONDS_PER_SECOND: i32 = 1000;
/// The height offset counts in two hundredths of the damage.
const OFFSET_OF_WHOLE_DAMAGE: i32 = 200;

pub const LAUNCHER: &WeaponRecord = &WeaponRecord {
    name: "launcher",
    muzzle: 14,
    wait_after_shot: 0,
    gravity_share: 100,
    wind_share: 100,
    air_keep: 100,
    on_contact: OnContact::GoesOff,
    fuse: Fuse::Always(9000),
    rest_time: 0,
    damage: 50,
    strength: 100,
    height_offset: 0,
};

pub const BOUNCER: &WeaponRecord = &WeaponRecord {
    name: "bouncer",
    muzzle: 0,
    wait_after_shot: BOUNCER_WAIT_AFTER_SHOT,
    gravity_share: 100,
    wind_share: 0,
    air_keep: 100,
    on_contact: OnContact::Bounces(Bounce {
        floor: FloorBounce::Setting { low: 30, high: 60 },
        wall: 60,
        friction_share: 100,
    }),
    fuse: Fuse::Setting,
    rest_time: 0,
    damage: 50,
    strength: 100,
    height_offset: 10,
};

/// Every thrown weapon there is.
pub const THROWN_WEAPONS: [&WeaponRecord; 2] = [LAUNCHER, BOUNCER];

impl WeaponRecord {
    /// The thrown weapon of this name.
    pub fn named(name: &str) -> Option<&'static WeaponRecord> {
        THROWN_WEAPONS.into_iter().find(|record| record.name == name)
    }

    /// The milliseconds on the fuse when it is thrown.
    pub fn fuse_at_start(&self, settings: ThrowSettings) -> i32 {
        match self.fuse {
            Fuse::Always(time) => time,
            Fuse::Setting => settings.fuse_seconds * MILLISECONDS_PER_SECOND,
        }
    }

    /// The share of its speed that floors will give back to it: 19660 or 39321 for the bouncer. What does
    /// not bounce has none.
    pub fn floor_bounce(&self, settings: ThrowSettings) -> Fixed {
        let OnContact::Bounces(bounce) = self.on_contact else {
            return Fixed::ZERO;
        };
        percent(match bounce.floor {
            FloorBounce::Always(share) => share,
            FloorBounce::Setting { high, .. } if settings.bounces_high => high,
            FloorBounce::Setting { low, .. } => low,
        })
    }

    /// How many whole pixels below the body its blast is.
    pub fn blast_depth(&self) -> i32 {
        self.height_offset * self.damage / OFFSET_OF_WHOLE_DAMAGE
    }
}

pub fn percent(share: i32) -> Fixed {
    Fixed::ratio(share, 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(fuse_seconds: i32, bounces_high: bool) -> ThrowSettings {
        ThrowSettings { fuse_seconds, bounces_high }
    }

    #[test]
    fn the_bouncer_takes_its_fuse_and_its_floor_bounce_from_the_settings() {
        for seconds in 1..=5 {
            assert_eq!(BOUNCER.fuse_at_start(settings(seconds, false)), seconds * 1000);
        }
        assert_eq!(BOUNCER.floor_bounce(settings(1, false)).units(), 19660);
        assert_eq!(BOUNCER.floor_bounce(settings(1, true)).units(), 39321);
    }

    #[test]
    fn the_launcher_does_not_care_about_the_settings() {
        for chosen in [settings(1, false), settings(5, true)] {
            assert_eq!(LAUNCHER.fuse_at_start(chosen), 9000);
            assert_eq!(LAUNCHER.floor_bounce(chosen), Fixed::ZERO);
        }
    }

    #[test]
    fn a_blast_is_moved_down_by_whole_pixels() {
        let depth = |height_offset, damage| {
            WeaponRecord { height_offset, damage, ..*LAUNCHER }.blast_depth()
        };
        assert_eq!((LAUNCHER.blast_depth(), BOUNCER.blast_depth()), (0, 2));
        // 18.75 and 37.5, as specs/10 gives them for other weapons.
        assert_eq!((depth(50, 75), depth(75, 100)), (18, 37));
    }

    #[test]
    fn every_thrown_weapon_is_found_by_its_name() {
        for record in THROWN_WEAPONS {
            assert_eq!(WeaponRecord::named(record.name), Some(record));
        }
        assert_eq!(WeaponRecord::named("rope"), None);
    }
}
