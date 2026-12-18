//! Plays on the built page, `play/index.html`, and compares it with the `loam` command.
//!
//! The simulation is taken out of the page and run as it is there, by the interpreter in [`wasm`].
//! The page's own script is not run: these tests do by hand what it does with the simulation.

mod browser;
mod wasm;

use loam::session::Recording;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;
use wasm::Instance;

const PAGE: &str = include_str!("../../play/index.html");
const BEFORE_SIMULATION: &str = "<script type=\"text/plain\" id=\"simulation\">";

// The numbers of the keys, as in play/page.js.
const LEFT: u64 = 0;
const RIGHT: u64 = 1;
const UP: u64 = 2;
const DOWN: u64 = 3;
const ENTER: u64 = 4;
const BACK_JUMP: u64 = 5;
const SPACE: u64 = 6;

/// Where the joints of the rope begin in the list of `play/src/picture.rs`, with six characters and
/// neither a projectile nor a blast nor a grave.
const JOINTS: usize = 69;
/// Where the numbers of things (projectiles and the like), blasts and graves are, as long as all
/// of them are 0.
const PROJECTILES: usize = 66;
/// Kind, size, the place before and the place now.
const PER_THING: usize = 6;
const PER_CHARACTER: usize = 9;

struct Page {
    simulation: Instance,
    /// The names of all states the character has been in.
    states: BTreeSet<String>,
}

impl Page {
    fn open(map: u64, seed: u64) -> Page {
        let rest = PAGE.split_once(BEFORE_SIMULATION).expect("the page has a simulation").1;
        let encoded = rest.split_once('<').unwrap().0;
        let simulation = Instance::load(&decode_base64(encoded));
        let mut page = Page { simulation, states: BTreeSet::new() };
        page.simulation.call("start", &[map, seed]);
        page
    }

    fn key(&mut self, key: u64, down: bool) {
        self.simulation.call(if down { "key_down" } else { "key_up" }, &[key]);
    }

    fn advance(&mut self, frames: usize) {
        for _ in 0..frames {
            self.simulation.call("advance", &[]);
            let state = self.text("state_name");
            self.states.insert(state);
        }
    }

    fn hold(&mut self, keys: &[u64], frames: usize) {
        keys.iter().for_each(|&key| self.key(key, true));
        self.advance(frames);
        keys.iter().for_each(|&key| self.key(key, false));
    }

    fn press(&mut self, key: u64) {
        self.hold(&[key], 1);
    }

    /// Returns how many frames it took to get into the state.
    fn wait_for(&mut self, state: &str) -> usize {
        for waited in 0..200 {
            if self.text("state_name") == state {
                return waited;
            }
            self.advance(1);
        }
        panic!("no {state}, but {}", self.text("state_name"));
    }

    fn text(&mut self, function: &str) -> String {
        let start = self.simulation.call(function, &[]).unwrap() as usize;
        let length = self.simulation.call("text_length", &[]).unwrap() as usize;
        String::from_utf8(self.simulation.memory[start..start + length].to_vec()).unwrap()
    }

    /// Takes the weapon with this name in hand, as a click in the page's list of weapons does.
    fn take(&mut self, name: &str) {
        let place = self.place_of(name);
        self.simulation.call("select_weapon", &[place as u64]);
    }

    fn place_of(&mut self, name: &str) -> i32 {
        let count = self.simulation.call("weapon_count", &[]).unwrap();
        let names: Vec<String> = (0..count)
            .map(|place| {
                let start = self.simulation.call("weapon_name", &[place]).unwrap() as usize;
                let length = self.simulation.call("text_length", &[]).unwrap() as usize;
                String::from_utf8(self.simulation.memory[start..start + length].to_vec()).unwrap()
            })
            .collect();
        names.iter().position(|other| other == name).expect("the page offers it") as i32
    }

    fn picture(&mut self) -> Vec<i32> {
        let start = self.simulation.call("picture", &[]).unwrap() as usize;
        let length = self.simulation.call("picture_length", &[]).unwrap() as usize;
        let bytes = &self.simulation.memory[start..start + 4 * length];
        bytes.chunks(4).map(|number| i32::from_le_bytes(number.try_into().unwrap())).collect()
    }
}

fn decode_base64(text: &str) -> Vec<u8> {
    let (mut bytes, mut bits, mut count) = (Vec::new(), 0_u32, 0);
    for digit in text.bytes() {
        let value = match digit {
            b'A'..=b'Z' => digit - b'A',
            b'a'..=b'z' => digit - b'a' + 26,
            b'0'..=b'9' => digit - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        bits = bits << 6 | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
        }
    }
    bytes
}

