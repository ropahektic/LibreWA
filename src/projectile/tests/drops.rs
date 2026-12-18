//! What the drops of the strikes do of their own: specs/10, "Block F".

use super::*;
use crate::weapon_record::{BOUNCING_DROP, LETTER_DROP};

const ON_FLOOR: i32 = 174;

fn floor() -> Land {
    land_where(|_, row| row >= 177)
}

/// A bouncing drop just above the floor, on its way down and to the right.
fn coming_down(landings_left: Option<i32>) -> Projectile {
    let start = Vector::ZERO.offset_pixels(100, ON_FLOOR) + vector(0, 65535);
    let body = Projectile::launch(BOUNCING_DROP, LOW, start, vector(100000, 200000));
    Projectile { landings_left, ..body }
}

/// The first sequence, from 0 on, whose next draw turns a body round or does not.
fn random_that_turns(turns: bool) -> Random {
    let turns_with = |seed: &u32| {
        let drawn = Random::after(*seed).draw(1);
        (drawn % 1024 % 100 < 50) == turns
    };
    Random::after((0..).find(turns_with).unwrap())
}

fn landed(mut body: Projectile, random: &mut Random) -> Projectile {
    let (land, rules) = (floor(), Rules::default());
    body.fly(&[], &Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules }, random);
    body
}

#[test]
fn a_landing_may_turn_a_drop_round_and_send_it_off_to_the_side() {
    // Gravity makes it (100000, 215728). Turned, it goes -100000 - 215728 across. The floor then keeps 18350
    // of that (30 percent of the friction of 96: 28 percent) and gives back 45875 of the way down.
    let mut random = random_that_turns(true);
    let turned = landed(coming_down(Some(5)), &mut random);
    assert_eq!(turned.velocity, vector(-88404, -151008));
    assert_eq!((turned.landings_left, turned.spent), (Some(4), false));
    let mut random = random_that_turns(false);
    let straight = landed(coming_down(Some(5)), &mut random);
    assert_eq!(straight.velocity, vector(27999, -151008));
}

#[test]
fn every_landing_draws_once_but_the_last() {
    let start = random_that_turns(true);
    let mut random = start;
    landed(coming_down(Some(2)), &mut random);
    assert_eq!(random, Random::after(start.clone().draw(1)));

    let mut random = start;
    let mut last = landed(coming_down(Some(1)), &mut random);
    assert_eq!(random, start);
    // It goes off where it came down, without a rebound.
    assert_eq!((last.landings_left, last.spent), (Some(0), true));
    assert_eq!(last.velocity, vector(100000, 215728));
    assert!(matches!(last.act(&floor(), &Rules::default()), Fate::GoesOff(_)));
}

#[test]
fn a_drop_that_may_still_land_goes_off_once_it_lies_still() {
    let resting = |landings_left| Projectile { resting: true, ..coming_down(landings_left) };
    let mut drop = resting(Some(3));
    assert!(matches!(drop.act(&floor(), &Rules::default()), Fate::GoesOff(_)));
    let mut bouncer = Projectile { record: crate::weapon_record::BOUNCER, ..resting(None) };
    assert_eq!(bouncer.act(&floor(), &Rules::default()), Fate::FliesOn);
}

#[test]
fn a_swaying_body_is_pushed_about_by_two_draws() {
    let start = Random::after(2024);
    let mut drawn = start;
    let push = |drawn: u32| (drawn / 256 % 65536) as i32 - 32768;
    let (first, second) = (push(drawn.draw(9)), push(drawn.draw(9)));
    let mut random = start;
    let mut letter = Projectile::launch(LETTER_DROP, LOW, Vector::ZERO, vector(1000, 2000));
    letter.sway(&mut random, 9);
    assert_eq!(letter.velocity, vector(1000 + first, 2000 + second));
    assert_eq!(random, drawn);

    // Others draw too, and stay as they are.
    let mut random = start;
    let mut shot = launch(Vector::ZERO, vector(1000, 2000));
    shot.sway(&mut random, 9);
    assert_eq!((shot.velocity, random), (vector(1000, 2000), drawn));
}

#[test]
fn nothing_sways_at_rest_or_in_the_water() {
    let start = Random::after(5);
    for letter in [
        Projectile::launch(LETTER_DROP, LOW, Vector::ZERO, Vector::ZERO),
        Projectile {
            in_water: true,
            ..Projectile::launch(LETTER_DROP, LOW, Vector::ZERO, vector(1, 1))
        },
    ] {
        let (mut random, mut after) = (start, letter.clone());
        after.sway(&mut random, 9);
        assert_eq!((after, random), (letter, start));
    }
}
