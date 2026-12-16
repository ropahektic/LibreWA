//! Test maps, drawn by code. The same kind and seed give the same map on every machine.

use crate::land::Land;
use crate::vector::Vector;
use std::ops::Range;

pub const MAP_WIDTH: i32 = 1920;
pub const MAP_HEIGHT: i32 = 700;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapKind {
    /// Always the same map, whatever the seed: stairs, a ramp, water to cross, things to hang from.
    Practice,
    /// Rolling ground with lakes, under floating islands.
    Hills,
    /// Solid ground with winding tunnels and shafts.
    Caves,
    /// Platforms with hooked ends, between a broken floor and hanging pillars.
    Ledges,
}

impl MapKind {
    pub const ALL: [MapKind; 4] =
        [MapKind::Practice, MapKind::Hills, MapKind::Caves, MapKind::Ledges];

    pub fn name(self) -> &'static str {
        match self {
            MapKind::Practice => "practice",
            MapKind::Hills => "hills",
            MapKind::Caves => "caves",
            MapKind::Ledges => "ledges",
        }
    }

    pub fn named(name: &str) -> Option<MapKind> {
        MapKind::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// Around where targets are put: the first ground below each of these places (column, row).
const TARGET_PLACES: [(i32, i32); 5] =
    [(380, 300), (700, 160), (1060, 300), (1420, 0), (1760, 300)];

/// A map, the place on it where the player starts, and those where targets stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map {
    pub land: Land,
    pub start: Vector,
    pub targets: Vec<Vector>,
}

impl Map {
    pub fn draw(kind: MapKind, seed: u32) -> Map {
        let mut dice = Dice::new(seed);
        let mut canvas = Canvas::empty();
        let (column, row) = match kind {
            MapKind::Practice => draw_practice(&mut canvas),
            MapKind::Hills => draw_hills(&mut canvas, &mut dice),
            MapKind::Caves => draw_caves(&mut canvas, &mut dice),
            MapKind::Ledges => draw_ledges(&mut canvas, &mut dice),
        };
        let land = canvas.into_land();
        let start = standing_place(&land, column, row);
        let targets =
            TARGET_PLACES.map(|(column, row)| standing_place(&land, column, row)).to_vec();
        Map { land, start, targets }
    }
}

/// The first place to stand below `row`, in `column` or as near to it as there is one.
fn standing_place(land: &Land, column: i32, row: i32) -> Vector {
    let ground_in = |column| {
        (row..MAP_HEIGHT)
            .map(|row| Vector::ZERO.offset_pixels(column, row))
            .find(|&place| !land.blocks(place) && land.supports(place))
    };
    let columns = (0..MAP_WIDTH).flat_map(|out| [column + out, column - out]);
    columns
        .filter(|column| (0..MAP_WIDTH).contains(column))
        .find_map(ground_in)
        .expect("every map has ground to stand on")
}

fn draw_practice(canvas: &mut Canvas) -> (i32, i32) {
    const FLOOR: i32 = 600;
    canvas.block(0..760, FLOOR..MAP_HEIGHT, true);
    canvas.block(900..MAP_WIDTH, FLOOR..MAP_HEIGHT, true);

    // Steps low enough to walk up, then steps that need a jump.
    for step in 0..8 {
        canvas.block(250 + step * 16..420, FLOOR - 6 * (step + 1)..FLOOR, true);
    }
    for step in 0..4 {
        canvas.block(460 + step * 45..680, FLOOR - 20 * (step + 1)..FLOOR, true);
    }

    // A beam over everything, with blocks of different lengths hanging from it.
    canvas.block(260..1780, 130..155, true);
    for (column, length) in [(420, 60), (640, 130), (830, 30), (1010, 160), (1240, 80), (1560, 120)]
    {
        canvas.block(column..column + 36, 155..155 + length, true);
    }

    // A rock with a hollow that can only be reached from the right, under its overhang.
    canvas.block(1150..1330, 400..FLOOR, true);
    canvas.blob(1330, 510, 110, 45, false);

    // A ramp up to a shelf.
    canvas.paint(1480..1680, 400..FLOOR, true, |column, row| FLOOR - row <= (column - 1480) / 2);
    canvas.block(1680..1860, 500..515, true);
    (120, 300)
}

