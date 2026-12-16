//! What hitting something does to a character: land, bounce, slide on, or crash. Other characters
//! may be set going by it.
//!
//! Rules: specs/02-flight-and-contact.md; knocks and fall damage in specs/08-bodies-after-the-shot.md.

use crate::character::{Character, Facing, State};
use crate::fixed::Fixed;
use crate::obstacles::Obstacles;
use crate::sweep::Face;
use crate::vector::Vector;
use crate::world::Scene;

/// A jumper that still rises faster than this slides up along a wall instead of landing at it.
const RISING: Fixed = Fixed::from_pixels(-1);
/// Contacts this hard (plus one frame of gravity) can end a fall on the spot.
const HARD_LANDING_SPEED: Fixed = Fixed::from_pixels(8);
/// How many steps of speed above a harmless fall cost one point of health. The fall damage of the
/// rules says how many such steps there are in a pixel per frame.
const SPEED_PER_HEALTH_POINT: i32 = 18;
/// A fall is steep when it was never faster sideways than this part of its downward speed.
const STEEPNESS: i32 = 20;
/// Bodies that keep this much sideways speed after a contact tumble; slower ones slide.
const TUMBLE_SPEED: Fixed = Fixed::from_pixels(5);
/// Slower than this (26214) sideways, a contact does not turn the character round.
pub const TURNING_SPEED: Fixed = Fixed::ratio(4, 10);
/// A jumper that hits somebody's feet from at least this far below throws that character up.
const HEAD_BUTT_DEPTH: Fixed = Fixed::from_pixels(8);
/// Contacts leave the facing alone for this many frames after turning it, or a character bouncing
/// between two walls would flicker.
const TURN_PAUSE: i32 = 10;

/// Changes speed and state after touching land, or something as solid, with `face`. The character
/// is already at the place of contact.
pub fn respond(character: &mut Character, face: Face, obstacles: &Obstacles, scene: &Scene) {
    lose_grip(character);
    match character.state {
        State::Jumping | State::Falling => end_jump(character, face, obstacles, scene),
        State::Sliding | State::Tumbling | State::Blown | State::BlownOffWater => {
            crash(character, face, obstacles, scene)
        }
        _ => {
            rebound(character, face, obstacles, scene);
            turn_with_motion(character, scene);
        }
    }
}

/// Running into a character on its feet. Whoever has no control, or jumps from below, sets it going
/// and goes on as if nothing had been there. To all others it is like land.
pub fn run_into(
    mover: &mut Character,
    struck: &mut Character,
    struck_number: usize,
    struck_has_turn: bool,
    face: Face,
    obstacles: &Obstacles,
    scene: &Scene,
) {
    lose_grip(mover);
    match mover.state {
        State::Sliding | State::Tumbling | State::Blown | State::BlownOffWater => {
            knock(mover, struck, struck_has_turn);
            remember_contact_speed(mover);
            choose_flight_after_contact(mover, face, scene);
            turn_with_motion(mover, scene);
        }
        State::Jumping if is_right_below(mover, struck) => {
            struck.velocity = Vector::new(Fixed::ZERO, mover.velocity.y);
            struck.tumble();
        }
        // It bounces off somebody beside it, and does not land on that round shoulder.
        State::Jumping if face.is_side() => {
            respond(mover, face, &obstacles.without(struck_number), scene)
        }
        _ => respond(mover, face, obstacles, scene),
    }
}

/// The struck character takes over the way the other one moves, but only the sideways speed.
/// Whoever has the turn never tumbles for it.
fn knock(mover: &Character, struck: &mut Character, struck_has_turn: bool) {
    struck.velocity.x += mover.velocity.x;
    match mover.state {
        _ if struck_has_turn => struck.enter(State::Sliding),
        State::Tumbling => struck.tumble(),
        state => struck.enter(state),
    }
}

fn is_right_below(mover: &Character, struck: &Character) -> bool {
    let offset = mover.position - struck.position;
    offset.y > HEAD_BUTT_DEPTH && offset.x.divided_by(offset.y).abs() < Fixed::ONE
}

