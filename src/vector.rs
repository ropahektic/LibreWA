//! Points and speeds in the plane. x grows to the right, y grows downward.
//!
//! Rules: specs/00-conventions.md; lengths in specs/07-blast.md.

use crate::fixed::Fixed;
use std::ops::{Add, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vector {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    pub fn other(self) -> Axis {
        match self {
            Axis::Horizontal => Axis::Vertical,
            Axis::Vertical => Axis::Horizontal,
        }
    }
}

impl Vector {
    pub const ZERO: Vector = Vector::new(Fixed::ZERO, Fixed::ZERO);

    pub const fn new(x: Fixed, y: Fixed) -> Vector {
        Vector { x, y }
    }

    pub fn is_zero(self) -> bool {
        self == Vector::ZERO
    }

    /// The component on one axis.
    pub fn on(self, axis: Axis) -> Fixed {
        match axis {
            Axis::Horizontal => self.x,
            Axis::Vertical => self.y,
        }
    }

    /// The same vector with the component on one axis replaced.
    pub fn with(self, axis: Axis, value: Fixed) -> Vector {
        match axis {
            Axis::Horizontal => Vector::new(value, self.y),
            Axis::Vertical => Vector::new(self.x, value),
        }
    }

    /// This point moved by whole pixels.
    pub fn offset_pixels(self, right: i32, down: i32) -> Vector {
        self + Vector::new(Fixed::from_pixels(right), Fixed::from_pixels(down))
    }

    pub fn same_pixel(self, other: Vector) -> bool {
        self.x.pixel() == other.x.pixel() && self.y.pixel() == other.y.pixel()
    }

    pub fn scaled_by(self, factor: Fixed) -> Vector {
        Vector::new(self.x.scaled_by(factor), self.y.scaled_by(factor))
    }

    pub fn times(self, count: i32) -> Vector {
        Vector::new(self.x.times(count), self.y.times(count))
    }

    pub fn saturating_add(self, other: Vector) -> Vector {
        Vector::new(self.x.saturating_add(other.x), self.y.saturating_add(other.y))
    }

    /// The vector with neither component further from 0 than `cap`, if there is one.
    pub fn limited_to(self, cap: Option<Fixed>) -> Vector {
        cap.map_or(self, |cap| Vector::new(self.x.clamp(-cap, cap), self.y.clamp(-cap, cap)))
    }

    /// The length, up to 1 % too short. Blasts and shots from the rope are measured like this, and
    /// an exact length would give other speeds.
    pub fn coarse_length(self) -> Fixed {
        let square = |part: Fixed| u64::from(part.units().unsigned_abs()).pow(2);
        let length = coarse_square_root(square(self.x) + square(self.y));
        Fixed::from_units(i32::try_from(length).unwrap_or(i32::MAX))
    }

    /// The direction of a vector of this `length`, as a vector of length 1. A length of 0 has none.
    pub fn divided_by_length(self, length: Fixed) -> Vector {
        if length == Fixed::ZERO {
            return Vector::ZERO;
        }
        Vector::new(self.x.divided_by(length), self.y.divided_by(length))
    }
}

/// The square root of the 15 highest bits of a number, moved back to where they belong.
fn coarse_square_root(value: u64) -> u64 {
    const KEPT_BITS: i32 = 15;
    if value == 0 {
        return 0;
    }
    let dropped_bits = value.ilog2() as i32 + 1 - KEPT_BITS;
    let kept = shifted(value, -dropped_bits);
    // Half of an odd number of bits cannot be moved back, so one of them stays in the root.
    let root = (kept << (dropped_bits & 1)).isqrt();
    shifted(root, dropped_bits >> 1)
}

/// Shifted to the left, or to the right by a negative number of bits.
fn shifted(value: u64, bits: i32) -> u64 {
    if bits >= 0 {
        value << bits
    } else {
        value >> -bits
    }
}

impl Add for Vector {
    type Output = Vector;
    fn add(self, other: Vector) -> Vector {
        Vector::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Vector {
    type Output = Vector;
    fn sub(self, other: Vector) -> Vector {
        Vector::new(self.x - other.x, self.y - other.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coarse_roots_keep_about_eight_bits() {
        // The examples of specs/07, "Lengths": an even and an odd number of dropped bits.
        assert_eq!(coarse_square_root(296556641113), 540672);
        assert_eq!(coarse_square_root(36546090388730), 6029312);
        assert_eq!([0, 1, 2, 3, 4, 8, 9].map(coarse_square_root), [0, 1, 1, 1, 2, 2, 3]);
        assert_eq!(coarse_square_root(1 << 62), 1 << 31);
    }

    #[test]
    fn coarse_roots_are_never_too_long_and_at_most_one_percent_short() {
        for value in (1_u64..60).flat_map(|bits| [(1 << bits) + 1, (3 << bits) - 1, 5 << bits]) {
            let (root, exact) = (coarse_square_root(value), value.isqrt());
            assert!(root <= exact && root + exact / 100 + 1 >= exact, "{value}");
        }
    }

    #[test]
    fn directions_have_length_one() {
        let offset = Vector::new(Fixed::from_units(-524288), Fixed::from_units(147237));
        let direction = offset.divided_by_length(offset.coarse_length());
        assert_eq!((direction.x.units(), direction.y.units()), (-63550, 17846));
        assert_eq!(Vector::ZERO.divided_by_length(Fixed::ZERO), Vector::ZERO);
    }
}
