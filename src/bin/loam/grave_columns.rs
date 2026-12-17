//! The columns of the graves that are made during a run: `g0_x`, `g0_y` and so on, numbered in the
//! order in which they are made. All of them are 0 while there is no such grave.

use crate::columns::Row;
use loam::{Fixed, Grave, Vector, World};

const NAMES: [&str; 4] = ["x", "y", "vx", "vy"];
const PLACE: &str = "list_index";

fn column_name(number: usize, name: &str) -> String {
    format!("g{number}_{name}")
}

impl Row<'_> {
    /// The graves at the start of the row's frame. The row tells where they are and how fast, and the
    /// frame before, in `known`, all the rest. If a case has no such columns, that is all there is.
    /// For a grave that the program did not expect, `team_of_new` gives the team by its number.
    pub fn graves(
        &self,
        known: &[Grave],
        team_of_new: impl Fn(usize) -> usize,
    ) -> Result<Vec<Grave>, String> {
        if !self.has(&column_name(0, "x")) {
            return Ok(known.to_vec());
        }
        let mut graves = Vec::new();
        for number in (0..).take_while(|&number| self.has(&column_name(number, "x"))) {
            let value = |name| self.fixed(&column_name(number, name));
            let (position, speed_down) = (Vector::new(value("x")?, value("y")?), value("vy")?);
            if position.is_zero() && speed_down == Fixed::ZERO {
                continue;
            }
            let known = known.iter().find(|grave| grave.number == number).cloned();
            let grave = known.unwrap_or_else(|| Grave {
                team: team_of_new(number),
                ..Grave::rising_from(position, number)
            });
            let place_in_order = self.grave_place(number)?.unwrap_or(grave.place_in_order);
            graves.push(Grave { position, speed_down, place_in_order, ..grave });
        }
        Ok(graves)
    }

    /// The numbers of the graves whose places the case gives, with these places.
    pub fn grave_places(&self) -> Result<Vec<(usize, i32)>, String> {
        let mut places = Vec::new();
        for number in (0..).take_while(|&number| self.has(&column_name(number, "x"))) {
            places.extend(self.grave_place(number)?.map(|place| (number, place)));
        }
        Ok(places)
    }

    fn grave_place(&self, number: usize) -> Result<Option<i32>, String> {
        let column = column_name(number, PLACE);
        self.has(&column).then(|| self.number(&column)).transpose()
    }
}

/// The plain name of the column with a grave's place in the movement order, if `column` is one. It is the
/// only one that a case gives.
pub fn grave_place_name(column: &str) -> Option<&str> {
    let (number, name) = column.strip_prefix('g')?.split_once('_')?;
    (number.parse::<usize>().is_ok() && name == PLACE).then_some(name)
}

/// The value of a grave column, or `None` if `column` is not one.
pub fn grave_value(world: &World, column: &str) -> Option<String> {
    let (number, name) = column.strip_prefix('g')?.split_once('_')?;
    let number: usize = number.parse().ok()?;
    if !NAMES.contains(&name) {
        return None;
    }
    let shown = world.bodies.graves().find(|grave| grave.number == number);
    let value = shown.map_or(Fixed::ZERO, |grave| match name {
        "x" => grave.position.x,
        "y" => grave.position.y,
        "vy" => grave.speed_down,
        _ => Fixed::ZERO,
    });
    Some(value.units().to_string())
}

/// The names of the columns for so many graves.
pub fn grave_columns(graves: usize) -> impl Iterator<Item = String> {
    (0..graves).flat_map(|number| NAMES.map(|name| column_name(number, name)))
}
