//! Running the simulation along a recorded run.

use crate::case::Case;
use crate::columns::{is_given, Prediction, Row};
use crate::grave_columns::{grave_place_name, grave_value};
use crate::outsider_columns::{is_outsider_given, outsider_value};
use crate::piece_columns::{is_piece_start, piece_value};
use crate::projectile_columns::projectile_value;
use crate::trap_columns::trap_value;
use loam::bodies::Standing;
use loam::trap::Trap;
use loam::{Bodies, Character, Grave, Land, Projectile, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Every frame starts from the recorded truth, so each row is judged on its own.
    Step,
    /// Only the first row is given; errors add up as they would in a game.
    Free,
}

/// What the simulation makes of a run.
pub struct Predicted {
    /// Every row after the first, as the text of all its columns.
    pub rows: Vec<Vec<String>>,
    /// The land after the last frame.
    pub land: Land,
}

/// Predicts every row after the first. Inputs and given facts are copied from the case, and a case with
/// a column that is neither predicted nor known to be given is refused.
///
/// Rows do not hold the land. So in both modes the holes in it are those of the program's blasts.
pub fn predict(case: &Case, mode: Mode) -> Result<Predicted, String> {
    let mut world = World::new(case.rules.clone(), case.land.clone(), Vec::new());
    let mut rows: Vec<Vec<String>> = Vec::with_capacity(case.rows.len());
    for (index, next_row) in case.rows.iter().enumerate().skip(1) {
        let start = &case.rows[index - 1];
        if mode == Mode::Step || index == 1 {
            put_in_place(&mut world, case, start)?;
        }
        let whole_row = Row { columns: &case.columns, values: start, prefix: "" };
        if whole_row.has("wind") {
            world.rules.wind = whole_row.fixed("wind")?;
        }
        // Low gravity may end during a run.
        if whole_row.has("gravity_now") {
            world.rules.gravity = whole_row.fixed("gravity_now")?;
        }
        let mut orders = Vec::new();
        for (number, row) in character_rows(case, start).enumerate() {
            let character = world.character_mut(number);
            character.place_in_order = row.place_in_order()?;
            character.weapon_in_use = row.weapon_in_use()?;
            character.throw_settings = row.throw_settings()?;
            let row_before =
                index.checked_sub(2).map(|before| Row { values: &case.rows[before], ..row });
            let next_row = Row { values: next_row, ..row };
            orders.push(row.orders(row_before.as_ref(), &next_row, &case.other_weapons)?);
        }
        for (number, place) in whole_row.grave_places()? {
            world.bodies.set_grave_place(number, place);
        }
        world.bodies.sort_by_place();
        let after_flight = world.after_flight(&orders);
        let flown: Vec<Character> = after_flight.characters().cloned().collect();
        let (flown_pieces, flown_projectile): (Vec<Projectile>, Vec<Projectile>) =
            after_flight.projectiles().cloned().partition(|body| body.piece_number.is_some());
        let flown_projectile = flown_projectile.into_iter().next();
        let pieces_before = after_flight.bodies.pieces_made();
        world = after_flight.after_orders(&orders);
        let next_whole_row = Row { values: next_row, ..whole_row };
        start_new_pieces_as_given(&mut world, &next_whole_row, pieces_before)?;
        if let Some(row_of_this_frame) = rows.last_mut() {
            mark_close_hits(case, row_of_this_frame, &world);
        }
        if !case.describes_projectiles() {
            // The run ends before any blast could matter, and does not tell the wind. A shot that
            // flew on here would go elsewhere, and could come down on the character.
            world.bodies.forget_projectiles();
        }

        let value = |column: &str| {
            if column == "frame" {
                return Some(world.frame.to_string());
            }
            let of_others = projectile_value(&world, flown_projectile.as_ref(), column);
            let of_others = of_others.or_else(|| trap_value(&world, column));
            let of_others = of_others.or_else(|| piece_value(&world, &flown_pieces, column));
            let of_others = of_others.or_else(|| outsider_value(&world, column));
            of_others.or_else(|| grave_value(&world, column)).or_else(|| {
                let (number, column) = case.owner(column)?;
                if column == "hit_close" {
                    // That belongs to the next frame, which has not run yet. It is put in then.
                    return Some("0".to_string());
                }
                let (character, after_flight) = (world.character(number), &flown[number]);
                let rope_run = case.describes_rope();
                let present = world.bodies.is_present(number);
                Prediction { character, after_flight, rope_run, present }.value(column)
            })
        };
        let value_or_given = |(column, given): (&String, &String)| match value(column) {
            Some(value) => Ok(value),
            None if given_name(case, column).is_some() => Ok(given.clone()),
            None => Err(format!("no rule here knows the column \"{column}\"")),
        };
        rows.push(case.columns.iter().zip(next_row).map(value_or_given).collect::<Result<_, _>>()?);
    }
    Ok(Predicted { rows, land: world.land })
}

/// The cases give where each piece starts, so that a wrong count of random draws does not hide how it
/// flies (10, Block P, "Pieces"). A piece does not move in the frame that makes it, so it can be put
/// there afterwards.
fn start_new_pieces_as_given(
    world: &mut World,
    row: &Row,
    made_before: usize,
) -> Result<(), String> {
    for number in made_before..world.bodies.pieces_made() {
        let (Some((position, velocity)), Some(piece)) =
            (row.piece_start(number)?, world.bodies.piece_mut(number))
        else {
            continue;
        };
        (piece.position, piece.velocity) = (position, velocity);
    }
    Ok(())
}

