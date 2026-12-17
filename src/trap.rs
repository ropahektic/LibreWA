//! Traps: they lie still until somebody comes near, and go off a while later.
//!
//! Rules: specs/10-weapons.md, "The trap" and "Traps on the map".

use crate::blast::{Blast, LaidFate};
use crate::fixed::Fixed;
use crate::flight::is_wake_up_frame;
use crate::obstacles::Blockers;
use crate::random::Random;
use crate::rules::Rules;
use crate::sweep::{move_until_contact, Face, MAX_CONTACTS_PER_FRAME};
use crate::vector::Vector;
use crate::water;
use crate::world::Scene;

const MILLISECONDS_PER_FRAME: i32 = 20;

/// What a trap that a character drops is set to, in milliseconds.
const ARM_DELAY_OF_DROPPED: i32 = 4000;
const FUSE_OF_DROPPED: i32 = 3000;
/// A fuse left to chance is shorter than this.
const LONGEST_RANDOM_FUSE: u32 = 3000;
/// One random number goes by at the end of every fuse. It decides nothing under the standard settings.
const DRAWS_AT_END_OF_FUSE: i32 = 1;

/// How much speed land gives back: 39321.
const BOUNCE: Fixed = Fixed::ratio(6, 10);
/// Somebody this near sets it off, in pixels across and down together.
const TRIGGER_RANGE: i32 = 48;

/// The least speed that the water leaves to any trap in a frame. Where the trap began adds a little.
const LEAST_WATER_DAMPING: Fixed = Fixed::ratio(8, 10);

const DAMAGE: i32 = 50;
const STRENGTH: i32 = 100;
/// So many pixels below the trap it goes off.
const BLAST_DEPTH: i32 = 16;

/// A resting trap looks round once in so many frames, and the frame it does so in is the same for all that
/// rest.
const FRAMES_PER_LOOK: i32 = 10;
/// What the phase gains in a frame at rest, and what it would be in each of the ten frames.
const PHASE_STEP_AT_REST: Fixed = Fixed::from_units(6554);
/// The faster a trap moves, the more often it looks. This much speed (2.5 pixels) makes it every frame,
/// nearly.
const SPEED_OF_CONSTANT_LOOKS: Fixed = Fixed::ratio(5, 2);
/// How far the phase of a resting trap is drawn at a time towards that of the frame.
const PHASE_PULL: i32 = 1311;

/// What has to happen before a trap notices anybody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arming {
    /// So many milliseconds have to pass.
    In(i32),
    /// It has to come to rest.
    AtRest,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrapFuse {
    /// So many milliseconds.
    Lasts(i32),
    /// Nobody knows before somebody sets it off.
    Random,
}

/// The settings of the traps that lie on the map from the beginning. No value is standard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapTrapSettings {
    /// In milliseconds; below 0 they are armed as soon as they lie still.
    pub arm_delay: i32,
    pub fuse: TrapFuse,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trap {
    pub position: Vector,
    /// Pixels per frame.
    pub velocity: Vector,
    pub in_water: bool,
    /// How much speed is left to it after each frame in the water.
    pub water_damping: Fixed,
    pub arming: Arming,
    /// Friction slows it down and it goes on over small edges. Before that a floor stops all its speed
    /// along it.
    pub has_grip: bool,
    pub fuse: TrapFuse,
    /// Somebody has set it off, and the fuse burns.
    pub is_triggered: bool,
    /// It looks round for somebody whenever this has come to 1.0, and then it starts again.
    pub phase: Fixed,
    /// Lies still: flight can be skipped until it is time to look at the world again.
    pub resting: bool,
    pub place_in_order: i32,
}

impl Trap {
    /// One that a character lets go of in this frame.
    pub fn dropped(position: Vector, velocity: Vector, frame: i32) -> Trap {
        let fuse = TrapFuse::Lasts(FUSE_OF_DROPPED);
        Trap { velocity, ..Trap::new(position, ARM_DELAY_OF_DROPPED, fuse, frame) }
    }

    /// One that lies on the map from the beginning, straight below `place`. `None` if nothing holds it.
    pub fn on_map(
        place: Vector,
        settings: MapTrapSettings,
        scene: &Scene,
        characters: &[Vector],
    ) -> Option<Trap> {
        let in_the_way = Blockers::from(place, characters, scene);
        let depth = (0..scene.rules.kill_row.saturating_sub(place.y.pixel()))
            .take_while(|&depth| place.y.pixel() + depth < scene.land.height())
            .find(|&depth| in_the_way.block(place.offset_pixels(0, depth + 1)))?;
        let position = place.offset_pixels(0, depth);
        let resting = Trap::new(position, settings.arm_delay, settings.fuse, scene.frame);
        Some(Trap { resting: true, ..resting })
    }

