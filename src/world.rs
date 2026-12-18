//! Everything in a game, and the order in which a frame happens.
//!
//! Rules: specs/08-bodies-after-the-shot.md.

use crate::aim::GroundAim;
use crate::arrow::{Arrow, ArrowFate};
use crate::behaviour::{self, Deed};
use crate::blast::{Blast, LaidFate};
use crate::bodies::{Bodies, Body};
use crate::boxes::{Pickup, SupplyBox};
use crate::character::{Character, Facing, State};
use crate::close_hit::CloseHit;
use crate::cloud::Cloud;
use crate::controls::{self, Orders, Weapon};
use crate::fixed::Fixed;
use crate::flame::{Flame, FlameStart};
use crate::flight;
use crate::land::Land;
use crate::launcher::{unit_vector, Shot};
use crate::looks::{cries_in_dying_step, Bearing, Outsider};
use crate::picture::carve;
use crate::pieces::Pieces;
use crate::projectile::{Fate, Projectile};
use crate::random::Random;
use crate::rules::Rules;
use crate::strike::Plane;
use crate::tools;
use crate::trap::{MapTrapSettings, Trap};
use crate::twin_gun::{self, first_in_line, GunRecord, Impact};
use crate::unrecorded::leave_arrow_in_land;
use crate::vector::Vector;
use crate::weapon_record::Throw;

/// What using a weapon, a shot that leaves somebody on the ground, and a blast draw from the random numbers.
/// Nothing in the game depends on these: they only move on what comes later.
const DRAWS_OF_PRESS: i32 = 1;
const DRAWS_OF_SHOT: i32 = 1;
const DRAWS_OF_BLAST: i32 = 1;
const DRAWS_OF_FUSE_WARNING: i32 = 1;

/// Where a weapon goes off that leaves a flame, the flame starts falling at 4 pixels a frame.
const FLAME_FROM_BLAST: Vector = Vector::new(Fixed::ZERO, Fixed::from_pixels(4));

/// The world is settled once nothing has happened in it for this many frames.
pub(crate) const FRAMES_TO_SETTLE: i32 = 12;

/// The whole state of a game. The next state depends on this and on the players' orders, and on
/// nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    /// Frames since the game began; 50 of them make a second.
    pub frame: i32,
    pub rules: Rules,
    pub land: Land,
    pub bodies: Bodies,
    pub random: Random,
    /// How many frames the world still needs to settle if nothing happens in them. Below 0 it is a
    /// hold: as many frames that nothing can shorten.
    pub unrest: i32,
    /// What went off in the latest frame. Nothing in the game depends on it: it is for those who
    /// watch.
    pub blasts: Vec<Blast>,
    /// The shots of the twin gun in the latest frame, for the same people. `None` is one that met nothing.
    pub line_shots: Vec<Option<Impact>>,
    /// Whom a line or an arrow has hit in the latest frame. Nobody is hit twice.
    pub struck: Vec<usize>,
    /// Whom a close hit has hit in the latest frame, for those who watch.
    pub hit_close: Vec<usize>,
    /// Who used a weapon in the latest frame without any shot states, from the rope or a jump. This
    /// too is only for those who watch.
    pub used_at_once: Vec<usize>,
    /// Whose glider has opened in the latest frame, for the same people.
    pub gliders_opened: Vec<usize>,
    /// What everybody has lost in the latest frame, one by one and in the order in which it happened.
    /// For those who watch, like the two above.
    pub losses: Vec<Loss>,
    /// The planes of strikes that are on their way.
    pub planes: Vec<Plane>,
    /// What burns, in the order in which it began to.
    pub flames: Vec<Flame>,
    /// Whom a flame has hit in the latest frame. Nobody is hit by two.
    pub burnt: Vec<usize>,
    /// When each character last cried out in pain, by number.
    pub hurt_sounds: Vec<(usize, i32)>,
    /// Herd walkers that are still to come.
    pub herds: Vec<Herd>,
    /// Boxes that lie on the land, and those taken in the latest frame.
    pub boxes: Vec<SupplyBox>,
    pub pickups: Vec<Pickup>,
    /// In the order they were made.
    pub clouds: Vec<Cloud>,
    /// Characters of the map that take no part in what is played, but still idle and draw for it.
    pub outsiders: Vec<Outsider>,
}

