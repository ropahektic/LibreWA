//! A small shot run made by hand, sent through the `loam` program as a recorded one would be: a
//! projectile falls next to the second of two characters. A third one is no longer there.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEADER: &str = "# land shot.pbm\n# land_left 0\n# land_top 100\n# land_width 300\n\
    # land_height 200\n# gravity 15728\n# stop_threshold 26214\n# speed_cap 2097152\n\
    # rope_speed_cap 1048576\n# water_line 200\n# kill_line 400\n# map_left -134086656\n\
    # map_right 670957568\n# fall_damage 0\n# land_needs_support 1\n# head_contact_rule 0\n\
    # fast_flight_rule 0\n# walk_delay 0\n# top_border 0\n# roof_a 0\n# roof_b 0\n# wind 0\n\
    # carve_left 0\n# carve_top 0\n# carve_right 300\n# carve_bottom 200\n\
    # land_indestructible 0\n# bodies 3\n";

/// The projectile falls by 4 pixels a frame, from (200.0, 160.0).
const PROJECTILE: &str = "frame 10 p_on 1 p_x 13107200 p_y 10485760 p_vx 0 p_vy 262144 \
    p_in_water 0 p_fuse 5000 p_mid_x 0 p_mid_y 0 blast 0";

const CHARACTER: &str = "y 11141120 vx 0 vy 0 facing 1 facing_set_frame 0 angle 0 in_water 0 \
    gravity_applied 0 rest_counter 1 max_contact_vx 0 max_contact_vy 0 hard_landing 0 \
    fall_hurt_gate 0 idle_count 0 input_lock 0 walk_phase 0 walk_anchor_x 0 walk_cycle -1 \
    walk_dir_last 0 jump_kind 1 backflip 0 clock_kind other clock 0 shot_flying 0 paused 0 \
    weapon_raised 0 weapon_in_use 0 weapons_on 1 in_left 0 in_right 0 in_up 0 in_down 0 \
    in_face_left 0 in_face_right 0 in_jump 0 in_backjump 0 in_fire 0 in_fire_up 0 in_no_turn 0 \
    present 1 health 100 power 0 aim 65536 shot_tip 0 shot_dir 0 shot_reach 0 shots_left 0 rope_attached 0 \
    push 0 rope_on 0 anchor_x 0 anchor_y 0 rope_len 0 links 0 links_mark - links_bend - \
    in_pause 0 in_turn_end 0";

const SHOOTER: &str = "x 2621440 list_index 2 state idle_d has_turn 1 weapon bazooka";
const TARGET: &str = "x 14417920 list_index 1 state standing has_turn 0 weapon none";

const ROWS: usize = 8;

fn add_columns(prefix: &str, text: &str, names: &mut Vec<String>, values: &mut Vec<String>) {
    let words: Vec<&str> = text.split_whitespace().collect();
    for pair in words.chunks(2) {
        names.push(format!("{prefix}{}", pair[0]));
        values.push(pair[1].to_string());
    }
}

