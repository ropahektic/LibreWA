//! What the top of a case tells about the turns: their settings, and what the game remembers when the run
//! begins.
//!
//! Rules: specs/05-columns.md, "Whole turns with the turn flow".

use super::{parse_number, Settings};
use crate::columns::weapon_named;
use loam::game::{CharacterPast, Interlude, TeamLoss, TeamPast, FRAMES_PER_SECOND};
use loam::{OtherWeapon, Selection, Sequel, TurnRules, Weapon};

/// A run that shows how the game goes from the end of one turn to the end of the next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turns {
    pub rules: TurnRules,
    /// As the top of the case tells it. Only the first row knows the clock.
    pub interlude: Interlude,
    /// How far the world is from settling when the run begins.
    pub unrest: i32,
}

impl Settings<'_> {
    /// `None` if the case is not about turns. One that is has to have every key, as none has a usual
    /// value.
    pub fn turns(
        &self,
        characters: usize,
        weapons: &[OtherWeapon],
    ) -> Result<Option<Turns>, String> {
        if self.text("turn_time").is_err() {
            return Ok(None);
        }
        Ok(Some(Turns {
            rules: self.turn_rules()?,
            interlude: self.interlude(characters, weapons)?,
            unrest: self.number("activity_count")?,
        }))
    }

    fn turn_rules(&self) -> Result<TurnRules, String> {
        let frames = |key| self.number(key).map(|seconds| seconds * FRAMES_PER_SECOND);
        Ok(TurnRules {
            turn_time: frames("turn_time")?,
            retreat_time: frames("retreat_time")?,
            rope_retreat_time: frames("rope_retreat_time")?,
            start_wait: frames("start_wait")?,
            use_freezes_clock: self.number("use_freezes_clock")? != 0,
            hurt_keeps_turn: self.number("hurt_keeps_turn")? != 0,
            sequels: self.sequels()?,
            sides: self.of_each("teams", |team| self.counted(&format!("t{team}_side")))?,
        })
    }

    /// The case gives the length of the only retreat of its run. The runs use no weapon but the launcher
    /// that has one.
    fn sequels(&self) -> Result<Vec<(Weapon, Sequel)>, String> {
        let sequel = match self.number("retreat_frames")? {
            ..=0 => return Ok(Vec::new()),
            1 => Sequel::TurnEnds,
            at_least => Sequel::Retreat { at_least },
        };
        Ok(vec![(Weapon::Launcher, sequel)])
    }

    fn interlude(&self, characters: usize, weapons: &[OtherWeapon]) -> Result<Interlude, String> {
        let worst_loss = self
            .optional("hurt_most_team")?
            .map(|team| self.number("hurt_most_amount").map(|points| TeamLoss { team, points }));
        Ok(Interlude {
            clock: 0,
            latest_team: self.optional("last_team")?,
            next_side: self.counted("next_side")?,
            last_teams: self
                .of_each("sides", |side| self.optional(&format!("s{side}_last_team")))?,
            teams: self.of_each("teams", |team| self.team_past(team))?,
            characters: (0..characters)
                .map(|number| self.character_past(number, weapons))
                .collect::<Result<_, _>>()?,
            largest_total: self.number("largest_team_total")?,
            worst_loss: worst_loss.transpose()?,
            full_gravity: self.rules()?.gravity,
        })
    }

    fn team_past(&self, team: i32) -> Result<TeamPast, String> {
        Ok(TeamPast {
            last_player: usize::try_from(self.number(&format!("t{team}_last_char"))?).ok(),
            bar_place: self.optional(&format!("t{team}_bar_place"))?,
        })
    }

    fn character_past(
        &self,
        number: usize,
        weapons: &[OtherWeapon],
    ) -> Result<CharacterPast, String> {
        let key = |name: &str| format!("c{number}_{name}");
        let is_left = self.number(&key("has_last_weapon"))? > 0;
        let last_weapon = selection_named(self.text(&key("last_weapon"))?, weapons)?;
        Ok(CharacterPast {
            last_weapon: last_weapon.filter(|_| is_left),
            has_had_turn: self.number(&key("had_first_turn"))? > 0,
            open_damage: self.number(&key("damage_pending"))?,
        })
    }

    /// One value for each of as many things as the key `count` says. Their own keys count from 1.
    fn of_each<T>(
        &self,
        count: &str,
        value: impl Fn(i32) -> Result<T, String>,
    ) -> Result<Vec<T>, String> {
        (1..=self.number(count)?).map(value).collect()
    }

    /// The number of a team or a side, or a place. Cases count them from 1, and 0 is none.
    fn optional(&self, key: &str) -> Result<Option<usize>, String> {
        let number: usize = parse_number(self.text(key)?)?;
        Ok(number.checked_sub(1))
    }

    /// The same where there has to be one.
    fn counted(&self, key: &str) -> Result<usize, String> {
        self.optional(key)?.ok_or_else(|| format!("{key} is 0, and it counts from 1"))
    }
}

