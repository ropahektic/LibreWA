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
use loam::{Bodies, Game, Interlude, Phase, Projectile, Weapon, World};

/// What came out, and what the case does not tell although the game had to know it.
pub struct Played {
    pub predicted: Predicted,
    pub not_told: Vec<String>,
}

/// Predicts every row after the first from the top of the case, the first row, and the input of the
/// others. Nothing else in those is even read.
pub fn play(case: &Case) -> Result<Played, String> {
    let turns =
        case.turns.as_ref().ok_or("the case has no settings for the turns, so no flow to play")?;
    let columns = columns_of(case);
    let mut game = game_at_start(case, turns)?;
    let mut flown: Bodies = game.world().bodies.clone();
    let mut flown_projectile: Option<Projectile> = None;
    let mut rows = Vec::with_capacity(case.rows.len());
    let mut land = case.land.clone();
    let mut not_told = Vec::new();
    for (index, values) in case.rows.iter().enumerate() {
        let whole_row = Row { columns: &case.columns, values, prefix: "" };
        game.set_wind(whole_row.fixed("wind")?);
        for (number, row) in character_rows(case, values).enumerate() {
            game.set_throw_settings(number, row.throw_settings()?);
        }
        let player = game.player().map(|number| (number, game.world().character(number).team));
        let (mut input, strokes) = input_of_frame(case, &turns.weapons, values, player)?;
        // No column tells the setting keys yet. The settings that change on the next row do (03).
        if let (Some((number, _)), Some(next)) = (player, case.rows.get(index + 1)) {
            let prefix = &case.prefixes[number];
            let settings_on =
                |values: &[String]| Row { columns: &case.columns, values, prefix }.throw_settings();
            input.controls.setting = settings_on(values)? != settings_on(next)?;
        }
        if input.selection.is_some_and(|selection| selection.weapon == Weapon::Other) {
            let name = whole_row.text("in_select_weapon")?;
            not_told
                .push(format!("row {index}: how the selected weapon, {name}, is aimed and used"));
        }

        let start =
            Start { game: &game, flown: &flown, flown_projectile: flown_projectile.as_ref() };
        let mut row = row_at_start(case, &columns, values, &start)?;
        if index + 1 == case.rows.len() {
            // The frame of the last row is only played for the events in it.
            land.clone_from(&game.world().land);
        }
        let (phase, weapon) = (game.phase(), game.weapon());
        let frame = game.play_frame(&input, &strokes);
        let begins_retreat = matches!(frame.game.phase(), Phase::Retreat { .. });
        if let (Phase::Running, Weapon::Described(weapon)) = (phase, weapon) {
            not_told.extend(begins_retreat.then(|| {
                format!(
                    "row {index}: whether the turn goes on after a use of other {}",
                    weapon.number
                )
            }));
        }
        for (value, column) in row.iter_mut().zip(&columns) {
            if column.source == Source::Events {
                *value = value_of_event(column, &frame.orders);
            }
        }
        if index > 0 {
            rows.push(row);
        }
        (game, flown) = (frame.game, frame.flown);
        flown_projectile = flown.projectiles().next().cloned();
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
fn game_at_start(case: &Case, turns: &Turns) -> Result<Game, String> {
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
    let mut graves = whole_row.graves(&[], team_of)?;
    for grave in &mut graves {
        let place = turns.grave_places.get(grave.number);
        grave.place_in_order =
            *place.ok_or_else(|| format!("no place is given for grave {}", grave.number))?;
    }

    let mut world = World::new(case.rules.clone(), case.land.clone(), Vec::new());
    world.frame = whole_row.number("frame")?;
    world.rules.gravity = whole_row.fixed("gravity_now")?;
    world.unrest = turns.unrest;
    world.bodies =
        Bodies::among_unknown(characters, |number| present[number], graves, turns.last_other_place);
    let clock = whole_row.number("turn_clock")? / MILLISECONDS_PER_FRAME;
    let mut interlude = Interlude { clock, ..turns.interlude.clone() };
    // The shown health may still be on its way from the turn before.
    for (past, row) in interlude.characters.iter_mut().zip(character_rows(case, values)) {
        past.displayed_health = Some(row.fixed("shown_health")?);
    }
    Ok(Game::take_up(world, turns.rules.clone(), interlude))
}

#[cfg(test)]
mod tests;
