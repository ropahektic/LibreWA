//! The numbers of specs/10, "Block S".

use super::*;
use crate::land::tests::land_where;

fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

fn open() -> Land {
    Land::empty(1000, 400)
}

/// Steering that has begun, toward this target.
fn begun(target: Vector, seeking: Seeking) -> Steering {
    Steering { delay: 0, ..Steering::toward(target, seeking) }
}

#[test]
fn the_steering_waits_for_its_delay_and_stops_after_its_time() {
    let mut steering = Steering::toward(pixels(500, 100), SEEKING_SHOT);
    let velocity = vector(1000, 2000);
    let mut frames = 0;
    while steering.delay != 0 {
        assert_eq!(steering.steer(pixels(100, 100), velocity, &open(), 100), velocity);
        frames += 1;
    }
    assert_eq!((frames, steering.speed, steering.time_left), (25, None, 3500));
    // The flying seeker's 505 take 26 frames: the last 5 count as a whole frame.
    let mut flying = Steering::toward(pixels(500, 100), FLYING_SEEKER);
    let frames = (1..).find(|_| {
        flying.steer(pixels(100, 100), velocity, &open(), 0);
        flying.delay == 0
    });
    assert_eq!(frames, Some(26));

    let mut ending = Steering { time_left: 15, ..begun(pixels(500, 100), SEEKING_SHOT) };
    ending.steer(pixels(100, 100), velocity, &open(), 100);
    assert_eq!(ending.time_left, 0);
    let still = ending.steer(pixels(100, 100), velocity, &open(), 100);
    assert_eq!((still, ending.time_left), (velocity, 0));
}

#[test]
fn without_a_scale_nothing_pulls_but_the_steering_speed_is_taken() {
    let mut steering = begun(pixels(500, 100), SEEKING_SHOT);
    let velocity = vector(1000, 2000);
    assert_eq!(steering.steer(pixels(100, 100), velocity, &open(), 0), velocity);
    assert_eq!((steering.speed, steering.time_left), (Some(velocity), 3480));
}

#[test]
fn the_pull_grows_with_the_distance_from_a_quarter_of_the_scale_to_all_of_it() {
    let pulled = |right: i32, scale| {
        let mut steering = begun(pixels(100 + right, 100), SEEKING_SHOT);
        steering.steer(pixels(100, 100), Vector::ZERO, &open(), scale)
    };
    // 300 pixels with the scale 100: e is kept at 1638400, so k = 16384 and the speed 2 * 16384.
    assert_eq!(pulled(300, 100), vector(32768, 0));
    // 10 pixels: e = 6553600 - 655360, k = 58982.
    assert_eq!(pulled(10, 100), vector(2 * 58982, 0));
    assert_eq!(pulled(-10, 100), vector(-2 * 58982, 0));
    // Nearer than a pixel it does not pull.
    let mut near = begun(pixels(100, 100) + vector(65535, 0), SEEKING_SHOT);
    assert_eq!(near.steer(pixels(100, 100), vector(7, 7), &open(), 100), vector(7, 7));
}

#[test]
fn the_pull_adds_to_the_steering_speed_and_not_to_the_body_speed() {
    let mut steering = begun(pixels(110, 100), SEEKING_SHOT);
    steering.speed = Some(vector(1000, 0));
    let velocity = steering.steer(pixels(100, 100), vector(-5000, 300), &open(), 100);
    assert_eq!(velocity, vector(1000 + 2 * 58982, 0));
    assert_eq!(steering.speed, Some(velocity));
}

#[test]
fn the_faster_part_is_capped_at_16_pixels_and_the_other_shrinks_with_it() {
    // mul(16 px, 4 px) / 20 px is 3.2 pixels, rounded toward zero.
    assert_eq!(capped(pixels(20, 4)), vector(1048576, 209715));
    assert_eq!(capped(pixels(4, 20)), vector(209715, 1048576));
    assert_eq!(capped(pixels(-20, 4)), vector(-1048576, 209715));
    assert_eq!(capped(pixels(16, -16)), pixels(16, -16));
}

#[test]
fn a_flying_seeker_keeps_its_heading_in_the_open() {
    let mut steering = begun(pixels(900, 100), FLYING_SEEKER);
    let velocity = steering.steer(pixels(100, 100), pixels(10, 0), &open(), 0);
    assert_eq!(velocity, pixels(10, 0));
    let mut steering = Steering { target: pixels(100, 10), ..steering };
    steering.speed = None;
    assert_eq!(steering.steer(pixels(100, 100), pixels(0, -10), &open(), 0), pixels(0, -10));
}

