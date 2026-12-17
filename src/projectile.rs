//! Thrown bodies: how they fly, what they do where they touch something, and when they go off. Their
//! weapon's record has all the values.
//!
//! Rules: specs/06-projectile.md; specs/10-weapons.md, "Block B".

use crate::blast::Blast;
use crate::fixed::Fixed;
use crate::flight::is_wake_up_frame;
use crate::land::Land;
use crate::outline::{CHARACTER, PROJECTILE};
use crate::rules::Rules;
use crate::sweep::{move_until_contact, Face, MAX_CONTACTS_PER_FRAME};
use crate::vector::Vector;
use crate::water;
use crate::weapon_record::{percent, Bounce, OnContact, ThrowSettings, WeaponRecord};
use crate::world::Scene;

const MILLISECONDS_PER_FRAME: i32 = 20;

/// How much speed is left after each frame in the water: 52428.
pub(crate) const WATER_DAMPING: Fixed = Fixed::ratio(8, 10);

/// As far from the middle of the map as this, in pixels, nobody waits for a projectile any more.
pub(crate) const LOST_DISTANCE: i32 = 12500;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projectile {
    pub record: &'static WeaponRecord,
    pub position: Vector,
    /// Pixels per frame.
    pub velocity: Vector,
    pub in_water: bool,
    /// Milliseconds on the fuse.
    pub fuse: i32,
    /// Milliseconds it still has to lie still once the fuse has burnt down.
    pub rest_left: i32,
    /// How much speed floors and ceilings give back.
    pub floor_bounce: Fixed,
    /// Lies still: flight can be skipped until it is time to look at the world again.
    pub resting: bool,
    /// It goes off in this frame.
    pub spent: bool,
    /// Its place in the movement order, from 1 on.
    pub place_in_order: i32,
    /// How often it ran into something in the latest frame. Only for those who watch.
    pub contacts: usize,
    /// How often it came down on something in the latest frame.
    pub landings: i32,
}

/// What becomes of a projectile at the end of a frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    FliesOn,
    /// Gone without a blast.
    Sinks,
    GoesOff(Blast),
}

impl Projectile {
    pub fn launch(
        record: &'static WeaponRecord,
        settings: ThrowSettings,
        position: Vector,
        velocity: Vector,
    ) -> Projectile {
        Projectile {
            record,
            position,
            velocity,
            in_water: false,
            fuse: record.fuse_at_start(settings),
            rest_left: record.rest_time,
            floor_bounce: record.floor_bounce(settings),
            resting: false,
            spent: false,
            place_in_order: 0,
            contacts: 0,
            landings: 0,
        }
    }

    /// Moves through one frame, past or into land and the characters at `obstacles`.
    pub fn fly(&mut self, obstacles: &[Vector], scene: &Scene) {
        (self.contacts, self.landings) = (0, 0);
        if self.resting && !is_wake_up_frame(self.place_in_order, scene) {
            return;
        }
        self.resting = false;

        let rules = scene.rules;
        let was_in_water = std::mem::take(&mut self.in_water);
        let under_water = self.position.y.pixel() > rules.water_row;
        if under_water && (was_in_water || !self.skim(obstacles, scene)) {
            // From here on nothing is in its way.
            self.velocity = water::sunk(self.velocity, WATER_DAMPING);
            self.in_water = true;
            self.position = self.position.saturating_add(self.velocity);
        } else {
            self.fall(obstacles, scene);
            self.drift(obstacles, scene);
            self.velocity = self.velocity.scaled_by(percent(self.record.air_keep));
            self.travel(obstacles, scene);
        }

        if !self.in_water && self.position.y.pixel() >= rules.kill_row {
            self.position.y = Fixed::from_pixels(rules.kill_row);
            self.in_water = true;
        }
        self.velocity = self.velocity.limited_to(rules.speed_cap);
        self.resting = !self.in_water && self.lies_still(obstacles, scene);
    }

    /// Bounces off the water if it comes in fast and flat. Returns whether it did.
    fn skim(&mut self, obstacles: &[Vector], scene: &Scene) -> bool {
        let Some(velocity) = water::skimmed(self.velocity, water::PROJECTILE_SKIM) else {
            return false;
        };
        let surface = Vector::new(self.position.x, Fixed::from_pixels(scene.rules.water_row));
        if self.is_blocked(surface, obstacles, scene) {
            return false;
        }
        (self.position, self.velocity) = (surface, velocity);
        true
    }

    fn fall(&mut self, obstacles: &[Vector], scene: &Scene) {
        if !self.lies_still(obstacles, scene) {
            self.velocity.y += scene.rules.gravity.fraction_of(self.record.gravity_share, 100);
        }
    }

