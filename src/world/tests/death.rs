//! Dying, its blast, and the grave.

use super::*;

#[test]
fn the_leftmost_character_without_health_dies_first() {
    let mut world =
        World::new(Rules::default(), flat_floor(), [300, 100, 200, 100].map(standing_at).to_vec());
    assert_eq!(world.next_to_die(), None);
    for (number, expected) in [(0, 0), (2, 2), (3, 3), (1, 1)] {
        world.character_mut(number).health = 0;
        assert_eq!(world.next_to_die(), Some(expected));
    }
    world.character_mut(1).state = State::Dying;
    assert_eq!(world.next_to_die(), Some(3));
}

#[test]
fn only_those_who_act_later_pass_through_the_dying_at_once() {
    // Both walkers are 9 columns from the one who dies, and touch it with the next whole pixel.
    let mut characters = [100, 109, 118].map(standing_at).to_vec();
    for walker in [0, 2] {
        characters[walker].position.x = characters[walker].position.x.last_in_pixel();
    }
    characters[2].position.x = characters[2].position.x.first_in_pixel();
    characters[1].health = 0;
    let toward = |right: bool| Controls { left: !right, right, ..Controls::default() };
    let mut orders = vec![Orders::default(); 3];
    (orders[0].controls, orders[2].controls) = (toward(true), toward(false));
    orders[1].situation.starts_dying = true;
    let world = World::new(Rules::default(), flat_floor(), characters.clone());
    let world = world.advance(&orders);
    assert_eq!(world.character(1).state, State::Dying);

    let walkers = [0, 2].map(|number| world.character(number).clone());
    assert_eq!(walkers.clone().map(|walker| walker.state), [State::Walking; 2]);
    // The first one had to climb, and the other did not.
    let half_pixel = Vector::new(Fixed::from_units(32768), Fixed::ZERO);
    let climbed = characters[0].position.offset_pixels(0, -6) + half_pixel;
    assert_eq!(walkers[0].position, climbed);
    assert_eq!(walkers[1].position, characters[2].position - half_pixel);
}

#[test]
fn a_death_takes_86_frames_and_ends_in_a_blast_and_a_grave() {
    // The second character dies. The first is in reach of the blast, as is the third.
    let mut characters = [180, 200, 230, 400].map(standing_at).to_vec();
    characters[1].health = 0;
    let mut orders = vec![Orders::default(); 4];
    orders[1].situation.starts_dying = true;
    let mut world = World::new(Rules::default(), flat_floor(), characters).advance(&orders);
    assert_eq!(world.character(1).state, State::Dying);
    assert_eq!(world.character(1).place_in_order, 4);
    orders[1].situation.starts_dying = false;

    for _ in 0..85 {
        world = world.advance(&orders);
        assert_eq!((world.character(1).state, world.blasts.len()), (State::Dying, 0));
        assert_eq!(world.unrest, 12);
    }
    let place = world.character(1).position;
    let world = world.advance(&orders);
    assert_eq!(
        world.blasts,
        [Blast { center: place.offset_pixels(0, 10), damage: 30, strength: 100, factor: 1 }]
    );
    assert!(!world.bodies.is_present(1));
    assert!([0, 2].iter().all(|&number| world.character(number).health < 100));
    assert_eq!(world.character(3).health, 100);
    let last = world.bodies.order.last();
    let grave = Grave { place_in_order: 4, ..Grave::rising_from(place, 0) };
    assert_eq!(last, Some(&Body::Grave(grave)));
    // Whoever acts after the dead one already does so as the blast left it.
    assert_eq!(world.character(2).state, State::Tumbling);
    let places = [3, 0, 2].map(|number| world.character(number).place_in_order);
    assert_eq!(places, [1, 2, 3]);

    let mut world = world;
    while !world.is_settled() {
        world = world.advance(&orders);
    }
    assert!(world.bodies.graves().next().unwrap().resting);
}

/// A world in which the only character, at `place` on a floor from `floor_row` on, goes off in the
/// next frame.
fn about_to_leave_a_grave(place: Vector, floor_row: i32, rules: Rules) -> World {
    let solid = (0..200 * 700).map(|pixel| pixel / 200 >= floor_row).collect();
    let land = Land::empty(200, 700).with_window(0, 0, 200, solid);
    let mut dying = Character::standing_at(place, Facing::Right);
    (dying.state, dying.health, dying.frames_dying) = (State::Dying, 0, 85);
    World::new(rules, land, vec![dying])
}

fn the_grave(world: &World) -> &Grave {
    world.bodies.graves().next().expect("there is a grave")
}

#[test]
fn a_grave_bounces_to_rest_in_the_hole_that_the_death_has_made() {
    // The worked example of specs/08, "The grave's movement". The hole goes down to row 637.
    let orders = [Orders::default()];
    let place = vector(100 * 65536, 39190527);
    let mut world = about_to_leave_a_grave(place, 604, Rules::default()).advance(&orders);
    let mut seen = vec![(39190527, -131072)];
    while !the_grave(&world).resting {
        let grave = the_grave(&world);
        assert_eq!((grave.position.x, world.unrest), (place.x, 12));
        world = world.advance(&orders);
        let grave = the_grave(&world);
        seen.push((grave.position.y.units(), grave.speed_down.units()));
    }
    assert_eq!(seen[1], (39075183, -115344));
    // The first contact comes 27 frames after the grave was made, and the second 24 frames later.
    assert_eq!((seen[27].1, seen[28].1), (293584, -185584));
    assert_eq!(seen[27 + 24..=28 + 24], [(41578961, 176160), (41587602, -115131)]);

    let bounces: Vec<(i32, i32)> = seen
        .windows(2)
        .map(|pair| (pair[0].1, pair[1].1))
        .filter(|(before, after)| before > after)
        .collect();
    let expected = [
        (293584, -185584),
        (176160, -115131),
        (105061, -72472),
        (69080, -50884),
        (43484, -35526),
        (27386, 0),
    ];
    assert_eq!(bounces, expected);
    // It has moved for 89 frames, the one in which it was made among them, and rests in the 90th.
    assert_eq!((seen.len(), world.unrest), (90, 11));
    let floor = 636 * 65536 - 1;
    assert_eq!(*seen.last().unwrap(), (floor, 0));
}

