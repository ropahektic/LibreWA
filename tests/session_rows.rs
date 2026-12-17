//! A practice session written down as rows, which `loam step` and `loam free` read as a case.

use loam::maps::MapKind;
use loam::session::Session;
use loam::{Controls, Fixed, Land, State, Weapon};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Table {
    names: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn parse(text: &str) -> Table {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let cells = |line: &str| line.split('\t').map(String::from).collect::<Vec<String>>();
        Table { names: cells(lines.next().unwrap()), rows: lines.map(cells).collect() }
    }

    fn column(&self, name: &str) -> Vec<&str> {
        let index = self.names.iter().position(|column| column == name).unwrap();
        self.rows.iter().map(|row| row[index].as_str()).collect()
    }
}

fn run(arguments: &[&Path]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_loam")).args(arguments).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

/// Writes a session's rows and land, has the program predict them, and returns the rows as text.
fn rows_of(session: &Session, name: &str) -> String {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&folder).unwrap();
    let [recording, land, rows] =
        ["session.txt", "start.pbm", "rows.tsv"].map(|file| folder.join(file));
    fs::write(&recording, session.recording()).unwrap();
    let option = Path::new;
    let printed =
        run(&[option("replay"), &recording, option("--land"), &land, option("--rows"), &rows]);
    assert!(printed.starts_with(&session.summary()));

    let text = fs::read_to_string(&rows).unwrap();
    let header: String = text.split_inclusive('\n').filter(|line| line.starts_with('#')).collect();
    assert!(printed.ends_with(&header) && header.starts_with("# land start.pbm\n"));
    let recorded = Table::parse(&text);
    assert_eq!(recorded.rows.len() as i32, session.world().frame + 1);
    for mode in ["free", "step"] {
        let predicted = Table::parse(&run(&[option(mode), &rows]));
        assert!(predicted.names == recorded.names);
        for (index, (row, expected)) in predicted.rows.iter().zip(&recorded.rows[1..]).enumerate() {
            for (column, name) in recorded.names.iter().enumerate() {
                assert_eq!(row[column], expected[column], "{mode}, frame {}, {name}", index + 1);
            }
        }
        assert_eq!(predicted.rows.len() + 1, recorded.rows.len());
    }
    text
}

fn play(session: Session, controls: Controls, frames: usize) -> Session {
    (0..frames).fold(session, |session, _| session.advance(controls))
}

#[test]
fn a_player_that_dies_comes_back_row_by_row() {
    let nothing = Controls::default();
    let mut session = Session::begin(MapKind::Hills, 0);
    session.select_weapon(Weapon::Launcher);
    // Straight down, until the player has no health left.
    let mut session = play(session, Controls { down: true, ..nothing }, 70);
    while !session.is_over() {
        session = play(session, Controls { fire: true, ..nothing }, 1);
        session = play(session, nothing, 8);
        session = play(session, Controls { fire_release: true, ..nothing }, 1);
        while !session.may_shoot() && !session.is_over() {
            session = play(session, nothing, 1);
        }
        assert!(session.world().frame < 5000);
    }
    let table = Table::parse(&rows_of(&session, "death_rows"));
    let deaths: Vec<usize> =
        (0..table.rows.len()).filter(|&row| table.column("c0_in_die")[row] == "1").collect();
    let states = table.column("c0_state");
    assert_eq!(deaths.len(), 1);
    assert_ne!(states[deaths[0]], "dying");
    assert!(states[deaths[0] + 1..=deaths[0] + 86].iter().all(|state| *state == "dying"));
    assert_eq!(table.column("c0_present")[deaths[0] + 87], "0");

    // The grave is there from the same row on, and has come to rest at the end.
    let (heights, speeds) = (table.column("g0_y"), table.column("g0_vy"));
    assert_eq!((heights[deaths[0] + 86], speeds[deaths[0] + 86]), ("0", "0"));
    assert_eq!(heights[deaths[0] + 87], table.column("c0_y")[deaths[0] + 86]);
    assert_eq!(speeds[deaths[0] + 87], "-131072");
    assert_eq!(*speeds.last().unwrap(), "0");
    assert!(!table.names.contains(&"g1_x".to_string()));

    // Off from the row on which the projectile is first seen.
    let shot = table.column("p_on").iter().position(|on| *on == "1").unwrap();
    assert_eq!(table.column("c0_weapons_on")[shot - 1..=shot], ["1", "0"]);
}

