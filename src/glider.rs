//! The glider: it opens in the air, and the wind carries it.
//!
//! Rules: specs/10-weapons.md, "The glider".

use crate::character::{Character, State};
use crate::controls::{Controls, Situation, Vertical, Weapon};
use crate::fixed::Fixed;
use crate::obstacles::Obstacles;
use crate::rules::Rules;

/// How much speed the air leaves to a glider each frame: 52428.
const AIR_KEEP: Fixed = Fixed::ratio(8, 10);

/// Whether the fire key opens it: in the states where the fire key uses a weapon in the air. In rope_fall
/// the fire key shoots the rope again.
pub(crate) fn can_open(character: &Character, situation: &Situation) -> bool {
    situation.weapon == Weapon::Glider
        && situation.weapons_enabled
        && matches!(
            character.state,
            State::Crouch | State::Jumping | State::Landing | State::Falling | State::StopPause
        )
}

/// Whether it opens by itself where a fall gets too fast to keep control (03's fall check).
pub(crate) fn opens_by_itself(situation: &Situation) -> bool {
    situation.has_turn && situation.weapon == Weapon::Glider
}

pub(crate) fn open(character: &mut Character) {
    character.enter(State::Gliding);
}

/// The jump key on an open glider: it closes, and the character falls on if it moves.
pub(crate) fn close(character: &mut Character) {
    if character.is_moving() {
        character.enter(State::Falling);
    } else {
        character.stand();
    }
}

/// What the air does to it, once gravity has pulled. The wind does not press it against what is right
/// beside it.
pub(crate) fn feel_air(character: &mut Character, obstacles: &Obstacles, rules: &Rules) {
    let downwind = if rules.wind > Fixed::ZERO { 1 } else { -1 };
    if !obstacles.block(character.position.offset_pixels(downwind, 0)) {
        character.velocity.x += rules.wind.fraction_of(rules.glider_wind_share, 100);
    }
    character.velocity = character.velocity.scaled_by(AIR_KEEP);
}

