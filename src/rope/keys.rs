//! The direction keys on the rope, and the ways off it.

use crate::angle::Angle;
use crate::character::{Character, State};
use crate::controls::{Controls, Vertical};
use crate::fixed::Fixed;
use crate::obstacles::{Bystander, Obstacles};
use crate::rules::Rules;
use crate::vector::Vector;
use crate::world::Scene;

/// Speed added by left and right (6553): to the side, and always the same amount downward.
const PUSH: Fixed = Fixed::ratio(1, 10);
/// How much the rope is drawn in or let out per frame.
const REEL: Fixed = Fixed::from_pixels(4);
const SHORTEST_ROPE: Fixed = Fixed::from_pixels(10);
/// How far past the sides of the map the rope still holds.
const ROOM_BESIDE_MAP: Fixed = Fixed::from_pixels(8);

/// The flattest shots that can follow on letting go, to the right (26214) and to the left (39321):
/// a tenth of a turn from straight up.
const NEXT_SHOT_RIGHTMOST: Angle = Angle::of_turn(4, 10);
const NEXT_SHOT_LEFTMOST: Angle = Angle::of_turn(6, 10);

/// One frame of the direction keys for a character on the rope. They change its speed only after
/// this frame's swing, so a key is first felt one frame later.
pub fn pull(
    character: &mut Character,
    controls: &Controls,
    bystanders: &[Bystander],
    scene: &Scene,
) {
    let direction = controls.direction();
    if let Some(direction) = direction {
        character.velocity = character.velocity + Vector::new(direction.toward(PUSH), PUSH);
    }
    character.rope.pushing = direction.is_some();

    let Some(length) = character.rope.chain.as_ref().map(|chain| chain.length) else {
        return;
    };
    let obstacles = Obstacles::in_scene(character.position, scene, bystanders);
    match controls.vertical() {
        Some(Vertical::Up) => {
            reel(character, length - REEL, &obstacles);
        }
        Some(Vertical::Down) if length < scene.rules.rope.reach => {
            reel(character, length + REEL, &obstacles);
        }
        _ => {}
    }
}

/// Changes the rope's length if there is room for the character at its new end, and tells whether it did. The
/// swing keeps its momentum: a shorter rope is a faster one.
pub(super) fn reel(character: &mut Character, length: Fixed, obstacles: &Obstacles) -> bool {
    let Some(chain) = &character.rope.chain else {
        return false;
    };
    if length < SHORTEST_ROPE {
        return false;
    }
    let Some((resized, end)) = chain.resized(length) else {
        return false;
    };
    if obstacles.block(end) {
        return false;
    }
    character.velocity = character.velocity.scaled_by(chain.length.divided_by(length));
    character.position = end;
    character.resting = false;
    character.rope.chain = Some(resized);
    true
}

/// The jump key on the rope: falls on at the speed of the swing, ready to shoot again in the
/// direction the rope had.
pub fn let_go(character: &mut Character, rules: &Rules) {
    let along_rope = (character.rotation + Angle::HALF_TURN).within_one_turn();
    character.rope.shot.direction = along_rope.clamp(NEXT_SHOT_RIGHTMOST, NEXT_SHOT_LEFTMOST);
    lose_hold(character, rules);
    character.enter(State::RopeFall);
    character.rotation = Angle::ZERO;
}

/// The turn stops for a while: nobody goes on swinging. A swinger falls and lands on its feet, unlike one
/// that let go itself and slides. Whoever hangs still simply stands.
pub fn fall_off(character: &mut Character, rules: &Rules) {
    lose_hold(character, rules);
    if character.is_moving() {
        character.enter(State::Falling);
    } else {
        character.stand();
    }
}

/// The rope does not hold far beside the map. The character counts as standing for one frame, in
/// which a fall cannot hurt, and then falls.
pub fn stop_beside_map(character: &mut Character, rules: &Rules) {
    let x = character.position.x;
    if x < rules.map_left - ROOM_BESIDE_MAP || x > rules.map_right + ROOM_BESIDE_MAP {
        lose_hold(character, rules);
        character.stand();
    }
}

