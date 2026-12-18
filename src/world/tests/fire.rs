//! Written from specs/10-weapons.md, "Block F": strikes, and flames among everything else.

use super::*;
use crate::flame::{self, FireRules, FlameStart};
use crate::keg::Keg;
use crate::strike::BOMB_STRIKE;
use crate::weapon_record::{ThrowSettings, FIRE_BOTTLE, LAUNCHER};

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

/// One character that faces right at column 500 of a level floor.
fn on_floor() -> World {
    world_with(flat_floor(), standing_at(500))
}

fn play(world: World, weapon: Weapon, controls: Controls) -> World {
    let situation =
        Situation { has_turn: true, weapon, weapons_enabled: true, ..Situation::default() };
    world.advance(&[Orders { controls, situation }])
}

fn wait(world: World, frames: usize) -> World {
    (0..frames).fold(world, |world, _| play(world, Weapon::None, Controls::NONE))
}

#[test]
fn a_keg_leaves_four_flames_that_fly_off_along_the_diagonals() {
    let mut world = on_floor();
    world.bodies.add_keg(Keg::lying_at(pixels(700, 165)));
    world.set_off(Blast { center: pixels(650, 165), damage: 50, strength: 100, factor: 1 });
    let world = wait(world, 1);
    let flames: Vec<_> =
        world.flames.iter().map(|flame| (flame.position, flame.velocity)).collect();
    let speed = |right, down| pixels(8 * right, 8 * down);
    let place = pixels(700, 165);
    let expected = [speed(-1, -1), speed(1, -1), speed(-1, 1), speed(1, 1)].map(|it| (place, it));
    assert_eq!(flames, expected);
    assert!(world.flames.iter().all(|flame| flame.record == flame::OF_KEG));
}

#[test]
fn a_fire_bottle_leaves_one_lasting_flame_falling_where_it_goes_off() {
    let mut world = on_floor();
    let settings = ThrowSettings { fuse_seconds: 3, bounces_high: false };
    let bottle = Projectile::launch(FIRE_BOTTLE, settings, pixels(700, 172), vector(0, 300000));
    world.bodies.add_projectile(bottle);
    let world = wait(world, 1);
    let [blast] = world.blasts[..] else { panic!("no blast: {:?}", world.blasts) };
    assert_eq!((blast.damage, blast.strength), (15, 75));
    let [flame] = &world.flames[..] else { panic!() };
    assert_eq!((flame.position, flame.velocity), (blast.center, pixels(0, 4)));
    assert_eq!(flame.record, flame::OF_FIRE_BOTTLE);
}

#[test]
fn what_leaves_no_flame_leaves_none() {
    let mut world = on_floor();
    world.bodies.add_projectile(launch(pixels(700, 172), vector(0, 300000)));
    let world = wait(world, 1);
    assert_eq!((world.blasts.len(), world.flames.len()), (1, 0));
    assert!(LAUNCHER.flame.is_none());
}

#[test]
fn putting_down_the_target_uses_the_strike_and_a_plane_sets_out() {
    let target = Controls {
        target: Some(pixels(800, 100)),
        strike_direction: Some(Facing::Left),
        ..Controls::NONE
    };
    let strike = Weapon::Strike(BOMB_STRIKE);
    let mut world = play(on_floor(), strike, target);
    let mut states = vec![world.character(0).state];
    while world.planes.is_empty() {
        world = play(world, strike, Controls::NONE);
        states.push(world.character(0).state);
    }
    assert_eq!(states, [State::Firing, State::AfterShot]);
    let plane = &world.planes[0];
    assert_eq!((plane.target, plane.direction), (pixels(800, 100), Facing::Left));
    // A drop from 208 pixels above the plane's height takes 51 frames down there, and goes 204 pixels
    // sideways: the plane begins to drop 80 + 204 pixels before the target. From 1024 pixels away, at 32
    // a frame, it gets there in its 25th frame, the first of which is the one after it set out.
    let mut frames = 0;
    while world.projectiles().count() == 0 {
        world = wait(world, 1);
        frames += 1;
        assert!(world.unrest > 0);
    }
    assert_eq!(frames, 25);
    let first = world.projectiles().next().unwrap().position;
    assert_eq!(first, pixels(800 + 1024 - 24 * 32, -208));
    let world = wait(world, 4);
    let drops: Vec<i32> = world.projectiles().map(|drop| drop.position.x.pixel()).collect();
    assert_eq!(drops.len(), 5);
    assert!(world.planes.is_empty());
    assert!(drops[0] < first.x.pixel() && drops.windows(2).all(|two| two[0] > two[1]));
}

