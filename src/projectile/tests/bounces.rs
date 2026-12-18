//! What sets the bouncer apart from the launcher's projectile: specs/10, "Block B".

use super::*;

/// The lowest free row for a bouncer's anchor above a floor that begins in row 177, as its outline reaches
/// two rows below the anchor.
const ON_FLOOR: i32 = 174;

fn bouncer(settings: ThrowSettings, position: Vector, velocity: Vector) -> Projectile {
    Projectile::launch(BOUNCER, settings, position, velocity)
}

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

fn floor() -> Land {
    land_where(|_, row| row >= 177)
}

/// One frame with such a bouncer between a floor and nothing else.
fn bounced(settings: ThrowSettings, position: Vector, velocity: Vector, land: &Land) -> Projectile {
    let mut body = bouncer(settings, position, velocity);
    fly(&mut body, &[], land, &Rules::default());
    body
}

#[test]
fn a_floor_gives_back_what_the_setting_says_and_friction_slows_the_rest() {
    let after = |settings| {
        let body = bounced(settings, pixels(100, ON_FLOOR), vector(100000, 200000), &floor());
        assert!(!body.spent && !body.resting);
        (body.contacts, body.velocity)
    };
    // Gravity makes it 215728. 100000 * 62914 and 215728 * 19660 or 39321, each over 65536, round down.
    assert_eq!(after(LOW), (1, vector(95999, -64715)));
    assert_eq!(after(HIGH), (1, vector(95999, -129434)));
}

#[test]
fn a_ceiling_throws_it_back_like_a_floor() {
    let ceiling = land_where(|_, row| row < 100);
    let body = bounced(HIGH, pixels(200, 102), vector(0, -215728), &ceiling);
    // The outline touches row 99 from row 102 on. -200000 * 39321 / 65536 is -119998.2, rounded down.
    assert_eq!((body.contacts, body.velocity), (1, vector(0, 119999)));
}

#[test]
fn a_wall_gives_back_the_same_share_whatever_the_setting() {
    let wall = land_where(|column, _| column >= 110);
    for settings in [LOW, HIGH] {
        // 106 is the last free column. Of the two pixels of the move, one is left for the way back.
        let body = bounced(settings, pixels(105, 100), vector(200000, 84272), &wall);
        assert_eq!((body.contacts, body.velocity), (1, vector(-119998, 95999)));
    }
}

#[test]
fn an_edge_of_one_pixel_throws_it_back_too() {
    // A character would step up here, and lose no more than a little speed.
    let edge = land_where(|column, row| row >= if column >= 110 { 176 } else { 177 });
    let body = bounced(LOW, pixels(106, ON_FLOOR), vector(200000, -15728), &edge);
    assert_eq!((body.contacts, body.velocity), (1, vector(-119998, 0)));
}

#[test]
fn a_character_stops_it_like_land_and_never_sets_it_off() {
    let (land, rules) = (Land::empty(1000, 400), Rules::default());
    // Beside its widest rows a character keeps the anchor 8 pixels away.
    let mut body = bouncer(LOW, pixels(191, 100), vector(200000, -15728));
    fly(&mut body, &[pixels(200, 100)], &land, &rules);
    assert_eq!((body.contacts, body.velocity.x), (1, Fixed::from_units(-119998)));
    assert_eq!(body.act(&land, &rules), Fate::FliesOn);
}

#[test]
fn it_passes_through_whoever_it_overlaps() {
    let mut body = bouncer(LOW, pixels(200, 100), vector(655360, 0));
    fly(&mut body, &[pixels(200, 100)], &Land::empty(1000, 400), &Rules::default());
    assert_eq!((body.contacts, body.position.x.pixel()), (0, 210));
}

#[test]
fn two_contacts_end_its_frame() {
    // Between two walls that leave it three columns, it would go to and fro many times.
    let gap = land_where(|column, _| column <= 96 || column >= 106);
    let body = bounced(LOW, pixels(101, 100), vector(1000000, 0), &gap);
    assert_eq!(body.contacts, 2);
}

#[test]
fn the_wind_does_not_move_it() {
    let rules = Rules { wind: Fixed::from_units(5617), ..Rules::default() };
    let mut body = bouncer(LOW, pixels(100, 100), Vector::ZERO);
    fly(&mut body, &[], &Land::empty(1000, 400), &rules);
    assert_eq!(body.velocity, vector(0, 15728));
}

#[test]
fn a_contact_that_leaves_little_speed_stops_it() {
    // Right at the floor: the smallest way down is a contact.
    let start = pixels(100, ON_FLOOR) + vector(0, 65535);
    let after = |across| bounced(LOW, start, vector(across, 60000 - 15728), &floor()).velocity;
    // Of 60000 downward it keeps 17999. Less than 26214 in all is nothing: so 8215 is enough, and 8214
    // is not. 8558 * 62914 / 65536 is 8215.6, and one less makes it 8214.6.
    assert_eq!(after(8558), vector(8215, -17999));
    assert_eq!(after(8557), Vector::ZERO);
}

