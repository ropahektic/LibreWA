//! The thruster: an engine on the back that pushes up and to the sides for as long as its fuel lasts.
//!
//! Rules: specs/10-weapons.md, "The thruster".

use crate::character::{Character, State};
use crate::controls::{Controls, Vertical};
use crate::fixed::Fixed;
use crate::rules::Rules;
use crate::vector::Vector;

/// Frames of firing before the engine runs, less the one in which it starts.
pub(crate) const WAIT_BEFORE_START: i32 = 21;
/// Each of the two counters gains 19660 in a frame with its key held, up to 1.0, and loses 6553 in every
/// frame.
const COUNTER_GAIN: Fixed = Fixed::ratio(3, 10);
const COUNTER_LOSS: Fixed = Fixed::ratio(1, 10);
/// Together they burn this part of what they are at.
const BURNT_PART: i32 = 10;

/// The settings of the thruster.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThrusterRules {
    /// What it starts with. 0 means that it never runs out.
    pub fuel: i32,
    /// Neither speed component exceeds this while it runs.
    pub speed_cap: Option<Fixed>,
}

impl Default for ThrusterRules {
    fn default() -> ThrusterRules {
        ThrusterRules { fuel: 194, speed_cap: Some(Fixed::from_pixels(5)) }
    }
}

/// What a character knows of its thruster.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Thruster {
    pub fuel: Fixed,
    /// How hard it has been pushing to a side and up of late.
    pub side: Fixed,
    pub up: Fixed,
}

pub(crate) fn start(character: &mut Character, rules: &Rules) {
    let fuel = Fixed::from_pixels(rules.thruster.fuel);
    character.thruster = Thruster { fuel, ..Thruster::default() };
    character.enter(State::Thrusting);
}

/// One frame of the keys, after the flight of the frame.
pub(crate) fn steer(character: &mut Character, controls: &Controls, rules: &Rules) {
    let thrust = rules.gravity.fraction_of(5, 3);
    let direction = controls.direction();
    let goes_up = controls.vertical() == Some(Vertical::Up);
    if let Some(direction) = direction {
        character.velocity.x += direction.toward(thrust.fraction_of(1, 2));
        character.facing = direction;
    }
    if goes_up {
        character.velocity.y -= thrust;
    }
    character.velocity = character.velocity.limited_to(rules.thruster.speed_cap);
    if rules.thruster.fuel > 0 {
        burn_fuel(character, direction.is_some(), goes_up);
    }
}

fn burn_fuel(character: &mut Character, to_side: bool, up: bool) {
    let engine = &mut character.thruster;
    for (counter, has_key) in [(&mut engine.side, to_side), (&mut engine.up, up)] {
        if has_key {
            *counter = (*counter + COUNTER_GAIN).min(Fixed::ONE);
        }
    }
    engine.fuel -= (engine.side + engine.up).fraction_of(1, BURNT_PART);
    for counter in [&mut engine.side, &mut engine.up] {
        *counter = (*counter - COUNTER_LOSS).max(Fixed::ZERO);
    }
    if engine.fuel <= Fixed::ZERO {
        character.stand();
    }
}