#[test]
fn a_player_that_drowns_comes_back_row_by_row() {
    let left = Controls { left: true, ..Controls::default() };
    let mut session = Session::begin(MapKind::Hills, 0);
    while !session.is_over() {
        session = play(session, left, 1);
        assert!(session.world().frame < 5000);
    }
    let text = rows_of(&session, "water_rows");
    assert!(text.contains("\n# c0_water_damping 52428\n# c0_team 1\n"));
    let table = Table::parse(&text);
    let states = table.column("c0_state");
    let drowning = states.iter().filter(|state| **state == "drowning").count();
    assert!(drowning > 50, "{drowning}");
    let last = states.iter().rposition(|state| *state == "drowning").unwrap();
    assert_eq!(table.column("c0_present")[last..=last + 1], ["1", "0"]);
    assert!(table.column("blast").iter().all(|blast| *blast == "0"));
}

#[test]
fn roping_comes_back_row_by_row() {
    let nothing = Controls::default();
    let fire = Controls { fire: true, ..nothing };
    let mut session = Session::begin(MapKind::Caves, 3);
    session.set_wind(Fixed::from_units(1872));
    let session = play(session, Controls { right: true, jumps: 2, ..nothing }, 5);
    let session = play(play(session, nothing, 60), fire, 1);
    let session = play(session, Controls { up: true, left: true, ..nothing }, 80);
    let text = rows_of(&session, "rope_rows");
    assert!(text.contains("\n# wind 1872\n") && !text.contains("\twind\t"));
    assert!(Table::parse(&text).column("c0_rope_on").contains(&"1"));
}

#[test]
fn roping_goes_on_after_a_shot_from_the_rope() {
    let nothing = Controls::default();
    let fire = Controls { fire: true, ..nothing };
    let state = |session: &Session| session.character().state;
    let mut session = Session::begin(MapKind::Caves, 3);
    session = play(session, Controls { right: true, jumps: 2, ..nothing }, 5);
    session = play(play(session, nothing, 60), fire, 1);
    while state(&session) != State::Rope {
        session = play(session, nothing, 1);
        assert!(session.world().frame < 500);
    }
    session.select_weapon(Weapon::Launcher);
    session = play(session, Controls { up: true, left: true, ..nothing }, 10);
    session = play(session, fire, 1);
    assert!(!session.may_shoot());
    session = play(session, Controls { jumps: 1, ..nothing }, 1);
    assert_eq!(state(&session), State::RopeFall);
    session = play(session, fire, 1);
    assert!(session.character().rope.shot_flying || state(&session) == State::Rope);
    assert_eq!(session.weapon(), Weapon::Launcher);

    let table = Table::parse(&rows_of(&play(session, nothing, 40), "rope_shot_rows"));
    let shot = table.column("p_on").iter().position(|on| *on == "1").unwrap();
    assert_eq!(table.column("c0_weapons_on")[shot - 1..=shot + 1], ["1", "0", "0"]);
    assert_eq!(table.column("c0_state")[shot..=shot + 1], ["rope", "rope_fall"]);
    assert_ne!(table.column("c0_power")[shot], "0");
}