    fn new(position: Vector, arm_delay: i32, fuse: TrapFuse, frame: i32) -> Trap {
        let arming = match arm_delay {
            0 => Arming::Done,
            delay if delay < 0 => Arming::AtRest,
            delay => Arming::In(delay),
        };
        Trap {
            position,
            velocity: Vector::ZERO,
            in_water: false,
            water_damping: damping_from(position),
            arming,
            has_grip: arming == Arming::Done,
            fuse,
            is_triggered: false,
            phase: phase_of(frame),
            resting: false,
            place_in_order: 0,
        }
    }

    pub fn is_armed(&self) -> bool {
        self.arming == Arming::Done
    }

    /// Whether others have to wait for it.
    pub fn is_active(&self) -> bool {
        !self.resting || self.is_triggered
    }

    /// Moves through one frame. Thrown bodies are not in its way, but characters and kegs are.
    pub fn fly(&mut self, characters: &[Vector], scene: &Scene) {
        if self.resting && !is_wake_up_frame(self.place_in_order, scene) {
            return;
        }
        self.resting = false;
        let rules = scene.rules;
        let was_in_water = std::mem::take(&mut self.in_water);
        let under_water = self.position.y.pixel() > rules.water_row;
        if under_water && (was_in_water || !self.skim(characters, scene)) {
            self.velocity = water::sunk(self.velocity, self.water_damping);
            self.in_water = true;
            self.position = self.position.saturating_add(self.velocity);
        } else {
            if !self.lies_still(characters, scene) {
                self.velocity.y += rules.gravity;
            }
            self.travel(characters, scene);
        }
        if !self.in_water && self.position.y.pixel() >= rules.kill_row {
            self.position.y = Fixed::from_pixels(rules.kill_row);
            self.in_water = true;
        }
        self.velocity = self.velocity.limited_to(rules.speed_cap);
        self.resting = !self.in_water && self.lies_still(characters, scene);
    }

    /// As other bodies do.
    fn skim(&mut self, characters: &[Vector], scene: &Scene) -> bool {
        let Some(velocity) = water::skimmed(self.velocity, water::PROJECTILE_SKIM) else {
            return false;
        };
        let surface = Vector::new(self.position.x, Fixed::from_pixels(scene.rules.water_row));
        if Blockers::from(self.position, characters, scene).block(surface) {
            return false;
        }
        (self.position, self.velocity) = (surface, velocity);
        true
    }

    fn lies_still(&self, characters: &[Vector], scene: &Scene) -> bool {
        let below = self.position.offset_pixels(0, 1);
        self.velocity.is_zero() && Blockers::from(self.position, characters, scene).block(below)
    }

    fn travel(&mut self, characters: &[Vector], scene: &Scene) {
        let mut time_left = Fixed::ONE;
        for _ in 0..MAX_CONTACTS_PER_FRAME {
            let in_the_way = Blockers::from(self.position, characters, scene);
            let blocked = |place| in_the_way.block(place).then_some(());
            let contact =
                move_until_contact(&mut self.position, self.velocity, &mut time_left, blocked);
            let Some((face, ())) = contact else {
                return;
            };
            self.rebound(face, &in_the_way, scene.rules);
        }
    }

    /// As characters do, but for what floors give back and for the friction that it lacks at first.
    fn rebound(&mut self, face: Face, in_the_way: &Blockers, rules: &Rules) {
        let friction = if self.has_grip { rules.full_friction() } else { Fixed::ZERO };
        let Vector { x, y } = self.velocity;
        if !face.is_side() {
            self.velocity = Vector::new(x.scaled_by(friction), -y.scaled_by(BOUNCE));
        } else if !(self.has_grip && self.step_over_edge(in_the_way, rules)) {
            self.velocity = Vector::new(-x.scaled_by(BOUNCE), y.scaled_by(friction));
        }
        if self.velocity.x.abs() + self.velocity.y.abs() < rules.stop_threshold {
            self.velocity = Vector::ZERO;
        }
    }

    fn step_over_edge(&mut self, in_the_way: &Blockers, rules: &Rules) -> bool {
        let ahead = if self.velocity.x >= Fixed::ZERO { 1 } else { -1 };
        let places = [-1, 1].map(|down| self.position.offset_pixels(ahead, down));
        let Some(place) = places.into_iter().find(|&place| !in_the_way.block(place)) else {
            return false;
        };
        self.position = place;
        self.velocity.x = self.velocity.x.scaled_by(rules.step_friction());
        true
    }

