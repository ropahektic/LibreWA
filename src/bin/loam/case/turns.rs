//! What the top of a case tells about the turns: their settings, and what the game remembers when the run
//! begins.
//!
//! Rules: specs/05-columns.md, "Whole turns with the turn flow".

use super::{parse_number, Settings};
use crate::columns::weapon_named;
use loam::game::{listed_sequel, CharacterPast, Interlude, TeamLoss, TeamPast, FRAMES_PER_SECOND};
use loam::{Fixed, OtherWeapon, Selection, Sequel, TurnRules, Weapon};

/// A run that shows how the game goes from the end of one turn to the end of the next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turns {
    pub rules: TurnRules,
    /// As the top of the case tells it. Only the first row knows the clock.
    pub interlude: Interlude,
    /// How far the world is from settling when the run begins.
    pub unrest: i32,
    pub weapons: Arsenal,
    /// The place of each grave in the movement order when the run begins, by its number. That of one that
    /// is not there yet is below 1.
    pub grave_places: Vec<i32>,
    /// The last place that something takes of which the case tells no more than that. 0 if there is none.
    pub last_other_place: i32,
}

/// The weapons of a run by the names that cases give them, each as a character takes it in hand.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arsenal(Vec<(String, Selection)>);

impl Arsenal {
    /// The rope, the launcher, and these others. With each of them comes whether a character with nothing to
    /// do holds it up, as it does with the first two.
    pub fn with_others(others: impl IntoIterator<Item = (OtherWeapon, bool)>) -> Arsenal {
        let held = |weapon, raised_when_idle| Selection { weapon, raised_when_idle, aim: None };
        let mut weapons = vec![
            ("launcher".to_string(), held(Weapon::LAUNCHER, true)),
            ("rope".to_string(), held(Weapon::Rope, true)),
        ];
        weapons.extend(others.into_iter().map(|(weapon, is_raised)| {
            (format!("o{}", weapon.number), held(Weapon::Described(weapon), is_raised))
        }));
        Arsenal(weapons)
    }

    /// Adds a weapon by its word, or says anew whether it is held up.
    fn hold(&mut self, name: &str, weapon: Weapon, raised_when_idle: bool) {
        let selection = Selection { weapon, raised_when_idle, aim: None };
        match self.0.iter_mut().find(|(known, _)| known == name) {
            Some((_, known)) => *known = selection,
            None => self.0.push((name.to_string(), selection)),
        }
    }

    /// The weapon with this name, as columns and keys write it: `other 3` and `o3` are the same. `None` if
    /// it is none. Of an `other` weapon that the case does not describe nothing is known.
    pub fn named(&self, name: &str) -> Result<Option<Selection>, String> {
        let short = name.strip_prefix("other ").map(|number| format!("o{number}"));
        let wanted = short.as_deref().unwrap_or(name);
        if let Some((_, selection)) = self.0.iter().find(|(name, _)| name == wanted) {
            return Ok(Some(*selection));
        }
        let weapon = match short {
            Some(_) => Weapon::Other,
            None => weapon_named(name).ok_or_else(|| format!("there is no weapon {name:?}"))?,
        };
        let selection = Selection { weapon, raised_when_idle: false, aim: None };
        Ok((weapon != Weapon::None).then_some(selection))
    }
}

