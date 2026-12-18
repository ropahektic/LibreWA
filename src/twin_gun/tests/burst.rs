//! Written from specs/10-weapons.md, "Block K": the burst guns.

use super::*;

fn burst_world(gun: &'static GunRecord, places: &[Vector], land: Land) -> World {
    let mut world = world_of(places, land);
    world.character_mut(0).shots_left = gun.shots_per_use;
    world
}

fn play_gun(world: World, gun: &'static GunRecord, controls: Controls, frames: usize) -> World {
    let mut orders = vec![Orders::default(); world.characters().count()];
    let situation = Situation {
        has_turn: true,
        weapon: Weapon::Burst(gun),
        weapons_enabled: true,
        ..Situation::default()
    };
    orders[0] = Orders { controls, situation };
    (0..frames).fold(world, |world, _| world.advance(&orders))
}

/// The frames, counted from the press, in which a shot goes out, and the first in which the use is over.
fn burst(gun: &'static GunRecord) -> (Vec<usize>, usize) {
    let mut world = burst_world(gun, &[pixels(500, 170)], flat_floor());
    world = play_gun(world, gun, FIRE, 1);
    let mut shots = Vec::new();
    for frame in 1.. {
        world = play_gun(world, gun, Controls::NONE, 1);
        if !world.line_shots.is_empty() {
            shots.push(frame);
        }
        if !world.character(0).weapon_in_use {
            return (shots, frame);
        }
    }
    unreachable!()
}

#[test]
fn the_three_guns_have_the_values_of_the_table() {
    let values =
        BURST_GUNS.map(|gun| (gun.shots_per_use, gun.jitter, gun.damage, gun.push, gun.hole));
    assert_eq!(values, [(6, 10, 5, 50, 5), (10, 15, 5, 100, 5), (20, 25, 5, 100, 5)]);
    let waits = BURST_GUNS.map(|gun| gun.wait_after_shot);
    assert_eq!(waits, [2, 2, 0]);
}

#[test]
fn the_rapid_gun_shoots_every_four_frames_from_the_frame_after_the_press() {
    let (shots, end) = burst(RAPID_GUN);
    let expected: Vec<usize> = (0..20).map(|shot| 1 + 4 * shot).collect();
    assert_eq!(shots, expected);
    // Recorded: the use ends 78 frames after the first shot.
    assert_eq!(end - shots[0], 78);
}

#[test]
fn the_uses_of_the_other_two_end_as_recorded() {
    let (shots, end) = burst(QUICK_GUN);
    assert_eq!((shots.len(), shots[0], end - shots[0]), (10, 1, 58));
    let (shots, end) = burst(SMALL_GUN);
    assert_eq!((shots.len(), shots[0], end - shots[0]), (6, 1, 154));
}

#[test]
fn the_shooter_stays_in_firing_between_the_shots_and_can_aim() {
    let gun = RAPID_GUN;
    let world = play_gun(burst_world(gun, &[pixels(500, 170)], flat_floor()), gun, FIRE, 1);
    let world = play_gun(world, gun, Controls::NONE, 1);
    let shooter = world.character(0);
    assert_eq!((shooter.state, shooter.shots_left), (State::Firing, 19));
    let aim = shooter.aim;
    let up = Controls { up: true, ..Controls::NONE };
    let world = play_gun(world, gun, up, 1);
    assert_eq!(world.character(0).aim.units(), aim.units() + 512);
}

#[test]
fn chance_turns_each_shot_by_up_to_the_jitter_in_360ths() {
    let random = Random::after(4321);
    let drawn = random.clone().draw(7);
    let expected = ((drawn % 65536) as i32 - 32768) * 25 / 360;
    let aim = RAPID_GUN.aim_of_shot(GroundAim::LEVEL, &mut random.clone(), 7);
    assert_eq!(aim.units(), 32768 + expected);
    // The twin gun draws too, and stays where it is aimed.
    assert_eq!(TWIN_GUN.aim_of_shot(GroundAim::LEVEL, &mut random.clone(), 7), GroundAim::LEVEL);
    // The ends: a draw of 0 is 32768 * 25 / 360 = 2275 down, rounded toward zero.
    assert_eq!(-32768 * 25 / 360, -2275);
}

#[test]
fn a_shot_takes_five_points_close_by_and_fewer_further_away() {
    let damage_at = |distance| RAPID_GUN.damage_at(distance);
    // d as for the twin gun; (32 - d) * 5 / 32.
    assert_eq!([0, 7, 8, 10, 14, 20, 30].map(damage_at), [5, 5, 4, 4, 3, 2, 0]);
}

/// What a shot to the right does to somebody this far from where it ends.
fn struck_by(gun: &GunRecord, x: i32, factor: i32) -> (Vector, i32) {
    let rules = Rules { damage_factor: factor, ..Rules::default() };
    let mut character = standing_at(pixels(500, 100) + vector(x, 0));
    strike(gun, &mut character, false, pixels(500, 100), RIGHT, &rules);
    (character.velocity, character.health)
}

#[test]
fn the_square_of_a_burst_shot_is_16_pixels_wide_even_with_doubled_damage() {
    // 50 * 65536 / 30 and 100 * 65536 / 30.
    assert_eq!(struck_by(SMALL_GUN, 0, 1), (vector(109226, 0), 95));
    assert_eq!(struck_by(QUICK_GUN, 0, 1), (vector(218453, 0), 95));
    // 15 pixels away: d = 11 gives 105 / 32.
    assert_eq!(struck_by(RAPID_GUN, 1048575, 1).1, 97);
    assert_eq!(struck_by(RAPID_GUN, 1048576, 1), (Vector::ZERO, 100));
    assert_eq!(struck_by(RAPID_GUN, 1048576, 2), (Vector::ZERO, 100));
    assert_eq!(struck_by(RAPID_GUN, 0, 2).1, 90);
}

#[test]
fn a_burst_shot_cuts_the_hole_of_a_blast_of_damage_5() {
    let gun = RAPID_GUN;
    let wall = ledge(|column, _| column >= 600);
    let mut world = burst_world(gun, &[pixels(500, 100)], wall);
    let shooter = world.character_mut(0);
    shooter.enter(State::Firing);
    (shooter.shot_weapon, shooter.wait_before_shot) = (Weapon::Burst(gun), 0);
    // A draw that leaves the aim level: the jitter is 0 for 32768 to 32782.
    world.random = (0..)
        .map(Random::after)
        .find(|random| {
            let drawn = random.clone().draw(world.frame) % 65536;
            (32768..32783).contains(&drawn)
        })
        .unwrap();
    world = play_gun(world, gun, Controls::NONE, 1);
    assert_eq!(world.line_shots, [Some(Impact { place: pixels(600, 100), met: Met::Land })]);
    // 07's hole for 5 has the radius 0 * 94 / 15 + 6: its last column is 605, as 613 is for the twin gun's
    // 24 around 590.
    let solid = [604, 605, 606].map(|column| world.land.is_solid(column, 100));
    assert_eq!(solid, [false, false, true]);
}
