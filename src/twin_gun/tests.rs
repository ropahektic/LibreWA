use super::*;
use crate::aim::GroundAim;
use crate::angle::Angle;
use crate::character::Facing;
use crate::controls::{Controls, Orders, Selection, Situation, Weapon};
use crate::land::tests::{flat_floor, land_where};
use crate::world::World;

mod burst;

const FIRE: Controls = Controls { fire: true, ..Controls::NONE };
/// One pixel to the right in each step.
const RIGHT: Vector = Vector::new(Fixed::ONE, Fixed::ZERO);

fn vector(x: i32, y: i32) -> Vector {
    Vector::new(Fixed::from_units(x), Fixed::from_units(y))
}

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

fn standing_at(place: Vector) -> Character {
    Character { aim: GroundAim::LEVEL, ..Character::standing_at(place, Facing::Right) }
}

/// The first one has the gun and the turn.
fn world_of(places: &[Vector], land: Land) -> World {
    let mut world = World::new(
        Rules::default(),
        land,
        places.iter().map(|&place| standing_at(place)).collect(),
    );
    world.character_mut(0).shots_left = SHOTS_PER_USE;
    world
}

/// Land like this, and ground to stand on in row 100 near column 500.
fn ledge(solid: impl Fn(i32, i32) -> bool) -> Land {
    land_where(move |column, row| solid(column, row) || row >= 107 && (490..510).contains(&column))
}

fn play(world: World, controls: Controls, frames: usize) -> World {
    let mut orders = vec![Orders::default(); world.characters().count()];
    let situation = Situation {
        has_turn: true,
        weapon: Weapon::TwinGun,
        weapons_enabled: true,
        ..Situation::default()
    };
    orders[0] = Orders { controls, situation };
    (0..frames).fold(world, |world, _| world.advance(&orders))
}

fn impact(world: &World, direction: Vector) -> Option<Impact> {
    first_in_line(&world.bodies, 0, direction, &world.land)
}

#[test]
fn firing_has_two_parts_and_the_shot_leaves_45_frames_after_the_press() {
    use FiringPart::*;
    let part = |world: &World| firing_part(world.character(0));
    let pressed = play(world_of(&[pixels(500, 170)], flat_floor()), FIRE, 1);
    assert_eq!(
        (pressed.character(0).state, pressed.character(0).power),
        (State::Firing, Fixed::ZERO)
    );
    // The end of frame E, and then of E + 19, E + 20 and E + 44.
    assert_eq!(part(&pressed), Some((Wait, 19)));
    let world = play(pressed, Controls::NONE, 19);
    assert_eq!(part(&world), Some((Wait, 0)));
    let world = play(world, Controls::NONE, 1);
    assert_eq!(part(&world), Some((Fire, 24)));
    let world = play(world, Controls::NONE, 24);
    assert_eq!((part(&world), world.line_shots.len()), (Some((Fire, 0)), 0));
    let world = play(world, Controls::NONE, 1);
    assert_eq!((world.character(0).state, part(&world)), (State::AfterShot, None));
    assert_eq!(world.character(0).shots_left, 1);
}

#[test]
fn a_use_ends_12_frames_after_its_shot_and_only_the_second_one_puts_the_gun_down() {
    let mut world = world_of(&[pixels(500, 100)], ledge(|_, _| false));
    for after_use in [State::Aiming, State::Standing] {
        world = play(play(world, FIRE, 1), Controls::NONE, 45);
        for _ in 0..11 {
            assert_eq!(world.character(0).state, State::AfterShot);
            world = play(world, Controls::NONE, 1);
        }
        assert_eq!(world.character(0).state, State::ShotDone);
        world = play(world, Controls::NONE, 1);
        let shooter = world.character(0);
        assert_eq!((shooter.state, shooter.weapon_in_use), (after_use, false));
    }
    // There is no third one.
    world = play(world, FIRE, 1);
    assert_eq!(world.character(0).state, State::Standing);
}

