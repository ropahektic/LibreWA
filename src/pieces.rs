//! What some thrown bodies throw out when they go off: small ones that fly like the launcher's projectile,
//! each a little differently by chance.
//!
//! Rules: specs/10-weapons.md, "Pieces".

use crate::angle::Angle;
use crate::fixed::Fixed;
use crate::launcher::FULL_SPEED;
use crate::projectile::Projectile;
use crate::random::Random;
use crate::vector::Vector;
use crate::weapon_record::{percent, Fuse, ThrowSettings, WeaponRecord, LAUNCHER};

/// A piece starts this many pixels from the body: on a tall ellipse around it.
const START_ACROSS: i32 = 8;
const START_UP: i32 = 20;
/// Pieces have nothing that a player could set.
const NO_CHOICE: ThrowSettings = ThrowSettings { fuse_seconds: 0, bounces_high: false };

#[derive(Debug, PartialEq, Eq)]
pub struct Pieces {
    pub count: usize,
    /// In percent of the fastest throw.
    pub speed: i32,
    /// How much faster or slower chance makes each of them, in percent of that speed.
    pub speed_spread: i32,
    pub direction: PieceDirection,
    /// The width of the fan in which chance sends them, in degrees.
    pub angle_spread: i32,
    /// What each of them is.
    pub record: &'static WeaponRecord,
}

/// The middle of the fan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceDirection {
    Up,
    /// Against the way the body moved, straight along one of the axes.
    Back,
}

pub const OF_SPLITTER_5: &Pieces = &Pieces {
    count: 5,
    speed: 45,
    speed_spread: 30,
    direction: PieceDirection::Up,
    angle_spread: 25,
    record: &WeaponRecord { damage: 75, ..PIECE },
};

pub const OF_SMALL_SPLITTER: &Pieces = &Pieces {
    count: 5,
    speed: 30,
    speed_spread: 30,
    direction: PieceDirection::Up,
    angle_spread: 45,
    record: &WeaponRecord { damage: 20, ..PIECE },
};

pub const OF_WEAK_SMALL_SPLITTER: &Pieces = &Pieces {
    count: 4,
    speed: 27,
    speed_spread: 30,
    direction: PieceDirection::Up,
    angle_spread: 40,
    record: &WeaponRecord { damage: 18, ..PIECE },
};

pub const OF_URN: &Pieces = &Pieces {
    count: 3,
    speed: 40,
    speed_spread: 30,
    direction: PieceDirection::Up,
    angle_spread: 25,
    record: &WeaponRecord { damage: 75, height_offset: 50, ..PIECE },
};

pub const OF_LOBBER: &Pieces = &Pieces {
    count: 5,
    speed: 20,
    speed_spread: 30,
    direction: PieceDirection::Back,
    angle_spread: 40,
    record: &WeaponRecord { damage: 15, ..PIECE },
};

/// Its pieces burn longer than others.
pub const OF_SPLITTING_WALKER: &Pieces = &Pieces {
    count: 5,
    speed: 35,
    speed_spread: 50,
    direction: PieceDirection::Up,
    angle_spread: 60,
    record: &WeaponRecord { damage: 60, fuse: Fuse::Always(10000), ..PIECE },
};

const PIECE: WeaponRecord = WeaponRecord { name: "piece", wind_share: 0, ..*LAUNCHER };

impl Pieces {
    /// The next piece of a body that goes off where it is, at this speed. It takes two random numbers.
    pub fn one(
        &self,
        position: Vector,
        velocity: Vector,
        random: &mut Random,
        frame: i32,
    ) -> Projectile {
        let speed = self.speed_by_chance(random.draw(frame));
        let angle = self.angle_by_chance(velocity, random.draw(frame));
        // An angle of 0 points up here, and a quarter turn to the right.
        let (across, up) = (angle.sin(), angle.cos());
        let start = Vector::new(across.times(START_ACROSS), -up.times(START_UP));
        let going = Vector::new(across.scaled_by(speed), -up.scaled_by(speed));
        Projectile::launch(self.record, NO_CHOICE, position + start, going.times(FULL_SPEED))
    }

    /// All its pieces, one after the other, as if each had room.
    #[cfg(test)]
    pub(crate) fn scatter(
        &self,
        position: Vector,
        velocity: Vector,
        random: &mut Random,
        frame: i32,
    ) -> Vec<Projectile> {
        (0..self.count).map(|_| self.one(position, velocity, random, frame)).collect()
    }

