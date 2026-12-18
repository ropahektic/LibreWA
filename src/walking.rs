//! Walking: following the ground one step at a time.
//!
//! Rules: specs/03-standing-walking-jumping.md.

use crate::character::{Character, Facing, State};
use crate::fixed::Fixed;
use crate::obstacles::{Bystander, Obstacles};
use crate::vector::Vector;
use crate::world::Scene;

/// The highest step, up or down, a walking character takes.
const STEP_HEIGHT: i32 = 8;
/// How much of a stride passes per frame: 3932.
const PHASE_PER_FRAME: Fixed = Fixed::ratio(6, 100);
/// Where walks need a pause, they are held to this length in this time.
const WALK_LENGTH: Fixed = Fixed::from_pixels(27);
const FRAMES_PER_WALK: i32 = 50;

/// How far a stride has come from its anchor, in quarters of a pixel, over equal parts of its
/// duration: slow, then a quick push, then nearly still.
const STRIDE_IN_QUARTERS: [i32; 15] = [2, 4, 6, 8, 14, 21, 27, 32, 33, 34, 35, 36, 36, 36, 36];

/// Where a walk is in its stride. A walk has no speed: x follows a table of offsets from an anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Walk {
    /// Whole part: strides finished. Fraction: how far into the current stride.
    pub phase: Fixed,
    /// The x the current stride is measured from.
    pub anchor: Fixed,
    /// The stride the anchor belongs to; -1 before the first one is under way.
    pub anchored_stride: i32,
    /// The direction of the latest walk step, if there ever was one.
    pub direction: Option<Facing>,
    /// How far the latest walk went since it began or turned round, to the right.
    pub distance: Fixed,
    /// The frame in which it did.
    pub started_at: i32,
}

impl Walk {
    /// That of a character that has not walked yet.
    pub fn none(x: Fixed) -> Walk {
        Walk {
            phase: Fixed::ZERO,
            anchor: x,
            anchored_stride: -1,
            direction: None,
            distance: Fixed::ZERO,
            started_at: 0,
        }
    }
}

/// What lies a short way to the side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Footing {
    /// Ground to stand on at this position.
    Ground(Vector),
    /// Too high to step onto.
    Wall,
    /// A drop too deep to step down.
    Drop,
}

/// One frame of walking toward `direction`. `may_turn` is off while the player holds the facing;
/// `locked` lets the character turn but not move. Bystanders are like bumps of land: their outlines
/// are round enough to be climbed in steps. Returns whether the ground has ended in this step.
pub fn walk(
    character: &mut Character,
    direction: Facing,
    may_turn: bool,
    locked: bool,
    bystanders: &[Bystander],
    scene: &Scene,
) -> bool {
    let was_walking = character.state == State::Walking;
    let turns_round = character.walk.direction != Some(direction);
    character.walk.direction = Some(direction);
    if !was_walking || turns_round {
        if scene.rules.walks_need_a_pause && must_wait(&character.walk, direction, scene.frame) {
            return false;
        }
        start_walk(character, scene.frame);
    }
    if may_turn {
        character.facing = direction;
    }
    if locked {
        return false;
    }
    let start = character.position.x;
    let obstacles = Obstacles::in_scene(character.position, scene, bystanders);
    let is_past_edge = step(character, direction, &obstacles);
    character.walk.distance += character.position.x - start;
    if !obstacles.block(character.position) {
        character.resting = false;
    }
    if was_walking && character.state == State::Walking {
        advance_stride(character);
    }
    is_past_edge
}

/// Whether it is too early to walk on in the direction of the last walk. Walking there in many
/// short bursts would otherwise be faster than walking there in one go.
fn must_wait(last: &Walk, direction: Facing, frame: i32) -> bool {
    let goes_on = (last.distance >= Fixed::ZERO) == (direction == Facing::Right);
    // The frames that the last walk should have taken, rounded up.
    let distance = last.distance.abs().units().wrapping_mul(FRAMES_PER_WALK);
    let frames_due = distance.wrapping_add(WALK_LENGTH.units() - 1) / WALK_LENGTH.units();
    goes_on && frame.wrapping_sub(last.started_at) < frames_due
}

fn start_walk(character: &mut Character, frame: i32) {
    let walk = &mut character.walk;
    walk.distance = Fixed::ZERO;
    walk.started_at = frame;
    walk.anchor = character.position.x;
    walk.anchored_stride = -1;
    walk.phase = Fixed::ZERO;
}

