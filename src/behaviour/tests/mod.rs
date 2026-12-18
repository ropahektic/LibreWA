use super::*;
use crate::angle::Angle;
use crate::character::Facing;
use crate::controls::{Controls, Selection};
use crate::land::tests::{flat_floor, land_where};
use crate::rope::chain::Chain;
use crate::rope::shot::Shot;
use crate::vector::Vector;
use crate::world::World;

mod aiming;
mod rope;
mod turn_end;

fn with_rope(controls: Controls) -> Orders {
    let situation = Situation {
        has_turn: true,
        weapon: Weapon::Rope,
        weapons_enabled: true,
        ..Situation::default()
    };
    Orders { controls, situation }
}

fn standing_in_row_170() -> Character {
    Character::standing_at(Vector::ZERO.offset_pixels(500, 170), Facing::Right)
}

#[test]
fn the_blown_look_where_they_fly_and_stand_once_they_stop() {
    let (land, rules) = (flat_floor(), Rules::default());
    let scene = Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules };
    for state in [State::Blown, State::Skimmed] {
        let after = |facing, speed| {
            let mut character = standing_in_row_170();
            (character.state, character.facing) = (state, facing);
            character.velocity.x = Fixed::from_units(speed);
            act(&mut character, &Orders::default(), &[], &scene);
            (character.state, character.facing)
        };
        assert_eq!(after(Facing::Right, -26214), (state, Facing::Right));
        assert_eq!(after(Facing::Right, -26215), (state, Facing::Left));
        assert_eq!(after(Facing::Left, 26214), (state, Facing::Left));
        assert_eq!(after(Facing::Left, 26215), (state, Facing::Right));
        assert_eq!(after(Facing::Left, 0), (State::Standing, Facing::Left));
    }
}

#[test]
fn a_hard_landing_is_forgotten_two_thirds_of_the_way_up() {
    let mut character = standing_in_row_170();
    character.get_up_from_hard_landing();
    let mut world = World::new(Rules::default(), flat_floor(), vec![character]);
    for step in 1..=67 {
        world = world.advance(&[Orders::default()]);
        let character = world.character(0);
        assert_eq!(character.state, State::GettingUp);
        assert_eq!(character.clock.unwrap().elapsed.units(), 668 * step);
        // 66 steps make 44088, and 67 make 44756.
        assert_eq!(character.hard_landing, step <= 66, "{step}");
    }
}

/// Looks straight up, one frame after the last key.
fn aiming_up() -> Character {
    let mut character = standing_in_row_170();
    character.state = State::Aiming;
    character.idle_frames = 1;
    character.aim = GroundAim::STRAIGHT_UP;
    character
}