    fn speed_by_chance(&self, drawn: u32) -> Fixed {
        let speed = percent(self.speed);
        let spread = speed.fraction_of(self.speed_spread, 100);
        speed + spread.scaled_by(lower_half(drawn)) - spread
    }

    fn angle_by_chance(&self, velocity: Vector, drawn: u32) -> Angle {
        let chance = lower_half(drawn) - Fixed::ratio(1, 2);
        let aside = chance.fraction_of(self.angle_spread, 360);
        Angle::from_units(aside.units() + self.middle(velocity).units())
    }

    fn middle(&self, velocity: Vector) -> Angle {
        if self.direction == PieceDirection::Up {
            return Angle::ZERO;
        }
        let Vector { x, y } = velocity;
        let rises_or_falls = x.abs() < y.abs();
        Angle::from_degrees(match rises_or_falls {
            true if y >= Fixed::ZERO => 0,
            true => 180,
            false if x >= Fixed::ZERO => 270,
            false => 90,
        })
    }
}

/// A random number as a share, from 0 to just below 1.
fn lower_half(drawn: u32) -> Fixed {
    Fixed::from_units((drawn % 65536) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    #[test]
    fn the_speed_lies_around_the_one_of_the_record() {
        let speeds =
            |pieces: &Pieces| [0, 32768, 65535, 65536].map(|r| pieces.speed_by_chance(r).units());
        // 45 * 65536 / 100 is 29491.2, and 30 % of 29491 is 8847.3. 8847 * 65535 / 65536 is 8846.9.
        let (speed, spread) = (29491, 8847);
        let slowest = speed - spread;
        assert_eq!(speeds(OF_SPLITTER_5), [slowest, slowest + 4423, slowest + 8846, slowest]);
        // 19660.8 and 5898.2.
        assert_eq!(speeds(OF_SMALL_SPLITTER)[0], 19660 - 5898);
    }

    #[test]
    fn the_angle_lies_around_straight_up() {
        let angles = |pieces: &Pieces| {
            [0, 32767, 32768, 65535].map(|r| pieces.angle_by_chance(vector(9, -9), r).units())
        };
        // 32768 * 25 / 360 is 2275.6 and 32767 * 25 / 360 is 2275.5, both toward 0.
        assert_eq!(angles(OF_SPLITTER_5), [-2275, 0, 0, 2275]);
        // 32768 * 45 / 360 is 4096 exactly, and 32767 * 45 / 360 is 4095.9.
        assert_eq!(angles(OF_SMALL_SPLITTER), [-4096, 0, 0, 4095]);
    }

    #[test]
    fn the_pieces_of_the_lobber_fly_back_where_it_came_from() {
        let middle = |x, y| OF_LOBBER.middle(vector(x, y)).units();
        assert_eq!([middle(1, 2), middle(1, -2)], [0, 32768]);
        assert_eq!([middle(2, 1), middle(-2, 1)], [49152, 16384]);
        // As much to the side as down counts as to the side, and no speed at all as to the right.
        assert_eq!([middle(-2, 2), middle(2, -2), middle(0, 0)], [16384, 49152, 49152]);
        // It moved to the right, and its pieces go to the left.
        let pieces = OF_LOBBER.scatter(Vector::ZERO, vector(65536, 0), &mut Random::after(5), 700);
        assert!(pieces.iter().all(|piece| piece.velocity.x < Fixed::ZERO));
    }

    #[test]
    fn each_piece_starts_beside_the_body_on_its_way() {
        let position = vector(6553600, 13107200);
        let mut random = Random::after(123456789);
        let mut drawn = random;
        let pieces = OF_SPLITTER_5.scatter(position, Vector::ZERO, &mut random, 400);
        assert_eq!(pieces.len(), 5);
        for piece in pieces {
            // First the speed and then the angle, piece after piece.
            let speed = OF_SPLITTER_5.speed_by_chance(drawn.draw(400));
            let angle = OF_SPLITTER_5.angle_by_chance(Vector::ZERO, drawn.draw(400));
            let (sin, cos) = (angle.sin().units(), angle.cos().units());
            assert_eq!(piece.position, vector(6553600 + 8 * sin, 13107200 - 20 * cos));
            let part = |share: i32| Fixed::from_units(share).scaled_by(speed).units();
            assert_eq!(piece.velocity, vector(part(sin) * 24, -(part(cos) * 24)));
            assert_eq!((piece.record.name, piece.fuse, piece.record.damage), ("piece", 9000, 75));
            assert_eq!((piece.record.wind_share, piece.record.pieces), (0, None));
        }
        // The next one to draw anything goes on after ten draws.
        assert_eq!(random, drawn);
    }
}
