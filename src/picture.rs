//! Shapes of whole pixels that whoever runs the game gives, as no spec has them as rules: beams that become
//! land, and what some tools cut out of it.
//!
//! Rules: specs/10-weapons.md, "The beam", Blocks H and X.

use crate::character::Facing;
use crate::land::Land;
use crate::vector::Vector;

/// What a tool cuts out of the land in a frame. Its shape is the picture that the rules give for it; without
/// one nothing is cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// Above the head of whoever rises with the uppercut.
    Uppercut,
    /// Before the cutter, by its facing and the way it digs.
    Cutter { facing: Facing, slope: Slope },
    /// Where the borer bites.
    Borer,
}

/// Which way the cutter digs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slope {
    Down,
    Level,
    Up,
}

/// Cuts this out of the land, as far as it can be removed, with its middle at `place`.
pub fn carve(cut: Cut, place: Vector, pictures: &[(Cut, Picture)], land: &mut Land) {
    let Some((_, picture)) = pictures.iter().find(|(given, _)| *given == cut) else {
        return;
    };
    for (column, row) in picture.pixels(place) {
        land.remove_pixel(column, row);
    }
}

/// A shape around its middle pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    width: i32,
    height: i32,
    /// Row by row from the top left.
    solid: Vec<bool>,
}

impl Picture {
    /// `solid` has to hold whole rows of `width` pixels.
    pub fn new(width: i32, solid: Vec<bool>) -> Picture {
        let height = if width == 0 { 0 } else { solid.len() as i32 / width };
        Picture { width, height, solid }
    }

    pub(crate) fn height(&self) -> i32 {
        self.height
    }

    /// The row of its top pixels, with its middle at `center`.
    pub(crate) fn top_at(&self, center: Vector) -> i32 {
        center.y.pixel() - self.height / 2
    }

    /// The columns and rows of its pixels on the map.
    pub(crate) fn pixels(&self, center: Vector) -> impl Iterator<Item = (i32, i32)> + '_ {
        let (left, top) = (center.x.pixel() - self.width / 2, self.top_at(center));
        let solid = self.solid.iter().enumerate().filter(|(_, is_solid)| **is_solid);
        solid.map(move |(index, _)| {
            let index = index as i32;
            (left + index % self.width, top + index / self.width)
        })
    }
}
