//! The ground, the question the movement asks about it (can a body be here?), and holes in it.
//!
//! Rules: specs/01-land-and-shapes.md; holes in specs/07-blast.md.

use crate::fixed::Fixed;
use crate::outline::{Outline, CHARACTER};
use crate::vector::Vector;
use std::ops::Range;

/// Nobody's anchor gets above this height while the roof is on.
const ROOF_HEIGHT: Fixed = Fixed::from_pixels(17);
/// How far the roof sticks out on both sides of the map.
const ROOF_OVERHANG: i32 = 4;

/// An invisible ceiling along the top of the map, for characters only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roof {
    /// Over the map and a few pixels beyond its sides.
    OverMap,
    /// However far out a character gets.
    Endless,
}

/// A grid of solid and empty pixels. Everything outside the grid is empty: there are no walls at
/// the sides and no floor below.
///
/// Only a window of the grid is stored; the rest of the map counts as empty too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Land {
    width: i32,
    height: i32,
    window_columns: Range<i32>,
    window_rows: Range<i32>,
    /// The window's pixels, row by row from its top-left corner.
    solid: Vec<bool>,
    roof: Option<Roof>,
    /// Only pixels in these columns and rows can be removed.
    carvable_columns: Range<i32>,
    carvable_rows: Range<i32>,
}

impl Land {
    /// An empty map of `width` by `height` pixels, without a roof.
    pub fn empty(width: i32, height: i32) -> Land {
        Land {
            width,
            height,
            window_columns: 0..0,
            window_rows: 0..0,
            solid: Vec::new(),
            roof: None,
            carvable_columns: 0..width,
            carvable_rows: 0..height,
        }
    }

    /// Fills in the part of the map that starts at pixel (`left`, `top`) and is `window_width`
    /// pixels wide. `solid` holds its pixels row by row.
    pub fn with_window(self, left: i32, top: i32, window_width: i32, solid: Vec<bool>) -> Land {
        let window_height = if window_width == 0 { 0 } else { solid.len() as i32 / window_width };
        Land {
            window_columns: left..left + window_width,
            window_rows: top..top + window_height,
            solid,
            ..self
        }
    }

    pub fn with_roof(self, roof: Option<Roof>) -> Land {
        Land { roof, ..self }
    }

