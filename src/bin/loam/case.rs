//! Reading case files: a recorded run and the land around it.

use crate::words::{read, Words};
use loam::aim::GroundAim;
use loam::other_weapon::{AimInUse, AimStep};
use loam::{Character, Fixed, Land, OtherWeapon, Roof, RopeRules, Rules, TurnEndHold, World};
use std::fs;
use std::path::Path;
use std::str::FromStr;

/// One recorded run. Values stay text until somebody needs them, but in the new words throughout.
pub struct Case {
    /// The words of the file itself.
    pub words: Words,
    pub columns: Vec<String>,
    /// What the column names of each character begin with, in the order of the body list. Nothing,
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
        let words = Words::of_columns(&columns);
        let in_new_words = |texts: Vec<String>| texts.iter().map(|text| read(text)).collect();
        let columns: Vec<String> = in_new_words(columns);
        let rows: Vec<Vec<String>> = table.map(in_new_words).collect();
        if rows.iter().any(|row| row.len() != columns.len()) {
            return Err(in_file("a row does not fit the column names".into()));
        }
        let prefixes = settings.prefixes().map_err(in_file)?;
        Ok(Case {
            rules: settings.rules().map_err(in_file)?,
            land: load_land(path, &settings).map_err(in_file)?,
            land_after: load_land_after(path, &settings).map_err(in_file)?,
            water_dampings: settings.water_dampings(prefixes.len()).map_err(in_file)?,
            teams: settings.teams(prefixes.len()).map_err(in_file)?,
            grave_teams: settings.grave_teams().map_err(in_file)?,
            other_weapons: settings.other_weapons().map_err(in_file)?,
            prefixes,
            words,
            columns,
            rows,
        })
    }

    /// One line of a table, in the words of the case's own file.
    pub fn line(&self, texts: &[String]) -> String {
        let written: Vec<String> = texts.iter().map(|text| self.words.write(text)).collect();
        written.join("\t") + "\n"
    }
}