fn run(arguments: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_loam")).args(arguments).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn path_text(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// 300 by 100 pixels, solid from the map's row 177 on. 300 pixels fill 37 bytes and a half.
fn land_image() -> Vec<u8> {
    let mut image = b"P4\n300 100\n".to_vec();
    for row in 100..200 {
        let is_solid = row >= 177;
        image.extend([if is_solid { 0xFF } else { 0 }; 37]);
        image.push(if is_solid { 0xF0 } else { 0 });
    }
    image
}

#[test]
fn a_shot_run_with_two_characters() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("shot_case");
    fs::create_dir_all(&folder).unwrap();
    let in_folder = |name: &str| folder.join(name);
    let (case, land) = (in_folder("shot.tsv"), in_folder("shot.pbm"));
    let (land_free, land_step) = (in_folder("after_free.pbm"), in_folder("after_step.pbm"));
    fs::write(&land, land_image()).unwrap();

    let (mut names, mut first) = (Vec::new(), Vec::new());
    add_columns("", PROJECTILE, &mut names, &mut first);
    for (prefix, who) in [("c0_", SHOOTER), ("c1_", TARGET)] {
        add_columns(prefix, who, &mut names, &mut first);
        add_columns(prefix, CHARACTER, &mut names, &mut first);
    }
    // Everything about a character that is gone is 0.
    let gone: String = [SHOOTER, CHARACTER].join(" ");
    let gone: Vec<&str> = gone.split_whitespace().step_by(2).collect();
    add_columns("c2_", &(gone.join(" 0 ") + " 0"), &mut names, &mut first);
    let (names, first) = (names.join("\t"), first.join("\t"));
    let rows = vec![first.as_str(); ROWS].join("\n");
    fs::write(&case, format!("{HEADER}{names}\n{rows}\n")).unwrap();

    let free = run(&["free", path_text(&case), "--land-after", path_text(&land_free)]);
    let table: Vec<Vec<&str>> = free.lines().map(|line| line.split('\t').collect()).collect();
    assert_eq!(table.len(), ROWS);
    let value = |row: &[&str], name: &str| {
        let column = table[0].iter().position(|column| *column == name).unwrap();
        row[column].to_string()
    };
    let blast_rows: Vec<usize> =
        (1..ROWS).filter(|&row| value(&table[row], "blast") == "1").collect();
    assert_eq!(blast_rows.len(), 1);
    let (before, blast) = (&table[blast_rows[0] - 1], &table[blast_rows[0]]);

    // The projectile is there up to the blast, and the blast row still tells where it went off.
    assert_eq!((value(before, "p_on"), value(blast, "p_on")), ("1".into(), "0".into()));
    assert_eq!((value(blast, "p_x"), value(blast, "p_mid_x")), ("0".into(), "13107200".into()));
    for name in ["c2_present", "c2_state", "c2_health", "c2_x", "c2_links_mark"] {
        assert_eq!(value(blast, name), "0", "{name}");
    }
    assert_eq!(value(blast, "c0_present"), "1");
    // Only the character next to the blast feels it. The other one is done with its shot at once.
    assert_eq!(value(blast, "c0_health"), "100");
    assert_eq!(value(&table[1], "c0_state"), "standing");
    assert_ne!(value(blast, "c1_health"), "100");
    assert_ne!(value(blast, "c1_vx"), "0");

    // The image keeps its size and place: the hole is below (200, 177), which is its row 77.
    let dug = fs::read(&land_free).unwrap();
    let header = b"P4\n300 100\n".len();
    assert_eq!((dug.len(), &dug[..header]), (land_image().len(), &land_image()[..header]));
    let row = &dug[header + 77 * 38..header + 78 * 38];
    assert_eq!((row[0], row[25], row[37]), (0xFF, 0, 0xF0));

    // With the program's own rows as the recording, every frame is exact in both modes.
    let (_, predicted) = free.split_once('\n').unwrap();
    fs::write(&case, format!("{HEADER}{names}\n{first}\n{predicted}")).unwrap();
    let step = run(&["step", path_text(&case), "--land-after", path_text(&land_step)]);
    assert_eq!(step, free);
    assert_eq!(fs::read(&land_step).unwrap(), dug);
    let land_after = in_folder("shot.after.pbm");
    fs::write(&land_after, &dug).unwrap();
    let report = run(&["check", path_text(&folder)]);
    assert_eq!(report.matches("7 of 7 frames exact, 1 of 1 runs exact").count(), 2, "{report}");
    assert_eq!(report.matches("land after the run: 1 of 1 exact").count(), 2, "{report}");
    let listed = run(&["list", path_text(&folder)]);
    assert_eq!(listed.trim_end(), "run\tmode\tframe\tcolumn\texpected\tpredicted");

    // A recording without the blast. Starting afresh from each of its rows, nothing goes off; the
    // free run digs a hole that is wrong, and every wrong value is listed.
    fs::write(&land_after, land_image()).unwrap();
    fs::write(&case, format!("{HEADER}{names}\n{rows}\n")).unwrap();
    let report = run(&["check", path_text(&folder)]);
    assert_eq!(report.matches("land after the run: 1 of 1 exact").count(), 1, "{report}");
    assert_eq!(report.matches("land after the run: 0 of 1 exact").count(), 1, "{report}");
    let health = value(blast, "c1_health");
    let listed = run(&["list", path_text(&folder)]);
    let is_health_after_blast = |line: &&str| {
        line.starts_with("shot\tFree\t") && line.ends_with(&format!("\tc1_health\t100\t{health}"))
    };
    let rows_since_blast = ROWS - blast_rows[0];
    assert_eq!(listed.lines().filter(is_health_after_blast).count(), rows_since_blast, "{listed}");
}