/// Any contact ends what a character was doing with its rope.
fn lose_grip(character: &mut Character) {
    character.end_shot();
    character.rope.end_by_contact();
    if character.state == State::RopeFall {
        character.tumble();
    }
}

/// Jumps and short falls end on their feet wherever there is ground.
fn end_jump(character: &mut Character, face: Face, obstacles: &Obstacles, scene: &Scene) {
    let supported = obstacles.support(character.position);
    let lands = match face {
        Face::Top => return character.stop(),
        Face::Bottom => supported || !scene.rules.landing_needs_support,
        Face::Left | Face::Right => supported && character.velocity.y > RISING,
    };
    if lands {
        character.land(character.velocity.y);
        character.stop();
        return;
    }
    rebound(character, face, obstacles, scene);
    if character.state == State::Falling {
        turn_with_motion(character, scene);
    }
}

/// Bodies without control bounce on as a slide or a tumble until they run out of speed.
fn crash(character: &mut Character, face: Face, obstacles: &Obstacles, scene: &Scene) {
    remember_contact_speed(character);
    if !face.is_side() {
        hurt_by_fall(character, scene);
    }
    if is_steep_hard_landing(character, scene) {
        character.stop();
        character.get_up_from_hard_landing();
        return;
    }
    rebound(character, face, obstacles, scene);
    choose_flight_after_contact(character, face, scene);
    turn_with_motion(character, scene);
}

fn remember_contact_speed(character: &mut Character) {
    let hardest = &mut character.hardest_contact;
    hardest.x = hardest.x.max(character.velocity.x.abs());
    hardest.y = hardest.y.max(character.velocity.y.abs());
}

/// What a fall costs grows with the speed above that of a harmless one. Only land hurts, never
/// another character.
fn hurt_by_fall(character: &mut Character, scene: &Scene) {
    let harmless = HARD_LANDING_SPEED + scene.rules.gravity - Fixed::from_units(1);
    let excess = character.velocity.y.abs() - harmless;
    if character.fall_hurt != 0 {
        let cost = Fixed::from_units(character.fall_hurt).scaled_by(excess).units();
        character.lose_health(cost.div_euclid(SPEED_PER_HEALTH_POINT) + 1);
    }
}

/// A fall straight down at high speed ends on the spot, without a bounce.
fn is_steep_hard_landing(character: &Character, scene: &Scene) -> bool {
    let downward = character.velocity.y;
    downward >= scene.rules.gravity + HARD_LANDING_SPEED
        && character.hardest_contact.x < downward.fraction_of(1, STEEPNESS).abs()
}

/// Fast bodies tumble on, slower ones slide. Bumping the head changes nothing.
fn choose_flight_after_contact(character: &mut Character, face: Face, scene: &Scene) {
    if face == Face::Top && !scene.rules.head_contact_changes_tumble {
        return;
    }
    let fast = character.velocity.x.abs() >= TUMBLE_SPEED;
    if !(fast && scene.rules.fast_contact_tumbles) {
        character.enter(State::Sliding);
    } else if character.state != State::Tumbling {
        character.tumble();
    }
}

/// The plain physical response, the same for every state but for one thing: a jumping character
/// bounces off small edges that the others step over.
fn rebound(character: &mut Character, face: Face, obstacles: &Obstacles, scene: &Scene) {
    let rules = scene.rules;
    let Vector { x, y } = character.velocity;
    if !face.is_side() {
        character.velocity =
            Vector::new(x.scaled_by(rules.friction), -y.scaled_by(rules.floor_bounce));
    } else if character.state == State::Jumping || !step_over_edge(character, obstacles, scene) {
        character.velocity =
            Vector::new(-x.scaled_by(rules.wall_bounce), y.scaled_by(rules.friction));
    }
    if character.velocity.x.abs() + character.velocity.y.abs() < rules.stop_threshold {
        character.stop();
    }
}