impl Case {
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

/// The `# key value` lines at the top of a case.
struct Settings<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Settings<'a> {
    fn parse(lines: &[&'a str]) -> Settings<'a> {
        let pairs =
            lines.iter().filter_map(|line| line.trim_start_matches('#').trim().split_once(' '));
        Settings(pairs.map(|(key, value)| (key, value.trim())).collect())
    }

    fn text(&self, key: &str) -> Result<&'a str, String> {
        let found = self.0.iter().find(|(name, _)| *name == key);
        found.map(|(_, value)| *value).ok_or_else(|| format!("no setting {key:?}"))
    }

    fn number(&self, key: &str) -> Result<i32, String> {
        parse_number(self.text(key)?)
    }

    fn rules(&self) -> Result<Rules, String> {
        let speed_cap = self.number("speed_cap")?;
        Ok(Rules {
            gravity: Fixed::from_units(self.number("gravity")?),
            stop_threshold: Fixed::from_units(self.number("stop_threshold")?),
            speed_cap: (speed_cap != 0).then_some(Fixed::from_units(speed_cap)),
            wind: Fixed::from_units(self.number_or("wind", 0)?),
            water_row: self.number_or("water_line", i32::MAX)?,
            kill_row: self.number("kill_line")?,
            fall_damage: self.number("fall_damage")?,
            landing_needs_support: self.number("land_needs_support")? != 0,
            head_contact_changes_tumble: self.number("head_contact_rule")? != 0,
            fast_contact_tumbles: self.number("fast_flight_rule")? >= 0,
            walks_need_a_pause: self.number("walk_delay")? < 0,
            map_left: Fixed::from_units(self.number("map_left")?),
            map_right: Fixed::from_units(self.number("map_right")?),
            rope: self.rope_rules()?,
            ..Rules::default()
        })
    }

    /// Cases without a rope leave some of its settings out; those have the standard values.
    fn rope_rules(&self) -> Result<RopeRules, String> {
        if self.number_or("aim_fold_rule", 0)? != 0 {
            return Err("aim_fold_rule is on, which is not part of the rules yet".into());
        }
        let turn_end_hold = match self.number_or("turn_end_hold", 0)? {
            0 => TurnEndHold::Nobody,
            1..=3 => TurnEndHold::Swingers,
            4.. => TurnEndHold::Everybody,
            _ => return Err("turn_end_hold is negative, which has no meaning".into()),
        };
        let standard = RopeRules::default();
        let swing_cap = self.number("rope_speed_cap")?;
        Ok(RopeRules {
            reach: Fixed::from_pixels(self.number_or("rope_reach", standard.reach.pixel())?),
            ground_shot_keeps_floor: self.number_or("shot_clamp_rule", 0)? == 0,
            extra_shots: self.number_or("rope_shots", standard.extra_shots)?,
            turn_end_hold,
            aim_floor: GroundAim::from_units(
                self.number_or("rope_aim_floor", standard.aim_floor.units())?,
            ),
            damping: Fixed::from_units(self.number_or("rope_damping", standard.damping.units())?),
            swing_cap: (swing_cap != 0).then_some(Fixed::from_units(swing_cap)),
            ..standard
        })
    }

    fn prefixes(&self) -> Result<Vec<String>, String> {
        if self.text("bodies").is_err() {
            return Ok(vec![String::new()]);
        }
        Ok((0..self.number("bodies")?).map(|number| format!("c{number}_")).collect())
    }

    /// Cases from before anybody could drown do not have these keys.
    fn water_dampings(&self, characters: usize) -> Result<Vec<Fixed>, String> {
        let usual = Character::USUAL_WATER_DAMPING.units();
        (0..characters)
            .map(|number| self.number_or(&water_damping_key(number), usual).map(Fixed::from_units))
            .collect()
    }

    /// Cases count teams from 1. One that says nothing of teams has all characters in one; one that
    /// names the team of only some of them is refused, as the others could be in any.
    fn teams(&self, characters: usize) -> Result<Vec<usize>, String> {
        if (0..characters).all(|number| self.text(&team_key(number)).is_err()) {
            return Ok(vec![0; characters]);
        }
        let team_of = |number| {
            let team = self.number(&team_key(number))?;
            let from_0 = usize::try_from(team).ok().and_then(|team| team.checked_sub(1));
            from_0.ok_or_else(|| format!("there is no team {team}: teams count from 1"))
        };
        (0..characters).map(team_of).collect()
    }

    /// The keys `g0_team`, `g1_team` and so on, as far as there are any. A 0 stands for nobody's.
    fn grave_teams(&self) -> Result<Vec<Option<usize>>, String> {
        let key = |number| format!("g{number}_team");
        let team_of = |number| {
            let team = self.number(&key(number))?;
            let team = usize::try_from(team).map_err(|_| format!("there is no team {team}"))?;
            Ok(team.checked_sub(1))
        };
        (0..).take_while(|&number| self.text(&key(number)).is_ok()).map(team_of).collect()
    }

    /// The weapons described by keys `o0_...`, `o1_...` and so on. Most cases have none. One that
    /// leaves out a key, or a whole weapon among others, is refused.
    fn other_weapons(&self) -> Result<Vec<OtherWeapon>, String> {
        let number_in = |key: &str| key.strip_prefix('o')?.split_once('_')?.0.parse().ok();
        let last: Option<usize> = self.0.iter().filter_map(|(key, _)| number_in(key)).max();
        (0..last.map_or(0, |last| last + 1)).map(|number| self.other_weapon(number)).collect()
    }

    fn other_weapon(&self, number: usize) -> Result<OtherWeapon, String> {
        let value = |name: &str| self.number(&format!("o{number}_{name}"));
        let aim = |name: &str| value(name).map(GroundAim::from_units);
        // These two came later, so older cases leave them out.
        let later_value =
            |name: &str, default| self.number_or(&format!("o{number}_{name}"), default);
        Ok(OtherWeapon {
            lowest_aim: aim("aim_low")?,
            highest_aim: aim("aim_high")?,
            aim_step: match value("aim_step")? {
                -1 => AimStep::NoAim,
                0 => AimStep::Still,
                GroundAim::NOTCH => AimStep::Notch,
                step if step > GroundAim::NOTCH => AimStep::Wide(step),
                step => return Err(format!("no weapon is aimed in steps of {step}")),
            },
            is_charged: value("charged")? != 0,
            power: value("power").map(Fixed::from_units)?,
            rows_after_shot: value("after_shot")?,
            works_in_jump: value("in_air")? != 0,
            aim_in_use: match later_value("aim_in_use", -1)? {
                -1 => AimInUse::UntilShot,
                0 => AimInUse::Never,
                _ => AimInUse::Always,
            },
            select_clamps: later_value("select_clamp", 0)? > 0,
        })
    }

    fn number_or(&self, key: &str, default: i32) -> Result<i32, String> {
        self.text(key).map_or(Ok(default), parse_number)
    }

    /// Cases without blasts do not say what a blast could remove.
    fn protect(&self, land: Land) -> Result<Land, String> {
        if self.number_or("land_indestructible", 0)? != 0 {
            return Ok(land.carvable_in(0..0, 0..0));
        }
        if self.text("carve_left").is_err() {
            return Ok(land);
        }
        let columns = self.number("carve_left")?..self.number("carve_right")?;
        let rows = self.number("carve_top")?..self.number("carve_bottom")?;
        Ok(land.carvable_in(columns, rows))
    }

    fn roof(&self) -> Result<Option<Roof>, String> {
        let border = self.number("top_border")? & 0xFF;
        let wanted = self.number("roof_a")? != 0 || self.number("roof_b")? != 0;
        Ok(match border {
            0 => None,
            _ if !wanted => None,
            1 => Some(Roof::OverMap),
            _ => Some(Roof::Endless),
        })
    }
}

fn water_damping_key(number: usize) -> String {
    format!("c{number}_water_damping")
}

fn team_key(number: usize) -> String {
    format!("c{number}_team")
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
        ("top_border", 0),
        ("roof_a", 0),
        ("roof_b", 0),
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

/// Reads a binary PBM image: its width, and its pixels row by row.
fn read_bitmap(bytes: &[u8]) -> Option<(i32, Vec<bool>)> {
    let mut rest = bytes;
    if next_word(&mut rest)? != "P4" {
        return None;
    }
    let width: usize = next_word(&mut rest)?.parse().ok()?;
    let height: usize = next_word(&mut rest)?.parse().ok()?;
    let bytes_per_row = width.div_ceil(8);
    let pixels = rest.get(..bytes_per_row * height)?;
    let is_set = |row: usize, column: usize| {
        pixels[row * bytes_per_row + column / 8] & (0x80 >> (column % 8)) != 0
    };
    let solid = (0..height).flat_map(|row| (0..width).map(move |column| is_set(row, column)));
    Some((i32::try_from(width).ok()?, solid.collect()))
}

/// The reverse of [`read_bitmap`].
pub fn write_bitmap(width: usize, solid: &[bool]) -> Vec<u8> {
    let mut bytes = format!("P4\n{width} {}\n", solid.len() / width.max(1)).into_bytes();
    for row in solid.chunks(width.max(1)) {
        let eight_pixels = |pixels: &[bool]| {
            (0..8).fold(0, |byte, bit| byte << 1 | u8::from(pixels.get(bit) == Some(&true)))
        };
        bytes.extend(row.chunks(8).map(eight_pixels));
    }
    bytes
}

/// Takes a word and the single space or line end after it off the front of an image header.
fn next_word<'a>(bytes: &mut &'a [u8]) -> Option<&'a str> {
    while let [b'#', ..] = bytes {
        let line_end = bytes.iter().position(|&byte| byte == b'\n')?;
        *bytes = &bytes[line_end + 1..];
    }
    let end = bytes.iter().position(u8::is_ascii_whitespace)?;
    let word = std::str::from_utf8(&bytes[..end]).ok()?;
    *bytes = &bytes[end + 1..];
    Some(word)
}

