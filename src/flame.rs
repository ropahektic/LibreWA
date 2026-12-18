//! Flames: small bodies with rules of their own. They fall and drift, burn holes, set others going beside
//! them, and hurt whoever they touch, a little at a time.
//!
//! Rules: specs/10-weapons.md, "Flames".

use crate::blast::Blast;
use crate::character::{Character, State};
use crate::fixed::Fixed;
use crate::land::Land;
use crate::random::Random;
use crate::rope::keys::lose_hold;
use crate::rules::Rules;
use crate::vector::Vector;

const MILLISECONDS_PER_FRAME: i32 = 20;
/// The most strength a flame has.
const FULL_STRENGTH: i32 = 65535;
/// What a flame keeps of its speed in a frame: 58982.
const AIR_KEEP: Fixed = Fixed::ratio(9, 10);
/// Gravity pulls twice as hard on a flame as on anything else.
const GRAVITY_TIMES: i32 = 2;
/// A flame tests its way in so many parts of a frame at least, and in finer ones when it is fast.
const WHOLE_SWEEP: i32 = 65500;
const SWEEP_STEP: i32 = 655;
/// Below this speed (in either direction) the sweep takes its coarsest steps.
const SLOWEST_FINE_SWEEP: i32 = 3;
/// Slower than this (both ways together, 5 pixels) a flame no longer counts as moving.
const MOVING_SPEED: i32 = 327679;
/// A flame reaches this far, and by 15 units more for each unit of its strength.
const LEAST_REACH: i32 = 327680;
const REACH_PER_STRENGTH: i32 = 15;
/// In one frame of every 16 it touches nobody; which one depends on the children it has left.
const FRAMES_PER_REST: i32 = 16;
/// After touching somebody, a flame waits 100 milliseconds and up to 127 more by chance.
const LEAST_COOL_DOWN: u32 = 100;
const COOL_DOWN_SPREAD: u32 = 128;
/// It sets others going only while it is this strong, a tenth of its full strength.
const STRENGTH_TO_SPREAD: i32 = 6553;
/// The others start this far beside it, and 0 to 3 pixels more by chance.
const LEAST_SPREAD: i32 = 3;
const SPREAD_CHANCES: u32 = 4;
/// They look this many rows up for a free place.
const ROWS_TO_SPREAD: i32 = 7;
/// What the others keep of its speed.
const SPEED_PASSED_ON: (i32, i32) = (3, 4);
/// What a flame burns builds up by a fortieth of its strength a frame.
const BURN_PARTS: i32 = 40;
/// The push of a flame on whoever it touches: an eighth of its speed, and its direction toward a point
/// 8 pixels above the character, made a little steeper.
const PUSH_PARTS: i32 = 8;
const AIM_ABOVE: i32 = 8;
const STEEPER: Fixed = Fixed::from_units(19660);
/// A blast reaches flames 4 pixels (along both axes together) for each point of its damage, and for one
/// point more.
const BLAST_REACH_PER_POINT: i32 = 4;
/// Draws that decide nothing: when a flame is made, and at the end of its step.
const DRAWS_TO_LOOK: i32 = 1;
const DRAWS_AT_END_OF_STEP: i32 = 2;

/// What all flames of one start have in common.
#[derive(Debug, PartialEq, Eq)]
pub struct FlameRecord {
    /// -1 or 1: it sets one other going on that side; 0: on both.
    pub side: i32,
    /// The health that a touch takes.
    pub damage: i32,
    /// Milliseconds that a flame burns, which set how fast it dies down.
    pub burn_time: i32,
    /// Milliseconds before it sets others going.
    pub spawn_gap: i32,
    /// How many generations of others may follow it.
    pub children: i32,
    /// It does not die down by itself, and burns no holes; touching somebody costs it strength instead.
    pub lasting: bool,
}

pub const OF_KEG: &FlameRecord = &FlameRecord {
    side: 0,
    damage: 1,
    burn_time: 5000,
    spawn_gap: 100,
    children: 15,
    lasting: false,
};

pub const OF_FIRE_BOTTLE: &FlameRecord =
    &FlameRecord { burn_time: 4000, children: 20, lasting: true, ..*OF_KEG };