/// Some of everything: walking, all jumps, aiming, shots, swinging, reeling, letting go.
fn play(page: &mut Page, variation: usize) {
    page.hold(&[RIGHT], 25 + variation);
    page.hold(&[ENTER], 1);
    page.advance(90);
    page.hold(&[BACK_JUMP], 3);
    page.hold(&[BACK_JUMP, LEFT], 2);
    page.advance(150);
    page.hold(&[UP], 20 + variation);
    page.hold(&[SPACE], 1);
    page.advance(30);
    for swing in 0..6 {
        page.hold(&[if swing % 2 == 0 { LEFT } else { RIGHT }, UP], 12);
        page.hold(&[if swing % 2 == 0 { LEFT } else { RIGHT }, DOWN], 18 + variation);
        page.hold(&[SPACE], 2);
        page.advance(8);
        page.hold(&[SPACE], 1);
        page.advance(20);
    }
}

#[test]
fn the_page_and_the_command_reach_the_same_state() {
    let mut states = BTreeSet::new();
    for map in 0..4 {
        for variation in [0, 7] {
            let mut page = Page::open(map, 3 + variation as u64);
            play(&mut page, variation);
            shoot(&mut page, variation);
            let text = page.text("recording");
            states.append(&mut page.states);

            assert_replays(&text, &format!("{map}-{variation}.txt"));
        }
    }
    for state in [
        "walking",
        "jumping",
        "landing",
        "aiming",
        "rope_shot",
        "rope",
        "rope_fall",
        "tumbling",
        "charging",
        "firing",
        "after_shot",
    ] {
        assert!(states.contains(state), "no session got to {state}");
    }
}

#[test]
fn the_page_shows_a_shot_and_its_hole() {
    let mut page = Page::open(0, 0);
    let count_land = |page: &mut Page| {
        let start = page.simulation.call("land", &[]).unwrap() as usize;
        let pixels = &page.simulation.memory[start..start + 1920 * 700];
        pixels.iter().map(|&solid| usize::from(solid)).sum::<usize>()
    };
    let whole = count_land(&mut page);
    page.take("launcher");
    page.key(SPACE, true);
    page.advance(20);
    let launcher = page.place_of("launcher");
    assert_eq!(page.picture()[1..3], [launcher, 20 * 873]);
    page.key(SPACE, false);
    page.advance(2);
    assert_eq!((page.picture()[PROJECTILES], page.picture().len()), (1, JOINTS + PER_THING));
    assert_eq!(page.picture()[PROJECTILES + 1], 0, "a shot");
    while page.picture()[PROJECTILES] == 1 {
        page.advance(1);
    }
    let blast = page.picture();
    let blasts = PROJECTILES + 1;
    assert_eq!((blast[blasts], blast[blasts + 3], blast[blasts + 4]), (1, 49, 0));
    assert_eq!(page.simulation.call("land_changes", &[]), Some(1));
    assert!(count_land(&mut page) < whole);
    page.simulation.call("restart", &[]);
    assert_eq!(count_land(&mut page), whole);
}

/// Shoots the launcher to both sides in the wind, from the ground and from the rope.
fn shoot(page: &mut Page, variation: usize) {
    page.simulation.call("set_wind", &[1872 * 3]);
    page.take("launcher");
    for direction in [RIGHT, LEFT] {
        page.hold(&[direction], 5);
        page.hold(&[UP], 15 + variation);
        page.hold(&[SPACE], 30 + 4 * variation);
        page.advance(200);
    }
    page.take("rope");
    page.hold(&[SPACE], 1);
    page.advance(25);
    page.take("launcher");
    page.hold(&[ENTER], 1);
    page.advance(60);
}