/// Health that a character has lost at one time, through a single hit or fall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loss {
    /// The number of the character.
    pub number: usize,
    pub points: i32,
}

/// What a body can see of the world while it moves.
#[derive(Clone, Copy, Debug)]
pub struct Scene<'a> {
    pub frame: i32,
    pub land: &'a Land,
    pub rules: &'a Rules,
    /// Where kegs lie. They stand in the way of whatever moves.
    pub kegs: &'a [Vector],
    /// Where boxes lie. Whoever cannot pick them up meets them as land.
    pub boxes: &'a [Vector],
}

impl World {
    pub fn new(rules: Rules, land: Land, characters: Vec<Character>) -> World {
        let bodies = Bodies::new(characters);
        World {
            frame: 0,
            rules,
            land,
            bodies,
            random: Random::default(),
            unrest: 0,
            blasts: Vec::new(),
            line_shots: Vec::new(),
            struck: Vec::new(),
            hit_close: Vec::new(),
            used_at_once: Vec::new(),
            gliders_opened: Vec::new(),
            losses: Vec::new(),
            planes: Vec::new(),
            flames: Vec::new(),
            burnt: Vec::new(),
            hurt_sounds: Vec::new(),
            herds: Vec::new(),
            boxes: Vec::new(),
            pickups: Vec::new(),
            clouds: Vec::new(),
            outsiders: Vec::new(),
        }
    }

    pub fn characters(&self) -> impl Iterator<Item = &Character> {
        self.bodies.characters()
    }

    pub fn projectiles(&self) -> impl Iterator<Item = &Projectile> {
        self.bodies.projectiles()
    }

    /// The character with this number.
    pub fn character(&self, number: usize) -> &Character {
        &self.bodies.characters[number]
    }

    pub fn character_mut(&mut self, number: usize) -> &mut Character {
        &mut self.bodies.characters[number]
    }

    /// Nobody has done anything for a while, and nothing is in the air.
    pub fn is_settled(&self) -> bool {
        self.unrest == 0
    }

    /// Lets the world settle in this many frames, or 12 after whatever still happens in it.
    pub fn settle_in(&mut self, frames: i32) {
        self.unrest = frames;
    }

    /// Keeps the world from settling for this many frames, whatever happens in it.
    pub fn hold_for(&mut self, frames: i32) {
        self.unrest = -frames;
    }

    /// Something outside the world goes on that it has to wait for.
    pub fn stir(&mut self) {
        self.unrest = stirred(self.unrest);
    }

    /// The character without health that is the next to die, now or once the world has settled: the
    /// leftmost one.
    pub fn next_to_die(&self) -> Option<usize> {
        let doomed = |&number: &usize| {
            self.character(number).health == 0 && self.character(number).state != State::Dying
        };
        self.bodies
            .acting()
            .into_iter()
            .filter(doomed)
            .min_by_key(|&number| self.character(number).position.x)
    }

    /// The world one frame later. `orders` holds one entry per character, by number.
    pub fn advance(self, orders: &[Orders]) -> World {
        self.after_flight(orders).after_orders(orders)
    }

