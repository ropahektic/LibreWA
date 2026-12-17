//! Sessions as text: the start, what the player did, and how it ended.
//!
//! ```text
//! loam recording 15
//! map ledges 7
//! land 52d8d1a4ac1d3f0e
//! start 13107200 36700160 right
//! rope 462
//! 24 -
//! 1 right jump
//! 60 right
//! weapon launcher
//! wind -3744
//! 1 fire
//! 30 up
//! 1 release
//! end frame 117 x 14222822 y 36700160 vx 0 vy 0 state firing check 1b873593cc9e2d51
//! ```
//!
//! A line that begins with a number says for how many frames these keys were held. `jump`,
//! `back_jump` and `fire` are presses; a press that comes twice in a frame is written twice.
//! `release` is the end of `fire`. A `weapon` or `wind` stays until the next one.
//! `rope` is the longest rope in pixels. A change to what a session does needs a new version
//! number, as older recordings would not end the same.

use super::checksum::check_land;
use super::{Session, Unwatched, Watcher};
use crate::character::Facing;
use crate::controls::{Controls, Weapon};
use crate::fixed::Fixed;
use crate::maps::{Map, MapKind};
use crate::vector::Vector;

const FIRST_LINE: &str = "loam recording 15";
const NO_KEYS: &str = "-";

/// What a session starts from. The map is drawn anew from its kind and seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start {
    pub map: MapKind,
    pub seed: u32,
    /// Tells whether the map is still drawn as it was when the recording was made.
    pub land_check: u64,
    pub position: Vector,
    pub facing: Facing,
    /// How long shots and ropes can get.
    pub rope_reach: Fixed,
}

/// One line of what the player did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Weapon(Weapon),
    Wind(Fixed),
    /// Frames in a row with the same controls.
    Stretch {
        frames: u32,
        controls: Controls,
    },
}

/// A recording read back from its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    start: Start,
    events: Vec<Event>,
    /// The [`Session::summary`] at the end.
    pub end: String,
}

impl Recording {
    pub fn parse(text: &str) -> Result<Recording, String> {
        let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
        let first = lines.next().unwrap_or_default();
        if first != FIRST_LINE {
            return Err(format!(
                "this game plays recordings that begin with {FIRST_LINE:?}, not {first:?}"
            ));
        }
        let mut setting = |name: &str| {
            let line = lines.next().unwrap_or_default();
            let values = line.strip_prefix(name).filter(|rest| rest.starts_with(' '));
            values.map(str::trim).ok_or_else(|| format!("expected {name:?}, not {line:?}"))
        };
        let (map, seed) = parse_map(setting("map")?)?;
        let land_check = setting("land")?;
        let land_check = u64::from_str_radix(land_check, 16)
            .map_err(|_| format!("{land_check:?} is not the check of a map"))?;
        let (position, facing) = parse_place(setting("start")?)?;
        let rope_reach = parse_rope(setting("rope")?)?;

        let mut events = Vec::new();
        for line in lines {
            if let Some(end) = line.strip_prefix("end ") {
                let start = Start { map, seed, land_check, position, facing, rope_reach };
                return Ok(Recording { start, events, end: end.to_string() });
            }
            events.push(parse_event(line)?);
        }
        Err("the recording has no end".into())
    }

    /// The session before anything was done in it.
    pub fn begin(&self) -> Result<Session, String> {
        let map = Map::draw(self.start.map, self.start.seed);
        if check_land(&map.land) != self.start.land_check {
            return Err("this map is drawn differently now; the recording does not fit it".into());
        }
        Ok(Session::on_map(self.start, map))
    }

    /// Plays everything again, and returns the session as it is then.
    pub fn replay(&self) -> Result<Session, String> {
        self.replay_watched(&mut Unwatched)
    }

    pub fn replay_watched(&self, watcher: &mut impl Watcher) -> Result<Session, String> {
        let mut session = self.begin()?;
        for event in &self.events {
            match *event {
                Event::Weapon(weapon) => session.select_weapon(weapon),
                Event::Wind(wind) => session.set_wind(wind),
                Event::Stretch { frames, controls } => {
                    for _ in 0..frames {
                        session = session.advance_watched(controls, watcher);
                    }
                }
            }
        }
        Ok(session)
    }
}

