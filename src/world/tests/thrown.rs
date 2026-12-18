//! Written from specs/10-weapons.md, "Block P": what is dropped, what rests, what throws out pieces, and
//! which random numbers all that draws.

use super::*;
use crate::aim::GroundAim;
use crate::launcher::{press_trigger, Shot};
use crate::random::Random;
use crate::weapon_record::{
    Throw, ThrowSettings, WeaponRecord, BIG_BOUNCER, DROPPED_CHARGE, LAUNCHER, LOBBER,
    SMALL_SPLITTER, SPLITTER_5, THROWN_WEAPONS, URN,
};

const FIRE: Controls = Controls { fire: true, ..Controls::NONE };
const SETTINGS: ThrowSettings = ThrowSettings { fuse_seconds: 1, bounces_high: false };
/// The anchor row of a small body that lies on the floor.
const ON_FLOOR: i32 = 174;

fn armed_with(record: &'static WeaponRecord, controls: Controls) -> [Orders; 1] {
    let situation = Situation {
        has_turn: true,
        weapon: Weapon::Thrown(record),
        weapons_enabled: true,
        ..Situation::default()
    };
    [Orders { controls, situation }]
}

fn on_floor(facing: Facing) -> World {
    world_with(flat_floor(), Character { facing, ..standing_at(500) })
}

/// Somebody far away, and this body in the air or on the floor.
fn world_with_body(record: &'static WeaponRecord, position: Vector, velocity: Vector) -> World {
    let mut world = world_with(flat_floor(), standing_at(50));
    world.bodies.add_projectile(Projectile::launch(record, SETTINGS, position, velocity));
    world.random = Random::after(987654321);
    world.frame = 700;
    world
}

/// The world after the frame in which something goes off, and how many frames that took.
fn until_blast(mut world: World) -> (usize, World) {
    for frames in 1..1000 {
        world = world.advance(&press(Controls::NONE));
        if !world.blasts.is_empty() {
            return (frames, world);
        }
    }
    panic!("nothing goes off");
}

#[test]
fn a_drop_takes_one_frame_of_firing_and_seven_more_until_the_character_is_free() {
    let start = on_floor(Facing::Right);
    let place = start.character(0).position;
    let mut world = start.advance(&armed_with(DROPPED_CHARGE, FIRE));
    // The press is in frame P, and this is row P + 1.
    assert_eq!((world.character(0).state, world.projectiles().count()), (State::Firing, 0));
    assert_eq!(world.character(0).power.units(), 3276);
    world = world.advance(&armed_with(DROPPED_CHARGE, Controls::NONE));
    let body = world.projectiles().next().unwrap();
    assert_eq!((body.record, body.fuse), (DROPPED_CHARGE, 5000));
    assert_eq!((body.position, body.velocity), (place, vector(46200, -63624)));
    for state in [[State::AfterShot; 6].as_slice(), &[State::ShotDone, State::Standing]].concat() {
        assert_eq!(world.character(0).state, state);
        world = world.advance(&armed_with(DROPPED_CHARGE, Controls::NONE));
    }
}

#[test]
fn a_drop_is_the_same_from_the_ground_and_from_the_rope_wherever_the_character_aims() {
    for (facing, velocity) in
        [(Facing::Right, vector(46200, -63624)), (Facing::Left, vector(-46224, -63624))]
    {
        let mut on_the_ground = on_floor(facing);
        on_the_ground.character_mut(0).aim = GroundAim::from_units(512);
        for controls in [FIRE, Controls::NONE] {
            on_the_ground = on_the_ground.advance(&armed_with(URN, controls));
        }
        assert_eq!(on_the_ground.projectiles().next().unwrap().velocity, velocity);

        let mut hanger = Character { facing, state: State::Rope, ..standing_at(500) };
        hanger.velocity = vector(-524288, 147237);
        let [orders] = armed_with(DROPPED_CHARGE, FIRE);
        let body = press_trigger(&mut hanger, &orders.controls, &orders.situation)
            .and_then(Shot::body)
            .unwrap();
        assert_eq!((body.position, body.velocity), (hanger.position, velocity));
        assert_eq!((hanger.state, hanger.power.units()), (State::Rope, 3276));
    }
}

#[test]
fn a_drop_in_a_jump_takes_the_rise_or_fall_along() {
    let mut jumper = Character { state: State::Jumping, ..standing_at(500) };
    jumper.velocity = vector(100000, -200000);
    let [orders] = armed_with(DROPPED_CHARGE, FIRE);
    let before = jumper.clone();
    let body = press_trigger(&mut jumper, &orders.controls, &orders.situation)
        .and_then(Shot::body)
        .unwrap();
    assert_eq!(body.velocity, vector(46200, -63624 - 200000));
    // The jump goes on as it was.
    assert_eq!(jumper, Character { power: Fixed::from_units(3276), ..before.clone() });
    for record in THROWN_WEAPONS.into_iter().filter(|it| it.throw != Throw::Dropped) {
        let [orders] = armed_with(record, FIRE);
        let mut jumper = before.clone();
        assert_eq!(press_trigger(&mut jumper, &orders.controls, &orders.situation), None);
    }
}

