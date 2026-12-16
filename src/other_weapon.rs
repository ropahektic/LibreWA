//! How a weapon without rules of its own is aimed and used. What its shot does is not known, so
//! nothing leaves it.
//!
//! Rules: specs/05-columns.md, "How an `other` weapon is aimed and used".

use crate::aim::GroundAim;
use crate::fixed::Fixed;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OtherWeapon {
    /// Where it can be aimed. If both are the same, the aim does not move.
    pub lowest_aim: GroundAim,
    pub highest_aim: GroundAim,
    /// Holding the fire key charges it. If not, it fires on the press.
    pub is_charged: bool,
    /// Power gained per frame of charging, or all the power of a press.
    pub power: Fixed,
    /// How many rows the character shows the state after the shot. Below 0 nobody knows, which counts
    /// as 0.
    pub rows_after_shot: i32,
    /// It can be used in a jump.
    pub works_in_jump: bool,
}

impl OtherWeapon {
    /// This aim, or the nearest one that the weapon allows.
    pub fn bring_into_range(&self, aim: GroundAim) -> GroundAim {
        aim.settled_within(self.lowest_aim, self.highest_aim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Character, ClockKind, Facing, State};
    use crate::controls::{Controls, Orders, Selection, Situation, Weapon};
    use crate::land::tests::flat_floor;
    use crate::rules::Rules;
    use crate::vector::Vector;
    use crate::world::World;

    const NOTHING: Controls = Controls::NONE;
    const PRESS: Controls = Controls { fire: true, ..NOTHING };
    const UP: Controls = Controls { up: true, ..NOTHING };
    const DOWN: Controls = Controls { down: true, ..NOTHING };

    /// The kinds A to D of the spec.
    const AIMED: OtherWeapon = OtherWeapon {
        lowest_aim: GroundAim::from_units(32768),
        highest_aim: GroundAim::from_units(55296),
        is_charged: false,
        power: Fixed::ZERO,
        rows_after_shot: 26,
        works_in_jump: false,
    };
    const LEVEL_ONLY: OtherWeapon = OtherWeapon {
        lowest_aim: GroundAim::from_units(40960),
        highest_aim: GroundAim::from_units(40960),
        ..AIMED
    };
    const CHARGED: OtherWeapon = OtherWeapon {
        is_charged: true,
        power: Fixed::from_units(873),
        rows_after_shot: 6,
        ..AIMED
    };
    const FOR_JUMPS: OtherWeapon = OtherWeapon {
        power: Fixed::from_units(3276),
        rows_after_shot: 6,
        works_in_jump: true,
        ..AIMED
    };

    fn holding(weapon: OtherWeapon) -> Situation {
        Situation {
            has_turn: true,
            weapon: Weapon::Described(weapon),
            weapon_raised_when_idle: true,
            weapons_enabled: true,
            ..Situation::default()
        }
    }

    fn somebody(state: State, aim: i32) -> World {
        let place = Vector::ZERO.offset_pixels(500, 170);
        let mut character = Character::standing_at(place, Facing::Right);
        (character.state, character.aim) = (state, GroundAim::from_units(aim));
        World::new(Rules::default(), flat_floor(), vec![character])
    }

    fn play(world: World, situation: Situation, controls: Controls, frames: usize) -> World {
        (0..frames).fold(world, |world, _| world.advance(&[Orders { controls, situation }]))
    }

    /// State and aim after so many frames.
    fn aim_after(world: World, weapon: OtherWeapon, controls: Controls, frames: usize) -> i32 {
        let world = play(world, holding(weapon), controls, frames);
        assert_eq!(world.character(0).state, State::Aiming);
        world.character(0).aim.units()
    }

    /// The states that the character goes through, each with the number of rows that show it, until
    /// it stands.
    fn rows_until_standing(mut world: World, situation: Situation) -> Vec<(State, usize)> {
        let mut rows: Vec<(State, usize)> = Vec::new();
        while world.character(0).state != State::Standing {
            let state = world.character(0).state;
            match rows.last_mut() {
                Some((last, count)) if *last == state => *count += 1,
                _ => rows.push((state, 1)),
            }
            assert_eq!(world.projectiles().count(), 0);
            world = play(world, situation, NOTHING, 1);
        }
        rows
    }

    #[test]
    fn the_aim_of_another_weapon_stays_in_its_range() {
        let standing = |aim| somebody(State::Standing, aim);
        assert_eq!(aim_after(standing(40000), AIMED, UP, 1), 39936 + 512);
        assert_eq!(aim_after(standing(65536), AIMED, DOWN, 1), 55296 - 512);
        assert_eq!(aim_after(standing(40960), AIMED, UP, 60), 55296);
        assert_eq!(aim_after(standing(40960), AIMED, DOWN, 60), 32768);
        // The idle time makes it aim as well.
        assert_eq!(aim_after(standing(65536), AIMED, NOTHING, 25), 55296);
    }

    #[test]
    fn an_aim_that_does_not_move_is_taken_on_entering_aiming() {
        for aim in [32768, 38400, 65536] {
            let standing = somebody(State::Standing, aim);
            assert_eq!(aim_after(standing.clone(), LEVEL_ONLY, UP, 30), 40960);
            assert_eq!(aim_after(standing, LEVEL_ONLY, DOWN, 1), 40960);
        }
    }

    #[test]
    fn selecting_another_weapon_brings_the_aim_into_its_range() {
        let aim_after = |state, aim, weapon| {
            let weapon = Weapon::Described(weapon);
            let selection = Some(Selection { weapon, raised_when_idle: true, aim: None });
            let situation = Situation { selection, ..holding(AIMED) };
            play(somebody(state, aim), situation, NOTHING, 1).character(0).aim.units()
        };
        for state in [State::Standing, State::StandingAfterTurn, State::Aiming] {
            assert_eq!(aim_after(state, 57344, AIMED), 55296);
            assert_eq!(aim_after(state, 32768, LEVEL_ONLY), 40960);
        }
        // Whoever does something else does not aim yet.
        assert_eq!(aim_after(State::Walking, 57344, AIMED), 57344);
    }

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
}
