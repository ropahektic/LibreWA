//! What the playable page calls. JavaScript can only pass numbers, so text and pictures are left in
//! memory for it to read: such a function returns where they begin, and `text_length` or
//! `picture_length` how long they are.
//!
//! No rule of the game is here. The game is the `loam` library, the same one that runs the cases.

mod keyboard;
mod picture;

use keyboard::{Key, Keyboard, Player};
use loam::maps::{MapKind, MAP_HEIGHT, MAP_WIDTH};
use loam::session::arsenal::{self, Proof};
use loam::session::Session;
use loam::{Bodies, Controls, Facing, Fixed, State, ThrowSettings, Vector, Weapon};
use picture::{OldBlast, Thing};
use std::cell::RefCell;

/// How many frames a blast is shown.
const BLAST_FRAMES: i32 = 20;

/// A session with its player, and what the page needs to show it well.
struct Game {
    session: Session,
    /// Everything that moves as it was one frame ago, to draw what lies in between.
    before: Bodies,
    things_before: Vec<Thing>,
    recent_blasts: Vec<OldBlast>,
    /// How many blasts have dug into the land.
    land_changes: u32,
    keyboard: Keyboard,
    /// What the player has set on the page for the next frame: a target, a beam's shape, a herd's size.
    settings: Controls,
    /// The way the next strike flies.
    strike_direction: Facing,
}

impl Game {
    fn of(session: Session) -> Game {
        Game {
            before: session.world().bodies.clone(),
            things_before: Vec::new(),
            session,
            recent_blasts: Vec::new(),
            land_changes: 0,
            keyboard: Keyboard::default(),
            settings: Controls::NONE,
            strike_direction: Facing::Right,
        }
    }

    /// A game on the same page goes on with what was set there.
    fn again(session: Session, old: &Game) -> Game {
        Game { strike_direction: old.strike_direction, ..Game::of(session) }
    }

    fn advance(mut self) -> Game {
        let player = self.session.character();
        self.things_before = picture::things(self.session.world(), player);
        if self.session.is_over() {
            self.before = self.session.world().bodies.clone();
            return self;
        }
        let keys = self.keyboard.next_controls(Player::from(player));
        let settings = std::mem::replace(&mut self.settings, Controls::NONE);
        let controls = Controls {
            target: settings.target,
            strike_direction: settings.strike_direction,
            beam_picture: settings.beam_picture,
            herd_size: settings.herd_size,
            ..keys
        };
        let before = self.session.world().bodies.clone();
        let session = self.session.advance(controls);

        let blasts = &session.world().blasts;
        self.land_changes += blasts.len() as u32;
        self.recent_blasts.iter_mut().for_each(|old| old.age += 1);
        self.recent_blasts.retain(|old| old.age < BLAST_FRAMES);
        self.recent_blasts.extend(blasts.iter().map(|&blast| OldBlast { blast, age: 0 }));
        Game { before, session, ..self }
    }
}

thread_local! {
    static GAME: RefCell<Option<Game>> = const { RefCell::new(None) };
    static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
    static PICTURE: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
}

const NOT_STARTED: &str = "the page starts a game before it does anything else";

fn change_game(change: impl FnOnce(Game) -> Game) {
    GAME.with_borrow_mut(|game| *game = Some(change(game.take().expect(NOT_STARTED))));
}

fn look_at_game<T>(look: impl FnOnce(&Game) -> T) -> T {
    GAME.with_borrow(|game| look(game.as_ref().expect(NOT_STARTED)))
}