    /// The first half of a frame: everything moves, one body after the other. Keys pressed in this
    /// frame play no part yet; only who has the turn does.
    pub fn after_flight(mut self, orders: &[Orders]) -> World {
        self.unrest -= self.unrest.signum();
        self.losses.clear();
        self.pickups.clear();
        for (character, orders) in self.bodies.characters.iter_mut().zip(orders) {
            character.aim_pauses.run_down();
            if orders.situation.idling_restarts {
                character.idle_frames = 0;
            }
        }
        // Whoever goes to the back of the movement order in the meantime still moves only once.
        let mut has_moved = vec![false; self.bodies.characters.len()];
        let mut index = 0;
        while index < self.bodies.order.len() {
            // A projectile runs into characters where their own move of this frame left them.
            let obstacles = match &self.bodies.order[index] {
                Body::Projectile(projectile) => self.bodies.positions_met_by(projectile.record),
                Body::Trap(_) => self.bodies.character_positions(),
                _ => Vec::new(),
            };
            let characters = match self.bodies.order[index] {
                Body::Arrow(_) => self.bodies.everybody(),
                _ => Vec::new(),
            };
            let (kegs, boxes) = (self.bodies.keg_positions(), self.box_positions());
            let scene = Scene {
                frame: self.frame,
                land: &self.land,
                rules: &self.rules,
                kegs: &kegs,
                boxes: &boxes,
            };
            match &mut self.bodies.order[index] {
                &mut Body::Character(number) => {
                    let is_dying = self.bodies.characters[number].state == State::Dying;
                    if !std::mem::replace(&mut has_moved[number], true) && !is_dying {
                        let flown = flight::fly(&mut self.bodies, number, orders, &scene);
                        self.random.skip(flown.knocks + flown.sounds, self.frame);
                        self.take_boxes(number, &flown.boxes);
                        self.note_losses(number);
                    }
                }
                Body::Projectile(projectile) => {
                    projectile.fly(&obstacles, &scene, &mut self.random)
                }
                Body::Arrow(arrow) => arrow.fly(&characters, &scene),
                Body::Trap(trap) => trap.fly(&obstacles, &scene),
                Body::Keg(keg) => keg.fly(&self.rules),
                Body::Grave(grave) => grave.fly(&scene),
                Body::Unknown | Body::Empty => {}
            }
            index += 1;
        }
        self.burn();
        self
    }

    /// The second half of a frame, for those who know beforehand what the turn brings.
    pub fn after_orders(self, orders: &[Orders]) -> World {
        self.after_steps(orders).after_turn_events(orders)
    }

    /// Characters obey their orders, projectiles go off, and then the characters act and change state.
    /// Characters take turns by number, not by their places in the movement order. The graves of a team
    /// act after its last character.
    pub fn after_steps(mut self, orders: &[Orders]) -> World {
        // Obeying may change them, as whoever takes another weapon in hand acts with that one.
        let mut orders = orders.to_vec();
        self.used_at_once.clear();
        self.gliders_opened.clear();
        for number in self.bodies.acting() {
            self.obey(number, &mut orders[number]);
        }
        self.run_projectiles();
        let mut have_acted = 0;
        for team in self.bodies.teams() {
            for number in self.bodies.acting() {
                if self.bodies.characters[number].team == team {
                    self.let_outsiders_idle(have_acted);
                    let state_before = self.bodies.characters[number].state;
                    self.show_looks(number, &orders[number]);
                    self.act(number, &orders[number]);
                    self.end_step_looks(number, state_before);
                    have_acted += 1;
                }
            }
            self.look_after_graves(team);
        }
        self.let_outsiders_idle(have_acted);
        self
    }

    /// The very end of a frame. A turn starts, pauses or ends only after everybody has acted.
    pub fn after_turn_events(mut self, orders: &[Orders]) -> World {
        for number in self.bodies.acting() {
            let character = &mut self.bodies.characters[number];
            behaviour::react_to_turn(character, &orders[number].situation, &self.rules);
            if let Some(looks) = &mut character.looks {
                looks.follow_state(character.state);
            }
            self.bodies.regroup(number);
        }
        self.bodies.close_gaps();
        self.frame = self.frame.wrapping_add(1);
        self
    }

    /// The characters outside the play that take their behaviour steps after so many of those in it.
    fn let_outsiders_idle(&mut self, have_acted: usize) {
        for outsider in self.outsiders.iter_mut().filter(|outsider| outsider.before == have_acted) {
            outsider.looks.step(outsider.bearing(), &mut self.random, self.frame);
        }
    }

    /// The first part of a character's behaviour step, before it does anything else. It goes by the state
    /// that flight, keys and blasts have left.
    fn show_looks(&mut self, number: usize, orders: &Orders) {
        let character = &mut self.bodies.characters[number];
        let (state, standing_look) = (character.state, character.standing_look());
        let Some(looks) = &mut character.looks else {
            return;
        };
        let has_turn = orders.situation.has_turn;
        looks.step(Bearing { state, has_turn, standing_look }, &mut self.random, self.frame);
    }

    /// What the behaviour step has made of the character shows at once: a state without standing looks
    /// has another look, and a walk that has ended shows the standing look in the same frame.
    fn end_step_looks(&mut self, number: usize, state_before: State) {
        let character = &mut self.bodies.characters[number];
        let (state, standing_look) = (character.state, character.standing_look());
        let Some(looks) = &mut character.looks else {
            return;
        };
        looks.follow_state(state);
        if state_before == State::Walking && matches!(state, State::Standing | State::StopPause) {
            looks.end_walk(standing_look);
        }
    }

