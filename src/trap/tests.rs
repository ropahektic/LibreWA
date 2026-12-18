use super::*;
use crate::land::tests::{flat_floor, land_where};
use crate::land::Land;

fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

/// Rests on the floor of [`flat_floor`], whose first row is 177, from this frame on.
fn resting(frame: i32) -> Trap {
    let trap = Trap::dropped(pixels(500, 174), Vector::ZERO, frame);
    Trap { resting: true, ..trap }
}

fn armed(frame: i32) -> Trap {
    Trap { arming: Arming::Done, has_grip: true, ..resting(frame) }
}

/// One frame of its flight.
fn flown(mut trap: Trap, land: &Land, rules: &Rules) -> Trap {
    trap.fly(&[], &Scene { frame: 1, land, rules, kegs: &[], boxes: &[] });
    trap
}

/// Lets it act from `frame` on with characters at these places, and returns how many frames it takes until
/// something holds.
fn frames_until(
    trap: &mut Trap,
    frame: i32,
    characters: &[Vector],
    holds: impl Fn(&Trap, LaidFate) -> bool,
) -> i32 {
    let mut random = Random::after(5);
    for frames in 1..2000 {
        let fate = trap.act(characters, &Rules::default(), &mut random, frame + frames - 1);
        if holds(trap, fate) {
            return frames;
        }
    }
    panic!("this never happens: {trap:?}");
}

#[test]
fn a_dropped_trap_is_armed_after_four_seconds() {
    let mut trap = resting(0);
    assert!(!trap.has_grip);
    // 4000 milliseconds are 200 frames.
    assert_eq!(frames_until(&mut trap, 1, &[pixels(500, 170)], |trap, _| trap.is_armed()), 200);
    assert!(trap.has_grip);
}

#[test]
fn map_traps_may_be_armed_at_once_or_when_they_rest() {
    let fuse = TrapFuse::Lasts(1000);
    assert!(Trap::new(pixels(500, 174), 0, fuse, 0).is_armed());
    let mut waiting = Trap::new(pixels(500, 174), -1, fuse, 0);
    waiting.velocity = vector(0, 1000);
    let act = |trap: &mut Trap| trap.act(&[], &Rules::default(), &mut Random::default(), 1);
    act(&mut waiting);
    assert!(!waiting.is_armed());
    (waiting.velocity, waiting.resting) = (Vector::ZERO, true);
    act(&mut waiting);
    assert!(waiting.is_armed());
}

#[test]
fn the_phase_begins_with_the_frame() {
    assert_eq!(
        [0, 1, 7, 9, 10, 23].map(|frame| phase_of(frame).units()),
        [0, 6554, 45878, 58986, 0, 19662]
    );
}

#[test]
fn a_fast_trap_looks_round_more_often() {
    let step = |x, y| phase_step(vector(x, y)).units();
    assert_eq!(step(0, 0), 6554);
    // (163840 - 65536) * 4 is 393216, and 65536 / 393216 is 10922.
    assert_eq!(step(0, -65536), 10923);
    assert_eq!(step(-30000, 35536), 10923);
    assert_eq!(step(0, 147456), 65537);
    assert_eq!(step(0, 147457), 65536);
    assert_eq!(step(600000, 0), 65536);
}

#[test]
fn the_phase_of_a_resting_trap_is_drawn_the_shorter_way_round() {
    let drawn =
        |phase, target| drawn_toward(Fixed::from_units(phase), Fixed::from_units(target)).units();
    assert_eq!(drawn(0, 32000), 1311);
    assert_eq!(drawn(10000, 11311), 11311);
    assert_eq!(drawn(10000, 8000), 8689);
    assert_eq!(drawn(65000, 500), 500);
    assert_eq!(drawn(65000, 2000), 65000 + 1311 - 65536);
    assert_eq!(drawn(500, 64000), 500 - 1311 + 65536);
}