fn leave_text(text: String) -> *const u8 {
    TEXT.with_borrow_mut(|left| {
        *left = text;
        left.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn text_length() -> usize {
    TEXT.with_borrow(String::len)
}

#[no_mangle]
pub extern "C" fn map_count() -> usize {
    MapKind::ALL.len()
}

#[no_mangle]
pub extern "C" fn map_name(map: usize) -> *const u8 {
    leave_text(MapKind::ALL[map].name().to_string())
}

#[no_mangle]
pub extern "C" fn map_width() -> i32 {
    MAP_WIDTH
}

#[no_mangle]
pub extern "C" fn map_height() -> i32 {
    MAP_HEIGHT
}

#[no_mangle]
pub extern "C" fn start(map: usize, seed: u32) {
    let game = Game::of(Session::begin(MapKind::ALL[map], seed));
    GAME.with_borrow_mut(|current| *current = Some(game));
}

#[no_mangle]
pub extern "C" fn restart() {
    change_game(|game| Game::again(game.session.clone().restarted(), &game));
}

/// Starts the same map again with a rope that gets this many pixels long.
#[no_mangle]
pub extern "C" fn set_rope_reach(pixels: i32) {
    change_game(|game| {
        Game::again(game.session.clone().with_rope_reach(Fixed::from_pixels(pixels)), &game)
    });
}

// ---- Weapons ----

#[no_mangle]
pub extern "C" fn weapon_count() -> usize {
    arsenal::arsenal().len()
}

#[no_mangle]
pub extern "C" fn weapon_name(place: usize) -> *const u8 {
    leave_text(arsenal::arsenal()[place].name.to_string())
}

/// Whether the cases of this weapon are all exact.
#[no_mangle]
pub extern "C" fn weapon_is_proven(place: usize) -> bool {
    arsenal::arsenal()[place].proof == Proof::Proven
}

/// What the player sets for it, one bit each: 1 the fuse, 2 the bounce, 4 a target point, 8 the
/// direction of a strike, 16 the shape of a beam, 32 the size of a herd.
#[no_mangle]
pub extern "C" fn weapon_needs(place: usize) -> u32 {
    let needs = arsenal::needs(arsenal::arsenal()[place].weapon);
    let bits = [
        needs.fuse,
        needs.bounce,
        needs.target,
        needs.strike_direction,
        needs.beam_shape,
        needs.herd_size,
    ];
    bits.iter().enumerate().map(|(bit, &is_needed)| u32::from(is_needed) << bit).sum()
}

/// Takes the weapon at this place of the arsenal in hand, if the player is free to.
#[no_mangle]
pub extern "C" fn select_weapon(place: usize) {
    change_game(|mut game| {
        if let Some(armament) = arsenal::arsenal().get(place) {
            game.session.select_weapon(armament.weapon);
        }
        game
    });
}

/// The weapon after the one in hand (or before it, for a negative step).
#[no_mangle]
pub extern "C" fn next_weapon(step: i32) {
    change_game(|mut game| {
        let all = arsenal::arsenal();
        let now = all.iter().position(|armament| armament.weapon == game.session.weapon());
        let next = (now.unwrap_or(0) as i32 + step).rem_euclid(all.len() as i32);
        game.session.select_weapon(all[next as usize].weapon);
        game
    });
}

/// The fuse in seconds, and whether what bounces bounces high.
#[no_mangle]
pub extern "C" fn set_throw_settings(fuse_seconds: i32, bounces_high: bool) {
    change_game(|mut game| {
        game.session.set_throw_settings(ThrowSettings { fuse_seconds, bounces_high });
        game
    });
}

/// Puts a point down on the map, in whole pixels. With a strike in hand that is the use.
#[no_mangle]
pub extern "C" fn put_target(column: i32, row: i32) {
    change_game(|mut game| {
        game.settings.target = Some(Vector::ZERO.offset_pixels(column, row));
        if matches!(game.session.weapon(), Weapon::Strike(_)) {
            game.settings.strike_direction = Some(game.strike_direction);
        }
        game
    });
}

#[no_mangle]
pub extern "C" fn set_strike_direction(to_the_left: bool) {
    change_game(|mut game| {
        game.strike_direction = if to_the_left { Facing::Left } else { Facing::Right };
        game
    });
}

/// How many shapes of beams there are to choose from. The page asks before it starts a game, to fill its
/// list, so this must not need one.
#[no_mangle]
pub extern "C" fn beam_shape_count() -> usize {
    loam::session::BEAM_COUNT
}

#[no_mangle]
pub extern "C" fn set_beam_shape(shape: usize) {
    change_game(|mut game| {
        game.settings.beam_picture = Some(shape);
        game
    });
}

#[no_mangle]
pub extern "C" fn set_herd_size(size: i32) {
    change_game(|mut game| {
        game.settings.herd_size = Some(size);
        game
    });
}

/// Sideways speed per frame, in 1/65536 pixel.
#[no_mangle]
pub extern "C" fn set_wind(units: i32) {
    change_game(|mut game| {
        game.session.set_wind(Fixed::from_units(units));
        game
    });
}

/// Grows whenever the land has got another hole.
#[no_mangle]
pub extern "C" fn land_changes() -> u32 {
    look_at_game(|game| game.land_changes)
}

/// One byte per pixel of the map, row by row: 1 is solid.
#[no_mangle]
pub extern "C" fn land() -> *const bool {
    look_at_game(|game| game.session.world().land.window_pixels().as_ptr())
}

#[no_mangle]
pub extern "C" fn key_down(key: u32) {
    change_keyboard(key, Keyboard::press);
}

#[no_mangle]
pub extern "C" fn key_up(key: u32) {
    change_keyboard(key, Keyboard::release);
}

fn change_keyboard(key: u32, change: impl FnOnce(&mut Keyboard, Key)) {
    change_game(|mut game| {
        if let Some(key) = Key::numbered(key) {
            change(&mut game.keyboard, key);
        }
        game
    });
}

#[no_mangle]
pub extern "C" fn release_keys() {
    change_game(|mut game| {
        game.keyboard.release_all();
        game
    });
}

/// Goes one frame on, which is a fiftieth of a second.
#[no_mangle]
pub extern "C" fn advance() {
    change_game(Game::advance);
}

#[no_mangle]
pub extern "C" fn is_over() -> bool {
    look_at_game(|game| game.session.is_over())
}

#[no_mangle]
pub extern "C" fn may_shoot() -> bool {
    look_at_game(|game| game.session.may_shoot())
}

#[no_mangle]
pub extern "C" fn state_name() -> *const u8 {
    leave_text(look_at_game(|game| game.session.character().state.name().to_string()))
}

/// The player does nothing right now, so the camera can show something else.
#[no_mangle]
pub extern "C" fn player_only_watches() -> bool {
    use State::*;
    look_at_game(|game| {
        matches!(game.session.character().state, AfterShot | ShotDone | Standing | Aiming)
    })
}

/// The session as text that `loam replay` understands.
#[no_mangle]
pub extern "C" fn recording() -> *const u8 {
    leave_text(look_at_game(|game| game.session.recording()))
}

/// What there is to draw, as listed in [`picture::numbers`].
#[no_mangle]
pub extern "C" fn picture() -> *const i32 {
    let numbers = look_at_game(|game| {
        picture::numbers(&game.before, &game.things_before, &game.session, &game.recent_blasts)
    });
    PICTURE.with_borrow_mut(|left| {
        *left = numbers;
        left.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn picture_length() -> usize {
    PICTURE.with_borrow(Vec::len)
}
