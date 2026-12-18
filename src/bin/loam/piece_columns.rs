//! The columns of pieces (`q<i>_`), numbered in the order in which they were made.

use crate::columns::Row;
use loam::{Projectile, Vector, World};

/// What a case tells about a piece where it starts, on the row of the frame that made it.
const START_COLUMNS: [&str; 4] = ["start_x", "start_y", "start_vx", "start_vy"];

impl Row<'_> {
    /// The pieces on the row. No column tells what a piece came from, where it is in the movement
    /// order or how it lies, so those come from the piece with the same number in `known`, the world of
    /// the frame before. A piece that is new there is refused: only the frame that makes it knows.
    pub fn pieces(&self, known: &[Projectile]) -> Result<Vec<Projectile>, String> {
        let mut pieces = Vec::new();
        for number in 0.. {
            let column = |name: &str| piece_column(number, name);
            if !self.has(&column("on")) {
                break;
            }
            if !self.flag(&column("on"))? {
                continue;
            }
            let before = known.iter().find(|piece| piece.piece_number == Some(number));
            let before = before
                .ok_or_else(|| format!("piece {number} is on the row, but no frame made it"))?;
            pieces.push(Projectile {
                position: Vector::new(self.fixed(&column("x"))?, self.fixed(&column("y"))?),
                velocity: Vector::new(self.fixed(&column("vx"))?, self.fixed(&column("vy"))?),
                fuse: self.number(&column("fuse"))?,
                ..before.clone()
            });
        }
        Ok(pieces)
    }

    /// Where the piece with this number started, if the row is the first one it is on.
    pub fn piece_start(&self, number: usize) -> Result<Option<(Vector, Vector)>, String> {
        let column = |name: &str| piece_column(number, name);
        if !self.has(&column("start_x")) || !self.flag(&column("on"))? {
            return Ok(None);
        }
        let [x, y, vx, vy] = START_COLUMNS.map(|name| self.fixed(&column(name)));
        Ok(Some((Vector::new(x?, y?), Vector::new(vx?, vy?))))
    }
}

fn piece_column(number: usize, name: &str) -> String {
    format!("q{number}_{name}")
}

/// Whether the column is one of those that tell where a piece started.
pub fn is_piece_start(column: &str) -> bool {
    piece_column_name(column).is_some_and(|(_, name)| START_COLUMNS.contains(&name))
}

fn piece_column_name(column: &str) -> Option<(usize, &str)> {
    let (number, name) = column.strip_prefix('q')?.split_once('_')?;
    Some((number.parse().ok()?, name))
}

/// The value of a piece's column, or `None` if `column` is not one. `flown` are the pieces as they were
/// when their flight of this frame ended, also those that then went off.
pub fn piece_value(world: &World, flown: &[Projectile], column: &str) -> Option<String> {
    let (number, name) = piece_column_name(column)?;
    let numbered = |piece: &&Projectile| piece.piece_number == Some(number);
    let piece = world.projectiles().find(numbered);
    let flown = flown.iter().find(numbered);
    let shown = |value: fn(&Projectile) -> i32| piece.map_or(0, value);
    let value = match name {
        "on" => piece.is_some().into(),
        "x" => shown(|piece| piece.position.x.units()),
        "y" => shown(|piece| piece.position.y.units()),
        "vx" => shown(|piece| piece.velocity.x.units()),
        "vy" => shown(|piece| piece.velocity.y.units()),
        "fuse" => shown(|piece| piece.fuse),
        "mid_x" => flown.map_or(0, |piece| piece.position.x.units()),
        "mid_y" => flown.map_or(0, |piece| piece.position.y.units()),
        _ => return None,
    };
    Some(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_columns_of_a_piece_are_known_by_their_names() {
        assert!(is_piece_start("q12_start_vy"));
        assert!(!is_piece_start("q12_x"));
        assert!(!is_piece_start("quake_start_x"));
    }
}
