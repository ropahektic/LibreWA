//! The shapes of bodies, in whole pixels round the pixel their position lies in.
//!
//! Rules: specs/01-land-and-shapes.md.

use crate::vector::Vector;
use std::ops::RangeInclusive;

/// From `top` downward (seen from the anchor pixel), each row reaches as many pixels to either side
/// of the anchor column as `half_widths` says.
#[derive(Debug)]
pub struct Outline {
    top: i32,
    half_widths: &'static [i32],
}

pub const CHARACTER: Outline =
    Outline { top: -9, half_widths: &[3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 3, 3, 3, 2, 2, 2] };
pub const PROJECTILE: Outline = Outline { top: -2, half_widths: &[3; 5] };
pub const PIXEL: Outline = Outline { top: 0, half_widths: &[0] };
/// Traps and graves have the shape of a projectile.
pub const TRAP: Outline = PROJECTILE;
pub const GRAVE: Outline = PROJECTILE;
pub const KEG: Outline = Outline {
    top: -15,
    half_widths: &[
        10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 9, 8,
        7, 6, 5, 4,
    ],
};

impl Outline {
    /// The rows of a body at `position`, each with the columns it fills.
    pub fn rows(&self, position: Vector) -> impl Iterator<Item = (i32, RangeInclusive<i32>)> + '_ {
        let (column, top) = (position.x.pixel(), position.y.pixel().wrapping_add(self.top));
        let columns = move |&half: &i32| column.wrapping_sub(half)..=column.wrapping_add(half);
        (0..).map(move |down| top.wrapping_add(down)).zip(self.half_widths.iter().map(columns))
    }

    /// Whether a body at `position` and another one share a pixel.
    pub fn meets(&self, position: Vector, other: &Outline, other_position: Vector) -> bool {
        self.rows(position).any(|(row, columns)| {
            other.rows(other_position).any(|(other_row, other_columns)| {
                row == other_row
                    && columns.start() <= other_columns.end()
                    && other_columns.start() <= columns.end()
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_projectile_meets_a_character_where_both_have_a_pixel() {
        let character = Vector::ZERO.offset_pixels(521, 102);
        let meets = |column, row| {
            PROJECTILE.meets(Vector::ZERO.offset_pixels(column, row), &CHARACTER, character)
        };
        // Beside the widest rows of the character, 4 + 3 pixels away at most.
        assert!(meets(528, 99) && !meets(529, 99));
        assert!(meets(514, 99) && !meets(513, 99));
        // Above its top row, and below its bottom row.
        assert!(meets(521, 91) && !meets(521, 90));
        assert!(meets(521, 110) && !meets(521, 111));
    }
}
