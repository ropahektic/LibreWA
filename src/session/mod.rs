//! One player at practice on a test map, with targets to shoot at.
//!
//! [`recording`] writes down what the player did, so that the session can be played again.

pub mod arsenal;
mod checksum;
mod recording;
mod shapes;

pub use recording::Recording;
pub use shapes::BEAM_COUNT;

use crate::character::{Character, Facing};
use crate::controls::{Controls, Orders, Selection, Situation, Weapon};
use crate::fixed::Fixed;
use crate::looks::Looks;
use crate::maps::{Map, MapKind, MAP_HEIGHT, MAP_WIDTH};
use crate::rules::{RopeRules, Rules};
use crate::vector::Vector;
use crate::weapon_record::ThrowSettings;
use crate::world::World;
use checksum::{check_land, check_world};
use recording::{Event, Start};

/// How far below the map a falling character is lost.
const DEPTH_OF_WATER: i32 = 200;

/// Somebody who looks on while a session is played, without any effect on it.
pub trait Watcher {
    /// A frame is about to begin, with these orders by number of character.
    fn frame_begins(&mut self, world: &World, orders: &[Orders]);
    /// Everything has moved, and nobody has obeyed any orders yet.
    fn bodies_moved(&mut self, world: &World);
}

struct Unwatched;

impl Watcher for Unwatched {
    fn frame_begins(&mut self, _: &World, _: &[Orders]) {}
    fn bodies_moved(&mut self, _: &World) {}
}

/// A player that always has the turn, and targets that only stand there until something hits them.
/// After a shot, the next one has to wait until everything has settled and whoever is out of health
/// has died.
#[derive(Clone, Debug)]
pub struct Session {
    start: Start,
    events: Vec<Event>,
    weapon: Weapon,
    /// The weapon that the player takes in hand in the next frame.
    selected: Option<Weapon>,
    /// The player has shot, and what came of it is not over yet.
    has_shot: bool,
    world: World,
}

impl Session {
    pub fn begin(map: MapKind, seed: u32) -> Session {
        let drawn = Map::draw(map, seed);
        let start = Start {
            map,
            seed,
            land_check: check_land(&drawn.land),
            position: drawn.start,
            facing: Facing::Right,
            rope_reach: RopeRules::default().reach,
        };
        Session::on_map(start, drawn)
    }

    fn on_map(start: Start, map: Map) -> Session {
        let rules = Rules {
            water_row: MAP_HEIGHT,
            kill_row: MAP_HEIGHT + DEPTH_OF_WATER,
            map_left: Fixed::ZERO,
            map_right: Fixed::from_pixels(MAP_WIDTH),
            rope: RopeRules { reach: start.rope_reach, ..RopeRules::default() },
            beam_pictures: shapes::beam_pictures(),
            cut_pictures: shapes::cut_pictures(),
            ..Rules::default()
        };
        let mut characters = vec![Character::standing_at(start.position, start.facing)];
        characters
            .extend(map.targets.iter().map(|&place| Character::standing_at(place, Facing::Left)));
        // In a game everybody idles and is heard, which draws random numbers.
        for character in &mut characters {
            character.looks = Some(Looks::standing(character.standing_look()));
        }
        let world = World::new(rules, map.land, characters);
        Session {
            start,
            events: Vec::new(),
            weapon: Weapon::Rope,
            selected: None,
            has_shot: false,
            world,
        }
    }

    /// The same map from the start, with the weapon and the wind as they are now.
    pub fn restarted(self) -> Session {
        let mut fresh = Session::on_map(self.start, Map::draw(self.start.map, self.start.seed));
        fresh.select_weapon(self.weapon());
        fresh.set_wind(self.wind());
        fresh.set_throw_settings(self.throw_settings());
        fresh
    }

    /// A restart with a rope of another length.
    pub fn with_rope_reach(mut self, reach: Fixed) -> Session {
        self.start.rope_reach = reach;
        self.restarted()
    }

    /// The weapon of the next frame.
    pub fn weapon(&self) -> Weapon {
        self.selected.unwrap_or(self.weapon)
    }

    /// Takes another weapon in hand, unless the player is busy with the one it has.
    pub fn select_weapon(&mut self, weapon: Weapon) {
        if weapon != self.weapon() && !self.character().weapon_in_use {
            self.selected = Some(weapon).filter(|&weapon| weapon != self.weapon);
            self.events.push(Event::Weapon(weapon));
        }
    }