#[test]
fn taking_the_gun_in_hand_loads_it_and_taking_another_weapon_empties_it() {
    let mut world = world_of(&[pixels(500, 170)], flat_floor());
    for (weapon, shots) in [(Weapon::LAUNCHER, 0), (Weapon::TwinGun, 2)] {
        let selection = Some(Selection { weapon, raised_when_idle: true, aim: None });
        let situation = Situation { has_turn: true, selection, ..Situation::default() };
        world = world.advance(&[Orders { situation, ..Orders::default() }]);
        assert_eq!(
            (world.character(0).shots_left, world.character(0).state),
            (shots, State::Aiming)
        );
    }
}

#[test]
fn the_line_meets_whoever_is_more_than_10_pixels_ahead_and_nearer_to_it_than_16() {
    let met = |x: i32, y: i32| {
        let place = pixels(500, 100);
        let world = world_of(&[place, place + vector(x, y)], Land::empty(2000, 400));
        impact(&world, RIGHT).map(|impact| impact.place.x.pixel() - 500)
    };
    assert_eq!([met(10 * 65536, 0), met(10 * 65536 + 1, 0)], [None, Some(10)]);
    assert_eq!([met(200 * 65536, 16 * 65536 - 1), met(200 * 65536, 16 * 65536)], [Some(200), None]);
    assert_eq!([met(200 * 65536, 1 - 16 * 65536), met(-200 * 65536, 0)], [Some(200), None]);
}

#[test]
fn bodies_are_measured_from_the_pixel_of_the_shooter_and_land_from_its_exact_place() {
    let start = vector(500 * 65536 + 60000, 100 * 65536 + 30000);
    let stander = vector(600 * 65536 + 20000, 100 * 65536);
    let world = world_of(&[start, stander], Land::empty(2000, 400));
    let Some(Impact { place, met }) = impact(&world, RIGHT) else { panic!("it meets somebody") };
    // 100.3 pixels from the corner of the shooter's pixel, and the line starts inside of that.
    assert_eq!((place, met), (vector(600 * 65536 + 60000, start.y.units()), Met::Character(1)));

    let wall = ledge(|column, _| column >= 600);
    let world = world_of(&[start], wall);
    let place = vector(600 * 65536 + 60000, start.y.units());
    assert_eq!(impact(&world, RIGHT), Some(Impact { place, met: Met::Land }));
}

#[test]
fn the_nearest_one_is_met_and_before_land_at_the_same_distance() {
    let wall_from = |first: i32| land_where(move |column, _| column >= first);
    let places = [500, 700, 600, 600].map(|column| pixels(column, 100));
    let met = |land| impact(&world_of(&places, land), RIGHT).map(|impact| impact.met);
    assert_eq!(met(wall_from(900)), Some(Met::Character(2)));
    assert_eq!(met(wall_from(600)), Some(Met::Character(2)));
    assert_eq!(met(wall_from(599)), Some(Met::Land));
    // It may start in land.
    let buried = world_of(&places, wall_from(400));
    assert_eq!(impact(&buried, RIGHT).map(|impact| impact.place), Some(pixels(500, 100)));
    // Of two equally near ones it is the first in the movement order.
    let mut world = world_of(&places, wall_from(900));
    world.bodies.characters[3].place_in_order = 1;
    world.bodies.sort_by_place();
    assert_eq!(impact(&world, RIGHT).map(|impact| impact.met), Some(Met::Character(3)));
}

#[test]
fn a_shot_that_meets_nothing_does_nothing() {
    let shooting = play(world_of(&[pixels(500, 100)], Land::empty(1000, 400)), FIRE, 1);
    let mut shooting = Character { state: State::Firing, ..shooting.character(0).clone() };
    (shooting.wait_before_shot, shooting.aim) = (0, GroundAim::STRAIGHT_UP);
    let mut world = World::new(Rules::default(), flat_floor(), vec![shooting]);
    let land = world.land.clone();
    world = play(world, Controls::NONE, 1);
    assert_eq!((world.line_shots == [None], world.land == land), (true, true));
}