/// The text of a recording, which [`Recording::parse`] reads back.
pub(super) fn write(start: &Start, events: &[Event], end: &str) -> String {
    let Start { map, seed, land_check, position, facing, rope_reach } = start;
    let facing = match facing {
        Facing::Left => "left",
        Facing::Right => "right",
    };
    let mut lines = vec![
        FIRST_LINE.to_string(),
        format!("map {} {seed}", map.name()),
        format!("land {land_check:016x}"),
        format!("start {} {} {facing}", position.x.units(), position.y.units()),
        format!("rope {}", rope_reach.pixel()),
    ];
    lines.extend(events.iter().map(write_event));
    lines.push(format!("end {end}"));
    lines.join("\n") + "\n"
}

/// The weapons a session has, with their names in recordings.
const WEAPONS: [(Weapon, &str); 2] = [(Weapon::Rope, "rope"), (Weapon::Launcher, "launcher")];

fn write_event(event: &Event) -> String {
    match event {
        Event::Weapon(weapon) => {
            let found = WEAPONS.iter().find(|(known, _)| known == weapon);
            format!("weapon {}", found.map_or("none", |(_, name)| name))
        }
        Event::Wind(wind) => format!("wind {}", wind.units()),
        Event::Stretch { frames, controls } => {
            format!("{frames} {}", words_for(controls).join(" "))
        }
    }
}

/// The reverse of [`write_event`].
fn parse_event(line: &str) -> Result<Event, String> {
    if let Some(wanted) = line.strip_prefix("weapon ") {
        let found = WEAPONS.iter().find(|(_, name)| *name == wanted);
        return found
            .map(|(weapon, _)| Event::Weapon(*weapon))
            .ok_or_else(|| format!("unknown weapon {wanted:?}"));
    }
    if let Some(wind) = line.strip_prefix("wind ") {
        let units = wind.parse().map_err(|_| format!("{wind:?} is not a wind"))?;
        return Ok(Event::Wind(Fixed::from_units(units)));
    }
    parse_stretch(line)
}

fn parse_map(text: &str) -> Result<(MapKind, u32), String> {
    let parsed = text
        .split_once(' ')
        .and_then(|(name, seed)| Some((MapKind::named(name)?, seed.parse().ok()?)));
    parsed.ok_or_else(|| format!("{text:?} is not a map and a seed"))
}

fn parse_place(text: &str) -> Result<(Vector, Facing), String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let place = || {
        let [x, y, facing] = words[..] else {
            return None;
        };
        let facing = match facing {
            "left" => Facing::Left,
            "right" => Facing::Right,
            _ => return None,
        };
        let coordinate = |word: &str| word.parse().ok().map(Fixed::from_units);
        Some((Vector::new(coordinate(x)?, coordinate(y)?), facing))
    };
    place().ok_or_else(|| format!("{text:?} is not a place and a direction"))
}

fn parse_rope(text: &str) -> Result<Fixed, String> {
    let pixels = text.parse().ok().filter(|pixels| (1..=10_000).contains(pixels));
    pixels.map(Fixed::from_pixels).ok_or_else(|| format!("{text:?} is not the length of a rope"))
}

fn parse_stretch(line: &str) -> Result<Event, String> {
    let mut words = line.split_whitespace();
    let frames = words.next().and_then(|word| word.parse().ok());
    let frames =
        frames.ok_or_else(|| format!("{line:?} does not begin with a number of frames"))?;
    let mut controls = Controls::default();
    for word in words {
        match word {
            NO_KEYS => {}
            "left" => controls.left = true,
            "right" => controls.right = true,
            "up" => controls.up = true,
            "down" => controls.down = true,
            "face_left" => controls.face_left = true,
            "face_right" => controls.face_right = true,
            "no_turn" => controls.no_turn = true,
            "fire" => controls.fire = true,
            "release" => controls.fire_release = true,
            "jump" => controls.jumps += 1,
            "back_jump" => controls.back_jumps += 1,
            _ => return Err(format!("unknown key {word:?}")),
        }
    }
    Ok(Event::Stretch { frames, controls })
}

/// The reverse of [`parse_stretch`].
fn words_for(controls: &Controls) -> Vec<&'static str> {
    let flags = [
        (controls.left, "left"),
        (controls.right, "right"),
        (controls.up, "up"),
        (controls.down, "down"),
        (controls.face_left, "face_left"),
        (controls.face_right, "face_right"),
        (controls.no_turn, "no_turn"),
        (controls.fire, "fire"),
        (controls.fire_release, "release"),
    ];
    let mut words: Vec<&str> =
        flags.iter().filter(|(held, _)| *held).map(|(_, word)| *word).collect();
    words.extend((0..controls.jumps).map(|_| "jump"));
    words.extend((0..controls.back_jumps).map(|_| "back_jump"));
    if words.is_empty() {
        words.push(NO_KEYS);
    }
    words
}