/// Goes on over (or under) an edge of one pixel. Returns whether that was possible.
fn step_over_edge(character: &mut Character, obstacles: &Obstacles, scene: &Scene) -> bool {
    let ahead = if character.velocity.x >= Fixed::ZERO { 1 } else { -1 };
    let over_and_under = [-1, 1].map(|down| character.position.offset_pixels(ahead, down));
    let Some(free) = over_and_under.into_iter().find(|&place| !obstacles.block(place)) else {
        return false;
    };
    character.position = free;
    character.velocity.x = character.velocity.x.scaled_by(scene.rules.step_friction());
    character.resting = false;
    true
}

/// Faces the way the character moves after a contact.
fn turn_with_motion(character: &mut Character, scene: &Scene) {
    if scene.frame.wrapping_sub(character.turned_by_contact_at) <= TURN_PAUSE {
        return;
    }
    if let Some(direction) = direction_of_motion(character) {
        character.facing = direction;
        character.turned_by_contact_at = scene.frame;
    }
}

/// The side a character clearly moves to, if any.
pub fn direction_of_motion(character: &Character) -> Option<Facing> {
    if character.velocity.x < -TURNING_SPEED {
        Some(Facing::Left)
    } else if character.velocity.x > TURNING_SPEED {
        Some(Facing::Right)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::ClockKind;
    use crate::controls::Orders;
    use crate::land::tests::{flat_floor, land_where};
    use crate::land::Land;
    use crate::obstacles::Bystander;
    use crate::rules::Rules;
    use crate::world::World;

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    /// A character in `state` at the given speed, in contact with the floor of [`flat_floor`].
    fn on_floor(state: State, velocity: Vector) -> Character {
        let mut character = Character::standing_at(vector(6553600, 11206655), Facing::Right);
        character.state = state;
        character.velocity = velocity;
        character
    }

    fn touch(character: &mut Character, face: Face, land: &Land) {
        let obstacles = Obstacles::from(character.position, land, &[]);
        let scene = Scene { frame: 100, land, rules: &Rules::default() };
        respond(character, face, &obstacles, &scene);
    }

    #[test]
    fn a_jump_lands_on_the_floor() {
        let mut jumper = on_floor(State::Jumping, vector(147465, 393216));
        touch(&mut jumper, Face::Bottom, &flat_floor());
        assert_eq!((jumper.state, jumper.velocity), (State::Landing, Vector::ZERO));
        assert_eq!(jumper.clock.unwrap().kind, ClockKind::LandLong);
    }

    #[test]
    fn a_jump_does_not_land_on_thin_air() {
        let mut jumper = on_floor(State::Jumping, vector(147465, 100000));
        touch(&mut jumper, Face::Bottom, &Land::empty(1000, 400));
        assert_eq!((jumper.state, jumper.velocity), (State::Jumping, vector(141565, 0)));
    }

    #[test]
    fn bumping_the_head_stops_a_jump_in_the_air() {
        let mut jumper = on_floor(State::Jumping, vector(147465, -200000));
        touch(&mut jumper, Face::Top, &flat_floor());
        assert_eq!((jumper.state, jumper.velocity), (State::Jumping, Vector::ZERO));
    }

    #[test]
    fn a_jumper_bounces_off_walls_while_rising() {
        let mut jumper = on_floor(State::Jumping, vector(147465, -65536));
        touch(&mut jumper, Face::Right, &flat_floor());
        // 147465 * 39321 / 65536 rounds down to 88477, and is negated after that.
        assert_eq!(jumper.velocity, vector(-88477, -62914));
        assert_eq!(jumper.state, State::Jumping);
    }

    #[test]
    fn a_slide_steps_over_an_edge_of_one_pixel() {
        let edge = land_where(|column, row| row >= 177 || (row == 176 && column >= 103));
        let mut slider = on_floor(State::Sliding, vector(100000, 0));
        touch(&mut slider, Face::Right, &edge);
        assert_eq!(slider.position, vector(6553600 + 65536, 11206655 - 65536));
        assert_eq!(slider.velocity, vector(89997, 0));
    }

    #[test]
    fn a_steep_hard_fall_ends_on_the_spot() {
        let falling_at = |x, y| {
            let mut faller = on_floor(State::Tumbling, vector(x, y));
            touch(&mut faller, Face::Bottom, &flat_floor());
            (faller.state, faller.hard_landing)
        };
        assert_eq!(falling_at(26999, 540016), (State::GettingUp, true));
        assert_eq!(falling_at(27000, 540016), (State::Sliding, false));
        assert_eq!(falling_at(0, 540015), (State::Sliding, false));
    }

    #[test]
    fn a_hard_fall_hurts() {
        // The worked example of specs/08, "Fall damage".
        let mut faller = on_floor(State::Blown, vector(86002, 676304));
        (faller.fall_hurt, faller.health) = (50, 18);
        let health_after = |change: fn(&mut Character), face| {
            let mut faller = faller.clone();
            change(&mut faller);
            touch(&mut faller, face, &flat_floor());
            faller.health
        };
        assert_eq!(health_after(|_| {}, Face::Bottom), 12);
        assert_eq!(health_after(|faller| faller.health = 5, Face::Bottom), 0);
        assert_eq!(health_after(|faller| faller.fall_hurt = 0, Face::Bottom), 18);
        assert_eq!(health_after(|faller| faller.state = State::Falling, Face::Bottom), 18);
        assert_eq!(health_after(|_| {}, Face::Right), 18);
        assert_eq!(health_after(|faller| faller.velocity.y = -faller.velocity.y, Face::Top), 12);
        assert_eq!(
            health_after(|faller| faller.velocity.y = Fixed::from_units(540015), Face::Bottom),
            17
        );
        assert_eq!(
            health_after(|faller| faller.velocity.y = Fixed::from_units(540014), Face::Bottom),
            18
        );

        touch(&mut faller, Face::Bottom, &flat_floor());
        assert_eq!((faller.state, faller.velocity), (State::Sliding, vector(82561, 0)));
    }

    #[test]
    fn fast_contacts_tumble_and_slow_ones_slide() {
        let state_after = |speed| {
            let mut body = on_floor(State::Blown, vector(speed, 1000));
            touch(&mut body, Face::Bottom, &flat_floor());
            body.state
        };
        assert_eq!(state_after(400000), State::Tumbling);
        assert_eq!(state_after(300000), State::Sliding);
    }

    #[test]
    fn a_contact_is_the_same_after_a_skim_as_after_a_blast() {
        let after = |state, face, velocity| {
            let mut body = on_floor(state, velocity);
            body.fall_hurt = 50;
            touch(&mut body, face, &flat_floor());
            body
        };
        // Sideways and fast, a slower one that hurts, and a steep hard landing.
        for velocity in [vector(400000, 1000), vector(86002, 676304), vector(0, 676304)] {
            for face in [Face::Left, Face::Right, Face::Bottom] {
                let skimmer = after(State::BlownOffWater, face, velocity);
                assert_ne!(skimmer.state, State::BlownOffWater);
                assert_eq!(skimmer, after(State::Blown, face, velocity));
            }
        }
        let bumped = after(State::BlownOffWater, Face::Top, vector(400000, -1000));
        assert_eq!(bumped.state, State::BlownOffWater);
    }

    #[test]
    fn slow_bounces_stop() {
        let mut slider = on_floor(State::Sliding, vector(27000, 15728));
        touch(&mut slider, Face::Bottom, &flat_floor());
        assert_eq!(slider.velocity, Vector::ZERO);
    }

    #[test]
    fn a_contact_turns_the_character_unless_one_just_did() {
        let facing_after = |turned_at| {
            let mut slider = on_floor(State::Sliding, vector(-100000, 0));
            slider.turned_by_contact_at = turned_at;
            touch(&mut slider, Face::Bottom, &flat_floor());
            (slider.facing, slider.turned_by_contact_at)
        };
        assert_eq!(facing_after(90), (Facing::Right, 90));
        assert_eq!(facing_after(89), (Facing::Left, 100));
    }

    const FLOOR: i32 = 11206655;

    fn body(state: State, position: Vector, velocity: Vector) -> Character {
        let mut body = Character::standing_at(position, Facing::Right);
        (body.state, body.velocity) = (state, velocity);
        body
    }

    /// One frame over `land`, in which the character with this number has the turn, if any.
    fn after_a_frame(land: Land, characters: &[Character], player: Option<usize>) -> World {
        let mut orders = vec![Orders::default(); characters.len()];
        if let Some(player) = player {
            orders[player].situation.has_turn = true;
        }
        World::new(Rules::default(), land, characters.to_vec()).advance(&orders)
    }

    /// The worked example of specs/08, "Knock": the slide first touches the floor and then runs
    /// into somebody.
    fn slide_into_stander() -> (Character, Character) {
        let slider = body(State::Sliding, vector(13107200, FLOOR), vector(-65613, 0));
        let stander = body(State::Standing, vector(190 * 65536, FLOOR), Vector::ZERO);
        (slider, stander)
    }

    #[test]
    fn a_slide_takes_somebody_along() {
        let (slider, stander) = slide_into_stander();
        let world = after_a_frame(flat_floor(), &[stander.clone(), slider], None);
        let (struck, mover) = (world.character(0), world.character(1));
        assert_eq!((struck.state, struck.velocity), (State::Sliding, vector(-62988, 0)));
        assert_eq!((struck.position, struck.health), (stander.position, 100));
        assert_eq!((mover.state, mover.velocity), (State::Sliding, vector(-62988, 0)));
        assert_eq!(mover.hardest_contact, vector(65613, 15728));
        // The struck character has changed its group, and the list with it.
        assert_eq!((struck.list_position, mover.list_position), (2, 1));
    }

    #[test]
    fn a_slide_goes_on_after_the_floor_and_a_knock_in_one_frame() {
        let (slider, stander) = slide_into_stander();
        let world = after_a_frame(flat_floor(), &[stander, slider], None);
        // The floor is touched at column 199 with 77 / 65536 of the frame left, and the stander right
        // after that. The rest of the way is -62988 * 77 / 65536, rounded down to -75.
        assert_eq!(world.character(1).position, vector(199 * 65536 - 75, FLOOR));
    }

    #[test]
    fn one_character_can_set_several_going_in_a_frame() {
        let in_air = |column| vector(column * 65536, 100 * 65536);
        let standers = [189, 180].map(|column| body(State::Standing, in_air(column), Vector::ZERO));
        let mover = body(State::Blown, in_air(200), vector(-20 * 65536, 0));
        let land = land_where(|column, row| row >= 107 && column < 194);
        let [near, far] = standers;
        let world = after_a_frame(land, &[near, far, mover], None);
        // The first knock turns the mover into a tumbler, and that is what the second one passes on.
        let struck = [0, 1].map(|number| world.character(number));
        assert_eq!(struck.map(|struck| struck.state), [State::Blown, State::Tumbling]);
        assert!(struck.iter().all(|struck| struck.velocity == vector(-20 * 65536, 0)));
        // Contacts at columns 198 and 189, after 6553 and then 32767 / 65536 of the time left. That
        // leaves 29493 / 65536 of the frame, and every part of the way rounds down.
        let mover = world.character(2);
        assert_eq!(mover.position, vector(189 * 65536 - 20 * 29493, 100 * 65536 + 15727));
        assert_eq!(mover.velocity, vector(-20 * 65536, 15728));
    }

    #[test]
    fn somebody_who_stays_put_counts_as_a_contact_like_land() {
        let in_air = |column| vector(column * 65536, 100 * 65536);
        let standers = [190, 210].map(|column| body(State::Standing, in_air(column), Vector::ZERO));
        let jumper = body(State::Jumping, in_air(200), vector(20 * 65536, 0));
        let land = land_where(|column, row| row >= 107 && !(195..=205).contains(&column));
        let [left, right] = standers;
        let world = after_a_frame(land, &[left, right, jumper], None);
        // Thrown back at column 201 and again at 199, it loses the rest of the frame there. Its speed
        // is 1310720, then 786420, then 471844.8, which rounds away from 0 here.
        let jumper = world.character(2);
        assert_eq!((jumper.state, jumper.position.x.units()), (State::Jumping, 199 * 65536));
        assert_eq!(jumper.velocity.x.units(), 471845);
    }

    #[test]
    fn a_jumper_does_not_land_on_the_shoulder_of_somebody_beside_it() {
        // Both stand 6 rows lower. At 8 columns the outlines are just apart there, and one row lower
        // they touch, as ground under the jumper would.
        let standers =
            [190, 210].map(|column| body(State::Standing, at(column, 106), Vector::ZERO));
        let jumper = body(State::Jumping, at(200, 100), vector(20 * 65536, 0));
        let land = land_where(|column, row| row >= 113 && !(192..=208).contains(&column));
        let [left, right] = standers;
        let world = after_a_frame(land, &[left, right, jumper], None);
        // Thrown back at column 202 and, in the same frame, at 198, which is the second contact.
        let jumper = world.character(2);
        assert_eq!((jumper.state, jumper.position.x.units()), (State::Jumping, 198 * 65536));
        assert_eq!(jumper.velocity.x.units(), 471845);
        for number in [0, 1] {
            let struck = world.character(number);
            assert_eq!((struck.state, struck.velocity), (State::Standing, Vector::ZERO));
        }
    }

    #[test]
    fn a_jumper_beside_somebody_still_lands_on_land() {
        let place = at(192, 100);
        let stander = Bystander { number: 0, position: at(200, 106) };
        let after = |land: &Land| {
            let obstacles = Obstacles::from(place, land, &[stander]);
            let scene = Scene { frame: 100, land, rules: &Rules::default() };
            let mut jumper = body(State::Jumping, place, vector(400000, 0));
            let mut struck = body(State::Standing, stander.position, Vector::ZERO);
            run_into(&mut jumper, &mut struck, 0, false, Face::Right, &obstacles, &scene);
            (jumper.state, jumper.velocity.x.units())
        };
        assert_eq!(after(&land_where(|_, row| row >= 107)), (State::Landing, 0));
        assert_eq!(after(&land_where(|_, row| row >= 113)), (State::Jumping, -239996));
    }

    fn at(column: i32, row: i32) -> Vector {
        Vector::ZERO.offset_pixels(column, row)
    }

    #[test]
    fn whoever_moves_after_the_mover_goes_along_at_once() {
        let (slider, stander) = slide_into_stander();
        let world = after_a_frame(flat_floor(), &[slider, stander.clone()], None);
        let struck = world.character(1);
        // Its own contact with the floor has taken some of the speed already.
        assert_eq!(
            struck.velocity.x,
            Fixed::from_units(-62988).scaled_by(Rules::default().friction)
        );
        assert!(struck.position.x < stander.position.x);
    }

    #[test]
    fn the_struck_character_moves_like_the_mover_unless_it_has_the_turn() {
        let struck_state = |state, player| {
            let mover = body(state, vector(13107200, 100 * 65536), vector(-400000, 0));
            let stander = body(State::Standing, vector(189 * 65536, 100 * 65536), Vector::ZERO);
            let land = land_where(|column, row| row >= 107 && column < 193);
            let world = after_a_frame(land, &[stander, mover], player);
            assert_eq!(world.character(1).velocity, vector(-400000, 15728), "the mover goes on");
            assert_eq!(world.character(0).velocity, vector(-400000, 0));
            world.character(0).state
        };
        for (state, expected) in [
            (State::Tumbling, State::Tumbling),
            (State::Blown, State::Blown),
            (State::BlownOffWater, State::BlownOffWater),
            (State::RopeFall, State::Tumbling),
            (State::Sliding, State::Sliding),
        ] {
            assert_eq!(struck_state(state, None), expected);
            assert_eq!(struck_state(state, Some(1)), expected);
            assert_eq!(struck_state(state, Some(0)), State::Sliding);
        }
    }

    #[test]
    fn characters_in_flight_pass_through_each_other() {
        let mover = body(State::Tumbling, vector(13107200, 6553600), vector(-400000, 0));
        let other = body(State::Jumping, vector(189 * 65536, 6553600), vector(0, -100000));
        let world = after_a_frame(flat_floor(), &[mover, other], None);
        assert_eq!(world.character(0).position.x, Fixed::from_units(13107200 - 400000));
        assert_eq!(world.character(1).velocity, vector(0, -100000 + 15728));
    }

    #[test]
    fn a_jump_from_below_throws_somebody_up() {
        // The stander has its feet on the very end of a ledge, the jumper comes up past it.
        let ledge = || land_where(|column, row| row >= 107 && column <= 98);
        let stander = body(State::Standing, vector(6553600, 6553600), Vector::ZERO);
        let jump_at = |column, row| {
            let place = Vector::ZERO.offset_pixels(column, row);
            let jumper = body(State::Jumping, place, vector(0, -280000));
            let world = after_a_frame(ledge(), &[stander.clone(), jumper], None);
            (world.character(0).clone(), world.character(1).clone())
        };
        let (struck, jumper) = jump_at(104, 118);
        assert_eq!((struck.state, struck.velocity), (State::Tumbling, vector(0, -280000 + 15728)));
        assert_eq!((jumper.state, jumper.velocity), (State::Jumping, struck.velocity));
    }

    #[test]
    fn a_jump_goes_on_after_throwing_two_characters_up() {
        // Two standers on the ends of two ledges, and the jumper comes up through the gap.
        let land = land_where(|column, row| row >= 107 && !(95..=105).contains(&column));
        let stander =
            |column: i32| body(State::Standing, vector(column * 65536, 100 * 65536), Vector::ZERO);
        let jumper = body(State::Jumping, vector(100 * 65536, 118 * 65536), vector(0, -280000));
        let world = after_a_frame(land, &[stander(96), stander(104), jumper], None);
        for struck in [0, 1].map(|number| world.character(number)) {
            assert_eq!((struck.state, struck.velocity), (State::Tumbling, vector(0, -264272)));
        }
        // Both are touched from row 116, with 33032 / 65536 of the frame left for -264272.
        let jumper = world.character(2);
        assert_eq!(jumper.position, vector(100 * 65536, 116 * 65536 - 133201));
        assert_eq!((jumper.state, jumper.velocity), (State::Jumping, vector(0, -264272)));
    }

    #[test]
    fn a_jumper_bounces_off_somebody_beside_it() {
        let stander = body(State::Standing, vector(13107200, FLOOR), Vector::ZERO);
        let jumper =
            body(State::Jumping, vector(188 * 65536, 160 * 65536), vector(400000, -100000));
        let world = after_a_frame(flat_floor(), &[stander.clone(), jumper], None);
        // 400000 * 39321 / 65536 rounds down to 239996.
        assert_eq!(world.character(1).velocity.x, Fixed::from_units(-239996));
        assert_eq!(
            (world.character(0).state, world.character(0).velocity),
            (State::Standing, Vector::ZERO)
        );
    }

    #[test]
    fn a_faller_can_land_and_stay_on_somebodys_head() {
        let stander = body(State::Standing, vector(13107200, FLOOR), Vector::ZERO);
        let faller = body(State::Falling, vector(13107200, 140 * 65536), Vector::ZERO);
        let mut world = World::new(Rules::default(), flat_floor(), vec![stander, faller]);
        for _ in 0..60 {
            world = world.advance(&[Orders::default(); 2]);
        }
        let (below, above) = (world.character(0), world.character(1));
        assert_eq!((above.state, above.position.y.pixel()), (State::Standing, 154));
        assert_eq!((above.health, below.health, below.velocity), (100, 100, Vector::ZERO));
    }
}