fn draw_hills(canvas: &mut Canvas, dice: &mut Dice) -> (i32, i32) {
    let hills = rolling_line(dice, 160, 400..600);
    let bumps = rolling_line(dice, 40, -14..14);
    canvas.paint(0..MAP_WIDTH, 0..MAP_HEIGHT, true, |column, row| {
        row >= hills[column as usize] + bumps[column as usize]
    });
    for third in 1..3 {
        let lake = third * MAP_WIDTH / 3 + dice.between(-150, 150);
        canvas.blob(lake, MAP_HEIGHT, dice.between(60, 110), 330, false);
    }
    for island in 0..7 {
        let column = 130 + island * 270 + dice.between(-60, 60);
        let row = dice.between(130, 290);
        let (half_width, depth) = (dice.between(45, 110), dice.between(18, 45));
        canvas.blob(column, row, half_width, depth, true);
        // Flat on top, so that one can stand there.
        canvas.block(column - half_width..column + half_width + 1, row - depth..row, false);
    }
    (300, 320)
}

fn draw_caves(canvas: &mut Canvas, dice: &mut Dice) -> (i32, i32) {
    let surface = rolling_line(dice, 120, 50..120);
    canvas.paint(0..MAP_WIDTH, 0..MAP_HEIGHT, true, |column, row| row >= surface[column as usize]);
    const START: (i32, i32) = (90, 240);
    dig_tunnel(canvas, dice, START, 190..300);
    dig_tunnel(canvas, dice, (90, 510), 430..590);
    for shaft in 0..5 {
        let column = 220 + shaft * 370 + dice.between(-80, 80);
        // The outer two lead up to the surface.
        let top = if shaft % 4 == 0 { 0 } else { 240 };
        let half_width = dice.between(22, 38);
        for row in (top..510).step_by(12) {
            let sway = dice.between(-8, 8);
            canvas.blob(column + sway, row, half_width, 20, false);
        }
    }
    START
}

/// Digs from `start` to the right end of the map, up and down at random between `rows`.
fn dig_tunnel(canvas: &mut Canvas, dice: &mut Dice, start: (i32, i32), rows: Range<i32>) {
    let (mut column, mut row) = start;
    let mut climb = 0;
    while column < MAP_WIDTH - 80 {
        canvas.blob(column, row, dice.between(38, 60), dice.between(38, 68), false);
        climb = (climb + dice.between(-9, 9)).clamp(-18, 18);
        row = (row + climb).clamp(rows.start, rows.end);
        column += 26;
    }
}

fn draw_ledges(canvas: &mut Canvas, dice: &mut Dice) -> (i32, i32) {
    for pillar in 0..6 {
        let column = 120 + pillar * 320 + dice.between(-90, 90);
        canvas.block(column..column + dice.between(26, 60), 0..dice.between(60, 190), true);
    }
    for floor in 0..5 {
        let left = floor * 390 + dice.between(0, 50);
        canvas.block(left..left + dice.between(230, 330), dice.between(610, 650)..MAP_HEIGHT, true);
    }
    for level in 0..3 {
        for place in 0..6 {
            let column = 60 + place * 320 + level % 2 * 150 + dice.between(-50, 50);
            let top = 260 + level * 120 + dice.between(-30, 30);
            draw_ledge(canvas, dice, column, top);
        }
    }
    (200, 560)
}

/// A platform. Its ends may hook down, which leaves an overhang to swing round.
fn draw_ledge(canvas: &mut Canvas, dice: &mut Dice, left: i32, top: i32) {
    let (right, bottom) = (left + dice.between(90, 210), top + dice.between(12, 24));
    canvas.block(left..right, top..bottom, true);
    if dice.between(0, 2) > 0 {
        canvas.block(left..left + 12, bottom..bottom + dice.between(10, 45), true);
    }
    if dice.between(0, 2) > 0 {
        canvas.block(right - 12..right, bottom..bottom + dice.between(10, 45), true);
    }
}

