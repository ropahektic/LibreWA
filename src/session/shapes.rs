//! Shapes for the practice map that no spec gives: the beams that can be laid, and what the digging tools
//! and the uppercut cut. The cases bring their own; these are plain placeholders, the same in every session
//! so that recordings play again alike.

use crate::character::Facing;
use crate::picture::{Cut, Picture, Slope};

/// Beams 41 pixels long and 5 thick, from steep down to steep up, in eighths of the slope 1.
const BEAM_SLOPES: [i32; 5] = [-8, -4, 0, 4, 8];
const BEAM_LENGTH: i32 = 41;
const BEAM_HALF_THICKNESS: i32 = 2;
const SLOPE_PARTS: i32 = 8;

/// The tools cut round holes: the uppercut and the cutter as wide as a character, the borer smaller.
const BODY_WIDE: i32 = 9;
const BITE: i32 = 6;

/// How many beams there are to choose from. This is known before any session begins.
pub const BEAM_COUNT: usize = BEAM_SLOPES.len();

pub fn beam_pictures() -> Vec<Picture> {
    BEAM_SLOPES.into_iter().map(beam).collect()
}

fn beam(slope: i32) -> Picture {
    let half = BEAM_LENGTH / 2;
    let solid = (-half..=half)
        .flat_map(|row| (-half..=half).map(move |column| (column, row)))
        .map(|(column, row)| {
            let middle = -column * slope / SLOPE_PARTS;
            (row - middle).abs() <= BEAM_HALF_THICKNESS
        })
        .collect();
    Picture::new(BEAM_LENGTH, solid)
}

pub fn cut_pictures() -> Vec<(Cut, Picture)> {
    let mut cuts = vec![(Cut::Uppercut, disc(BODY_WIDE)), (Cut::Borer, disc(BITE))];
    for facing in [Facing::Left, Facing::Right] {
        for slope in [Slope::Down, Slope::Level, Slope::Up] {
            cuts.push((Cut::Cutter { facing, slope }, disc(BODY_WIDE)));
        }
    }
    cuts
}

fn disc(radius: i32) -> Picture {
    let solid = (-radius..=radius)
        .flat_map(|row| (-radius..=radius).map(move |column| (column, row)))
        .map(|(column, row)| column * column + row * row <= radius * radius)
        .collect();
    Picture::new(2 * radius + 1, solid)
}
