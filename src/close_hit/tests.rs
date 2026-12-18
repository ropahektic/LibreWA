//! Written from specs/10-weapons.md, "Block H".

use super::*;
use crate::aim::GroundAim;
use crate::character::Facing;
use crate::controls::{Controls, Orders, Situation, Weapon};
use crate::land::tests::flat_floor;
use crate::picture::{Cut, Picture};
use crate::world::World;

const FIRE: Controls = Controls { fire: true, ..Controls::NONE };

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

/// Character 0 faces right at column 500 of a level floor, the others stand at these columns.
fn world_with(others: &[i32]) -> World {
    let character = |column| Character::standing_at(pixels(column, 170), Facing::Right);
    let mut characters = vec![character(500)];
    characters.extend(others.iter().map(|&column| character(column)));
    World::new(Rules::default(), flat_floor(), characters)
}

fn play(world: World, weapon: Weapon, controls: Controls, frames: usize) -> World {
    let mut orders = vec![Orders::default(); world.characters().count()];
    let situation =
        Situation { has_turn: true, weapon, weapons_enabled: true, ..Situation::default() };
    orders[0] = Orders { controls, situation };
    (0..frames).fold(world, |world, _| world.advance(&orders))
}

/// After the press in frame E and so many frames more.
fn after_press(world: World, weapon: Weapon, frames: usize) -> World {
    play(play(world, weapon, FIRE, 1), weapon, Controls::NONE, frames)
}

/// How many frames after the press the use is over: the first frame at whose end the weapon is no longer in
/// use.
fn frames_of_use(world: World, weapon: Weapon) -> usize {
    let mut world = play(world, weapon, FIRE, 1);
    (1..400)
        .find(|_| {
            world = play(world.clone(), weapon, Controls::NONE, 1);
            !world.character(0).weapon_in_use
        })
        .expect("the use ends")
}

#[test]
fn the_box_is_open_at_its_edges() {
    let hit = CloseHit::new(pixels(100, 100), 26, 30, Damage::Points(30), Vector::ZERO);
    let reached = |x, y| hit.reaches(pixels(100, 100) + vector(x, y));
    assert!(reached(26 * 65536 - 1, 30 * 65536 - 1) && reached(-26 * 65536 + 1, 0));
    assert!(!reached(26 * 65536, 0) && !reached(0, -30 * 65536));
}

#[test]
fn the_swing_hits_in_the_frame_after_the_press_along_the_aim() {
    // 20 pixels ahead: inside the box from 0 to 52 pixels ahead.
    let world = after_press(world_with(&[520]), Weapon::Swing, 0);
    assert_eq!(world.character(1).health, 100);
    let world = play(world, Weapon::Swing, Controls::NONE, 1);
    let struck = world.character(1);
    // Level: sin is 1.0 and cos 0, and 65536 * 125 / 10 is 819200.
    assert_eq!((struck.health, struck.velocity), (70, vector(819200, 0)));
    assert_eq!((struck.state, world.hit_close.clone()), (State::Tumbling, vec![1]));
    assert_eq!(world.character(0).health, 100);
}

#[test]
fn the_swing_pushes_up_as_far_as_it_is_aimed_and_aims_no_higher_than_55296() {
    let mut world = world_with(&[520]);
    world.character_mut(0).aim = GroundAim::from_units(60000);
    let world = play(world, Weapon::Swing, Controls { up: true, ..Controls::NONE }, 1);
    assert_eq!(world.character(0).aim.units(), 55296);
    let hit = CloseHit::swing(world.character(0));
    // Half of 55296 is 27648, and its sine and cosine give the push.
    let direction = Angle::from_units(27648);
    let expected = vector(direction.sin().units() * 125 / 10, direction.cos().units() * 125 / 10);
    assert_eq!(hit.push, expected);
    assert!(hit.push.y < Fixed::ZERO);
}

#[test]
fn the_swing_is_over_27_frames_after_its_hit() {
    // The hit is in frame E + 1.
    assert_eq!(frames_of_use(world_with(&[]), Weapon::Swing), 28);
}

#[test]
fn whoever_hits_whoever_moves_and_whoever_thrusts_are_not_hit() {
    let mut world = world_with(&[520, 530, 540]);
    world.character_mut(2).velocity = vector(1, 0);
    world.character_mut(2).state = State::Falling;
    world.character_mut(3).state = State::Thrusting;
    let hit = CloseHit::swing(world.character(0));
    let mut characters: Vec<Character> = world.characters().cloned().collect();
    let rules = Rules::default();
    let results = characters.iter_mut().map(|character| hit.strike(character, &rules));
    // The hitter is left out by the world, not by the box.
    let results: Vec<Option<i32>> = results.collect();
    assert_eq!(&results[1..], [Some(30), None, None]);
}

