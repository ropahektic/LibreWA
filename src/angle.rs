//! Angles and their sines, from a table, because floating-point sines differ between machines.
//!
//! Rules: specs/00-conventions.md.

use crate::fixed::Fixed;
use std::ops::{Add, Neg, Sub};

/// An angle in 1/65536 of a full turn: 16384 is a quarter turn. May run past a full turn or below
/// zero; the sine of such an angle is that of the same direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Angle(i32);

/// How far a point at distance 1.0 travels in a full turn: two pi, rounded down.
pub const FULL_TURN_LENGTH: Fixed = Fixed::from_units(411774);

/// The table divides a full turn into this many steps.
const STEPS_PER_TURN: i32 = 1024;
const STEPS_PER_QUARTER: i32 = STEPS_PER_TURN / 4;
/// The low bits of an angle say how far it lies between two table steps.
const BITS_BETWEEN_STEPS: u32 = 6;
const UNITS_PER_STEP: i32 = 1 << BITS_BETWEEN_STEPS;

impl Angle {
    pub const ZERO: Angle = Angle(0);
    pub const QUARTER_TURN: Angle = Angle(16384);
    pub const HALF_TURN: Angle = Angle(32768);
    pub const FULL_TURN: Angle = Angle(65536);

    /// This part of a full turn, rounded down to the next unit.
    pub const fn of_turn(numerator: i32, denominator: i32) -> Angle {
        Angle(Fixed::ratio(numerator, denominator).units())
    }

    pub const fn from_degrees(degrees: i32) -> Angle {
        Angle::of_turn(degrees, 360)
    }

    pub const fn from_units(units: i32) -> Angle {
        Angle(units)
    }

    pub const fn units(self) -> i32 {
        self.0
    }

    /// This angle after a part (or a multiple) of a full turn. Full turns add up, they are not
    /// taken off.
    pub fn turned_by(self, turns: Fixed) -> Angle {
        Angle(self.0.wrapping_add(turns.units()))
    }

    /// The same direction as an angle from 0 up to just below a full turn.
    pub fn within_one_turn(self) -> Angle {
        Angle(self.0 & (Angle::FULL_TURN.0 - 1))
    }

    pub fn sin(self) -> Fixed {
        self.interpolate(table_sine)
    }

    pub fn cos(self) -> Fixed {
        self.interpolate(|step| table_sine(step + STEPS_PER_QUARTER))
    }

    /// The direction of (x, y), from +y toward +x, so that its sine goes with x and its cosine with y. It
    /// is worked out with a polynomial in the ratio of the smaller part to the larger, not with the table,
    /// and comes out from 0 up to just below a full turn. Too short a vector points to 0.
    pub fn of_direction(x: Fixed, y: Fixed) -> Angle {
        if x.abs().units() + y.abs().units() < SHORTEST_DIRECTION {
            return Angle::ZERO;
        }
        let from_x_axis = |angle: i32| {
            let start = if x >= Fixed::ZERO { 0 } else { -Angle::HALF_TURN.0 };
            (start + Angle::QUARTER_TURN.0 - angle).rem_euclid(Angle::FULL_TURN.0)
        };
        let units = if y.abs() < x.abs() {
            from_x_axis(angle_of_slope(y.divided_by(x)))
        } else if y >= Fixed::ZERO {
            angle_of_slope(x.divided_by(y))
        } else {
            (angle_of_slope(x.divided_by(y)) + Angle::HALF_TURN.0).rem_euclid(Angle::FULL_TURN.0)
        };
        Angle(units)
    }

    /// Reads the table at this angle, in a straight line between neighbouring entries.
    fn interpolate(self, table: impl Fn(i32) -> Fixed) -> Fixed {
        let step = (self.0 >> BITS_BETWEEN_STEPS) & (STEPS_PER_TURN - 1);
        let between = Fixed::ONE.fraction_of(self.0 & (UNITS_PER_STEP - 1), UNITS_PER_STEP);
        let (here, next) = (table(step), table(step + 1));
        here + (next - here).scaled_by(between)
    }
}

