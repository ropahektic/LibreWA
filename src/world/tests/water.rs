//! In and out of the water.

use super::*;

#[test]
fn a_fall_past_the_water_in_one_frame_ends_without_drowning() {
    let mut faller = standing_at(100);
    (faller.state, faller.velocity.y) = (State::Falling, Fixed::from_pixels(5));
    let rules = Rules { water_row: 171, kill_row: 173, ..Rules::default() };
    let world = World::new(rules, Land::empty(1000, 400), vec![faller, standing_at(300)]);
    let world = world.advance(&[Orders::default(); 2]);
    assert!(!world.bodies.is_present(0) && world.bodies.is_present(1));
    assert_eq!((world.character(0).state, world.character(0).health), (State::Falling, 0));
    assert_eq!(world.character(1).place_in_order, 1);
    assert!(world.blasts.is_empty() && world.bodies.graves().next().is_none());
}

/// Below row 100 is water, down to `kill_row`.
fn flooded(kill_row: i32, land: Land, characters: Vec<Character>) -> World {
    World::new(Rules { water_row: 100, kill_row, ..Rules::default() }, land, characters)
}

/// Water leaves this character 50000 / 65536 of its speed.
fn swimmer(state: State, column: i32, row: i32, velocity: Vector) -> Character {
    Character {
        state,
        velocity,
        in_water: state == State::Drowning,
        water_damping: Fixed::from_units(50000),
        ..Character::standing_at(Vector::ZERO.offset_pixels(column, row), Facing::Right)
    }
}

#[test]
fn whoever_enters_the_water_still_meets_the_ground_but_sinks_into_it_later() {
    let faller = swimmer(State::Falling, 100, 170, vector(0, 65536));
    let orders = [Orders::default()];
    let flown = flooded(300, flat_floor(), vec![faller]).after_flight(&orders);
    // It wants to go down by 50000 + 19660 and lands on the floor, like out of the water.
    let lander = flown.character(0);
    assert_eq!((lander.state, lander.velocity), (State::Landing, Vector::ZERO));
    assert_eq!((lander.position, lander.in_water), (vector(6553600, 11206655), true));

    let world = flown.after_orders(&orders);
    let drowning = world.character(0).clone();
    assert_eq!((drowning.state, drowning.health), (State::Drowning, 0));
    assert_eq!((drowning.position, drowning.clock), (vector(6553600, 11206655), None));

    // From now on only place, speed and the figure's turn change. 19660 * 50000 / 65536 rounds
    // down to 14999. The figure turns by a third of the speed times 65536 / 6588384: 65, then 114.
    let world = world.advance(&orders);
    let sinking = |down, speed, turn| Character {
        position: vector(6553600, 11206655 + down),
        velocity: vector(0, speed),
        rotation: drowning.rotation + Angle::from_units(turn),
        ..drowning.clone()
    };
    assert_eq!(*world.character(0), sinking(19660, 19660, 65));
    let world = world.advance(&orders);
    assert_eq!(*world.character(0), sinking(19660 + 34659, 34659, 65 + 114));
}

#[test]
fn whoever_skips_off_the_water_goes_to_the_back_of_the_order_and_looks_ahead() {
    // Recorded: -414823 after the skim turns the facing. A jumper changes its group by it.
    let jumper = swimmer(State::Jumping, 500, 101, vector(-518536, 0));
    let mut other = standing_at(300);
    (other.position.y, other.resting) = (Fixed::ZERO, true);
    let world = flooded(300, Land::empty(1000, 400), vec![jumper, other]);
    let world = world.advance(&[Orders::default(); 2]);
    let skimmer = world.character(0);
    assert_eq!((skimmer.state, skimmer.facing), (State::Skimmed, Facing::Left));
    assert_eq!(skimmer.velocity, vector(-414823, 15728));
    assert_eq!((skimmer.place_in_order, world.character(1).place_in_order), (2, 1));
}

#[test]
fn whoever_enters_the_water_still_runs_into_others_but_not_later() {
    // The stander rests with nothing under it and is not looked at in this frame.
    let stander = Character { resting: true, ..swimmer(State::Standing, 189, 110, Vector::ZERO) };
    let after_a_frame = |state| {
        // A little too slow to skip off the water.
        let mover = swimmer(state, 200, 110, vector(-390000, 0));
        let world = flooded(300, Land::empty(1000, 400), vec![stander.clone(), mover]);
        let world = world.advance(&[Orders::default(); 2]);
        (world.character(0).clone(), world.character(1).clone())
    };
    // 390000 * 50000 / 65536 is 297546.4, and -297547 rounded down.
    let slowed = vector(-297547, 19660);
    let (struck, mover) = after_a_frame(State::Sliding);
    assert_eq!((struck.state, struck.velocity), (State::Sliding, vector(-297547, 0)));
    assert_eq!((mover.state, mover.velocity), (State::Drowning, slowed));
    // The knock comes after 28869 / 65536 of the way, at column 198; each part rounds down.
    assert_eq!(mover.position, vector(12809652, 110 * 65536 + 19659));
    assert_ne!(mover.rotation, Angle::ZERO);

    let (passed, mover) = after_a_frame(State::Drowning);
    assert_eq!((passed.state, passed.velocity), (State::Standing, Vector::ZERO));
    assert_eq!((mover.state, mover.velocity), (State::Drowning, slowed));
    assert_eq!(mover.position, vector(13107200 - 297547, 110 * 65536 + 19660));
    // 297547 * 65536 / 6588384
    assert_eq!(mover.rotation.units(), -2959);
}

#[test]
fn drowning_comes_before_the_end_of_a_fast_fall() {
    // 800000 * 50000 / 65536 is 610351: this would be a tumble in the air.
    let faller = swimmer(State::Falling, 100, 101, vector(0, 800000));
    let world = flooded(300, Land::empty(1000, 400), vec![faller]);
    let world = world.advance(&[Orders::default()]);
    let drowning = world.character(0);
    assert_eq!((drowning.state, drowning.fall_hurt), (State::Drowning, 0));
    assert_eq!(drowning.velocity, vector(0, 610351 + 19660));
    assert!(world.bodies.is_present(0));
}

#[test]
fn the_drowning_are_gone_at_the_kill_line_and_the_world_waits_for_them() {
    let orders = [Orders::default(); 2];
    let faller = swimmer(State::Falling, 100, 101, Vector::ZERO);
    let mut world = flooded(104, Land::empty(1000, 400), vec![faller, standing_at(300)]);
    world.character_mut(1).position.y = Fixed::ZERO;
    world.character_mut(1).resting = true;
    // The speeds are 19660, 34659, 46102, 54833, 61494: 216748 in all is the first sum past the
    // three rows from 101 to 104.
    let mut places = Vec::new();
    while world.bodies.is_present(0) {
        world = world.advance(&orders);
        // In the frame in which it goes, the world already counts down.
        let unrest = if world.bodies.is_present(0) { 12 } else { 11 };
        assert_eq!((world.unrest, world.character(0).health), (unrest, 0));
        assert_eq!(world.character(0).state, State::Drowning);
        places.push(world.character(0).position.y.units() - 101 * 65536);
    }
    assert_eq!(places, [19660, 54319, 100421, 155254, 216748]);
    assert_eq!(world.character(1).place_in_order, 1);
    assert!(world.blasts.is_empty() && world.bodies.graves().next().is_none());
    assert_eq!(world.next_to_die(), None);
}