#[test]
fn everybody_in_the_box_is_hit_in_the_same_frame() {
    let world = after_press(world_with(&[505, 540, 560]), Weapon::Swing, 1);
    let healths: Vec<i32> = world.characters().map(|character| character.health).collect();
    // 560 is 60 pixels ahead, out of the box.
    assert_eq!(healths, [100, 70, 70, 100]);
    assert_eq!(world.hit_close, [1, 2]);
}

#[test]
fn the_uppercut_leaves_the_ground_19_frames_after_the_press_and_hits_from_the_next_one_on() {
    let world = after_press(world_with(&[506]), Weapon::Uppercut, 18);
    assert_eq!(world.character(0).state, State::Firing);
    let world = play(world, Weapon::Uppercut, Controls::NONE, 1);
    let jumper = world.character(0);
    assert_eq!((jumper.state, jumper.velocity), (State::Uppercut, vector(0, -393216)));
    assert_eq!(world.character(1).health, 100);
    let world = play(world, Weapon::Uppercut, Controls::NONE, 1);
    let struck = world.character(1);
    assert_eq!(struck.health, 70);
    // 30 degrees ahead of straight up, 7.5 pixels a frame.
    let angle = Angle::from_units(5461);
    let expected = vector(angle.sin().units() * 75 / 10, -(angle.cos().units() * 75 / 10));
    assert_eq!(struck.velocity, expected);
}

#[test]
fn whom_the_uppercut_has_sent_off_it_does_not_hit_again() {
    let world = after_press(world_with(&[506]), Weapon::Uppercut, 25);
    assert_eq!(world.character(1).health, 70);
}

#[test]
fn on_flat_ground_the_uppercut_is_over_70_frames_after_it_leaves_the_ground() {
    assert_eq!(frames_of_use(world_with(&[]), Weapon::Uppercut), 19 + 70);
}

#[test]
fn the_uppercut_cuts_the_land_in_its_column_where_it_will_be_next() {
    let mut riser = Character::standing_at(vector(500 * 65536 + 32768, 10763632), Facing::Right);
    riser.velocity = vector(0, -377488);
    // 164.24 and -5.76 pixels make 158.48.
    assert_eq!(uppercut_cut_place(&riser), pixels(500, 158));

    // A shape 41 pixels high round that place reaches up to row 138.
    let mut world = world_with(&[]);
    world.rules.cut_pictures = vec![(Cut::Uppercut, Picture::new(1, vec![true; 41]))];
    world.land.fill(500, 140);
    world.land.fill(501, 140);
    let world = after_press(world, Weapon::Uppercut, 19);
    assert!(world.land.is_solid(500, 140));
    let world = play(world, Weapon::Uppercut, Controls::NONE, 1);
    assert!(!world.land.is_solid(500, 140) && world.land.is_solid(501, 140));
}

#[test]
fn the_chop_hits_51_frames_after_the_press_and_takes_the_smaller_half() {
    let mut world = world_with(&[515, 520]);
    world.character_mut(1).health = 85;
    world.character_mut(2).health = 1;
    let world = after_press(world, Weapon::Chop, 50);
    assert_eq!(world.character(1).health, 85);
    let world = play(world, Weapon::Chop, Controls::NONE, 1);
    assert_eq!([world.character(1).health, world.character(2).health], [43, 0]);
    assert_eq!(world.character(1).velocity, vector(0, 655360));
    assert_eq!(world.character(0).state, State::Chopping);
}

#[test]
fn the_chopper_fires_in_the_frame_of_the_press_and_chops_until_it_stands() {
    let state_after =
        |frames| after_press(world_with(&[]), Weapon::Chop, frames).character(0).state;
    assert_eq!(state_after(0), State::Firing);
    assert_eq!([state_after(1), state_after(93)], [State::Chopping; 2]);
    assert_eq!(state_after(94), State::Standing);
}

#[test]
fn the_swing_and_the_uppercut_make_a_landing_hurt_and_the_chop_does_not() {
    let fall_hurt_of_struck = |weapon, frames| {
        let world = after_press(world_with(&[506]), weapon, frames);
        let struck = world.character(1);
        assert!(struck.health < 100, "{weapon:?} has hit");
        struck.fall_hurt
    };
    let fall_damage = Rules::default().fall_damage;
    assert_eq!(fall_hurt_of_struck(Weapon::Swing, 1), fall_damage);
    assert_eq!(fall_hurt_of_struck(Weapon::Uppercut, 20), fall_damage);
    assert_eq!(fall_hurt_of_struck(Weapon::Chop, 51), 0);
}

#[test]
fn half_of_an_even_health_is_lost() {
    let mut world = world_with(&[515]);
    world.character_mut(1).health = 100;
    let world = after_press(world, Weapon::Chop, 51);
    assert_eq!(world.character(1).health, 50);
}

#[test]
fn the_chop_is_over_94_frames_after_the_press() {
    assert_eq!(frames_of_use(world_with(&[]), Weapon::Chop), 94);
}
