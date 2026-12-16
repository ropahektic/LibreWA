//! Fixed-point numbers with 16 fraction bits: 65536 is one pixel, or the factor 1.0.
//!
//! Rules: specs/00-conventions.md.

use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

const FRACTION_BITS: u32 = 16;
const FRACTION_MASK: i32 = 0xFFFF;

/// A position, speed or factor. Additions wrap round on overflow.
///
/// There is deliberately no `*` or `/`: products and quotients round in different directions, and
/// which one a rule uses is visible in the last digit. See [`Fixed::scaled_by`],
/// [`Fixed::divided_by`] and [`Fixed::fraction_of`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fixed(i32);

impl Fixed {
    pub const ZERO: Fixed = Fixed(0);
    /// The factor 1.0.
    pub const ONE: Fixed = Fixed(1 << FRACTION_BITS);
    /// The length of one pixel.
    pub const PIXEL: Fixed = Fixed::ONE;

    /// The number stored as `units` (65536 units make 1.0).
    pub const fn from_units(units: i32) -> Fixed {
        Fixed(units)
    }

    pub const fn units(self) -> i32 {
        self.0
    }

    /// A number that is meant as a fraction, such as 96 / 100, rounded down to the next unit.
    pub const fn ratio(numerator: i32, denominator: i32) -> Fixed {
        Fixed::ONE.fraction_of(numerator, denominator)
    }

    pub const fn from_pixels(pixels: i32) -> Fixed {
        Fixed(pixels.wrapping_mul(1 << FRACTION_BITS))
    }

    /// The whole pixel this coordinate lies in. Rounds down, so -0.5 is in pixel -1.
    pub const fn pixel(self) -> i32 {
        self.0 >> FRACTION_BITS
    }

    /// The part after the point, always from 0.0 up to just below 1.0.
    pub const fn fraction(self) -> Fixed {
        Fixed(self.0 & FRACTION_MASK)
    }

    /// The smallest coordinate that lies in the same pixel.
    pub const fn first_in_pixel(self) -> Fixed {
        Fixed(self.0 & !FRACTION_MASK)
    }

    /// The largest coordinate that lies in the same pixel.
    pub const fn last_in_pixel(self) -> Fixed {
        Fixed(self.0 | FRACTION_MASK)
    }

    pub const fn abs(self) -> Fixed {
        Fixed(self.0.wrapping_abs())
    }

    /// `self` times a factor, rounded down.
    ///
    /// Rounding down makes this lopsided: scaling -100000 by 0.96 is not minus the result of
    /// scaling 100000. "Negate, then scale" and "scale, then negate" are different rules.
    pub const fn scaled_by(self, factor: Fixed) -> Fixed {
        Fixed(((self.0 as i64 * factor.0 as i64) >> FRACTION_BITS) as i32)
    }

    /// `self` divided by a factor, rounded toward zero.
    pub const fn divided_by(self, divisor: Fixed) -> Fixed {
        Fixed((((self.0 as i64) << FRACTION_BITS) / divisor.0 as i64) as i32)
    }

    /// `self` times the plain fraction `numerator / denominator`: multiplied first, then divided
    /// rounding toward zero.
    pub const fn fraction_of(self, numerator: i32, denominator: i32) -> Fixed {
        Fixed(self.0.wrapping_mul(numerator) / denominator)
    }

    /// `self` times a whole number. Exact.
    pub const fn times(self, count: i32) -> Fixed {
        Fixed(self.0.wrapping_mul(count))
    }

    /// Addition that stops at the ends of the number range instead of wrapping round.
    pub const fn saturating_add(self, other: Fixed) -> Fixed {
        Fixed(self.0.saturating_add(other.0))
    }
}

impl Add for Fixed {
    type Output = Fixed;
    fn add(self, other: Fixed) -> Fixed {
        Fixed(self.0.wrapping_add(other.0))
    }
}

impl AddAssign for Fixed {
    fn add_assign(&mut self, other: Fixed) {
        *self = *self + other;
    }
}

impl Sub for Fixed {
    type Output = Fixed;
    fn sub(self, other: Fixed) -> Fixed {
        Fixed(self.0.wrapping_sub(other.0))
    }
}

impl SubAssign for Fixed {
    fn sub_assign(&mut self, other: Fixed) {
        *self = *self - other;
    }
}

impl Neg for Fixed {
    type Output = Fixed;
    fn neg(self) -> Fixed {
        Fixed(self.0.wrapping_neg())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(units: i32) -> Fixed {
        Fixed::from_units(units)
    }

    #[test]
    fn scaling_rounds_down() {
        assert_eq!(fixed(15728).scaled_by(Fixed::ONE), fixed(15728));
        assert_eq!(fixed(-1).scaled_by(fixed(32768)), fixed(-1));
        assert_eq!(fixed(100000).scaled_by(fixed(62914)), fixed(95999));
        assert_eq!(fixed(-100000).scaled_by(fixed(62914)), fixed(-96000));
    }

    #[test]
    fn dividing_rounds_toward_zero() {
        assert_eq!(fixed(-65536).divided_by(fixed(196608)), fixed(-21845));
    }

    #[test]
    fn plain_fractions_round_toward_zero() {
        assert_eq!(fixed(-7).fraction_of(1, 2), fixed(-3));
        assert_eq!(fixed(-55593).fraction_of(1, 2), fixed(-27796));
    }

    #[test]
    fn a_coordinate_lies_in_the_pixel_at_or_below_it() {
        assert_eq!(fixed(-32768).pixel(), -1);
        assert_eq!(fixed(11206655).pixel(), 170);
        assert_eq!(fixed(11206655).first_in_pixel(), Fixed::from_pixels(170));
        assert_eq!(Fixed::from_pixels(170).last_in_pixel(), fixed(11206655));
    }
}
