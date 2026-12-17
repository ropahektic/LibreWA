//! The launcher's projectile: how it flies, and when that ends.
//!
//! Rules: specs/06-projectile.md.

use crate::blast::Blast;
use crate::fixed::Fixed;
use crate::land::Land;
use crate::outline::{CHARACTER, PROJECTILE};
use crate::rules::Rules;
use crate::sweep::{move_until_contact, MAX_CONTACTS_PER_FRAME};
use crate::vector::Vector;
use crate::water;
use crate::world::Scene;

/// The projectile goes off by itself after this many milliseconds.
const FUSE: i32 = 9000;
const MILLISECONDS_PER_FRAME: i32 = 20;

/// How much speed is left after each frame in the water: 52428.
const WATER_DAMPING: Fixed = Fixed::ratio(8, 10);

/// As far from the middle of the map as this, in pixels, nobody waits for a projectile any more.
const LOST_DISTANCE: i32 = 12500;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projectile {
    pub position: Vector,
    /// Pixels per frame.
    pub velocity: Vector,
    pub in_water: bool,
    /// Milliseconds until it goes off by itself.
    pub fuse: i32,
    /// It has touched something, and goes off in the same frame.
    pub spent: bool,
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
    pub fn launch(position: Vector, velocity: Vector) -> Projectile {
        Projectile { position, velocity, in_water: false, fuse: FUSE, spent: false }
    }

    /// Moves through one frame, past or into land and the characters at `obstacles`.
    pub fn fly(&mut self, obstacles: &[Vector], scene: &Scene) {
        let rules = scene.rules;
        let was_in_water = std::mem::take(&mut self.in_water);
        let under_water = self.position.y.pixel() > rules.water_row;
        if under_water && (was_in_water || !self.skim(obstacles, scene)) {
            // From here on nothing is in its way.
            self.velocity = water::sunk(self.velocity, WATER_DAMPING);
            self.in_water = true;
            self.position = self.position.saturating_add(self.velocity);
        } else {
            self.velocity.y += rules.gravity;
            self.drift(obstacles, scene);
            self.travel(obstacles, scene);
        }

        if !self.in_water && self.position.y.pixel() >= rules.kill_row {
            self.position.y = Fixed::from_pixels(rules.kill_row);
            self.in_water = true;
        }
        self.velocity = self.velocity.limited_to(rules.speed_cap);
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

    /// The wind does not press a projectile against what is right beside it.
    fn drift(&mut self, obstacles: &[Vector], scene: &Scene) {
        let wind = scene.rules.wind;
        let downwind = if wind > Fixed::ZERO { 1 } else { -1 };
        if !self.is_blocked(self.position.offset_pixels(downwind, 0), obstacles, scene) {
            self.velocity.x += wind;
        }
    }

    /// A contact spends the projectile but takes none of its speed: for the rest of the frame it
    /// still pushes on, and where it ends up is where it goes off.
    fn travel(&mut self, obstacles: &[Vector], scene: &Scene) {
        let mut time_left = Fixed::ONE;
        for _ in 0..MAX_CONTACTS_PER_FRAME {
            let start = self.position;
            let in_the_way = obstacles_apart_from(start, obstacles);
            let blocked = |place| is_blocked(place, &in_the_way, scene.land).then_some(());
            let contact =
                move_until_contact(&mut self.position, self.velocity, &mut time_left, blocked);
            if contact.is_none() {
                return;
            }
            self.spent = true;
        }
    }

    fn is_blocked(&self, place: Vector, obstacles: &[Vector], scene: &Scene) -> bool {
        is_blocked(place, &obstacles_apart_from(self.position, obstacles), scene.land)
    }

    /// Tells what comes of the projectile. Nothing goes off under water.
    pub fn act(&mut self, land: &Land, rules: &Rules) -> Fate {
        if !self.in_water {
            self.burn_fuse();
            self.spent |= (self.position.x.pixel() - land.width() / 2).abs() >= LOST_DISTANCE;
        }

        if self.position.y.pixel() >= rules.kill_row {
            Fate::Sinks
        } else if self.spent && !self.in_water {
            Fate::GoesOff(Blast::of_launcher(self.position))
        } else {
            Fate::FliesOn
        }
    }

    fn burn_fuse(&mut self) {
        if self.fuse == 0 {
            self.spent = true;
        } else {
            self.fuse = (self.fuse - MILLISECONDS_PER_FRAME).max(0);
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
mod tests {
    use super::*;
    use crate::land::tests::{flat_floor, land_where};

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    fn fly(projectile: &mut Projectile, obstacles: &[Vector], land: &Land, rules: &Rules) {
        projectile.fly(obstacles, &Scene { frame: 1, land, rules });
    }

    /// Flies one frame through empty air, under these rules.
    fn flown(position: Vector, velocity: Vector, rules: &Rules) -> Projectile {
        let mut projectile = Projectile::launch(position, velocity);
        fly(&mut projectile, &[], &Land::empty(1000, 400), rules);
        projectile
    }

    #[test]
    fn a_projectile_stops_at_a_character() {
        // The worked example of specs/06, "Contact".
        let rules = Rules { wind: Fixed::from_units(5617), ..Rules::default() };
        let mut projectile = Projectile::launch(vector(35165103, 6545866), vector(-660566, -26848));
        let land = Land::empty(1920, 696);
        fly(&mut projectile, &[vector(34144256, 6684672)], &land, &rules);
        assert!(projectile.spent);
        assert_eq!(projectile.position, vector(34668544, 6537435));
        assert_eq!(projectile.velocity, vector(-654949, -11120));
        let blast = Blast::of_launcher(vector(34668544, 6537435));
        assert_eq!(projectile.act(&land, &rules), Fate::GoesOff(blast));
    }

    #[test]
    fn a_character_that_overlaps_the_projectile_does_not_stop_it() {
        let start = vector(6553600, 6553600);
        let mut projectile = Projectile::launch(start, vector(655360, 0));
        fly(&mut projectile, &[start], &Land::empty(1000, 400), &Rules::default());
        assert_eq!((projectile.spent, projectile.position.x.pixel()), (false, 110));
    }

    #[test]
    fn wind_blows_unless_something_is_in_the_lee() {
        let wall = land_where(|column, _| column >= 104);
        let after_wind = |wind, land: &Land| {
            let rules = Rules { wind: Fixed::from_units(wind), ..Rules::default() };
            let mut projectile =
                Projectile::launch(Vector::ZERO.offset_pixels(100, 100), Vector::ZERO);
            fly(&mut projectile, &[], land, &rules);
            projectile.velocity
        };
        assert_eq!(after_wind(1872, &flat_floor()), vector(1872, 15728));
        assert_eq!(after_wind(1872, &wall), vector(0, 15728));
        assert_eq!(after_wind(-1872, &wall), vector(-1872, 15728));
    }

    #[test]
    fn the_speed_is_capped_after_the_move() {
        let rules = Rules { wind: Fixed::from_units(1000), ..Rules::default() };
        let start = Vector::ZERO.offset_pixels(100, 100);
        let projectile = flown(start, vector(2097152, 0), &rules);
        assert_eq!(projectile.position.x, start.x + Fixed::from_units(2098152));
        assert_eq!(projectile.velocity, vector(2097152, 15728));
    }

    #[test]
    fn water_slows_a_projectile_or_throws_it_back() {
        let rules = Rules { water_row: 100, ..Rules::default() };
        let start = Vector::ZERO.offset_pixels(100, 101);

        let slow = flown(start, vector(100000, 65536), &rules);
        // 65536 * 0.8 and 100000 * 0.8 round down.
        assert_eq!((slow.velocity, slow.in_water), (vector(79998, 52428 + 19660), true));

        let flat = vector(655360, 65536);
        let skimming = flown(start, flat, &rules);
        assert_eq!(skimming.velocity, vector(524280, -65536 + 15728));
        assert!(!skimming.in_water);
        assert_eq!(skimming.position.y, Fixed::from_pixels(100) + skimming.velocity.y);

        let mut sunken = Projectile { in_water: true, ..Projectile::launch(start, flat) };
        fly(&mut sunken, &[], &Land::empty(1000, 400), &rules);
        assert!(sunken.in_water);
    }

    #[test]
    fn a_projectile_under_the_kill_line_is_gone_without_a_blast() {
        let rules = Rules { kill_row: 120, ..Rules::default() };
        let start = Vector::ZERO.offset_pixels(100, 115);
        let mut projectile = flown(start, vector(0, 655360), &rules);
        assert_eq!(projectile.position.y, Fixed::from_pixels(120));
        assert!(projectile.in_water);
        assert_eq!(projectile.act(&Land::empty(1000, 400), &rules), Fate::Sinks);
    }

    #[test]
    fn nothing_stops_a_projectile_in_water_or_sets_it_off() {
        let rules = Rules { water_row: 100, kill_row: 300, ..Rules::default() };
        // Both the ground and a character are within reach of the first frame in the water.
        let land = land_where(|_, row| row >= 115);
        let start = Vector::ZERO.offset_pixels(100, 101);
        let mut projectile = Projectile::launch(start, vector(0, 2000000));
        let in_the_way = [start.offset_pixels(0, 20)];
        fly(&mut projectile, &in_the_way, &land, &rules);
        // 2000000 * 52428 / 65536 rounds down to 1599975.
        assert_eq!(projectile.velocity, vector(0, 1599975 + 19660));
        assert_eq!(projectile.position, start + projectile.velocity);
        assert_eq!(projectile.act(&land, &rules), Fate::FliesOn);
        assert_eq!(projectile.fuse, FUSE);

        let fates = std::iter::from_fn(|| {
            fly(&mut projectile, &in_the_way, &land, &rules);
            Some(projectile.act(&land, &rules))
        });
        let last = fates.take(1000).find(|fate| *fate != Fate::FliesOn);
        assert_eq!(last, Some(Fate::Sinks));
    }

    #[test]
    fn a_projectile_in_water_does_not_go_off_whatever_came_before() {
        let act = |column, fuse, spent| {
            let place = Vector::ZERO.offset_pixels(column, 0);
            let launched = Projectile::launch(place, Vector::ZERO);
            let mut projectile = Projectile { in_water: true, fuse, spent, ..launched };
            projectile.act(&Land::empty(1000, 400), &Rules::default())
        };
        assert_eq!(act(100, 0, false), Fate::FliesOn);
        assert_eq!(act(100, FUSE, true), Fate::FliesOn);
        assert_eq!(act(13000, FUSE, false), Fate::FliesOn);
    }

    #[test]
    fn the_fuse_ends_the_flight_after_451_frames() {
        let (land, rules) = (Land::empty(1000, 400), Rules::default());
        let frames_until_blast = |mut projectile: Projectile| {
            (1..1000).find(|_| projectile.act(&land, &rules) != Fate::FliesOn)
        };
        let projectile = Projectile::launch(Vector::ZERO, Vector::ZERO);
        assert_eq!(frames_until_blast(projectile.clone()), Some(451));
        // Water puts the fuse out.
        assert_eq!(frames_until_blast(Projectile { in_water: true, ..projectile }), None);
    }

    #[test]
    fn a_projectile_far_beside_the_map_goes_off() {
        let fate_at = |column| {
            let place = Vector::ZERO.offset_pixels(column, 0);
            let mut projectile = Projectile::launch(place, Vector::ZERO);
            projectile.act(&Land::empty(1000, 400), &Rules::default())
        };
        assert_eq!(fate_at(12999), Fate::FliesOn);
        assert!(matches!(fate_at(13000), Fate::GoesOff(_)));
        assert!(matches!(fate_at(-12000), Fate::GoesOff(_)));
    }
}
