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
/// The skim factor of every character: 131072.
pub const CHARACTER_SKIM: Fixed = Fixed::ratio(2, 1);
/// A projectile has to come in twice as flat.
pub const PROJECTILE_SKIM: Fixed = Fixed::ONE;

/// The speed after a frame in water that leaves `damping` of it.
pub fn sunk(velocity: Vector, damping: Fixed) -> Vector {
    let slowed = velocity.scaled_by(damping);
    Vector::new(slowed.x, slowed.y + SINKING)
}

/// The speed of a body that skips off the water, if it comes in fast and flat enough. The smaller
/// its skim factor, the flatter it has to come in.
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
        let skips = |x, y, factor| skimmed(vector(x, y), factor).is_some();
        // Twice 600000 is 3 * 400000, and once 600000 is 3 * 200000: just too steep.
        for (factor, too_steep) in [(CHARACTER_SKIM, 400000), (PROJECTILE_SKIM, 200000)] {
            assert!(skips(600000, too_steep - 1, factor) && !skips(600000, too_steep, factor));
            assert!(skips(-600000, 1 - too_steep, factor) && !skips(-600000, -too_steep, factor));
            assert!(skips(393217, 0, factor) && !skips(393216, 0, factor));
            assert!(skips(-393217, 0, factor) && !skips(-393216, 0, factor));
            assert!(skips(2097152, 524287, factor) && !skips(2097152, 524288, factor));
        }
    }

    #[test]
    fn every_skip_keeps_four_fifths_of_the_speed() {
        // The characters of specs/02, "Measured", that skipped twice in a row.
        for speeds in [[530868, 424687, 339744], [819200, 655350, 524272]] {
            for pair in speeds.windows(2) {
                let skipped = skimmed(vector(pair[0], 1000), CHARACTER_SKIM);
                assert_eq!(skipped, Some(vector(pair[1], -1000)));
            }
        }
    }
}