/// Two characters side by side in the water, each with its own damping at the top of the case. No
/// row repeats it, so both modes have to keep it for the whole run.
#[test]
fn each_character_sinks_by_its_own_damping() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("water_case");
    fs::create_dir_all(&folder).unwrap();
    let case = folder.join("shot.tsv");
    fs::write(folder.join("shot.pbm"), land_image()).unwrap();

    let (mut names, mut first) = (Vec::new(), Vec::new());
    add_columns("", PROJECTILE, &mut names, &mut first);
    first.iter_mut().skip(1).for_each(|value| *value = "0".to_string());
    // Both start in row 215, in open water below the floor, which ends at the bottom of the map.
    let swimmer = CHARACTER.replace("y 11141120 vx 0", "y 14090240 vx 100000");
    let swimmer = swimmer.replace("rest_counter 1", "rest_counter 0");
    for (prefix, x, place) in [("c0_", 6553600, 1), ("c1_", 13107200, 2)] {
        let who = format!("x {x} list_index {place} state falling has_turn 0 weapon none");
        add_columns(prefix, &who, &mut names, &mut first);
        add_columns(prefix, &swimmer, &mut names, &mut first);
    }
    let header = HEADER.replace("bodies 3", "bodies 2")
        + "# c0_water_damping 49152\n# c1_water_damping 52377\n";
    let (names, first) = (names.join("\t"), first.join("\t"));
    let rows = vec![first.as_str(); ROWS].join("\n");
    fs::write(&case, format!("{header}{names}\n{rows}\n")).unwrap();

    let free = run(&["free", path_text(&case)]);
    let table: Vec<Vec<&str>> = free.lines().map(|line| line.split('\t').collect()).collect();
    let values = |row: usize, wanted: [&str; 5]| {
        wanted.map(|name| {
            let column = table[0].iter().position(|column| *column == name).unwrap();
            table[row][column]
        })
    };
    let of_first = ["c0_vx", "c0_vy", "c0_state", "c0_health", "c0_in_water"];
    let of_second = ["c1_vx", "c1_vy", "c1_state", "c1_health", "c1_in_water"];
    // Every product rounds down: 100000 * 52377 / 65536 is 79920.9, the next one 63872.8.
    assert_eq!(values(1, of_first), ["75000", "19660", "drowning", "0", "1"]);
    assert_eq!(values(2, of_first), ["56250", "34405", "drowning", "0", "1"]);
    assert_eq!(values(1, of_second), ["79920", "19660", "drowning", "0", "1"]);
    assert_eq!(values(2, of_second), ["63872", "35372", "drowning", "0", "1"]);

    let (_, predicted) = free.split_once('\n').unwrap();
    fs::write(&case, format!("{header}{names}\n{first}\n{predicted}")).unwrap();
    assert_eq!(run(&["step", path_text(&case)]), free);
}

