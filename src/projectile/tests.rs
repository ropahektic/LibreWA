use super::*;
use crate::land::tests::{flat_floor, land_where};
use crate::weapon_record::{FloorBounce, Fuse, BOUNCER, LAUNCHER};

mod bounces;
mod drops;

const FUSE: i32 = 9000;

const LOW: ThrowSettings = ThrowSettings { fuse_seconds: 3, bounces_high: false };
const HIGH: ThrowSettings = ThrowSettings { bounces_high: true, ..LOW };

fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

/// What the launcher sends off.
pub(crate) fn launch(position: Vector, velocity: Vector) -> Projectile {
    Projectile::launch(LAUNCHER, LOW, position, velocity)
}

fn fly(projectile: &mut Projectile, obstacles: &[Vector], land: &Land, rules: &Rules) {
    projectile.fly(
        obstacles,
        &Scene { kegs: &[], boxes: &[], frame: 1, land, rules },
        &mut Random::default(),
    );
}

/// Flies one frame through empty air, under these rules.
fn flown(position: Vector, velocity: Vector, rules: &Rules) -> Projectile {
    let mut projectile = launch(position, velocity);
    fly(&mut projectile, &[], &Land::empty(1000, 400), rules);
    projectile
}

#[test]
fn an_unsettled_body_is_pulled_down_where_it_lies_until_it_first_rests() {
    let land = flat_floor();
    let scene = Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &Rules::default() };
    let lying =
        Projectile::launch(BOUNCER, LOW, Vector::ZERO.offset_pixels(500, 174), Vector::ZERO);
    assert!(lying.lies_still(&[], &scene), "the test needs a body on the floor");
    let after_pass = |unsettled| {
        let mut body = Projectile { unsettled, ..lying.clone() };
        fly(&mut body, &[], &land, &Rules::default());
        body
    };
    let settled = after_pass(false);
    assert_eq!((settled.contacts, settled.resting), (0, true));
    // Gravity comes, and once it carries the body into the floor the contact takes it away again.
    let mut unsettled = after_pass(true);
    assert!(unsettled.velocity.y > Fixed::ZERO && unsettled.unsettled && !unsettled.resting);
    for _ in 0..100 {
        if unsettled.resting {
            break;
        }
        fly(&mut unsettled, &[], &land, &Rules::default());
    }
    assert!(unsettled.resting && !unsettled.unsettled);
    assert_eq!(unsettled.position.y.pixel(), lying.position.y.pixel());
}

#[test]
fn a_piece_made_against_a_character_or_in_land_never_flies() {
    let piece = launch(Vector::ZERO.offset_pixels(500, 100), Vector::ZERO);
    let air = Land::empty(1000, 400);
    let beside = |column| [Vector::ZERO.offset_pixels(column, 100)];
    // The piece reaches 3 pixels to the side and a character 4.
    assert!(piece.touches_at_start(&beside(507), &air));
    assert!(!piece.touches_at_start(&beside(509), &air));
    assert!(piece.touches_at_start(&[], &land_where(|column, row| column == 500 && row == 102)));
}

#[test]
fn a_projectile_stops_at_a_character() {
    // The worked example of specs/06, "Contact".
    let rules = Rules { wind: Fixed::from_units(5617), ..Rules::default() };
    let mut projectile = launch(vector(35165103, 6545866), vector(-660566, -26848));
    let land = Land::empty(1920, 696);
    fly(&mut projectile, &[vector(34144256, 6684672)], &land, &rules);
    assert!(projectile.spent);
    assert_eq!(projectile.position, vector(34668544, 6537435));
    assert_eq!(projectile.velocity, vector(-654949, -11120));
    let blast = Blast::of_launcher(vector(34668544, 6537435));
    assert_eq!(projectile.act(&land, &rules), Fate::GoesOff(blast));
}

#[test]
fn a_character_that_overlaps_the_projectile_does_not_stop_it() {
    let start = vector(6553600, 6553600);
    let mut projectile = launch(start, vector(655360, 0));
    fly(&mut projectile, &[start], &Land::empty(1000, 400), &Rules::default());
    assert_eq!((projectile.spent, projectile.position.x.pixel()), (false, 110));
}

#[test]
fn wind_blows_unless_something_is_in_the_lee() {
    let wall = land_where(|column, _| column >= 104);
    let after_wind = |wind, land: &Land| {
        let rules = Rules { wind: Fixed::from_units(wind), ..Rules::default() };
        let mut projectile = launch(Vector::ZERO.offset_pixels(100, 100), Vector::ZERO);
        fly(&mut projectile, &[], land, &rules);
        projectile.velocity
    };
    assert_eq!(after_wind(1872, &flat_floor()), vector(1872, 15728));
    assert_eq!(after_wind(1872, &wall), vector(0, 15728));
    assert_eq!(after_wind(-1872, &wall), vector(-1872, 15728));
}