    /// The second half of a frame. After its phase has moved on it does one thing only: it gets ready, burns
    /// down, or looks round. `characters` are in the order in which they move.
    pub fn act(
        &mut self,
        characters: &[Vector],
        rules: &Rules,
        random: &mut Random,
        frame: i32,
    ) -> LaidFate {
        if self.position.y.pixel() >= rules.kill_row {
            return LaidFate::Sinks;
        }
        let looks_round = self.run_phase(frame);
        if !self.is_armed() {
            self.get_ready();
            return LaidFate::Stays;
        }
        if self.in_water {
            return LaidFate::Stays;
        }
        if self.is_triggered {
            return self.burn_down(random, frame);
        }
        if looks_round && characters.iter().any(|&place| self.notices(place)) {
            self.is_triggered = true;
            if self.fuse == TrapFuse::Random {
                let time = random.draw(frame) % LONGEST_RANDOM_FUSE;
                self.fuse = TrapFuse::Lasts(time as i32);
            }
        }
        LaidFate::Stays
    }

    fn get_ready(&mut self) {
        match &mut self.arming {
            Arming::In(time) => {
                *time -= MILLISECONDS_PER_FRAME;
                if *time > 0 {
                    return;
                }
            }
            Arming::AtRest if !self.velocity.is_zero() || !self.resting => return,
            Arming::AtRest | Arming::Done => {}
        }
        self.arming = Arming::Done;
        self.has_grip = true;
    }

    /// Moves the phase on, and tells whether the trap looks round in this frame.
    fn run_phase(&mut self, frame: i32) -> bool {
        let step = phase_step(self.velocity);
        self.phase += step;
        let looks_round = self.phase >= Fixed::ONE;
        if looks_round {
            self.phase -= Fixed::ONE;
        }
        if step == PHASE_STEP_AT_REST {
            self.phase = drawn_toward(self.phase, phase_of(frame));
        }
        looks_round
    }

    fn notices(&self, character: Vector) -> bool {
        let apart = |one: Fixed, other: Fixed| (one.pixel() - other.pixel()).abs();
        let Vector { x, y } = character;
        apart(x, self.position.x) + apart(y, self.position.y) <= TRIGGER_RANGE
    }

    fn burn_down(&mut self, random: &mut Random, frame: i32) -> LaidFate {
        let TrapFuse::Lasts(time) = &mut self.fuse else {
            return LaidFate::Stays;
        };
        *time -= MILLISECONDS_PER_FRAME;
        if *time > 0 {
            return LaidFate::Stays;
        }
        random.skip(DRAWS_AT_END_OF_FUSE, frame);
        let center = self.position.offset_pixels(0, BLAST_DEPTH);
        LaidFate::GoesOff(Blast { center, damage: DAMAGE, strength: STRENGTH, factor: 1 })
    }

    /// A blast throws it as it would throw a character. After that it rolls like one that is armed.
    pub fn take_push(&mut self, push: Vector) {
        if push.is_zero() {
            return;
        }
        self.velocity = self.velocity + push;
        self.resting = false;
        self.has_grip |= matches!(self.arming, Arming::In(_));
    }
}

/// Every trap sinks a little differently, as its first place has it.
fn damping_from(start: Vector) -> Fixed {
    let mixed = (start.x + start.y).units().div_euclid(256).rem_euclid(Fixed::ONE.units());
    LEAST_WATER_DAMPING + Fixed::from_units(mixed / 20)
}

/// The phase in this frame of a trap that has always been at rest.
fn phase_of(frame: i32) -> Fixed {
    PHASE_STEP_AT_REST.times(frame.rem_euclid(FRAMES_PER_LOOK)).fraction()
}

fn phase_step(velocity: Vector) -> Fixed {
    let frames = (SPEED_OF_CONSTANT_LOOKS - velocity.y.abs() - velocity.x.abs()).times(4);
    if frames < Fixed::ONE {
        Fixed::ONE
    } else {
        Fixed::ONE.divided_by(frames) + Fixed::from_units(1)
    }
}

/// Goes the shorter way round, as after 1.0 comes 0 again.
fn drawn_toward(phase: Fixed, target: Fixed) -> Fixed {
    let turn = Fixed::ONE.units();
    let way = (target - phase).units().wrapping_add(turn / 2).rem_euclid(turn) - turn / 2;
    if way.abs() <= PHASE_PULL {
        target
    } else {
        Fixed::from_units((phase.units() + PHASE_PULL * way.signum()).rem_euclid(turn))
    }
}

#[cfg(test)]
mod tests;
