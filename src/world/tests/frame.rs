//! A frame as a whole: who moves and acts when.

use super::*;

#[test]
fn a_jump_crouches_flies_lands_and_stands() {
    let jump = press(Controls { jumps: 1, ..Controls::default() });
    let world = world_with(flat_floor(), standing_at(100)).advance(&jump);
    let (crouched, world) = frames_in(State::Crouch, world);
    assert_eq!(crouched, 20);
    assert_eq!(world.character(0).position, Vector::ZERO.offset_pixels(100, 170));
    let (_, world) = frames_in(State::Jumping, world);
    let (landed, world) = frames_in(State::Landing, world);
    assert_eq!(landed, 12);
    let stander = world.character(0);
    assert_eq!(stander.state, State::Standing);
    assert!(stander.position.x.pixel() > 100);

    // The finished clock can still be seen for this one frame.
    assert_eq!(stander.clock.unwrap().elapsed, Fixed::from_units(70954));
    let world = world.advance(&press(Controls::default()));
    assert_eq!(world.character(0).clock, None);
}

#[test]
fn a_weapon_used_in_a_jump_changes_only_its_clock_and_its_landing() {
    let nothing = press(Controls::default());
    let jump = press(Controls { jumps: 1, ..Controls::default() });
    let mut plain = world_with(flat_floor(), standing_at(100)).advance(&jump);
    for _ in 0..22 {
        plain = plain.advance(&nothing);
    }
    assert_eq!(plain.character(0).state, State::Jumping);
    let mut fire = press(Controls { fire: true, ..Controls::default() });
    fire[0].situation.weapon = Weapon::JumpWeapon;
    fire[0].situation.weapons_enabled = true;
    let mut fired = plain.clone().advance(&fire);
    plain = plain.advance(&nothing);

    let mut elapsed = 0;
    while plain.character(0).state == State::Jumping {
        elapsed += 2977;
        let (jumper, other) = (fired.character(0), plain.character(0));
        let clock = Clock { kind: ClockKind::JumpAfterFire, elapsed: Fixed::from_units(elapsed) };
        assert_eq!(*jumper, Character { clock: Some(clock), ..other.clone() });
        (fired, plain) = (fired.advance(&nothing), plain.advance(&nothing));
    }
    let lander = fired.character(0);
    let clock = Clock { kind: ClockKind::LandAfterFire, elapsed: Fixed::from_units(3638) };
    assert_eq!((lander.state, lander.clock), (State::Landing, Some(clock)));
    assert_eq!(frames_in(State::Landing, fired).0, 18);
}

#[test]
fn walking_off_an_edge_falls_two_frames_later() {
    // Anchored at row 176, the widest rows of the outline just rest on the corner.
    let ledge = land_where(|column, row| row >= 177 && column >= 617);
    let walker = Character::standing_at(Vector::ZERO.offset_pixels(613, 176), Facing::Left);
    let left = press(Controls { left: true, ..Controls::default() });

    let world = world_with(ledge, walker).advance(&left);
    let paused = world.character(0).clone();
    assert_eq!((paused.state, paused.position.x.pixel()), (State::StopPause, 612));
    assert_eq!(paused.velocity, Vector::ZERO);

    let fallen = world.advance(&left).character(0).clone();
    assert_eq!((fallen.state, fallen.position.x.pixel()), (State::Falling, 611));
    assert_eq!(fallen.velocity.y, Rules::default().gravity);
    assert_eq!(fallen.position.y - paused.position.y, Fixed::from_units(15728));
}

#[test]
fn a_long_fall_turns_into_a_tumble() {
    let mut faller = standing_at(100);
    faller.position.y = Fixed::ZERO;
    faller.state = State::Falling;
    faller.velocity.y = Fixed::from_units(524288 - 15728);
    let world = world_with(flat_floor(), faller).advance(&press(Controls::default()));
    assert_eq!(world.character(0).state, State::Tumbling);
}

#[test]
fn characters_act_by_number_and_not_by_place() {
    let mut world =
        World::new(Rules::default(), flat_floor(), [100, 200].map(standing_at).to_vec());
    for (number, place) in [(0, 2), (1, 1)] {
        let shooter = world.character_mut(number);
        (shooter.state, shooter.about_to_shoot, shooter.place_in_order) =
            (State::Firing, true, place);
    }
    world.bodies.sort_by_place();
    assert_eq!(world.bodies.order, [Body::Character(1), Body::Character(0)]);
    let world = world.advance(&[Orders::default(); 2]);
    let columns: Vec<i32> = world.projectiles().map(|shot| shot.position.x.pixel()).collect();
    assert_eq!(columns, [114, 214]);
}

#[test]
fn a_thrown_shooter_moves_behind_its_shot_only_if_it_changes_its_group() {
    let characters = [100, 200].map(standing_at).to_vec();
    let mut world = World::new(Rules::default(), flat_floor(), characters);
    let shooter = world.character_mut(0);
    (shooter.state, shooter.about_to_shoot) = (State::Firing, true);
    let mut world = world.advance(&[Orders::default(); 2]);
    let places = |world: &World| [0, 1].map(|number| world.character(number).place_in_order);
    assert_eq!(places(&world), [1, 2]);

    // The blast throws both, but the shooter was in the flying group already.
    world.set_off(Blast::of_launcher(Vector::ZERO.offset_pixels(150, 170)));
    assert!([0, 1].iter().all(|&number| world.character(number).health < 100));
    assert_eq!(places(&world), [1, 4]);
    assert_eq!(world.bodies.order[1], Body::Empty);
    world.bodies.close_gaps();
    assert_eq!(places(&world), [1, 3]);
    assert_eq!(world.bodies.standing(0), Standing::BeforeProjectiles);
    assert_eq!(world.bodies.standing(1), Standing::BehindProjectiles);
}

#[test]
fn every_blast_is_as_strong_as_the_rules_of_the_moment_say() {
    let mut world = world_with(flat_floor(), standing_at(100));
    world.rules.damage_factor = 2;
    // The blast of a death, 8 pixels away with a reach of (2 * 30 + 2) * 2 = 124: H = 28.
    world.set_off(Blast {
        center: standing_at(108).position,
        damage: 30,
        strength: 100,
        factor: 1,
    });
    assert_eq!(world.character(0).health, 100 - 2 * 28);
    assert_eq!(world.blasts[0].hole_radius(), 62);
}

#[test]
fn projectiles_go_off_after_they_moved_and_before_characters_act() {
    let dropping_from = |row| {
        let velocity = Vector::new(Fixed::ZERO, Fixed::PIXEL);
        let place = Vector::ZERO.offset_pixels(100, row);
        Projectile { fuse: 0, ..Projectile::launch(place, velocity) }
    };
    let mut world = world_with(flat_floor(), standing_at(160));
    for row in [50, 100] {
        world.bodies.add_projectile(dropping_from(row));
    }
    let world = world.advance(&press(Controls { right: true, ..Controls::default() }));

    let rows: Vec<i32> = world.blasts.iter().map(|blast| blast.center.y.pixel()).collect();
    assert_eq!(rows, [51, 101]);
    assert_eq!(world.projectiles().count(), 0);
    // The character was hit before it could take its step.
    let character = world.character(0);
    assert!(character.health < 100);
    assert_eq!(character.position, standing_at(160).position);
    assert!(world.advance(&press(Controls::default())).blasts.is_empty());
}
