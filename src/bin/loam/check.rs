//! Comparing predictions with recorded runs, and summing up where they part.

mod turns;

use crate::case::Case;
use crate::flow::play;
use crate::predict::{predict, Mode, Predicted};
use loam::Land;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use turns::TurnReport;

/// How many runs are named per kind of difference.
const EXAMPLES_PER_KIND: usize = 4;

/// Runs every case of a folder in both modes and prints what came out. Differences in the
/// `ignored` columns do not count; a plain name stands for that column of every character.
pub fn check_folder(folder: &Path, ignored: &[&str]) -> Result<(), String> {
    let paths = case_files(folder)?;
    let mut reports = [Report::new(Mode::Step), Report::new(Mode::Free)];
    let mut turns = TurnReport::default();
    for path in &paths {
        let case = Case::load(path)?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let in_run = |message| format!("{name}: {message}");
        if case.turns.is_some() {
            let played = play(&case).map_err(in_run)?;
            turns.add(&name, &case, &played, ignored);
            continue;
        }
        for report in &mut reports {
            let predicted = predict(&case, report.mode).map_err(in_run)?;
            report.add(&name, &compare(&case, &predicted.rows, ignored));
            report.add_land(&name, wrong_pixels(&case, &predicted.land));
        }
    }
    for report in reports.iter().filter(|report| report.runs > 0) {
        report.print();
    }
    turns.print();
    Ok(())
}

/// What every command that fits the case makes of it, by the name of the mode.
fn all_predictions(case: &Case) -> Result<Vec<(String, Predicted)>, String> {
    if case.turns.is_some() {
        return Ok(vec![("Flow".to_string(), play(case)?.predicted)]);
    }
    let in_mode = |mode| predict(case, mode).map(|predicted| (format!("{mode:?}"), predicted));
    [Mode::Step, Mode::Free].into_iter().map(in_mode).collect()
}

/// Prints every single value that is wrong in any case of a folder, in every mode, as a table. The
/// frame is that of the wrong row itself.
pub fn list_differences(folder: &Path) -> Result<(), String> {
    println!("run\tmode\tframe\tcolumn\texpected\tpredicted");
    for path in &case_files(folder)? {
        let case = Case::load(path)?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let predictions = all_predictions(&case).map_err(|message| format!("{name}: {message}"))?;
        for (mode, predicted) in predictions {
            for (index, row) in predicted.rows.iter().enumerate() {
                let recorded = &case.rows[index + 1];
                let frame = value_in(&case, recorded, "frame");
                for column in wrong_columns(&case, recorded, row) {
                    let (column, expected, got) =
                        (&case.columns[column], &recorded[column], &row[column]);
                    println!("{name}\t{mode}\t{frame}\t{column}\t{expected}\t{got}");
                }
            }
        }
    }
    Ok(())
}

/// The columns in which two rows differ.
fn wrong_columns(case: &Case, recorded: &[String], predicted: &[String]) -> Vec<usize> {
    (0..case.columns.len()).filter(|&column| recorded[column] != predicted[column]).collect()
}

/// The value of a column, or nothing if the case does not have it.
fn value_in(case: &Case, row: &[String], name: &str) -> String {
    let column = case.columns.iter().position(|column| column == name);
    column.map_or(String::new(), |column| row[column].clone())
}

/// How many pixels of the land after the last row are wrong, if the case shows that land.
fn wrong_pixels(case: &Case, land: &Land) -> Option<usize> {
    let recorded = case.land_after.as_ref()?;
    let predicted = land.window_pixels();
    let differing = recorded.iter().zip(predicted).filter(|(recorded, pixel)| recorded != pixel);
    Some(differing.count() + recorded.len().abs_diff(predicted.len()))
}

fn case_files(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let paths = entries.filter_map(|entry| entry.ok().map(|entry| entry.path()));
    let is_case = |path: &PathBuf| path.extension().is_some_and(|extension| extension == "tsv");
    let mut paths: Vec<PathBuf> = paths.filter(is_case).collect();
    paths.sort();
    Ok(paths)
}

/// How one predicted run compares with its recording.
struct Comparison {
    frames: usize,
    exact_frames: usize,
    first_difference: Option<Difference>,
}

struct Difference {
    /// Which columns are wrong, and in which change of state. Runs with the same kind usually
    /// have the same cause.
    kind: String,
    /// The frame and the values.
    details: String,
}