/// The worked example of a knock in spec 08: the slide touches the floor and then somebody who stands
/// there. It is not stopped by that, and takes the other one along.
#[test]
fn a_slide_into_somebody_is_a_knock_in_both_modes() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("knock_case");
    fs::create_dir_all(&folder).unwrap();
    let case = folder.join("shot.tsv");
    fs::write(folder.join("shot.pbm"), land_image()).unwrap();

    let (mut names, mut first) = (Vec::new(), Vec::new());
    add_columns("", PROJECTILE, &mut names, &mut first);
    first.iter_mut().skip(1).for_each(|value| *value = "0".to_string());
    // The slider is at (200.0, 170.99998), and the stander 10 pixels to the left.
    let on_floor = CHARACTER.replace("y 11141120", "y 11206655");
    let slider = on_floor.replace("vx 0", "vx -65613").replace("rest_counter 1", "rest_counter 0");
    let stander = "x 12451840 list_index 1 state standing has_turn 0 weapon none";
    add_columns("c0_", stander, &mut names, &mut first);
    add_columns("c0_", &on_floor, &mut names, &mut first);
    let who = "x 13107200 list_index 2 state sliding has_turn 0 weapon none";
    add_columns("c1_", who, &mut names, &mut first);
    add_columns("c1_", &slider, &mut names, &mut first);

    let header = HEADER.replace("bodies 3", "bodies 2");
    let (names, first) = (names.join("\t"), first.join("\t"));
    let rows = vec![first.as_str(); ROWS].join("\n");
    fs::write(&case, format!("{header}{names}\n{rows}\n")).unwrap();
    let free = run(&["free", path_text(&case)]);
    let table: Vec<Vec<&str>> = free.lines().map(|line| line.split('\t').collect()).collect();
    let values = |row: usize, wanted: [&str; 4]| {
        wanted.map(|name| {
            let column = table[0].iter().position(|column| *column == name).unwrap();
            table[row][column]
        })
    };
    let struck = ["c0_state", "c0_vx", "c0_vy", "c0_x"];
    let mover = ["c1_state", "c1_vx", "c1_vy", "c1_list_index"];
    assert_eq!(values(1, struck), ["sliding", "-62988", "0", "12451840"]);
    assert_eq!(values(1, mover)[..3], ["sliding", "-62988", "0"]);
    // Both go on from there, and lose the same speed to the floor: -62988 * 62914 / 65536.
    assert_eq!(values(2, struck)[..2], ["sliding", "-60468"]);
    assert_eq!(values(2, mover)[..2], ["sliding", "-60468"]);

    let (_, predicted) = free.split_once('\n').unwrap();
    fs::write(&case, format!("{header}{names}\n{first}\n{predicted}")).unwrap();
    assert_eq!(run(&["step", path_text(&case)]), free);
}

/// The first character dies, and its grave falls through the hole into the water. In the frame in
/// which it gets there, its neighbour goes off. The grave feels that only if both are in one team,
/// as it acts right after its team, and from then on takes no blasts any more.
#[test]
fn the_header_tells_whose_team_a_grave_acts_with() {
    const ROWS: usize = 300;
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("team_case");
    fs::create_dir_all(&folder).unwrap();
    let case = folder.join("shot.tsv");
    fs::write(folder.join("shot.pbm"), land_image()).unwrap();

    let (mut names, mut first) = (Vec::new(), Vec::new());
    add_columns("", PROJECTILE, &mut names, &mut first);
    first.iter_mut().skip(1).for_each(|value| *value = "0".to_string());
    // 45 pixels apart: out of the hole that the other one's blast leaves, but within its reach.
    for (prefix, x, place) in [("c0_", 6553600, 1), ("c1_", 9502720, 2)] {
        let who =
            format!("x {x} list_index {place} state standing has_turn 0 weapon none in_die 0");
        add_columns(prefix, &who, &mut names, &mut first);
        add_columns(prefix, &CHARACTER.replace("health 100", "health 0"), &mut names, &mut first);
    }
    for prefix in ["g0_", "g1_"] {
        add_columns(prefix, "x 0 y 0 vx 0 vy 0", &mut names, &mut first);
    }
    let column = |name: &str| names.iter().position(|column| column == name).unwrap();
    let names_line = names.join("\t");
    let header = HEADER.replace("bodies 3", "bodies 2").replace("kill_line 400", "kill_line 215");

    // Runs the case in both modes, and returns the rows with the column names before them.
    let play = |teams: &str, second_death: Option<usize>| -> Vec<Vec<String>> {
        let rows = (0..ROWS).map(|row| {
            let mut values = first.clone();
            values[column("c0_in_die")] = u8::from(row == 0).to_string();
            values[column("c1_in_die")] = u8::from(Some(row) == second_death).to_string();
            values.join("\t")
        });
        let rows: Vec<String> = rows.collect();
        fs::write(&case, format!("{header}{teams}{names_line}\n{}\n", rows.join("\n"))).unwrap();
        let free = run(&["free", path_text(&case)]);
        let (_, predicted) = free.split_once('\n').unwrap();
        let recorded = format!("{header}{teams}{names_line}\n{}\n{predicted}", rows[0]);
        fs::write(&case, recorded).unwrap();
        assert_eq!(run(&["step", path_text(&case)]), free);
        free.lines().map(|line| line.split('\t').map(String::from).collect()).collect()
    };
    let speed =
        |table: &[Vec<String>], row: usize| -> i32 { table[row][column("g0_vy")].parse().unwrap() };

    // Only the water slows it down on its way.
    let alone = play("", None);
    let fall = (89..ROWS).find(|&row| speed(&alone, row) < speed(&alone, row - 1)).unwrap();
    // Somebody told to die on one row is gone 87 rows later.
    let second_death = Some(fall - 87);

    let one_team = play("# c0_team 1\n# c1_team 1\n", second_death);
    let two_teams = play("# c0_team 1\n# c1_team 2\n", second_death);
    for table in [&one_team, &two_teams] {
        let present = |row: usize| table[row][column("c1_present")].as_str();
        assert_eq!((present(fall - 1), present(fall)), ("1", "0"));
    }
    // The blast is above the grave by now, so it pushes down.
    assert!(speed(&one_team, fall) > speed(&alone, fall));
    assert_eq!(speed(&two_teams, fall), speed(&alone, fall));
    // Without the key, everybody is in one team.
    assert_eq!(play("", second_death), one_team);

    // The second grave still acts when nobody of its team is left: it is gone at the kill line.
    assert_ne!(two_teams[fall + 1][column("g1_y")], "0");
    assert_eq!(two_teams[ROWS - 1][column("g1_y")], "0");
}