/// `o3` and the like: an `other` weapon, which has keys of its own.
fn is_described_number(name: &str) -> bool {
    name.strip_prefix('o').is_some_and(|number| number.parse::<usize>().is_ok())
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
        let weapons = self.arsenal(weapons)?;
        Ok(Some(Turns {
            rules: self.turn_rules(&weapons)?,
            interlude: self.interlude(characters, &weapons)?,
            unrest: self.number("activity_count")?,
            weapons,
            grave_places: self.grave_places()?,
            last_other_place: self.last_other_place()?,
        }))
    }

    fn arsenal(&self, weapons: &[OtherWeapon]) -> Result<Arsenal, String> {
        let is_raised = |weapon: &OtherWeapon| self.number(&format!("o{}_raised", weapon.number));
        let others = weapons.iter().map(|weapon| Ok((*weapon, is_raised(weapon)? != 0)));
        let mut arsenal = Arsenal::with_others(others.collect::<Result<Vec<_>, String>>()?);
        // Every weapon that 10 describes has a key of its own word.
        let named = self.keys().filter_map(|key| key.strip_suffix("_raised"));
        for name in named.filter(|name| !is_described_number(name)) {
            let weapon =
                weapon_named(name).ok_or_else(|| format!("there is no weapon {name:?}"))?;
            arsenal.hold(name, weapon, self.number(&format!("{name}_raised"))? != 0);
        }
        Ok(arsenal)
    }

    /// The keys `g0_place`, `g1_place` and so on, as far as there are any.
    fn grave_places(&self) -> Result<Vec<i32>, String> {
        let key = |number| format!("g{number}_place");
        let is_told = |number: &usize| self.text(&key(*number)).is_ok();
        (0..).take_while(is_told).map(|number| self.number(&key(number))).collect()
    }

    /// Nothing but the places themselves counts in the list of them, such as `3:object,5:effect`.
    fn last_other_place(&self) -> Result<i32, String> {
        let mut last = 0;
        for other in self.text("other_places")?.split(',').filter(|other| *other != "-") {
            let (place, _) = other.split_once(':').ok_or_else(|| format!("no place: {other:?}"))?;
            last = last.max(parse_number(place)?);
        }
        Ok(last)
    }

    fn turn_rules(&self, weapons: &Arsenal) -> Result<TurnRules, String> {
        let frames = |key| self.number(key).map(|seconds| seconds * FRAMES_PER_SECOND);
        Ok(TurnRules {
            turn_time: frames("turn_time")?,
            retreat_time: frames("retreat_time")?,
            rope_retreat_time: frames("rope_retreat_time")?,
            start_wait: frames("start_wait")?,
            use_freezes_clock: self.number("use_freezes_clock")? != 0,
            hurt_keeps_turn: self.number("hurt_keeps_turn")? != 0,
            sequels: self.sequels(weapons)?,
            sides: self.of_each("teams", |team| self.counted(&format!("t{team}_side")))?,
        })
    }

    /// The case gives the length of the only retreat of its run, but not which weapon brings it. So every
    /// weapon that could be the one has this entry: all but those that leave the turn as it is (10).
    fn sequels(&self, weapons: &Arsenal) -> Result<Vec<(Weapon, Sequel)>, String> {
        let sequel = match self.number("retreat_frames")? {
            ..=0 => return Ok(Vec::new()),
            1 => Sequel::TurnEnds,
            at_least => Sequel::Retreat { at_least },
        };
        let of_run = weapons.0.iter().map(|(_, selection)| selection.weapon);
        let may_end_attack = |weapon: &Weapon| listed_sequel(*weapon) != Some(Sequel::TurnGoesOn);
        Ok(of_run.filter(may_end_attack).map(|weapon| (weapon, sequel)).collect())
    }

    fn interlude(&self, characters: usize, weapons: &Arsenal) -> Result<Interlude, String> {
        let worst_loss = self
            .optional("hurt_most_team")?
            .map(|team| self.number("hurt_most_amount").map(|points| TeamLoss { team, points }));
        Ok(Interlude {
            clock: 0,
            latest_team: self.optional("last_team")?,
            next_side: self.counted("next_side")?,
            last_teams: self
                .of_each("sides", |side| self.optional(&format!("s{side}_last_team")))?,
            teams: self.of_each("teams", |team| self.team_past(team, weapons))?,
            characters: (0..characters)
                .map(|number| self.character_past(number, weapons))
                .collect::<Result<_, _>>()?,
            largest_total: self.number("largest_team_total")?,
            worst_loss: worst_loss.transpose()?,
            has_displayed: self.number("first_display_done")? != 0,
            full_gravity: Fixed::from_units(self.number("gravity_full")?),
            // Not in the files before 2026-12-18.
            turn_message: self.number_or("turn_message", 0)? != 0,
        })
    }

    fn team_past(&self, team: i32, weapons: &Arsenal) -> Result<TeamPast, String> {
        let mut usable_weapons = Vec::new();
        for name in self.text("weapon_order")?.split(',') {
            // Below 0 it never runs out. The delay is how many turns the team still has to wait for it.
            let is_left = self.number(&format!("t{team}_ammo_{name}"))? != 0;
            let waits = self.number(&format!("t{team}_delay_{name}"))? != 0;
            usable_weapons.extend(weapons.named(name)?.filter(|_| is_left && !waits));
        }
        Ok(TeamPast {
            last_player: usize::try_from(self.number(&format!("t{team}_last_char"))?).ok(),
            bar_place: self.optional(&format!("t{team}_bar_place"))?,
            usable_weapons,
        })
    }

    fn character_past(&self, number: usize, weapons: &Arsenal) -> Result<CharacterPast, String> {
        let key = |name: &str| format!("c{number}_{name}");
        let open_damage = Fixed::from_units(self.number(&key("damage_pending"))?);
        Ok(CharacterPast {
            last_weapon: weapons.named(self.text(&key("last_weapon"))?)?,
            is_as_at_start: self.number(&key("start_state"))? > 0,
            open_damage: open_damage.pixel(),
            sick_dose: self.number(&key("sick_dose"))?,
            // Row 0 tells that: see the flow.
            displayed_health: None,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::columns::word_for_weapon;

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
# first_display_done 1\n# gravity_full 31456\n# other_places 2:object,21:effect
# g0_place 4\n# g1_place -1\n# weapon_order o0,launcher,rope
# t1_ammo_o0 0\n# t1_ammo_launcher -1\n# t1_ammo_rope 2
# t1_delay_o0 0\n# t1_delay_launcher 0\n# t1_delay_rope 0
# t2_ammo_o0 1\n# t2_ammo_launcher -1\n# t2_ammo_rope 0
# t2_delay_o0 2\n# t2_delay_launcher 0\n# t2_delay_rope 0
# t3_ammo_o0 1\n# t3_ammo_launcher 0\n# t3_ammo_rope 0
# t3_delay_o0 0\n# t3_delay_launcher 0\n# t3_delay_rope 0
# c0_last_weapon other 0\n# c0_start_state 1\n# c0_damage_pending 458752\n# c0_sick_dose 0
# c1_last_weapon none\n# c1_start_state 0\n# c1_damage_pending 0\n# c1_sick_dose 5
# o0_raised 1\n# o0_aim_low 0\n# o0_aim_high 65536\n# o0_aim_step -1\n# o0_charged 0\n# o0_power 0
# o0_after_shot -1\n# o0_in_air 0\n# o0_aim_in_use 1\n# o0_select_clamp 0";

    fn turns(top: &str) -> Result<Option<Turns>, String> {
        let lines: Vec<&str> = top.lines().collect();
        let settings = Settings::parse(&lines);
        settings.turns(2, &settings.other_weapons()?)
    }

    #[test]
    fn a_weapon_of_10_is_held_up_as_its_own_key_says() {
        let top = format!("{TOP}\n# bouncer_raised 1\n# glider_raised 0\n# launcher_raised 0");
        let weapons = turns(&top).unwrap().unwrap().weapons;
        let raised = |name| weapons.named(name).unwrap().unwrap().raised_when_idle;
        assert_eq!([raised("bouncer"), raised("glider"), raised("launcher")], [true, false, false]);
        // Without a key nothing is known of it, and it is not held up.
        assert!(!raised("trap"));
    }

    #[test]
    fn the_top_of_a_case_tells_what_the_game_remembers() {
        let turns = turns(TOP).unwrap().unwrap();
        let rules = turns.rules;
        assert_eq!((rules.turn_time, rules.start_wait), (2250, 500));
        assert_eq!((rules.retreat_time, rules.rope_retreat_time), (150, 250));
        let retreat = Sequel::Retreat { at_least: 250 };
        assert_eq!(rules.sequels.len(), 2);
        assert!(rules.sequels.iter().all(|&(weapon, it)| weapon != Weapon::Rope && it == retreat));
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
        // The other weapon is used up in team 1, and team 2 has to wait for it.
        let usable = past.teams.iter().map(|team| {
            team.usable_weapons.iter().map(|usable| word_for_weapon(usable.weapon)).collect()
        });
        let usable: Vec<Vec<&str>> = usable.collect();
        assert_eq!(usable, [vec!["launcher", "rope"], vec!["launcher"], vec!["other"]]);

        let [first, second] = &past.characters[..] else { panic!("{:?}", past.characters) };
        assert_eq!((first.is_as_at_start, first.open_damage, first.sick_dose), (true, 7, 0));
        assert_eq!((second.is_as_at_start, second.open_damage, second.sick_dose), (false, 0, 5));
        let other = first.last_weapon.unwrap();
        assert_eq!((word_for_weapon(other.weapon), other.raised_when_idle), ("other", true));
        assert_eq!(second.last_weapon, None);

        // The gravity of the first row may be another.
        assert_eq!((past.has_displayed, past.full_gravity.units()), (true, 31456));
        assert_eq!((turns.unrest, turns.last_other_place), (100, 21));
        assert_eq!(turns.grave_places, [4, -1]);
    }

    #[test]
    fn a_weapon_has_one_name_in_the_keys_and_another_in_the_columns() {
        let weapons = turns(TOP).unwrap().unwrap().weapons;
        assert_eq!(weapons.named("o0"), weapons.named("other 0"));
        assert_eq!(weapons.named("none"), Ok(None));
        assert!(weapons.named("spoon").is_err());
        // The case does not describe this one.
        let unknown = weapons.named("other 4").unwrap().unwrap();
        assert_eq!((unknown.weapon, unknown.raised_when_idle), (Weapon::Other, false));
    }

    #[test]
    fn a_case_about_turns_has_every_key_of_them() {
        assert_eq!(turns("# gravity 15728"), Ok(None));
        for key in ["start_wait", "next_side", "s2_last_team", "t3_side", "c1_last_weapon"]
            .into_iter()
            .chain(["o0_raised", "t2_delay_o0", "weapon_order", "c1_start_state", "gravity_full"])
        {
            let line_of_key = format!("# {key} ");
            let without: Vec<&str> =
                TOP.lines().filter(|line| !line.starts_with(&line_of_key)).collect();
            assert!(turns(&without.join("\n")).is_err(), "{key}");
        }
    }
}