/// Gives up the rope itself. From now on a fall can hurt.
pub fn lose_hold(character: &mut Character, rules: &Rules) {
    character.rope.chain = None;
    character.fall_hurt = rules.fall_damage;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Facing;
    use crate::land::tests::{flat_floor, land_where};
    use crate::land::Land;
    use crate::rope::chain::Chain;

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    /// A character that hangs straight down from row 60, at the end of a rope of `pixels`.
    fn hanging(pixels: i32) -> Character {
        let anchor = Vector::ZERO.offset_pixels(500, 60);
        let length = Fixed::from_pixels(pixels);
        let mut character = Character::standing_at(anchor.offset_pixels(0, pixels), Facing::Right);
        character.rope.chain = Chain::straight(anchor, length, Angle::HALF_TURN);
        character.state = State::Rope;
        character
    }

    /// Pulls for one frame and returns the rope's length after it.
    fn pull_over(land: &Land, character: &mut Character, controls: Controls) -> i32 {
        pull_beside(&[], land, character, controls)
    }

    fn pull_beside(
        bystanders: &[Bystander],
        land: &Land,
        character: &mut Character,
        controls: Controls,
    ) -> i32 {
        let scene = Scene { kegs: &[], boxes: &[], frame: 1, land, rules: &Rules::default() };
        pull(character, &controls, bystanders, &scene);
        character.rope.chain.as_ref().unwrap().length.pixel()
    }

    fn up() -> Controls {
        Controls { up: true, ..Controls::default() }
    }

    fn down() -> Controls {
        Controls { down: true, ..Controls::default() }
    }

    fn left() -> Controls {
        Controls { left: true, ..Controls::default() }
    }

    #[test]
    fn losing_the_turn_keeps_the_speed_of_the_last_push() {
        let mut character = hanging(50);
        character.velocity = vector(69087, 14834);
        pull_over(&flat_floor(), &mut character, left());
        assert!(character.rope.pushing);
        fall_off(&mut character, &Rules::default());
        assert_eq!((character.state, character.velocity), (State::Falling, vector(62534, 21387)));
        assert_eq!(character.fall_hurt, 50);
        assert_eq!(character.rope.chain, None);
    }

    #[test]
    fn holding_both_sides_does_not_push() {
        let mut character = hanging(50);
        character.rope.pushing = true;
        pull_over(&flat_floor(), &mut character, Controls { right: true, ..left() });
        assert!(!character.rope.pushing);
        assert_eq!(character.velocity, Vector::ZERO);
    }

    #[test]
    fn a_shorter_rope_swings_faster() {
        let mut character = hanging(100);
        character.velocity = vector(65536, 0);
        assert_eq!(pull_over(&Land::empty(1000, 400), &mut character, up()), 96);
        assert_eq!(character.position, Vector::ZERO.offset_pixels(500, 156));
        assert_eq!(character.velocity, vector(68266, 0));
    }

    #[test]
    fn the_rope_does_not_reel_into_land() {
        // With its anchor in row 170 a character touches the floor.
        assert_eq!(pull_over(&flat_floor(), &mut hanging(110), down()), 110);
        assert_eq!(pull_over(&flat_floor(), &mut hanging(106), down()), 110);
        // The outline reaches nine rows up, so the ceiling stops it ten pixels below row 70.
        let ceiling = land_where(|_, row| row <= 70);
        assert_eq!(pull_over(&ceiling, &mut hanging(20), up()), 20);
        assert_eq!(pull_over(&ceiling, &mut hanging(24), up()), 20);
    }

    #[test]
    fn the_rope_does_not_reel_into_somebody() {
        // Outlines of 16 rows: anchors 16 rows apart just do not touch.
        let open = Land::empty(1000, 400);
        let somebody_in_row =
            |row| [Bystander { number: 1, position: Vector::ZERO.offset_pixels(500, row) }];
        let refused = hanging(50);
        for (row, controls) in [(110 + 19, down()), (110 - 19, up())] {
            let mut character = refused.clone();
            assert_eq!(pull_beside(&somebody_in_row(row), &open, &mut character, controls), 50);
            assert_eq!(character, refused);
        }
        for (row, controls, length) in [(110 + 20, down(), 54), (110 - 20, up(), 46)] {
            let bystanders = somebody_in_row(row);
            assert_eq!(pull_beside(&bystanders, &open, &mut hanging(50), controls), length);
        }
        // Whoever overlaps the character already does not hold it.
        let bystanders = somebody_in_row(110 + 15);
        assert_eq!(pull_beside(&bystanders, &open, &mut hanging(50), down()), 54);
    }

    #[test]
    fn the_rope_has_a_shortest_and_a_longest_length() {
        let open = Land::empty(1000, 4000);
        assert_eq!(pull_over(&open, &mut hanging(13), up()), 13);
        assert_eq!(pull_over(&open, &mut hanging(14), up()), 10);
        assert_eq!(pull_over(&open, &mut hanging(462), down()), 462);
        assert_eq!(pull_over(&open, &mut hanging(461), down()), 465);
        assert_eq!(pull_over(&open, &mut hanging(100), Controls { down: true, ..up() }), 100);
    }

    #[test]
    fn letting_go_aims_the_next_shot_along_the_rope() {
        let next_shot_at = |rotation| {
            let mut character = hanging(50);
            character.rotation = Angle::from_units(rotation);
            character.velocity = vector(1000, 2000);
            let_go(&mut character, &Rules::default());
            assert_eq!((character.state, character.rotation), (State::RopeFall, Angle::ZERO));
            assert_eq!((character.velocity, character.fall_hurt), (vector(1000, 2000), 50));
            character.rope.shot.direction.units()
        };
        assert_eq!(next_shot_at(60000), 27232);
        assert_eq!(next_shot_at(20000), 39321);
    }

    #[test]
    fn the_rope_ends_beside_the_map() {
        let rules = Rules { map_right: Fixed::from_pixels(492), ..Rules::default() };
        let mut character = hanging(50);
        stop_beside_map(&mut character, &rules);
        assert_eq!(character.state, State::Rope);
        character.position.x += Fixed::from_units(1);
        stop_beside_map(&mut character, &rules);
        assert_eq!((character.state, character.rope.chain), (State::Standing, None));
        assert_eq!(character.fall_hurt, 0);
    }
}
