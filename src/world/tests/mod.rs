use super::*;
use crate::angle::Angle;
use crate::bodies::Standing;
use crate::character::{Clock, ClockKind, Facing};
use crate::controls::{Controls, Situation, Weapon};
use crate::fixed::Fixed;
use crate::grave::Grave;
use crate::land::tests::{flat_floor, land_where};
use crate::projectile::tests::launch;
use crate::vector::Vector;

mod boxes;
mod death;
mod diggers;
mod fire;
mod frame;
mod laid;
mod looks;
mod settling;
mod thrown;
mod walkers;
mod water;

fn world_with(land: Land, character: Character) -> World {
    World::new(Rules::default(), land, vec![character])
}

fn standing_at(column: i32) -> Character {
    Character::standing_at(Vector::ZERO.offset_pixels(column, 170), Facing::Right)
}

fn press(controls: Controls) -> [Orders; 1] {
    [Orders { controls, situation: Situation::default() }]
}

/// How many frames the character shows `state`, starting with the next one.
fn frames_in(state: State, mut world: World) -> (usize, World) {
    let mut frames = 0;
    while world.character(0).state == state {
        world = world.advance(&press(Controls::default()));
        frames += 1;
    }
    (frames, world)
}

/// How many random numbers were drawn in one frame.
fn draws(before: &World, after: &World) -> Option<usize> {
    let mut random = before.random;
    (0..300).find(|_| {
        let is_there = random == after.random;
        random.draw(before.frame);
        is_there
    })
}

fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}