#[test]
fn a_player_that_shoots_itself_dies_and_leaves_a_grave() {
    let mut page = Page::open(1, 0);
    page.take("launcher");
    // Straight down. The hills are thick enough for three holes in the same place.
    page.hold(&[DOWN], 70);
    let player = 12;
    let mut shots = 0;
    while page.picture()[player + 7] > 0 {
        assert_eq!(page.simulation.call("may_shoot", &[]), Some(1));
        page.press(SPACE);
        page.advance(8);
        shots += 1;
        assert_eq!(page.simulation.call("may_shoot", &[]), Some(0));
        for _ in 0..1000 {
            if page.simulation.call("may_shoot", &[]) == Some(1) || page.picture()[player + 7] == 0
            {
                break;
            }
            page.advance(1);
        }
        page.hold(&[DOWN], 70);
        assert!(shots < 10);
    }
    assert!(shots >= 2);
    page.wait_for("dying");
    page.advance(85);
    assert_eq!(page.picture()[player + PER_CHARACTER - 1], 86);
    assert_eq!(page.simulation.call("is_over", &[]), Some(0));
    page.advance(200);
    let picture = page.picture();
    assert_eq!((picture[player + PER_CHARACTER - 1], picture[PROJECTILES + 2]), (-1, 1));
    assert_eq!(page.simulation.call("is_over", &[]), Some(1));
    assert_replays(&page.text("recording"), "death.txt");
}

#[test]
fn the_command_notices_another_ending() {
    let mut page = Page::open(0, 0);
    page.hold(&[RIGHT], 10);
    let text = page.text("recording").replace("10 right", "11 right");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("changed.txt");
    fs::write(&path, text).unwrap();
    let replay =
        Command::new(env!("CARGO_BIN_EXE_loam")).arg("replay").arg(&path).output().unwrap();
    assert!(!replay.status.success());
    assert!(String::from_utf8_lossy(&replay.stdout).starts_with("frame 11 "));
}

#[test]
fn the_page_shows_a_rope_shot_on_the_practice_map() {
    let mut page = Page::open(0, 0);
    // Under the beam, next to the hanging blocks.
    page.hold(&[RIGHT], 400);
    page.hold(&[UP], 60);
    let start = page.picture();
    assert_eq!(start.len(), JOINTS, "nothing hangs yet");
    page.key(SPACE, true);
    page.advance(2);
    let shot = page.picture();
    assert_eq!(shot[0], start[0] + 2);
    assert!(shot[10] < shot[8] && shot[8] < 0, "the shot goes up");
    page.wait_for("rope");
    let hanging = page.picture();
    assert_eq!(hanging.len(), JOINTS + 2, "a straight rope has only its anchor");
    assert!(hanging[JOINTS + 1] < hanging[15], "the anchor is above the character");
}

/// Saves the recording under this name and plays it again with the command, which must end like it.
fn assert_replays(text: &str, name: &str) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, text).unwrap();
    let replay =
        Command::new(env!("CARGO_BIN_EXE_loam")).arg("replay").arg(&path).output().unwrap();
    assert!(replay.status.success(), "{}", String::from_utf8_lossy(&replay.stderr));
    let printed = String::from_utf8(replay.stdout).unwrap();
    assert_eq!(printed.trim(), Recording::parse(text).unwrap().end);
    assert!(printed.starts_with("frame "));
}

#[test]
fn recordings_carry_the_length_of_the_rope() {
    let ends: BTreeSet<String> = [462, 378, 336]
        .map(|reach| {
            let mut page = Page::open(0, 0);
            page.simulation.call("set_rope_reach", &[reach]);
            // The ceiling is 400 pixels above this place.
            page.hold(&[RIGHT], 400);
            page.hold(&[UP], 60);
            page.press(SPACE);
            page.advance(25);
            assert_eq!(page.text("state_name") == "rope", reach == 462, "{reach}");
            play(&mut page, 0);
            let text = page.text("recording");
            assert!(text.contains(&format!("\nrope {reach}\n")));
            assert_replays(&text, &format!("rope-{reach}.txt"));
            Recording::parse(&text).unwrap().end
        })
        .into();
    assert!(ends.len() > 1, "the length makes no difference");
}

/// Presses Enter three times, and says whether nothing at all came of it.
fn enter_does_nothing(page: &mut Page) -> bool {
    let (state, shots) = (page.text("state_name"), page.picture()[PROJECTILES]);
    (0..3).all(|_| {
        page.press(ENTER);
        page.advance(1);
        page.text("state_name") == state && page.picture()[PROJECTILES] == shots
    })
}

