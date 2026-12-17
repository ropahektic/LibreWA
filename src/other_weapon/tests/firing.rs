//! Firing, on the ground and in the air.

use super::*;

#[test]
fn a_weapon_that_is_not_charged_fires_on_the_press() {
    for weapon in [AIMED, FOR_JUMPS] {
        let world = play(somebody(State::Aiming, 40960), holding(weapon), PRESS, 1);
        assert_eq!(world.character(0).power, weapon.power);
        let rows = weapon.rows_after_shot as usize;
        let expected = [(State::Firing, 1), (State::AfterShot, rows), (State::ShotDone, 1)];
        assert_eq!(rows_until_standing(world.clone(), holding(weapon)), expected);
        // Also if the weapon is gone from the hand right after the press.
        let empty_handed = Situation { weapon: Weapon::None, ..holding(weapon) };
        assert_eq!(rows_until_standing(world, empty_handed), expected);
    }
}

#[test]
fn a_charged_weapon_gains_its_own_power() {
    let slow = OtherWeapon { power: Fixed::from_units(500), ..CHARGED };
    for weapon in [CHARGED, slow] {
        let world = play(somebody(State::Standing, 40960), holding(weapon), PRESS, 1);
        let world = play(world, holding(weapon), NOTHING, 5);
        let shooter = world.character(0);
        assert_eq!(shooter.state, State::Charging);
        assert_eq!(shooter.power.units(), 6 * weapon.power.units());

        let release = Controls { fire_release: true, ..NOTHING };
        let world = play(world, holding(weapon), release, 1);
        assert_eq!(world.character(0).power.units(), 6 * weapon.power.units());
        let expected = [(State::Firing, 1), (State::AfterShot, 6), (State::ShotDone, 1)];
        assert_eq!(rows_until_standing(world, holding(weapon)), expected);
    }
}

/// Somebody 20 pixels above the floor.
fn in_the_air(state: State) -> World {
    let mut world = somebody(state, 40960);
    world.character_mut(0).position = Vector::ZERO.offset_pixels(500, 150);
    world
}

#[test]
fn only_some_other_weapons_work_in_a_jump() {
    let power_after_press = |weapon, state| {
        let world = play(in_the_air(state), holding(weapon), PRESS, 1);
        let character = world.character(0);
        assert_eq!((character.state, character.clock), (state, None));
        character.power.units()
    };
    assert_eq!(power_after_press(FOR_JUMPS, State::Jumping), 3276);
    assert_eq!(power_after_press(FOR_JUMPS, State::Falling), 0);
    assert_eq!(power_after_press(AIMED, State::Jumping), 0);
}

#[test]
fn another_weapon_used_in_a_jump_only_sets_the_power() {
    let jump = |controls| play(in_the_air(State::Jumping), holding(FOR_JUMPS), controls, 1);
    let (mut fired, mut plain) = (jump(PRESS), jump(NOTHING));
    let mut landings = 0;
    for _ in 0..60 {
        let expected = Character { power: FOR_JUMPS.power, ..plain.character(0).clone() };
        assert_eq!(*fired.character(0), expected);
        if let (State::Landing, Some(clock)) = (expected.state, expected.clock) {
            assert_eq!(clock.kind, ClockKind::LandShort);
            landings += 1;
        }
        // Later on it would stand idle and raise the weapon.
        if expected.state == State::Standing {
            break;
        }
        fired = play(fired, holding(FOR_JUMPS), NOTHING, 1);
        plain = play(plain, holding(FOR_JUMPS), NOTHING, 1);
    }
    assert!(landings > 0);
    assert_eq!(fired.character(0).state, State::Standing);
}

#[test]
fn an_unknown_time_after_the_shot_counts_as_none() {
    for rows_after_shot in [-1, 0] {
        let weapon = OtherWeapon { rows_after_shot, ..AIMED };
        let world = play(somebody(State::Aiming, 40960), holding(weapon), PRESS, 1);
        let expected = [(State::Firing, 1), (State::ShotDone, 1)];
        assert_eq!(rows_until_standing(world, holding(weapon)), expected);
    }
}

#[test]
fn after_letting_go_of_the_rope_fire_shoots_it_again_whatever_the_weapon() {
    for weapon in [AIMED, CHARGED, FOR_JUMPS].map(Weapon::Described) {
        let mut world = in_the_air(State::RopeFall);
        let faller = world.character_mut(0);
        (faller.rope.attached_this_turn, faller.rope.shots_left) = (true, -1);
        let situation = Situation { weapon, ..holding(AIMED) };
        let world = play(world, situation, PRESS, 1);
        let faller = world.character(0);
        assert_eq!((faller.state, faller.rope.shot_flying), (State::RopeFall, true));
        assert_eq!(faller.power, Fixed::ZERO);
    }
}
