//! Written from specs/05-columns.md, "Whole turns with the turn flow", and specs/09-turn.md. Where a
//! count of frames is expected, it is worked out from there.

use super::*;
use crate::case::turns::Arsenal;
use loam::game::{CharacterPast, TeamPast};
use loam::{Character, Fixed, Land, Rules, TurnRules};

const TURN: &str = "frame 70 phase between turn_clock 220 retreat_clock 0 start_wait_on 0 \
    start_wait_clock 0 char_on_turn -1 activity 2 gravity_now 15728 wind 0 in_select_team 0 \
    in_select_weapon - in_skip 0 in_surrender 0 in_damage_message 0";

/// The columns of a character that stands at rest on the floor, 170 pixels down.
const STANDING: &str = "y 11141120 vx 0 vy 0 state standing facing 1 facing_set_frame 0 angle 0 \
    in_water 0 gravity_applied 0 rest_counter 1 max_contact_vx 0 max_contact_vy 0 hard_landing 0 \
    fall_hurt_gate 0 idle_count 0 input_lock 0 walk_phase 0 walk_anchor_x 0 walk_cycle -1 \
    walk_dir_last 0 jump_kind 1 double_back_jump 0 clock_kind other clock 0 has_turn 0 paused 0 \
    weapon none weapon_raised 0 weapon_in_use 0 weapons_on 0 in_left 0 in_right 0 in_up 0 in_down 0 \
    in_face_left 0 in_face_right 0 in_jump 0 in_backjump 0 in_fire 0 in_no_turn 0 aim 65536 \
    shot_flying 0 shot_tip 0 shot_dir 0 shot_reach 0 shots_left 0 rope_attached 0 push 0 rope_on 0 \
    anchor_x 0 anchor_y 0 rope_len 0 links 0 links_mark - links_bend - in_pause 0 in_turn_end 0 \
    in_select 0 in_select_late 0 in_heal 0 in_idle_restart 0 health 100 power 0 in_fire_up 0 in_die 0 \
    present 1 other_kind -1 shown_health 6553600";

/// Times of different lengths: a turn of 2 seconds, a wait of 1.
const RULES: TurnRules = TurnRules {
    turn_time: 100,
    retreat_time: 20,
    rope_retreat_time: 30,
    start_wait: 50,
    use_freezes_clock: true,
    hurt_keeps_turn: false,
    sequels: Vec::new(),
    sides: Vec::new(),
};

/// So many rows, in which the turn of the first of two teams has just ended. The one character of the
/// second team comes next. `changes` sets values in rows, by their numbers.
///
/// Nothing but input is filled in after the first row.
fn case_of(rows: usize, changes: &[(usize, &str)]) -> Case {
    let pairs = |text: &'static str| {
        let words: Vec<&str> = text.split_whitespace().collect();
        words.chunks(2).map(|pair| (pair[0], pair[1])).collect::<Vec<_>>()
    };
    let mut columns: Vec<(String, String)> = pairs(TURN)
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    for (number, place) in [("c0_", "x 6553600 list_index 3"), ("c1_", "x 13107200 list_index 1")] {
        for (name, value) in pairs(STANDING).into_iter().chain(pairs(place)) {
            columns.push((format!("{number}{name}"), value.to_string()));
        }
    }
    let (columns, first): (Vec<String>, Vec<String>) = columns.into_iter().unzip();
    let is_input = |name: &String| name.contains("in_") || name == "wind";
    let later = columns.iter().zip(&first).map(|(name, value)| {
        if is_input(name) && !name.contains("in_water") {
            value.clone()
        } else {
            "?".into()
        }
    });
    let later: Vec<String> = later.collect();
    let mut rows: Vec<Vec<String>> =
        std::iter::once(first).chain(std::iter::repeat_n(later, rows - 1)).collect();
    for (row, change) in changes {
        let (name, value) = change.split_once(' ').unwrap();
        let column = columns.iter().position(|column| column == name).unwrap();
        rows[*row][column] = value.to_string();
    }

    let solid = (0..300 * 200).map(|pixel| pixel / 300 >= 177).collect();
    let weapons = Arsenal::with_others([]);
    let usable_weapons = vec![weapons.named("launcher").unwrap().unwrap()];
    let team_past = |number| TeamPast {
        last_player: Some(number),
        bar_place: Some(number),
        usable_weapons: usable_weapons.clone(),
    };
    let interlude = Interlude {
        clock: 0,
        latest_team: Some(0),
        next_side: 1,
        last_teams: vec![Some(0), Some(1)],
        teams: vec![team_past(0), team_past(1)],
        characters: vec![CharacterPast::default(); 2],
        largest_total: 100,
        worst_loss: None,
        has_displayed: true,
        full_gravity: Fixed::from_units(15728),
    };
    Case {
        columns,
        prefixes: vec!["c0_".to_string(), "c1_".to_string()],
        water_dampings: vec![Character::USUAL_WATER_DAMPING; 2],
        teams: vec![0, 1],
        grave_teams: Vec::new(),
        other_weapons: Vec::new(),
        rows,
        rules: Rules::default(),
        land: Land::empty(300, 200).with_window(0, 0, 300, solid),
        turns: Some(Turns {
            rules: RULES,
            interlude,
            unrest: 2,
            weapons,
            grave_places: Vec::new(),
            last_other_place: 0,
        }),
        land_after: None,
    }
}

