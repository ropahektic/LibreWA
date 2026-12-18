//! Written from specs/10-weapons.md, "Block C", "Sickness".

use super::*;

const FRAME: i32 = 77;

fn at(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

#[test]
fn a_new_cloud_draws_its_age_rate() {
    let random = Random::after(4321);
    let mut drawn = random;
    let cloud = Cloud::new(at(1, 2), at(3, 4), &mut drawn, FRAME);
    let r = random.clone().draw(FRAME);
    assert_eq!(cloud.rate, (r % 65536) as i32 / 200 + 983);
    assert_eq!((cloud.position, cloud.velocity, cloud.age), (at(1, 2), at(3, 4), 0));
    assert_ne!(drawn, random);
}

/// The frame by the spec's own steps.
fn by_hand(mut cloud: Cloud, wind: i32, rise_first: bool, random: Random) -> Cloud {
    let mut random = random;
    let (mut x, mut y) = (cloud.position.x.units(), cloud.position.y.units());
    let (mut vx, mut vy) = (cloud.velocity.x.units(), cloud.velocity.y.units());
    x += vx;
    if rise_first {
        vy += -9830;
        y += vy;
    } else {
        y += vy;
        vy += -9830;
    }
    let r1 = random.draw(FRAME);
    let r2 = random.draw(FRAME);
    vx += ((r1 % 65536) as i32 - 32768 + wind) / 2;
    vy += ((r2 % 65536) as i32 - 32768) / 2;
    let mul = |a: i32, b: i32| (i64::from(a) * i64::from(b)).div_euclid(65536) as i32;
    vx = mul(vx, 62259);
    cloud.age += cloud.rate;
    vy = mul(vy, 62259);
    cloud.position = at(x, y);
    cloud.velocity = at(vx, vy);
    cloud
}

#[test]
fn a_cloud_rises_is_stirred_and_slows_down_as_the_spec_counts() {
    let cloud =
        Cloud { position: at(6553600, 3276800), velocity: at(-70000, 12345), age: 100, rate: 1200 };
    for (wind, rise_first) in [(0, true), (-30000, false), (41000, true)] {
        let random = Random::after(2024);
        let mut moved = cloud;
        let mut drawn = random;
        moved.drift(Fixed::from_units(wind), rise_first, &mut drawn, FRAME);
        assert_eq!(moved, by_hand(cloud, wind, rise_first, random), "wind {wind}");
        let mut twice = random;
        twice.draw(FRAME);
        twice.draw(FRAME);
        assert_eq!(drawn, twice);
    }
}

#[test]
fn a_cloud_is_gone_at_the_age_of_one() {
    let cloud = Cloud { position: at(0, 0), velocity: at(0, 0), age: 65536 - 1000, rate: 1000 };
    assert!(!Cloud { age: 65535, ..cloud }.is_gone());
    let mut aged = cloud;
    aged.drift(Fixed::ZERO, true, &mut Random::after(1), FRAME);
    assert!(aged.is_gone());
}

#[test]
fn a_cloud_reaches_13_pixels_and_22_more_as_it_ages() {
    let cloud = Cloud {
        position: at(100 * 65536 + 40000, 50 * 65536),
        velocity: at(0, 0),
        age: 0,
        rate: 0,
    };
    let reaches = |cloud: &Cloud, dx: i32, dy: i32| {
        cloud.reaches(Vector::ZERO.offset_pixels(100 + dx, 50 + dy))
    };
    assert!(reaches(&cloud, 13, 0) && reaches(&cloud, -6, 7) && !reaches(&cloud, 7, -7));
    let old = Cloud { age: 32768, ..cloud };
    // floor(22 * 32768 / 65536) + 13 = 24.
    assert!(reaches(&old, -24, 0) && !reaches(&old, 0, 25));
    assert!(Cloud::sickens_in(0) && Cloud::sickens_in(88) && !Cloud::sickens_in(89));
}