/// The case says when a character starts to die. All the rest comes from the program, which has to
/// remember for how long the character has been dying, as no column tells.
#[test]
fn a_death_runs_its_course_in_both_modes() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("death_case");
    fs::create_dir_all(&folder).unwrap();
    let case = folder.join("shot.tsv");
    fs::write(folder.join("shot.pbm"), land_image()).unwrap();

    let (mut names, mut first) = (Vec::new(), Vec::new());
    add_columns("", PROJECTILE, &mut names, &mut first);
    first.iter_mut().skip(1).for_each(|value| *value = "0".to_string());
    // The doomed character acts before its neighbour, 30 pixels away.
    let neighbour = "x 12451840 list_index 2 state standing has_turn 0 weapon none in_die 0";
    for (prefix, who) in [("c0_", TARGET.to_string() + " in_die 1"), ("c1_", neighbour.to_string())]
    {
        add_columns(prefix, &who, &mut names, &mut first);
        add_columns(prefix, CHARACTER, &mut names, &mut first);
    }
    let health = names.iter().position(|name| name == "c0_health").unwrap();
    first[health] = "0".to_string();
    let mut later = first.clone();
    later[names.iter().position(|name| name == "c0_in_die").unwrap()] = "0".to_string();

    let (names, first, later) = (names.join("\t"), first.join("\t"), later.join("\t"));
    let header = HEADER.replace("bodies 3", "bodies 2");
    let rows = vec![later.as_str(); 100].join("\n");
    fs::write(&case, format!("{header}{names}\n{first}\n{rows}\n")).unwrap();

    let free = run(&["free", path_text(&case)]);
    let table: Vec<Vec<&str>> = free.lines().map(|line| line.split('\t').collect()).collect();
    let value = |row: usize, name: &str| {
        let column = table[0].iter().position(|column| *column == name).unwrap();
        table[row][column]
    };
    assert!((1..=86).all(|row| value(row, "c0_state") == "dying" && value(row, "blast") == "0"));
    assert_eq!(
        (value(87, "c0_present"), value(87, "c0_state"), value(87, "blast")),
        ("0", "0", "1")
    );
    assert_eq!((value(86, "c1_state"), value(87, "c1_state")), ("standing", "tumbling"));
    assert_eq!(value(88, "blast"), "0");

    let (_, predicted) = free.split_once('\n').unwrap();
    fs::write(&case, format!("{header}{names}\n{first}\n{predicted}")).unwrap();
    assert_eq!(run(&["step", path_text(&case)]), free);
}