#[test]
fn a_resting_trap_looks_round_once_in_ten_frames() {
    let mut trap = armed(3);
    let looks: Vec<i32> = (4..44).filter(|&frame| trap.run_phase(frame)).collect();
    assert_eq!(looks, [10, 20, 30, 40]);
}

#[test]
fn it_notices_whoever_is_within_48_pixels_across_and_down_together() {
    let triggers = |column, row| {
        let mut trap = armed(0);
        let act = |trap: &mut Trap, frame| {
            trap.act(&[pixels(column, row)], &Rules::default(), &mut Random::default(), frame)
        };
        (1..=10).for_each(|frame| assert_eq!(act(&mut trap, frame), LaidFate::Stays));
        trap.is_triggered
    };
    assert!(triggers(544, 170) && !triggers(545, 170));
    assert!(triggers(456, 170) && !triggers(455, 170));
    assert!(triggers(500, 126) && !triggers(500, 125));
}

#[test]
fn an_unarmed_or_a_sinking_trap_notices_nobody() {
    let near = [pixels(500, 170)];
    let mut unarmed = resting(0);
    let mut sinking = Trap { in_water: true, ..armed(0) };
    for frame in 1..=20 {
        for trap in [&mut unarmed, &mut sinking] {
            trap.act(&near, &Rules::default(), &mut Random::default(), frame);
            assert!(!trap.is_triggered);
        }
    }
}

#[test]
fn three_seconds_later_it_goes_off_16_pixels_below_itself() {
    let mut trap = armed(0);
    let near = [pixels(500, 170)];
    assert_eq!(frames_until(&mut trap, 1, &near, |trap, _| trap.is_triggered), 10);
    let mut blast = None;
    // From then on nobody has to be near. 3000 milliseconds are 150 frames.
    for frames in 1..=150 {
        assert_eq!(blast, None, "after {frames} frames");
        let fate = trap.act(&[], &Rules::default(), &mut Random::default(), 10 + frames);
        if let LaidFate::GoesOff(found) = fate {
            blast = Some((found.center, found.damage, found.strength));
        }
    }
    assert_eq!(blast, Some((pixels(500, 190), 50, 100)));
}

#[test]
fn a_fuse_left_to_chance_is_drawn_when_somebody_comes_near() {
    let mut trap = Trap { fuse: TrapFuse::Random, ..armed(0) };
    let near = [pixels(500, 170)];
    frames_until(&mut trap, 1, &near, |trap, _| trap.is_triggered);
    let time = Random::after(5).draw(10) % 3000;
    assert_eq!(trap.fuse, TrapFuse::Lasts(time as i32));
}

#[test]
fn without_grip_a_floor_stops_it_and_with_grip_it_rolls_on() {
    let rolled = |has_grip| {
        let trap = Trap { has_grip, velocity: vector(100000, 100000), ..resting(0) };
        flown(Trap { resting: false, ..trap }, &flat_floor(), &Rules::default()).velocity
    };
    // Gravity makes 115728 of the speed down, and 39321 / 65536 of that comes back.
    assert_eq!(rolled(false), vector(0, -69435));
    assert_eq!(rolled(true), vector(95999, -69435));
}

#[test]
fn only_with_grip_it_goes_on_over_an_edge_of_one_pixel() {
    // Its foot is in row 102 and reaches 3 pixels to the side, and the edge is a single row high.
    let edge = land_where(|column, row| column >= 504 && row == 102);
    let rules = Rules { gravity: Fixed::ZERO, ..Rules::default() };
    let hit = |has_grip| {
        let trap = Trap::dropped(pixels(500, 100), vector(80000, 0), 0);
        flown(Trap { has_grip, ..trap }, &edge, &rules)
    };
    let stepped = hit(true);
    // 80000 * 58981 / 65536 is 71998.2.
    assert_eq!((stepped.velocity.x.units(), stepped.position.y.pixel()), (71998, 99));
    assert_eq!(hit(false).velocity.x.units(), -47999);
}

