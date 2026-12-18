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
    /// Rows end this many pixels short of their half width on the right.
    right_short: i32,
}

pub const CHARACTER: Outline = Outline {
    top: -9,
    half_widths: &[3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 3, 3, 3, 2, 2, 2],
    right_short: 0,
};
pub const PROJECTILE: Outline = Outline { top: -2, half_widths: &[3; 5], right_short: 0 };
pub const PIXEL: Outline = Outline { top: 0, half_widths: &[0], right_short: 0 };
/// Traps and graves have the shape of a projectile.
pub const TRAP: Outline = PROJECTILE;
pub const GRAVE: Outline = PROJECTILE;
pub const KEG: Outline = Outline {
    top: -15,
    half_widths: &[
        10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 9, 8,
        7, 6, 5, 4,
    ],
    right_short: 0,
};

/// A box: 29 rows, the first and the last one 22 pixels wide and the others 24, from 11 or 12 pixels left
/// of its column.
pub const BOX: Outline = Outline { top: -19, half_widths: &BOX_HALF_WIDTHS, right_short: 1 };
const BOX_HALF_WIDTHS: [i32; 29] = {
    let mut rows = [12; 29];
    (rows[0], rows[28]) = (11, 11);
    rows
};

impl Outline {
    /// The rows of a body at `position`, each with the columns it fills.
    pub fn rows(&self, position: Vector) -> impl Iterator<Item = (i32, RangeInclusive<i32>)> + '_ {
        let (column, top) = (position.x.pixel(), position.y.pixel().wrapping_add(self.top));
        let right_short = self.right_short;
        let columns = move |&half: &i32| {
            column.wrapping_sub(half)..=column.wrapping_add(half).wrapping_sub(right_short)
        };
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
