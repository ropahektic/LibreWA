//! The first part of a frame: gravity, the move, and coming to rest. On the rope, the swing takes
//! the place of gravity and the move.
//!
//! Rules: specs/02-flight-and-contact.md.

use crate::angle::FULL_TURN_LENGTH;
use crate::bodies::Bodies;
use crate::character::{Character, Group, State};
use crate::contact;
use crate::controls::Orders;
use crate::fixed::Fixed;
use crate::obstacles::{Bystander, Obstacle, Obstacles};
use crate::rope::swing::swing;
use crate::sweep::{move_until_contact, MAX_CONTACTS_PER_FRAME};
use crate::vector::Vector;
use crate::water;
use crate::world::Scene;

/// A resting body is looked at again every this many frames, in case its ground is gone.
const WAKE_INTERVAL: i32 = 13;
/// In flight a character looks like a rolling ball of 16 pixels radius.
const BALL_CIRCUMFERENCE: Fixed = Fixed::from_pixels(16).scaled_by(FULL_TURN_LENGTH);

/// Moves the character with this number through one frame. It may run into others and set them
/// going. Of the `orders` only those who have the turn matter here.
pub fn fly(bodies: &mut Bodies, number: usize, orders: &[Orders], scene: &Scene) {
    let bystanders = bodies.bystanders(number);
    let character = &mut bodies.characters[number];
    let stays_at_rest = character.resting && !character.is_moving();
    if stays_at_rest && !is_wake_up_frame(character.list_position, scene) {
        return;
    }
    character.resting = false;
    character.gravity_applied = false;
    let was_in_water = std::mem::take(&mut character.in_water);

    if let Some(mut chain) = character.rope.chain.take() {
        swing(character, &mut chain, &bystanders, scene);
        character.rope.chain = Some(chain);
    } else if character.state == State::Drowning {
        // Nothing is in the way of the drowning any more, and their figure no longer turns.
        sink(character);
        character.position = character.position.saturating_add(character.velocity);
    } else {
        sink_or_fall(character, was_in_water, &bystanders, scene);
        travel(bodies, number, orders, scene);
        roll(&mut bodies.characters[number]);
    }

    let bystanders = bodies.bystanders(number);
    let character = &mut bodies.characters[number];
    stop_at_kill_line(character, scene);
    character.velocity = character.velocity.limited_to(scene.rules.speed_cap);

    let obstacles = Obstacles::from(character.position, scene.land, &bystanders);
    if character.velocity.is_zero() && obstacles.support(character.position) {
        character.gravity_applied = false;
    }
    character.resting = !character.is_moving();
}

/// Whether the body at this place in the list is looked at in this frame even if it rests.
pub(crate) fn is_wake_up_frame(list_position: i32, scene: &Scene) -> bool {
    scene.frame.wrapping_add(list_position) % WAKE_INTERVAL == 0
}

/// Below its line, water takes the place of gravity, unless the character has just come in and skips
/// off it.
fn sink_or_fall(
    character: &mut Character,
    was_in_water: bool,
    bystanders: &[Bystander],
    scene: &Scene,
) {
    let under_water = character.position.y.pixel() > scene.rules.water_row;
    if under_water && (was_in_water || !skim(character, bystanders, scene)) {
        sink(character);
    } else {
        fall(character, &Obstacles::from(character.position, scene.land, bystanders), scene);
    }
}

fn sink(character: &mut Character) {
    character.velocity = water::sunk(character.velocity, character.water_damping);
    character.in_water = true;
}

/// Puts a character that comes in fast and flat back on the surface, if there is room for it.
/// Returns whether it did.
fn skim(character: &mut Character, bystanders: &[Bystander], scene: &Scene) -> bool {
    let Some(velocity) = water::skimmed(character.velocity, character.skim_factor) else {
        return false;
    };
    let surface = Vector::new(character.position.x, Fixed::from_pixels(scene.rules.water_row));
    if Obstacles::from(character.position, scene.land, bystanders).block(surface) {
        return false;
    }
    (character.position, character.velocity) = (surface, velocity);
    true
}