/// The weapon with this name, as `c<k>_last_weapon` and `in_select_weapon` write it. `None` if it is none.
/// Of an `other` weapon that the case does not describe nothing is known.
///
/// A character with nothing to do holds up the rope and the launcher. The cases do not say whether it does
/// that with an `other` weapon; here it does not.
pub fn selection_named(name: &str, weapons: &[OtherWeapon]) -> Result<Option<Selection>, String> {
    let weapon = match name.strip_prefix("other ") {
        Some(number) => {
            let described = weapons.get(parse_number::<usize>(number)?);
            described.map_or(Weapon::Other, |&weapon| Weapon::Described(weapon))
        }
        None => weapon_named(name).ok_or_else(|| format!("there is no weapon {name:?}"))?,
    };
    let raised_when_idle = matches!(weapon, Weapon::Rope | Weapon::Launcher);
    Ok((weapon != Weapon::None).then_some(Selection { weapon, raised_when_idle, aim: None }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOP: &str = "# gravity 15728
# rope_speed_cap 0\n# speed_cap 0\n# stop_threshold 26214\n# kill_line 900\n# fall_damage 50
# land_needs_support 1\n# head_contact_rule 0\n# fast_flight_rule 0\n# walk_delay 0
# map_left 0\n# map_right 65536
# turn_time 45\n# retreat_time 3\n# rope_retreat_time 5\n# start_wait 10
# use_freezes_clock 1\n# hurt_keeps_turn 0\n# retreat_frames 250
# last_team 0\n# activity_count 100\n# largest_team_total 400
# teams 3\n# sides 2\n# next_side 2\n# hurt_most_team 3\n# hurt_most_amount 30
# s1_last_team 2\n# s2_last_team 0
# t1_side 1\n# t1_bar_place 2\n# t1_last_char -1
# t2_side 1\n# t2_bar_place 0\n# t2_last_char -1
# t3_side 2\n# t3_bar_place 1\n# t3_last_char 1
# c0_last_weapon rope\n# c0_has_last_weapon 0\n# c0_had_first_turn 0\n# c0_damage_pending 7
# c1_last_weapon launcher\n# c1_has_last_weapon 1\n# c1_had_first_turn 1\n# c1_damage_pending 0";

    fn turns(top: &str) -> Result<Option<Turns>, String> {
        let lines: Vec<&str> = top.lines().collect();
        Settings::parse(&lines).turns(2, &[])
    }

    #[test]
    fn the_top_of_a_case_tells_what_the_game_remembers() {
        let turns = turns(TOP).unwrap().unwrap();
        let rules = turns.rules;
        assert_eq!((rules.turn_time, rules.start_wait), (2250, 500));
        assert_eq!((rules.retreat_time, rules.rope_retreat_time), (150, 250));
        assert_eq!(rules.sequels, [(Weapon::Launcher, Sequel::Retreat { at_least: 250 })]);
        // Teams, sides and places count from 1 there and from 0 here.
        assert_eq!(rules.sides, [0, 0, 1]);

        let past = turns.interlude;
        assert_eq!((past.latest_team, past.next_side), (None, 1));
        assert_eq!(past.last_teams, [Some(1), None]);
        assert_eq!(past.worst_loss, Some(TeamLoss { team: 2, points: 30 }));
        assert_eq!(
            past.teams.iter().map(|team| team.bar_place).collect::<Vec<_>>(),
            [Some(1), None, Some(0)]
        );
        assert_eq!(past.teams[2].last_player, Some(1));
        // Its team has no more of that weapon.
        assert_eq!(past.characters[0].last_weapon, None);
        assert_eq!((past.characters[0].has_had_turn, past.characters[0].open_damage), (false, 7));
        let launcher = past.characters[1].last_weapon.unwrap();
        assert_eq!((launcher.weapon, launcher.raised_when_idle), (Weapon::Launcher, true));
        assert_eq!(turns.unrest, 100);
    }

    #[test]
    fn a_case_about_turns_has_every_key_of_them() {
        assert_eq!(turns("# gravity 15728"), Ok(None));
        for key in ["start_wait", "next_side", "s2_last_team", "t3_side", "c1_last_weapon"] {
            let line_of_key = format!("# {key} ");
            let without: Vec<&str> =
                TOP.lines().filter(|line| !line.starts_with(&line_of_key)).collect();
            assert!(turns(&without.join("\n")).is_err(), "{key}");
        }
    }
}
