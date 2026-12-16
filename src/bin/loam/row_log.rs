//! Writing a session down frame by frame, laid out like a recorded shot run.

use crate::columns::{given_value, Prediction};
use crate::grave_columns::{grave_columns, grave_value};
use crate::projectile_columns::projectile_value;
use loam::session::{Session, Watcher};
use loam::{Character, Controls, Fixed, Orders, Vector, World};
use std::fmt::Write;

const PROJECTILE_COLUMNS: &str =
    "frame p_on p_x p_y p_vx p_vy p_in_water p_fuse p_mid_x p_mid_y blast";

/// Cases have the wind at the top only, for a whole run. This column is written if the wind changes
/// in the middle of a session.
const WIND_COLUMN: &str = "wind";

const CHARACTER_COLUMNS: &str = "x y vx vy state facing facing_set_frame angle in_water \
    gravity_applied rest_counter list_index max_contact_vx max_contact_vy hard_landing \
    fall_hurt_gate idle_count input_lock walk_phase walk_anchor_x walk_cycle walk_dir_last \
    jump_kind double_back_jump clock_kind clock shot_flying has_turn paused weapon weapon_raised \
    weapon_in_use weapons_on mid_x mid_y mid_vx mid_vy mid_state in_left in_right in_up in_down \
    in_face_left in_face_right in_jump in_backjump in_fire in_no_turn in_select aim shot_tip \
    shot_dir shot_reach shots_left rope_attached push rope_on anchor_x anchor_y rope_len links links_mark \
    links_bend in_pause in_turn_end health power in_fire_up in_die present";

/// One row per frame of a session, and one more for the state at its end.
#[derive(Default)]
pub struct RowLog {
    rows: Vec<LoggedRow>,
    /// Where the latest frame's flights ended. The row after that frame shows it.
    flown: Option<Flown>,
}

struct LoggedRow {
    wind: Fixed,
    projectile: String,
    characters: String,
    /// The values for every grave made so far.
    graves: Vec<String>,
}

struct Flown {
    characters: Vec<Character>,
    projectile: Option<Vector>,
}

impl Watcher for RowLog {
    fn frame_begins(&mut self, world: &World, orders: &[Orders]) {
        // Nothing has flown before the first frame.
        let flown = self.flown.take().unwrap_or_else(|| Flown {
            characters: world.characters().cloned().collect(),
            projectile: None,
        });
        self.rows.push(LoggedRow {
            wind: world.rules.wind,
            projectile: projectile_part(world, &flown),
            characters: characters_part(world, orders, &flown),
            graves: grave_columns(world.bodies.graves_made())
                .filter_map(|column| grave_value(world, &column))
                .collect(),
        });
    }

    fn bodies_moved(&mut self, world: &World) {
        self.flown = Some(Flown {
            characters: world.characters().cloned().collect(),
            projectile: world.projectiles().next().map(|projectile| projectile.position),
        });
    }
}

impl RowLog {
    /// Adds the row of the state in which the session ends, with no keys held.
    pub fn finish(&mut self, session: &Session) {
        self.frame_begins(session.world(), &session.next_orders(Controls::default()));
    }

    /// The wind of the first frame.
    pub fn first_wind(&self) -> Fixed {
        self.rows.first().map_or(Fixed::ZERO, |row| row.wind)
    }

    /// The column names and all rows.
    pub fn table(&self, characters: usize) -> String {
        let shows_wind = self.rows.iter().any(|row| row.wind != self.first_wind());
        let mut table = PROJECTILE_COLUMNS.replace(' ', "\t");
        if shows_wind {
            table = table + "\t" + WIND_COLUMN;
        }
        for number in 0..characters {
            for column in CHARACTER_COLUMNS.split_whitespace() {
                write!(table, "\tc{number}_{column}").expect("a string takes any text");
            }
        }
        // Every row has room for all the graves of the session, the last row being the one to have
        // seen them all.
        let grave_values = self.rows.last().map_or(0, |row| row.graves.len());
        let per_grave = grave_columns(1).count();
        for column in grave_columns(grave_values / per_grave) {
            write!(table, "\t{column}").expect("a string takes any text");
        }
        table.push('\n');
        for row in &self.rows {
            table += &row.projectile;
            if shows_wind {
                write!(table, "\t{}", row.wind.units()).expect("a string takes any text");
            }
            table += &row.characters;
            for index in 0..grave_values {
                table = table + "\t" + row.graves.get(index).map_or("0", String::as_str);
            }
            table.push('\n');
        }
        table
    }
}

fn projectile_part(world: &World, flown: &Flown) -> String {
    let mut text = world.frame.to_string();
    for column in PROJECTILE_COLUMNS.split_whitespace().skip(1) {
        let value = projectile_value(world, flown.projectile, column);
        text = text + "\t" + &value.expect("every column after the frame is a projectile's");
    }
    text
}

fn characters_part(world: &World, orders: &[Orders], flown: &Flown) -> String {
    let mut text = String::new();
    for (number, character) in world.characters().enumerate() {
        let present = world.bodies.is_present(number);
        let after_flight = &flown.characters[number];
        let shown = Prediction { character, after_flight, rope_run: true, present };
        for column in CHARACTER_COLUMNS.split_whitespace() {
            let given = || given_value(character, &orders[number], column).filter(|_| present);
            text.push('\t');
            text += &shown.value(column).or_else(given).unwrap_or_else(|| "0".to_string());
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_column_has_a_meaning() {
        let character = Character::standing_at(Vector::ZERO, loam::Facing::Right);
        let shown = Prediction {
            character: &character,
            after_flight: &character,
            rope_run: true,
            present: true,
        };
        for column in CHARACTER_COLUMNS.split_whitespace() {
            let given = given_value(&character, &Orders::default(), column);
            assert_ne!(shown.value(column).is_some(), given.is_some(), "{column}");
        }
    }
}