impl Add for Angle {
    type Output = Angle;
    fn add(self, other: Angle) -> Angle {
        Angle(self.0.wrapping_add(other.0))
    }
}

impl Sub for Angle {
    type Output = Angle;
    fn sub(self, other: Angle) -> Angle {
        Angle(self.0.wrapping_sub(other.0))
    }
}

impl Neg for Angle {
    type Output = Angle;
    fn neg(self) -> Angle {
        Angle(self.0.wrapping_neg())
    }
}

/// Shorter vectors than this, along both axes together, have no direction.
const SHORTEST_DIRECTION: i32 = 6;

/// The angle whose tangent is this slope, from 0 up to just below a full turn. Slopes steeper than 1 are
/// turned round into the flatter ones that the polynomial is good for.
fn angle_of_slope(slope: Fixed) -> i32 {
    let angle = if slope > Fixed::ONE {
        Angle::QUARTER_TURN.0 - arc_tangent(Fixed::ONE.divided_by(slope))
    } else if slope < -Fixed::ONE {
        -Angle::QUARTER_TURN.0 - arc_tangent(Fixed::ONE.divided_by(slope))
    } else {
        arc_tangent(slope)
    };
    angle.rem_euclid(Angle::FULL_TURN.0)
}

/// The angle of a slope from -1 to 1 by a polynomial in its square, in units of a full turn.
fn arc_tangent(slope: Fixed) -> i32 {
    const TERMS: [i32; 5] = [1365, -5579, 11805, -21646, 65527];
    let square = slope.scaled_by(slope);
    let sum = TERMS[1..].iter().fold(Fixed::from_units(TERMS[0]), |sum, &term| {
        sum.scaled_by(square) + Fixed::from_units(term)
    });
    sum.scaled_by(slope).divided_by(FULL_TURN_LENGTH).units()
}

/// The sine after `step` table steps. One quarter wave is stored; the others mirror it.
fn table_sine(step: i32) -> Fixed {
    let step = step & (STEPS_PER_TURN - 1);
    let half_turn = STEPS_PER_TURN / 2;
    let in_half = step % half_turn;
    let in_quarter = if in_half <= STEPS_PER_QUARTER { in_half } else { half_turn - in_half };
    let size = Fixed::from_units(QUARTER_SINE[in_quarter as usize]);
    if step < half_turn {
        size
    } else {
        -size
    }
}