pub fn parse_number<T: FromStr>(text: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("{text:?} is not a number"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitmap_rows_start_on_whole_bytes() {
        let image = b"P4\n# a comment\n9 2\n\x80\x80\x01\x00";
        let (width, solid) = read_bitmap(image).unwrap();
        let set: Vec<usize> = (0..solid.len()).filter(|&pixel| solid[pixel]).collect();
        assert_eq!((width, solid.len()), (9, 18));
        assert_eq!(set, [0, 8, 9 + 7]);
        assert_eq!(read_bitmap(&write_bitmap(9, &solid)), Some((9, solid)));
    }

    #[test]
    fn rope_settings_are_standard_unless_the_case_says_otherwise() {
        let walk_case = ["# rope_speed_cap 1048576"];
        assert_eq!(Settings::parse(&walk_case).rope_rules(), Ok(RopeRules::default()));

        let rope_case = [
            "# rope_speed_cap 0",
            "# rope_reach 420",
            "# rope_shots 2",
            "# rope_aim_floor 13107",
            "# rope_damping 65208",
            "# aim_fold_rule 0",
            "# shot_clamp_rule 1",
        ];
        let expected = RopeRules {
            reach: Fixed::from_pixels(420),
            extra_shots: 2,
            aim_floor: GroundAim::from_units(13107),
            ground_shot_keeps_floor: false,
            damping: Fixed::from_units(65208),
            swing_cap: None,
            ..RopeRules::default()
        };
        assert_eq!(Settings::parse(&rope_case).rope_rules(), Ok(expected));
    }

    #[test]
    fn a_case_may_leave_out_how_much_speed_water_takes() {
        let dampings = |lines: &[&str]| {
            let dampings = Settings::parse(lines).water_dampings(2).unwrap();
            dampings.into_iter().map(Fixed::units).collect::<Vec<_>>()
        };
        assert_eq!(dampings(&[]), [52428, 52428]);
        assert_eq!(dampings(&["# c1_water_damping 49152"]), [52428, 49152]);
    }

    #[test]
    fn a_case_names_the_teams_of_all_characters_or_of_none() {
        let teams = |lines: &[&str]| Settings::parse(lines).teams(3);
        assert_eq!(teams(&[]), Ok(vec![0, 0, 0]));
        assert_eq!(teams(&["# c0_team 1", "# c1_team 1", "# c2_team 2"]), Ok(vec![0, 0, 1]));
        assert!(teams(&["# c0_team 1", "# c2_team 2"]).is_err());
        assert!(teams(&["# c0_team 0", "# c1_team 1", "# c2_team 2"]).is_err());
    }

    #[test]
    fn a_grave_has_the_team_the_case_names_or_that_of_nobody_in_the_run() {
        let teams = |lines: &[&str]| Settings::parse(lines).grave_teams();
        assert_eq!(teams(&["# c0_team 2"]), Ok(vec![]));
        assert_eq!(teams(&["# g0_team 2", "# g1_team 0"]), Ok(vec![Some(1), None]));
        assert!(teams(&["# g0_team -1"]).is_err());
    }

    #[test]
    fn the_hold_at_the_end_of_a_turn_has_three_meanings() {
        let hold = |value| {
            let settings = Settings(vec![("turn_end_hold", value), ("rope_speed_cap", "0")]);
            settings.rope_rules().map(|rules| rules.turn_end_hold)
        };
        assert_eq!(hold("0"), Ok(TurnEndHold::Nobody));
        assert_eq!([hold("1"), hold("3")], [Ok(TurnEndHold::Swingers), Ok(TurnEndHold::Swingers)]);
        assert_eq!(
            [hold("4"), hold("10")],
            [Ok(TurnEndHold::Everybody), Ok(TurnEndHold::Everybody)]
        );
        assert!(hold("-1").is_err());
    }

    #[test]
    fn a_case_may_describe_its_other_weapons() {
        let charged = [
            "# o0_aim_low 32768",
            "# o0_aim_high 55296",
            "# o0_aim_step 512",
            "# o0_charged 1",
            "# o0_power 873",
            "# o0_after_shot 6",
            "# o0_in_air 0",
        ];
        let pressed = [
            "# o1_aim_low 24576",
            "# o1_aim_high 40960",
            "# o1_aim_step 8192",
            "# o1_charged 0",
            "# o1_power 3276",
            "# o1_after_shot 26",
            "# o1_in_air 1",
        ];
        let expected = [
            OtherWeapon {
                lowest_aim: GroundAim::from_units(32768),
                highest_aim: GroundAim::from_units(55296),
                aim_step: AimStep::Notch,
                is_charged: true,
                power: Fixed::from_units(873),
                rows_after_shot: 6,
                works_in_jump: false,
                aim_in_use: AimInUse::UntilShot,
                select_clamps: false,
            },
            OtherWeapon {
                lowest_aim: GroundAim::from_units(24576),
                highest_aim: GroundAim::from_units(40960),
                aim_step: AimStep::Wide(8192),
                is_charged: false,
                power: Fixed::from_units(3276),
                rows_after_shot: 26,
                works_in_jump: true,
                aim_in_use: AimInUse::UntilShot,
                select_clamps: false,
            },
        ];
        let weapons = |lines: &[&str]| Settings::parse(lines).other_weapons();
        assert_eq!(weapons(&[charged, pressed].concat()), Ok(expected.to_vec()));
        assert_eq!(weapons(&["# gravity 15728"]), Ok(vec![]));
        // These values stand for unknown ones.
        let unknown = [
            "# o0_aim_low 0",
            "# o0_aim_high 65536",
            "# o0_aim_step 512",
            "# o0_charged 0",
            "# o0_power 0",
            "# o0_after_shot -1",
            "# o0_in_air 0",
        ];
        let anything = OtherWeapon {
            lowest_aim: GroundAim::STRAIGHT_DOWN,
            highest_aim: GroundAim::STRAIGHT_UP,
            aim_step: AimStep::Notch,
            is_charged: false,
            power: Fixed::ZERO,
            rows_after_shot: -1,
            works_in_jump: false,
            aim_in_use: AimInUse::UntilShot,
            select_clamps: false,
        };
        assert_eq!(weapons(&unknown), Ok(vec![anything]));
        // Two more keys that not every case has.
        for (value, aim_in_use, select_clamps) in
            [(0, AimInUse::Never, false), (1, AimInUse::Always, true)]
        {
            let more = [format!("# o0_aim_in_use {value}"), format!("# o0_select_clamp {value}")];
            let lines = [&charged[..], &[&more[0], &more[1]]].concat();
            let expected = OtherWeapon { aim_in_use, select_clamps, ..expected[0] };
            assert_eq!(weapons(&lines), Ok(vec![expected]));
        }
        // A missing key, and a missing weapon.
        assert!(weapons(&charged[..6]).is_err());
        assert!(weapons(&pressed).is_err());
    }

    #[test]
    fn the_aim_step_of_a_weapon_has_four_kinds() {
        let step = |value| {
            let numbers = ["aim_low", "aim_high", "charged", "power", "after_shot", "in_air"];
            let keys = numbers.map(|name| format!("# o0_{name} 0"));
            let mut lines: Vec<&str> = keys.iter().map(String::as_str).collect();
            let step_line = format!("# o0_aim_step {value}");
            lines.push(&step_line);
            Settings::parse(&lines).other_weapons().map(|weapons| weapons[0].aim_step)
        };
        assert_eq!(step(-1), Ok(AimStep::NoAim));
        assert_eq!(step(0), Ok(AimStep::Still));
        assert_eq!(step(512), Ok(AimStep::Notch));
        assert_eq!(step(8192), Ok(AimStep::Wide(8192)));
        assert!(step(-2).is_err() && step(256).is_err());
    }

    #[test]
    fn the_roof_needs_the_option_and_one_of_its_conditions() {
        let roof = |border, a, b| {
            let settings = [("top_border", border), ("roof_a", a), ("roof_b", b)];
            Settings(settings.to_vec()).roof().unwrap()
        };
        assert_eq!(roof("0", "1", "1"), None);
        assert_eq!(roof("1", "0", "0"), None);
        assert_eq!(roof("1", "1", "0"), Some(Roof::OverMap));
        assert_eq!(roof("2", "0", "1"), Some(Roof::Endless));
        assert_eq!(roof("256", "1", "1"), None);
    }
}
