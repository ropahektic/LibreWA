//! Every weapon and tool that the practice session can put in the player's hand: its name in recordings,
//! the settings it needs, and how far the recorded cases bear it out.

use crate::controls::Weapon;
use crate::strike::STRIKES;
use crate::tools;
use crate::twin_gun::BURST_GUNS;
use crate::weapon_record::{
    FloorBounce, Fuse, OnContact, HERD_WALKER, LAUNCHED_WALKERS_WALKER, THROWN_WEAPONS,
};

/// How far the recorded cases bear a weapon out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    /// Its case group is exact in every run.
    Proven,
    /// Built from the specs; no exact group shows it yet.
    HardlyTested,
}

/// A weapon on offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Armament {
    pub weapon: Weapon,
    pub name: &'static str,
    pub proof: Proof,
}

/// What the player sets for a weapon besides aim and power.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    pub fuse: bool,
    pub bounce: bool,
    /// A point on the map.
    pub target: bool,
    pub strike_direction: bool,
    pub beam_shape: bool,
    pub herd_size: bool,
}

/// Only these groups are exact today: the rope (1c), the launcher (2a, 2b) and the bouncer (4a). The
/// twin gun's 4b is exact in 19 runs of 20; the groups of the other weapons cannot be read yet.
const PROVEN: [Weapon; 3] = [Weapon::Rope, Weapon::LAUNCHER, Weapon::BOUNCER];

/// Without a team to go on with, picking another character means nothing at practice, and the weapon
/// used in a jump has nothing of its own yet. The launched walker's walker is made, never chosen.
pub fn arsenal() -> Vec<Armament> {
    let thrown = THROWN_WEAPONS
        .into_iter()
        .filter(|&record| record != LAUNCHED_WALKERS_WALKER)
        .map(|record| (Weapon::Thrown(record), record.name));
    let guns = BURST_GUNS.into_iter().map(|gun| (Weapon::Burst(gun), gun.name));
    let strikes = STRIKES.into_iter().map(|strike| (Weapon::Strike(strike), strike.name));
    let tools = [
        (Weapon::Trap, "trap"),
        (Weapon::TwinGun, "twin_gun"),
        (Weapon::Arrow, "arrow"),
        (Weapon::JumpTo, "jump_to"),
        (Weapon::Beam, "beam"),
        (Weapon::Thruster, "thruster"),
        (Weapon::Glider, "glider"),
        (Weapon::SpringRope, "spring_rope"),
        (Weapon::Swing, "swing"),
        (Weapon::Uppercut, "uppercut"),
        (Weapon::Chop, "chop"),
        (Weapon::Cutter, "cutter"),
        (Weapon::Borer, "borer"),
    ];
    let all =
        [(Weapon::Rope, "rope")].into_iter().chain(thrown).chain(tools).chain(guns).chain(strikes);
    all.map(|(weapon, name)| {
        let proof = if PROVEN.contains(&weapon) { Proof::Proven } else { Proof::HardlyTested };
        Armament { weapon, name, proof }
    })
    .collect()
}

pub fn named(name: &str) -> Option<Weapon> {
    arsenal().into_iter().find(|armament| armament.name == name).map(|armament| armament.weapon)
}

pub fn name_of(weapon: Weapon) -> Option<&'static str> {
    arsenal().into_iter().find(|armament| armament.weapon == weapon).map(|armament| armament.name)
}

pub fn needs(weapon: Weapon) -> Needs {
    let record = match weapon {
        Weapon::Thrown(record) => Some(record),
        _ => None,
    };
    let bounces = |floor: &dyn Fn(FloorBounce) -> bool| match record.map(|record| record.on_contact)
    {
        Some(OnContact::Bounces(bounce)) => floor(bounce.floor),
        _ => false,
    };
    Needs {
        fuse: record.is_some_and(|record| record.fuse == Fuse::Setting),
        bounce: bounces(&|floor| matches!(floor, FloorBounce::Setting { .. })),
        target: tools::takes_target(weapon),
        strike_direction: matches!(weapon, Weapon::Strike(_)),
        beam_shape: weapon == Weapon::Beam,
        herd_size: weapon == Weapon::Thrown(HERD_WALKER),
    }
}
