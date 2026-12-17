//! Where whole turns part from their recordings. An error in the flow of the turn moves everything that
//! comes after it, so the flow is judged apart from the motion.
//!
//! Rules: specs/05-columns.md, "Whole turns with the turn flow", "Reading".

use super::{names_column, wrong_columns, wrong_pixels};
use crate::case::Case;
use crate::flow::Played;

/// So many wrong columns of a row are shown.
const COLUMNS_SHOWN: usize = 6;

/// The phase, the clocks and whose turn it is.
const FLOW: [&str; 5] =
    ["phase", "turn_clock", "retreat_clock", "start_wait_clock", "char_on_turn"];

/// All the other columns that the flow of the turn decides.
const REST_OF_TURN: [&str; 18] = [
    "start_wait_on",
    "activity",
    "bar_order",
    "gravity_now",
    "shown_health",
    "has_turn",
    "paused",
    "weapon",
    "other_kind",
    "weapon_raised",
    "weapon_in_use",
    "weapons_on",
    "input_lock",
    "in_select",
    "in_select_late",
    "in_pause",
    "in_turn_end",
    "in_die",
];

/// Columns that are judged together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Flow,
    Motion,
    RestOfTurn,
}

impl Part {
    const ALL: [Part; 3] = [Part::Flow, Part::Motion, Part::RestOfTurn];

    fn of(case: &Case, column: &str) -> Part {
        if names_column(&FLOW, case, column) {
            Part::Flow
        } else if names_column(&REST_OF_TURN, case, column) {
            Part::RestOfTurn
        } else {
            Part::Motion
        }
    }

    fn name(self) -> &'static str {
        match self {
            Part::Flow => "flow",
            Part::Motion => "motion",
            Part::RestOfTurn => "rest of the turn",
        }
    }
}

/// The results of all runs with whole turns.
#[derive(Default)]
pub struct TurnReport {
    runs: usize,
    /// How many runs are exact in each part.
    exact: [usize; Part::ALL.len()],
    lines: Vec<String>,
}

impl TurnReport {
    pub fn add(&mut self, run: &str, case: &Case, played: &Played, ignored: &[&str]) {
        self.runs += 1;
        self.lines.push(format!("  {run}, {} rows", played.predicted.rows.len()));
        for (part, exact) in Part::ALL.into_iter().zip(&mut self.exact) {
            let found = first_difference(case, &played.predicted.rows, part, ignored);
            *exact += usize::from(found.is_none());
            let found = found.unwrap_or_else(|| "exact".to_string());
            self.lines.push(format!("    {}: {found}", part.name()));
        }
        if let Some(pixels) = wrong_pixels(case, &played.predicted.land) {
            self.lines.push(format!("    land after the run: {pixels} pixels wrong"));
        }
        for unknown in &played.not_told {
            self.lines.push(format!("    not told: {unknown}"));
        }
    }

    pub fn print(&self) {
        if self.runs == 0 {
            return;
        }
        let exact = Part::ALL.iter().zip(self.exact);
        let exact: Vec<String> =
            exact.map(|(part, runs)| format!("{} exact in {runs}", part.name())).collect();
        println!("Flow: {} runs, {}", self.runs, exact.join(", "));
        println!("  the first differences, with rows counted from 0:");
        for line in &self.lines {
            println!("{line}");
        }
    }
}

/// The first row in which a column of this part is wrong, with what is wrong there.
fn first_difference(
    case: &Case,
    predicted: &[Vec<String>],
    part: Part,
    ignored: &[&str],
) -> Option<String> {
    case.rows.iter().zip(1..).skip(1).zip(predicted).find_map(|((recorded, row), predicted)| {
        let mut wrong = wrong_columns(case, recorded, predicted);
        wrong.retain(|&column| {
            let column = &case.columns[column];
            Part::of(case, column) == part && !names_column(ignored, case, column)
        });
        let shown = wrong.iter().take(COLUMNS_SHOWN).map(|&column| {
            format!("{} {} not {}", case.columns[column], recorded[column], predicted[column])
        });
        let mut shown: Vec<String> = shown.collect();
        if wrong.len() > COLUMNS_SHOWN {
            shown.push(format!("and {} more", wrong.len() - COLUMNS_SHOWN));
        }
        (!wrong.is_empty()).then(|| format!("row {}: {}", row - 1, shown.join(", ")))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use loam::{Land, Rules};

    fn case_with(columns: &str, rows: &[&str]) -> Case {
        let words = |text: &str| text.split(' ').map(String::from).collect();
        Case {
            columns: words(columns),
            prefixes: vec!["c0_".to_string()],
            water_dampings: Vec::new(),
            teams: vec![0],
            grave_teams: Vec::new(),
            other_weapons: Vec::new(),
            rows: rows.iter().map(|row| words(row)).collect(),
            rules: Rules::default(),
            land: Land::empty(1, 1),
            turns: None,
            land_after: None,
        }
    }

    #[test]
    fn the_flow_is_judged_apart_from_the_motion_and_from_the_rest_of_the_turn() {
        let columns = "phase turn_clock c0_x c0_weapon";
        let rows = ["between 0 5 none", "between 0 6 none", "turn 80 7 rope", "turn 60 8 rope"];
        let case = case_with(columns, &rows);
        let predicted = case_with(columns, &["between 0 9 none", "turn 80 7 none", "turn 80 8 -"]);
        let first = |part| first_difference(&case, &predicted.rows, part, &[]);
        assert_eq!(first(Part::Flow).unwrap(), "row 3: turn_clock 60 not 80");
        assert_eq!(first(Part::Motion).unwrap(), "row 1: c0_x 6 not 9");
        assert_eq!(first(Part::RestOfTurn).unwrap(), "row 2: c0_weapon rope not none");
        assert_eq!(first_difference(&case, &predicted.rows, Part::Motion, &["x"]), None);
    }
}
