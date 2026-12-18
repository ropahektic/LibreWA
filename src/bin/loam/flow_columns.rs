//! The columns of a whole turn. The simulation carries the turn along here, so a case gives nothing but the
//! input.
//!
//! Rules: specs/05-columns.md, "Whole turns with the turn flow".

use crate::case::turns::Arsenal;
use crate::case::Case;
use crate::columns::{word_for_weapon, Prediction, Row};
use crate::grave_columns::grave_value;
use crate::projectile_columns::projectile_value;
use loam::game::Stroke;
use loam::{Bodies, Fixed, Game, Orders, Phase, Projectile, TeamInput, Weapon};

pub const MILLISECONDS_PER_FRAME: i32 = 20;

/// The input of a character, by its plain column names.
const INPUTS: [&str; 13] = [
    "in_left",
    "in_right",
    "in_up",
    "in_down",
    "in_face_left",
    "in_face_right",
    "in_no_turn",
    "in_jump",
    "in_backjump",
    "in_fire",
    "in_fire_up",
    "in_heal",
    "in_idle_restart",
];

/// Columns that are taken from the case as they are. What a character has set its thrown weapons to:
/// the keys for it are not columns yet, so the case gives the settings themselves (10, "Columns the
/// cases need"). And the selects that reach a character: the select itself is told by
/// `in_select_team` and `in_select_weapon`, and its result, the weapon, is compared (05).
const GIVEN: [&str; 4] = ["fuse_setting", "bounce_high", "in_select", "in_select_late"];

/// The input that belongs to no character.
const INPUTS_OF_ALL: [&str; 6] =
    ["wind", "in_select_team", "in_select_weapon", "in_skip", "in_surrender", "in_damage_message"];

/// What the turn does to a character during the frame of the row.
const EVENTS: [&str; 3] = ["in_pause", "in_turn_end", "in_die"];

/// Where the value of a column comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Case,
    /// How things are when the frame of the row begins.
    Start,
    /// What happens in that frame.
    Events,
}

/// A column, taken apart once for all rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column<'a> {
    pub source: Source,
    /// The number of the character whose column it is.
    owner: Option<usize>,
    name: &'a str,
}

pub fn columns_of(case: &Case) -> Vec<Column<'_>> {
    let take_apart = |column| {
        let (owner, name) = match case.owner(column) {
            Some((number, name)) => (Some(number), name),
            None => (None, column),
        };
        let inputs = if owner.is_some() { &INPUTS[..] } else { &INPUTS_OF_ALL[..] };
        let source = if inputs.contains(&name) || (owner.is_some() && GIVEN.contains(&name)) {
            Source::Case
        } else if owner.is_some() && EVENTS.contains(&name) {
            Source::Events
        } else {
            Source::Start
        };
        Column { source, owner, name }
    };
    case.columns.iter().map(|column| take_apart(column.as_str())).collect()
}

/// What the case tells the game about one frame. `player` is the character that the game has picked, as
/// only its keys count. Nothing is read but input.
pub fn input_of_frame(
    case: &Case,
    weapons: &Arsenal,
    values: &[String],
    player: Option<(usize, usize)>,
) -> Result<(TeamInput, Vec<Stroke>), String> {
    let row_of =
        |number: usize| Row { columns: &case.columns, values, prefix: &case.prefixes[number] };
    let strokes = (0..case.prefixes.len()).map(|number| {
        Ok(Stroke {
            health_gained: row_of(number).number("in_heal")?,
            idling_restarts: row_of(number).flag("in_idle_restart")?,
        })
    });
    let strokes = strokes.collect::<Result<_, String>>()?;
    let Some((player, team)) = player else {
        return Ok((TeamInput::default(), strokes));
    };
    let whole_row = Row { columns: &case.columns, values, prefix: "" };
    let selects = whole_row.number("in_select_team")? == team as i32 + 1;
    let input = TeamInput {
        controls: row_of(player).controls()?,
        selection: if selects { weapons.named(whole_row.text("in_select_weapon")?)? } else { None },
        skips_turn: whole_row.flag("in_skip")?,
        ..TeamInput::default()
    };
    Ok((input, strokes))
}

/// The game when the frame of a row begins, and what the frame before has shown.
pub struct Start<'a> {
    pub game: &'a Game,
    /// Everybody after the first half of the frame before.
    pub flown: &'a Bodies,
    /// The projectile by then.
    pub flown_projectile: Option<&'a Projectile>,
}