/// The jump key while it runs. The rest of the frame goes on from standing: in the air the character finds
/// no floor and falls, and a key to the side walks.
pub(crate) fn switch_off(character: &mut Character) {
    character.velocity = Vector::new(Fixed::ZERO, character.velocity.y);
    character.stand();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Facing;
    use crate::controls::{Orders, Situation, Weapon};
    use crate::land::tests::flat_floor;
    use crate::land::Land;
    use crate::world::World;

    const FIRE: Controls = Controls { fire: true, ..Controls::NONE };
    const UP: Controls = Controls { up: true, ..Controls::NONE };
    const RIGHT: Controls = Controls { right: true, ..Controls::NONE };
    const LEFT: Controls = Controls { left: true, ..Controls::NONE };

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    /// A character with a running thruster far above everything, at this speed.
    fn flyer(velocity: Vector) -> Character {
        let place = Vector::ZERO.offset_pixels(500, 100);
        let mut flyer = Character::standing_at(place, Facing::Right);
        start(&mut flyer, &Rules::default());
        flyer.velocity = velocity;
        flyer
    }

    fn play(world: World, controls: Controls, situation: Situation, frames: usize) -> World {
        let mut orders = vec![Orders::default(); world.characters().count()];
        let situation = Situation {
            has_turn: true,
            weapon: Weapon::Thruster,
            weapons_enabled: true,
            ..situation
        };
        orders[0] = Orders { controls, situation };
        (0..frames).fold(world, |world, _| world.advance(&orders))
    }

    fn in_open_air(characters: Vec<Character>) -> World {
        World::new(Rules::default(), Land::empty(1000, 400), characters)
    }

    /// The flyer after one frame in open air.
    fn flown(velocity: Vector, controls: Controls) -> Character {
        let world = in_open_air(vec![flyer(velocity)]);
        play(world, controls, Situation::default(), 1).character(0).clone()
    }

    #[test]
    fn the_engine_starts_after_21_frames_of_firing() {
        let place = Vector::ZERO.offset_pixels(500, 170);
        let stander = Character::standing_at(place, Facing::Right);
        let world = World::new(Rules::default(), flat_floor(), vec![stander]);
        let world = play(world, FIRE, Situation::default(), 1);
        // No key has any effect before that.
        let world = play(world, UP, Situation::default(), 20);
        assert_eq!(world.character(0).state, State::Firing);
        assert_eq!(world.character(0).position, place);
        let world = play(world, UP, Situation::default(), 1);
        assert_eq!(world.character(0).state, State::Thrusting);
        assert_eq!(world.character(0).thruster.fuel.units(), 194 * 65536);
        let world = play(world, UP, Situation::default(), 2);
        assert!(world.character(0).position.y < place.y);
    }

    #[test]
    fn the_keys_push_with_five_thirds_of_the_gravity_and_half_of_that_to_the_side() {
        // Gravity comes first: 15728. The thrust is 26213, and half of it 13106.
        assert_eq!(flown(Vector::ZERO, UP).velocity, vector(0, 15728 - 26213));
        let right = flown(Vector::ZERO, RIGHT);
        assert_eq!((right.velocity, right.facing), (vector(13106, 15728), Facing::Right));
        let left = flown(Vector::ZERO, LEFT);
        assert_eq!((left.velocity, left.facing), (vector(-13106, 15728), Facing::Left));
        let both = Controls { left: true, right: true, down: true, ..Controls::NONE };
        let neither = flown(Vector::ZERO, both);
        assert_eq!((neither.velocity, neither.facing), (vector(0, 15728), Facing::Right));
    }

    #[test]
    fn the_speed_is_held_to_its_cap_after_the_keys() {
        assert_eq!(flown(vector(320000, -320000), RIGHT).velocity, vector(327680, -304272));
        assert_eq!(flown(vector(-320000, -320000), UP).velocity, vector(-320000, -327680));
        let mut world = in_open_air(vec![flyer(vector(400000, 0))]);
        world.rules.thruster.speed_cap = None;
        let world = play(world, RIGHT, Situation::default(), 1);
        assert_eq!(world.character(0).velocity.x.units(), 413106);
    }

    #[test]
    fn the_counters_burn_the_fuel() {
        let fuel_after = |controls, frames| {
            let mut flyer = flyer(Vector::ZERO);
            (0..frames).for_each(|_| steer(&mut flyer, &controls, &Rules::default()));
            let Thruster { fuel, side, up } = flyer.thruster;
            (194 * 65536 - fuel.units(), side.units(), up.units())
        };
        // 19660 burns 1966. In the next frame the counter is at 13107 + 19660 = 32767, which burns 3276.
        assert_eq!(fuel_after(UP, 1), (1966, 0, 13107));
        assert_eq!(fuel_after(UP, 2), (1966 + 3276, 0, 26214));
        assert_eq!(fuel_after(RIGHT, 1), (1966, 13107, 0));
        let both = Controls { right: true, ..UP };
        assert_eq!(fuel_after(both, 1), (3932, 13107, 13107));
        assert_eq!(fuel_after(Controls::NONE, 5), (0, 0, 0));
        // It goes on burning for a while after the key, and no counter passes 1.0.
        let mut flyer = flyer(Vector::ZERO);
        (0..50).for_each(|_| steer(&mut flyer, &UP, &Rules::default()));
        assert_eq!(flyer.thruster.up.units(), 65536 - 6553);
        let before = flyer.thruster.fuel;
        steer(&mut flyer, &Controls::NONE, &Rules::default());
        assert_eq!((before - flyer.thruster.fuel).units(), 5898);
    }

    #[test]
    fn without_fuel_the_character_stands_and_then_falls() {
        let mut empty = flyer(Vector::ZERO);
        empty.thruster.fuel = Fixed::from_units(1966);
        let world = play(in_open_air(vec![empty.clone()]), UP, Situation::default(), 1);
        // It still moves, and so it falls from the end of the same frame on.
        assert_eq!(world.character(0).state, State::Falling);
        steer(&mut empty, &UP, &Rules::default());
        assert_eq!(empty.state, State::Standing);
        // The last unit still drives it.
        let mut nearly_empty = flyer(Vector::ZERO);
        nearly_empty.thruster.fuel = Fixed::from_units(1967);
        steer(&mut nearly_empty, &UP, &Rules::default());
        assert_eq!(nearly_empty.state, State::Thrusting);

        let mut endless = Rules::default();
        endless.thruster.fuel = 0;
        let mut flyer = flyer(Vector::ZERO);
        flyer.thruster.fuel = Fixed::ZERO;
        (0..500).for_each(|_| steer(&mut flyer, &UP, &endless));
        assert_eq!(flyer.state, State::Thrusting);
    }

    #[test]
    fn the_jump_key_and_the_end_of_the_turn_let_the_flyer_fall() {
        let speed = vector(100000, -50000);
        // It stands, and finds no floor.
        let off = flown(speed, Controls { jumps: 1, ..Controls::NONE });
        assert_eq!((off.state, off.velocity), (State::Falling, vector(0, -50000 + 15728)));
        // The fire key does not end it.
        assert_eq!(flown(speed, FIRE).state, State::Thrusting);
        for situation in [
            Situation { turn_ends: true, ..Situation::default() },
            Situation { turn_pauses: true, ..Situation::default() },
        ] {
            let world = play(in_open_air(vec![flyer(speed)]), Controls::NONE, situation, 1);
            let faller = world.character(0);
            assert_eq!((faller.state, faller.velocity), (State::Falling, vector(100000, -34272)));
        }
    }

    #[test]
    fn a_flyer_bounces_off_land_and_goes_on() {
        let mut low = flyer(vector(100000, 65536));
        low.position = Vector::ZERO.offset_pixels(500, 170);
        let world = World::new(Rules::default(), flat_floor(), vec![low]);
        let low = play(world, Controls::NONE, Situation::default(), 1).character(0).clone();
        // Like any body, it loses a little of its speed along the floor: 100000 * 62914 / 65536.
        assert_eq!((low.state, low.velocity), (State::Thrusting, vector(95999, 0)));
    }

    /// A flyer that comes from this many pixels to the side of somebody who stands on a ledge, and from
    /// below.
    fn after_kick(aside: i32) -> (Character, Character) {
        let mut flyer = flyer(vector(0, -300000));
        flyer.position = Vector::ZERO.offset_pixels(500 + aside, 120);
        let place = Vector::ZERO.offset_pixels(500, 103);
        let stander = Character { resting: true, ..Character::standing_at(place, Facing::Right) };
        let world = in_open_air(vec![flyer, stander]);
        let mut orders = vec![Orders::default(); 2];
        orders[0].situation.has_turn = true;
        // Its ground is gone, but a resting character takes no note of that in this frame.
        let world = World { frame: 1, ..world }.advance(&orders);
        (world.character(0).clone(), world.character(1).clone())
    }

    #[test]
    fn a_flyer_kicks_up_whoever_stands_right_above_it() {
        let (flyer, stander) = after_kick(0);
        assert_eq!((flyer.state, flyer.velocity), (State::Thrusting, vector(0, -284272)));
        assert_eq!((stander.state, stander.velocity.x.units()), (State::Tumbling, 0));
        assert!(stander.velocity.y.units() <= -284272 + 15728);
    }
}