#[test]
fn enter_drops_the_launcher_only_from_an_attached_rope() {
    let mut page = Page::open(0, 0);
    page.hold(&[RIGHT], 400);
    page.hold(&[UP], 60);
    page.press(SPACE);
    page.wait_for("rope");
    page.hold(&[UP], 50);
    page.take("launcher");

    page.press(SPACE);
    assert_eq!(page.text("state_name"), "rope_fall");
    assert!(enter_does_nothing(&mut page));
    page.press(SPACE);
    assert_eq!(page.text("state_name"), "rope_fall", "the shot still flies");
    page.press(ENTER);
    assert_eq!((page.text("state_name").as_str(), page.picture()[PROJECTILES]), ("rope_fall", 0));
    page.wait_for("rope");
    assert_eq!(page.picture()[PROJECTILES], 0);
    page.press(ENTER);
    assert_eq!((page.text("state_name").as_str(), page.picture()[PROJECTILES]), ("rope", 1));
}

#[test]
fn enter_is_a_jump_again_after_a_fall_from_the_rope() {
    let mut page = Page::open(0, 0);
    page.hold(&[RIGHT], 400);
    page.hold(&[UP], 60);
    page.press(SPACE);
    page.wait_for("rope");
    page.hold(&[UP], 20);
    page.take("launcher");
    page.hold(&[RIGHT], 20);
    page.press(SPACE);
    assert_eq!(page.text("state_name"), "rope_fall");

    page.states.clear();
    page.wait_for("standing");
    assert!(
        page.states.contains("sliding") || page.states.contains("tumbling"),
        "{:?}",
        page.states
    );
    assert!(!page.states.contains("rope"));
    page.press(ENTER);
    assert_eq!(page.text("state_name"), "crouch");
    page.wait_for("jumping");
    assert_eq!(page.picture()[PROJECTILES], 0, "no launcher was dropped");
}

/// Space does all the roping, whichever weapon is selected by then. Enter uses the weapon.
#[test]
fn one_key_does_all_the_roping() {
    let mut page = Page::open(0, 0);
    page.hold(&[RIGHT], 400);
    page.hold(&[UP], 60);
    page.press(SPACE);
    page.wait_for("rope");

    // High enough that the ground does not come too soon.
    page.hold(&[UP], 50);
    // Holding the key lets go and does nothing more.
    page.key(SPACE, true);
    page.advance(3);
    assert_eq!(page.text("state_name"), "rope_fall");
    assert_eq!(page.picture()[9..11], [0, 0], "no shot yet");
    page.key(SPACE, false);
    page.advance(1);
    page.press(SPACE);
    assert!(page.wait_for("rope") > 0);

    page.take("launcher");
    page.press(ENTER);
    assert_eq!(page.picture()[PROJECTILES], 1, "the launcher is dropped");
    assert_eq!(page.text("state_name"), "rope");
    page.press(SPACE);
    assert_eq!(page.text("state_name"), "rope_fall");
    page.advance(1);
    // In the air Enter does nothing, and Space shoots the rope although the launcher is selected.
    page.press(ENTER);
    assert_eq!(page.picture()[PROJECTILES], 1);
    page.press(SPACE);
    assert!(page.wait_for("rope") > 0);
    let launcher = page.place_of("launcher");
    assert_eq!(page.picture()[1], launcher, "the launcher is still selected");
}

/// Gives the last use time to settle, so that the next weapon may be taken.
fn wait_to_shoot(page: &mut Page) {
    // The shot leaves a frame after the key goes up.
    page.advance(5);
    for _ in 0..1500 {
        if page.simulation.call("may_shoot", &[]) == Some(1) {
            return;
        }
        page.advance(1);
    }
    panic!("never free to shoot again, {}", page.text("state_name"));
}

#[test]
fn a_recording_from_the_page_keeps_every_weapon_and_setting() {
    let mut page = Page::open(0, 0);
    // Away from the water at the edge of the map.
    page.hold(&[RIGHT], 300);
    page.take("bouncer");
    page.simulation.call("set_throw_settings", &[2, 1]);
    page.hold(&[UP], 10);
    page.hold(&[SPACE], 40);
    wait_to_shoot(&mut page);
    // Used twice in a row: the page has no end of shots.
    page.hold(&[SPACE], 40);
    wait_to_shoot(&mut page);

    page.take("beam");
    page.simulation.call("set_beam_shape", &[1]);
    page.advance(1);
    page.take("bomb_strike");
    page.simulation.call("set_strike_direction", &[1]);
    page.simulation.call("put_target", &[700, 300]);
    page.advance(1);
    wait_to_shoot(&mut page);

    // Last, as here the walkers come back to the player, who stands against a wall.
    page.take("herd_walker");
    page.simulation.call("set_herd_size", &[3]);
    page.hold(&[SPACE], 10);
    page.advance(100);

    let text = page.text("recording");
    for words in
        ["weapon bouncer", "throw 2 high", "herd 3", "beam 1", "strike left", "target 700 300"]
    {
        assert!(text.contains(words), "no {words} in\n{text}");
    }
    assert_replays(&text, "every-setting.txt");
}

