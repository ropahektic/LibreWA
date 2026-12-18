//! What tells one thrown weapon from another: a record of plain values for each. How a body flies,
//! bounces and goes off is the same for all of them.
//!
//! Rules: specs/10-weapons.md, "Records", "The wait in after_shot, for every weapon" and "Block P".

use crate::aim::GroundAim;
use crate::fixed::Fixed;
use crate::flame::{self, FlameRecord};
use crate::pieces::{self, Pieces};
use crate::rules::Rules;
use crate::seeker::{self, Seeking};
use crate::walker::{self, WalkRecord};

/// All shares are in percent, all times in milliseconds.
#[derive(Debug, PartialEq, Eq)]
pub struct WeaponRecord {
    /// What the columns of cases call it.
    pub name: &'static str,
    pub throw: Throw,
    /// How high it can be aimed.
    pub highest_aim: GroundAim,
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
    /// What its blast throws out.
    pub pieces: Option<&'static Pieces>,
    /// How hard chance pushes it about in each frame of its flight, in percent.
    pub sway: i32,
    /// What it sets burning where it goes off.
    pub flame: Option<&'static FlameRecord>,
    /// How it is steered toward a target point, if it is.
    pub seeking: Option<Seeking>,
    /// How it walks once it lies on a floor, if it does.
    pub walking: Option<&'static WalkRecord>,
    /// What a press of the fire key does to it while it is out.
    pub fire_key: FireKey,
    /// What it turns into instead of going off.
    pub becomes: Option<&'static WeaponRecord>,
    /// It makes a sound once when its fuse gets short, which takes a random number.
    pub warns: bool,
    /// It passes through characters on a rope and ignores them, as long as they hang there.
    pub passes_hanging: bool,
}

/// What a press of the thrower's fire key does to a body that is out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireKey {
    Nothing,
    /// As if its fuse had burnt down.
    SetsOff,
    /// The first press makes it take off and fly, the next one lets it fall.
    Flies,
    /// It ends where it is and turns into what its record says.
    Lands,
}

/// What the fire key does with it on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Throw {
    /// The longer the key is held, the faster the throw.
    Charged,
    /// The press alone throws it, always with this power.
    AtPower(Fixed),
    /// The press alone lets it fall beside the thrower, always in the same way and wherever the thrower
    /// aims. This works in a jump too.
    Dropped,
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
    /// The chance, in percent, that a floor turns it round and sends it off to the side.
    pub sideways_turn: i32,
    /// So many times it may come down on something; the last one sets it off. While it may still come
    /// down, it also goes off as soon as it lies still.
    pub landings: Option<i32>,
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
    throw: Throw::Charged,
    highest_aim: GroundAim::STRAIGHT_UP,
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
    pieces: None,
    sway: 0,
    flame: None,
    seeking: None,
    walking: None,
    fire_key: FireKey::Nothing,
    becomes: None,
    warns: false,
    passes_hanging: false,
};

pub const BOUNCER: &WeaponRecord = &WeaponRecord {
    name: "bouncer",
    throw: Throw::Charged,
    highest_aim: GroundAim::STRAIGHT_UP,
    muzzle: 0,
    wait_after_shot: 5,
    gravity_share: 100,
    wind_share: 0,
    air_keep: 100,
    on_contact: bounces(FloorBounce::Setting { low: 30, high: 60 }),
    fuse: Fuse::Setting,
    rest_time: 0,
    damage: 50,
    strength: 100,
    height_offset: 10,
    pieces: None,
    sway: 0,
    flame: None,
    seeking: None,
    walking: None,
    fire_key: FireKey::Nothing,
    becomes: None,
    warns: true,
    passes_hanging: true,
};

pub const SPLITTER_5: &WeaponRecord = &WeaponRecord {
    name: "splitter_5",
    on_contact: bounces(FloorBounce::Always(60)),
    damage: 75,
    height_offset: 50,
    pieces: Some(pieces::OF_SPLITTER_5),
    ..*BOUNCER
};

/// The stronger of its two records, which games have unless they say otherwise.
pub const SMALL_SPLITTER: &WeaponRecord = &WeaponRecord {
    name: "small_splitter",
    damage: 20,
    strength: 0,
    height_offset: 0,
    pieces: Some(pieces::OF_SMALL_SPLITTER),
    ..*BOUNCER
};

pub const WEAK_SMALL_SPLITTER: &WeaponRecord =
    &WeaponRecord { damage: 18, pieces: Some(pieces::OF_WEAK_SMALL_SPLITTER), ..*SMALL_SPLITTER };

