//! Reading case files: a recorded run and the land around it.

mod bitmap;
mod settings;
pub mod turns;

use bitmap::read_bitmap;
pub use bitmap::write_bitmap;
use loam::{Fixed, Land, OtherWeapon, Rules, TurnEndHold, World};
use settings::{team_key, water_damping_key, Settings};
use std::fs;
use std::path::Path;
use std::str::FromStr;
use turns::Turns;

/// One recorded run. Values stay text until somebody needs them.
pub struct Case {
    pub columns: Vec<String>,
    /// What the column names of each character begin with, in the order in which they act. Nothing,
    /// in a case that says nothing of `bodies` and so has one character.
    pub prefixes: Vec<String>,
    /// How much speed water leaves each character, in the same order.
    pub water_dampings: Vec<Fixed>,
    /// Which team each character is in, in the same order. Teams count from 0, as they act.
    pub teams: Vec<usize>,
    /// The team of each grave of the run, counted in the same way, by the grave's number. `None` is
    /// for the grave of somebody who is not in the run. Empty if the case does not tell.
    pub grave_teams: Vec<Option<usize>>,
    /// The weapons that the rows call `other`, by the number in their column `other_kind`.
    pub other_weapons: Vec<OtherWeapon>,
    pub rows: Vec<Vec<String>>,
    pub rules: Rules,
    pub land: Land,
    /// How the turns go, if the case is about them.
    pub turns: Option<Turns>,
    /// The pixels of the same part of the map after the last row, if the case has them.
    pub land_after: Option<Vec<bool>>,
}

impl Case {
    pub fn load(path: &Path) -> Result<Case, String> {
        let in_file = |message| format!("{}: {message}", path.display());
        let text = fs::read_to_string(path).map_err(|error| in_file(error.to_string()))?;
        let (settings, table): (Vec<&str>, Vec<&str>) =
            text.lines().filter(|line| !line.is_empty()).partition(|line| line.starts_with('#'));
        let settings = Settings::parse(&settings);

        let mut table = table.into_iter().map(|line| line.split('\t').map(String::from).collect());
        let columns: Vec<String> = table.next().ok_or_else(|| in_file("no column names".into()))?;
        let rows: Vec<Vec<String>> = table.collect();
        if rows.iter().any(|row| row.len() != columns.len()) {
            return Err(in_file("a row does not fit the column names".into()));
        }
        let prefixes = settings.prefixes().map_err(in_file)?;
        let other_weapons = settings.other_weapons().map_err(in_file)?;
        Ok(Case {
            turns: settings.turns(prefixes.len(), &other_weapons).map_err(in_file)?,
            rules: settings.rules().map_err(in_file)?,
            land: load_land(path, &settings).map_err(in_file)?,
            land_after: load_land_after(path, &settings).map_err(in_file)?,
            water_dampings: settings.water_dampings(prefixes.len()).map_err(in_file)?,
            teams: settings.teams(prefixes.len()).map_err(in_file)?,
            grave_teams: settings.grave_teams().map_err(in_file)?,
            other_weapons,
            prefixes,
            columns,
            rows,
        })
    }

    /// Which character a column belongs to, and the column's plain name.
    pub fn owner<'a>(&self, column: &'a str) -> Option<(usize, &'a str)> {
        let owned = |prefix: &String| column.strip_prefix(prefix.as_str());
        self.prefixes.iter().map(owned).enumerate().find_map(|(number, name)| Some((number, name?)))
    }

    /// Whole turns have shots in them, but no columns for what is shot.
    pub fn describes_projectiles(&self) -> bool {
        self.columns.iter().any(|column| column == "p_on")
    }

    pub fn describes_rope(&self) -> bool {
        self.columns
            .iter()
            .any(|column| self.owner(column).is_some_and(|(_, name)| name == "rope_on"))
    }
}