/// Puts the character where the stride says, if the ground lets it. Returns whether the ground has ended.
fn step(character: &mut Character, direction: Facing, obstacles: &Obstacles) -> bool {
    let start = character.position;
    let one_pixel = direction.toward(Fixed::PIXEL);
    let distance =
        direction.toward(stride_so_far(character.walk.phase)) - start.x + character.walk.anchor;

    // A stride may carry past a drop that a shorter step would still find ground before.
    // If that shorter step meets a wall, the character walks on the spot.
    let footing = match footing(obstacles, start, distance) {
        Footing::Drop => match footing(obstacles, start, one_pixel) {
            Footing::Wall => Footing::Ground(start),
            found => found,
        },
        found => found,
    };
    match footing {
        Footing::Ground(position) => {
            character.position = position;
            if character.state != State::Walking {
                character.enter(State::Walking);
            }
        }
        Footing::Wall => {
            if !matches!(character.state, State::Standing | State::Waiting) {
                character.stand();
            }
        }
        Footing::Drop => {
            character.position.x = start.x + one_pixel;
            character.pause_past_edge();
        }
    }
    footing == Footing::Drop
}

fn stride_so_far(phase: Fixed) -> Fixed {
    let part = phase.fraction().units() * STRIDE_IN_QUARTERS.len() as i32 / Fixed::ONE.units();
    Fixed::PIXEL.fraction_of(STRIDE_IN_QUARTERS[part as usize], 4)
}

/// Looks for ground at `distance` to the side, as far up or down as a step can go.
fn footing(obstacles: &Obstacles, from: Vector, distance: Fixed) -> Footing {
    let beside = Vector::new(from.x.saturating_add(distance), from.y);
    if obstacles.block(beside) {
        (1..=STEP_HEIGHT)
            .map(|up| beside.offset_pixels(0, -up))
            .find(|&higher| !obstacles.block(higher))
            .map_or(Footing::Wall, Footing::Ground)
    } else {
        (0..STEP_HEIGHT)
            .map(|down| beside.offset_pixels(0, down))
            .find(|&lower| obstacles.support(lower))
            .map_or(Footing::Drop, Footing::Ground)
    }
}