pub const BIG_BOUNCER: &WeaponRecord = &WeaponRecord {
    name: "big_bouncer",
    on_contact: bounces(FloorBounce::Always(30)),
    fuse: Fuse::Always(3000),
    rest_time: 1800,
    damage: 100,
    strength: 125,
    height_offset: 75,
    ..*BOUNCER
};

pub const DROPPED_CHARGE: &WeaponRecord = &WeaponRecord {
    name: "dropped_charge",
    throw: Throw::Dropped,
    on_contact: OnContact::Bounces(Bounce {
        floor: FloorBounce::Always(30),
        wall: 60,
        friction_share: 0,
        sideways_turn: 0,
        landings: None,
    }),
    fuse: Fuse::Always(5000),
    damage: 75,
    height_offset: 50,
    ..*BOUNCER
};

pub const URN: &WeaponRecord =
    &WeaponRecord { name: "urn", pieces: Some(pieces::OF_URN), ..*DROPPED_CHARGE };

pub const LOBBER: &WeaponRecord = &WeaponRecord {
    name: "lobber",
    throw: Throw::AtPower(Fixed::ONE),
    highest_aim: GroundAim::from_units(64512),
    wind_share: 0,
    damage: 15,
    strength: 0,
    pieces: Some(pieces::OF_LOBBER),
    ..*LAUNCHER
};

/// The launcher's shot, steered toward a target point.
pub const SEEKING_SHOT: &WeaponRecord = &WeaponRecord {
    name: "seeking_shot",
    wind_share: 0,
    fuse: Fuse::Always(10000),
    damage: 50,
    strength: 100,
    height_offset: 5,
    seeking: Some(seeker::SEEKING_SHOT),
    ..*LAUNCHER
};

/// Not charged: the press throws it at 33 hundredths of the full power, 21626.
pub const FLYING_SEEKER: &WeaponRecord = &WeaponRecord {
    name: "flying_seeker",
    throw: Throw::AtPower(Fixed::ratio(33, 100)),
    damage: 75,
    height_offset: 25,
    seeking: Some(seeker::FLYING_SEEKER),
    ..*SEEKING_SHOT
};

/// Dropped as the dropped charge, it walks once it lies on a floor. Floors and ceilings stop it.
pub const WALKER: &WeaponRecord = &WeaponRecord {
    name: "walker",
    on_contact: OnContact::Bounces(Bounce {
        floor: FloorBounce::Always(0),
        friction_share: 0,
        ..BOUNCE
    }),
    fuse: Fuse::Always(20000),
    walking: Some(walker::WALKER),
    fire_key: FireKey::SetsOff,
    warns: false,
    passes_hanging: false,
    ..*DROPPED_CHARGE
};

pub const RARER_WALKER: &WeaponRecord = &WeaponRecord {
    name: "rarer_walker",
    fuse: Fuse::Always(5000),
    walking: Some(walker::RARER_WALKER),
    fire_key: FireKey::Nothing,
    ..*WALKER
};

/// Several of them are dropped one after the other.
pub const HERD_WALKER: &WeaponRecord = &WeaponRecord {
    name: "herd_walker",
    fuse: Fuse::Always(10000),
    walking: Some(walker::HERD_WALKER),
    fire_key: FireKey::Nothing,
    ..*WALKER
};

pub const FLYING_WALKER: &WeaponRecord =
    &WeaponRecord { name: "flying_walker", fire_key: FireKey::Flies, ..*WALKER };

pub const SPLITTING_WALKER: &WeaponRecord = &WeaponRecord {
    name: "splitting_walker",
    fuse: Fuse::Always(10000),
    height_offset: 0,
    pieces: Some(pieces::OF_SPLITTING_WALKER),
    walking: Some(walker::RARER_WALKER),
    ..*WALKER
};

/// What the launched walker turns into.
pub const LAUNCHED_WALKERS_WALKER: &WeaponRecord =
    &WeaponRecord { name: "launched_walkers_walker", height_offset: 0, ..*WALKER };

/// The launcher's shot at half power. Where it comes down, or at the next press, a walker goes on.
pub const LAUNCHED_WALKER: &WeaponRecord = &WeaponRecord {
    name: "launched_walker",
    throw: Throw::AtPower(Fixed::ratio(50, 100)),
    wind_share: 0,
    fuse: Fuse::Always(20000),
    damage: 0,
    fire_key: FireKey::Lands,
    becomes: Some(LAUNCHED_WALKERS_WALKER),
    ..*LAUNCHER
};

