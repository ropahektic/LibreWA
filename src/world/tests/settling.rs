//! How the world comes to rest, and what it notes for the turn.

use super::*;

#[test]
fn the_world_settles_12_frames_after_the_last_action() {
    let wait = |mut world: World| {
        let mut quiet_frames = 0;
        while !world.is_settled() {
            let was_active = world.character(0).is_active() || world.projectiles().next().is_some();
            quiet_frames = if was_active { 1 } else { quiet_frames + 1 };
            world = world.advance(&press(Controls::default()));
        }
        quiet_frames
    };
    let fresh = world_with(flat_floor(), standing_at(100));
    assert!(fresh.is_settled());
    let walking = fresh.clone().advance(&press(Controls { right: true, ..Controls::default() }));
    assert!(walking.is_settled(), "a walk is nothing to wait for");
    let jump = fresh.advance(&press(Controls { jumps: 1, ..Controls::default() }));
    assert_eq!(jump.unrest, 12);
    assert_eq!(wait(jump), 12);
}

/// The count after so many frames, with the only character jumping in the last of them or not.
fn unrest_after(mut world: World, frames: i32, jumps_at_last: bool) -> i32 {
    for frame in 1..=frames {
        let jumps = (jumps_at_last && frame == frames).into();
        world = world.advance(&press(Controls { jumps, ..Controls::default() }));
    }
    world.unrest
}

#[test]
fn whatever_happens_cuts_a_long_settling_short() {
    let mut world = world_with(flat_floor(), standing_at(100));
    world.settle_in(100);
    assert_eq!(unrest_after(world.clone(), 99, false), 1);
    assert_eq!(unrest_after(world.clone(), 100, false), 0);
    assert_eq!(unrest_after(world, 10, true), 12);
}

#[test]
fn nothing_shortens_a_hold_until_its_last_12_frames() {
    let mut world = world_with(flat_floor(), standing_at(100));
    world.hold_for(100);
    assert!(!world.is_settled());
    assert_eq!(unrest_after(world.clone(), 99, false), -1);
    assert_eq!(unrest_after(world.clone(), 100, false), 0);
    assert_eq!(unrest_after(world.clone(), 87, true), -13);
    assert_eq!(unrest_after(world, 88, true), 12);
}

#[test]
fn single_losses_are_noted_one_by_one_in_the_order_in_which_they_happen() {
    let mut world =
        World::new(Rules::default(), flat_floor(), vec![standing_at(500), standing_at(540)]);
    world.character_mut(1).health = 60;
    let blast = Blast::of_launcher(world.character(1).position);
    world.set_off(blast);
    let after_first = [0, 1].map(|number| world.character(number).health);
    world.set_off(blast);
    let after_both = [0, 1].map(|number| world.character(number).health);
    let loss = |number, points| Loss { number, points };
    assert_eq!(
        world.losses,
        [
            loss(0, 100 - after_first[0]),
            loss(1, 60 - after_first[1]),
            loss(0, after_first[0] - after_both[0]),
            // No more than is left.
            loss(1, 10),
        ]
    );
    assert!(world.advance(&[Orders::default(); 2]).losses.is_empty());
}
