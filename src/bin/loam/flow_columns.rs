//! The columns of a whole turn. The simulation carries the turn along here, so a case gives nothing but the
//! input.
//!
//! Rules: specs/05-columns.md, "Whole turns with the turn flow".

use crate::case::turns::selection_named;
use crate::case::Case;
use crate::columns::{word_for_weapon, Prediction, Row};
use crate::grave_columns::grave_value;
use crate::projectile_columns::projectile_value;
use loam::game::Stroke;
use loam::{Bodies, Game, Orders, Phase, TeamInput, TurnStart, Vector, Weapon};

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

/// The input that belongs to no character.
const INPUTS_OF_ALL: [&str; 7] = [
    "wind",
    "in_select_team",
    "in_select_weapon",
    "in_skip",
    "in_surrender",
    "in_team_gone",
    "in_damage_message",
];

/// What the turn does to a character during the frame of the row.
const EVENTS: [&str; 5] = ["in_select", "in_select_late", "in_pause", "in_turn_end", "in_die"];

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
        let source = if inputs.contains(&name) {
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
        selection: if selects {
            selection_named(whole_row.text("in_select_weapon")?, &case.other_weapons)?
        } else {
            None
        },
        skips_turn: whole_row.flag("in_skip")?,
    };
    Ok((input, strokes))
}

/// The game when the frame of a row begins, and what the frame before has shown.
pub struct Start<'a> {
    pub game: &'a Game,
    /// Everybody after the first half of the frame before.
    pub flown: &'a Bodies,
    /// Where the projectile had got to by then.
    pub flown_to: Option<Vector>,
}

impl Start<'_> {
    /// `None` for a column that nobody here knows.
    pub fn value(&self, column: &Column) -> Option<String> {
        let world = self.game.world();
        let Some(number) = column.owner else {
            return self
                .value_of_turn(column.name)
                .or_else(|| projectile_value(world, self.flown_to, column.name))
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
            "shown_health" => game.shown_health(number),
            _ => return None,
        };
        Some(number.to_string())
    }
}

/// How often an event of this name happens to its character in a frame with these orders.
pub fn value_of_event(column: &Column, orders: &[Orders]) -> String {
    let situation = &orders[column.owner.unwrap_or(0)].situation;
    let count = match column.name {
        // Every turn start comes with a select of the game's own.
        "in_select" => {
            i32::from(situation.turn_starts == Some(TurnStart::ByKey))
                + i32::from(situation.selection.is_some())
        }
        "in_select_late" => (situation.turn_starts == Some(TurnStart::ByItself)).into(),
        "in_pause" => situation.turn_pauses.into(),
        "in_turn_end" => situation.turn_ends.into(),
        _ => situation.starts_dying.into(),
    };
    count.to_string()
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