#[test]
fn every_trap_has_a_water_damping_of_its_own() {
    // 670 pixels are 43909120, of which 256 make 171520. That is 40448 modulo 65536, and a twentieth 2022.
    assert_eq!(Trap::dropped(pixels(500, 170), Vector::ZERO, 0).water_damping.units(), 54450);
    // -1 / 256 is -1 rounded down, which is 65535 modulo 65536.
    assert_eq!(damping_from(vector(-1, 0)).units(), 52428 + 3276);
}

#[test]
fn it_sinks_and_is_gone_at_the_kill_line() {
    let rules = Rules { water_row: 100, kill_row: 110, ..Rules::default() };
    let trap = Trap::dropped(pixels(500, 105), vector(0, 0), 0);
    let mut sinking = flown(trap, &Land::empty(1000, 400), &rules);
    assert!(sinking.in_water);
    assert_eq!(sinking.velocity, vector(0, 19660));
    sinking.position = pixels(500, 110);
    let fate = sinking.act(&[], &rules, &mut Random::default(), 1);
    assert_eq!(fate, LaidFate::Sinks);
}

#[test]
fn a_push_gives_a_dropped_trap_its_grip_before_it_is_armed() {
    let mut trap = resting(0);
    trap.take_push(Vector::ZERO);
    assert!(trap.resting && !trap.has_grip);
    trap.take_push(vector(50000, -50000));
    assert!(!trap.resting && trap.has_grip && !trap.is_armed());
    assert_eq!(trap.velocity, vector(50000, -50000));
    // One that waits for its rest has no delay that this could end.
    let mut other = Trap { arming: Arming::AtRest, ..resting(0) };
    other.take_push(vector(50000, 0));
    assert!(!other.has_grip);
}

#[test]
fn a_map_trap_lies_straight_below_its_place() {
    let settings = MapTrapSettings { arm_delay: 0, fuse: TrapFuse::Lasts(2000) };
    let (land, rules) = (flat_floor(), Rules { kill_row: 390, ..Rules::default() });
    let scene = Scene { frame: 0, land: &land, rules: &rules, kegs: &[], boxes: &[] };
    let trap = Trap::on_map(pixels(300, 20), settings, &scene, &[]).unwrap();
    // Two rows of its outline are below its own, so row 176 is the last free one.
    assert_eq!(trap.position, pixels(300, 174));
    assert!(trap.resting && trap.is_armed() && trap.velocity.is_zero());
    assert_eq!(Trap::on_map(pixels(-100, 20), settings, &scene, &[]), None);
}

#[test]
fn the_frame_that_arms_it_is_not_one_in_which_it_looks_round() {
    let near = [pixels(500, 170)];
    // It would look round in frame 200, in which it is armed, and so it does so ten frames later.
    let mut dropped = resting(0);
    assert_eq!(frames_until(&mut dropped, 1, &near, |trap, _| trap.is_triggered), 210);
    let mut waiting = Trap { arming: Arming::AtRest, ..resting(9) };
    assert_eq!(frames_until(&mut waiting, 10, &near, |trap, _| trap.is_armed()), 1);
    assert_eq!(frames_until(&mut waiting, 11, &near, |trap, _| trap.is_triggered), 10);
}

#[test]
fn it_draws_one_random_number_and_only_at_the_end_of_its_fuse() {
    let mut random = Random::after(5);
    let mut trap = Trap { arming: Arming::In(20), ..resting(0) };
    let near = [pixels(500, 170)];
    let blast_at = (1..200).find(|&frame| {
        let before = random;
        let fate = trap.act(&near, &Rules::default(), &mut random, frame);
        let mut expected = before;
        if fate != LaidFate::Stays {
            expected.draw(frame);
        }
        assert_eq!(random, expected, "frame {frame}");
        fate != LaidFate::Stays
    });
    // Armed in frame 1 and triggered in frame 10, it burns for 150 frames from the next one on.
    assert_eq!(blast_at, Some(160));
}
