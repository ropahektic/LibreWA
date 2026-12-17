//! Written from specs/10-weapons.md, "Block D": traps and kegs among everything else.

use super::*;
use crate::character::Facing;
use crate::controls::{Controls, Situation};
use crate::fixed::Fixed;
use crate::keg::Keg;
use crate::land::tests::flat_floor;
use crate::trap::TrapFuse;
use crate::weapon_record::{ThrowSettings, LAUNCHER};

const FIRE: Controls = Controls { fire: true, ..Controls::NONE };

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

/// One character that faces right at column 500 of a level floor.
fn on_floor() -> World {
    let character = Character::standing_at(pixels(500, 170), Facing::Right);
    World::new(Rules::default(), flat_floor(), vec![character])
}

/// The same with a keg at this column. Eleven rows of it are below its own, so it lies in row 165.
fn with_keg(column: i32) -> World {
    let mut world = on_floor();
    world.bodies.add_keg(Keg::lying_at(pixels(column, 165)));
    world
}

fn play(world: World, controls: Controls, frames: usize) -> World {
    let situation = Situation {
        has_turn: true,
        weapon: Weapon::Trap,
        weapons_enabled: true,
        ..Situation::default()
    };
    (0..frames).fold(world, |world, _| world.advance(&[Orders { controls, situation }]))
}

fn blast_at(center: Vector) -> Blast {
    Blast { center, damage: 50, strength: 100, factor: 1 }
}

#[test]
fn a_trap_falls_beside_the_character_as_everything_that_is_dropped() {
    let world = play(on_floor(), FIRE, 1);
    assert_eq!(world.bodies.traps().count(), 0);
    let world = play(world, Controls::NONE, 1);
    let trap = world.bodies.traps().next().unwrap();
    assert_eq!((trap.position, trap.velocity), (pixels(500, 170), vector(46200, -63624)));
    assert_eq!(trap.arming, crate::trap::Arming::In(4000));
    // Six frames of after_shot and one of shot_done.
    let states: Vec<State> = (1..=7)
        .map(|frames| play(world.clone(), Controls::NONE, frames).character(0).state)
        .collect();
    let mut expected = vec![State::AfterShot; 5];
    expected.extend([State::ShotDone, State::Standing]);
    assert_eq!(states, expected);
}

#[test]
fn the_speed_of_the_rope_plays_no_part_in_the_drop() {
    let mut world = World::new(
        Rules::default(),
        Land::empty(1000, 400),
        vec![Character::standing_at(pixels(500, 170), Facing::Left)],
    );
    let hanger = world.character_mut(0);
    (hanger.state, hanger.velocity) = (State::Rope, vector(300000, 0));
    hanger.rope.chain = crate::rope::chain::Chain::straight(
        pixels(500, 70),
        Fixed::from_pixels(100),
        crate::angle::Angle::HALF_TURN,
    );
    let world = play(world, FIRE, 1);
    let trap = world.bodies.traps().next().unwrap();
    assert_eq!(trap.velocity, vector(-46224, -63624));
    assert_eq!(world.character(0).state, State::Rope);
    assert_eq!(world.used_at_once, [0]);
}

#[test]
fn nobody_waits_for_a_trap_that_only_lies_there() {
    let mut world = on_floor();
    let settings = MapTrapSettings { arm_delay: 0, fuse: TrapFuse::Lasts(100) };
    assert!(world.lay_map_trap(pixels(800, 100), settings));
    let quiet = play(world.clone(), Controls::NONE, 30);
    assert!(quiet.is_settled());
    // With somebody near, it goes off and leaves a hole, and it is gone.
    world.character_mut(0).position = pixels(770, 170);
    let frames_to_blast = (1..40)
        .find(|&frames| !play(world.clone(), Controls::NONE, frames).blasts.is_empty())
        .unwrap();
    let after = play(world, Controls::NONE, frames_to_blast);
    assert_eq!(after.bodies.traps().count(), 0);
    assert_eq!(after.blasts[0].center, pixels(800, 174 + 16));
    assert!(after.character(0).health < 100 && !after.land.is_solid(800, 190));
}