#[test]
fn land_ahead_turns_a_flying_seeker_by_what_is_left_of_its_look() {
    // A wall from column 150 on: the fifth probe, 50 pixels ahead, is in it, and 300 - 5 * 20 = 200 are
    // left. With nothing above or below and the target on the right, it turns away by 200 / 700 of a turn.
    let wall = land_where(|column, _| column >= 150);
    let mut steering = begun(pixels(600, 100), FLYING_SEEKER);
    let velocity = steering.steer(pixels(100, 100), pixels(10, 0), &wall, 0);
    let angle = Angle::from_units(16384 - 200 * 65536 / 700);
    let speed = Fixed::from_pixels(12);
    assert_eq!(velocity, Vector::new(speed.scaled_by(angle.sin()), -speed.scaled_by(angle.cos())));
}

#[test]
fn land_near_above_or_below_says_which_way_to_turn() {
    let above = land_where(|_, row| row <= 90);
    let below = land_where(|_, row| row >= 115);
    assert_eq!(side_of_land(pixels(100, 100), &above), -1);
    assert_eq!(side_of_land(pixels(100, 100), &below), 1);
    assert_eq!(side_of_land(pixels(100, 100), &open()), 0);
    // Nearest first: 10 above comes before 15 below.
    let both = land_where(|_, row| row <= 90 || row >= 115);
    assert_eq!(side_of_land(pixels(100, 100), &both), -1);
}

mod in_the_world {
    use super::*;
    use crate::character::{Character, Facing, State};
    use crate::controls::{Controls, Orders, Situation, Weapon};
    use crate::land::tests::flat_floor;
    use crate::rules::Rules;
    use crate::weapon_record::{FLYING_SEEKER, SEEKING_SHOT};
    use crate::world::World;

    fn play(world: World, weapon: Weapon, controls: Controls) -> World {
        let situation =
            Situation { has_turn: true, weapon, weapons_enabled: true, ..Situation::default() };
        world.advance(&[Orders { controls, situation }])
    }

    fn on_floor() -> World {
        let character = Character::standing_at(pixels(500, 170), Facing::Right);
        World::new(Rules::default(), flat_floor(), vec![character])
    }

    const FIRE: Controls = Controls { fire: true, ..Controls::NONE };

    #[test]
    fn a_seeker_needs_a_target_and_takes_it_along() {
        let weapon = Weapon::Thrown(FLYING_SEEKER);
        let without = play(on_floor(), weapon, FIRE);
        assert_eq!(without.character(0).state, State::Standing);

        let target = Controls { target: Some(pixels(800, 100)), ..Controls::NONE };
        let world = play(play(on_floor(), weapon, target), weapon, FIRE);
        // Not charged: the press fires it in the next frame, with 33 hundredths of the full power.
        assert_eq!(
            (world.character(0).state, world.character(0).power.units()),
            (State::Firing, 21626)
        );
        let world = play(world, weapon, Controls::NONE);
        let seeker = world.projectiles().next().expect("it is out");
        let steering = seeker.steering.expect("it seeks");
        assert_eq!(
            (steering.target, steering.flies, steering.delay),
            (pixels(800, 100), true, 505)
        );
        // 14 pixels from the character along the aim of 0.5, which is level.
        assert_eq!(seeker.position, pixels(514, 170));
    }

    #[test]
    fn the_seeking_shot_is_charged_as_the_launcher() {
        let weapon = Weapon::Thrown(SEEKING_SHOT);
        let target = Controls { target: Some(pixels(800, 100)), ..Controls::NONE };
        let world = play(play(on_floor(), weapon, target), weapon, FIRE);
        assert_eq!(world.character(0).state, State::Charging);
    }
}

#[test]
fn the_two_seekers_have_the_values_of_the_table() {
    assert_eq!((SEEKING_SHOT.delay, SEEKING_SHOT.time, SEEKING_SHOT.flies), (500, 3500, false));
    assert_eq!((FLYING_SEEKER.delay, FLYING_SEEKER.time, FLYING_SEEKER.flies), (505, 4540, true));
}