    /// Something under it holds it. What goes off on contact never comes to rest: gravity presses it
    /// onto what is there, and that sets it off.
    fn lies_still(&self, obstacles: &[Vector], scene: &Scene) -> bool {
        self.record.on_contact != OnContact::GoesOff
            && self.velocity.is_zero()
            && self.is_blocked(self.position.offset_pixels(0, 1), obstacles, scene)
    }

    /// The wind does not press a projectile against what is right beside it.
    fn drift(&mut self, obstacles: &[Vector], scene: &Scene) {
        if self.record.wind_share == 0 {
            return;
        }
        let wind = scene.rules.wind;
        let downwind = if wind > Fixed::ZERO { 1 } else { -1 };
        if !self.is_blocked(self.position.offset_pixels(downwind, 0), obstacles, scene) {
            self.velocity.x += wind.fraction_of(self.record.wind_share, 100);
        }
    }

    /// Covers the frame's distance. After a contact, the rest of the frame goes on at the speed that the
    /// contact has left.
    fn travel(&mut self, obstacles: &[Vector], scene: &Scene) {
        let mut time_left = Fixed::ONE;
        while self.contacts < MAX_CONTACTS_PER_FRAME {
            let start = self.position;
            let in_the_way = obstacles_apart_from(start, obstacles);
            let blocked = |place| is_blocked(place, &in_the_way, scene.land).then_some(());
            let contact =
                move_until_contact(&mut self.position, self.velocity, &mut time_left, blocked);
            let Some((face, ())) = contact else {
                return;
            };
            self.contacts += 1;
            match self.record.on_contact {
                // This takes none of its speed: for the rest of the frame it still pushes on, and where it
                // ends up is where it goes off.
                OnContact::GoesOff => self.spent = true,
                OnContact::Bounces(bounce) => {
                    self.landings += i32::from(face == Face::Bottom);
                    self.bounce_off(face, bounce, scene.rules);
                }
            }
        }
    }

    /// Land and characters throw it back alike. Only characters step over small edges.
    fn bounce_off(&mut self, face: Face, bounce: Bounce, rules: &Rules) {
        let friction = rules.friction_share(bounce.friction_share);
        let Vector { x, y } = self.velocity;
        self.velocity = if face.is_side() {
            Vector::new(-x.scaled_by(percent(bounce.wall)), y.scaled_by(friction))
        } else {
            Vector::new(x.scaled_by(friction), -y.scaled_by(self.floor_bounce))
        };
        if self.velocity.x.abs() + self.velocity.y.abs() < rules.stop_threshold {
            self.velocity = Vector::ZERO;
        }
    }

    fn is_blocked(&self, place: Vector, obstacles: &[Vector], scene: &Scene) -> bool {
        is_blocked(place, &obstacles_apart_from(self.position, obstacles), scene.land)
    }

    /// The random numbers it draws while it flies. They decide nothing for the bodies there are so far, and
    /// only move on the sequence.
    pub fn draws_in_flight(&self) -> i32 {
        self.landings
    }

    /// The same for the second half of the frame, before it goes off.
    pub fn draws_of_step(&self) -> i32 {
        let is_moving = !self.velocity.is_zero();
        if is_moving && !self.in_water {
            2
        } else {
            0
        }
    }

    /// Tells what comes of the projectile. Nothing goes off under water.
    pub fn act(&mut self, land: &Land, rules: &Rules) -> Fate {
        if !self.in_water {
            self.run_clocks();
            self.spent |= (self.position.x.pixel() - land.width() / 2).abs() >= LOST_DISTANCE;
        }

        if self.position.y.pixel() >= rules.kill_row {
            Fate::Sinks
        } else if self.spent && !self.in_water {
            Fate::GoesOff(Blast::of_weapon(self.record, self.position))
        } else {
            Fate::FliesOn
        }
    }

    /// First the fuse burns down, then the time at rest runs out, and in the frame after that it goes off.
    fn run_clocks(&mut self) {
        if self.fuse > 0 {
            self.fuse = (self.fuse - MILLISECONDS_PER_FRAME).max(0);
        } else if self.rest_left == 0 {
            self.spent = true;
        } else if self.resting {
            self.rest_left = (self.rest_left - MILLISECONDS_PER_FRAME).max(0);
        }
    }
}

/// A character that already overlaps the projectile where it is now does not stop it.
fn obstacles_apart_from(start: Vector, characters: &[Vector]) -> Vec<Vector> {
    let overlaps = |&&character: &&Vector| PROJECTILE.meets(start, &CHARACTER, character);
    characters.iter().filter(|character| !overlaps(character)).copied().collect()
}

fn is_blocked(place: Vector, characters: &[Vector], land: &Land) -> bool {
    land.overlaps(&PROJECTILE, place)
        || characters.iter().any(|&character| PROJECTILE.meets(place, &CHARACTER, character))
}

#[cfg(test)]
pub(crate) mod tests;
