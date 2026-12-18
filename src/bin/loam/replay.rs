//! Playing recorded sessions again.

use crate::case::{header, write_bitmap};
use crate::row_log::RowLog;
use loam::session::Recording;
use loam::Land;
use std::fs;
use std::path::Path;

/// The files to write besides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outputs<'a> {
    /// For an image of the whole map's land before the first frame.
    pub land: Option<&'a str>,
    /// The same after the last frame.
    pub land_after: Option<&'a str>,
    /// For the session frame by frame, as a shot run that `loam free` can read.
    pub rows: Option<&'a str>,
}

impl<'a> Outputs<'a> {
    /// `options` are the words of the command after the recording, in any order.
    pub fn parse(options: &[&'a str]) -> Option<Outputs<'a>> {
        let mut outputs = Outputs::default();
        for option in options.chunks(2) {
            match *option {
                ["--land", file] => outputs.land = Some(file),
                ["--land-after", file] => outputs.land_after = Some(file),
                ["--rows", file] => outputs.rows = Some(file),
                _ => return None,
            }
        }
        Some(outputs)
    }

    /// What the header calls the land. Without an image, the name that one next to the rows should
    /// get.
    fn land_name(&self) -> String {
        let image = self.land.map(Path::new).and_then(Path::file_name).map(|name| name.to_owned());
        let beside_rows =
            || Path::new(self.rows?).with_extension("pbm").file_name().map(|name| name.to_owned());
        let name = image.or_else(beside_rows).unwrap_or_default();
        name.to_string_lossy().into_owned()
    }
}

/// Prints the state at the end of a recording, and fails if it is not the one the recording ends
/// with. The other files are written in any case, as that is when they are needed most.
pub fn replay(path: &str, outputs: Outputs) -> Result<(), String> {
    let in_file = |message: String| format!("{path}: {message}");
    let text = fs::read_to_string(path).map_err(|error| in_file(error.to_string()))?;
    let recording = Recording::parse(&text).map_err(in_file)?;
    let start = recording.begin().map_err(in_file)?;
    let mut log = RowLog::default();
    let session = if outputs == Outputs::default() {
        recording.replay()
    } else {
        recording.replay_watched(&mut log)
    };
    let session = session.map_err(in_file)?;
    log.finish(&session);

    let end = session.summary();
    println!("{end}");
    let header = header(start.world(), log.first_wind(), &outputs.land_name());
    if let Some(file) = outputs.land {
        write_land(file, &start.world().land)?;
        print!("{header}");
    }
    if let Some(file) = outputs.land_after {
        write_land(file, &session.world().land)?;
    }
    if let Some(file) = outputs.rows {
        write(file, (header + &log.table(start.world().characters().count())).as_bytes())?;
    }
    if end != recording.end {
        return Err(in_file(format!("the recording ends differently:\n{}", recording.end)));
    }
    Ok(())
}

fn write_land(file: &str, land: &Land) -> Result<(), String> {
    write(file, &write_bitmap(land.window_width(), land.window_pixels()))
}

fn write(file: &str, bytes: &[u8]) -> Result<(), String> {
    fs::write(file, bytes).map_err(|error| format!("{file}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::case::Case;

    #[test]
    fn options_come_in_any_order() {
        let both = Outputs { land: Some("a.pbm"), rows: Some("b.tsv"), ..Outputs::default() };
        let end = Outputs { land_after: Some("c.pbm"), ..both };
        let words = ["--land-after", "c.pbm", "--rows", "b.tsv", "--land", "a.pbm"];
        assert_eq!(Outputs::parse(&words), Some(end));
        assert_eq!(Outputs::parse(&["--land", "a.pbm", "--rows", "b.tsv"]), Some(both));
        assert_eq!(Outputs::parse(&["--rows", "b.tsv", "--land", "a.pbm"]), Some(both));
        assert_eq!(Outputs::parse(&[]), Some(Outputs::default()));
        assert_eq!(Outputs::parse(&["--rows"]), None);
        assert_eq!(Outputs::parse(&["--land", "a.pbm"]).unwrap().land_name(), "a.pbm");
        assert_eq!(Outputs::parse(&["--rows", "b.tsv"]).unwrap().land_name(), "b.pbm");
    }

    #[test]
    fn the_header_and_the_land_come_back_as_they_were() {
        use loam::maps::MapKind;
        use loam::session::Session;
        use loam::{Controls, Fixed};
        let folder = std::env::temp_dir().join("loam_header_test");
        fs::create_dir_all(&folder).unwrap();
        let file = |name: &str| folder.join(name).to_str().unwrap().to_string();
        let (recording, land, rows) = (file("session.txt"), file("start.pbm"), file("rows.tsv"));

        let mut session =
            Session::begin(MapKind::Caves, 5).with_rope_reach(Fixed::from_pixels(378));
        session.set_wind(Fixed::from_units(-3744));
        let first = session.world().clone();
        let session = session.advance(Controls::default());
        fs::write(&recording, session.recording()).unwrap();
        let outputs = Outputs { land: Some(&land), rows: Some(&rows), ..Outputs::default() };
        replay(&recording, outputs).unwrap();

        let case = Case::load(Path::new(&rows)).unwrap();
        // The rows have no place for the practice map's shapes of beams and cuts.
        let without_shapes = loam::Rules {
            beam_pictures: Vec::new(),
            cut_pictures: Vec::new(),
            ..first.rules.clone()
        };
        assert_eq!(case.rules, without_shapes);
        assert!(case.land == first.land);
        assert_eq!((case.rows.len(), case.prefixes.len()), (2, first.characters().count()));
        fs::remove_dir_all(&folder).unwrap();
    }
}