#[test]
fn a_restart_begins_the_same_map_again() {
    let mut page = Page::open(2, 5);
    let fresh = page.text("recording");
    play(&mut page, 0);
    assert_ne!(page.text("recording"), fresh);
    page.simulation.call("restart", &[]);
    assert_eq!(page.text("recording"), fresh);
}

#[test]
fn the_script_finds_every_function_it_calls() {
    let script = PAGE.split_once("\"use strict\"").unwrap().1;
    let page = Page::open(0, 0);
    let mut calls = 0;
    for rest in script.split("simulation.").skip(1) {
        let name =
            rest.split(|letter: char| !letter.is_alphanumeric() && letter != '_').next().unwrap();
        assert!(name == "memory" || rest[name.len()..].starts_with('('), "{name}");
        assert!(page.simulation.has_export(name), "the simulation has no {name}");
        calls += 1;
    }
    assert!(calls > 10);
}

/// Nothing here runs the script, and a browser only notices a wrong name when it gets there.
#[test]
fn the_script_only_calls_functions_that_exist() {
    const OF_THE_LANGUAGE: [&str; 10] = [
        "if",
        "for",
        "while",
        "catch",
        "async",
        "function",
        "Number",
        "String",
        "atob",
        "requestAnimationFrame",
    ];
    let script = PAGE.split_once("\"use strict\"").unwrap().1.split_once("</script>").unwrap().0;
    let is_code =
        |line: &&str| !["//", "/*", "*"].iter().any(|mark| line.trim_start().starts_with(mark));
    let code: String = script.lines().filter(is_code).map(|line| format!("{line}\n")).collect();
    let mut calls = 0;
    for (place, _) in code.match_indices('(') {
        let before = &code[..place];
        let name = before
            .rsplit(|letter: char| !letter.is_alphanumeric() && letter != '_')
            .next()
            .unwrap();
        let start = &before[..before.len() - name.len()];
        if name.is_empty() || start.ends_with("new ") || start.ends_with('.') {
            continue;
        }
        let is_known = OF_THE_LANGUAGE.contains(&name)
            || code.contains(&format!("function {name}("))
            || code.contains(&format!("const {name} = ("))
            || code.contains(&format!(", {name}) {{"));
        assert!(is_known, "the script has no {name}");
        calls += 1;
    }
    assert!(calls > 50);
}

/// The built page, started as a browser starts it: with the defaults of its inputs, each map, and the
/// first frames. Here a call that comes before the game exists shows, as it does in a browser.
#[test]
fn the_built_page_starts_on_every_map_as_in_a_browser() {
    let script = browser::Script::of_page(PAGE);
    let (start, frame) = (script.calls_of("load"), script.calls_of("showFrame"));
    let maps = Page::open(0, 0).simulation.call("map_count", &[]).unwrap();
    for map in 0..maps {
        let mut page = browser::Browser::open();
        page.run(&start, map);
        for _ in 0..30 {
            page.run(&frame, map);
        }
        assert_eq!(page.call("is_over"), Some(0), "map {map}");
    }
}

/// The calls taken from the script are those that matter: no browser test could see much without them.
#[test]
fn the_browser_test_follows_the_script_into_its_own_functions() {
    let script = browser::Script::of_page(PAGE);
    let names = |function| {
        script.calls_of(function).into_iter().map(|call| call.name).collect::<Vec<String>>()
    };
    let start = names("load");
    let place = |name: &str| start.iter().position(|call| call == name).expect(name);
    assert!(place("map_width") < place("start"));
    for name in ["weapon_count", "beam_shape_count", "set_rope_reach", "set_wind", "land"] {
        place(name);
    }
    assert!(!start.contains(&"select_weapon".to_string()), "a click is not part of the start");
    let frame = names("showFrame");
    for name in ["advance", "picture", "player_only_watches", "state_name", "is_over"] {
        assert!(frame.contains(&name.to_string()), "{name}");
    }
}

#[test]
fn the_page_needs_nothing_from_outside() {
    for outside in ["http:", "https:", "src=", "href=", "import ", "{{"] {
        assert!(!PAGE.contains(outside), "{outside}");
    }
}
