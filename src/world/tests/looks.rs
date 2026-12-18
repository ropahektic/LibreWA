//! Written from specs/08-bodies-after-the-shot.md, "Random draws": what characters draw for what they
//! show and sound, in the frame.

use super::*;
use crate::looks::{Look, Looks, Outsider};

fn followed(character: Character) -> Character {
    let looks = Looks { wait: 50, ..Looks::standing(Look::Standing) };
    Character { looks: Some(looks), ..character }
}

#[test]
fn a_hard_crash_is_heard_once_in_12_frames() {
    let mut tumbler = followed(standing_at(500));
    tumbler.position = tumbler.position.offset_pixels(0, -2);
    (tumbler.state, tumbler.velocity) = (State::Tumbling, vector(0, 300000));
    let world = world_with(flat_floor(), tumbler);
    let after = world.clone().advance(&press(Controls::NONE));
    assert_eq!(draws(&world, &after), Some(1));
    // The wait was 12 at the crash, and the behaviour step has counted it down once.
    assert_eq!(after.character(0).looks.as_ref().unwrap().sound_wait, 11);

    // Nobody hears a slow one, nor anybody whose looks nobody follows.
    let mut slow = world.clone();
    slow.character_mut(0).velocity = vector(0, 150000);
    assert_eq!(draws(&slow, &slow.clone().advance(&press(Controls::NONE))), Some(0));
    let mut unfollowed = world.clone();
    unfollowed.character_mut(0).looks = None;
    assert_eq!(draws(&unfollowed, &unfollowed.clone().advance(&press(Controls::NONE))), Some(0));
}

#[test]
fn a_jumper_that_bumps_its_head_is_heard() {
    let mut jumper = followed(standing_at(500));
    (jumper.state, jumper.velocity) = (State::Jumping, vector(0, -300000));
    let ceiling = land_where(|_, row| row < 160);
    let world = world_with(ceiling, jumper);
    let after = world.clone().advance(&press(Controls::NONE));
    assert_eq!(draws(&world, &after), Some(1));
    assert_eq!(after.character(0).looks.as_ref().unwrap().look, Look::Other);
}

#[test]
fn a_character_that_stands_shows_its_standing_look_and_one_that_walks_shows_another() {
    let world = world_with(flat_floor(), followed(standing_at(500)));
    let standing = world.clone().advance(&press(Controls::NONE));
    let looks = standing.character(0).looks.clone().unwrap();
    assert_eq!((looks.look, looks.phase, looks.wait), (Look::Standing, 839, 49));
    let walking = world.advance(&press(Controls { right: true, ..Controls::NONE }));
    assert_eq!(walking.character(0).state, State::Walking);
    assert_eq!(walking.character(0).looks.as_ref().unwrap().look, Look::Other);
}

#[test]
fn characters_outside_the_play_idle_too() {
    let mut world = world_with(flat_floor(), standing_at(500));
    let looks = Looks { phase: 65536 - 100, ..Looks::standing(Look::Standing) };
    let outsider = Outsider { before: 1, state: State::Standing, health: 100, sick_dose: 0, looks };
    world.outsiders = vec![outsider];
    let after = world.clone().advance(&press(Controls::NONE));
    assert_eq!(draws(&world, &after), Some(2));
    // The loop has ended in the same step, so the idle look has already begun.
    let looks = &after.outsiders[0].looks;
    assert!(looks.wait >= 200 && looks.look != Look::Standing);
    assert_eq!(looks.queue, [Look::Standing]);
}