impl Start<'_> {
    /// `None` for a column that nobody here knows.
    pub fn value(&self, column: &Column) -> Option<String> {
        let world = self.game.world();
        let Some(number) = column.owner else {
            return self
                .value_of_turn(column.name)
                .or_else(|| projectile_value(world, self.flown_projectile, column.name))
                .or_else(|| grave_value(world, column.name));
        };
        let present = world.bodies.is_present(number);
        let prediction = Prediction {
            character: world.character(number),
            after_flight: self.flown.characters().nth(number)?,
            rope_run: true,
            present,
        };
        prediction.value(column.name).or_else(|| {
            let value = self.value_of_player(number, column.name)?;
            let of_the_gone = if column.name == "other_kind" { "-1" } else { "0" };
            Some(if present { value } else { of_the_gone.to_string() })
        })
    }

    fn value_of_turn(&self, name: &str) -> Option<String> {
        let (game, phase) = (self.game, self.game.phase());
        let number = match name {
            "frame" => game.world().frame,
            "phase" => return Some(word_for_phase(phase).to_string()),
            "bar_order" => return Some(words_for_bars(game.bars())),
            "turn_clock" => game.clock() * MILLISECONDS_PER_FRAME,
            "retreat_clock" => match phase {
                Phase::Retreat { frames_left } => frames_left * MILLISECONDS_PER_FRAME,
                _ => 0,
            },
            "start_wait_on" => matches!(phase, Phase::StartWait { .. }).into(),
            "start_wait_clock" => match phase {
                Phase::StartWait { frames_left } => frames_left * MILLISECONDS_PER_FRAME,
                _ => 0,
            },
            "char_on_turn" => game.player().map_or(-1, |player| player as i32),
            "activity" => game.world().unrest,
            "gravity_now" => game.world().rules.gravity.units(),
            _ => return None,
        };
        Some(number.to_string())
    }

    /// The columns of a character that the turn decides about.
    fn value_of_player(&self, number: usize, name: &str) -> Option<String> {
        let (game, phase) = (self.game, self.game.phase());
        let character = game.world().character(number);
        let has_turn = phase.is_turn() && game.player() == Some(number);
        let weapon = if has_turn { game.weapon() } else { Weapon::None };
        let number = match name {
            "weapon" => return Some(word_for_weapon(weapon).to_string()),
            "other_kind" => match weapon {
                Weapon::Described(weapon) => weapon.number as i32,
                _ => -1,
            },
            "weapon_raised" => (has_turn && game.weapon_is_raised_when_idle()).into(),
            "weapon_in_use" => character.weapon_in_use.into(),
            "weapons_on" => (has_turn && phase.allows_weapons()).into(),
            "has_turn" => has_turn.into(),
            "paused" => (has_turn && phase.is_paused()).into(),
            "list_index" => character.place_in_order,
            // Nothing in the rules of the turn locks a character.
            "input_lock" => 0,
            "shown_health" => Fixed::from_pixels(game.shown_health(number)).units(),
            _ => return None,
        };
        Some(number.to_string())
    }
}

/// How often an event of this name happens to its character in a frame with these orders.
pub fn value_of_event(column: &Column, orders: &[Orders]) -> String {
    let situation = &orders[column.owner.unwrap_or(0)].situation;
    let count: i32 = match column.name {
        "in_pause" => situation.turn_pauses.into(),
        "in_turn_end" => situation.turn_ends.into(),
        _ => situation.starts_dying.into(),
    };
    count.to_string()
}

/// The sides from the top, with a comma between them, and the teams of each with a slash.
fn words_for_bars(sides: &[Vec<usize>]) -> String {
    let of_side = |teams: &Vec<usize>| {
        let numbers: Vec<String> = teams.iter().map(|team| (team + 1).to_string()).collect();
        numbers.join("/")
    };
    sides.iter().map(of_side).collect::<Vec<_>>().join(",")
}

fn word_for_phase(phase: Phase) -> &'static str {
    match phase {
        Phase::BetweenTurns | Phase::GameOver => "between",
        Phase::StartWait { .. } => "start_wait",
        Phase::Running => "turn",
        Phase::Retreat { .. } => "retreat",
        Phase::DamagePause | Phase::RetreatOver => "settle_pause",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_are_written_by_side_with_teams_that_count_from_1() {
        assert_eq!(words_for_bars(&[vec![1, 2], vec![0, 3]]), "2/3,1/4");
        assert_eq!(words_for_bars(&[vec![1], vec![0]]), "2,1");
    }
}