/// Thrown as the bouncer, it flies as the launcher's shot.
pub const FIRE_BOTTLE: &WeaponRecord = &WeaponRecord {
    name: "fire_bottle",
    on_contact: OnContact::GoesOff,
    fuse: Fuse::Always(9000),
    damage: 15,
    strength: 75,
    height_offset: 0,
    flame: Some(flame::OF_FIRE_BOTTLE),
    warns: false,
    passes_hanging: false,
    ..*BOUNCER
};

/// Every thrown weapon there is.
pub const THROWN_WEAPONS: [&WeaponRecord; 18] = [
    LAUNCHER,
    BOUNCER,
    SPLITTER_5,
    SMALL_SPLITTER,
    BIG_BOUNCER,
    DROPPED_CHARGE,
    URN,
    LOBBER,
    FIRE_BOTTLE,
    SEEKING_SHOT,
    FLYING_SEEKER,
    WALKER,
    RARER_WALKER,
    HERD_WALKER,
    FLYING_WALKER,
    SPLITTING_WALKER,
    LAUNCHED_WALKERS_WALKER,
    LAUNCHED_WALKER,
];

/// What the strikes drop. They fly as the launcher's shot, but without wind.
pub const BOMB_DROP: &WeaponRecord = &WeaponRecord {
    name: "bomb_drop",
    wind_share: 0,
    damage: 30,
    strength: 115,
    height_offset: 50,
    ..*LAUNCHER
};

pub const FIRE_DROP: &WeaponRecord = &WeaponRecord {
    name: "fire_drop",
    fuse: Fuse::Always(500),
    damage: 15,
    strength: 40,
    height_offset: 0,
    flame: Some(flame::OF_FIRE_STRIKE),
    ..*BOMB_DROP
};

/// It sways in the wind as it falls.
pub const LETTER_DROP: &WeaponRecord = &WeaponRecord {
    name: "letter_drop",
    wind_share: 70,
    air_keep: 90,
    fuse: Fuse::Always(20000),
    damage: 50,
    strength: 100,
    height_offset: 0,
    sway: 100,
    ..*LAUNCHER
};

/// It bounces off the land a few times, and now and then to the side.
pub const BOUNCING_DROP: &WeaponRecord = &WeaponRecord {
    name: "bouncing_drop",
    on_contact: OnContact::Bounces(Bounce {
        floor: FloorBounce::Always(70),
        friction_share: 30,
        sideways_turn: 50,
        landings: Some(5),
        ..BOUNCE
    }),
    damage: 30,
    strength: 100,
    height_offset: 0,
    ..*BOMB_DROP
};

pub const FLOCK_DROP: &WeaponRecord = &WeaponRecord {
    name: "flock_drop",
    on_contact: OnContact::Bounces(Bounce {
        floor: FloorBounce::Always(50),
        friction_share: 30,
        sideways_turn: 50,
        landings: Some(2),
        ..BOUNCE
    }),
    damage: 50,
    ..*BOUNCING_DROP
};

/// As most bodies bounce. The floor is only a stand-in.
const BOUNCE: Bounce = Bounce {
    floor: FloorBounce::Always(0),
    wall: 60,
    friction_share: 100,
    sideways_turn: 0,
    landings: None,
};

/// As most bodies do, which only differ in what floors give back.
const fn bounces(floor: FloorBounce) -> OnContact {
    OnContact::Bounces(Bounce { floor, ..BOUNCE })
}

