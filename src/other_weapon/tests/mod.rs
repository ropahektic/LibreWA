use super::*;
use crate::character::{Character, Clock, ClockKind, Facing, State};
use crate::controls::{Controls, Orders, Selection, Situation, TurnStart, Weapon};
use crate::land::tests::flat_floor;
use crate::rules::Rules;
use crate::vector::Vector;
use crate::world::World;

mod aiming;
mod firing;

const NOTHING: Controls = Controls::NONE;
const PRESS: Controls = Controls { fire: true, ..NOTHING };
const UP: Controls = Controls { up: true, ..NOTHING };
const DOWN: Controls = Controls { down: true, ..NOTHING };

/// Kind A of the spec. The others differ from it in one thing or another.
const AIMED: OtherWeapon = OtherWeapon {
    number: 0,
    lowest_aim: GroundAim::from_units(32768),
    highest_aim: GroundAim::from_units(55296),
    aim_step: AimStep::Notch,
    is_charged: false,
    power: Fixed::ZERO,
    rows_after_shot: 26,
    works_in_jump: false,
    is_aimed_in_use: true,
    select_clamps: false,
};
const LEVEL_ONLY: OtherWeapon = OtherWeapon {
    lowest_aim: GroundAim::from_units(40960),
    highest_aim: GroundAim::from_units(40960),
    ..AIMED
};
/// Kind B: it only takes the aims 24576, 32768 and 40960.
const WIDE: OtherWeapon = OtherWeapon {
    lowest_aim: GroundAim::from_units(24576),
    highest_aim: GroundAim::from_units(40960),
    aim_step: AimStep::Wide(8192),
    ..AIMED
};
const STILL: OtherWeapon = OtherWeapon {
    lowest_aim: GroundAim::STRAIGHT_DOWN,
    highest_aim: GroundAim::STRAIGHT_UP,
    aim_step: AimStep::Still,
    ..AIMED
};
const WITHOUT_AIM: OtherWeapon = OtherWeapon { aim_step: AimStep::NoAim, ..STILL };
const CHARGED: OtherWeapon =
    OtherWeapon { is_charged: true, power: Fixed::from_units(873), rows_after_shot: 6, ..AIMED };
const FOR_JUMPS: OtherWeapon = OtherWeapon {
    power: Fixed::from_units(3276),
    rows_after_shot: 6,
    works_in_jump: true,
    ..AIMED
};

fn holding(weapon: OtherWeapon) -> Situation {
    Situation {
        has_turn: true,
        weapon: Weapon::Described(weapon),
        weapon_raised_when_idle: true,
        weapons_enabled: true,
        ..Situation::default()
    }
}

fn somebody(state: State, aim: i32) -> World {
    let place = Vector::ZERO.offset_pixels(500, 170);
    let mut character = Character::standing_at(place, Facing::Right);
    (character.state, character.aim) = (state, GroundAim::from_units(aim));
    World::new(Rules::default(), flat_floor(), vec![character])
}

fn play(world: World, situation: Situation, controls: Controls, frames: usize) -> World {
    (0..frames).fold(world, |world, _| world.advance(&[Orders { controls, situation }]))
}

/// State and aim after so many frames.
fn aim_after(world: World, weapon: OtherWeapon, controls: Controls, frames: usize) -> i32 {
    let world = play(world, holding(weapon), controls, frames);
    assert_eq!(world.character(0).state, State::Aiming);
    world.character(0).aim.units()
}

/// The states that the character goes through, each with the number of rows that show it, until
/// it stands.
fn rows_until_standing(mut world: World, situation: Situation) -> Vec<(State, usize)> {
    let mut rows: Vec<(State, usize)> = Vec::new();
    while world.character(0).state != State::Standing {
        let state = world.character(0).state;
        match rows.last_mut() {
            Some((last, count)) if *last == state => *count += 1,
            _ => rows.push((state, 1)),
        }
        assert_eq!(world.projectiles().count(), 0);
        world = play(world, situation, NOTHING, 1);
    }
    rows
}