    /// One character does what its pressed keys ask for.
    fn obey(&mut self, number: usize, orders: &mut Orders) {
        self.take_target(number, orders);
        self.reach_bodies_out(number, orders);
        let character = &mut self.bodies.characters[number];
        let was_using_weapon = character.state.is_using_weapon();
        let fired = controls::obey(character, orders, &self.rules);
        let uses_weapon =
            fired.used_weapon || !was_using_weapon && character.state.is_using_weapon();
        // A throw that the press makes at once, from the rope or in a jump, draws nothing for it (10, Block P,
        // "The draws of starting a body").
        let draws_at_press = match orders.situation.weapon {
            Weapon::Thrown(record) => record.throw != Throw::Dropped && fired.shot.is_none(),
            Weapon::Arrow | Weapon::Trap => true,
            _ => false,
        };
        if uses_weapon && draws_at_press {
            self.random.skip(DRAWS_OF_PRESS, self.frame);
        }
        self.bodies.regroup(number);
        if let Some(shot) = fired.shot {
            self.let_loose(number, shot);
        }
        if fired.opened_glider {
            self.gliders_opened.push(number);
        }
        if fired.used_weapon {
            self.used_at_once.push(number);
        }
    }

    /// The player puts down the place that a tool needs, before the fire key asks for it.
    fn take_target(&mut self, number: usize, orders: &mut Orders) {
        let Orders { controls, situation } = orders;
        if !situation.has_turn {
            return;
        }
        let weapon = situation.selection.map_or(situation.weapon, |selection| selection.weapon);
        let character = &mut self.bodies.characters[number];
        character.beam_picture = controls.beam_picture.unwrap_or(character.beam_picture);
        character.strike_direction =
            controls.strike_direction.unwrap_or(character.strike_direction);
        character.herd_size = controls.herd_size.unwrap_or(character.herd_size);
        if let Some(point) = controls.target {
            character.target = tools::target_at(point, weapon, &self.land, &self.rules);
            // For a strike, putting the target down is the use itself.
            controls.fire |= matches!(weapon, Weapon::Strike(_));
        }
        let character = &self.bodies.characters[number];
        situation.has_no_target = controls.fire
            && !tools::accepts_target(weapon, character, &self.bodies, &self.land, &self.rules);
    }

    /// One character does what its state calls for, and the world sees to what comes of it.
    fn act(&mut self, number: usize, orders: &Orders) {
        let (kegs, boxes) = (self.bodies.keg_positions(), self.box_positions());
        let scene = Scene {
            frame: self.frame,
            land: &self.land,
            rules: &self.rules,
            kegs: &kegs,
            boxes: &boxes,
        };
        let bystanders = self.bodies.bystanders(number);
        let character = &mut self.bodies.characters[number];
        let deed = behaviour::act(character, orders, &bystanders, &scene);
        if character.state == State::Dying && cries_in_dying_step(character.frames_dying) {
            self.random.skip(1, self.frame);
        }
        // Whoever has just sunk out of the world is nothing to wait for any more.
        if character.is_active() && !matches!(deed, Some(Deed::Sinks)) {
            self.unrest = stirred(self.unrest);
        }
        self.note_losses(number);
        self.bodies.regroup(number);
        self.take_near_boxes(number, orders.situation.has_turn);
        match deed {
            Some(Deed::Shoots(shot)) => {
                let draws_at_making = match &shot {
                    Shot::Body(body) => body.record.throw != Throw::Dropped,
                    Shot::Trap { .. } => true,
                    _ => false,
                };
                if draws_at_making {
                    self.random.skip(DRAWS_OF_SHOT, self.frame);
                }
                self.let_loose(number, shot);
            }
            Some(Deed::Digs { hit, cut, place }) => {
                self.strike_close(number, hit);
                carve(cut, place, &self.rules.cut_pictures, &mut self.land);
            }
            Some(Deed::Cuts(step)) => self.cut(number, step),
            Some(Deed::Bores) => self.bore(number),
            Some(Deed::LaysBeam) => {
                let character = &mut self.bodies.characters[number];
                tools::lay_beam(character, &mut self.land, &self.rules);
            }
            Some(Deed::OpensGlider) => self.gliders_opened.push(number),
            Some(Deed::Dies) => self.end_life(number),
            Some(Deed::Sinks) => self.bodies.remove_character(number),
            None => {}
        }
    }