#[test]
fn the_speed_is_capped_after_the_move() {
    let rules = Rules { wind: Fixed::from_units(1000), ..Rules::default() };
    let start = Vector::ZERO.offset_pixels(100, 100);
    let projectile = flown(start, vector(2097152, 0), &rules);
    assert_eq!(projectile.position.x, start.x + Fixed::from_units(2098152));
    assert_eq!(projectile.velocity, vector(2097152, 15728));
}

#[test]
fn water_slows_a_projectile_or_throws_it_back() {
    let rules = Rules { water_row: 100, ..Rules::default() };
    let start = Vector::ZERO.offset_pixels(100, 101);

    let slow = flown(start, vector(100000, 65536), &rules);
    // 65536 * 0.8 and 100000 * 0.8 round down.
    assert_eq!((slow.velocity, slow.in_water), (vector(79998, 52428 + 19660), true));

    let flat = vector(655360, 65536);
    let skimming = flown(start, flat, &rules);
    assert_eq!(skimming.velocity, vector(524280, -65536 + 15728));
    assert!(!skimming.in_water);
    assert_eq!(skimming.position.y, Fixed::from_pixels(100) + skimming.velocity.y);

    let mut sunken = Projectile { in_water: true, ..launch(start, flat) };
    fly(&mut sunken, &[], &Land::empty(1000, 400), &rules);
    assert!(sunken.in_water);
}

#[test]
fn a_projectile_under_the_kill_line_is_gone_without_a_blast() {
    let rules = Rules { kill_row: 120, ..Rules::default() };
    let start = Vector::ZERO.offset_pixels(100, 115);
    let mut projectile = flown(start, vector(0, 655360), &rules);
    assert_eq!(projectile.position.y, Fixed::from_pixels(120));
    assert!(projectile.in_water);
    assert_eq!(projectile.act(&Land::empty(1000, 400), &rules), Fate::Sinks);
}

#[test]
fn nothing_stops_a_projectile_in_water_or_sets_it_off() {
    let rules = Rules { water_row: 100, kill_row: 300, ..Rules::default() };
    // Both the ground and a character are within reach of the first frame in the water.
    let land = land_where(|_, row| row >= 115);
    let start = Vector::ZERO.offset_pixels(100, 101);
    let mut projectile = launch(start, vector(0, 2000000));
    let in_the_way = [start.offset_pixels(0, 20)];
    fly(&mut projectile, &in_the_way, &land, &rules);
    // 2000000 * 52428 / 65536 rounds down to 1599975.
    assert_eq!(projectile.velocity, vector(0, 1599975 + 19660));
    assert_eq!(projectile.position, start + projectile.velocity);
    assert_eq!(projectile.act(&land, &rules), Fate::FliesOn);
    assert_eq!(projectile.fuse, FUSE);

    let fates = std::iter::from_fn(|| {
        fly(&mut projectile, &in_the_way, &land, &rules);
        Some(projectile.act(&land, &rules))
    });
    let last = fates.take(1000).find(|fate| *fate != Fate::FliesOn);
    assert_eq!(last, Some(Fate::Sinks));
}

#[test]
fn a_projectile_in_water_does_not_go_off_whatever_came_before() {
    let act = |column, fuse, spent| {
        let place = Vector::ZERO.offset_pixels(column, 0);
        let launched = launch(place, Vector::ZERO);
        let mut projectile = Projectile { in_water: true, fuse, spent, ..launched };
        projectile.act(&Land::empty(1000, 400), &Rules::default())
    };
    assert_eq!(act(100, 0, false), Fate::FliesOn);
    assert_eq!(act(100, FUSE, true), Fate::FliesOn);
    assert_eq!(act(13000, FUSE, false), Fate::FliesOn);
}

#[test]
fn the_fuse_ends_the_flight_after_451_frames() {
    let (land, rules) = (Land::empty(1000, 400), Rules::default());
    let frames_until_blast = |mut projectile: Projectile| {
        (1..1000).find(|_| projectile.act(&land, &rules) != Fate::FliesOn)
    };
    let projectile = launch(Vector::ZERO, Vector::ZERO);
    assert_eq!(frames_until_blast(projectile.clone()), Some(451));
    // Water puts the fuse out.
    assert_eq!(frames_until_blast(Projectile { in_water: true, ..projectile }), None);
}

#[test]
fn a_projectile_far_beside_the_map_goes_off() {
    let fate_at = |column| {
        let place = Vector::ZERO.offset_pixels(column, 0);
        let mut projectile = launch(place, Vector::ZERO);
        projectile.act(&Land::empty(1000, 400), &Rules::default())
    };
    assert_eq!(fate_at(12999), Fate::FliesOn);
    assert!(matches!(fate_at(13000), Fate::GoesOff(_)));
    assert!(matches!(fate_at(-12000), Fate::GoesOff(_)));
}