#[test]
fn the_lobber_goes_at_full_power_on_the_press_and_is_not_aimed_straight_up() {
    let mut world = on_floor(Facing::Right);
    world.rules.wind = Fixed::from_units(5000);
    world.character_mut(0).aim = GroundAim::STRAIGHT_UP;
    world = world.advance(&armed_with(LOBBER, Controls { up: true, ..Controls::NONE }));
    assert_eq!(world.character(0).aim.units(), 64512);
    world = world.advance(&armed_with(LOBBER, Controls { up: true, ..Controls::NONE }));
    assert_eq!(world.character(0).aim.units(), 64512);
    world.character_mut(0).aim = GroundAim::LEVEL;
    world = world.advance(&armed_with(LOBBER, FIRE));
    assert_eq!((world.character(0).state, world.character(0).power), (State::Firing, Fixed::ONE));
    world = world.advance(&armed_with(LOBBER, Controls::NONE));
    let body = world.projectiles().next().unwrap().clone();
    assert_eq!(body.position, world.character(0).position.offset_pixels(14, 0));
    assert_eq!(body.velocity, vector(24 * 65536, 0));
    world = world.advance(&armed_with(LOBBER, Controls::NONE));
    assert_eq!(world.projectiles().next().unwrap().velocity, vector(24 * 65536, 15728));
}

#[test]
fn a_dropped_charge_lies_where_it_lands() {
    let place = Vector::ZERO.offset_pixels(500, ON_FLOOR);
    let world = world_with_body(DROPPED_CHARGE, place, vector(100000, 100000));
    let landed = world.advance(&press(Controls::NONE));
    let body = landed.projectiles().next().unwrap();
    // Without friction, a floor stops it sideways. 115728 * 19660 / 65536 is 34716.97, rounded down.
    assert_eq!(body.velocity, vector(0, -34716));
}

#[test]
fn the_big_bouncer_lies_for_90_frames_after_its_fuse() {
    let place = Vector::ZERO.offset_pixels(500, ON_FLOOR);
    let lying = world_with_body(BIG_BOUNCER, place, Vector::ZERO);
    let (frames, world) = until_blast(lying);
    // 150 steps of the fuse, 90 at rest, and the one in which it goes off.
    assert_eq!(frames, 150 + 90 + 1);
    let blast = world.blasts[0];
    assert_eq!((blast.damage, blast.strength), (100, 125));
    assert_eq!(blast.center, place.offset_pixels(0, 37));
    assert_eq!(world.projectiles().count(), 0);
}

#[test]
fn pieces_come_out_of_the_body_itself_right_after_its_blast() {
    for (record, pieces) in [(SPLITTER_5, 5), (SMALL_SPLITTER, 5), (URN, 3)] {
        let place = Vector::ZERO.offset_pixels(500, 100);
        let mut world = world_with_body(record, place, vector(65536, -300000));
        if let Some(Body::Projectile(body)) = world.bodies.order.last_mut() {
            body.fuse = 0;
        }
        let mut random = world.random;
        let flown = world.clone().after_flight(&press(Controls::NONE));
        let body = flown.projectiles().next().unwrap();
        let (position, velocity) = (body.position, body.velocity);
        let (frames, after) = until_blast(world);
        assert_eq!(frames, 1);
        assert_eq!(after.blasts[0].center, position.offset_pixels(0, record.blast_depth()));
        // Two draws of the moving body and one of the blast, and then two for each piece.
        random.skip(3, 700);
        let expected = record.pieces.unwrap().scatter(position, velocity, &mut random, 700);
        assert_eq!(expected.len(), pieces);
        // Each piece has its behaviour step in the same frame: two draws, and 20 ms off its fuse. It
        // does not fly before the next frame.
        let mut drawn = random;
        let expected: Vec<_> = expected
            .into_iter()
            .map(|mut piece| {
                piece.sway(&mut drawn, 700);
                (piece.position, piece.velocity)
            })
            .collect();
        let places: Vec<_> = after.projectiles().map(|it| (it.position, it.velocity)).collect();
        assert_eq!((places, after.random), (expected, drawn));
        assert!(after.projectiles().all(|piece| piece.fuse == 8980));
    }
}

#[test]
fn a_piece_goes_off_on_its_first_contact_without_wind_and_without_pieces_of_its_own() {
    let piece = SMALL_SPLITTER.pieces.unwrap().record;
    let mut world =
        world_with_body(piece, Vector::ZERO.offset_pixels(500, ON_FLOOR - 5), vector(0, 65536));
    world.rules.wind = Fixed::from_units(9000);
    let (_, after) = until_blast(world);
    assert_eq!((after.blasts[0].damage, after.blasts[0].strength), (20, 100));
    assert_eq!(after.blasts[0].center.x, Fixed::from_pixels(500));
    assert_eq!(after.projectiles().count(), 0);
}