/// The `# key value` lines that tell [`Case::load`] about a world: the reverse of [`Settings`]. The
/// land has to be stored whole, without a roof, and open to blasts everywhere.
pub fn header(world: &World, wind: Fixed, land_name: &str) -> String {
    let (rules, rope, land) = (&world.rules, &world.rules.rope, &world.land);
    let cap = |cap: Option<Fixed>| cap.map_or(0, Fixed::units);
    let numbers = [
        ("land_left", 0),
        ("land_top", 0),
        ("land_width", land.width()),
        ("land_height", land.height()),
        ("gravity", rules.gravity.units()),
        ("stop_threshold", rules.stop_threshold.units()),
        ("speed_cap", cap(rules.speed_cap)),
        ("rope_speed_cap", cap(rope.swing_cap)),
        ("water_line", rules.water_row),
        ("kill_line", rules.kill_row),
        ("map_left", rules.map_left.units()),
        ("map_right", rules.map_right.units()),
        ("fall_damage", rules.fall_damage),
        ("land_needs_support", rules.landing_needs_support.into()),
        ("head_contact_rule", rules.head_contact_changes_tumble.into()),
        ("fast_flight_rule", if rules.fast_contact_tumbles { 0 } else { -1 }),
        ("walk_delay", if rules.walks_need_a_pause { -1 } else { 0 }),
        ("roof", 0),
        ("rope_reach", rope.reach.pixel()),
        ("rope_shots", rope.extra_shots),
        ("rope_aim_floor", rope.aim_floor.units()),
        ("rope_damping", rope.damping.units()),
        ("aim_fold_rule", 0),
        ("shot_clamp_rule", (!rope.ground_shot_keeps_floor).into()),
        (
            "turn_end_hold",
            match rope.turn_end_hold {
                TurnEndHold::Nobody => 0,
                TurnEndHold::Swingers => 1,
                TurnEndHold::Everybody => 4,
            },
        ),
        ("wind", wind.units()),
        ("carve_left", 0),
        ("carve_top", 0),
        ("carve_right", land.width()),
        ("carve_bottom", land.height()),
        ("land_indestructible", 0),
        ("bodies", world.characters().count() as i32),
    ];
    let lines = numbers.map(|(key, number)| format!("# {key} {number}\n"));
    let of_characters = world.characters().enumerate().map(|(number, character)| {
        let (damping, team) = (character.water_damping.units(), character.team + 1);
        let (damping_key, team_key) = (water_damping_key(number), team_key(number));
        format!("# {damping_key} {damping}\n# {team_key} {team}\n")
    });
    format!("# land {land_name}\n") + &lines.concat() + &of_characters.collect::<String>()
}

/// Reads the run's land image, which is kept in the folder `land` next to the run's own folder.
fn load_land(case_path: &Path, settings: &Settings) -> Result<Land, String> {
    let name = settings.text("land")?;
    let image = read_land_image(case_path, name)?;
    let (width, solid) = image.ok_or_else(|| format!("cannot read the land image {name}"))?;

    let map = Land::empty(settings.number("land_width")?, settings.number("land_height")?);
    let (left, top) = (settings.number("land_left")?, settings.number("land_top")?);
    let land = map.with_window(left, top, width, solid).with_roof(settings.roof()?);
    settings.protect(land)
}

/// Reads the pixels of the land after the last row. Only some groups of cases have such images.
fn load_land_after(case_path: &Path, settings: &Settings) -> Result<Option<Vec<bool>>, String> {
    let name = settings.text("land")?;
    let name = format!("{}.after.pbm", name.strip_suffix(".pbm").unwrap_or(name));
    Ok(read_land_image(case_path, &name)?.map(|(_, solid)| solid))
}

/// The width and the pixels of a land image, or `None` if there is no such file.
fn read_land_image(case_path: &Path, name: &str) -> Result<Option<(i32, Vec<bool>)>, String> {
    let group = case_path.parent().unwrap_or(Path::new(""));
    let places =
        [group.join("..").join("land").join(name), group.join("land").join(name), group.join(name)];
    let Some(bytes) = places.iter().find_map(|place| fs::read(place).ok()) else {
        return Ok(None);
    };
    read_bitmap(&bytes).map(Some).ok_or_else(|| format!("{name} is not a P4 bitmap"))
}

pub fn parse_number<T: FromStr>(text: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("{text:?} is not a number"))
}