/// 65536 times the sine of i / 1024 of a turn, cut off (not rounded) to a whole number.
#[rustfmt::skip]
const QUARTER_SINE: [i32; STEPS_PER_QUARTER as usize + 1] = [
    0, 402, 804, 1206, 1608, 2010, 2412, 2814, 3215, 3617,
    4018, 4420, 4821, 5222, 5622, 6023, 6423, 6823, 7223, 7623,
    8022, 8421, 8819, 9218, 9616, 10013, 10410, 10807, 11204, 11600,
    11995, 12390, 12785, 13179, 13573, 13966, 14359, 14751, 15142, 15533,
    15923, 16313, 16702, 17091, 17479, 17866, 18253, 18638, 19024, 19408,
    19792, 20175, 20557, 20938, 21319, 21699, 22078, 22456, 22833, 23210,
    23586, 23960, 24334, 24707, 25079, 25450, 25820, 26189, 26557, 26925,
    27291, 27656, 28020, 28383, 28745, 29105, 29465, 29824, 30181, 30538,
    30893, 31247, 31600, 31952, 32302, 32651, 32999, 33346, 33692, 34036,
    34379, 34721, 35061, 35400, 35738, 36074, 36409, 36743, 37075, 37406,
    37736, 38064, 38390, 38716, 39039, 39362, 39682, 40002, 40319, 40636,
    40950, 41263, 41575, 41885, 42194, 42501, 42806, 43110, 43412, 43712,
    44011, 44308, 44603, 44897, 45189, 45480, 45768, 46055, 46340, 46624,
    46906, 47186, 47464, 47740, 48015, 48288, 48558, 48828, 49095, 49360,
    49624, 49886, 50146, 50403, 50660, 50914, 51166, 51416, 51665, 51911,
    52155, 52398, 52639, 52877, 53114, 53348, 53581, 53811, 54040, 54266,
    54491, 54713, 54933, 55152, 55368, 55582, 55794, 56004, 56212, 56417,
    56621, 56822, 57022, 57219, 57414, 57606, 57797, 57986, 58172, 58356,
    58538, 58718, 58895, 59070, 59243, 59414, 59583, 59749, 59913, 60075,
    60235, 60392, 60547, 60700, 60850, 60998, 61144, 61288, 61429, 61568,
    61705, 61839, 61971, 62100, 62228, 62353, 62475, 62596, 62714, 62829,
    62942, 63053, 63162, 63268, 63371, 63473, 63571, 63668, 63762, 63854,
    63943, 64030, 64115, 64197, 64276, 64353, 64428, 64501, 64571, 64638,
    64703, 64766, 64826, 64884, 64939, 64992, 65043, 65091, 65136, 65179,
    65220, 65258, 65294, 65327, 65358, 65386, 65412, 65436, 65457, 65475,
    65491, 65505, 65516, 65524, 65531, 65534, 65536,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn sin(units: i32) -> i32 {
        Angle::from_units(units).sin().units()
    }

    fn cos(units: i32) -> i32 {
        Angle::from_units(units).cos().units()
    }

    #[test]
    fn sine_curve_has_the_specified_entries() {
        let sine = |step| table_sine(step).units();
        assert_eq!([sine(1), sine(85), sine(128), sine(255)], [402, 32651, 46340, 65534]);
        assert_eq!([sine(256), sine(512), sine(1024)], [65536, 0, 0]);
        assert_eq!((0..=1024).map(|step| sine(step).abs()).sum::<i32>(), 42722232);
    }

    /// The formula of specs/00, "Sine and cosine". Floating point is fine here: the simulation only
    /// ever reads the numbers that this checks.
    #[test]
    fn every_entry_of_the_sine_curve_follows_the_formula() {
        for step in 0..=STEPS_PER_TURN {
            let turn = f64::from(step) / f64::from(STEPS_PER_TURN);
            let exact = 65536.0 * (2.0 * std::f64::consts::PI * turn).sin();
            assert_eq!(table_sine(step).units(), exact.trunc() as i32, "entry {step}");
        }
    }

    #[test]
    fn sines_between_table_entries() {
        assert_eq!(sin(16384), 65536);
        assert_eq!((cos(10922), sin(10922)), (32770, 56752));
        assert_eq!(cos(14563), 11383);
        assert_eq!(sin(15728), 65405);
    }

    fn direction(x: i32, y: i32) -> i32 {
        Angle::of_direction(Fixed::from_units(x), Fixed::from_units(y)).units()
    }

    #[test]
    fn a_direction_is_measured_from_down_toward_the_right() {
        // specs/10, "Block S", angle(x, y).
        let one = 65536;
        assert_eq!(
            [direction(0, one), direction(one, 0), direction(0, -one), direction(-one, 0)],
            [0, 16384, 32768, 49152]
        );
        // At 45 degrees the polynomial gives 51472, and 51472 / 411774 is exactly 8192 / 65536.
        assert_eq!(
            [direction(one, one), direction(one, -one), direction(-one, -one)],
            [8192, 24576, 40960]
        );
        assert_eq!(direction(-one, one), 57344);
        assert_eq!([direction(3, 2), direction(-3, -2), direction(6, 0)], [0, 0, 16384]);
    }

    #[test]
    fn steep_and_flat_directions_come_from_the_same_polynomial() {
        // 2 to 1: the slope 1/2 gives 4836 from the axis of the larger part.
        let flat = direction(2 * 65536, 65536);
        let steep = direction(65536, 2 * 65536);
        assert_eq!(flat + steep, 16384);
        assert!((4800..4860).contains(&steep), "{steep}");
    }

    #[test]
    fn negative_angles_are_the_same_direction_a_turn_later() {
        assert_eq!(sin(-100), -629);
        assert_eq!(sin(65436), -629);
    }
}
