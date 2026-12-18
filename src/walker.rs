//! Walkers: dropped bodies that walk once they lie on a floor, climb small steps, jump at walls and edges,
//! and go off at the end of their fuse. One of them flies when the fire key says so.
//!
//! Rules: specs/10-weapons.md, "Block W".

use crate::angle::Angle;
use crate::character::Facing;
use crate::fixed::Fixed;
use crate::land::Land;
use crate::obstacles::Blockers;
use crate::outline::PROJECTILE;
use crate::random::Random;
use crate::vector::Vector;
use crate::world::Scene;

/// A step is this many 100ths of two pixels.
const STEP_UNITS: i32 = 131072;
/// It climbs or goes down this many pixels in one step at most.
const CLIMB: i32 = 4;
/// Where it looks for walls ahead, and for room above, when it is one that jumps at walls.
const FAR_LOOK: (i32, i32) = (60, -8);
const NEAR_LOOK: (i32, i32) = (30, 0);
const ROOM_ABOVE: i32 = -48;
/// A jump is the record's strength in 50ths of 2.5 to 3.5 pixels a frame, by chance.
const LEAST_JUMP: i32 = 163840;
/// The owner's jump makes its walkers jump so.
pub(crate) const OWNERS_JUMP: Leap = Leap { angle: 40, strength: 25 };
/// A flying walker flies at 8 pixels a frame, 4 in the water, and turns by 1456 a frame.
const FLYING_SPEED: i32 = 8;
const FLYING_SPEED_IN_WATER: i32 = 4;
pub(crate) const FLYING_TURN: i32 = 1456;
/// What a released flying walker keeps of its speed.
const RELEASE_PARTS: i32 = 3;

/// An angle in whole degrees, and a strength. A negative angle sets the walker off instead; 0 is no jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leap {
    pub angle: i32,
    pub strength: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct WalkRecord {
    /// In 100ths of two pixels a frame.
    pub step: i32,
    /// What it does where the floor ends.
    pub edge: Leap,
    /// What it does where a wall is in its way.
    pub wall: Leap,
}

pub const WALKER: &WalkRecord = &WalkRecord {
    step: 100,
    edge: Leap { angle: 0, strength: 0 },
    wall: Leap { angle: 25, strength: 100 },
};

pub const RARER_WALKER: &WalkRecord = &WalkRecord {
    step: 33,
    edge: Leap { angle: 45, strength: 25 },
    wall: Leap { angle: 0, strength: 100 },
};

pub const HERD_WALKER: &WalkRecord =
    &WalkRecord { step: 100, wall: Leap { angle: -1, strength: 100 }, ..*RARER_WALKER };

/// What a walker is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Walk {
    pub record: &'static WalkRecord,
    /// The way it walks.
    pub facing: Facing,
    /// It lies on a floor, and walks.
    pub on_floor: bool,
    /// Its last contact in the latest physics pass was with its bottom face.
    pub came_down: bool,
    /// A flying walker that has taken off, with its heading.
    pub heading: Option<Angle>,
    /// A flying walker that has been let go: it only falls.
    pub released: bool,
}

/// How a step ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Moved(Vector),
    Blocked,
    /// No floor ahead: the walker goes on into the air.
    Edge(Vector),
}

/// What the walking step comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Walks,
    Jumps,
    GoesOff,
}

impl Walk {
    pub fn new(record: &'static WalkRecord, facing: Facing) -> Walk {
        Walk { record, facing, on_floor: false, came_down: false, heading: None, released: false }
    }

    pub fn walks(&self) -> bool {
        self.on_floor && self.heading.is_none() && !self.released
    }

    fn sign(&self) -> i32 {
        self.facing.sign()
    }

    /// It leaves the ground with a speed that chance makes a little larger or smaller.
    pub fn jump(&mut self, leap: Leap, random: &mut Random, frame: i32) -> Vector {
        let drawn = (random.draw(frame) % 65536) as i32;
        let speed = Fixed::from_units((drawn + LEAST_JUMP) * leap.strength * 2 / 100);
        let angle = Angle::from_units(leap.angle * 65536 / 360);
        self.on_floor = false;
        let across = angle.sin().scaled_by(speed).times(self.sign());
        Vector::new(across, -angle.cos().scaled_by(speed))
    }

