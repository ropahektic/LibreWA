//! The columns of characters outside the run (`u<i>_`): they only stand and idle, but that draws random
//! numbers (08, "Random draws", "Characters outside the run").

use crate::columns::{looks_of, Row};
use loam::looks::Outsider;
use loam::{State, World};

/// What a case tells about them and does not ask for: they stand as they are for the whole run.
const GIVEN: [&str; 4] = ["before", "state", "health", "sick_dose"];

impl Row<'_> {
    /// The characters outside the run, in the order of their numbers.
    pub fn outsiders(&self) -> Result<Vec<Outsider>, String> {
        let mut outsiders = Vec::new();
        for number in 0.. {
            let prefix = outsider_prefix(number);
            let row = Row { prefix: &prefix, ..*self };
            if !row.has("before") {
                break;
            }
            let state = row.text("state")?;
            outsiders.push(Outsider {
                before: usize::try_from(row.number("before")?)
                    .map_err(|_| format!("{prefix}before is below 0"))?,
                state: State::named(state).ok_or_else(|| format!("unknown state {state:?}"))?,
                health: row.number("health")?,
                sick_dose: row.number("sick_dose")?,
                looks: row.looks()?.ok_or_else(|| format!("no column \"{prefix}look\""))?,
            });
        }
        Ok(outsiders)
    }
}

fn outsider_prefix(number: usize) -> String {
    format!("u{number}_")
}

fn outsider_column_name(column: &str) -> Option<(usize, &str)> {
    let (number, name) = column.strip_prefix('u')?.split_once('_')?;
    Some((number.parse().ok()?, name))
}

/// Whether the column is one of an outsider's that the case gives.
pub fn is_outsider_given(column: &str) -> bool {
    outsider_column_name(column).is_some_and(|(_, name)| GIVEN.contains(&name))
}

/// The value of an outsider's look column, or `None` if `column` is not one.
pub fn outsider_value(world: &World, column: &str) -> Option<String> {
    let (number, name) = outsider_column_name(column)?;
    looks_of(&world.outsiders.get(number)?.looks, name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outsider_is_read_with_its_looks_and_shows_them_again() {
        let names = "frame u0_before u0_state u0_health u0_sick_dose u0_look u0_look_phase \
            u0_look_next u0_look_wait u0_look_hurt";
        let columns: Vec<String> = names.split_whitespace().map(String::from).collect();
        let values: Vec<String> = "7 2 standing 25 0 standing_weak 4681940 look_3 92 62"
            .split_whitespace()
            .map(String::from)
            .collect();
        let row = Row { columns: &columns, values: &values, prefix: "" };
        let outsiders = row.outsiders().unwrap();
        assert_eq!(outsiders.len(), 1);
        let outsider = &outsiders[0];
        assert_eq!((outsider.before, outsider.state, outsider.health), (2, State::Standing, 25));
        let mut world = World::new(Default::default(), loam::Land::empty(10, 10), Vec::new());
        world.outsiders = outsiders;
        let shown = |column| outsider_value(&world, column).unwrap();
        assert_eq!([shown("u0_look"), shown("u0_look_next")], ["standing_weak", "look_3"]);
        assert_eq!(
            [shown("u0_look_phase"), shown("u0_look_wait"), shown("u0_look_hurt")],
            ["4681940", "92", "62"]
        );
        assert_eq!(outsider_value(&world, "u0_state"), None);
    }

    #[test]
    fn only_the_standing_facts_of_an_outsider_are_given() {
        assert!(is_outsider_given("u3_before") && is_outsider_given("u0_sick_dose"));
        assert!(!is_outsider_given("u3_look_phase") && !is_outsider_given("unknown_state"));
    }
}