#[test]
fn a_blast_moves_a_grave_again_and_the_world_waits_for_it() {
    let orders = [Orders::default()];
    let place = Vector::ZERO.offset_pixels(100, 170);
    let mut world = about_to_leave_a_grave(place, 177, Rules::default()).advance(&orders);
    while !world.is_settled() {
        world = world.advance(&orders);
    }
    let before = the_grave(&world).clone();
    let center = before.position.offset_pixels(10, 20);
    let spent = Projectile { fuse: 0, ..Projectile::launch(center, Vector::ZERO) };
    world.rules.gravity = Fixed::ZERO;
    world.bodies.add_projectile(spent);
    let world = world.advance(&orders);
    let grave = the_grave(&world).clone();
    assert_eq!((grave.position, world.unrest), (before.position, 12));
    assert!(grave.speed_down < Fixed::ZERO);
    let moved = world.advance(&orders);
    let pushed = the_grave(&moved);
    assert_eq!(pushed.position, before.position + Vector::new(Fixed::ZERO, grave.speed_down));
}

#[test]
fn a_grave_and_the_others_pass_through_each_other() {
    // It falls onto somebody's head, and a projectile flies through it.
    let place = Vector::ZERO.offset_pixels(100, 150);
    let mut world = World::new(Rules::default(), flat_floor(), vec![standing_at(100)]);
    world.bodies.add_grave(place, 0);
    world
        .bodies
        .add_projectile(Projectile::launch(place.offset_pixels(-10, 0), vector(20 * 65536, 0)));
    let mut world = world.advance(&[Orders::default()]);
    let projectile = world.projectiles().next().unwrap();
    assert_eq!(projectile.position.x, place.offset_pixels(10, 0).x);
    while !the_grave(&world).resting {
        world = world.advance(&[Orders::default()]);
    }
    assert_eq!(the_grave(&world).position.y.pixel(), 174);
    let stander = world.character(0);
    assert_eq!((stander.state, stander.position), (State::Standing, standing_at(100).position));
}

#[test]
fn a_grave_in_the_water_is_gone_at_the_kill_line() {
    let rules = Rules { water_row: 140, kill_row: 160, ..Rules::default() };
    let place = Vector::ZERO.offset_pixels(100, 150);
    let orders = [Orders::default()];
    let mut world = about_to_leave_a_grave(place, 699, rules).advance(&orders);
    // The place of the dead has closed up behind it.
    assert_eq!((the_grave(&world).lost, the_grave(&world).place_in_order), (false, 1));
    world = world.advance(&orders);
    // -131072 * 52428 / 65536 is -104856, and the water pulls with 19660.
    let grave = the_grave(&world);
    assert_eq!((grave.speed_down.units(), grave.lost), (-104856 + 19660, true));
    while world.bodies.graves().next().is_some() {
        assert_eq!(world.unrest, 12);
        assert!(the_grave(&world).position.y.pixel() < 160);
        world = world.advance(&orders);
    }
    assert_eq!((world.bodies.order.len(), world.bodies.graves_made()), (0, 1));
    // It was still moving in the frame in which it went.
    assert_eq!(world.unrest, 12);
}

#[test]
fn a_grave_acts_right_after_its_own_team() {
    // The grave gets into the water in the frame in which somebody beside it goes off.
    let speed_after_blast_of_team = |team| {
        let place = Vector::ZERO.offset_pixels(100, 150);
        let mut dying = Character::standing_at(place, Facing::Right);
        (dying.state, dying.health, dying.frames_dying) = (State::Dying, 0, 85);
        dying.team = team;
        let rules = Rules { water_row: 140, kill_row: 300, ..Rules::default() };
        let mut world = World::new(rules, Land::empty(1000, 400), vec![standing_at(900), dying]);
        world.character_mut(0).position.y = Fixed::ZERO;
        world.bodies.add_grave(place, 0);
        world.bodies.graves_mut().for_each(|grave| grave.speed_down = Fixed::ZERO);
        let world = world.advance(&[Orders::default(); 2]);
        let graves: Vec<&Grave> = world.bodies.graves().collect();
        assert_eq!([graves[0].team, graves[1].team], [0, team]);
        assert!(graves[0].lost && graves[0].in_water);
        graves[0].speed_down.units()
    };
    // Somebody of its own team comes before its step, and the blast throws it up.
    assert!(speed_after_blast_of_team(0) < 0);
    // By the time the next team acts, it takes no blasts any more.
    assert_eq!(speed_after_blast_of_team(1), 19660);
}

#[test]
fn nothing_touches_a_character_that_is_dying() {
    let mut dying = standing_at(200);
    (dying.state, dying.health) = (State::Dying, 0);
    let mut world = World::new(Rules::default(), Land::empty(1000, 400), vec![dying.clone()]);
    world.set_off(Blast::of_launcher(dying.position));
    let world = world.advance(&[Orders::default()]);
    assert_eq!(
        (world.character(0).position, world.character(0).velocity),
        (dying.position, Vector::ZERO)
    );
    assert_eq!(world.character(0).state, State::Dying);
}