/// Moves on in the stride. Each new stride is measured from where the last one ended.
fn advance_stride(character: &mut Character) {
    let walk = &mut character.walk;
    walk.phase += PHASE_PER_FRAME;
    let stride = walk.phase.pixel();
    if stride != walk.anchored_stride {
        walk.anchored_stride = stride;
        walk.anchor = character.position.x;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::tests::{flat_floor, land_where};
    use crate::land::Land;
    use crate::rules::Rules;

    const STANDING_ROW: i32 = 170;

    fn walker_at(column: i32) -> Character {
        Character::standing_at(Vector::ZERO.offset_pixels(column, STANDING_ROW), Facing::Right)
    }

    fn walk_freely(character: &mut Character, direction: Facing, land: &Land) {
        walk_under(&Rules::default(), 1, character, direction, land);
    }

    fn walk_under(
        rules: &Rules,
        frame: i32,
        character: &mut Character,
        direction: Facing,
        land: &Land,
    ) {
        walk(
            character,
            direction,
            true,
            false,
            &[],
            &Scene { kegs: &[], boxes: &[], frame, land, rules },
        );
    }

    /// Where a walker at `start` is after 60 frames to the right, with somebody else at `other`.
    fn walked_past(start: Vector, other: Vector) -> Character {
        let (land, rules) = (flat_floor(), Rules::default());
        let mut walker = Character::standing_at(start, Facing::Right);
        let bystanders = [Bystander { number: 1, position: other }];
        for frame in 1..=60 {
            let scene = Scene { kegs: &[], boxes: &[], frame, land: &land, rules: &rules };
            walk(&mut walker, Facing::Right, true, false, &bystanders, &scene);
        }
        walker
    }

    /// How many rows a walker's anchor is above that of somebody it walks over, by the columns
    /// between them: the table of specs/08, "Walking over a character".
    fn rows_above(columns: i32) -> i32 {
        match columns.abs() {
            0..=5 => 16,
            6 => 13,
            7 => 10,
            8 => 6,
            _ => 0,
        }
    }

    #[test]
    fn the_outline_of_another_character_is_free_from_these_heights_on() {
        let land = Land::empty(1000, 400);
        let other = Vector::ZERO.offset_pixels(500, 200);
        let bystanders = [Bystander { number: 1, position: other }];
        let obstacles = Obstacles::from(Vector::ZERO, &land, &bystanders);
        for columns in -12..=12 {
            let free = |up: &i32| !obstacles.block(other.offset_pixels(columns, -up));
            assert_eq!((0..).find(free), Some(rows_above(columns)), "{columns} columns");
        }
    }

    #[test]
    fn a_walk_goes_up_over_somebody_and_down_to_the_floor_again() {
        let (land, rules) = (flat_floor(), Rules::default());
        let start = Vector::ZERO.offset_pixels(100, STANDING_ROW);
        let other = start.offset_pixels(20, 0);
        let mut walker = Character::standing_at(start, Facing::Right);
        let bystanders = [Bystander { number: 1, position: other }];
        while walker.position.x.pixel() < 135 {
            let scene = Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules };
            walk(&mut walker, Facing::Right, true, false, &bystanders, &scene);
            // In the quick part of a stride it may have to stop for a frame, as two columns at once can
            // be too high a step.
            let up = rows_above(walker.position.x.pixel() - 120);
            assert_eq!(walker.position.y, start.offset_pixels(0, -up).y);
        }
    }

    /// Walks to the left from 9.75 pixels beside somebody in row 170 at column 500, over land that begins
    /// in `right_floor` and, behind that character, in row 176. Returns the walker and its places on
    /// the way: columns to the right of the other one and rows below it, without repeats.
    fn walk_left_over_somebody(right_floor: i32) -> (Character, Vec<(i32, i32)>) {
        let land = land_where(move |column, row| {
            row >= if column < 494 { STANDING_ROW + 6 } else { right_floor }
        });
        let rules = Rules::default();
        let other = Vector::ZERO.offset_pixels(500, STANDING_ROW);
        let part_of_pixel = Vector::new(Fixed::from_units(49152), Fixed::ZERO);
        let start = other.offset_pixels(9, right_floor - 7 - STANDING_ROW) + part_of_pixel;
        let mut walker = Character::standing_at(start, Facing::Left);
        let bystanders = [Bystander { number: 1, position: other }];
        let mut places = Vec::new();
        for frame in 1..=60 {
            let offset = walker.position - other;
            places.push((offset.x.pixel(), offset.y.pixel()));
            if offset.x.pixel() <= -9 {
                break;
            }
            let scene = Scene { kegs: &[], boxes: &[], frame, land: &land, rules: &rules };
            walk(&mut walker, Facing::Left, true, false, &bystanders, &scene);
        }
        places.dedup();
        (walker, places)
    }

    #[test]
    fn a_walker_crosses_over_somebody_as_recorded() {
        // The worked example of specs/08, "Walking over a character".
        let (walker, places) = walk_left_over_somebody(179);
        let on_the_head = [5, 4, 2, 1, 0, -1, -2, -4, -5].map(|columns| (columns, -16));
        let expected = [
            [(9, 2), (8, -6), (7, -10)].as_slice(),
            &on_the_head,
            &[(-7, -10), (-8, -6), (-9, -1)],
        ];
        assert_eq!(places, expected.concat());
        assert_eq!(walker.state, State::Walking);
    }

    #[test]
    fn a_walker_that_is_three_rows_lower_cannot_get_onto_somebody() {
        // The step to 8 columns would have to climb 9 rows.
        let (walker, places) = walk_left_over_somebody(180);
        assert_eq!(places, [(9, 3)]);
        assert_eq!(walker.state, State::Standing);
    }

    #[test]
    fn whoever_overlaps_the_walker_already_does_not_stop_it() {
        let start = Vector::ZERO.offset_pixels(100, STANDING_ROW);
        let alone = walked_past(start, start.offset_pixels(500, 0));
        assert_eq!(walked_past(start, start.offset_pixels(8, 0)), alone);
        assert!(alone.position.x.pixel() > 120);
    }

    #[test]
    fn a_walk_goes_on_over_somebodys_head_and_down_the_other_side() {
        // Sixteen rows above the other one: the feet are right on the head.
        let other = Vector::ZERO.offset_pixels(100, STANDING_ROW);
        let head = other.offset_pixels(0, -16);
        let (land, rules) = (flat_floor(), Rules::default());
        let mut walker = Character::standing_at(head, Facing::Right);
        let bystanders = [Bystander { number: 1, position: other }];
        let scene = Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules };
        walk(&mut walker, Facing::Right, true, false, &bystanders, &scene);
        assert_eq!((walker.state, walker.position.y), (State::Walking, head.y));
        // Feet that reach 2 columns and a head that reaches 3 hold up to 5 columns apart.
        while walker.position.x.pixel() <= 105 {
            assert_eq!(walker.position.y, head.y);
            walk(&mut walker, Facing::Right, true, false, &bystanders, &scene);
        }
        // The stride goes on to column 107. There the widest rows of the walker, 4 to each side, meet
        // the head when it is 7 rows lower.
        assert_eq!(walker.state, State::Walking);
        assert_eq!(
            (walker.position.x.pixel(), walker.position.y),
            (107, head.offset_pixels(0, 6).y)
        );
    }

    #[test]
    fn a_walk_may_have_to_wait_for_the_last_one() {
        let (land, rules) = (flat_floor(), Rules { walks_need_a_pause: true, ..Rules::default() });
        let moves_again = |distance, frame, direction| {
            let mut walker = walker_at(100);
            walker.walk.direction = Some(Facing::Right);
            walker.walk.distance = Fixed::from_units(distance);
            walker.walk.started_at = 1000;
            let before = walker.clone();
            walk_under(&rules, frame, &mut walker, direction, &land);
            let moved = walker.state == State::Walking;
            if moved {
                assert_eq!(
                    (walker.walk.started_at, walker.walk.distance.units().abs()),
                    (frame, 32768)
                );
            } else {
                let walk = Walk { direction: Some(direction), ..before.walk };
                assert_eq!(walker, Character { walk, ..before });
            }
            moved
        };
        // 27 pixels forbid a new walk the same way until 50 frames after the last one began.
        let length = 27 * 65536;
        assert!(!moves_again(length, 1049, Facing::Right));
        assert!(moves_again(length, 1050, Facing::Right));
        assert!(moves_again(length, 1001, Facing::Left));
        assert!(!moves_again(-length, 1049, Facing::Left));
        assert!(moves_again(-length, 1001, Facing::Right));
        // Part of a frame counts as a whole one. No distance at all means no wait.
        assert!(!moves_again(1, 1000, Facing::Right) && moves_again(1, 1001, Facing::Right));
        assert!(moves_again(0, 1000, Facing::Right));
    }

    #[test]
    fn a_walk_adds_up_its_distance() {
        let mut walker = walker_at(100);
        (0..4).for_each(|_| walk_freely(&mut walker, Facing::Left, &flat_floor()));
        assert_eq!(walker.walk.distance, Fixed::from_units(-3 * 32768));
    }

    #[test]
    fn a_walk_starts_with_half_steps() {
        let land = flat_floor();
        let mut walker = walker_at(100);
        let half_pixels: Vec<i32> = (0..4)
            .map(|_| {
                walk_freely(&mut walker, Facing::Right, &land);
                walker.position.x.units() / 32768 - 200
            })
            .collect();
        assert_eq!(half_pixels, [1, 1, 2, 3]);
        assert_eq!(walker.state, State::Walking);
        assert_eq!(walker.walk.phase, Fixed::from_units(3 * 3932));
    }

    #[test]
    fn a_step_lifts_the_walker_by_eight_pixels_at_most() {
        // Only the wide middle of the outline reaches this wall at first. It clears the wall once
        // its lowest wide row, the anchor row, is above the top.
        let step_to_wall_of = |height| {
            let wall = land_where(move |c, row| row >= 177 - if c >= 105 { height } else { 0 });
            let mut walker = walker_at(100);
            walker.position.x = walker.position.x.last_in_pixel();
            walk_freely(&mut walker, Facing::Right, &wall);
            (walker.state, walker.position.x.pixel(), walker.position.y.pixel())
        };
        assert_eq!(step_to_wall_of(14), (State::Walking, 101, STANDING_ROW - 8));
        assert_eq!(step_to_wall_of(15), (State::Standing, 100, STANDING_ROW));
    }

    #[test]
    fn walking_off_an_edge_pauses_one_pixel_further() {
        // Anchored at row 176, the widest rows of the outline just rest on the corner.
        let ledge = land_where(|column, row| row >= 177 && column < 95);
        let half_pixel = Fixed::from_units(32768);
        let mut walker = walker_at(98);
        walker.position.y = Fixed::from_pixels(176);
        walk_freely(&mut walker, Facing::Right, &ledge);
        assert_eq!(walker.state, State::Walking);
        assert_eq!(walker.position.x, Fixed::from_pixels(98) + half_pixel);

        walker.enter(State::Standing);
        walker.changed_group = false;
        walk_freely(&mut walker, Facing::Right, &ledge);
        assert_eq!(walker.state, State::StopPause);
        assert_eq!(walker.position.x, Fixed::from_pixels(99) + half_pixel);
        // It fell for a moment, and goes to the back of the movement order.
        assert!(walker.changed_group);
    }

    #[test]
    fn a_walker_between_a_drop_and_a_wall_walks_on_the_spot() {
        let cliff = land_where(|column, _| column >= 105);
        let mut walker = walker_at(100);
        walker.position.x += Fixed::from_units(16384);
        let start = walker.position;
        walk_freely(&mut walker, Facing::Right, &cliff);
        assert_eq!((walker.state, walker.position), (State::Walking, start));
    }

    #[test]
    fn a_locked_character_turns_on_the_spot() {
        let mut walker = walker_at(100);
        let (land, rules) = (flat_floor(), Rules::default());
        walk(
            &mut walker,
            Facing::Left,
            true,
            true,
            &[],
            &Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules },
        );
        assert_eq!((walker.facing, walker.state), (Facing::Left, State::Standing));
        assert_eq!(walker.position.x.pixel(), 100);
    }
}