#[test]
fn a_shot_moves_the_random_numbers_on() {
    let mut world = on_floor(Facing::Right);
    let mut drawn = Vec::new();
    for controls in [FIRE, Controls { fire_release: true, ..Controls::NONE }]
        .into_iter()
        .chain([Controls::NONE; 3])
    {
        let next = world.clone().advance(&armed_with(LAUNCHER, controls));
        drawn.push(draws(&world, &next).unwrap());
        world = next;
    }
    // The press, one frame of firing, the shot, and two for each frame of the flight.
    assert_eq!(drawn, [1, 0, 1, 2, 2]);

    let lying =
        world_with_body(SPLITTER_5, Vector::ZERO.offset_pixels(500, ON_FLOOR), Vector::ZERO);
    assert_eq!(draws(&lying, &lying.clone().advance(&press(Controls::NONE))), Some(0));
    // Two for the flight and one for the floor.
    let falling = vector(0, 100000);
    let landing = world_with_body(SPLITTER_5, Vector::ZERO.offset_pixels(500, ON_FLOOR), falling);
    assert_eq!(draws(&landing, &landing.clone().advance(&press(Controls::NONE))), Some(3));

    let mut slider = standing_at(500);
    (slider.state, slider.velocity) = (State::Sliding, vector(300000, 0));
    let knock = World::new(Rules::default(), flat_floor(), vec![slider, standing_at(511)]);
    let orders = [press(Controls::NONE)[0]; 2];
    assert_eq!(draws(&knock, &knock.clone().advance(&orders)), Some(1));
}

#[test]
fn a_drop_from_the_ground_draws_nothing_until_its_body_moves() {
    let mut world = on_floor(Facing::Right);
    let mut drawn = Vec::new();
    for controls in [FIRE, Controls::NONE, Controls::NONE] {
        let next = world.clone().advance(&armed_with(DROPPED_CHARGE, controls));
        drawn.push(draws(&world, &next).unwrap());
        world = next;
    }
    // The press, the frame that makes the body, and its first step.
    assert_eq!(drawn, [0, 0, 2]);
}

#[test]
fn a_body_sounds_its_short_fuse_once() {
    let place = Vector::ZERO.offset_pixels(500, ON_FLOOR);
    let drawn_with_fuse = |record, fuse| {
        let mut world = world_with_body(record, place, Vector::ZERO);
        if let Some(Body::Projectile(body)) = world.bodies.order.last_mut() {
            body.fuse = fuse;
        }
        draws(&world, &world.clone().advance(&press(Controls::NONE)))
    };
    // From 800 to 780: the warning. Before and after that, a body lying still draws nothing.
    assert_eq!(drawn_with_fuse(SMALL_SPLITTER, 800), Some(1));
    assert_eq!(drawn_with_fuse(SMALL_SPLITTER, 820), Some(0));
    assert_eq!(drawn_with_fuse(SMALL_SPLITTER, 780), Some(0));
    assert_eq!(drawn_with_fuse(BIG_BOUNCER, 800), Some(1));
}

#[test]
fn pieces_without_room_go_off_at_once_and_still_take_their_numbers() {
    // A small splitter at somebody's feet: every piece would start inside the character, which reaches
    // 10 pixels up and down from its middle.
    let mut world = world_with(Land::empty(1000, 400), standing_at(500));
    let place = world.character(0).position.offset_pixels(0, 12);
    let mut splitter = Projectile::launch(SMALL_SPLITTER, SETTINGS, place, Vector::ZERO);
    splitter.fuse = 0;
    world.bodies.add_projectile(splitter);
    let after = world.advance(&press(Controls::NONE));
    assert_eq!((after.blasts.len(), after.projectiles().count()), (6, 0));
    assert_eq!(after.bodies.pieces_made(), 5);
    assert!(after.blasts[1..].iter().all(|blast| blast.damage == 20));
}

#[test]
fn a_game_may_have_the_weaker_small_splitter() {
    let mut world = on_floor(Facing::Right);
    world.rules.strong_splitter = false;
    for controls in [FIRE, Controls { fire_release: true, ..Controls::NONE }, Controls::NONE] {
        world = world.advance(&armed_with(SMALL_SPLITTER, controls));
    }
    let body = world.projectiles().next().unwrap();
    assert_eq!((body.record.damage, body.record.pieces.unwrap().count), (18, 4));
}

#[test]
fn a_blast_draws_more_for_whoever_it_hurts() {
    // 5 * (2n + 1) with n = k * H / 500, for more than 2 points of damage.
    let draws = |share| [0, 2, 3, 19, 20, 46, 100].map(|damage| draws_of_hit(damage, share));
    assert_eq!(draws(25), [0, 0, 5, 5, 15, 25, 55]);
    assert_eq!(draws(100), [0, 0, 5, 35, 45, 95, 205]);
}
