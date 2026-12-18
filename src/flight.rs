//! The first part of a frame: gravity, the move, and coming to rest. On the rope, the swing takes
//! the place of gravity and the move.
//!
//! Rules: specs/02-flight-and-contact.md.

use crate::angle::FULL_TURN_LENGTH;
use crate::bodies::Bodies;
use crate::boxes;
use crate::character::{Character, State};
use crate::contact::{self, Around, Blow};
use crate::controls::Orders;
use crate::fixed::Fixed;
use crate::glider;
use crate::obstacles::{Bystander, Obstacle, Obstacles};
use crate::rope::keys::lose_hold;
use crate::rope::swing::swing;
use crate::sweep::{move_until_contact, Face, MAX_CONTACTS_PER_FRAME};
use crate::vector::Vector;
use crate::water;
use crate::world::Scene;

/// What came of the flight of one character.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flown {
    /// How many others it knocked.
    pub knocks: i32,
    /// How many of its contacts were heard.
    pub sounds: i32,
    /// The boxes it took, by their places in the scene's list.
    pub boxes: Vec<usize>,
}

/// A resting body is looked at again every this many frames, in case its ground is gone.
const WAKE_INTERVAL: i32 = 13;
/// In flight a character looks like a rolling ball of 16 pixels radius.
const BALL_CIRCUMFERENCE: Fixed = Fixed::from_pixels(16).scaled_by(FULL_TURN_LENGTH);

/// Moves the character with this number through one frame. It may run into others and set them
/// going, and take boxes. Of the `orders` only those who have the turn matter here.
pub fn fly(bodies: &mut Bodies, number: usize, orders: &[Orders], scene: &Scene) -> Flown {
    let bystanders = bodies.bystanders(number);
    let character = &mut bodies.characters[number];
    let stays_at_rest = character.resting && !character.is_moving();
    if stays_at_rest && !is_wake_up_frame(character.place_in_order, scene) {
        return Flown::default();
    }
    let mut flown = Flown::default();
    character.resting = false;
    character.gravity_applied = false;
    let was_in_water = std::mem::take(&mut character.in_water);

    if was_in_water {
        // Water never gives anybody back, and nothing is in the way of the drowning any more.
        sink(character);
        character.position = character.position.saturating_add(character.velocity);
        roll(character);
    } else if is_below_water_line(character, scene) && !skim(character, &bystanders, scene) {
        sink(character);
        flown = travel(bodies, number, orders, scene);
        roll(&mut bodies.characters[number]);
    } else if let Some(mut chain) = character.rope.chain.take() {
        swing(character, &mut chain, &bystanders, scene);
        character.rope.chain = Some(chain);
    } else {
        fall(character, &Obstacles::in_scene(character.position, scene, &bystanders), scene);
        bodies.regroup(number);
        flown = travel(bodies, number, orders, scene);
        roll(&mut bodies.characters[number]);
    }

    let bystanders = bodies.bystanders(number);
    let character = &mut bodies.characters[number];
    stop_at_kill_line(character, scene);
    character.velocity = character.velocity.limited_to(scene.rules.speed_cap);

    let mut obstacles = Obstacles::in_scene(character.position, scene, &bystanders);
    flown.boxes.iter().for_each(|&index| obstacles.remove_box(index));
    if character.velocity.is_zero() && obstacles.support(character.position) {
        character.gravity_applied = false;
    }
    character.resting = !character.is_moving();
    flown
}

/// Whether the body at this place in the movement order is looked at in this frame even if it rests.
pub(crate) fn is_wake_up_frame(place_in_order: i32, scene: &Scene) -> bool {
    scene.frame.wrapping_add(place_in_order) % WAKE_INTERVAL == 0
}

fn is_below_water_line(character: &Character, scene: &Scene) -> bool {
    character.position.y.pixel() > scene.rules.water_row
}

/// In water, this takes the place of gravity.
fn sink(character: &mut Character) {
    character.velocity = water::sunk(character.velocity, character.water_damping);
    character.in_water = true;
}

/// Puts a character that comes in fast and flat back on the surface, if there is room for it, and
/// tears it off its rope. Returns whether it did.
fn skim(character: &mut Character, bystanders: &[Bystander], scene: &Scene) -> bool {
    let Some(velocity) = water::skimmed(character.velocity, water::CHARACTER_SKIM) else {
        return false;
    };
    let surface = Vector::new(character.position.x, Fixed::from_pixels(scene.rules.water_row));
    if Obstacles::in_scene(character.position, scene, bystanders).block(surface) {
        return false;
    }
    (character.position, character.velocity) = (surface, velocity);
    if character.state == State::Rope {
        lose_hold(character, scene.rules);
    }
    character.enter(State::Skimmed);
    true
}

