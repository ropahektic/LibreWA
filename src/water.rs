//! What water does to the speed of a body: it slows it down and pulls it under, or throws it back.
//!
//! Rules: specs/02-flight-and-contact.md, "Water"; specs/06-projectile.md for the projectile.

use crate::fixed::Fixed;
use crate::vector::Vector;

/// The downward speed that water gives in a frame, in place of gravity: 19660.
const SINKING: Fixed = Fixed::ratio(3, 10);
/// What is left of the speed along the water after skipping off it: 52428.
const KEPT_BY_SKIM: Fixed = Fixed::ratio(8, 10);
/// What skips off the water is faster than this along it, and slower than the other up or down.
const LEAST_SKIMMING_SPEED: Fixed = Fixed::from_pixels(6);
const FASTEST_SKIMMING_FALL: Fixed = Fixed::from_pixels(8);

/// The speed after a frame in water that leaves `damping` of it.
pub fn sunk(velocity: Vector, damping: Fixed) -> Vector {
    let slowed = velocity.scaled_by(damping);
    Vector::new(slowed.x, slowed.y + SINKING)
}

/// The speed of a body that skips off the water, if it comes in fast and flat enough. The smaller
/// its skim factor, the flatter it has to come in; with 0 it never skips.
pub fn skimmed(velocity: Vector, skim_factor: Fixed) -> Option<Vector> {
    let Vector { x, y } = velocity;
    let flat = y.abs().times(3) < x.scaled_by(skim_factor).abs();
    let skims = flat && y.abs() < FASTEST_SKIMMING_FALL && x.abs() > LEAST_SKIMMING_SPEED;
    skims.then(|| Vector::new(x.scaled_by(KEPT_BY_SKIM), -y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    #[test]
    fn only_what_is_fast_and_flat_skips() {
        let skips = |x, y, factor| skimmed(vector(x, y), Fixed::from_units(factor)).is_some();
        // 10 pixels a frame times a factor of 40000 is 400000, which 3 * 133333 stays below.
        assert!(skips(655360, 133333, 40000) && !skips(655360, 133334, 40000));
        assert!(skips(-655360, -133333, 40000) && !skips(-655360, -133334, 40000));
        assert!(skips(393217, 0, 65536) && !skips(393216, 0, 65536));
        assert!(skips(2097152, 524287, 65536) && !skips(2097152, 524288, 65536));
        assert!(!skips(2097152, 0, 0));
    }
}
