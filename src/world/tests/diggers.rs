//! Written from specs/10-weapons.md, "Block X": the digging tools among characters.

use super::*;
use crate::character::FULL_HEALTH;
use crate::digger::TOOL_TIME;

const FIRE: Controls = Controls { fire: true, ..Controls::NONE };

fn play(world: World, weapon: Weapon, controls: Controls) -> World {
    let situation =
        Situation { has_turn: true, weapon, weapons_enabled: true, ..Situation::default() };
    let others = Orders { controls: Controls::NONE, situation: Situation::default() };
    let mut orders = vec![others; world.bodies.characters.len()];
    orders[0] = Orders { controls, situation };
    world.advance(&orders)
}

/// The digger at column 500 faces right, and somebody stands this many pixels ahead of it.
fn with_somebody_ahead(ahead: i32) -> World {
    let other = Character { team: 1, ..standing_at(500 + ahead) };
    World::new(Rules::default(), flat_floor(), vec![standing_at(500), other])
}

#[test]
fn the_cutter_starts_in_the_frame_after_the_press_and_digs_in_that_frame() {
    let world = play(world_with(flat_floor(), standing_at(500)), Weapon::Cutter, FIRE);
    assert_eq!(world.character(0).state, State::Firing);
    let start = world.character(0).position;
    let world = play(world, Weapon::Cutter, Controls::NONE);
    let cutter = world.character(0);
    assert_eq!(
        (cutter.state, cutter.digging.time, cutter.digging.progress),
        (State::Cutting, TOOL_TIME - 20, 3932)
    );
    assert_eq!(cutter.position.x - start.x.first_in_pixel(), Fixed::from_units(3932 * 9));
}

#[test]
fn the_cutter_hits_whoever_is_next_to_it_for_15() {
    let world = play(with_somebody_ahead(20), Weapon::Cutter, FIRE);
    let world = play(world, Weapon::Cutter, Controls::NONE);
    assert_eq!(world.hit_close, [1]);
    assert_eq!(world.character(1).health, FULL_HEALTH - 15);
    let far =
        play(play(with_somebody_ahead(40), Weapon::Cutter, FIRE), Weapon::Cutter, Controls::NONE);
    assert!(far.hit_close.is_empty());
}

#[test]
fn the_cutter_is_aimed_in_notches_of_8192_between_its_three_aims() {
    let up = Controls { up: true, ..Controls::NONE };
    let mut world = play(world_with(flat_floor(), standing_at(500)), Weapon::Cutter, up);
    let mut aims = vec![world.character(0).aim.units()];
    for _ in 0..3 {
        world = play(world, Weapon::Cutter, up);
        aims.push(world.character(0).aim.units());
    }
    assert_eq!(aims, [40960, 40960, 40960, 40960]);
    let down = Controls { down: true, ..Controls::NONE };
    for _ in 0..3 {
        world = play(world, Weapon::Cutter, down);
        aims.push(world.character(0).aim.units());
    }
    assert_eq!(aims[4..], [32768, 24576, 24576]);
}

#[test]
fn the_borer_bites_in_its_first_frame_and_lasts_250_frames() {
    let world = play(world_with(flat_floor(), standing_at(500)), Weapon::Borer, FIRE);
    let mut world = play(world, Weapon::Borer, Controls::NONE);
    assert_eq!((world.character(0).state, world.character(0).digging.time), (State::Boring, 4980));
    let mut frames = 1;
    while world.character(0).state == State::Boring {
        world = play(world, Weapon::Borer, Controls::NONE);
        frames += 1;
    }
    assert_eq!(frames, 250);
    assert!(!world.character(0).weapon_in_use);
}