/// Gravity pulls on everything except a body that stands still on the ground or on somebody's head.
fn fall(character: &mut Character, obstacles: &Obstacles, scene: &Scene) {
    let held_by_ground = character.velocity.is_zero() && obstacles.support(character.position);
    character.gravity_applied = !held_by_ground;
    if !held_by_ground {
        character.velocity.y += scene.rules.gravity;
        if character.state == State::Gliding {
            glider::feel_air(character, obstacles, scene.rules);
        }
    }
}

/// Covers the frame's distance. After a contact, the rest of the frame goes on at the new speed.
/// Setting somebody going does not count as one, however many it happens to: they are out of the
/// way from then on, so this comes to an end. Returns how many were knocked.
fn travel(bodies: &mut Bodies, number: usize, orders: &[Orders], scene: &Scene) -> Flown {
    let mut time_left = Fixed::ONE;
    let (mut contacts, mut flown) = (0, Flown::default());
    while contacts < MAX_CONTACTS_PER_FRAME {
        let bystanders = bodies.bystanders(number);
        let character = &mut bodies.characters[number];
        let mut obstacles = Obstacles::in_scene(character.position, scene, &bystanders);
        flown.boxes.iter().for_each(|&index| obstacles.remove_box(index));
        let takes_boxes = boxes::picks_up(character, orders[number].situation.has_turn);
        let (position, velocity) = (&mut character.position, character.velocity);
        let obstacle_at = |place| obstacles.at(place);
        let Some((face, obstacle)) =
            move_until_contact(position, velocity, &mut time_left, obstacle_at)
        else {
            break;
        };
        let mut around = Around { obstacles, scene, blows: Vec::new() };
        let before = (character.state, character.velocity);
        let counts = match obstacle {
            // The box is gone, and the move goes on as if nothing had been there.
            Obstacle::Box(index) if takes_boxes => {
                flown.boxes.push(index);
                true
            }
            Obstacle::Land | Obstacle::Keg | Obstacle::Box(_) => {
                contact::respond(character, face, &mut around);
                flown.sounds += i32::from(is_heard(character, before, face, true));
                true
            }
            Obstacle::Character(struck) => {
                let knocks = contact::run_into(character, struck, face, &mut around);
                flown.sounds += i32::from(is_heard(character, before, face, false));
                !knocks
            }
        };
        contacts += usize::from(counts);
        let blows = around.blows;
        bodies.regroup(number);
        for (struck, blow) in blows {
            flown.knocks += i32::from(matches!(blow, Blow::Knock { .. }));
            blow.hit(&mut bodies.characters[struck], orders[struck].situation.has_turn);
            bodies.regroup(struck);
        }
    }
    flown
}

