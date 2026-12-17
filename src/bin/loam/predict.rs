//! Running the simulation along a recorded run.

use crate::case::Case;
use crate::columns::{Prediction, Row};
use crate::grave_columns::grave_value;
use crate::projectile_columns::projectile_value;
use loam::bodies::Standing;
use loam::{Bodies, Character, Grave, Land, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Every frame starts from the recorded truth, so each row is judged on its own.
    Step,
    /// Only the first row is given; errors add up as they would in a game.
    Free,
}

/// What the simulation makes of a run.
pub struct Predicted {
    /// Every row after the first, as the text of all its columns.
    pub rows: Vec<Vec<String>>,
    /// The land after the last frame.
    pub land: Land,
}

/// Predicts every row after the first. Inputs and given facts are copied from the case.
///
/// Rows do not hold the land. So in both modes the holes in it are those of the program's blasts.
pub fn predict(case: &Case, mode: Mode) -> Result<Predicted, String> {
    let mut world = World::new(case.rules.clone(), case.land.clone(), Vec::new());
    let mut rows = Vec::with_capacity(case.rows.len());
    for (index, next_row) in case.rows.iter().enumerate().skip(1) {
        let start = &case.rows[index - 1];
        if mode == Mode::Step || index == 1 {
            put_in_place(&mut world, case, start)?;
        }
        let whole_row = Row { columns: &case.columns, values: start, prefix: "" };
        if whole_row.has("wind") {
            world.rules.wind = whole_row.fixed("wind")?;
        }
        // Low gravity may end during a run.
        if whole_row.has("gravity_now") {
            world.rules.gravity = whole_row.fixed("gravity_now")?;
        }
        let mut orders = Vec::new();
        for (number, row) in character_rows(case, start).enumerate() {
            let character = world.character_mut(number);
            character.list_position = row.list_position()?;
            character.weapon_in_use = row.weapon_in_use()?;
            let row_before =
                index.checked_sub(2).map(|before| Row { values: &case.rows[before], ..row });
            let next_row = Row { values: next_row, ..row };
            orders.push(row.orders(row_before.as_ref(), &next_row, &case.other_weapons)?);
        }
        for (number, place) in whole_row.grave_places()? {
            world.bodies.set_grave_place(number, place);
        }
        world.bodies.sort_by_place();
        let after_flight = world.after_flight(&orders);
        let flown: Vec<Character> = after_flight.characters().cloned().collect();
        let flown_to = after_flight.projectiles().next().map(|projectile| projectile.position);
        world = after_flight.after_orders(&orders);
        if !case.describes_projectiles() {
            // The run ends before any blast could matter, and does not tell the wind. A shot that
            // flew on here would go elsewhere, and could come down on the character.
            world.bodies.forget_projectiles();
        }

        let value = |column: &str| {
            if column == "frame" {
                return Some(world.frame.to_string());
            }
            let of_others = projectile_value(&world, flown_to, column);
            of_others.or_else(|| grave_value(&world, column)).or_else(|| {
                let (number, column) = case.owner(column)?;
                let (character, after_flight) = (world.character(number), &flown[number]);
                let rope_run = case.describes_rope();
                let present = world.bodies.is_present(number);
                Prediction { character, after_flight, rope_run, present }.value(column)
            })
        };
        let values = case.columns.iter().zip(next_row);
        rows.push(
            values.map(|(column, given)| value(column).unwrap_or_else(|| given.clone())).collect(),
        );
    }
    Ok(Predicted { rows, land: world.land })
}

/// One view of a row per character, in which its columns have their plain names.
fn character_rows<'a>(case: &'a Case, values: &'a [String]) -> impl Iterator<Item = Row<'a>> {
    case.prefixes.iter().map(|prefix| Row { columns: &case.columns, values, prefix })
}