impl WeaponRecord {
    /// The thrown weapon of this name.
    pub fn named(name: &str) -> Option<&'static WeaponRecord> {
        THROWN_WEAPONS.into_iter().find(|record| record.name == name)
    }

    /// The record that the game's settings give this weapon.
    pub fn as_set_in(&'static self, rules: &Rules) -> &'static WeaponRecord {
        if self == SMALL_SPLITTER && !rules.strong_splitter {
            WEAK_SMALL_SPLITTER
        } else {
            self
        }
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

    /// How often it may come down on something, for one that counts.
    pub fn landings(&self) -> Option<i32> {
        match self.on_contact {
            OnContact::Bounces(bounce) => bounce.landings,
            OnContact::GoesOff => None,
        }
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

    /// Those that take what the thrower has set.
    fn fuses(record: &WeaponRecord) -> [i32; 2] {
        [settings(1, false), settings(5, true)].map(|chosen| record.fuse_at_start(chosen))
    }

    fn floor_bounces(record: &WeaponRecord) -> [i32; 2] {
        [settings(1, false), settings(5, true)].map(|chosen| record.floor_bounce(chosen).units())
    }

    #[test]
    fn the_bouncer_takes_its_fuse_and_its_floor_bounce_from_the_settings() {
        for seconds in 1..=5 {
            assert_eq!(BOUNCER.fuse_at_start(settings(seconds, false)), seconds * 1000);
        }
        assert_eq!(floor_bounces(BOUNCER), [19660, 39321]);
    }

    #[test]
    fn the_launcher_does_not_care_about_the_settings() {
        assert_eq!((fuses(LAUNCHER), floor_bounces(LAUNCHER)), ([9000; 2], [0; 2]));
    }

    #[test]
    fn the_splitters_take_their_fuse_from_the_settings_and_one_of_them_its_floor_bounce() {
        assert_eq!((fuses(SPLITTER_5), floor_bounces(SPLITTER_5)), ([1000, 5000], [39321; 2]));
        assert_eq!(
            (fuses(SMALL_SPLITTER), floor_bounces(SMALL_SPLITTER)),
            ([1000, 5000], [19660, 39321])
        );
    }

    #[test]
    fn the_big_bouncer_and_what_is_dropped_leave_nothing_to_set() {
        assert_eq!((fuses(BIG_BOUNCER), floor_bounces(BIG_BOUNCER)), ([3000; 2], [19660; 2]));
        for record in [DROPPED_CHARGE, URN] {
            assert_eq!((fuses(record), floor_bounces(record)), ([5000; 2], [19660; 2]));
        }
    }

    #[test]
    fn a_blast_is_moved_down_by_whole_pixels() {
        let depths = THROWN_WEAPONS.map(|record| (record.name, record.blast_depth()));
        let expected = [
            ("launcher", 0),
            ("bouncer", 2),
            // 18.75 and 37.5.
            ("splitter_5", 18),
            ("small_splitter", 0),
            ("big_bouncer", 37),
            ("dropped_charge", 18),
            ("urn", 18),
            ("lobber", 0),
            ("fire_bottle", 0),
            // 5 * 50 / 200 and 25 * 75 / 200.
            ("seeking_shot", 1),
            ("flying_seeker", 9),
            ("walker", 18),
            ("rarer_walker", 18),
            ("herd_walker", 18),
            ("flying_walker", 18),
            ("splitting_walker", 0),
            ("launched_walkers_walker", 0),
            ("launched_walker", 0),
        ];
        assert_eq!(depths, expected);
    }

    #[test]
    fn the_small_splitter_is_weaker_in_some_games() {
        let weak_games = Rules { strong_splitter: false, ..Rules::default() };
        assert_eq!(SMALL_SPLITTER.as_set_in(&Rules::default()), SMALL_SPLITTER);
        assert_eq!(BOUNCER.as_set_in(&weak_games), BOUNCER);
        let weak = SMALL_SPLITTER.as_set_in(&weak_games);
        let pieces = weak.pieces.unwrap();
        assert_eq!((weak.name, weak.damage, weak.strength), ("small_splitter", 18, 0));
        assert_eq!(
            (pieces.count, pieces.speed, pieces.angle_spread, pieces.record.damage),
            (4, 27, 40, 18)
        );
        assert_eq!((SMALL_SPLITTER.damage, SMALL_SPLITTER.pieces.unwrap().record.damage), (20, 20));
    }

    #[test]
    fn only_the_bouncing_bodies_of_blocks_b_and_p_warn_and_pass_whoever_hangs() {
        let bouncing = [BOUNCER, SPLITTER_5, SMALL_SPLITTER, BIG_BOUNCER, DROPPED_CHARGE, URN];
        for record in THROWN_WEAPONS {
            let expected = bouncing.contains(&record);
            assert_eq!(
                (record.warns, record.passes_hanging),
                (expected, expected),
                "{}",
                record.name
            );
        }
        let piece = SMALL_SPLITTER.pieces.unwrap().record;
        assert!(!piece.warns && !piece.passes_hanging);
    }

    #[test]
    fn every_thrown_weapon_is_found_by_its_name() {
        for record in THROWN_WEAPONS {
            assert_eq!(WeaponRecord::named(record.name), Some(record));
        }
        assert_eq!(WeaponRecord::named("rope"), None);
    }
}
