//! Moving a body in a straight line until something is in the way.
//!
//! Rules: specs/02-flight-and-contact.md.

use crate::fixed::Fixed;
use crate::vector::{Axis, Vector};

/// A body that has run into something this often in one frame loses the rest of its move.
pub const MAX_CONTACTS_PER_FRAME: usize = 2;

/// The side of the body that touched something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Top,
    Bottom,
    Left,
    Right,
}

impl Face {
    pub fn is_side(self) -> bool {
        matches!(self, Face::Left | Face::Right)
    }

    /// The face that leads when moving along `axis`.
    fn leading(axis: Axis, backward: bool) -> Face {
        match (axis, backward) {
            (Axis::Horizontal, true) => Face::Left,
            (Axis::Horizontal, false) => Face::Right,
            (Axis::Vertical, true) => Face::Top,
            (Axis::Vertical, false) => Face::Bottom,
        }
    }

    /// Moves `coordinate` as far toward this face as its pixel goes, so that a blocked body
    /// touches the land instead of stopping a fraction short of it.
    fn press_against(self, coordinate: Fixed) -> Fixed {
        match self {
            Face::Top | Face::Left => coordinate.first_in_pixel(),
            Face::Bottom | Face::Right => coordinate.last_in_pixel(),
        }
    }
}

/// Where and when a move ran into something, and into what.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Contact<T> {
    obstacle: T,
    face: Face,
    /// The last free position, pressed against the obstacle.
    position: Vector,
    /// The share of the move that was done by then, 0.0 to 1.0.
    progress: Fixed,
}

/// Moves a body for what is left of the frame, `time_left` from 0.0 to 1.0, or up to the first
/// contact. `obstacle_at` tells what is in the way at a place. A contact takes its time off
/// `time_left`, so that the body can go on from there.
pub fn move_until_contact<T>(
    position: &mut Vector,
    velocity: Vector,
    time_left: &mut Fixed,
    obstacle_at: impl Fn(Vector) -> Option<T>,
) -> Option<(Face, T)> {
    let target = position.saturating_add(velocity.scaled_by(*time_left));
    let Some(contact) = first_contact(*position, target, obstacle_at) else {
        *position = target;
        return None;
    };
    *position = contact.position;
    *time_left -= time_left.scaled_by(contact.progress);
    Some((contact.face, contact.obstacle))
}

/// Follows the line from `start` to `target` and returns the first contact, or `None` if a body
/// gets to the target.
///
/// The body enters every pixel along the longer axis of the move, so it cannot jump through thin
/// walls however fast it is. A move that stays inside its pixel is always free, even when the body
/// is stuck in land.
fn first_contact<T>(
    start: Vector,
    target: Vector,
    obstacle_at: impl Fn(Vector) -> Option<T>,
) -> Option<Contact<T>> {
    if start.same_pixel(target) {
        return None;
    }
    let travel = target - start;
    let along = longer_axis(travel);
    let across = along.other();
    let length = travel.on(along).abs();
    let front = Face::leading(along, target.on(along) < start.on(along));
    let flank = Face::leading(across, target.on(across) < start.on(across));

    let mut here = start;
    let mut progress = Fixed::ZERO;
    while here.on(along) != target.on(along) {
        let ahead = here.with(along, next_pixel(here.on(along), target.on(along)));
        if let Some(obstacle) = obstacle_at(ahead) {
            let position = here.with(along, front.press_against(here.on(along)));
            return Some(Contact { obstacle, face: front, position, progress });
        }

        let remaining = (target.on(along) - ahead.on(along)).abs();
        progress = (length - remaining).divided_by(length);
        let drifted = start.on(across) + travel.on(across).scaled_by(progress);
        let next = ahead.with(across, drifted);
        let grazed = if next.same_pixel(ahead) { None } else { obstacle_at(next) };
        if let Some(obstacle) = grazed {
            let position = ahead.with(across, flank.press_against(here.on(across)));
            return Some(Contact { obstacle, face: flank, position, progress });
        }
        here = next;
    }
    None
}

/// Diagonal moves count as horizontal.
fn longer_axis(travel: Vector) -> Axis {
    if travel.x.abs() < travel.y.abs() {
        Axis::Vertical
    } else {
        Axis::Horizontal
    }
}

/// The next stop on the way to `goal`: the start of the neighbouring pixel, or the goal itself once
/// it is less than a pixel away.
fn next_pixel(from: Fixed, goal: Fixed) -> Fixed {
    let distance = goal - from;
    if distance.abs() < Fixed::PIXEL {
        goal
    } else if distance > Fixed::ZERO {
        (from + Fixed::PIXEL).first_in_pixel()
    } else {
        (from - Fixed::PIXEL).first_in_pixel()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::tests::{flat_floor, land_where};
    use crate::land::Land;

    fn at(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    /// The first contact of a character with this land.
    fn contact_with(land: &Land, start: Vector, target: Vector) -> Option<Contact<()>> {
        first_contact(start, target, |place| land.blocks(place).then_some(()))
    }

    #[test]
    fn free_flight_reaches_the_target() {
        let contact = contact_with(&flat_floor(), at(6586368, 3293184), at(6750208, 3325952));
        assert_eq!(contact, None);
    }

    #[test]
    fn a_wide_move_into_the_floor_stops_at_the_next_column() {
        let contact = contact_with(&flat_floor(), at(40763392, 11206655), at(40962972, 11222383));
        let expected = Contact {
            obstacle: (),
            face: Face::Bottom,
            position: at(40828928, 11206655),
            progress: Fixed::from_units(21520),
        };
        assert_eq!(contact, Some(expected));
    }

    #[test]
    fn a_contact_on_the_first_step_happens_before_any_progress() {
        // A wall whose first solid column is 110 stops the outline at column 105.
        let wall = land_where(|column, _| column >= 110);
        let start = at(105 * 65536 + 100, 100 * 65536 + 7);
        let contact = contact_with(&wall, start, at(120 * 65536, 100 * 65536 + 7));
        let expected = Contact {
            obstacle: (),
            face: Face::Right,
            position: at(105 * 65536 + 65535, 100 * 65536 + 7),
            progress: Fixed::ZERO,
        };
        assert_eq!(contact, Some(expected));
    }

    #[test]
    fn a_body_stuck_in_land_can_still_move_inside_its_pixel() {
        let rock = land_where(|_, _| true);
        assert_eq!(contact_with(&rock, at(6553600, 6553600), at(6553700, 6553700)), None);
        assert!(contact_with(&rock, at(6553600, 6553600), at(6553600, 6619136)).is_some());
    }
}
