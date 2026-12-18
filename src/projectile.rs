//! Thrown bodies: how they fly, what they do where they touch something, and when they go off. Their
//! weapon's record has all the values.
//!
//! Rules: specs/06-projectile.md; specs/10-weapons.md, "Block B".

use crate::blast::Blast;
use crate::character::Facing;
use crate::fixed::Fixed;
use crate::flight::is_wake_up_frame;
use crate::land::Land;
use crate::obstacles::Blockers;
use crate::outline::{CHARACTER, PROJECTILE};
use crate::random::Random;
use crate::rules::Rules;
use crate::seeker::Steering;
use crate::sweep::{move_until_contact, Face, MAX_CONTACTS_PER_FRAME};
use crate::vector::Vector;
use crate::walker::{Outcome, Walk};
use crate::water;
use crate::weapon_record::{percent, Bounce, OnContact, ThrowSettings, WeaponRecord};
use crate::world::Scene;

const MILLISECONDS_PER_FRAME: i32 = 20;
/// Milliseconds on the fuse below which a body sounds its warning.
const FUSE_WARNING: i32 = 800;
/// A landing turns a body round by a draw out of 1024, of which only the last two digits count.
const TURN_CHANCES: u32 = 1024;
/// A sway takes the draw in 256ths.
const SWAY_PARTS: u32 = 256;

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
    /// Has not come to rest since it was made, under the setting that marks new bodies so (the resting
    /// mark -1). Gravity pulls it even where it lies.
    pub unsettled: bool,
    /// It goes off in this frame.
    pub spent: bool,
    /// Its place in the movement order, from 1 on.
    pub place_in_order: i32,
    /// How often it ran into something in the latest frame. Only for those who watch.
    pub contacts: usize,
    /// How often it may still come down on something, for one that counts.
    pub landings_left: Option<i32>,
    /// Where it is steered to, for a seeker that has a target.
    pub steering: Option<Steering>,
    /// What a walker is doing.
    pub walk: Option<Walk>,
    /// The number of the character that sent it off, for the keys that still reach it.
    pub owner: Option<usize>,
    /// A piece of another body has the number of the order in which pieces were made. Nothing goes by
    /// it; the cases tell pieces apart by it.
    pub piece_number: Option<usize>,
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
            unsettled: false,
            spent: false,
            place_in_order: 0,
            contacts: 0,
            landings_left: record.landings(),
            steering: None,
            walk: None,
            owner: None,
            piece_number: None,
        }
    }

    /// A walker walks the way it is sent. Others take no notice.
    pub fn walking(self, facing: Facing) -> Projectile {
        let walk = self.record.walking.map(|record| Walk::new(record, facing));
        Projectile { walk, ..self }
    }

    /// A seeker is steered toward the target from now on. Others take no notice.
    pub fn aimed_at(self, target: Option<Vector>) -> Projectile {
        let steering = self
            .record
            .seeking
            .zip(target)
            .map(|(seeking, target)| Steering::toward(target, seeking));
        Projectile { steering, ..self }
    }

    /// Moves through one frame, past or into land and the characters at `obstacles`. Each time it comes
    /// down on something it draws a random number.
    pub fn fly(&mut self, obstacles: &[Vector], scene: &Scene, random: &mut Random) {
        self.contacts = 0;
        // A walker does not doze: it walks in every frame in which it lies still.
        if self.resting && self.walk.is_none() && !is_wake_up_frame(self.place_in_order, scene) {
            return;
        }
        self.resting = false;
        if let Some(walk) = &mut self.walk {
            walk.came_down = false;
        }

        let rules = scene.rules;
        let was_in_water = std::mem::take(&mut self.in_water);
        let under_water = self.position.y.pixel() > rules.water_row;
        let flying_speed = self.walk.and_then(|walk| walk.flying_speed(under_water));
        if let Some(speed) = flying_speed {
            self.velocity = speed;
            self.travel(obstacles, scene, random);
        } else if under_water && (was_in_water || !self.skim(obstacles, scene)) {
            // From here on nothing is in its way.
            self.velocity = water::sunk(self.velocity, WATER_DAMPING);
            self.in_water = true;
            self.position = self.position.saturating_add(self.velocity);
        } else {
            self.fall(obstacles, scene);
            self.drift(obstacles, scene);
            self.velocity = self.velocity.scaled_by(percent(self.record.air_keep));
            self.travel(obstacles, scene, random);
        }

        if !self.in_water && self.position.y.pixel() >= rules.kill_row {
            self.position.y = Fixed::from_pixels(rules.kill_row);
            self.in_water = true;
        }
        self.velocity = self.velocity.limited_to(rules.speed_cap);
        self.resting = !self.in_water && self.lies_still(obstacles, scene);
        self.unsettled &= !self.resting;
        self.walk_on(obstacles, scene, random);
        if let Some(steering) = &mut self.steering {
            let scale = rules.seek_scale;
            self.velocity = steering.steer(self.position, self.velocity, scene.land, scale);
        }
    }

    /// A walker that has come down on a floor and lies still there takes a step after its physics pass.
    fn walk_on(&mut self, obstacles: &[Vector], scene: &Scene, random: &mut Random) {
        let Some(walk) = &mut self.walk else {
            return;
        };
        walk.on_floor = self.velocity.is_zero() && (walk.on_floor || walk.came_down);
        if !walk.walks() || self.spent {
            return;
        }
        match walk.step(&mut self.position, obstacles, scene, random) {
            (Outcome::Walks, _) => {}
            (Outcome::Jumps, speed) => self.velocity = speed,
            (Outcome::GoesOff, _) => self.spent = true,
        }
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
        // The move's contact deals with an unsettled body that lies on something.
        if self.unsettled || !self.lies_still(obstacles, scene) {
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
    fn travel(&mut self, obstacles: &[Vector], scene: &Scene, random: &mut Random) {
        let mut time_left = Fixed::ONE;
        while self.contacts < MAX_CONTACTS_PER_FRAME {
            let in_the_way = Blockers::from(self.position, obstacles, scene);
            let blocked = |place| in_the_way.block(place).then_some(());
            let contact =
                move_until_contact(&mut self.position, self.velocity, &mut time_left, blocked);
            let Some((face, ())) = contact else {
                return;
            };
            self.contacts += 1;
            let is_flying_walker = self.walk.is_some_and(|walk| walk.heading.is_some());
            match self.record.on_contact {
                // This takes none of its speed: for the rest of the frame it still pushes on, and where it
                // ends up is where it goes off.
                OnContact::GoesOff => self.spent = true,
                _ if is_flying_walker => self.spent = true,
                OnContact::Bounces(bounce) => {
                    if let Some(walk) = &mut self.walk {
                        // Each contact draws: a side may turn its look, which changes nothing here.
                        random.draw(scene.frame);
                        walk.came_down = face == Face::Bottom;
                    } else if face == Face::Bottom && !self.land(bounce, random, scene.frame) {
                        return;
                    }
                    self.bounce_off(face, bounce, scene.rules);
                }
            }
        }
    }

    /// It comes down on something. The last landing it may have sets it off where it is; any other one
    /// draws a number, which may turn it round and send it off to the side. Returns whether it bounces.
    fn land(&mut self, bounce: Bounce, random: &mut Random, frame: i32) -> bool {
        if let Some(left) = &mut self.landings_left {
            *left -= 1;
            if *left == 0 {
                self.spent = true;
                return false;
            }
        }
        let chance = random.draw(frame) % TURN_CHANCES % 100;
        if (chance as i32) < bounce.sideways_turn {
            let Vector { x, y } = self.velocity;
            let x = -x;
            let x = if x >= Fixed::ZERO { x + y.abs() } else { x - y.abs() };
            self.velocity = Vector::new(x, y);
        }
        true
    }

    /// In each frame in which it moves through the air, chance pushes it about, as much as its record says.
    /// Every body draws for that, even one that does not sway.
    pub fn sway(&mut self, random: &mut Random, frame: i32) {
        if self.velocity.is_zero() || self.in_water {
            return;
        }
        let mut push = || {
            let drawn = (random.draw(frame) / SWAY_PARTS % 65536) as i32 - 32768;
            Fixed::from_units(self.record.sway * drawn / 100)
        };
        let (x, y) = (push(), push());
        self.velocity = self.velocity + Vector::new(x, y);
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
        Blockers::from(self.position, obstacles, scene).block(place)
    }

    /// Whether a piece touches land or a character where it is made. Then it never flies (10, Block P,
    /// "Pieces", step 4).
    pub(crate) fn touches_at_start(&self, characters: &[Vector], land: &Land) -> bool {
        let meets = |&character: &Vector| PROJECTILE.meets(self.position, &CHARACTER, character);
        land.overlaps(&PROJECTILE, self.position) || characters.iter().any(meets)
    }

    /// Tells what comes of the projectile. Nothing goes off under water. One that may still come down on
    /// something goes off as soon as it lies still.
    pub fn act(&mut self, land: &Land, rules: &Rules) -> Fate {
        if !self.in_water {
            self.run_clocks();
            self.spent |= self.resting && self.landings_left.is_some_and(|left| left != 0);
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

    /// Whether this step has brought its fuse below the time at which some bodies sound a warning, from
    /// `fuse_before`. That happens only once.
    pub fn has_just_warned(&self, fuse_before: i32) -> bool {
        self.record.warns && fuse_before >= FUSE_WARNING && self.fuse < FUSE_WARNING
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

#[cfg(test)]
pub(crate) mod tests;