/// Unlike the other columns, `hit_close` tells what happens in the row's own frame, as the inputs do.
/// So the row learns it only once that frame has run.
fn mark_close_hits(case: &Case, row: &mut [String], world: &World) {
    for (value, column) in row.iter_mut().zip(&case.columns) {
        if let Some((number, "hit_close")) = case.owner(column) {
            *value = u8::from(world.hit_close.contains(&number)).to_string();
        }
    }
}

/// The columns that a prediction takes over from the case, by their plain names.
pub fn given_columns(case: &Case) -> Vec<&str> {
    let mut given: Vec<&str> = Vec::new();
    for name in case.columns.iter().filter_map(|column| given_name(case, column)) {
        if !given.contains(&name) {
            given.push(name);
        }
    }
    given
}

/// The plain name of a column if it is one that cases give.
fn given_name<'a>(case: &Case, column: &'a str) -> Option<&'a str> {
    if let Some(place) = grave_place_name(column) {
        return Some(place);
    }
    if is_piece_start(column) || is_outsider_given(column) {
        return Some(column);
    }
    let plain_name = case.owner(column).map_or(column, |(_, name)| name);
    is_given(plain_name, case.describes_rope()).then_some(plain_name)
}

/// A character with all that the case tells about it. `row` is its own view of the row.
pub fn character_in_row(case: &Case, number: usize, row: &Row) -> Result<Character, String> {
    if case.rules.walks_need_a_pause && !row.knows_last_walk() {
        return Err("walk_delay is on, but the case does not tell about the last walk".into());
    }
    // Also for somebody who is gone, whose grave acts with the team.
    let team = case.teams[number];
    Ok(Character { team, ..row.character(case.water_dampings[number])? })
}

/// One view of a row per character, in which its columns have their plain names.
pub fn character_rows<'a>(case: &'a Case, values: &'a [String]) -> impl Iterator<Item = Row<'a>> {
    case.prefixes.iter().map(|prefix| Row { columns: &case.columns, values, prefix })
}

/// Puts everything that a row tells about into the world.
fn put_in_place(world: &mut World, case: &Case, values: &[String]) -> Result<(), String> {
    let mut characters = Vec::new();
    let mut standings = Vec::new();
    // Whoever is there in the frame before and gone on the row has died without the program
    // expecting it. A grave that is new on the row is theirs.
    let mut unexpected_dead = None;
    let whole_row = Row { columns: &case.columns, values, prefix: "" };
    let projectile_place = whole_row.projectile_place()?;
    for (number, row) in character_rows(case, values).enumerate() {
        let mut character = character_in_row(case, number, &row)?;
        let known = world.characters().nth(number);
        // No column tells how far a shot has got, how long a character has been dying, or when it last
        // moved its aim. A run does not start there, so the frame before knows.
        if let Some(known) = known {
            character.aim_pauses = known.aim_pauses;
            // The clock of the twin gun does tell.
            if row.frames_to_shot()?.is_none() {
                character.shot_weapon = known.shot_weapon;
                character.wait_before_shot = known.wait_before_shot;
            }
            character.wait_after_shot = known.wait_after_shot;
            character.frames_dying = known.frames_dying;
        }
        characters.push(character);
        if known.is_some() && world.bodies.is_present(number) && !row.is_present()? {
            unexpected_dead.get_or_insert(number);
        }
        // Not every case tells the projectile's place.
        let is_behind = match projectile_place {
            Some(place) => row.place_in_order()? > place,
            None => known.is_some() && world.bodies.standing(number) == Standing::BehindProjectiles,
        };
        standings.push(match is_behind {
            _ if !row.is_present()? => Standing::Gone,
            true => Standing::BehindProjectiles,
            false => Standing::BeforeProjectiles,
        });
    }
    world.frame = whole_row.number("frame")?;
    world.outsiders = whole_row.outsiders()?;
    if let Some(random) = whole_row.random()? {
        world.random = random;
    }
    let known: Vec<Grave> = world.bodies.graves().cloned().collect();
    let team_of_dead = case.teams[unexpected_dead.unwrap_or(0)];
    let team_of_new = |number| case.grave_teams.get(number).copied().flatten();
    let graves = whole_row.graves(&known, |number| team_of_new(number).unwrap_or(team_of_dead))?;
    let last_seen = graves.iter().map(|grave| grave.number + 1).max().unwrap_or(0);
    let made = world.bodies.graves_made().max(last_seen);
    let known_traps: Vec<Trap> = world.bodies.traps().cloned().collect();
    let traps = whole_row.traps(&known_traps, world.frame)?;
    let known_pieces: Vec<Projectile> = world.projectiles().cloned().collect();
    // The columns name a weapon, and the game's settings tell which of its records that is.
    let as_set =
        |body: Projectile| Projectile { record: body.record.as_set_in(&case.rules), ..body };
    let mut projectiles: Vec<Projectile> =
        whole_row.projectile()?.into_iter().map(as_set).collect();
    projectiles.extend(whole_row.pieces(&known_pieces)?);
    let pieces_made = world.bodies.pieces_made();
    let arrow = whole_row.arrow(shooter(case, values)?)?;
    world.bodies = Bodies::with_places(characters, |number| standings[number], projectiles)
        .with_graves(graves, made)
        .with_traps(traps)
        .with_pieces_made(pieces_made);
    if let Some(arrow) = arrow {
        world.bodies = std::mem::take(&mut world.bodies).with_arrow(arrow);
    }
    Ok(())
}

/// No column names who has shot what flies. It is the one with the turn, which the shot has not ended yet.
fn shooter(case: &Case, values: &[String]) -> Result<usize, String> {
    for (number, row) in character_rows(case, values).enumerate() {
        if row.number_or("has_turn", 0)? > 0 {
            return Ok(number);
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests;