/// Whether a contact makes a sound, which takes a random number (08, "Random draws"). `before` are the
/// state and the speed that the character had before it.
fn is_heard(
    character: &mut Character,
    before: (State, Vector),
    face: Face,
    with_land: bool,
) -> bool {
    let (state, velocity) = before;
    let goes_on_flying = character.state != State::GettingUp;
    let Some(looks) = &mut character.looks else {
        return false;
    };
    match state {
        State::Sliding | State::Tumbling | State::Blown | State::Skimmed | State::RopeFall => {
            let speed = velocity.x.abs() + velocity.y.abs();
            goes_on_flying && looks.hear_crash(speed.units())
        }
        State::Jumping | State::Falling | State::Gliding => face == Face::Top && with_land,
        _ => false,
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
        fly_alone(character, &Scene { kegs: &[], boxes: &[], frame, land: &land, rules: &rules });
    }

    fn fly_alone(character: &mut Character, scene: &Scene) {
        let place_in_order = character.place_in_order;
        let mut bodies = Bodies::new(vec![character.clone()]);
        bodies.characters[0].place_in_order = place_in_order;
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
        fly_alone(&mut character, &Scene { kegs: &[], boxes: &[], frame: 1, land, rules: &rules });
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
    fn the_drowning_turn_and_pass_through_land() {
        let faller = above_or_in_water(150 * 65536, at(600000, 0));
        let drowning = Character { state: State::Drowning, in_water: true, ..faller };
        let buried = flown_over_water(drowning, &land_where(|_, _| true));
        // 600000 * 50000 / 65536 is 457763.7. The figure turns by 457763 * 65536 / 6588384.
        assert_eq!(buried.velocity, at(457763, 19660));
        assert_eq!(buried.position, at(6553600 + 457763, 150 * 65536 + 19660));
        assert_eq!(buried.rotation.units(), 4553);
    }

    /// Somebody who was thrown upward on entering the water can come out of it again.
    #[test]
    fn the_drowning_sink_even_above_the_water_line() {
        let faller = above_or_in_water(90 * 65536, at(0, -100000));
        let drowning = Character { state: State::Drowning, in_water: true, ..faller };
        let drowning = flown_over_water(drowning, &Land::empty(1000, 400));
        // -100000 * 50000 / 65536 is -76293.9 and rounds down.
        assert_eq!(drowning.velocity, at(0, -76294 + 19660));
        assert_eq!((drowning.in_water, drowning.gravity_applied), (true, false));
    }

    /// Hangs 50 pixels under the water line, straight down from row 50.
    fn hanging_in_water(velocity: Vector) -> Character {
        let anchor = Vector::ZERO.offset_pixels(100, 50);
        let mut swinger = above_or_in_water(150 * 65536, velocity);
        swinger.state = State::Rope;
        swinger.rope.chain = Chain::straight(anchor, Fixed::from_pixels(100), Angle::HALF_TURN);
        swinger
    }

    #[test]
    fn the_rope_does_not_hold_anybody_out_of_the_water() {
        let swinger = flown_over_water(hanging_in_water(Vector::ZERO), &Land::empty(1000, 400));
        assert_eq!((swinger.in_water, swinger.gravity_applied), (true, false));
        assert_eq!(swinger.velocity, at(0, 19660));
        assert_eq!(swinger.position, at(6553600, 150 * 65536 + 19660));
    }

    #[test]
    fn whoever_skips_off_the_water_loses_the_rope() {
        // The speeds are those of the recorded skim from the rope, which ran into a wall.
        let swinger = hanging_in_water(at(836011, 223198));
        let rules = Rules { water_row: WATER_ROW, fall_damage: 25, ..Rules::default() };
        let fly_over = |land: &Land| {
            let mut swinger = swinger.clone();
            fly_alone(
                &mut swinger,
                &Scene { kegs: &[], boxes: &[], frame: 1, land, rules: &rules },
            );
            assert_eq!((&swinger.rope.chain, swinger.in_water), (&None, false));
            swinger
        };
        let free = fly_over(&Land::empty(1000, 400));
        assert_eq!((free.state, free.velocity), (State::Skimmed, at(668798, -207470)));
        assert_eq!(free.fall_hurt, 25);

        let bounced = fly_over(&land_where(|column, _| column >= 110));
        assert_eq!((bounced.state, bounced.velocity), (State::Tumbling, at(-401272, -199170)));
    }

    #[test]
    fn a_tumbler_skips_off_the_water_as_recorded() {
        // The worked example of specs/02, "Water".
        let rules = Rules { water_row: 696, kill_row: 800, ..Rules::default() };
        let start = at(38084068, 45850657);
        let mut tumbler = Character::standing_at(start, Facing::Right);
        (tumbler.state, tumbler.velocity) = (State::Tumbling, at(424823, 247230));
        tumbler.fall_hurt = 7;
        let land = Land::empty(1920, 696);
        fly_alone(
            &mut tumbler,
            &Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules },
        );
        assert_eq!(tumbler.position, at(38423921, 45381554));
        assert_eq!(tumbler.velocity, at(339853, -231502));
        assert_eq!((tumbler.state, tumbler.in_water), (State::Skimmed, false));
        assert_eq!((tumbler.health, tumbler.fall_hurt), (100, 7));
        assert_eq!(tumbler.facing, Facing::Right);
    }

    #[test]
    fn only_a_fast_flat_dry_character_with_room_above_skips_off_the_water() {
        let open = Land::empty(1000, 400);
        let coming_in = |x, y| above_or_in_water(101 * 65536 + 5, at(x, y));
        // 2 * 655360 is 1310720, which 3 * 436906 stays just below.
        let skimming = flown_over_water(coming_in(655360, 436906), &open);
        assert_eq!(skimming.velocity, at(524280, -436906 + 15728));
        assert_eq!(skimming.position, at(6553600 + 524280, WATER_ROW * 65536 - 421178));
        assert_eq!((skimming.in_water, skimming.gravity_applied), (false, true));

        // 436907 * 50000 / 65536 rounds down to 333333.
        let too_steep = flown_over_water(coming_in(655360, 436907), &open);
        assert_eq!(too_steep.velocity, at(500000, 333333 + 19660));
        let too_slow = flown_over_water(coming_in(393216, 0), &open);
        assert_eq!(too_slow.velocity, at(300000, 19660));

        let wet = Character { in_water: true, ..coming_in(655360, 0) };
        assert_eq!(flown_over_water(wet, &open).velocity, at(500000, 19660));
        // Up there it would hit its head.
        let ceiling = land_where(|_, row| row == 91);
        let held_down = flown_over_water(coming_in(655360, 0), &ceiling);
        assert_eq!(held_down.velocity, at(500000, 19660));
        assert!(held_down.in_water && held_down.state == State::Falling);
    }

    #[test]
    fn the_kill_line_holds_only_those_who_come_from_the_air() {
        let open = Land::empty(1000, 400);
        let rules = Rules { water_row: WATER_ROW, kill_row: 110, ..Rules::default() };
        let scene = Scene { kegs: &[], boxes: &[], frame: 1, land: &open, rules: &rules };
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
        character.place_in_order = 3;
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
