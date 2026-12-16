//! What is left of a character: a stone that jumps up, falls and stays where it lands.
//!
//! Rules: specs/08-bodies-after-the-shot.md.

use crate::fixed::Fixed;
use crate::land::Land;
use crate::outline::CHARACTER;
use crate::rules::Rules;
use crate::sweep::move_until_contact;
use crate::vector::Vector;

/// The speed it starts with, upward.
const RISE: Fixed = Fixed::from_pixels(-2);

/// Nothing but land is in the way of a grave, and a grave is in nobody's way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grave {
    pub position: Vector,
    /// Pixels per frame.
    pub velocity: Vector,
    /// It lies on land. If that goes away, it falls on.
    pub resting: bool,
}

impl Grave {
    pub fn rising_from(position: Vector) -> Grave {
        Grave { position, velocity: Vector::new(Fixed::ZERO, RISE), resting: false }
    }

    /// Moves through one frame. A grave stops at whatever it touches.
    pub fn fly(&mut self, land: &Land, rules: &Rules) {
        let is_blocked = |place| land.overlaps(&CHARACTER, place);
        self.resting = self.velocity.is_zero() && is_blocked(self.position.offset_pixels(0, 1));
        if self.resting {
            return;
        }
        self.velocity.y += rules.gravity;
        let obstacle_at = |place| is_blocked(place).then_some(());
        let mut time_left = Fixed::ONE;
        if move_until_contact(&mut self.position, self.velocity, &mut time_left, obstacle_at)
            .is_some()
        {
            self.velocity = Vector::ZERO;
        }
        self.velocity = self.velocity.limited_to(rules.speed_cap);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::tests::{flat_floor, land_where};

    fn at(row: i32) -> Vector {
        Vector::ZERO.offset_pixels(100, row)
    }

    #[test]
    fn a_grave_rises_falls_and_stays() {
        let (land, rules) = (flat_floor(), Rules::default());
        let mut grave = Grave::rising_from(at(150));
        let mut rows = Vec::new();
        while !grave.resting {
            grave.fly(&land, &rules);
            rows.push(grave.position.y.pixel());
        }
        // 2 pixels a frame upward, less 0.24 each frame, take it up by 7.36 pixels.
        assert_eq!(rows.iter().min(), Some(&142));
        assert_eq!((grave.position.y.pixel(), grave.velocity), (170, Vector::ZERO));

        let hollow = land_where(|_, row| row >= 187);
        grave.fly(&hollow, &rules);
        assert!(!grave.resting && grave.velocity.y > Fixed::ZERO);
    }

    #[test]
    fn a_ceiling_only_stops_the_rise() {
        let cave = land_where(|_, row| row <= 137 || row >= 177);
        let mut grave = Grave::rising_from(at(148));
        for _ in 0..100 {
            grave.fly(&cave, &Rules::default());
        }
        assert!(grave.resting);
        assert_eq!(grave.position.y.pixel(), 170);
    }
}
