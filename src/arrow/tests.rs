use super::*;
use crate::character::Facing;
use crate::controls::{Controls, Orders, Situation, Weapon};
use crate::land::tests::{flat_floor, land_where};
use crate::world::World;

fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

/// An arrow of character 0 that comes from far away.
fn arrow(position: Vector, velocity: Vector) -> Arrow {
    Arrow { position, velocity, ..Arrow::shot(0, Vector::ZERO, Vector::ZERO) }
}

/// One frame of its flight, and what comes of it.
fn flown(arrow: &Arrow, others: &[Vector], land: &Land, rules: &Rules) -> (Arrow, ArrowFate) {
    let number_them = |(index, &position)| Bystander { number: index + 1, position };
    let others: Vec<_> = others.iter().enumerate().map(number_them).collect();
    let mut arrow = arrow.clone();
    arrow.fly(&others, &Scene { kegs: &[], boxes: &[], frame: 1, land, rules });
    let fate = arrow.act(&others, land, rules);
    (arrow, fate)
}

fn empty() -> Land {
    Land::empty(1000, 400)
}

const FIRE: Controls = Controls { fire: true, ..Controls::NONE };

fn play(world: World, controls: Controls, frames: usize) -> World {
    let mut orders = vec![Orders::default(); world.characters().count()];
    let situation = Situation {
        has_turn: true,
        weapon: Weapon::Arrow,
        weapons_enabled: true,
        ..Situation::default()
    };
    orders[0] = Orders { controls, situation };
    (0..frames).fold(world, |world, _| world.advance(&orders))
}

/// Archer 0 at column 500, and others at these columns of the same floor.
fn world_of(others: &[i32], land: Land) -> World {
    let characters = [500].iter().chain(others);
    let characters = characters.map(|&column| Character {
        aim: GroundAim::LEVEL,
        ..Character::standing_at(pixels(column, 170), Facing::Right)
    });
    let mut world = World::new(Rules::default(), land, characters.collect());
    world.character_mut(0).shots_left = SHOTS_PER_USE;
    world
}

#[test]
fn an_arrow_leaves_one_frame_after_the_press_and_two_frames_later_the_archer_is_free() {
    let mut world = world_of(&[], flat_floor());
    for (flying, after_use) in [(0, State::Aiming), (1, State::Standing)] {
        world = play(world, FIRE, 1);
        assert_eq!(
            (world.character(0).state, world.bodies.arrows().count()),
            (State::Firing, flying)
        );
        world = play(world, Controls::NONE, 1);
        let arrow = world.bodies.arrows().last().unwrap();
        assert_eq!(arrow.position, pixels(506, 170));
        assert_eq!(arrow.velocity, pixels(20, 0));
        assert_eq!(world.character(0).state, State::AfterShot);
        world = play(world, Controls::NONE, 1);
        assert_eq!(world.character(0).state, State::ShotDone);
        world = play(world, Controls::NONE, 1);
        assert_eq!(world.character(0).state, after_use);
    }
}

#[test]
fn the_archer_aims_no_steeper_than_halfway() {
    let hold = |controls| {
        let world = play(world_of(&[], flat_floor()), controls, 200);
        world.character(0).aim.units()
    };
    assert_eq!(hold(Controls { up: true, ..Controls::NONE }), 49152);
    assert_eq!(hold(Controls { down: true, ..Controls::NONE }), 16384);
}

#[test]
fn it_flies_straight_whatever_gravity_and_wind_there_are() {
    let rules = Rules { wind: Fixed::from_units(9000), ..Rules::default() };
    let start = arrow(pixels(100, 100), vector(1000000, -300000));
    let (after, fate) = flown(&start, &[], &empty(), &rules);
    assert_eq!((after.position, fate), (start.position + start.velocity, ArrowFate::FliesOn));
    assert_eq!(after.velocity, start.velocity);
}

