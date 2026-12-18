//! Written from specs/10-weapons.md, "Block W": walkers among characters, keys and the herd.

use super::*;
use crate::random::Random;
use crate::weapon_record::{
    ThrowSettings, WeaponRecord, FLYING_WALKER, HERD_WALKER, LAUNCHED_WALKER,
    LAUNCHED_WALKERS_WALKER, WALKER,
};

const FIRE: Controls = Controls { fire: true, ..Controls::NONE };
const SETTINGS: ThrowSettings = ThrowSettings { fuse_seconds: 1, bounces_high: false };

fn armed_with(record: &'static WeaponRecord, controls: Controls) -> [Orders; 1] {
    let situation = Situation {
        has_turn: true,
        weapon: Weapon::Thrown(record),
        weapons_enabled: true,
        ..Situation::default()
    };
    [Orders { controls, situation }]
}

fn dropped(record: &'static WeaponRecord) -> World {
    let start = world_with(flat_floor(), Character { facing: Facing::Right, ..standing_at(500) });
    start.advance(&armed_with(record, FIRE)).advance(&armed_with(record, Controls::NONE))
}

fn walker(world: &World) -> &Projectile {
    world.projectiles().next().expect("no walker")
}

fn until_it_walks(mut world: World, record: &'static WeaponRecord) -> World {
    for _ in 0..200 {
        if walker(&world).walk.is_some_and(|walk| walk.walks()) {
            return world;
        }
        world = world.advance(&armed_with(record, Controls::NONE));
    }
    panic!("it never walks");
}

#[test]
fn a_dropped_walker_comes_to_rest_and_walks_two_pixels_a_frame_the_way_it_was_dropped() {
    let world = until_it_walks(dropped(WALKER), WALKER);
    let body = walker(&world);
    assert_eq!((body.owner, body.walk.unwrap().facing), (Some(0), Facing::Right));
    let before = body.position;
    let world = world.advance(&armed_with(WALKER, Controls::NONE));
    assert_eq!(walker(&world).position, before.offset_pixels(2, 0));
}

#[test]
fn a_second_press_of_the_fire_key_sets_the_walker_off_and_drops_nothing() {
    let world = until_it_walks(dropped(WALKER), WALKER);
    let world = world.advance(&armed_with(WALKER, FIRE));
    let [blast] = world.blasts[..] else { panic!("no blast: {:?}", world.blasts) };
    assert_eq!((blast.damage, blast.strength), (75, 100));
    assert_eq!(world.projectiles().count(), 0);
}

#[test]
fn the_fire_key_makes_a_flying_walker_take_off_and_left_and_right_steer_it() {
    let world = until_it_walks(dropped(FLYING_WALKER), FLYING_WALKER);
    let world = world.advance(&armed_with(FLYING_WALKER, FIRE));
    let walk = walker(&world).walk.unwrap();
    assert_eq!(walk.heading, Some(Angle::ZERO));
    let before = walker(&world).position;
    let world = world.advance(&armed_with(FLYING_WALKER, Controls::NONE));
    assert_eq!(walker(&world).position, before.offset_pixels(0, -8));
    let right = Controls { right: true, ..Controls::NONE };
    let world = world.advance(&armed_with(FLYING_WALKER, right));
    assert_eq!(walker(&world).walk.unwrap().heading, Some(Angle::from_units(1456)));
    assert_eq!(
        world.character(0).position.x,
        world_with(flat_floor(), standing_at(500)).character(0).position.x
    );
}

#[test]
fn a_herd_comes_one_walker_every_25_frames() {
    let mut start =
        world_with(flat_floor(), Character { facing: Facing::Right, ..standing_at(500) });
    start.character_mut(0).herd_size = 3;
    let mut world = start.advance(&armed_with(HERD_WALKER, FIRE));
    let mut counts = vec![];
    for _ in 0..60 {
        world = world.advance(&armed_with(HERD_WALKER, Controls::NONE));
        counts.push(world.projectiles().count());
    }
    let first_of = |count| counts.iter().position(|&it| it == count).unwrap();
    assert_eq!((first_of(1), first_of(2) - first_of(1), first_of(3) - first_of(2)), (0, 25, 25));
    assert!(world.herds.is_empty());
}

#[test]
fn a_launched_walker_becomes_a_walker_at_its_first_contact_without_a_blast() {
    let mut world = world_with(flat_floor(), standing_at(50));
    let velocity = Vector::new(Fixed::from_units(-100000), Fixed::from_units(300000));
    let flying = Projectile::launch(
        LAUNCHED_WALKER,
        SETTINGS,
        Vector::ZERO.offset_pixels(700, 170),
        velocity,
    );
    world.bodies.add_projectile(Projectile { owner: Some(0), ..flying });
    world.random = Random::after(5);
    for _ in 0..20 {
        if walker(&world).record != LAUNCHED_WALKER {
            break;
        }
        world = world.advance(&armed_with(LAUNCHED_WALKER, Controls::NONE));
        assert!(world.blasts.is_empty());
    }
    let body = walker(&world);
    assert_eq!(world.projectiles().count(), 1);
    assert_eq!((body.record, body.owner), (LAUNCHED_WALKERS_WALKER, Some(0)));
    assert_eq!(body.walk.unwrap().facing, Facing::Left);
}