    fn let_loose(&mut self, shooter: usize, shot: Shot) {
        match shot {
            Shot::Body(projectile) => {
                self.start_herd(shooter, projectile.record);
                let unsettled = self.rules.bodies_start_unsettled;
                self.bodies.add_projectile(Projectile {
                    record: projectile.record.as_set_in(&self.rules),
                    owner: Some(shooter),
                    unsettled,
                    ..projectile
                });
            }
            Shot::Trap { position, velocity } => {
                self.bodies.add_trap(Trap::dropped(position, velocity, self.frame));
            }
            Shot::Line { gun, aim, facing } => self.shoot_line(shooter, gun, aim, facing),
            Shot::Arrow(direction) => self.shoot_arrow(shooter, direction),
            Shot::Close(hit) => self.strike_close(shooter, hit),
            Shot::Strike { record, target, direction } => {
                let gravity = self.rules.gravity;
                self.planes.push(Plane::set_out(record, target, direction, gravity, self.frame));
            }
        }
    }

    /// Everybody inside the box is hit in the same frame, but never whoever hits.
    fn strike_close(&mut self, hitter: usize, hit: CloseHit) {
        for number in self.bodies.moving_characters().collect::<Vec<_>>() {
            if number == hitter {
                continue;
            }
            let Some(damage) = hit.strike(&mut self.bodies.characters[number], &self.rules) else {
                continue;
            };
            self.hit_close.push(number);
            self.skip_hit_draws(damage);
            self.note_losses(number);
            self.bodies.regroup(number);
        }
    }

    fn skip_hit_draws(&mut self, damage: i32) {
        self.random.skip(draws_of_hit(damage, self.rules.hit_draw_share), self.frame);
    }

    /// A shot of a gun: a hole where it ends, and then whoever is near is hurt.
    fn shoot_line(&mut self, shooter: usize, gun: &GunRecord, aim: GroundAim, facing: Facing) {
        let aim = gun.aim_of_shot(aim, &mut self.random, self.frame);
        let direction = unit_vector(aim.direction(facing));
        self.random.skip(twin_gun::DRAWS_AFTER_AIM, self.frame);
        let impact = first_in_line(&self.bodies, shooter, direction, &self.land);
        self.line_shots.push(impact);
        let Some(impact) = impact else {
            self.random.skip(twin_gun::DRAWS_OF_MISS, self.frame);
            return;
        };
        twin_gun::dig_hole(gun, impact.place, self.rules.damage_factor, &mut self.land);
        for number in self.bodies.moving_characters().collect::<Vec<_>>() {
            let character = &mut self.bodies.characters[number];
            if self.struck.contains(&number) {
                continue;
            }
            let is_shooter = number == shooter;
            let place = impact.place;
            let struck =
                twin_gun::strike(gun, character, is_shooter, place, direction, &self.rules);
            let Some(damage) = struck else {
                continue;
            };
            self.struck.push(number);
            self.skip_hit_draws(damage);
            self.note_losses(number);
            self.bodies.regroup(number);
        }
    }

    fn shoot_arrow(&mut self, shooter: usize, direction: Vector) {
        let arrow = Arrow::shot(shooter, self.character(shooter).position, direction);
        match arrow.leave_bow(&self.bodies.everybody(), &self.land) {
            ArrowFate::FliesOn => self.bodies.add_arrow(arrow),
            fate => self.end_arrow(&arrow, fate),
        }
    }

    /// Does what an arrow does that flies no further.
    fn end_arrow(&mut self, arrow: &Arrow, fate: ArrowFate) {
        match fate {
            ArrowFate::Hits(number) if !self.struck.contains(&number) => {
                let character = &mut self.bodies.characters[number];
                if arrow.hit(character, number == arrow.shooter, &self.rules) {
                    self.struck.push(number);
                }
                self.note_losses(number);
                self.bodies.regroup(number);
            }
            ArrowFate::Sticks => leave_arrow_in_land(arrow.position, &mut self.land),
            ArrowFate::Hits(_) | ArrowFate::Vanishes | ArrowFate::FliesOn => {}
        }
    }