#[test]
fn a_target_without_a_strike_in_hand_uses_nothing() {
    let target = Controls { target: Some(pixels(800, 100)), ..Controls::NONE };
    let world = play(on_floor(), Weapon::LAUNCHER, target);
    assert_eq!(world.character(0).state, State::Standing);
    assert!(world.planes.is_empty());
}

/// A flame lying on the floor this many pixels to the right of the character.
fn flame_beside(world: &mut World, right: i32) {
    let start = FlameStart::new(flame::OF_KEG, pixels(500 + right, 176), Vector::ZERO);
    world.light(start, None);
}

/// The frame number makes it a frame in which a flame with 15 children can touch somebody.
fn ready_to_burn() -> World {
    let mut world = on_floor();
    world.frame = 2;
    world
}

#[test]
fn a_flame_hurts_the_character_it_reaches() {
    let mut world = ready_to_burn();
    flame_beside(&mut world, 5);
    let world = wait(world, 1);
    let character = world.character(0);
    assert_eq!((character.health, world.burnt.as_slice()), (99, &[0][..]));
    assert_eq!(world.losses, [Loss { number: 0, points: 1 }]);
    assert!(world.flames[0].cool_down >= 100);
}

#[test]
fn nobody_is_hurt_by_two_flames_in_one_frame_but_both_wait() {
    let mut world = ready_to_burn();
    flame_beside(&mut world, 5);
    flame_beside(&mut world, -5);
    let world = wait(world, 1);
    assert_eq!(world.character(0).health, 99);
    assert!(world.flames.iter().all(|flame| flame.cool_down >= 100));
}

#[test]
fn a_flame_out_of_reach_hurts_nobody() {
    let mut world = ready_to_burn();
    flame_beside(&mut world, 40);
    let world = wait(world, 1);
    assert_eq!((world.character(0).health, world.flames[0].cool_down), (100, 0));
}

#[test]
fn when_too_many_burn_the_oldest_goes_out() {
    let mut world = on_floor();
    world.rules.fire = FireRules { cap: 2, ..FireRules::default() };
    for right in [100, 200, 300] {
        flame_beside(&mut world, right);
    }
    let out: Vec<bool> = world.flames.iter().map(|flame| flame.is_out).collect();
    assert_eq!(out, [true, false, false]);
    let world = wait(world, 1);
    let places: Vec<i32> = world.flames.iter().map(|flame| flame.position.x.pixel()).collect();
    assert_eq!(&places[..2], [700, 800]);
}

#[test]
fn a_flame_that_makes_room_for_its_own_child_goes_out_after_its_step() {
    let mut world = on_floor();
    world.rules.fire = FireRules { cap: 1, ..FireRules::default() };
    flame_beside(&mut world, 100);
    world.flames[0].spawn_clock = 80;
    let world = wait(world, 1);
    // The first child takes its place, and then makes room for the second.
    let [child] = &world.flames[..] else { panic!("{:?}", world.flames) };
    assert_eq!((child.children, child.side), (14, 1));
}

#[test]
fn a_blast_throws_flames_and_feeds_them() {
    let mut world = on_floor();
    flame_beside(&mut world, 100);
    world.flames[0].strength = 1000;
    world.set_off(Blast { center: pixels(560, 176), damage: 50, strength: 100, factor: 1 });
    let flame = &world.flames[0];
    assert!(flame.strength > 1000 && flame.velocity.x > Fixed::ZERO && flame.moving);
}

#[test]
fn the_end_of_a_turn_wears_down_lasting_flames() {
    let mut world = on_floor();
    world.rules.fire.turn_cost = 1000;
    world.light(FlameStart::new(flame::OF_FIRE_BOTTLE, pixels(600, 176), Vector::ZERO), None);
    flame_beside(&mut world, 200);
    world.end_turn_for_fire();
    let strengths: Vec<i32> = world.flames.iter().map(|flame| flame.strength).collect();
    assert_eq!(strengths, [64535, 65535]);
}

#[test]
fn the_world_waits_for_flames_that_move() {
    let mut world = on_floor();
    world.light(FlameStart::new(flame::OF_KEG, pixels(800, 50), pixels(0, 8)), None);
    let world = wait(world, 1);
    assert!(world.flames[0].moving && world.unrest > 0);
    // Slower than 5 pixels a frame, it counts as still.
    let mut world = wait(world, 1);
    world.flames[0].velocity = pixels(2, 2);
    world.unrest = 0;
    let world = wait(world, 1);
    assert!(!world.flames[0].moving);
}