/// One height per column of the map: random ones every `spacing` columns, and smooth in between.
fn rolling_line(dice: &mut Dice, spacing: i32, heights: Range<i32>) -> Vec<i32> {
    let mut height_at_knot = || dice.between(heights.start, heights.end);
    let knots: Vec<i32> = (0..MAP_WIDTH / spacing + 2).map(|_| height_at_knot()).collect();
    (0..MAP_WIDTH)
        .map(|column| {
            let knot = (column / spacing) as usize;
            let along = column % spacing;
            // Starts and ends level, so that there is no edge at the knots.
            let eased = along * along * (3 * spacing - 2 * along) / (spacing * spacing);
            knots[knot] + (knots[knot + 1] - knots[knot]) * eased / spacing
        })
        .collect()
}

/// A map while it is being drawn. Whatever is drawn outside it is left out.
struct Canvas {
    solid: Vec<bool>,
}

impl Canvas {
    fn empty() -> Canvas {
        Canvas { solid: vec![false; (MAP_WIDTH * MAP_HEIGHT) as usize] }
    }

    fn into_land(self) -> Land {
        Land::empty(MAP_WIDTH, MAP_HEIGHT).with_window(0, 0, MAP_WIDTH, self.solid)
    }

    /// Fills (or clears) the pixels of a rectangle for which `inside` holds.
    fn paint(
        &mut self,
        columns: Range<i32>,
        rows: Range<i32>,
        solid: bool,
        inside: impl Fn(i32, i32) -> bool,
    ) {
        for row in rows.start.max(0)..rows.end.min(MAP_HEIGHT) {
            for column in columns.start.max(0)..columns.end.min(MAP_WIDTH) {
                if inside(column, row) {
                    self.solid[(row * MAP_WIDTH + column) as usize] = solid;
                }
            }
        }
    }

    fn block(&mut self, columns: Range<i32>, rows: Range<i32>, solid: bool) {
        self.paint(columns, rows, solid, |_, _| true);
    }

    /// An ellipse.
    fn blob(&mut self, column: i32, row: i32, half_width: i32, half_height: i32, solid: bool) {
        let columns = column - half_width..column + half_width + 1;
        let rows = row - half_height..row + half_height + 1;
        let square = |length: i32| i64::from(length) * i64::from(length);
        self.paint(columns, rows, solid, |c, r| {
            square((c - column) * half_height) + square((r - row) * half_width)
                <= square(half_width * half_height)
        });
    }
}

/// Random numbers that depend on the seed alone.
struct Dice(u32);

impl Dice {
    fn new(seed: u32) -> Dice {
        Dice(seed)
    }

    /// A number from `low` to `high`, both included.
    fn between(&mut self, low: i32, high: i32) -> i32 {
        let count = (high - low + 1) as u32;
        low + (self.next() % count) as i32
    }

    /// Counts in big odd steps and stirs the bits of the count, so that seeds next to each other
    /// give different maps.
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9);
        let mut bits = self.0;
        for factor in [0x85EB_CA6B, 0xC2B2_AE35] {
            bits = (bits ^ (bits >> 15)).wrapping_mul(factor);
        }
        bits ^ (bits >> 16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_map_has_a_place_to_start() {
        for kind in MapKind::ALL {
            for seed in 0..20 {
                let Map { land, start, targets } = Map::draw(kind, seed);
                for &target in &targets {
                    assert!(!land.blocks(target) && land.supports(target));
                    assert!((target.x - start.x).abs() > crate::Fixed::from_pixels(50));
                }
                assert!(!land.blocks(start) && land.supports(start), "{kind:?} {seed}");
            }
        }
    }

    #[test]
    fn the_seed_decides_the_map() {
        for kind in MapKind::ALL {
            let map = Map::draw(kind, 7);
            assert_eq!(map, Map::draw(kind, 7));
            assert_eq!(map == Map::draw(kind, 8), kind == MapKind::Practice);
        }
    }

    #[test]
    fn names_lead_back_to_their_maps() {
        for kind in MapKind::ALL {
            assert_eq!(MapKind::named(kind.name()), Some(kind));
        }
        assert_eq!(MapKind::named("moon"), None);
    }
}