/// Whether one of the names is that of the column. A plain name stands for the column of every character.
fn names_column(names: &[&str], case: &Case, column: &str) -> bool {
    let plain_name = case.owner(column).map_or(column, |(_, name)| name);
    names.contains(&column) || names.contains(&plain_name)
}

fn compare(case: &Case, predicted: &[Vec<String>], ignored: &[&str]) -> Comparison {
    let is_ignored = |column: &str| names_column(ignored, case, column);
    let wrong_after = |index: usize| -> Vec<usize> {
        let mut wrong = wrong_columns(case, &case.rows[index + 1], &predicted[index]);
        wrong.retain(|&column| !is_ignored(&case.columns[column]));
        wrong
    };
    let wrong_frames: Vec<usize> =
        (0..predicted.len()).filter(|&index| !wrong_after(index).is_empty()).collect();
    let describe_frame =
        |&index: &usize| describe(case, index, &predicted[index], &wrong_after(index));
    Comparison {
        frames: predicted.len(),
        exact_frames: predicted.len() - wrong_frames.len(),
        first_difference: wrong_frames.first().map(describe_frame),
    }
}

/// Puts the wrong columns of the row after `index` into words.
fn describe(case: &Case, index: usize, predicted: &[String], wrong: &[usize]) -> Difference {
    let (start, recorded) = (&case.rows[index], &case.rows[index + 1]);
    // The state that counts is that of the first character with a difference.
    let owner = wrong.iter().find_map(|&column| case.owner(&case.columns[column]));
    let state = format!("{}state", case.prefixes[owner.map_or(0, |(number, _)| number)]);
    let names: Vec<&str> = wrong.iter().map(|&column| case.columns[column].as_str()).collect();
    let values: Vec<String> = wrong
        .iter()
        .map(|&column| {
            format!("{} {} not {}", case.columns[column], recorded[column], predicted[column])
        })
        .collect();
    Difference {
        kind: format!(
            "{} -> {}: {}",
            value_in(case, start, &state),
            value_in(case, recorded, &state),
            names.join(" ")
        ),
        details: format!("after frame {}: {}", value_in(case, start, "frame"), values.join(", ")),
    }
}

/// The results of one mode over all runs.
struct Report {
    mode: Mode,
    runs: usize,
    exact_runs: usize,
    frames: usize,
    exact_frames: usize,
    /// The first difference of every failing run, by kind.
    first_differences: BTreeMap<String, Vec<String>>,
    /// The runs that show the land after their last row.
    lands: usize,
    /// Those whose land came out wrong.
    wrong_lands: Vec<String>,
}

impl Report {
    fn new(mode: Mode) -> Report {
        Report {
            mode,
            runs: 0,
            exact_runs: 0,
            frames: 0,
            exact_frames: 0,
            first_differences: BTreeMap::new(),
            lands: 0,
            wrong_lands: Vec::new(),
        }
    }

    fn add_land(&mut self, run: &str, wrong_pixels: Option<usize>) {
        self.lands += usize::from(wrong_pixels.is_some());
        if let Some(pixels) = wrong_pixels.filter(|&pixels| pixels > 0) {
            self.wrong_lands.push(format!("{run}: {pixels} pixels"));
        }
    }

    fn add(&mut self, run: &str, comparison: &Comparison) {
        self.runs += 1;
        self.frames += comparison.frames;
        self.exact_frames += comparison.exact_frames;
        match &comparison.first_difference {
            None => self.exact_runs += 1,
            Some(Difference { kind, details }) => {
                let runs = self.first_differences.entry(kind.clone()).or_default();
                runs.push(format!("{run} {details}"));
            }
        }
    }

    fn print(&self) {
        println!(
            "{:?}: {} of {} frames exact, {} of {} runs exact",
            self.mode, self.exact_frames, self.frames, self.exact_runs, self.runs
        );
        if self.lands > 0 {
            let exact = self.lands - self.wrong_lands.len();
            println!("  land after the run: {exact} of {} exact", self.lands);
        }
        for run in self.wrong_lands.iter().take(EXAMPLES_PER_KIND) {
            println!("       {run}");
        }
        let mut kinds: Vec<_> = self.first_differences.iter().collect();
        kinds.sort_by_key(|(_, runs)| std::cmp::Reverse(runs.len()));
        for (kind, runs) in kinds {
            println!("  {:4} runs: {kind}", runs.len());
            for run in runs.iter().take(EXAMPLES_PER_KIND) {
                println!("       {run}");
            }
        }
    }
}