#[test]
fn a_blast_pushes_a_trap_as_hard_as_a_character() {
    let mut world = on_floor();
    let settings = MapTrapSettings { arm_delay: 4000, fuse: TrapFuse::Lasts(3000) };
    world.lay_map_trap(pixels(500, 174), settings);
    world.character_mut(0).position = pixels(500, 174);
    world.set_off(blast_at(pixels(480, 184)));
    let trap = world.bodies.traps().next().unwrap();
    assert!(trap.velocity.x > Fixed::ZERO && trap.velocity.y < Fixed::ZERO);
    assert_eq!(trap.velocity, world.character(0).velocity);
    assert!(trap.has_grip && !trap.is_armed());
}

#[test]
fn thrown_bodies_pass_through_a_trap_but_not_through_a_keg() {
    // Ten pixels a frame, from 40 pixels beside what lies at column 600.
    let throw = |mut world: World| {
        let settings = ThrowSettings { fuse_seconds: 3, bounces_high: false };
        let speed = Vector::ZERO.offset_pixels(10, 0);
        let body = Projectile::launch(LAUNCHER, settings, pixels(560, 160), speed);
        world.bodies.add_projectile(body);
        play(world, Controls::NONE, 3)
    };
    let mut with_trap = on_floor();
    with_trap.bodies.add_trap(Trap::dropped(pixels(600, 160), Vector::ZERO, 0));
    let passed = throw(with_trap);
    assert_eq!((passed.projectiles().count(), passed.blasts.len()), (1, 0));
    // The keg reaches 10 pixels to the side and the body 3, so column 586 is the last free one.
    let hit = throw(with_keg(600));
    assert_eq!((hit.projectiles().count(), hit.blasts.len()), (0, 1));
    assert_eq!(hit.blasts[0].center.x.pixel(), 586);
}

#[test]
fn a_keg_is_27_rows_high_and_narrows_toward_its_foot() {
    let rows: Vec<_> = crate::outline::KEG.rows(pixels(100, 100)).collect();
    assert_eq!((rows.len(), rows[0].0, rows[26].0), (27, 85, 111));
    assert_eq!((rows[20].1.clone(), rows[21].1.clone()), (90..=110, 91..=109));
    assert_eq!(rows[26].1, 96..=104);
}

#[test]
fn a_keg_stands_in_the_way_and_carries_whoever_is_on_it() {
    let right = Controls { right: true, ..Controls::NONE };
    let walker = play(with_keg(530), right, 100).character(0).clone();
    // It reaches 10 pixels to the side, and a character 4.
    assert_eq!(walker.position.x.pixel(), 515);

    let mut world = with_keg(500);
    world.character_mut(0).position = pixels(500, 100);
    world.character_mut(0).state = State::Falling;
    let stander = play(world, Controls::NONE, 100).character(0).clone();
    // The top row of the keg is 150, and six rows of a character are below its own.
    assert_eq!(stander.position.y.pixel(), 143);
    assert!(stander.state.is_idle());
}

#[test]
fn a_blast_that_reaches_a_keg_sets_it_off_when_it_acts_next() {
    // Damage 50 reaches 104 pixels.
    for (distance, goes_off) in [(104, true), (105, false)] {
        let mut world = with_keg(700);
        world.set_off(blast_at(pixels(700 - distance, 165)));
        assert_eq!(world.bodies.kegs().count(), 1);
        let world = play(world, Controls::NONE, 1);
        assert_eq!(world.bodies.kegs().count(), usize::from(!goes_off));
        if goes_off {
            assert_eq!(world.blasts, [blast_at(pixels(700, 165))]);
        }
    }
}

#[test]
fn one_keg_sets_off_the_next() {
    let mut world = with_keg(700);
    world.bodies.add_keg(Keg::lying_at(pixels(780, 165)));
    world.set_off(blast_at(pixels(650, 165)));
    let world = play(world, Controls::NONE, 2);
    assert_eq!(world.bodies.kegs().count(), 0);
}

#[test]
fn a_keg_in_the_water_sinks_without_a_blast() {
    let mut world = with_keg(700);
    (world.rules.water_row, world.rules.kill_row) = (160, 168);
    world.set_off(blast_at(pixels(650, 165)));
    let mut blasts = 0;
    for _ in 0..60 {
        world = play(world, Controls::NONE, 1);
        blasts += world.blasts.iter().filter(|blast| blast.damage == 50).count();
    }
    assert_eq!((world.bodies.kegs().count(), blasts), (0, 0));
}