    /// The character goes off and leaves a grave. The blast may set others going, who then come
    /// before the grave in the movement order.
    fn end_life(&mut self, number: usize) {
        let Character { position: place, team, .. } = self.bodies.characters[number];
        self.set_off(Blast::of_death(place));
        self.bodies.remove_character(number);
        self.bodies.add_grave(place, team);
    }

    /// The world waits for graves to come to rest. Those that have sunk to the kill line are gone.
    fn look_after_graves(&mut self, team: usize) {
        for body in &mut self.bodies.order {
            let Body::Grave(grave) = body else {
                continue;
            };
            if grave.team != team {
                continue;
            }
            if grave.is_moving() {
                self.unrest = stirred(self.unrest);
            }
            grave.act();
            if grave.is_at_kill_line(&self.rules) {
                *body = Body::Empty;
            }
        }
    }

    /// Lets everything that was shot, thrown or laid act: fly on, sink or go off.
    fn run_projectiles(&mut self) {
        self.blasts.clear();
        self.line_shots.clear();
        self.struck.clear();
        self.hit_close.clear();
        // Pieces that a blast makes here act in the same frame (10, Block P, "Pieces"), so the end of
        // the order is looked at anew each time.
        let mut index = 0;
        while index < self.bodies.order.len() {
            match self.bodies.order[index] {
                Body::Projectile(_) => self.run_projectile(index),
                Body::Arrow(_) => self.run_arrow(index),
                Body::Trap(_) => self.run_trap(index),
                Body::Keg(_) => self.run_keg(index),
                Body::Character(_) | Body::Grave(_) | Body::Unknown | Body::Empty => {}
            }
            index += 1;
        }
        self.fly_planes();
        self.run_herds();
        self.run_clouds();
    }

    fn run_projectile(&mut self, index: usize) {
        let Body::Projectile(projectile) = &mut self.bodies.order[index] else {
            return;
        };
        self.unrest = stirred(self.unrest);
        projectile.sway(&mut self.random, self.frame);
        let fuse_before = projectile.fuse;
        let fate = projectile.act(&self.land, &self.rules);
        if projectile.has_just_warned(fuse_before) {
            self.random.skip(DRAWS_OF_FUSE_WARNING, self.frame);
        }
        match fate {
            Fate::FliesOn => {}
            Fate::Sinks => self.bodies.order[index] = Body::Empty,
            Fate::GoesOff(blast) => {
                let projectile = projectile.clone();
                let Projectile { record, position, velocity, .. } = projectile;
                self.bodies.order[index] = Body::Empty;
                if let Some(walker) = record.becomes {
                    self.land_walker(&projectile, walker);
                    return;
                }
                self.set_off(blast);
                if let Some(pieces) = record.pieces {
                    (0..pieces.count).for_each(|_| self.make_piece(pieces, position, velocity));
                }
                if let Some(flame) = record.flame {
                    self.light(FlameStart::new(flame, blast.center, FLAME_FROM_BLAST), None);
                }
            }
        }
    }

    /// A piece that has room where it starts becomes a body at the back of the movement order, which acts
    /// later in this frame. One that has none goes off there at once.
    fn make_piece(&mut self, pieces: &Pieces, position: Vector, velocity: Vector) {
        let piece = pieces.one(position, velocity, &mut self.random, self.frame);
        let characters = self.bodies.positions_met_by(piece.record);
        if piece.touches_at_start(&characters, &self.land) {
            self.bodies.count_unplaced_piece();
            self.set_off(Blast::of_weapon(piece.record, piece.position));
        } else {
            let unsettled = self.rules.bodies_start_unsettled;
            self.bodies.add_piece(Projectile { unsettled, ..piece });
        }
    }

    fn run_arrow(&mut self, index: usize) {
        let everybody = self.bodies.everybody();
        let Body::Arrow(arrow) = &mut self.bodies.order[index] else {
            return;
        };
        self.unrest = stirred(self.unrest);
        let fate = arrow.act(&everybody, &self.land, &self.rules);
        if fate != ArrowFate::FliesOn {
            let arrow = arrow.clone();
            self.bodies.order[index] = Body::Empty;
            self.end_arrow(&arrow, fate);
        }
    }