/// Gravity pulls on everything except a body that stands still on the ground or on somebody's head.
fn fall(character: &mut Character, obstacles: &Obstacles, scene: &Scene) {
    let held_by_ground = character.velocity.is_zero() && obstacles.support(character.position);
    character.gravity_applied = !held_by_ground;
    if !held_by_ground {
        character.velocity.y += scene.rules.gravity;
    }
}

/// Covers the frame's distance. After a contact, the rest of the frame goes on at the new speed.
/// Setting somebody going does not count as one, however many it happens to: they are out of the
/// way from then on, so this comes to an end.
fn travel(bodies: &mut Bodies, number: usize, orders: &[Orders], scene: &Scene) {
    let mut time_left = Fixed::ONE;
    let mut contacts = 0;
    while contacts < MAX_CONTACTS_PER_FRAME {
        let bystanders = bodies.bystanders(number);
        let character = &mut bodies.characters[number];
        let obstacles = Obstacles::from(character.position, scene.land, &bystanders);
        let (position, velocity) = (&mut character.position, character.velocity);
        let obstacle_at = |place| obstacles.at(place);
        let Some((face, obstacle)) =
            move_until_contact(position, velocity, &mut time_left, obstacle_at)
        else {
            return;
        };
        match obstacle {
            Obstacle::Land => {
                contact::respond(character, face, &obstacles, scene);
                bodies.regroup(number);
                contacts += 1;
            }
            Obstacle::Character(struck) => {
                let has_turn = orders[struck].situation.has_turn;
                let (mover, other) = bodies.pair_mut(number, struck);
                contact::run_into(mover, other, has_turn, face, &obstacles, scene);
                let was_set_going = other.state.group() == Group::Flying;
                bodies.regroup(number);
                bodies.regroup(struck);
                contacts += usize::from(!was_set_going);
            }
        }
    }
}

/// Turns the figure like a ball that rolls along at the character's speed. A body that mostly rises
/// or falls still spins a little, so that it does not hang stiffly in the air.
fn roll(character: &mut Character) {
    let Vector { x, y } = character.velocity;
    let least = y.abs().fraction_of(1, 3);
    let rolling_speed = if x.abs() >= least {
        x
    } else if x < Fixed::ZERO {
        -least
    } else {
        least
    };
    character.rotation = character.rotation.turned_by(rolling_speed.divided_by(BALL_CIRCUMFERENCE));
}