/// Puts everything that a row tells about into the world.
fn put_in_place(world: &mut World, case: &Case, values: &[String]) -> Result<(), String> {
    let mut characters = Vec::new();
    let mut standings = Vec::new();
    // Whoever is there in the frame before and gone on the row has died without the program
    // expecting it. A grave that is new on the row is theirs.
    let mut unexpected_dead = None;
    for (number, row) in character_rows(case, values).enumerate() {
        if case.rules.walks_need_a_pause && !row.knows_last_walk() {
            return Err("walk_delay is on, but the case does not tell about the last walk".into());
        }
        // Also for somebody who is gone, whose grave acts with the team.
        let team = case.teams[number];
        let mut character = Character { team, ..row.character(case.water_dampings[number])? };
        let known = world.characters().nth(number);
        // No column tells how far a shot has got, how long a character has been dying, or when it last
        // moved its aim. A run does not start there, so the frame before knows.
        if let Some(known) = known {
            character.aim_pauses = known.aim_pauses;
            character.shot_weapon = known.shot_weapon;
            character.about_to_shoot = known.about_to_shoot;
            character.wait_after_shot = known.wait_after_shot;
            character.frames_dying = known.frames_dying;
        }
        characters.push(character);
        if known.is_some() && world.bodies.is_present(number) && !row.is_present()? {
            unexpected_dead.get_or_insert(number);
        }
        // The case does not tell the projectile's place either.
        let standing = match known {
            _ if !row.is_present()? => Standing::Gone,
            Some(_) if world.bodies.standing(number) == Standing::BehindProjectiles => {
                Standing::BehindProjectiles
            }
            _ => Standing::BeforeProjectiles,
        };
        standings.push(standing);
    }
    let whole_row = Row { columns: &case.columns, values, prefix: "" };
    world.frame = whole_row.number("frame")?;
    let known: Vec<Grave> = world.bodies.graves().cloned().collect();
    let team_of_dead = case.teams[unexpected_dead.unwrap_or(0)];
    let team_of_new = |number| case.grave_teams.get(number).copied().flatten();
    let graves = whole_row.graves(&known, |number| team_of_new(number).unwrap_or(team_of_dead))?;
    let last_seen = graves.iter().map(|grave| grave.number + 1).max().unwrap_or(0);
    let made = world.bodies.graves_made().max(last_seen);
    world.bodies =
        Bodies::with_places(characters, |number| standings[number], whole_row.projectile()?)
            .with_graves(graves, made);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::Words;
    use loam::aim::GroundAim;
    use loam::other_weapon::{AimInUse, AimStep};
    use loam::{Fixed, OtherWeapon, Rules, Vector};

    /// Every column the reader asks for, with the values of a character that stands at rest at
    /// (100.0, 170.0) with the right key held.
    const STANDING: &str = "frame 1 x 6553600 y 11141120 vx 0 vy 0 state standing facing 1 \
        facing_set_frame 0 angle 0 in_water 0 gravity_applied 0 rest_counter 1 list_index 0 \
        max_contact_vx 0 max_contact_vy 0 hard_landing 0 fall_hurt_gate 0 idle_count 0 \
        input_lock 0 walk_phase 0 walk_anchor_x 0 walk_cycle -1 walk_dir_last 0 jump_kind 1 \
        double_back_jump 0 clock_kind other clock 0 shot_flying 0 has_turn 1 paused 0 weapon none \
        weapon_raised 0 weapon_in_use 0 weapons_on 1 in_left 0 in_right 1 in_up 0 in_down 0 \
        in_face_left 0 in_face_right 0 in_jump 0 in_backjump 0 in_fire 0 in_no_turn 0";

    /// The further columns of a rope run, for a character that has not used its rope yet.
    const ROPE_UNUSED: &str = "aim 65536 shot_tip 0 shot_dir 0 shot_reach 0 shots_left 0 \
        rope_attached 0 push 0 rope_on 0 anchor_x 0 anchor_y 0 rope_len 0 links 0 links_mark - \
        links_bend - in_pause 0 in_turn_end 0";

    /// Hanging still in the air at (100.0, 120.0), 20 pixels below an anchor, with down held.
    const HANGING: &str = "y 7864320 state rope gravity_applied 1 rest_counter 0 in_right 0 \
        in_down 1 rope_attached 1 shots_left -1 rope_on 1 anchor_x 6553600 anchor_y 6553600 \
        rope_len 1310720 links 3 links_mark 0;0;7 links_bend 32768;0;0";

    /// Fires on the press, at a fixed aim.
    const OTHER_WEAPON: OtherWeapon = OtherWeapon {
        lowest_aim: GroundAim::from_units(40960),
        highest_aim: GroundAim::from_units(40960),
        aim_step: AimStep::Notch,
        is_charged: false,
        power: Fixed::from_units(3276),
        rows_after_shot: 3,
        works_in_jump: false,
        aim_in_use: AimInUse::UntilShot,
        select_clamps: false,
    };

    /// Sets columns to what `parts` say. A later part overrides the earlier ones.
    fn fill_in(parts: &[&str], columns: &mut Vec<String>, row: &mut Vec<String>) {
        let words: Vec<&str> = parts.iter().flat_map(|part| part.split_whitespace()).collect();
        for pair in words.chunks(2) {
            match columns.iter().position(|column| column == pair[0]) {
                Some(column) => row[column] = pair[1].to_string(),
                None => {
                    columns.push(pair[0].to_string());
                    row.push(pair[1].to_string());
                }
            }
        }
    }

    /// Predicts the second of two equal rows, and returns the values of the `wanted` columns.
    fn after_one_frame(row: &[&str], wanted: &str, mode: Mode) -> Result<String, String> {
        after_rows(row, &[""], wanted, mode).map(|mut predicted| predicted.remove(0))
    }

    /// Predicts every row after the first. Each row holds what the parts of `first` say, but for what
    /// its own entry in `changes` overrides; the last row is like the one before it.
    fn after_rows(
        first: &[&str],
        changes: &[&str],
        wanted: &str,
        mode: Mode,
    ) -> Result<Vec<String>, String> {
        after_rows_with(OTHER_WEAPON, first, changes, wanted, mode)
    }

    /// The same in a case that describes another weapon.
    fn after_rows_with(
        other_weapon: OtherWeapon,
        first: &[&str],
        changes: &[&str],
        wanted: &str,
        mode: Mode,
    ) -> Result<Vec<String>, String> {
        let (mut columns, mut first_row) = (Vec::new(), Vec::new());
        fill_in(first, &mut columns, &mut first_row);
        let mut rows: Vec<Vec<String>> = changes
            .iter()
            .map(|change| {
                let mut row = first_row.clone();
                fill_in(&[change], &mut columns, &mut row);
                row
            })
            .collect();
        rows.extend(rows.last().cloned());
        let solid = (0..300 * 200).map(|pixel| pixel / 300 >= 177).collect();
        let case = Case {
            columns: columns.clone(),
            words: Words::New,
            prefixes: vec![String::new()],
            water_dampings: vec![Character::USUAL_WATER_DAMPING],
            teams: vec![0],
            grave_teams: Vec::new(),
            other_weapons: vec![other_weapon],
            rows,
            rules: Rules::default(),
            land: Land::empty(300, 200).with_window(0, 0, 300, solid),
            land_after: None,
        };
        let wanted_of = |row: &Vec<String>| {
            let value_of = |name| {
                let column = columns.iter().position(|column| column == name).unwrap();
                row[column].as_str()
            };
            wanted.split_whitespace().map(value_of).collect::<Vec<_>>().join(" ")
        };
        Ok(predict(&case, mode)?.rows.iter().map(wanted_of).collect())
    }

    #[test]
    fn a_weapon_used_in_a_jump_is_named_by_the_row_before() {
        let jumping = "state jumping y 3276800 rest_counter 0 in_right 0 weapon jump_weapon";
        let after = |changes: &[&str], mode| {
            after_rows(&[STANDING, jumping], changes, "state clock_kind clock vy", mode).unwrap()
        };
        let pressed = "in_fire 1 weapon none weapons_on 0";
        let predicted = after(&["", pressed, "weapon none weapons_on 0"], Mode::Free);
        let forbidden = after(&["weapons_on 0", pressed], Mode::Free);
        assert_eq!(forbidden[1], "jumping other 0 31456");
        assert_eq!(
            predicted,
            [
                "jumping other 0 15728",
                "jumping jump_after_fire 2977 31456",
                "jumping jump_after_fire 5954 47184"
            ]
        );
        assert_eq!(after(&["", pressed], Mode::Step)[1], "jumping jump_after_fire 2977 15728");
        // Without the weapon in the row before, the key does nothing.
        assert_eq!(after(&[pressed, pressed], Mode::Free)[1], "jumping other 0 31456");
        // Nor does it without the key.
        assert_eq!(after(&["", "weapon none"], Mode::Free)[1], "jumping other 0 31456");
    }

    #[test]
    fn a_selected_weapon_is_named_by_the_next_row() {
        let idle = "in_right 0 in_select 0 idle_count 9 aim 24576 weapon other weapon_raised 0";
        let after = |select: &str, next: &str| {
            [Mode::Step, Mode::Free].map(|mode| {
                let wanted = "state idle_count aim";
                after_rows(&[STANDING, idle], &[select, next], wanted, mode).unwrap().remove(0)
            })
        };
        let select = "in_select 1";
        let rope = "in_select 0 weapon rope weapon_raised 1";
        assert_eq!(after(select, rope), ["aiming 1 32768"; 2]);
        // Other weapons may come with an aim of their own.
        let other = "in_select 0 weapon_raised 1 aim 40960";
        assert_eq!(after(select, other), ["aiming 1 40960"; 2]);
        // Nothing is selected without the event, and the bazooka leaves the aim alone.
        assert_eq!(after("in_select 0", rope), ["standing 10 24576"; 2]);
        let bazooka = "in_select 0 weapon bazooka weapon_raised 1 aim 40960";
        assert_eq!(after(select, bazooka), ["aiming 1 24576"; 2]);
    }

    #[test]
    fn a_late_select_does_nothing_in_its_frame() {
        let idle = "in_right 0 in_select 0 in_select_late 0 idle_count 9 aim 24576 weapon other \
            weapon_raised 0";
        let after = |select: &str| {
            [Mode::Step, Mode::Free].map(|mode| {
                let rows = [select, "weapon rope weapon_raised 1"];
                let wanted = "state idle_count aim weapon";
                after_rows(&[STANDING, idle], &rows, wanted, mode).unwrap().remove(0)
            })
        };
        assert_eq!(after("in_select_late 1"), ["standing 10 24576 rope"; 2]);
        assert_eq!(after("in_select 1"), ["aiming 1 32768 rope"; 2]);
    }

    #[test]
    fn a_turn_that_starts_by_a_key_counts_its_first_frame_as_idle() {
        let waiting = "in_right 0 in_select_late 0 idle_count 47 has_turn 0 weapons_on 0";
        for mode in [Mode::Step, Mode::Free] {
            let idle_after = |events: &str| {
                let rows = after_rows(
                    &[STANDING, waiting],
                    &[events, "has_turn 1 weapons_on 1"],
                    "idle_count",
                    mode,
                );
                rows.unwrap().remove(0)
            };
            assert_eq!(idle_after("in_face_right 1"), "1");
            // The wait was over by itself, with a late select or without any event.
            assert_eq!(idle_after("in_select_late 1"), "0");
            assert_eq!(idle_after(""), "0");
        }
    }

    #[test]
    fn a_case_may_give_the_gravity_of_each_row() {
        let falling = "state falling y 3276800 rest_counter 0 in_right 0 gravity_now 0";
        for (mode, expected) in [(Mode::Step, ["7864", "15728"]), (Mode::Free, ["7864", "23592"])] {
            let rows = ["gravity_now 7864", "gravity_now 15728"];
            assert_eq!(after_rows(&[STANDING, falling], &rows, "vy", mode).unwrap(), expected);
        }
    }

    #[test]
    fn two_selects_in_one_frame_are_refused() {
        let idle = "in_right 0 in_select 0 in_select_late 0";
        let state_after = |selects: &str| {
            let row = [STANDING, idle, selects];
            [Mode::Step, Mode::Free].map(|mode| after_one_frame(&row, "state", mode).is_ok())
        };
        assert_eq!(state_after("in_select 1"), [true; 2]);
        assert_eq!(state_after("in_select_late 1"), [true; 2]);
        assert_eq!(state_after("in_select 2"), [false; 2]);
        assert_eq!(state_after("in_select_late 2"), [false; 2]);
        assert_eq!(state_after("in_select 1 in_select_late 1"), [false; 2]);
    }

    #[test]
    fn the_next_row_tells_whether_a_select_counts() {
        let idle = "in_right 0 in_select 0 in_select_late 0 idle_count 211 aim 24576 weapon none \
            weapon_raised 0";
        let rope = "has_turn 1 weapon rope weapon_raised 1";
        for mode in [Mode::Step, Mode::Free] {
            let after = |select: &str, next: &str| {
                let wanted = "state idle_count aim";
                let rows = after_rows(&[STANDING, idle], &[select, next], wanted, mode);
                rows.map(|mut rows| rows.remove(0))
            };
            // The turn starts in the frame of the select, or it is somebody else's. The first select
            // at a start is the game's own, which raises nothing; another one is the player's.
            assert_eq!(after("has_turn 0 in_select 1", rope).unwrap(), "standing 1 24576");
            assert_eq!(after("has_turn 0 in_select 2", rope).unwrap(), "aiming 1 32768");
            assert!(after("has_turn 0 in_select 3", rope).is_err());
            for selects in ["in_select 1", "in_select 2", "in_select_late 1"] {
                let row = format!("has_turn 0 {selects}");
                assert_eq!(after(&row, "has_turn 0").unwrap(), "standing 211 24576");
            }
        }
    }

    #[test]
    fn the_weapon_of_a_turn_start_is_raised_by_idling() {
        let waiting =
            "in_right 0 in_select 0 in_select_late 0 idle_count 47 has_turn 0 weapons_on 0 \
            weapon none weapon_raised 0";
        let playing = "has_turn 1 weapons_on 1 weapon rope weapon_raised 1";
        let mut rows = vec!["in_select 1"];
        rows.extend([playing; 25]);
        let after = after_rows(&[STANDING, waiting], &rows, "state idle_count", Mode::Free);
        let after = after.unwrap();
        assert_eq!(after[0], "standing 1");
        assert_eq!(after[23..25], ["standing 24", "aiming 25"]);
    }

    #[test]
    fn a_select_in_the_last_frame_of_a_turn_is_refused_as_no_row_names_the_weapon() {
        let idle = "in_right 0 in_select 0 in_select_late 0 in_turn_end 1";
        for (select, is_fine) in [("in_select 0", true), ("in_select 1", false)] {
            let rows = [select, "has_turn 0 weapon none"];
            let after = after_rows(&[STANDING, idle], &rows, "state", Mode::Step);
            assert_eq!(after.is_ok(), is_fine);
        }
    }

    #[test]
    fn a_described_weapon_is_aimed_and_fired_by_its_keys() {
        let holding = "in_right 0 in_fire 0 in_select 0 weapon other other_kind 0 weapon_raised 1 \
            aim 32768 power 0";
        for mode in [Mode::Step, Mode::Free] {
            let after = |changes: &[&str], wanted: &str| {
                after_rows(&[STANDING, holding], changes, wanted, mode).unwrap()
            };
            // The weapon is taken from the next row, and its aim from the keys.
            let selected = after(&["in_select 1 weapon none other_kind -1", ""], "state aim");
            assert_eq!(selected[0], "aiming 40960");

            // The rows tell the states of a shot, but not how far it has got in them.
            let shooting = "weapon_in_use 1 aim 40960 power 3276";
            let in_state = |state: &str| format!("{shooting} state {state}");
            let (firing, after_shot) = (in_state("firing"), in_state("after_shot"));
            let done = in_state("shot_done");
            let rows = ["in_fire 1", &firing, &after_shot, &after_shot, &after_shot, &done];
            let states = after(&rows, "state power aim");
            let expected = ["firing", "after_shot", "after_shot", "after_shot", "shot_done"]
                .map(|state| format!("{state} 3276 40960"));
            assert_eq!(states[..5], expected);
            assert_eq!(states[5], "standing 3276 40960");
        }
    }

    #[test]
    fn a_key_that_waits_for_its_next_wide_step_waits_in_both_modes() {
        let wide = OtherWeapon {
            lowest_aim: GroundAim::from_units(24576),
            aim_step: AimStep::Wide(8192),
            ..OTHER_WEAPON
        };
        let row = "in_right 0 in_up 1 state aiming aim 24576 weapon other other_kind 0 \
            weapon_raised 1";
        let changes: Vec<String> = [24576; 1]
            .into_iter()
            .chain([32768; 16])
            .chain([40960; 2])
            .map(|aim| format!("aim {aim}"))
            .collect();
        let changes: Vec<&str> = changes.iter().map(String::as_str).collect();
        for mode in [Mode::Step, Mode::Free] {
            let aims = after_rows_with(wide, &[STANDING, row], &changes, "aim", mode).unwrap();
            assert_eq!(aims[..16], ["32768"; 16]);
            assert_eq!(aims[16..], ["40960"; 3]);
        }
    }

    #[test]
    fn a_case_may_start_the_idle_count_again() {
        let idle = "in_right 0 state aiming idle_count 500 weapon rope weapon_raised 1 aim 32768";
        let after = |restart: &str| {
            [Mode::Step, Mode::Free].map(|mode| {
                after_rows(&[STANDING, idle, restart], &[""], "state idle_count", mode).unwrap()
            })
        };
        assert_eq!(after("in_idle_restart 1"), [["aiming 1"]; 2]);
        assert_eq!(after("in_idle_restart 0"), [["aiming 501"]; 2]);
        assert_eq!(after(""), [["aiming 501"]; 2]);
    }

    #[test]
    fn a_row_names_one_of_the_weapons_that_the_case_describes() {
        let weapon_in = |text: &str| {
            let (mut columns, mut values) = (Vec::new(), Vec::new());
            fill_in(&[STANDING, text], &mut columns, &mut values);
            let row = Row { columns: &columns, values: &values, prefix: "" };
            row.other_weapon(&[OTHER_WEAPON]).map(|weapon| weapon.copied())
        };
        assert_eq!(weapon_in("other_kind 0"), Ok(Some(OTHER_WEAPON)));
        assert_eq!(weapon_in("other_kind -1"), Ok(None));
        assert_eq!(weapon_in(""), Ok(None));
        // All columns of a character that is gone are 0.
        assert_eq!(weapon_in("present 0 other_kind 0"), Ok(None));
        assert!(weapon_in("other_kind 1").is_err());
        assert!(after_one_frame(&[STANDING, "other_kind 1"], "state", Mode::Free).is_err());
        let after = after_one_frame(&[STANDING, "other_kind 0"], "state other_kind", Mode::Free);
        assert_eq!(after.unwrap(), "walking 0");
    }

    #[test]
    fn a_shot_is_followed_only_if_the_case_has_columns_for_it() {
        // A weak shot straight up, which comes down on the shooter's head.
        let firing = "in_right 0 state firing weapon bazooka weapon_in_use 1 aim 65536 power 3276 \
            health 100";
        let no_shot = "p_on 0 p_x 0 p_y 0 p_vx 0 p_vy 0 p_in_water 0 p_fuse 0";
        let last_health = |parts: &[&str]| {
            let mut predicted = after_rows(parts, &[""; 60], "health", Mode::Free).unwrap();
            predicted.pop().unwrap().parse::<i32>().unwrap()
        };
        assert_eq!(last_health(&[STANDING, firing]), 100);
        assert!(last_health(&[STANDING, firing, no_shot]) < 100);
    }

    #[test]
    fn health_from_outside_is_added_in_its_frame() {
        let healthy = "in_right 0 health 40 in_heal 0";
        for mode in [Mode::Step, Mode::Free] {
            let rows = ["", "in_heal 80", "health 120"];
            let health = after_rows(&[STANDING, healthy], &rows, "health", mode).unwrap();
            assert_eq!(health, ["40", "120", "120"]);
        }
    }

    #[test]
    fn a_case_may_give_the_places_of_the_graves() {
        let grave = "g0_x 6553600 g0_y 3276800 g0_vx 0 g0_vy 0";
        let places = |text: &str| {
            let (mut columns, mut values) = (Vec::new(), Vec::new());
            fill_in(&[grave, text], &mut columns, &mut values);
            let row = Row { columns: &columns, values: &values, prefix: "" };
            (row.grave_places().unwrap(), row.graves(&[], |_| 0).unwrap()[0].list_position)
        };
        assert_eq!(places("g0_list_index 5"), (vec![(0, 5)], 5));
        assert_eq!(places(""), (vec![], 0));

        // Without starting over from a row, only the place changes.
        let lying = Grave::rising_from(Vector::ZERO, 0);
        let mut bodies = Bodies::default().with_graves(vec![lying.clone()], 1);
        bodies.set_grave_place(0, 5);
        let moved = Grave { list_position: 5, ..lying };
        assert_eq!(bodies.graves().collect::<Vec<_>>(), [&moved]);
    }

    #[test]
    fn only_a_grave_that_nobody_expected_asks_for_its_team() {
        let two_graves = "g0_x 6553600 g0_y 3276800 g0_vy 0 g1_x 6553600 g1_y 3276800 g1_vy 0";
        let (mut columns, mut values) = (Vec::new(), Vec::new());
        fill_in(&[two_graves], &mut columns, &mut values);
        let row = Row { columns: &columns, values: &values, prefix: "" };
        let known = Grave { team: 3, ..Grave::rising_from(Vector::ZERO, 0) };
        let graves = row.graves(&[known], |number| number + 1).unwrap();
        assert_eq!([graves[0].team, graves[1].team], [3, 2]);
    }

    #[test]
    fn a_recorded_shot_keeps_the_character_waiting() {
        for mode in [Mode::Step, Mode::Free] {
            let after = |row: &str| after_one_frame(&[STANDING, row], "state shot_flying", mode);
            assert_eq!(after("shot_flying 0").unwrap(), "walking 0");
            assert_eq!(after("shot_flying 1").unwrap(), "standing 1");
        }
    }

    #[test]
    fn a_row_on_an_unknown_rope_is_refused() {
        assert!(after_one_frame(&[STANDING, "state rope"], "state", Mode::Step).is_err());
        let missing_mark = [STANDING, ROPE_UNUSED, HANGING, "links_mark 0;0"];
        assert!(after_one_frame(&missing_mark, "state", Mode::Step).is_err());
    }

    #[test]
    fn a_rope_run_simulates_its_shot() {
        let row = [STANDING, ROPE_UNUSED, "in_right 0 in_fire 1 weapon rope"];
        let wanted = "state shot_flying shot_tip shot_dir shot_reach shots_left rope_on links_mark";
        let after = after_one_frame(&row, wanted, Mode::Step).unwrap();
        assert_eq!(after, "rope_shot 1 1310720 32768 462 -1 0 -");
    }

    #[test]
    fn a_rope_run_carries_its_chain() {
        // Reeled out by 4 pixels, the rope needs a fourth link; the mark of the third one stays.
        let wanted = "state y rope_on anchor_x anchor_y rope_len links links_mark links_bend";
        let after = after_one_frame(&[STANDING, ROPE_UNUSED, HANGING], wanted, Mode::Free).unwrap();
        assert_eq!(after, "rope 8126464 1 6553600 6553600 1572864 4 0;0;7;0 32768;0;0;0");
    }

    #[test]
    fn a_pause_and_the_end_of_the_turn_come_from_the_row_itself() {
        let row = [STANDING, ROPE_UNUSED, HANGING, "in_pause 1 in_down 0"];
        let wanted = "state fall_hurt_gate rope_on rope_attached links links_bend";
        assert_eq!(after_one_frame(&row, wanted, Mode::Step).unwrap(), "falling 50 0 1 0 -");

        let row = [STANDING, ROPE_UNUSED, "rope_attached 1 in_turn_end 1"];
        assert_eq!(after_one_frame(&row, "rope_attached", Mode::Step).unwrap(), "0");
    }
}