/// The predicted values of some columns in one row, counted as in the case.
fn shown(case: &Case, played: &Played, row: usize, wanted: &str) -> String {
    let value_of = |name| {
        let column = case.columns.iter().position(|column| column == name).unwrap();
        played.predicted.rows[row - 1][column].as_str()
    };
    wanted.split_whitespace().map(value_of).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_turn_is_played_from_the_first_row_and_the_input_alone() {
    let case = case_of(40, &[(10, "c1_in_face_left 1"), (30, "in_skip 1")]);
    let played = play(&case).unwrap();
    let shown = |row, wanted| shown(&case, &played, row, wanted);

    let flow = "phase turn_clock start_wait_on start_wait_clock char_on_turn";
    let player = "c1_has_turn c1_weapons_on c1_weapon c1_weapon_raised c1_idle_count";
    let selects = "c1_in_select c1_in_select_late";
    // The world is still in the frame of row 1. That does the first step of the next turn, and the next
    // frame starts it, with a weapon that the game selects.
    assert_eq!(shown(1, "activity phase"), "1 between");
    assert_eq!(shown(2, flow), "between 220 0 0 -1");
    assert_eq!((shown(2, player), shown(2, selects)), ("0 0 none 0 0".into(), "0 1".into()));
    assert_eq!(shown(3, flow), "start_wait 2000 1 1000 1");
    assert_eq!((shown(3, player), shown(3, selects)), ("1 1 launcher 1 0".into(), "0 0".into()));
    assert_eq!(shown(10, flow), "start_wait 2000 1 860 1");
    assert_eq!(shown(10, player), "1 1 launcher 1 7");

    // A key ends the wait, and the clock counts in the same frame.
    assert_eq!(shown(11, flow), "turn 1980 0 0 1");
    assert_eq!(shown(11, player), "1 1 launcher 1 1");

    // Skipping ends the turn in the frame after the key.
    assert_eq!(shown(30, "c1_in_turn_end phase"), "0 turn");
    assert_eq!(shown(31, "c1_in_turn_end phase"), "1 turn");
    assert_eq!(
        shown(32, "phase char_on_turn c1_has_turn c1_weapon activity"),
        "between -1 0 none 100"
    );
    assert_eq!(played.not_told, Vec::<String>::new());
}

#[test]
fn a_wait_that_runs_out_ends_without_a_select() {
    let case = case_of(60, &[]);
    let played = play(&case).unwrap();
    let wanted = "phase turn_clock start_wait_clock c1_in_select c1_in_select_late c1_state";
    let shown = |row| shown(&case, &played, row, wanted);
    // By then the character has long raised the weapon.
    assert_eq!(shown(52), "start_wait 2000 20 0 0 aiming");
    assert_eq!(shown(53), "turn 1980 0 0 0 aiming");
}

#[test]
fn nothing_but_input_is_read_after_the_first_row() {
    let input = [(5, "c1_in_right 1"), (6, "c1_in_right 1"), (20, "wind 700")];
    let case = case_of(30, &input);
    let mut misleading = case_of(30, &input);
    for row in &mut misleading.rows[1..] {
        for value in row.iter_mut().filter(|value| *value == "?") {
            *value = "12345".to_string();
        }
    }
    let rows = |case: &Case| play(case).unwrap().predicted.rows;
    assert_eq!(rows(&case), rows(&misleading));
    assert_eq!(shown(&case, &play(&case).unwrap(), 7, "c1_state wind"), "walking 0");
}

#[test]
fn only_a_select_of_the_team_in_play_counts() {
    for (team, weapon) in [(1, "launcher"), (2, "rope")] {
        let select = [format!("in_select_team {team}"), "in_select_weapon rope".to_string()];
        let key = (5, "c1_in_face_left 1");
        let case = case_of(15, &[key, (12, &select[0]), (12, &select[1])]);
        let played = play(&case).unwrap();
        assert_eq!(shown(&case, &played, 13, "c1_weapon c0_weapon"), format!("{weapon} none"));
    }
}

#[test]
fn whoever_surrenders_loses_the_turn_in_the_next_frame() {
    let case = case_of(25, &[(5, "c1_in_face_left 1"), (20, "in_surrender 1")]);
    let played = play(&case).unwrap();
    let ends = |row| shown(&case, &played, row, "c1_in_turn_end phase");
    assert_eq!([ends(20), ends(21), ends(22)], ["0 turn", "1 turn", "0 between"]);
}

#[test]
fn what_the_case_does_not_tell_is_named() {
    let aim = loam::aim::GroundAim::LEVEL;
    let weapon = loam::OtherWeapon {
        number: 0,
        lowest_aim: aim,
        highest_aim: aim,
        aim_step: loam::other_weapon::AimStep::Still,
        is_charged: false,
        power: Fixed::from_units(3276),
        rows_after_shot: 3,
        works_in_jump: false,
        is_aimed_in_use: true,
        select_clamps: false,
    };
    let select = [(5, "in_select_team 2"), (5, "in_select_weapon other 0"), (6, "c1_in_fire 1")];
    let mut case = case_of(30, &select);
    case.other_weapons = vec![weapon];
    case.turns.as_mut().unwrap().weapons = Arsenal::with_others([(weapon, true)]);
    let played = play(&case).unwrap();
    let retreat = (7..30).find(|&row| shown(&case, &played, row, "phase") == "retreat").unwrap();
    let use_ends = retreat - 1;
    assert_eq!(
        played.not_told,
        [format!("row {use_ends}: whether the turn goes on after a use of other 0")]
    );
}

#[test]
fn bodies_of_the_first_row_keep_the_places_that_the_case_gives() {
    let mut case = case_of(40, &[(0, "c0_list_index 5"), (5, "c1_in_jump 1")]);
    case.turns.as_mut().unwrap().last_other_place = 7;
    let played = play(&case).unwrap();
    assert_eq!(shown(&case, &played, 1, "c0_list_index c1_list_index"), "5 1");
    // Whoever jumps goes behind everything else, and the others move up.
    let jumps = |&row: &usize| shown(&case, &played, row, "c1_state") == "jumping";
    let row = (6..40).find(jumps).unwrap();
    assert_eq!(shown(&case, &played, row, "c0_list_index c1_list_index"), "4 7");
}

#[test]
fn a_case_that_does_not_fit_is_refused() {
    let mut without_turns = case_of(3, &[]);
    without_turns.turns = None;
    assert!(play(&without_turns).is_err());
    assert!(play(&case_of(3, &[(0, "phase turn")])).is_err());
    let mut with_unknown = case_of(3, &[]);
    with_unknown.columns[0] = "c0_mood".to_string();
    with_unknown.columns.push("frame".to_string());
    with_unknown.rows.iter_mut().for_each(|row| row.push("70".to_string()));
    assert_eq!(play(&with_unknown).err().unwrap(), "no rule here knows the column \"c0_mood\"");
}