#[test]
fn at_rest_it_looks_at_the_world_only_once_in_13_frames() {
    let (land, rules) = (floor(), Rules::default());
    let mut body = bouncer(LOW, pixels(100, ON_FLOOR), Vector::ZERO);
    fly(&mut body, &[], &land, &rules);
    assert!(body.resting);
    assert_eq!((body.position, body.velocity), (pixels(100, ON_FLOOR), Vector::ZERO));

    // Then the floor is gone. Frame 23 and place 3 make 26.
    body.place_in_order = 3;
    let open = Land::empty(1000, 400);
    let mut fly_in = |frame| {
        let scene = Scene { kegs: &[], boxes: &[], frame, land: &open, rules: &rules };
        body.fly(&[], &scene, &mut Random::default());
        (body.resting, body.velocity)
    };
    assert_eq!(fly_in(22), (true, Vector::ZERO));
    assert_eq!(fly_in(23), (false, vector(0, 15728)));
}

#[test]
fn the_head_of_a_character_holds_it_too() {
    let mut body = bouncer(LOW, pixels(200, 88), Vector::ZERO);
    // The character's top row is 91, and the bouncer's bottom row 90.
    fly(&mut body, &[pixels(200, 100)], &Land::empty(1000, 400), &Rules::default());
    assert!(body.resting);
}

#[test]
fn the_fuse_sets_it_off_wherever_it_is_and_the_blast_is_two_pixels_lower() {
    let (land, rules) = (floor(), Rules::default());
    for seconds in 1..=5 {
        let settings = ThrowSettings { fuse_seconds: seconds, ..LOW };
        let mut body = bouncer(settings, pixels(100, ON_FLOOR), Vector::ZERO);
        let fates = std::iter::from_fn(|| {
            fly(&mut body, &[], &land, &rules);
            Some(body.act(&land, &rules))
        });
        let (frames, fate) =
            (1..).zip(fates).find(|(_, fate)| *fate != Fate::FliesOn).expect("the fuse is short");
        assert_eq!(frames, seconds * 50 + 1);
        let place = pixels(100, ON_FLOOR + 2);
        let blast = Blast { center: place, damage: 50, strength: 100, factor: 1 };
        assert_eq!(fate, Fate::GoesOff(blast));
    }
}

#[test]
fn in_the_water_it_only_sinks() {
    let rules = Rules { water_row: 100, kill_row: 300, ..Rules::default() };
    let land = floor();
    let mut body = bouncer(LOW, pixels(100, 101), vector(0, 65536));
    let mut lives = || {
        fly(&mut body, &[], &land, &rules);
        (body.act(&land, &rules), body.fuse, body.contacts, body.resting)
    };
    let last = (1..1000).map(|_| lives()).find(|(fate, ..)| *fate != Fate::FliesOn);
    assert_eq!(last, Some((Fate::Sinks, 3000, 0, false)));
}

#[test]
fn it_skips_off_the_water_and_keeps_its_fuse_burning() {
    let rules = Rules { water_row: 100, ..Rules::default() };
    let mut body = bouncer(LOW, pixels(100, 101), vector(655360, 65536));
    fly(&mut body, &[], &Land::empty(1000, 400), &rules);
    assert_eq!((body.in_water, body.velocity), (false, vector(524280, -65536 + 15728)));
    body.act(&Land::empty(1000, 400), &rules);
    assert_eq!(body.fuse, 2980);
}

/// Bounces without a choice, waits at rest once its fuse has burnt down, loses speed in the air, and
/// feels half of the world's gravity and wind.
static PATIENT: WeaponRecord = WeaponRecord {
    gravity_share: 50,
    wind_share: 50,
    air_keep: 80,
    on_contact: OnContact::Bounces(Bounce {
        floor: FloorBounce::Always(30),
        wall: 60,
        friction_share: 0,
        sideways_turn: 0,
        landings: None,
    }),
    fuse: Fuse::Always(40),
    rest_time: 60,
    ..*BOUNCER
};

#[test]
fn time_at_rest_counts_only_after_the_fuse_and_only_at_rest() {
    let (land, rules) = (floor(), Rules::default());
    let fates_of = |resting| {
        let start = Projectile::launch(&PATIENT, HIGH, pixels(100, ON_FLOOR), Vector::ZERO);
        let mut body = Projectile { resting, ..start };
        (1..100).find(|_| body.act(&land, &rules) != Fate::FliesOn)
    };
    // Two frames of fuse, three of rest, and then it goes off.
    assert_eq!(fates_of(true), Some(6));
    assert_eq!(fates_of(false), None);
}

#[test]
fn a_record_sets_how_much_gravity_wind_and_air_a_body_feels() {
    let rules = Rules { wind: Fixed::from_units(2000), ..Rules::default() };
    let mut body = Projectile::launch(&PATIENT, LOW, pixels(100, 100), vector(100000, 0));
    fly(&mut body, &[], &Land::empty(1000, 400), &rules);
    // 101000 and 7864, times 52428 / 65536.
    assert_eq!(body.velocity, vector(80798, 6291));
}

#[test]
fn without_friction_a_floor_stops_all_speed_along_it() {
    let start = pixels(100, ON_FLOOR);
    let mut body = Projectile::launch(&PATIENT, HIGH, start, vector(0, 400000));
    body.velocity.x = Fixed::from_units(100000);
    fly(&mut body, &[], &floor(), &Rules::default());
    // (400000 + 7864) * 52428 / 65536 is 326285, of which the floor gives back 19660 / 65536.
    assert_eq!((body.contacts, body.velocity), (1, vector(0, -97881)));
}
