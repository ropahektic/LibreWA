//! Seekers: the launcher's shot, steered toward a target point after every physics pass. The flying seeker
//! also looks ahead and turns away from land.
//!
//! Rules: specs/10-weapons.md, "Block S".

use crate::angle::Angle;
use crate::fixed::Fixed;
use crate::land::Land;
use crate::vector::Vector;

const MILLISECONDS_PER_FRAME: i32 = 20;
/// Neither part of a steered speed is ever faster than this.
const STEERED_CAP: Fixed = Fixed::from_pixels(16);
/// Nearer to the target than a pixel, the pull lets go.
const NEAREST_PULL: Fixed = Fixed::ONE;
/// The pull is the larger the further the target is, from a quarter of the scale to all of it.
const LEAST_PULL_PARTS: i32 = 4;
/// The flying seeker looks for land this far above and below, in this order.
const SIDE_LOOKS: [i32; 4] = [5, 10, 15, 20];
/// It looks ahead at most this far, and 20 pixels a step, but never past the target.
const LONGEST_LOOK: i32 = 300;
const LOOK_STEP: i32 = 20;
/// Each look ahead moves 10 times the heading.
const LOOK_STRIDE: i32 = 10;
/// Land ahead turns it by what is left of the look, in 700ths of a full turn per pixel.
const TURN_PARTS: i32 = 700;
/// With land ahead it flies at 12 pixels a frame.
const SPEED_NEAR_LAND: Fixed = Fixed::from_pixels(12);

/// What makes a weapon a seeker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seeking {
    /// Milliseconds before the steering begins.
    pub delay: i32,
    /// Milliseconds that it steers.
    pub time: i32,
    pub flies: bool,
}

pub const SEEKING_SHOT: Seeking = Seeking { delay: 500, time: 3500, flies: false };
pub const FLYING_SEEKER: Seeking = Seeking { delay: 505, time: 4540, flies: true };

/// Where a seeker is steered to, and how far the steering has got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Steering {
    pub target: Vector,
    pub flies: bool,
    pub delay: i32,
    pub time_left: i32,
    /// Unset until the steering begins.
    pub speed: Option<Vector>,
}

impl Steering {
    pub fn toward(target: Vector, seeking: Seeking) -> Steering {
        Steering {
            target,
            flies: seeking.flies,
            delay: seeking.delay,
            time_left: seeking.time,
            speed: None,
        }
    }

    /// One steering step for a body here at this speed. Returns its new speed. `scale` is the world's.
    pub fn steer(&mut self, position: Vector, velocity: Vector, land: &Land, scale: i32) -> Vector {
        if self.delay != 0 {
            self.delay = count_down(self.delay);
            return velocity;
        }
        if self.time_left == 0 {
            return velocity;
        }
        let mut velocity = velocity;
        let mut speed = self.speed.unwrap_or(velocity);
        if let Some(pulled) = pull(speed, self.target - position, scale) {
            (speed, velocity) = (pulled, pulled);
        }
        if self.flies {
            speed = fly(speed, position, self.target, land);
            velocity = speed;
        }
        self.speed = Some(speed);
        self.time_left = count_down(self.time_left);
        velocity
    }
}

fn count_down(milliseconds: i32) -> i32 {
    let left = milliseconds - MILLISECONDS_PER_FRAME;
    if left < 1 {
        0
    } else {
        left
    }
}

/// The steering speed pulled toward the target, `offset` away. None if it does not pull.
fn pull(speed: Vector, offset: Vector, scale: i32) -> Option<Vector> {
    let distance = offset.coarse_length();
    if distance < NEAREST_PULL || scale == 0 {
        return None;
    }
    let toward = offset.divided_by_length(distance);
    let full = Fixed::from_pixels(scale);
    let least = full.fraction_of(1, LEAST_PULL_PARTS);
    let strength = (full - distance).max(least).min(full).fraction_of(1, scale);
    let pulled = |part: Fixed, along: Fixed| part + along.scaled_by(strength).times(2);
    Some(capped(Vector::new(pulled(speed.x, toward.x), pulled(speed.y, toward.y))))
}

/// The faster part is kept within the cap, and the other one shrinks with it.
fn capped(speed: Vector) -> Vector {
    let Vector { x, y } = speed;
    let within = |part: Fixed| part.max(-STEERED_CAP).min(STEERED_CAP);
    if x.abs() > STEERED_CAP {
        let kept = within(x);
        Vector::new(kept, kept.scaled_by(y).divided_by(x))
    } else if y.abs() > STEERED_CAP {
        let kept = within(y);
        Vector::new(kept.scaled_by(x).divided_by(y), kept)
    } else {
        speed
    }
}

/// The flying seeker's own step: it keeps its heading unless land is ahead, and then turns away from the
/// side on which land is near.
fn fly(speed: Vector, position: Vector, target: Vector, land: &Land) -> Vector {
    let to_target = (target - position).coarse_length();
    let mut pace = speed.coarse_length();
    let heading = speed.divided_by_length(pace);
    let mut angle = Angle::of_direction(heading.x, -heading.y);
    let side = side_of_land(position, land);
    let mut left = to_target.pixel().min(LONGEST_LOOK);
    let mut probe = position;
    loop {
        if land.is_solid(probe.x.pixel(), probe.y.pixel()) {
            let away = match side {
                0 => target.x - position.x > Fixed::ZERO && speed.x > Fixed::ZERO,
                1 => speed.x > Fixed::ZERO,
                _ => speed.x < Fixed::ZERO,
            };
            let turn = if away { -left } else { left };
            angle = Angle::from_units(angle.units() + turn * 65536 / TURN_PARTS);
            pace = SPEED_NEAR_LAND;
            break;
        }
        let step = Vector::new(angle.sin().times(LOOK_STRIDE), -angle.cos().times(LOOK_STRIDE));
        probe = probe + step;
        left -= LOOK_STEP;
        if left <= 0 {
            break;
        }
    }
    let within = |part: Fixed| part.max(-STEERED_CAP).min(STEERED_CAP);
    Vector::new(within(pace.scaled_by(angle.sin())), within(-pace.scaled_by(angle.cos())))
}

/// -1 for land above, 1 for land below, looking nearest first; 0 if there is none near.
fn side_of_land(position: Vector, land: &Land) -> i32 {
    let (column, row) = (position.x.pixel(), position.y.pixel());
    for distance in SIDE_LOOKS {
        if land.is_solid(column, row - distance) {
            return -1;
        }
        if land.is_solid(column, row + distance) {
            return 1;
        }
    }
    0
}

#[cfg(test)]
mod tests;