#[test]
fn far_from_the_map_it_begins_to_fall_at_twice_the_gravity_and_never_stops() {
    let is_astray = |position, velocity| {
        flown(&arrow(position, velocity), &[], &empty(), &Rules::default()).0.is_astray
    };
    assert!(!is_astray(pixels(-64, 100), vector(0, 10)));
    assert!(is_astray(pixels(-64, 100), vector(-1, 10)));
    assert!(
        !is_astray(pixels(1064, 100), vector(0, 10)) && is_astray(pixels(1064, 100), vector(1, 10))
    );
    // High up only if it goes straight up.
    assert!(
        !is_astray(pixels(100, -2048), vector(0, 0))
            && is_astray(pixels(100, -2048), vector(0, -1))
    );
    assert!(!is_astray(pixels(100, -2100), vector(5, -1)));

    let lost = Arrow { is_astray: true, ..arrow(pixels(100, 100), vector(100, 100)) };
    let (after, _) = flown(&lost, &[], &empty(), &Rules::default());
    assert_eq!((after.velocity, after.is_astray), (vector(100, 100 + 2 * 15728), true));
}

#[test]
fn it_hits_the_first_character_in_its_way_and_keeps_its_speed() {
    let start = arrow(pixels(200, 100), pixels(20, 0));
    let (after, fate) =
        flown(&start, &[pixels(218, 100), pixels(212, 100)], &empty(), &Rules::default());
    // Their widest rows reach 4 pixels to the side.
    assert_eq!((after.position.x.pixel(), fate), (207, ArrowFate::Hits(2)));
    assert_eq!(after.velocity, start.velocity);
    let (_, fate) = flown(&start, &[pixels(230, 100)], &empty(), &Rules::default());
    assert_eq!(fate, ArrowFate::FliesOn);
}

#[test]
fn it_stays_in_the_land_that_it_meets() {
    let wall = land_where(|column, _| column >= 210);
    let (after, fate) =
        flown(&arrow(pixels(200, 100), pixels(20, 0)), &[], &wall, &Rules::default());
    assert_eq!((after.position.x.pixel(), fate), (209, ArrowFate::Sticks));

    let mut world = world_of(&[], land_where(|column, row| row >= 177 || column >= 600));
    let land = world.land.clone();
    world = play(world, FIRE, 1);
    world = play(world, Controls::NONE, 10);
    assert_eq!(world.bodies.arrows().count(), 0);
    let mut expected = land;
    expected.fill(599, 170);
    assert_eq!(world.land, expected);
}

#[test]
fn water_takes_it_for_good() {
    let rules = Rules { water_row: 100, kill_row: 300, ..Rules::default() };
    let pillar = land_where(|_, row| row >= 150);
    let (mut sunk, mut fate) = flown(&arrow(pixels(200, 101), pixels(0, 20)), &[], &pillar, &rules);
    assert_eq!(sunk.velocity, vector(0, 1048560 + 19660));
    while fate == ArrowFate::FliesOn {
        (sunk, fate) = flown(&sunk, &[sunk.position], &pillar, &rules);
        assert!(sunk.in_water);
    }
    assert_eq!((fate, sunk.position.y.pixel() >= 300), (ArrowFate::Vanishes, true));
}

#[test]
fn a_hit_gives_a_quarter_of_the_speed_and_takes_15_points() {
    let flying = arrow(Vector::ZERO, vector(1000003, -500003));
    let hit = |is_shooter, factor| {
        let rules = Rules { damage_factor: factor, ..Rules::default() };
        let mut character = Character::standing_at(Vector::ZERO, Facing::Left);
        character.velocity = vector(7, 7);
        assert!(flying.hit(&mut character, is_shooter, &rules));
        assert_eq!(character.state, State::Blown);
        (character.velocity, character.health)
    };
    // Both quarters are rounded toward 0.
    assert_eq!(hit(false, 1), (vector(250007, -124993), 85));
    assert_eq!(hit(true, 2), (vector(-249993, 125007), 70));
    let mut dying = Character::standing_at(Vector::ZERO, Facing::Left);
    dying.state = State::Dying;
    let before = dying.clone();
    assert!(!flying.hit(&mut dying, false, &Rules::default()));
    assert_eq!(dying, before);
}

#[test]
fn an_arrow_that_starts_in_land_hits_the_archer_and_one_that_starts_in_somebody_hits_that_one() {
    let shoot = |others: &[i32], land| {
        let world = play(play(world_of(others, land), FIRE, 1), Controls::NONE, 1);
        assert_eq!(world.bodies.arrows().count(), 0);
        (world.struck.clone(), world.character(0).velocity.x.units())
    };
    let wall = land_where(|column, row| row >= 177 || column >= 506);
    assert_eq!(shoot(&[], wall), (vec![0], -5 * 65536));
    assert_eq!(shoot(&[509], flat_floor()), (vec![1], 0));
}