/// One frame of the keys, after the flight of the frame.
pub(crate) fn steer(character: &mut Character, controls: &Controls, rules: &Rules) {
    let push = rules.gravity.fraction_of(1, 2);
    if let Some(direction) = controls.direction() {
        character.velocity.x += direction.toward(push);
    }
    match controls.vertical() {
        Some(Vertical::Up) => character.velocity.y -= push,
        Some(Vertical::Down) => character.velocity.y += push,
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Facing;
    use crate::controls::Orders;
    use crate::land::tests::{flat_floor, land_where};
    use crate::land::Land;
    use crate::vector::Vector;
    use crate::world::World;

    const NOTHING: Controls = Controls::NONE;
    const FIRE: Controls = Controls { fire: true, ..NOTHING };

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    const IN_HAND: Situation = Situation {
        has_turn: true,
        turn_starts: None,
        turn_paused: false,
        weapon: Weapon::Glider,
        selection: None,
        late_weapon: Weapon::None,
        weapon_raised_when_idle: false,
        weapons_enabled: true,
        has_no_target: false,
        recorded_shot: None,
        input_locked: false,
        turn_pauses: false,
        starts_dying: false,
        turn_ends: false,
        idling_restarts: false,
        health_gained: 0,
    };

    fn body(state: State, velocity: Vector) -> Character {
        let place = Vector::ZERO.offset_pixels(500, 100);
        Character { state, velocity, ..Character::standing_at(place, Facing::Right) }
    }

    /// The world one frame later.
    fn after(
        character: Character,
        land: Land,
        rules: Rules,
        controls: Controls,
        situation: Situation,
    ) -> World {
        World::new(rules, land, vec![character]).advance(&[Orders { controls, situation }])
    }

    /// A glider after one frame in open air with this wind.
    fn glided(velocity: Vector, wind: i32, controls: Controls) -> Character {
        let rules = Rules { wind: Fixed::from_units(wind), ..Rules::default() };
        let open = Land::empty(1000, 400);
        after(body(State::Gliding, velocity), open, rules, controls, IN_HAND).character(0).clone()
    }

    #[test]
    fn the_fire_key_opens_it_where_it_uses_a_weapon_in_the_air() {
        use State::*;
        for state in [Crouch, Jumping, Landing, Falling, StopPause, RopeFall, Tumbling, Sliding] {
            let open = Land::empty(1000, 400);
            let flyer = body(state, vector(50000, 0));
            let world = after(flyer, open, Rules::default(), FIRE, IN_HAND);
            let opens = matches!(state, Crouch | Jumping | Landing | Falling | StopPause);
            assert_eq!(world.character(0).state == Gliding, opens, "{state:?}");
            assert_eq!(world.gliders_opened.len(), usize::from(opens));
        }
        let stander = Character {
            position: Vector::ZERO.offset_pixels(500, 170),
            ..body(Standing, Vector::ZERO)
        };
        let world = after(stander, flat_floor(), Rules::default(), FIRE, IN_HAND);
        assert_eq!(world.character(0).state, Standing);
    }

    #[test]
    fn it_opens_by_itself_in_a_fall_faster_than_eight_pixels() {
        use State::*;
        let falls = |state, speed, situation| {
            // Gravity adds 15728 before anybody looks.
            let faller = body(state, vector(0, speed - 15728));
            let open = Land::empty(1000, 400);
            after(faller, open, Rules::default(), NOTHING, situation).character(0).state
        };
        for state in [Jumping, Falling, Sliding] {
            assert_eq!(falls(state, 524288, IN_HAND), Gliding);
            assert_eq!(falls(state, 524287, IN_HAND), state);
        }
        assert_eq!(falls(Blown, 600000, IN_HAND), Blown);
        assert_eq!(falls(Tumbling, 600000, IN_HAND), Tumbling);
        let others_turn = Situation { has_turn: false, ..IN_HAND };
        assert_eq!(falls(Tumbling, 600000, others_turn), Tumbling);
        let other_weapon = Situation { weapon: Weapon::Rope, ..IN_HAND };
        assert_eq!(falls(Falling, 600000, other_weapon), Tumbling);
    }

    #[test]
    fn opening_by_itself_keeps_the_angle_and_the_keys_act_at_once() {
        let mut faller = body(State::Falling, vector(0, 524288 - 15728));
        faller.rotation = crate::angle::Angle::from_units(1000);
        let right = Controls { right: true, ..NOTHING };
        let world = after(faller, Land::empty(1000, 400), Rules::default(), right, IN_HAND);
        let glider = world.character(0);
        assert_eq!(glider.state, State::Gliding);
        assert_ne!(glider.rotation.units(), 0);
        assert_eq!(glider.velocity.x.units(), 7864);
        assert_eq!(world.gliders_opened.len(), 1);
    }

    #[test]
    fn a_landing_from_the_glider_is_gentle_at_any_speed() {
        let place = Vector::ZERO.offset_pixels(500, 170);
        let fast = Character { position: place, ..body(State::Gliding, vector(0, 600000)) };
        let landed = after(fast, flat_floor(), Rules::default(), NOTHING, IN_HAND);
        let clock = landed.character(0).clock.expect("a landing clock");
        assert_eq!(clock.kind, crate::character::ClockKind::LandGentle);
    }

    #[test]
    fn the_wind_comes_after_gravity_and_the_air_takes_a_fifth_of_both() {
        // (100000 + 1000) * 52428 / 65536 is 80798.6, and 15728 * 52428 / 65536 is 12582.2.
        assert_eq!(glided(vector(100000, 0), 1000, NOTHING).velocity, vector(80798, 12582));
        // (100000 - 1000) * 52428 / 65536 is 79198.7.
        assert_eq!(glided(vector(100000, 0), -1000, NOTHING).velocity, vector(79198, 12582));
        let rules =
            Rules { wind: Fixed::from_units(1000), glider_wind_share: 50, ..Rules::default() };
        let open = Land::empty(1000, 400);
        let half = after(body(State::Gliding, vector(100000, 0)), open, rules, NOTHING, IN_HAND);
        // (100000 + 500) * 52428 / 65536 is 80398.7.
        assert_eq!(half.character(0).velocity.x.units(), 80398);
    }

    #[test]
    fn the_wind_does_not_blow_it_into_a_wall_beside_it() {
        // The outline reaches 4 pixels to the right of column 500.
        let beside = |wall: i32, wind| {
            let land = land_where(move |column, _| column >= wall);
            let rules = Rules { wind: Fixed::from_units(wind), ..Rules::default() };
            let glider = body(State::Gliding, vector(0, 10000));
            after(glider, land, rules, NOTHING, IN_HAND).character(0).velocity.x.units()
        };
        assert_eq!(beside(505, 1000), 0);
        assert_eq!(beside(506, 1000), 799);
        assert_eq!(beside(505, -1000), -800);
    }

    #[test]
    fn the_keys_push_with_half_the_gravity_after_the_move() {
        let key = |controls| glided(Vector::ZERO, 0, controls);
        assert_eq!(key(Controls { right: true, ..NOTHING }).velocity, vector(7864, 12582));
        assert_eq!(key(Controls { left: true, up: true, ..NOTHING }).velocity, vector(-7864, 4718));
        assert_eq!(key(Controls { down: true, ..NOTHING }).velocity, vector(0, 20446));
        let all = Controls { left: true, right: true, up: true, down: true, ..NOTHING };
        assert_eq!(key(all).velocity, vector(0, 12582));
        assert_eq!(key(all).position, Vector::ZERO.offset_pixels(500, 100) + vector(0, 12582));
    }

    #[test]
    fn the_floor_lands_it_and_the_head_stops_it() {
        let place = |row| Vector::ZERO.offset_pixels(500, row);
        let low = Character { position: place(170), ..body(State::Gliding, vector(90000, 90000)) };
        let landed = after(low, flat_floor(), Rules::default(), NOTHING, IN_HAND);
        assert_eq!(landed.character(0).state, State::Landing);
        assert!(landed.character(0).velocity.is_zero());

        let ceiling = land_where(|_, row| row <= 90);
        let high = body(State::Gliding, vector(90000, -90000));
        let stopped = after(high, ceiling, Rules::default(), NOTHING, IN_HAND);
        assert_eq!(stopped.character(0).state, State::Gliding);
        assert!(stopped.character(0).velocity.is_zero());
    }

    #[test]
    fn it_goes_on_over_an_edge_of_one_pixel() {
        // The outline is 5 pixels wide at its foot, in row 106.
        let bump = land_where(|column, row| column >= 504 && row == 106);
        let glider = body(State::Gliding, vector(200000, -80000));
        let after = after(glider, bump, Rules::default(), NOTHING, IN_HAND);
        assert_eq!(after.character(0).state, State::Gliding);
        assert!(after.character(0).velocity.x > Fixed::ZERO);
    }

    #[test]
    fn the_jump_key_closes_it_and_the_end_of_the_turn_stands_the_character_up() {
        let jump = Controls { jumps: 1, ..NOTHING };
        let closed = glided(vector(100000, 0), 0, jump);
        assert_eq!((closed.state, closed.velocity), (State::Falling, vector(79998, 12582)));
        assert_eq!(glided(vector(100000, 0), 0, FIRE).state, State::Gliding);
        let turn_ends = Situation { turn_ends: true, ..IN_HAND };
        let open = Land::empty(1000, 400);
        let glider = body(State::Gliding, vector(100000, 0));
        let ended = after(glider, open, Rules::default(), NOTHING, turn_ends);
        assert_eq!(ended.character(0).state, State::Standing);
    }
}
