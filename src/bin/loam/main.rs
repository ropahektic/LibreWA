//! The `loam` command: runs the simulation over recorded cases.
//!
//! All knowledge about files lives in this program; the simulation is the library next to it.

mod case;
mod check;
mod columns;
mod flow;
mod flow_columns;
mod grave_columns;
mod outsider_columns;
mod page;
mod piece_columns;
mod predict;
mod projectile_columns;
mod replay;
mod rope_columns;
mod row_log;
mod trap_columns;

use case::{write_bitmap, Case};
use predict::{Mode, Predicted};
use replay::Outputs;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage:
  loam step <run.tsv>    predict every row from the recorded row before it
  loam free <run.tsv>    start from the first row and go on from the program's own rows
  loam flow <run.tsv>    play a whole turn from the top of the case, the first row and the input,
                         turns and all
                         all three take --land-after <file.pbm>, for the land after the last frame:
                         the same part of the map as in the case's land image
  loam check <folder> [--ignore <column>,<column>...]
                         run step and free over every case in a folder, or flow over those with
                         whole turns, and report the differences
  loam list <folder>     do the same, and print every single value that differs
  loam replay <file>     play a recorded session again and print the state at its end
                         --land <file.pbm>  also write the land of the whole map at the start, and
                                            print the settings as the header lines of a case
                         --land-after <file.pbm>  also write the land after the last frame
                         --rows <file.tsv>  also write every frame, laid out like a shot run
  loam page              build the playable page, play/index.html, from the project folder";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let result = match arguments[..] {
        ["step", path] => answer(path, Mode::Step, None),
        ["step", path, "--land-after", file] => answer(path, Mode::Step, Some(file)),
        ["free", path] => answer(path, Mode::Free, None),
        ["free", path, "--land-after", file] => answer(path, Mode::Free, Some(file)),
        ["flow", path] => answer_flow(path, None),
        ["flow", path, "--land-after", file] => answer_flow(path, Some(file)),
        ["check", folder] => check::check_folder(Path::new(folder), &[]),
        ["check", folder, "--ignore", columns] => {
            let ignored: Vec<&str> = columns.split(',').collect();
            check::check_folder(Path::new(folder), &ignored)
        }
        ["list", folder] => check::list_differences(Path::new(folder)),
        ["replay", path, ref options @ ..] => match Outputs::parse(options) {
            Some(outputs) => replay::replay(path, outputs),
            None => Err(USAGE.to_string()),
        },
        ["page"] => page::build(),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// One line of a table.
fn line(texts: &[String]) -> String {
    texts.join("\t") + "\n"
}

/// Prints the column names and one predicted row for every row of the run except the last, and names the
/// columns that are not predicted, apart from that table. Writes the land as it is then to `land_file`,
/// if there is one.
fn answer(path: &str, mode: Mode, land_file: Option<&str>) -> Result<(), String> {
    let case = Case::load(Path::new(path))?;
    let predicted = predict::predict(&case, mode)?;
    eprintln!("columns taken from the case: {}", predict::given_columns(&case).join(" "));
    print(&case, &predicted, land_file)
}

/// The same for a whole turn. What the case does not tell about it is named apart from the table too.
fn answer_flow(path: &str, land_file: Option<&str>) -> Result<(), String> {
    let case = Case::load(Path::new(path))?;
    let played = flow::play(&case)?;
    for unknown in &played.not_told {
        eprintln!("the case does not tell: {unknown}");
    }
    print(&case, &played.predicted, land_file)
}

fn print(case: &Case, predicted: &Predicted, land_file: Option<&str>) -> Result<(), String> {
    if let Some(file) = land_file {
        let image = write_bitmap(predicted.land.window_width(), predicted.land.window_pixels());
        fs::write(file, image).map_err(|error| format!("{file}: {error}"))?;
    }
    let mut text = line(&case.columns);
    for row in &predicted.rows {
        text += &line(row);
    }
    io::stdout().write_all(text.as_bytes()).map_err(|error| error.to_string())
}
