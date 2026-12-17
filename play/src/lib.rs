//! What the playable page calls. JavaScript can only pass numbers, so text and pictures are left in
//! memory for it to read: such a function returns where they begin, and `text_length` or
//! `picture_length` how long they are.
//!
//! No rule of the game is here. The game is the `loam` library, the same one that runs the cases.

mod keyboard;
mod picture;

use keyboard::{Key, Keyboard, Player};
use loam::maps::{MapKind, MAP_HEIGHT, MAP_WIDTH};
use loam::session::Session;
use loam::{Bodies, Fixed, State, Weapon};
use picture::OldBlast;
use std::cell::RefCell;

/// How many frames a blast is shown.
const BLAST_FRAMES: i32 = 20;

/// A session with its player, and what the page needs to show it well.
struct Game {
    session: Session,
    /// Everything that moves as it was one frame ago, to draw what lies in between.
    before: Bodies,
    recent_blasts: Vec<OldBlast>,
    /// How many blasts have dug into the land.
    land_changes: u32,
    keyboard: Keyboard,
}

impl Game {
    fn of(session: Session) -> Game {
        Game {
            before: session.world().bodies.clone(),
            session,
            recent_blasts: Vec::new(),
            land_changes: 0,
            keyboard: Keyboard::default(),
        }
    }

    fn advance(mut self) -> Game {
        if self.session.is_over() {
            self.before = self.session.world().bodies.clone();
            return self;
        }
        let player = Player::from(self.session.character());
        let controls = self.keyboard.next_controls(player);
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
    change_game(|game| Game::of(game.session.restarted()));
}

/// Starts the same map again with a rope that gets this many pixels long.
#[no_mangle]
pub extern "C" fn set_rope_reach(pixels: i32) {
    change_game(|game| Game::of(game.session.with_rope_reach(Fixed::from_pixels(pixels))));
}

/// Takes the other weapon in hand, if the player is free to.
#[no_mangle]
pub extern "C" fn switch_weapon() {
    change_game(|mut game| {
        game.session.select_weapon(match game.session.weapon() {
            Weapon::Rope => Weapon::Launcher,
            _ => Weapon::Rope,
        });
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
    let numbers =
        look_at_game(|game| picture::numbers(&game.before, &game.session, &game.recent_blasts));
    PICTURE.with_borrow_mut(|left| {
        *left = numbers;
        left.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn picture_length() -> usize {
    PICTURE.with_borrow(Vec::len)
}