    /// One step along the floor from `position`, which may be changed. Returns what comes of it, and the
    /// speed of a jump.
    pub fn step(
        &mut self,
        position: &mut Vector,
        obstacles: &[Vector],
        scene: &Scene,
        random: &mut Random,
    ) -> (Outcome, Vector) {
        let record = self.record;
        let start = *position;
        let free = |place: Vector| !Blockers::from(start, obstacles, scene).block(place);
        let across = Fixed::from_units(record.step * STEP_UNITS / 100).times(self.sign());
        let step = self.step_to(Vector::new(start.x + across, start.y), &free);
        let mut spot = match step {
            Step::Moved(spot) | Step::Edge(spot) => {
                if free(spot) {
                    *position = spot;
                }
                spot
            }
            Step::Blocked => start,
        };
        let mut wants_jump = false;
        match step {
            Step::Edge(_) => {
                self.on_floor = false;
                if record.edge.angle < 0 {
                    return (Outcome::GoesOff, Vector::ZERO);
                }
                if record.edge.angle > 0 && record.wall.angle != 1 {
                    return (Outcome::Jumps, self.jump(record.edge, random, scene.frame));
                }
                wants_jump = record.wall.angle >= 0;
            }
            Step::Blocked => {
                if record.wall.angle >= 0 {
                    self.facing = self.facing.turned();
                }
                wants_jump = true;
            }
            Step::Moved(_) => {}
        }
        if spot.y.pixel() >= scene.rules.water_row {
            spot.y = Fixed::from_pixels(scene.rules.water_row - 1);
            wants_jump = true;
        }
        if record.wall.angle > 0 {
            let here = *position;
            let look = |(ahead, down): (i32, i32)| here.offset_pixels(ahead * self.sign(), down);
            let climbed = (spot.y - start.y).abs() >= Fixed::from_pixels(CLIMB);
            wants_jump |= climbed || !free(look(FAR_LOOK)) || !free(look(NEAR_LOOK));
            wants_jump &= free(here.offset_pixels(0, ROOM_ABOVE));
        }
        if !scene.land.overlaps(&PROJECTILE, spot) {
            *position = spot;
        }
        if !wants_jump {
            return (Outcome::Walks, Vector::ZERO);
        }
        match record.wall.angle {
            angle if angle < 0 => (Outcome::GoesOff, Vector::ZERO),
            0 => (Outcome::Walks, Vector::ZERO),
            _ => (Outcome::Jumps, self.jump(record.wall, random, scene.frame)),
        }
    }

    /// Up a small step where the way ahead is not free; down to the floor where it is, if that is near.
    fn step_to(&self, ahead: Vector, free: &impl Fn(Vector) -> bool) -> Step {
        if !free(ahead) {
            let up = (1..=CLIMB).map(|rows| ahead.offset_pixels(0, -rows)).find(|&spot| free(spot));
            return up.map_or(Step::Blocked, Step::Moved);
        }
        let mut spot = ahead;
        for _ in 0..CLIMB {
            if !free(spot.offset_pixels(0, 1)) {
                return Step::Moved(spot);
            }
            spot = spot.offset_pixels(0, 1);
        }
        Step::Edge(ahead)
    }

    /// The speed of a flying walker that has taken off.
    pub fn flying_speed(&self, in_water: bool) -> Option<Vector> {
        let heading = self.heading?;
        let pixels = if in_water { FLYING_SPEED_IN_WATER } else { FLYING_SPEED };
        Some(Vector::new(heading.sin().times(pixels), -heading.cos().times(pixels)))
    }

    /// The fire key makes a flying walker take off, straight up, or lets it go once it flies.
    pub fn take_off_or_let_go(&mut self, velocity: &mut Vector) {
        if self.heading.is_some() {
            (self.heading, self.released) = (None, true);
            *velocity = Vector::new(
                velocity.x.fraction_of(1, RELEASE_PARTS),
                velocity.y.fraction_of(1, RELEASE_PARTS),
            );
        } else if !self.released {
            (self.heading, self.on_floor) = (Some(Angle::ZERO), false);
            *velocity = Vector::ZERO;
        }
    }

    /// Left and right turn a flying walker.
    pub fn turn(&mut self, turns: i32) {
        if let Some(heading) = &mut self.heading {
            *heading = Angle::from_units(heading.units() + turns * FLYING_TURN);
        }
    }
}

/// Whether the land alone leaves room for a walker here.
pub fn is_free_of_land(place: Vector, land: &Land) -> bool {
    !land.overlaps(&PROJECTILE, place)
}

#[cfg(test)]
mod tests;
