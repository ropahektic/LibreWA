//! The `# key value` lines at the top of a case, and what they mean for the world.
//!
//! Rules: specs/05-columns.md.

use super::parse_number;
use loam::aim::GroundAim;
use loam::other_weapon::AimStep;
use loam::thruster::ThrusterRules;
use loam::{Character, Fixed, Land, OtherWeapon, Roof, RopeRules, Rules, TurnEndHold};

/// The `# key value` lines at the top of a case.
pub struct Settings<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Settings<'a> {
    pub fn parse(lines: &[&'a str]) -> Settings<'a> {
        let pairs =
            lines.iter().filter_map(|line| line.trim_start_matches('#').trim().split_once(' '));
        Settings(pairs.map(|(key, value)| (key, value.trim())).collect())
    }

    pub fn text(&self, key: &str) -> Result<&'a str, String> {
        let found = self.0.iter().find(|(name, _)| *name == key);
        found.map(|(_, value)| *value).ok_or_else(|| format!("no setting {key:?}"))
    }

    pub fn number(&self, key: &str) -> Result<i32, String> {
        parse_number(self.text(key)?)
    }

    /// Every key, in the order of the lines.
    pub fn keys(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.0.iter().map(|(key, _)| *key)
    }

    pub fn rules(&self) -> Result<Rules, String> {
        let standard = Rules::default();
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
            thruster: self.thruster_rules()?,
            glider_wind_share: self.number_or("glider_wind_share", standard.glider_wind_share)?,
            bodies_start_unsettled: self.number_or("body_rest_start", 0)? < 0,
            hit_draw_share: self.number_or("hit_draw_share", standard.hit_draw_share)?,
            strong_splitter: self.number_or("strong_splitter", 1)? != 0,
            ..standard
        })
    }

    /// Only the cases of the movement tools have these keys.
    pub fn thruster_rules(&self) -> Result<ThrusterRules, String> {
        let standard = ThrusterRules::default();
        let speed_cap =
            self.number_or("thrust_speed_cap", standard.speed_cap.map_or(0, Fixed::units))?;
        Ok(ThrusterRules {
            fuel: self.number_or("thrust_fuel_start", standard.fuel)?,
            speed_cap: (speed_cap != 0).then_some(Fixed::from_units(speed_cap)),
        })
    }

    /// Cases without a rope leave some of its settings out; those have the standard values.
    pub fn rope_rules(&self) -> Result<RopeRules, String> {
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

    pub fn prefixes(&self) -> Result<Vec<String>, String> {
        if self.text("bodies").is_err() {
            return Ok(vec![String::new()]);
        }
        Ok((0..self.number("bodies")?).map(|number| format!("c{number}_")).collect())
    }

    /// Cases from before anybody could drown do not have these keys.
    pub fn water_dampings(&self, characters: usize) -> Result<Vec<Fixed>, String> {
        let usual = Character::USUAL_WATER_DAMPING.units();
        (0..characters)
            .map(|number| self.number_or(&water_damping_key(number), usual).map(Fixed::from_units))
            .collect()
    }

    /// Cases count teams from 1. One that says nothing of teams has all characters in one; one that
    /// names the team of only some of them is refused, as the others could be in any.
    pub fn teams(&self, characters: usize) -> Result<Vec<usize>, String> {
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
    pub fn grave_teams(&self) -> Result<Vec<Option<usize>>, String> {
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
    pub fn other_weapons(&self) -> Result<Vec<OtherWeapon>, String> {
        let number_in = |key: &str| key.strip_prefix('o')?.split_once('_')?.0.parse().ok();
        let last: Option<usize> = self.0.iter().filter_map(|(key, _)| number_in(key)).max();
        (0..last.map_or(0, |last| last + 1)).map(|number| self.other_weapon(number)).collect()
    }

    pub fn other_weapon(&self, number: usize) -> Result<OtherWeapon, String> {
        let value = |name: &str| self.number(&format!("o{number}_{name}"));
        let aim = |name: &str| value(name).map(GroundAim::from_units);
        // These two came later, so older cases leave them out.
        let later_value =
            |name: &str, default| self.number_or(&format!("o{number}_{name}"), default);
        Ok(OtherWeapon {
            number,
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
            is_aimed_in_use: later_value("aim_in_use", 1)? != 0,
            select_clamps: later_value("select_clamp", 0)? > 0,
        })
    }

    pub fn number_or(&self, key: &str, default: i32) -> Result<i32, String> {
        self.text(key).map_or(Ok(default), parse_number)
    }

    /// Cases without blasts do not say what a blast could remove.
    pub fn protect(&self, land: Land) -> Result<Land, String> {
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

    pub fn roof(&self) -> Result<Option<Roof>, String> {
        match self.number("roof")? {
            0 => Ok(None),
            1 => Ok(Some(Roof::OverMap)),
            2 => Ok(Some(Roof::Endless)),
            other => Err(format!("there is no roof of kind {other}")),
        }
    }
}

pub fn water_damping_key(number: usize) -> String {
    format!("c{number}_water_damping")
}

pub fn team_key(number: usize) -> String {
    format!("c{number}_team")
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn the_movement_tools_have_standard_settings_unless_the_case_says_otherwise() {
        let standard = Settings::parse(&[]).thruster_rules();
        assert_eq!(standard, Ok(ThrusterRules::default()));
        let lines = ["# thrust_fuel_start 30", "# thrust_speed_cap 0", "# glider_wind_share 100"];
        let settings = Settings::parse(&lines);
        assert_eq!(settings.thruster_rules(), Ok(ThrusterRules { fuel: 30, speed_cap: None }));
        assert_eq!(settings.number_or("glider_wind_share", 0), Ok(100));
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
                number: 0,
                lowest_aim: GroundAim::from_units(32768),
                highest_aim: GroundAim::from_units(55296),
                aim_step: AimStep::Notch,
                is_charged: true,
                power: Fixed::from_units(873),
                rows_after_shot: 6,
                works_in_jump: false,
                is_aimed_in_use: true,
                select_clamps: false,
            },
            OtherWeapon {
                number: 1,
                lowest_aim: GroundAim::from_units(24576),
                highest_aim: GroundAim::from_units(40960),
                aim_step: AimStep::Wide(8192),
                is_charged: false,
                power: Fixed::from_units(3276),
                rows_after_shot: 26,
                works_in_jump: true,
                is_aimed_in_use: true,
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
            number: 0,
            lowest_aim: GroundAim::STRAIGHT_DOWN,
            highest_aim: GroundAim::STRAIGHT_UP,
            aim_step: AimStep::Notch,
            is_charged: false,
            power: Fixed::ZERO,
            rows_after_shot: -1,
            works_in_jump: false,
            is_aimed_in_use: true,
            select_clamps: false,
        };
        assert_eq!(weapons(&unknown), Ok(vec![anything]));
        // Two more keys that not every case has.
        for (value, is_set) in [(0, false), (1, true)] {
            let more = [format!("# o0_aim_in_use {value}"), format!("# o0_select_clamp {value}")];
            let lines = [&charged[..], &[&more[0], &more[1]]].concat();
            let expected =
                OtherWeapon { is_aimed_in_use: is_set, select_clamps: is_set, ..expected[0] };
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
    fn there_are_three_kinds_of_roof_setting() {
        let roof = |value| Settings(vec![("roof", value)]).roof();
        assert_eq!(roof("0"), Ok(None));
        assert_eq!(roof("1"), Ok(Some(Roof::OverMap)));
        assert_eq!(roof("2"), Ok(Some(Roof::Endless)));
        assert!(roof("3").is_err());
    }
}