    /// Protects everything outside these columns and rows from blasts. Empty ranges protect all.
    pub fn carvable_in(self, columns: Range<i32>, rows: Range<i32>) -> Land {
        Land { carvable_columns: columns, carvable_rows: rows, ..self }
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    /// Empties a disc of pixels, as far as they can be removed. Its widest row goes `radius - 1`
    /// pixels to either side of the center.
    pub fn remove_disc(&mut self, center_column: i32, center_row: i32, radius: i32) {
        for out in 0..radius {
            let half_width = (radius * (radius + 1) - out * (out + 1)).isqrt();
            let columns = center_column - half_width + 1..center_column + half_width;
            for row in [center_row - out, center_row + out] {
                self.remove_from_row(row, columns.clone());
            }
        }
    }

    /// Makes one pixel solid, if it is on the map. What has been taken away before can be filled again.
    pub fn fill(&mut self, column: i32, row: i32) {
        if self.is_on_map(column, row) {
            if let Some(index) = self.stored_index(column, row) {
                self.solid[index] = true;
            }
        }
    }

    /// Empties one pixel, if it can be removed.
    pub fn remove_pixel(&mut self, column: i32, row: i32) {
        self.remove_from_row(row, column..column + 1);
    }

    fn remove_from_row(&mut self, row: i32, columns: Range<i32>) {
        if !self.carvable_rows.contains(&row) {
            return;
        }
        let carvable = &self.carvable_columns;
        for column in columns.start.max(carvable.start)..columns.end.min(carvable.end) {
            if let Some(index) = self.stored_index(column, row) {
                self.solid[index] = false;
            }
        }
    }

    /// The stored pixels, row by row. On a map that is stored whole, these are all there are.
    pub fn window_pixels(&self) -> &[bool] {
        &self.solid
    }

    pub fn window_width(&self) -> usize {
        self.window_columns.len()
    }

    /// Whether one land pixel is solid.
    pub fn is_solid(&self, column: i32, row: i32) -> bool {
        self.is_on_map(column, row)
            && self.stored_index(column, row).is_some_and(|index| self.solid[index])
    }

    /// Whether a character at `position` would overlap land (or the roof).
    ///
    /// Only the pixel the position lies in matters, never its fraction.
    pub fn blocks(&self, position: Vector) -> bool {
        self.roof_blocks(position) || self.overlaps(&CHARACTER, position)
    }

    /// Whether a character at `position` has ground directly under it.
    pub fn supports(&self, position: Vector) -> bool {
        self.blocks(position.offset_pixels(0, 1))
    }

    /// Whether a body of this shape at `position` shares a pixel with solid land.
    pub fn overlaps(&self, outline: &Outline, position: Vector) -> bool {
        outline
            .rows(position)
            .any(|(row, mut columns)| columns.any(|column| self.is_solid(column, row)))
    }

    fn roof_blocks(&self, position: Vector) -> bool {
        let over_map = -ROOF_OVERHANG..self.width + ROOF_OVERHANG;
        position.y < ROOF_HEIGHT
            && match self.roof {
                None => false,
                Some(Roof::OverMap) => over_map.contains(&position.x.pixel()),
                Some(Roof::Endless) => true,
            }
    }

    pub(crate) fn is_on_map(&self, column: i32, row: i32) -> bool {
        (0..self.width).contains(&column) && (0..self.height).contains(&row)
    }

    /// Where in the window a pixel is kept, if it is in there.
    fn stored_index(&self, column: i32, row: i32) -> Option<usize> {
        if !self.window_columns.contains(&column) || !self.window_rows.contains(&row) {
            return None;
        }
        let from_left = (column - self.window_columns.start) as usize;
        let from_top = (row - self.window_rows.start) as usize;
        Some(from_top * self.window_columns.len() + from_left)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A map of 1000 by 400 pixels that is solid wherever `solid` says so.
    pub fn land_where(solid: impl Fn(i32, i32) -> bool) -> Land {
        let (width, height) = (1000, 400);
        let pixels = (0..height).flat_map(|row| (0..width).map(move |column| (column, row)));
        let solid = pixels.map(|(column, row)| solid(column, row)).collect();
        Land::empty(width, height).with_window(0, 0, width, solid)
    }

    /// The floor of the specs' worked examples: rows 177 and below are solid, so a character
    /// stands on it with its anchor in row 170.
    pub fn flat_floor() -> Land {
        land_where(|_, row| row >= 177)
    }

    fn at(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    #[test]
    fn a_character_stands_seven_rows_above_the_floor() {
        let land = flat_floor();
        let x = Fixed::from_pixels(100).units();
        assert!(!land.blocks(at(x, 11206655)));
        assert!(land.supports(at(x, 11206655)));
        assert!(land.blocks(at(x, 11206656)));
    }

    #[test]
    fn the_outline_is_widest_in_the_middle() {
        let single_pixel = |row| land_where(move |c, r| (c, r) == (100, row));
        let anchor = |column| Vector::ZERO.offset_pixels(column, 100);
        let reach =
            |row| (0..10).take_while(|&out| single_pixel(row).blocks(anchor(100 + out))).count();
        let touching_anchors = [90, 91, 94, 95, 100, 101, 103, 104, 106, 107].map(reach);
        // A row of half width n touches the pixel from the anchor column itself and n more.
        assert_eq!(touching_anchors, [0, 4, 4, 5, 5, 4, 4, 3, 3, 0]);
    }

    #[test]
    fn everything_outside_the_map_is_empty() {
        let land = land_where(|_, _| true);
        assert!(land.is_solid(0, 0) && land.is_solid(999, 399));
        assert!(!land.is_solid(-1, 0) && !land.is_solid(1000, 0));
        assert!(!land.is_solid(0, -1) && !land.is_solid(0, 400));
    }

    /// The columns of a row that are empty on land that was solid throughout.
    fn removed_columns(land: &Land, row: i32) -> Vec<i32> {
        (0..1000).filter(|&column| !land.is_solid(column, row)).collect()
    }

    #[test]
    fn a_hole_is_a_disc() {
        // The worked example of specs/07, "The hole in the land".
        let mut land = land_where(|_, _| true);
        land.remove_disc(529, 99, 49);
        let columns = |range: Range<i32>| range.collect::<Vec<i32>>();
        for row in [98, 99, 100] {
            assert_eq!(removed_columns(&land, row), columns(481..578));
        }
        for row in [51, 147] {
            assert_eq!(removed_columns(&land, row), columns(521..538));
        }
        for row in [50, 148] {
            assert_eq!(removed_columns(&land, row), []);
        }
    }

    #[test]
    fn a_hole_stays_inside_the_carvable_part() {
        let mut land = land_where(|_, _| true).carvable_in(490..520, 60..120);
        land.remove_disc(529, 99, 49);
        assert_eq!(removed_columns(&land, 99), (490..520).collect::<Vec<i32>>());
        assert!(!removed_columns(&land, 60).is_empty() && !removed_columns(&land, 119).is_empty());
        assert_eq!(removed_columns(&land, 59), []);
        assert_eq!(removed_columns(&land, 120), []);

        let mut protected = land_where(|_, _| true).carvable_in(0..0, 0..0);
        protected.remove_disc(529, 99, 49);
        assert_eq!(protected.window_pixels(), land_where(|_, _| true).window_pixels());
    }

    #[test]
    fn a_hole_may_reach_past_the_map() {
        let mut land = land_where(|_, _| true);
        land.remove_disc(0, 399, 49);
        assert_eq!(removed_columns(&land, 399), (0..49).collect::<Vec<i32>>());
    }

    #[test]
    fn the_roof_stops_characters_above_row_17() {
        let top = |column| Vector::ZERO.offset_pixels(column, 16);
        let over_map = Land::empty(1000, 400).with_roof(Some(Roof::OverMap));
        assert!(over_map.blocks(top(-4)) && over_map.blocks(top(1003)));
        assert!(!over_map.blocks(top(-5)) && !over_map.blocks(top(1004)));
        assert!(!over_map.supports(top(500)));
        let endless = Land::empty(1000, 400).with_roof(Some(Roof::Endless));
        assert!(endless.blocks(top(5000)));
    }
}
