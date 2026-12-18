//! The rope in a character's own step.

use super::*;

#[test]
fn a_busy_character_neither_aims_nor_fires_the_rope() {
    let mut character = standing_in_row_170();
    let (land, rules) = (flat_floor(), Rules::default());
    let scene = Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules };
    let mut orders = with_rope(Controls { up: true, fire: true, ..Controls::default() });
    character.weapon_in_use = true;
    crate::controls::obey(&mut character, &mut orders, &rules);
    follow_direction_keys(&mut character, &orders, &[], &scene);
    assert_eq!((character.state, character.rope.shot_flying), (State::Standing, false));
}

#[test]
fn a_standing_character_ignores_all_directions_while_its_shot_flies() {
    let mut character = standing_in_row_170();
    character.rope.shot_flying = true;
    let before = character.clone();
    let (land, rules) = (flat_floor(), Rules::default());
    let scene = Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules };
    let held = Controls { up: true, right: true, ..Controls::default() };
    for controls in [held, Controls { right: false, ..held }] {
        follow_direction_keys(&mut character, &with_rope(controls), &[], &scene);
        assert_eq!(character, before);
    }
}

#[test]
fn a_character_shoots_swings_lets_go_and_shoots_again() {
    let land = land_where(|_, row| row >= 177 || row <= 100);
    let mut character = standing_in_row_170();
    character.aim = GroundAim::STRAIGHT_UP;
    let mut world = World::new(Rules::default(), land, vec![character]);
    let mut play = |controls: Controls, frames: usize| {
        for _ in 0..frames {
            world = world.clone().advance(&[with_rope(controls)]);
        }
        world.character(0).clone()
    };
    let nothing = Controls::default();
    let fire = Controls { fire: true, ..nothing };
    let up = Controls { up: true, ..nothing };
    let right = Controls { right: true, ..nothing };
    let let_go_and_fire = Controls { jumps: 1, ..fire };

    // The ceiling is 70 pixels away: the fourth frame of the shot gets there.
    assert_eq!(play(fire, 1).state, State::RopeShot);
    assert_eq!(play(nothing, 2).state, State::RopeShot);
    assert_eq!(play(nothing, 1).state, State::Rope);
    let reeled_in = play(up, 5);
    assert_eq!(reeled_in.rope.chain.as_ref().unwrap().length, Fixed::from_pixels(50));
    let swinging = play(right, 10);
    assert!(swinging.position.x > reeled_in.position.x);

    let falling = play(let_go_and_fire, 1);
    assert_eq!((falling.state, &falling.rope.chain), (State::RopeFall, &None));
    assert!(falling.rope.shot_flying);
    assert!(falling.velocity.x > Fixed::ZERO);
    let caught = play(nothing, 3);
    assert_eq!(caught.state, State::Rope);
    assert!(caught.rope.chain.unwrap().anchor.x > Fixed::from_pixels(500));
}

/// State, idle count and weapon use one frame after `character` gets `controls`, under a
/// ceiling whose lowest row is `ceiling`.
fn after_a_frame(character: Character, controls: Controls, ceiling: i32) -> (State, i32, bool) {
    let land = land_where(move |_, row| row >= 177 || row <= ceiling);
    let world = World::new(Rules::default(), land, vec![character]);
    let after = world.advance(&[with_rope(controls)]).character(0).clone();
    (after.state, after.idle_frames, after.weapon_in_use)
}

/// Waits for a shot that is `pixels` long and goes straight up.
fn waiting_for_shot(pixels: i32) -> Character {
    let mut character = aiming_up();
    character.enter(State::RopeShot);
    character.idle_frames = 0;
    character.rope.shot = Shot::start(Angle::HALF_TURN, Fixed::from_pixels(462));
    character.rope.shot.length = Fixed::from_pixels(pixels);
    character.rope.shot_flying = true;
    character
}

#[test]
fn a_character_is_busy_from_the_shot_until_the_rope_holds() {
    let nothing = Controls::default();
    let fire = Controls { fire: true, ..nothing };
    assert_eq!(after_a_frame(aiming_up(), fire, 120), (State::RopeShot, 0, true));
    assert_eq!(after_a_frame(waiting_for_shot(40), nothing, 120), (State::Rope, 1, false));
    assert_eq!(after_a_frame(aiming_up(), fire, 155), (State::Rope, 1, false));
}

#[test]
fn a_select_in_a_rope_shot_counts_as_idle_only_once_the_rope_holds() {
    let after_select = |shot_length| {
        let mut orders = with_rope(Controls::default());
        let selection = Selection { weapon: Weapon::Rope, raised_when_idle: true, aim: None };
        orders.situation.selection = Some(selection);
        let land = land_where(|_, row| row >= 177 || row <= 120);
        let shooter = waiting_for_shot(shot_length);
        let world = World::new(Rules::default(), land, vec![shooter]).advance(&[orders]);
        (world.character(0).state, world.character(0).idle_frames)
    };
    // The ceiling is 50 pixels above, and a shot grows by 20 a frame.
    assert_eq!(after_select(0), (State::RopeShot, 0));
    assert_eq!(after_select(40), (State::Rope, 1));
}

#[test]
fn a_rope_that_sticks_in_the_water_does_not_save_anybody() {
    let mut character = waiting_for_shot(40);
    character.in_water = true;
    let land = land_where(|_, row| row <= 120);
    let scene = Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &Rules::default() };
    assert_eq!(act(&mut character, &with_rope(Controls::default()), &[], &scene), None);
    assert_eq!((character.state, character.health), (State::Drowning, 0));
    assert_eq!((character.rope.chain, character.fall_hurt), (None, 50));
    assert!(character.rope.attached_this_turn);
}

#[test]
fn a_miss_frees_a_waiting_character_only_as_it_stops_waiting() {
    let after = after_a_frame(waiting_for_shot(450), Controls::default(), -1);
    assert_eq!(after, (State::Aiming, 0, false));
    // One that does not wait is free at once.
    let mut stander = waiting_for_shot(450);
    stander.state = State::Standing;
    let after = after_a_frame(stander, Controls::default(), -1);
    assert_eq!(after, (State::Standing, 1, false));
}

#[test]
fn taking_off_with_a_shot_in_the_air_is_a_weapon_use() {
    let mut jumper = standing_in_row_170();
    take_off(&mut jumper);
    assert!(!jumper.weapon_in_use);
    jumper.rope.shot_flying = true;
    take_off(&mut jumper);
    assert!(jumper.weapon_in_use);
    jumper.end_shot();
    assert!(!jumper.weapon_in_use);
}