#[test]
fn damage_falls_by_half_a_point_for_each_pixel_past_the_first_seven() {
    // d = 25 - 4 = 21 gives (50 - 21) * 25 / 50 = 14.5.
    let damage_at = |distance| TWIN_GUN.damage_at(distance);
    assert_eq!([0, 7, 8, 9, 25, 48].map(damage_at), [25, 25, 23, 22, 14, 3]);
    // Only the corners of the doubled square are so far away.
    assert_eq!([54, 55, 98].map(damage_at), [0, 0, 0]);
}

/// What a shot to the right and down by 3 in 5 does to somebody this far from where it ends.
fn struck(x: i32, y: i32, is_shooter: bool, factor: i32) -> (Vector, i32) {
    let rules = Rules { damage_factor: factor, ..Rules::default() };
    let mut character = standing_at(pixels(500, 100) + vector(x, y));
    character.velocity = vector(1000, 1000);
    strike(TWIN_GUN, &mut character, is_shooter, pixels(500, 100), vector(52428, 39321), &rules);
    let expected = if character.health < 100 { State::Tumbling } else { State::Standing };
    assert_eq!(character.state, expected);
    (character.velocity, character.health)
}

#[test]
fn everybody_in_a_square_of_25_pixels_is_pushed_along_the_line_and_the_shooter_back() {
    // 100 * 52428 / 30 is 174760 and 100 * 39321 / 30 is 131070.
    let (along, back) = (vector(175760, 132070), vector(-173760, -130070));
    assert_eq!(struck(10 * 65536, -5 * 65536, false, 1), (along, 100 - 19));
    assert_eq!(struck(10 * 65536, -5 * 65536, true, 1), (back, 100 - 19));
    // 24.99 pixels away on both axes: d = 49 - 4.
    assert_eq!(struck(1638399, -1638399, false, 1), (along, 100 - 2));
    assert_eq!(struck(1638400, 0, false, 1), (vector(1000, 1000), 100));
    assert_eq!(struck(0, 1638400, false, 1), (vector(1000, 1000), 100));
    // Doubled, the square is twice as wide: d = 30 - 4 gives 12 points, and they count twice.
    assert_eq!(struck(30 * 65536, 0, false, 2), (along, 100 - 24));
}

#[test]
fn a_shot_cuts_a_small_hole_and_hurts_whoever_is_near_it() {
    let wall = ledge(|column, _| column >= 600);
    let mut world = world_of(&[pixels(500, 100), pixels(590, 110), pixels(590, 60)], wall);
    // The others are in the air, and fall for no more than this one frame.
    let shooter = world.character_mut(0);
    shooter.enter(State::Firing);
    (shooter.shot_weapon, shooter.wait_before_shot) = (Weapon::TwinGun, 0);
    world = play(world, Controls::NONE, 1);
    assert_eq!(
        world.line_shots,
        [Some(Impact { place: pixels(590, 100), met: Met::Character(1) })]
    );
    // (0 + 10) - 4 = 6 leaves 22 of 25 points.
    let health = [0, 1, 2].map(|number| world.character(number).health);
    assert_eq!(health, [100, 78, 100]);
    assert_eq!((world.losses.len(), world.character(1).velocity), (1, vector(218453, 15728)));
    // The hole has a radius of 24: its last columns are 567 and 613.
    let solid = [612, 613, 614, 615].map(|column| world.land.is_solid(column, 100));
    assert_eq!(solid, [false, false, true, true]);
}

#[test]
fn the_direction_is_that_of_the_launcher() {
    let mut world = world_of(&[pixels(500, 100)], ledge(|_, row| row < 50));
    let shooter = world.character_mut(0);
    (shooter.aim, shooter.facing) = (GroundAim::from_units(49152), Facing::Left);
    let direction = shooter.aim.direction(shooter.facing);
    assert_eq!(direction, Angle::from_degrees(180 + 45));
    world = play(play(world, FIRE, 1), Controls::NONE, 45);
    // Up and to the left at 46340 of 65536 a step, it gets to row 49 in step 71.
    let place = pixels(500, 100) + vector(-46340, -46340).times(71);
    assert_eq!(world.line_shots, [Some(Impact { place, met: Met::Land })]);
}
