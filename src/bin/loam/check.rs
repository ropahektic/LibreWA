//! Comparing predictions with recorded runs, and summing up where they part.

use crate::case::Case;
use crate::predict::{predict, Mode};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// How many runs are named per kind of difference.
const EXAMPLES_PER_KIND: usize = 4;

/// Runs every case of a folder in both modes and prints what came out. Differences in the
/// `ignored` columns do not count; a plain name stands for that column of every character.
pub fn check_folder(folder: &Path, ignored: &[&str]) -> Result<(), String> {
    let paths = case_files(folder)?;
    let mut reports = [Report::new(Mode::Step), Report::new(Mode::Free)];
    for path in &paths {
        let case = Case::load(path)?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        for report in &mut reports {
            let in_run = |message| format!("{name}: {message}");
            let predicted = predict(&case, report.mode).map_err(in_run)?.rows;
            report.add(&name, &compare(&case, &predicted, ignored));
        }
    }
    for report in &reports {
        report.print();
    }
    Ok(())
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

fn compare(case: &Case, predicted: &[Vec<String>], ignored: &[&str]) -> Comparison {
    let is_ignored = |column: &str| {
        let plain_name = case.owner(column).map_or(column, |(_, name)| name);
        ignored.contains(&column) || ignored.contains(&plain_name)
    };
    let wrong_columns = |index: usize| -> Vec<usize> {
        let (recorded, predicted) = (&case.rows[index + 1], &predicted[index]);
        (0..case.columns.len())
            .filter(|&column| recorded[column] != predicted[column])
            .filter(|&column| !is_ignored(&case.columns[column]))
            .collect()
    };
    let wrong_frames: Vec<usize> =
        (0..predicted.len()).filter(|&index| !wrong_columns(index).is_empty()).collect();
    let describe_frame =
        |&index: &usize| describe(case, index, &predicted[index], &wrong_columns(index));
    Comparison {
        frames: predicted.len(),
        exact_frames: predicted.len() - wrong_frames.len(),
        first_difference: wrong_frames.first().map(describe_frame),
    }
}

/// Puts the wrong columns of the row after `index` into words.
fn describe(case: &Case, index: usize, predicted: &[String], wrong: &[usize]) -> Difference {
    let (start, recorded) = (&case.rows[index], &case.rows[index + 1]);
    let value = |row: &[String], name: &str| {
        let column = case.columns.iter().position(|column| column == name);
        column.map_or(String::new(), |column| row[column].clone())
    };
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
            value(start, &state),
            value(recorded, &state),
            names.join(" ")
        ),
        details: format!("after frame {}: {}", value(start, "frame"), values.join(", ")),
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
