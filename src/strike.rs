//! Strikes from above: a plane that nobody sees flies over the target and lets its drops fall there.
//!
//! Rules: specs/10-weapons.md, "Block F", "The strikes".

use crate::character::Facing;
use crate::fixed::Fixed;
use crate::projectile::Projectile;
use crate::vector::Vector;
use crate::weapon_record::{self, ThrowSettings, WeaponRecord};

/// The plane flies at this height, and the drops start there.
const HEIGHT: Fixed = Fixed::from_pixels(-208);
/// It comes from this far behind the target.
const APPROACH: Fixed = Fixed::from_pixels(1024);
/// The speed of a strike counts in 25ths of a pixel a frame.
const SPEED_PARTS: i32 = 25;
/// The least reach is four thirds of the spacing.
const LEAST_REACH: (i32, i32) = (4, 3);
/// Drops leave nothing to set, so what is set does not matter.
const NOTHING_SET: ThrowSettings = ThrowSettings { fuse_seconds: 1, bounces_high: false };

#[derive(Debug, PartialEq, Eq)]
pub struct StrikeRecord {
    pub name: &'static str,
    /// How many drops.
    pub count: i32,
    /// Pixels between two drops.
    pub spacing: i32,
    /// The sideways speed of the drops, in 25ths of a pixel a frame.
    pub speed: i32,
    pub drop: &'static WeaponRecord,
}

pub const BOMB_STRIKE: &StrikeRecord = &StrikeRecord {
    name: "bomb_strike",
    count: 5,
    spacing: 32,
    speed: 100,
    drop: weapon_record::BOMB_DROP,
};

pub const FIRE_STRIKE: &StrikeRecord = &StrikeRecord {
    name: "fire_strike",
    spacing: 48,
    drop: weapon_record::FIRE_DROP,
    ..*BOMB_STRIKE
};

pub const LETTER_STRIKE: &StrikeRecord =
    &StrikeRecord { name: "letter_strike", drop: weapon_record::LETTER_DROP, ..*BOMB_STRIKE };

pub const BOUNCING_STRIKE: &StrikeRecord =
    &StrikeRecord { name: "bouncing_strike", drop: weapon_record::BOUNCING_DROP, ..*BOMB_STRIKE };

pub const FLOCK_STRIKE: &StrikeRecord =
    &StrikeRecord { name: "flock_strike", drop: weapon_record::FLOCK_DROP, ..*BOMB_STRIKE };

pub const STRIKES: [&StrikeRecord; 5] =
    [BOMB_STRIKE, FIRE_STRIKE, LETTER_STRIKE, BOUNCING_STRIKE, FLOCK_STRIKE];

impl StrikeRecord {
    pub fn named(name: &str) -> Option<&'static StrikeRecord> {
        STRIKES.into_iter().find(|record| record.name == name)
    }

    /// The sideways speed of a drop, in units a frame.
    fn step(&self) -> Fixed {
        Fixed::from_pixels(self.speed).fraction_of(1, SPEED_PARTS)
    }
}

/// The plane, from the target until its last drop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plane {
    pub record: &'static StrikeRecord,
    /// The way it flies.
    pub direction: Facing,
    pub x: Fixed,
    pub target: Vector,
    /// How far before the target it begins to drop.
    pub reach: Fixed,
    pub is_dropping: bool,
    pub drops_made: i32,
    /// It does nothing before this frame.
    pub first_frame: i32,
}

impl Plane {
    /// Sets out for the target, to be there in the next frame.
    pub fn set_out(
        record: &'static StrikeRecord,
        target: Vector,
        direction: Facing,
        gravity: Fixed,
        frame: i32,
    ) -> Plane {
        let half_row = Fixed::from_pixels(record.count * record.spacing).fraction_of(1, 2);
        let (times, parts) = LEAST_REACH;
        let least = Fixed::from_pixels(record.spacing * times / parts);
        let reach = (half_row + fall_lead(record.step(), target.y, gravity)).max(least);
        Plane {
            record,
            direction,
            x: target.x - APPROACH.times(sign(direction)),
            target,
            reach,
            is_dropping: false,
            drops_made: 0,
            first_frame: frame.wrapping_add(1),
        }
    }

    /// Where it is: high above the map, at the height of its drops.
    pub fn position(&self) -> Vector {
        Vector::new(self.x, HEIGHT)
    }

    /// One frame of its flight. Returns the drop it makes, if any.
    pub fn fly(&mut self, frame: i32) -> Option<Projectile> {
        if frame < self.first_frame {
            return None;
        }
        if !self.is_dropping && (self.x - self.target.x).abs() <= self.reach {
            self.is_dropping = true;
        }
        let drop = (self.is_dropping && !self.is_done()).then(|| {
            self.drops_made += 1;
            let velocity = Vector::new(self.record.step().times(sign(self.direction)), Fixed::ZERO);
            let position = Vector::new(self.x, HEIGHT);
            Projectile::launch(self.record.drop, NOTHING_SET, position, velocity)
        });
        self.x += Fixed::from_pixels(self.record.spacing).times(sign(self.direction));
        drop
    }

    pub fn is_done(&self) -> bool {
        self.drops_made >= self.record.count
    }
}

/// How far a drop goes sideways on its way down to the height of the target.
fn fall_lead(step: Fixed, target_height: Fixed, gravity: Fixed) -> Fixed {
    let (mut height, mut speed, mut lead) = (HEIGHT, Fixed::ZERO, Fixed::ZERO);
    while height < target_height {
        speed += gravity;
        lead += step;
        height += speed;
    }
    lead
}

fn sign(direction: Facing) -> i32 {
    match direction {
        Facing::Left => -1,
        Facing::Right => 1,
    }
}

#[cfg(test)]
mod tests;
