//! Playing a recorded run from the end of one turn to the end of the next. Whose turn it is and what
//! phase it is in comes from the game itself here, and from the case only the input.
//!
//! Rules: specs/05-columns.md, "Whole turns with the turn flow".

use crate::case::turns::Turns;
use crate::case::Case;
use crate::columns::Row;
use crate::flow_columns::{
    columns_of, input_of_frame, value_of_event, Column, Source, Start, MILLISECONDS_PER_FRAME,
};
use crate::predict::{character_in_row, character_rows, Predicted};
use loam::game::Frame;
use loam::{Bodies, Game, Interlude, Vector, Weapon, World};

/// What came out, and what the case does not tell although the game had to know it.
pub struct Played {
    pub predicted: Predicted,
    pub not_told: Vec<String>,
}

/// Predicts every row after the first from the top of the case, the first row, and the input of the
/// others. Nothing else in those is even read.
pub fn play(case: &Case) -> Result<Played, String> {
    let columns = columns_of(case);
    let mut game = game_at_start(case)?;
    let mut flown: Bodies = game.world().bodies.clone();
    let mut flown_to: Option<Vector> = None;
    let mut rows = Vec::with_capacity(case.rows.len());
    let mut land = case.land.clone();
    let mut not_told = Vec::new();
    for (index, values) in case.rows.iter().enumerate() {
        let whole_row = Row { columns: &case.columns, values, prefix: "" };
        game.set_wind(whole_row.fixed("wind")?);
        let player = game.player().map(|number| (number, game.world().character(number).team));
        let (input, strokes) = input_of_frame(case, values, player)?;
        if input.selection.is_some_and(|selection| selection.weapon == Weapon::Other) {
            let name = whole_row.text("in_select_weapon")?;
            not_told
                .push(format!("row {index}: how the selected weapon, {name}, is aimed and used"));
        }
        if whole_row.flag("in_team_gone")? {
            not_told.push(format!("row {index}: which team leaves the game"));
        }

        let start = Start { game: &game, flown: &flown, flown_to };
        let mut row = row_at_start(case, &columns, values, &start)?;
        if index + 1 == case.rows.len() {
            // The frame of the last row is only played for the events in it.
            land.clone_from(&game.world().land);
        }
        let frame = game.play_frame(&input, &strokes);
        for (value, column) in row.iter_mut().zip(&columns) {
            if column.source == Source::Events {
                *value = value_of_event(column, &frame.orders);
            }
        }
        if index > 0 {
            rows.push(row);
        }
        not_told.extend(unknown_weapon(&frame).map(|unknown| format!("row {index}: {unknown}")));
        (game, flown) = (frame.game, frame.flown);
        flown_to = flown.projectiles().next().map(|projectile| projectile.position);
        // The tool for it ends the turn in the frame after the one of the fire key.
        if let Some((_, team)) = player.filter(|_| whole_row.flag("in_surrender") == Ok(true)) {
            game.surrender(team);
        }
    }
    Ok(Played { predicted: Predicted { rows, land }, not_told })
}

/// The row as far as it is known before its frame is played: without the events of that.
fn row_at_start(
    case: &Case,
    columns: &[Column],
    values: &[String],
    start: &Start,
) -> Result<Vec<String>, String> {
    let value = |(index, column): (usize, &Column)| match column.source {
        Source::Case => Ok(values[index].clone()),
        Source::Events => Ok(String::new()),
        Source::Start => start
            .value(column)
            .ok_or_else(|| format!("no rule here knows the column \"{}\"", case.columns[index])),
    };
    columns.iter().enumerate().map(value).collect()
}

/// The game as the run begins, when a turn has just ended.
fn game_at_start(case: &Case) -> Result<Game, String> {
    let Some(Turns { rules, interlude, unrest }) = &case.turns else {
        return Err("the case has no settings for the turns, so there is no flow to play".into());
    };
    let values = case.rows.first().ok_or("the case has no rows")?;
    let whole_row = Row { columns: &case.columns, values, prefix: "" };
    if whole_row.text("phase")? != "between" {
        return Err("the case does not begin between two turns".into());
    }
    let mut characters = Vec::new();
    let mut present = Vec::new();
    for (number, row) in character_rows(case, values).enumerate() {
        characters.push(character_in_row(case, number, &row)?);
        present.push(row.is_present()?);
    }
    // For the grave of somebody who is not in the run any team gives the same rows.
    let team_of = |number| case.grave_teams.get(number).copied().flatten().unwrap_or(0);
    let graves = whole_row.graves(&[], team_of)?;

    let mut world = World::new(case.rules.clone(), case.land.clone(), Vec::new());
    world.frame = whole_row.number("frame")?;
    world.rules.gravity = whole_row.fixed("gravity_now")?;
    world.unrest = *unrest;
    world.bodies = Bodies::among_unknown(characters, |number| present[number], graves);
    let clock = whole_row.number("turn_clock")? / MILLISECONDS_PER_FRAME;
    Ok(Game::take_up(world, rules.clone(), Interlude { clock, ..interlude.clone() }))
}

/// What nobody tells about the weapon that a character finds in its hand as its turn starts.
fn unknown_weapon(frame: &Frame) -> Option<String> {
    let starts = |orders: &loam::Orders| orders.situation.turn_starts.is_some();
    let number = frame.orders.iter().position(starts)?;
    match frame.game.weapon() {
        Weapon::None => Some(format!(
            "which weapon the game picks for c{number}, whose last one is none or used up"
        )),
        Weapon::Described(weapon) => Some(format!(
            "whether c{number} holds up its weapon, other {}, when it has nothing to do",
            weapon.number
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