#[test]
fn the_land_after_a_session_has_its_holes() {
    let nothing = Controls::default();
    let mut session = Session::begin(MapKind::Practice, 0);
    session.select_weapon(Weapon::Launcher);
    let session = play(session, Controls { down: true, ..nothing }, 5);
    let session = play(session, Controls { fire: true, fire_release: true, ..nothing }, 1);
    let session = play(session, nothing, 100);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("land_after");
    fs::create_dir_all(&folder).unwrap();
    let [recording, before, after] =
        ["session.txt", "start.pbm", "end.pbm"].map(|file| folder.join(file));
    fs::write(&recording, session.recording()).unwrap();
    let option = Path::new;
    run(&[option("replay"), &recording, option("--land"), &before]);
    let printed = run(&[option("replay"), &recording, option("--land-after"), &after]);
    assert_eq!(printed.trim_end(), session.summary());

    // The images differ in the pixels that the session has lost, and in nothing else.
    let solid = |land: &Land| land.window_pixels().iter().filter(|&&solid| solid).count() as u32;
    let start = Session::begin(MapKind::Practice, 0);
    let lost = solid(&start.world().land) - solid(&session.world().land);
    let (before, after) = (fs::read(before).unwrap(), fs::read(after).unwrap());
    assert_eq!(before.len(), after.len());
    let changed = before.iter().zip(&after).map(|(old, new)| (old ^ new).count_ones()).sum::<u32>();
    assert!(lost > 0);
    assert_eq!(changed, lost);
}

#[test]
fn weapon_selects_come_back_row_by_row() {
    let nothing = Controls::default();
    let mut session = play(Session::begin(MapKind::Practice, 0), nothing, 5);
    session.select_weapon(Weapon::Launcher);
    let mut session = play(session, Controls { down: true, ..nothing }, 10);
    // Two changes between two frames that come to nothing.
    session.select_weapon(Weapon::Rope);
    session.select_weapon(Weapon::Launcher);
    let mut session = play(session, nothing, 5);
    session.select_weapon(Weapon::Rope);
    let mut session = play(session, nothing, 5);
    session = play(session, Controls { jumps: 1, ..nothing }, 1);
    session.select_weapon(Weapon::Launcher);
    let session = play(session, nothing, 60);

    let table = Table::parse(&rows_of(&session, "select_rows"));
    let selects = table.column("c0_in_select");
    let rows: Vec<usize> = (0..selects.len()).filter(|&row| selects[row] == "1").collect();
    assert_eq!(rows, [5, 20, 26]);
    let around = |name: &str, row: usize| table.column(name)[row..=row + 1].to_vec();
    assert_eq!(around("c0_weapon", 5), ["rope", "launcher"]);
    assert_eq!(around("c0_state", 5), ["standing", "aiming"]);
    // Ten notches below level, and back up to the floor of the rope's aim.
    assert_eq!(around("c0_aim", 20), ["27648", "32768"]);
    assert_eq!(around("c0_idle_count", 20)[1], "1");
    assert_eq!(around("c0_state", 26), ["crouch", "crouch"]);
}

#[test]
fn a_wind_that_changes_during_a_shot_has_its_own_column() {
    let nothing = Controls::default();
    let fire = Controls { fire: true, ..nothing };
    let mut session = Session::begin(MapKind::Practice, 0);
    session.set_wind(Fixed::from_units(1872));
    session.select_weapon(Weapon::Launcher);
    let mut session = play(play(session, fire, 1), nothing, 25);
    session = play(session, Controls { fire_release: true, ..nothing }, 1);
    session = play(session, nothing, 5);
    assert!(session.world().projectiles().next().is_some());
    session.set_wind(Fixed::from_units(-3744));
    let session = play(session, nothing, 300);
    let text = rows_of(&session, "wind_rows");
    assert!(text.contains("\n# wind 1872\n"));
    let table = Table::parse(&text);
    let winds = table.column("wind");
    assert_eq!((winds[0], winds[winds.len() - 1]), ("1872", "-3744"));
    let speeds = table.column("p_vx");
    let change = winds.iter().position(|wind| *wind == "-3744").unwrap();
    assert_ne!(speeds[change], "0");
}