pub const OF_FIRE_STRIKE: &FlameRecord =
    &FlameRecord { burn_time: 6250, spawn_gap: 66, children: 30, ..*OF_KEG };

/// The settings of fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FireRules {
    /// The most flames there are at a time.
    pub cap: usize,
    /// Times the rate at which it dies down: the strength that a lasting flame loses by a touch.
    pub hit_cost: i32,
    /// The strength that a lasting flame loses at the end of each turn.
    pub turn_cost: i32,
}

impl Default for FireRules {
    /// The spec gives no standard for the two costs. Without them, lasting flames lose nothing.
    fn default() -> FireRules {
        FireRules { cap: 64, hit_cost: 0, turn_cost: 0 }
    }
}

/// Where a flame begins, and what it inherits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlameStart {
    pub record: &'static FlameRecord,
    pub position: Vector,
    pub velocity: Vector,
    pub side: i32,
    pub children: i32,
}

impl FlameStart {
    /// The first flame of a record, here and at this speed.
    pub fn new(record: &'static FlameRecord, position: Vector, velocity: Vector) -> FlameStart {
        FlameStart { record, position, velocity, side: record.side, children: record.children }
    }

    /// Finds a free place on this side, a few pixels away and up to six rows higher. If there is none, the
    /// next one goes the other way, and this one starts where it is.
    fn place_beside(&mut self, land: &Land, random: &mut Random, frame: i32) {
        let beside = (random.draw(frame) % SPREAD_CHANCES) as i32 + LEAST_SPREAD;
        let column = self.position.x.pixel() + beside * self.side;
        let row = self.position.y.pixel();
        let free = (0..ROWS_TO_SPREAD).map(|up| row - up).find(|&row| !land.is_solid(column, row));
        match free {
            Some(row) => self.position = Vector::ZERO.offset_pixels(column, row),
            None => self.side = -self.side,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flame {
    pub record: &'static FlameRecord,
    pub position: Vector,
    pub velocity: Vector,
    /// From 0 to 65535. At 0 it is out.
    pub strength: i32,
    /// Milliseconds until it sets others going; -1 once it has.
    pub spawn_clock: i32,
    /// The strength it loses in a frame in which it dies down.
    pub burn_rate: i32,
    /// What it will burn next, up to 1.0.
    pub burn_store: i32,
    /// Milliseconds before it can touch anybody again.
    pub cool_down: i32,
    pub moving: bool,
    /// It has come down on land since a blast last threw it.
    pub landed: bool,
    pub side: i32,
    pub children: i32,
    /// It has gone out, and is no longer in the world.
    pub is_out: bool,
    /// It goes out at the end of its step, as too many burn.
    pub goes_out_after_step: bool,
}

impl Flame {
    /// Takes two random numbers, of which the second sets how fast it dies down.
    pub fn new(start: FlameStart, random: &mut Random, frame: i32) -> Flame {
        random.skip(DRAWS_TO_LOOK, frame);
        let burn_time = start.record.burn_time.max(1);
        let chance = (random.draw(frame) % 65536) as i32 / 500;
        Flame {
            record: start.record,
            position: start.position,
            velocity: start.velocity,
            strength: FULL_STRENGTH,
            spawn_clock: 0,
            burn_rate: 65536000 / (burn_time * 50) + chance,
            burn_store: 0,
            cool_down: 0,
            moving: true,
            landed: false,
            side: start.side,
            children: start.children,
            is_out: false,
            goes_out_after_step: false,
        }
    }

    /// The first part of its step: it falls and drifts, unless it lies still on land. Returns whether it
    /// has moved.
    pub fn fall(&mut self, land: &Land, rules: &Rules, random: &mut Random, frame: i32) -> bool {
        let Vector { x, y } = self.position;
        if self.velocity.is_zero() && land.is_solid(x.pixel(), y.pixel() + 1) {
            return false;
        }
        let mut chance = || Fixed::from_units((random.draw(frame) % 65536) as i32 - 32768);
        let (across, down) = (chance(), chance());
        let gravity = rules.gravity.times(GRAVITY_TIMES);
        self.velocity = Vector::new(
            (self.velocity.x + rules.wind + across).scaled_by(AIR_KEEP),
            (self.velocity.y + gravity + down).scaled_by(AIR_KEEP),
        );
        let start = self.position;
        let free = self.last_free_point(land);
        if free == start {
            return false;
        }
        self.position = free;
        if land.is_solid(free.x.pixel(), free.y.pixel() + 1) {
            self.velocity = Vector::ZERO;
        }
        true
    }

    /// Follows its way through the frame in small parts, until land is in it.
    fn last_free_point(&mut self, land: &Land) -> Vector {
        let fastest = self.velocity.x.abs().max(self.velocity.y.abs()).units();
        let step = if fastest < SLOWEST_FINE_SWEEP {
            SWEEP_STEP
        } else {
            let fine = i64::from(WHOLE_SWEEP) * 65536 / i64::from(fastest);
            SWEEP_STEP.min(fine as i32)
        };
        let start = self.position;
        let mut free = start;
        let mut part = 0;
        loop {
            let share = Fixed::from_units(part);
            let point = start + self.velocity.scaled_by(share);
            if land.is_solid(point.x.pixel(), point.y.pixel()) {
                self.velocity = Vector::ZERO;
                self.landed = true;
                return free;
            }
            free = point;
            if part == WHOLE_SWEEP {
                return free;
            }
            part = (part + step).min(WHOLE_SWEEP);
        }
    }

    pub fn cool_off(&mut self) {
        self.cool_down = (self.cool_down - MILLISECONDS_PER_FRAME).max(0);
    }

    /// Whether it can touch somebody in this frame.
    pub fn can_touch(&self, frame: i32) -> bool {
        self.cool_down == 0 && (frame.wrapping_add(self.children)).rem_euclid(FRAMES_PER_REST) != 0
    }

    /// Whether a character there is near enough to be touched.
    pub fn reaches(&self, position: Vector) -> bool {
        let reach = Fixed::from_units(self.strength * REACH_PER_STRENGTH + LEAST_REACH);
        let Vector { x, y } = position - self.position;
        x.abs() < reach && y.abs() < reach
    }

    /// The speed it gives to a character there.
    pub fn push_on(&self, position: Vector) -> Vector {
        let offset = position - Vector::ZERO.offset_pixels(0, AIM_ABOVE) - self.position;
        let Vector { x, y } = offset.divided_by_length(offset.coarse_length());
        let y = if y >= Fixed::ZERO { y + STEEPER } else { y - STEEPER };
        let Vector { x: vx, y: vy } = self.velocity;
        Vector::new(vx.fraction_of(1, PUSH_PARTS) + x, vy.fraction_of(1, PUSH_PARTS) + y)
    }

    /// Hurts and pushes a character, as a blast would. A character on the rope lets go, as after a blast.
    pub fn touch(&self, character: &mut Character, rules: &Rules) {
        character.velocity = character.velocity + self.push_on(character.position);
        if character.state == State::Rope {
            lose_hold(character, rules);
        }
        character.enter(State::Sliding);
        character.lose_health(self.record.damage * rules.damage_factor);
    }

    /// After a touch it waits a while, and a lasting one pays for it.
    pub fn after_touch(&mut self, random: &mut Random, frame: i32, rules: &FireRules) {
        let wait = random.draw(frame) % COOL_DOWN_SPREAD + LEAST_COOL_DOWN;
        self.cool_down = wait as i32;
        if self.record.lasting {
            self.strength -= rules.hit_cost * self.burn_rate;
        }
    }

    /// Once its time has come and it is still strong, it sets others going beside it, on one side or both.
    pub fn spread(&mut self, land: &Land, random: &mut Random, frame: i32) -> Vec<FlameStart> {
        if self.spawn_clock < 0 || self.strength < STRENGTH_TO_SPREAD || self.children < 1 {
            return Vec::new();
        }
        self.spawn_clock += MILLISECONDS_PER_FRAME;
        if self.spawn_clock < self.record.spawn_gap {
            return Vec::new();
        }
        let (kept, of) = SPEED_PASSED_ON;
        let velocity = Vector::new(
            self.velocity.x.fraction_of(kept, of),
            self.velocity.y.fraction_of(kept, of),
        );
        let mut start = FlameStart {
            record: self.record,
            position: self.position,
            velocity,
            side: self.side,
            children: self.children - 1,
        };
        let sides: &[i32] = if self.side == 0 { &[-1, 1] } else { &[self.side] };
        let started = sides.iter().map(|&side| {
            start.side = side;
            start.place_beside(land, random, frame);
            start
        });
        let started = started.collect();
        (self.spawn_clock, self.children) = (-1, 0);
        started
    }

    /// What does not last dies down while it lies still.
    pub fn die_down(&mut self, has_moved: bool) {
        if !self.record.lasting && !has_moved {
            self.strength -= self.burn_rate;
        }
    }

    pub fn is_gone(&self, rules: &Rules) -> bool {
        self.strength <= 0 || self.position.y.pixel() >= rules.water_row
    }

    /// The end of its step. Draws that decide nothing come first.
    pub fn finish_step(&mut self, land: &mut Land, random: &mut Random, frame: i32) {
        random.skip(DRAWS_AT_END_OF_STEP, frame);
        if !self.record.lasting {
            self.burn(land);
        }
        let Vector { x, y } = self.velocity;
        if self.moving && x.abs().units() + y.abs().units() <= MOVING_SPEED {
            self.moving = false;
        }
        if self.goes_out_after_step {
            self.is_out = true;
        }
    }

    /// It burns as soon as it has come down, and then whenever enough has built up.
    fn burn(&mut self, land: &mut Land) {
        if self.landed && self.moving {
            self.moving = false;
        } else {
            self.burn_store += self.strength / BURN_PARTS;
            if self.burn_store < 65536 {
                return;
            }
            self.burn_store %= 65536;
        }
        let (rows, middle) = burnt_shape(self.strength);
        let (column, row) = (self.position.x.pixel() - middle, self.position.y.pixel() - middle);
        for (down, pixels) in (0..).zip(rows) {
            for (across, pixel) in (0..).zip(pixels.bytes()) {
                if pixel == b'#' {
                    land.remove_pixel(column + across, row + down);
                }
            }
        }
    }

    /// A blast makes it stronger and throws it. Its damage counts with the factor, as the blast reaches
    /// characters with it too.
    pub fn take_blast(&mut self, blast: &Blast) {
        let damage = blast.damage * blast.factor;
        let offset = self.position - blast.center;
        let apart = i64::from(offset.x.units()).abs() + i64::from(offset.y.units()).abs();
        let reach = i64::from((damage + 1) * BLAST_REACH_PER_POINT * 65536);
        if apart == 0 || apart > reach {
            return;
        }
        let reach = Fixed::from_units(reach as i32);
        let left = Fixed::from_units(reach.units() - apart as i32).divided_by(reach);
        let points = (i64::from(damage) * i64::from(left.units())).div_euclid(65536) as i32;
        let gained = (points % 65536) * 65536 / 100;
        self.strength = (self.strength + gained).min(FULL_STRENGTH);
        let Vector { x, y } = offset.divided_by_length(offset.coarse_length());
        let push = |part: Fixed| Fixed::from_units(part.units() * points / 2);
        self.velocity = self.velocity + Vector::new(push(x), push(y));
        (self.moving, self.landed) = (true, false);
    }

    /// The end of a turn wears down what lasts.
    pub fn tire(&mut self, rules: &FireRules) {
        if self.record.lasting {
            self.strength = (self.strength - rules.turn_cost).min(FULL_STRENGTH);
        }
    }
}

/// The pixels that a flame of this strength burns away, row by row, and the column and row of its middle.
fn burnt_shape(strength: i32) -> (&'static [&'static str], i32) {
    const LARGE: [&str; 6] = [".####.", "######", "######", "######", "######", ".####."];
    const MEDIUM: [&str; 5] = [".###.", "#####", "#####", "#####", ".###."];
    const SMALL: [&str; 4] = [".##.", "####", "####", ".##."];
    const TINY: [&str; 3] = [".#.", "###", ".#."];
    match strength {
        49152.. => (&LARGE, 3),
        32768.. => (&MEDIUM, 2),
        16384.. => (&SMALL, 2),
        _ => (&TINY, 1),
    }
}

#[cfg(test)]
mod tests;