/// Whoever gets to the kill line without having been in the water is held there. Those who sank to it
/// go on past it.
fn stop_at_kill_line(character: &mut Character, scene: &Scene) {
    if !character.in_water && character.position.y.pixel() >= scene.rules.kill_row {
        character.position.y = Fixed::from_pixels(scene.rules.kill_row);
        character.in_water = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::angle::Angle;
    use crate::character::Facing;
    use crate::land::tests::{flat_floor, land_where};
    use crate::land::Land;
    use crate::rope::chain::Chain;
    use crate::rules::Rules;

    const FLOOR: i32 = 11206655;

    fn at(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    fn fly_over_floor(character: &mut Character, frame: i32) {
        let (land, rules) = (flat_floor(), Rules::default());
        fly_alone(character, &Scene { frame, land: &land, rules: &rules });
    }

    fn fly_alone(character: &mut Character, scene: &Scene) {
        let list_position = character.list_position;
        let mut bodies = Bodies::new(vec![character.clone()]);
        bodies.characters[0].list_position = list_position;
        fly(&mut bodies, 0, &[Orders::default()], scene);
        *character = bodies.characters.remove(0);
    }

    /// Below row 100 is water in these tests, and it leaves 50000 / 65536 of a character's speed.
    const WATER_ROW: i32 = 100;

    /// A falling character at 100.0 pixels from the left, and at `y`.
    fn above_or_in_water(y: i32, velocity: Vector) -> Character {
        let mut faller = Character::standing_at(at(6553600, y), Facing::Right);
        (faller.state, faller.velocity) = (State::Falling, velocity);
        faller.water_damping = Fixed::from_units(50000);
        faller
    }

    /// One frame over a kill line in row 300.
    fn flown_over_water(mut character: Character, land: &Land) -> Character {
        let rules = Rules { water_row: WATER_ROW, kill_row: 300, ..Rules::default() };
        fly_alone(&mut character, &Scene { frame: 1, land, rules: &rules });
        character
    }

    #[test]
    fn the_water_begins_one_row_below_its_line() {
        let open = Land::empty(1000, 400);
        // The last place in row 100, and the first one in row 101.
        let (dry, wet) = (101 * 65536 - 1, 101 * 65536);
        let faller = flown_over_water(above_or_in_water(dry, at(65536, 0)), &open);
        assert_eq!((faller.in_water, faller.gravity_applied), (false, true));
        assert_eq!(faller.velocity, at(65536, 15728));

        let sinker = flown_over_water(above_or_in_water(wet, at(65536, 65536)), &open);
        assert_eq!((sinker.in_water, sinker.gravity_applied), (true, false));
        assert_eq!(sinker.velocity, at(50000, 50000 + 19660));
        assert_eq!(sinker.position, at(6553600 + 50000, wet + 69660));
    }

    #[test]
    fn every_pass_finds_out_anew_whether_it_is_in_water() {
        let mut faller = above_or_in_water(90 * 65536, Vector::ZERO);
        faller.in_water = true;
        let faller = flown_over_water(faller, &Land::empty(1000, 400));
        assert_eq!((faller.in_water, faller.gravity_applied), (false, true));
        assert_eq!(faller.velocity, at(0, 15728));
    }

    /// Somebody who was thrown upward on entering the water can come out of it again (question 51).
    #[test]
    fn the_drowning_sink_even_above_the_water_line() {
        let faller = above_or_in_water(90 * 65536, at(0, -100000));
        let drowning = Character { state: State::Drowning, in_water: true, ..faller };
        let drowning = flown_over_water(drowning, &Land::empty(1000, 400));
        // -100000 * 50000 / 65536 is -76293.9 and rounds down.
        assert_eq!(drowning.velocity, at(0, -76294 + 19660));
        assert_eq!((drowning.in_water, drowning.gravity_applied), (true, false));
    }

    #[test]
    fn the_rope_holds_under_water_too() {
        let anchor = Vector::ZERO.offset_pixels(100, 50);
        let mut swinger = above_or_in_water(150 * 65536, Vector::ZERO);
        swinger.state = State::Rope;
        swinger.rope.chain = Chain::straight(anchor, Fixed::from_pixels(100), Angle::HALF_TURN);
        let swinger = flown_over_water(swinger, &Land::empty(1000, 400));
        assert_eq!((swinger.in_water, swinger.gravity_applied), (false, true));
        assert_eq!(swinger.position, at(6553600, 150 * 65536));
    }

    #[test]
    fn a_fast_flat_character_skips_off_the_water() {
        let open = Land::empty(1000, 400);
        // Nobody has given the skim factor yet; 40000 is made up. 10 pixels a frame make 400000.
        let coming_in = |y| {
            let faller = above_or_in_water(101 * 65536 + 5, at(655360, y));
            Character { skim_factor: Fixed::from_units(40000), ..faller }
        };
        let skimming = flown_over_water(coming_in(133333), &open);
        // 655360 * 52428 / 65536, and gravity right after the turn upward.
        assert_eq!(skimming.velocity, at(524280, -133333 + 15728));
        assert_eq!(skimming.position, at(6553600 + 524280, WATER_ROW * 65536 - 117605));
        assert_eq!((skimming.in_water, skimming.gravity_applied), (false, true));

        // 133334 * 50000 / 65536 rounds down to 101725.
        let sinking = at(500000, 101725 + 19660);
        assert_eq!(flown_over_water(coming_in(133334), &open).velocity, sinking);

        // Those who do not skip: one that was in the water already, one that would hit its head on
        // row 91 up there, and one without a skim factor.
        let sinking = at(500000, 19660);
        let wet = Character { in_water: true, ..coming_in(0) };
        assert_eq!(flown_over_water(wet, &open).velocity, sinking);
        let ceiling = land_where(|_, row| row == 91);
        assert_eq!(flown_over_water(coming_in(0), &ceiling).velocity, sinking);
        let heavy = above_or_in_water(101 * 65536, at(655360, 0));
        assert_eq!(flown_over_water(heavy, &open).velocity, sinking);
    }

    #[test]
    fn the_kill_line_holds_only_those_who_come_from_the_air() {
        let open = Land::empty(1000, 400);
        let rules = Rules { water_row: WATER_ROW, kill_row: 110, ..Rules::default() };
        let scene = Scene { frame: 1, land: &open, rules: &rules };
        let mut faller = above_or_in_water(100 * 65536, at(0, 655360));
        fly_alone(&mut faller, &scene);
        assert_eq!((faller.position.y.units(), faller.in_water), (110 * 65536, true));
        assert_eq!(faller.velocity, at(0, 655360 + 15728));

        let mut sinker = above_or_in_water(110 * 65536 - 1, Vector::ZERO);
        fly_alone(&mut sinker, &scene);
        assert_eq!((sinker.position.y.units(), sinker.in_water), (110 * 65536 - 1 + 19660, true));
    }

    #[test]
    fn a_slide_loses_speed_to_friction() {
        let mut slider = Character::standing_at(at(40763392, FLOOR), Facing::Right);
        slider.state = State::Sliding;
        slider.velocity = at(199580, 0);
        fly_over_floor(&mut slider, 1);
        assert_eq!(slider.position, at(40957609, FLOOR));
        assert_eq!(slider.velocity, at(191595, 0));
        assert_eq!(slider.state, State::Sliding);
    }

    #[test]
    fn a_standing_character_comes_to_rest_and_stays_there() {
        let start = at(6553600, FLOOR);
        let mut character = Character::standing_at(start, Facing::Right);
        fly_over_floor(&mut character, 1);
        assert!(character.resting && !character.is_moving());
        assert_eq!(character.position, start);
    }

    #[test]
    fn a_resting_body_notices_missing_ground_only_on_its_wake_up_frame() {
        let mut character = Character::standing_at(at(6553600, 6553600), Facing::Right);
        character.resting = true;
        character.list_position = 3;
        fly_over_floor(&mut character, 22);
        assert!(character.resting);
        fly_over_floor(&mut character, 23);
        assert!(!character.resting);
        assert_eq!(character.velocity, at(0, 15728));
    }

    #[test]
    fn the_figure_rolls_with_its_speed() {
        let turn_at = |x, y| {
            let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
            character.velocity = at(x, y);
            roll(&mut character);
            character.rotation.units()
        };
        assert_eq!(BALL_CIRCUMFERENCE, Fixed::from_units(6588384));
        assert_eq!(turn_at(199860, 30826), 1988);
        assert_eq!(turn_at(0, 31456), 104);
        assert_eq!(turn_at(-27796, -376701), -1249);
    }

    #[test]
    fn speed_is_capped_after_the_move() {
        let mut character = Character::standing_at(at(6553600, 0), Facing::Right);
        character.state = State::Blown;
        character.velocity = at(-3000000, 0);
        fly_over_floor(&mut character, 1);
        assert_eq!(character.position.x, Fixed::from_units(6553600 - 3000000));
        assert_eq!(character.velocity.x, Fixed::from_units(-2097152));
    }
}