    fn run_trap(&mut self, index: usize) {
        let characters = self.bodies.character_positions();
        let Body::Trap(trap) = &mut self.bodies.order[index] else {
            return;
        };
        let fate = trap.act(&characters, &self.rules, &mut self.random, self.frame);
        // Nobody waits for one that only lies there.
        if trap.is_active() {
            self.unrest = stirred(self.unrest);
        }
        self.end_laid_body(index, fate);
    }

    fn run_keg(&mut self, index: usize) {
        let Body::Keg(keg) = &self.bodies.order[index] else {
            return;
        };
        if keg.is_active() {
            self.unrest = stirred(self.unrest);
        }
        let fate = keg.act(&self.rules);
        let flames = keg.flames();
        let goes_off = matches!(fate, LaidFate::GoesOff(_));
        self.end_laid_body(index, fate);
        if goes_off {
            flames.into_iter().for_each(|flame| self.light(flame, None));
        }
    }

    fn end_laid_body(&mut self, index: usize, fate: LaidFate) {
        match fate {
            LaidFate::Stays => {}
            LaidFate::Sinks => self.bodies.order[index] = Body::Empty,
            LaidFate::GoesOff(blast) => {
                self.bodies.order[index] = Body::Empty;
                self.set_off(blast);
            }
        }
    }

    /// Lays a trap on the map before the game begins: it drops straight down from `place`. Returns whether
    /// there is anything for it to lie on.
    pub fn lay_map_trap(&mut self, place: Vector, settings: MapTrapSettings) -> bool {
        let (characters, kegs) = (self.bodies.character_positions(), self.bodies.keg_positions());
        let boxes = self.box_positions();
        let scene = Scene {
            frame: self.frame,
            land: &self.land,
            rules: &self.rules,
            kegs: &kegs,
            boxes: &boxes,
        };
        let trap = Trap::on_map(place, settings, &scene, &characters);
        let has_ground = trap.is_some();
        trap.into_iter().for_each(|trap| self.bodies.add_trap(trap));
        has_ground
    }

    fn set_off(&mut self, blast: Blast) {
        let blast = Blast { factor: self.rules.damage_factor, ..blast };
        blast.dig(&mut self.land);
        self.random.skip(DRAWS_OF_BLAST, self.frame);
        for number in self.bodies.acting() {
            let character = &mut self.bodies.characters[number];
            let damage = blast.hit(character, &self.rules);
            if let Some(looks) = &mut character.looks {
                looks.take_hurt(damage);
            }
            self.skip_hit_draws(damage);
            self.note_losses(number);
            self.bodies.regroup(number);
        }
        self.bodies.graves_mut().for_each(|grave| blast.push_grave(grave));
        for body in &mut self.bodies.order {
            match body {
                Body::Trap(trap) => trap.take_push(blast.push_at(trap.position)),
                Body::Keg(keg) => keg.is_set_off |= blast.reaches(keg.position),
                _ => {}
            }
        }
        for flame in self.flames.iter_mut().filter(|flame| !flame.is_out) {
            flame.take_blast(&blast);
        }
        self.blasts.push(blast);
    }

    /// Takes note of what a character has just lost, before anybody else can lose something.
    fn note_losses(&mut self, number: usize) {
        for points in self.bodies.characters[number].fresh_losses.drain(..) {
            self.losses.push(Loss { number, points });
        }
    }
}

/// Something happens, and the world has to settle anew, even if it had longer to go. Only a hold goes
/// on first, until no more than that time is left of it.
fn stirred(unrest: i32) -> i32 {
    if unrest >= -FRAMES_TO_SETTLE {
        FRAMES_TO_SETTLE
    } else {
        unrest
    }
}

/// What a blast draws for a character that takes this much damage from it, with the game's share.
fn draws_of_hit(damage: i32, share: i32) -> i32 {
    if damage > 2 {
        5 * (2 * (share * damage / 500) + 1)
    } else {
        0
    }
}

mod boxes;
mod diggers;
mod fire;
mod walkers;

pub use walkers::Herd;

#[cfg(test)]
mod tests;