    pub fn throw_settings(&self) -> ThrowSettings {
        self.character().throw_settings
    }

    /// The fuse and the bounce for what the player throws from now on.
    pub fn set_throw_settings(&mut self, settings: ThrowSettings) {
        if settings != self.throw_settings() && self.world.bodies.is_present(0) {
            self.world.character_mut(0).throw_settings = settings;
            self.events.push(Event::Throw(settings));
        }
    }

    pub fn wind(&self) -> Fixed {
        self.world.rules.wind
    }

    pub fn set_wind(&mut self, wind: Fixed) {
        if wind != self.wind() {
            self.world.rules.wind = wind;
            self.events.push(Event::Wind(wind));
        }
    }

    /// The session one frame later. Nothing happens any more once it is over.
    pub fn advance(self, controls: Controls) -> Session {
        self.advance_watched(controls, &mut Unwatched)
    }

    fn advance_watched(mut self, controls: Controls, watcher: &mut impl Watcher) -> Session {
        if self.is_over() {
            return self;
        }
        match self.events.last_mut() {
            Some(Event::Stretch { frames, controls: latest }) if *latest == controls => {
                *frames += 1
            }
            _ => self.events.push(Event::Stretch { frames: 1, controls }),
        }
        self.refill_shots();
        let orders = self.next_orders(controls);
        self.has_shot &= !self.is_quiet();
        self.weapon = self.selected.take().unwrap_or(self.weapon);
        watcher.frame_begins(&self.world, &orders);
        let after_flight = self.world.after_flight(&orders);
        watcher.bodies_moved(&after_flight);
        self.world = after_flight.after_orders(&orders);
        self.has_shot |= self.world.projectiles().next().is_some();
        self
    }

    /// What every character is told in the next frame if the player does this.
    pub fn next_orders(&self, controls: Controls) -> Vec<Orders> {
        let selection = |weapon| Selection { weapon, raised_when_idle: true, aim: None };
        let situation = Situation {
            has_turn: true,
            weapon: self.weapon,
            selection: self.selected.map(selection),
            weapon_raised_when_idle: true,
            // This goes for shots from the rope too. In a real turn such a shot would also take the
            // weapon away. At practice the player keeps every weapon.
            weapons_enabled: self.weapon() == Weapon::Rope || self.may_shoot() || self.is_quiet(),
            ..Situation::default()
        };
        let mut orders = vec![Orders { controls, situation }];
        orders.resize(self.world.characters().count(), Orders::default());
        if let Some(next) = self.world.next_to_die().filter(|_| self.world.is_settled()) {
            orders[next].situation.starts_dying = true;
        }
        orders
    }

    /// At practice nothing runs out: a gun or a bow whose use is over is full again for the next one.
    fn refill_shots(&mut self) {
        let per_use = self.weapon().shots_per_use();
        if !self.world.bodies.is_present(0) || per_use == 0 {
            return;
        }
        let character = self.world.character_mut(0);
        if character.shots_left == 0 && !character.weapon_in_use {
            character.shots_left = per_use;
        }
    }

    /// Whether the last shot is over and done with.
    pub fn may_shoot(&self) -> bool {
        !self.has_shot
    }

    /// Nothing more will happen unless the player does something.
    fn is_quiet(&self) -> bool {
        self.world.is_settled() && self.world.next_to_die().is_none()
    }

    /// The player has drowned or died, and everything has settled after that.
    pub fn is_over(&self) -> bool {
        !self.world.bodies.is_present(0) && self.is_quiet()
    }

    /// The character that the player moves.
    pub fn character(&self) -> &Character {
        self.world.character(0)
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// Where the session is now, in one line. Equal lines mean equal states: the check at the end
    /// covers everything that the characters and projectiles carry, and the land.
    pub fn summary(&self) -> String {
        let character = self.character();
        let (Vector { x, y }, velocity) = (character.position, character.velocity);
        format!(
            "frame {} x {} y {} vx {} vy {} state {} check {:016x}",
            self.world.frame,
            x.units(),
            y.units(),
            velocity.x.units(),
            velocity.y.units(),
            character.state.name(),
            check_world(&self.world),
        )
    }

    /// The session so far as a recording.
    pub fn recording(&self) -> String {
        recording::write(&self.start, &self.events, &self.summary())
    }
}

#[cfg(test)]
mod tests;
