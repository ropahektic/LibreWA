//! The spring rope: a rope that catches whoever walks off a high edge, and stretches.
//!
//! What is here is everything from the moment in which the character hangs on it. Where exactly the rope
//! begins, and how the drop is measured that calls for it, the spec leaves open.
//!
//! Rules: specs/10-weapons.md, "The spring rope".

use super::chain::Chain;
use super::keys::{lose_hold, reel};
use super::shot::figure_angle;
use crate::angle::Angle;
use crate::character::{Character, State};
use crate::controls::{Controls, Vertical};
use crate::fixed::Fixed;
use crate::obstacles::{Bystander, Obstacles};
use crate::rules::Rules;
use crate::world::Scene;

/// How much speed is left after each frame, both of the swing and of the spring: 65208.
pub(super) const DAMPING: Fixed = Fixed::ratio(995, 1000);
/// Nearer than this to straight up (30146), a rising rope is slowed down. That is almost all of the circle.
pub(super) const ASCENT_GATE: Angle = Angle::of_turn(46, 100);
/// What a key adds to the speed of the swing or of the spring: 3276.
const PUSH: Fixed = Fixed::ratio(1, 20);
/// The part of the way back to its rest length that the spring gains in speed.
const STIFFNESS: i32 = 300;
const FASTEST_SPRING: Fixed = Fixed::from_pixels(4);

/// At rest, the rope has 57344 / 65536 of the length of the drop, and is this much shorter still.
const REST_PART: Fixed = Fixed::ratio(7, 8);
const REST_LESS: Fixed = Fixed::from_pixels(50);

/// What a spring rope has that others do not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spring {
    /// The length it draws back to.
    pub rest: Fixed,
    /// How fast it grows longer. The next use begins with what the last one has left.
    pub speed: Fixed,
}

/// The rest length of a rope over this drop.
pub fn rest_length(drop: Fixed) -> Fixed {
    drop.scaled_by(REST_PART) - REST_LESS
}

/// Hangs the character on `chain`, which has to end where it is. The spring already acts in this frame.
pub fn attach(character: &mut Character, chain: Chain, rest: Fixed, obstacles: &Obstacles) {
    character.rotation = figure_angle(&chain);
    character.enter(State::SpringRope);
    character.resting = false;
    character.rope.pushing = false;
    character.rope.spring.rest = rest;
    character.rope.chain = Some(chain);
    stretch(character, obstacles);
}

/// One frame of the keys and the spring, after the swing of the frame.
pub fn pull(
    character: &mut Character,
    controls: &Controls,
    bystanders: &[Bystander],
    scene: &Scene,
) {
    if let Some(direction) = controls.direction() {
        character.velocity.x += direction.toward(PUSH);
    }
    let spring = &mut character.rope.spring;
    match controls.vertical() {
        Some(Vertical::Up) => spring.speed -= PUSH,
        Some(Vertical::Down) => spring.speed += PUSH,
        None => {}
    }
    stretch(character, &Obstacles::in_scene(character.position, scene, bystanders));
}

/// The spring draws the rope towards its rest length. Where there is no room for that it turns back.
fn stretch(character: &mut Character, obstacles: &Obstacles) {
    let Some(length) = character.rope.chain.as_ref().map(|chain| chain.length) else {
        return;
    };
    let Spring { rest, speed } = character.rope.spring;
    let drawn = speed + (rest - length).fraction_of(1, STIFFNESS);
    let drawn = drawn.max(-FASTEST_SPRING).min(FASTEST_SPRING);
    let speed =
        if reel(character, length + drawn, obstacles) { drawn } else { drawn.fraction_of(-3, 5) };
    character.rope.spring.speed = speed.scaled_by(DAMPING);
}

/// The fire key: the character flies on with the speed of the spring on top of its own.
pub fn let_go(character: &mut Character, rules: &Rules) {
    character.velocity.y += character.rope.spring.speed;
    lose_hold(character, rules);
    character.enter(State::Falling);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Facing;
    use crate::controls::{Orders, Situation};
    use crate::land::tests::land_where;
    use crate::land::Land;
    use crate::vector::Vector;
    use crate::world::World;

    const NOTHING: Controls = Controls::NONE;

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    fn open() -> Land {
        Land::empty(1000, 400)
    }

    /// Hangs 100 pixels straight down from row 60, on a rope with this rest length, as it is after the frame
    /// in which it was attached.
    fn hanging(rest: i32, left_over: i32, land: &Land) -> Character {
        let anchor = Vector::ZERO.offset_pixels(500, 60);
        let mut character = Character::standing_at(anchor.offset_pixels(0, 100), Facing::Right);
        character.rope.spring.speed = Fixed::from_units(left_over);
        let chain = Chain::straight(anchor, Fixed::from_pixels(100), Angle::HALF_TURN).unwrap();
        let obstacles = Obstacles::from(character.position, land, &[]);
        attach(&mut character, chain, Fixed::from_pixels(rest), &obstacles);
        character
    }

    fn length(character: &Character) -> i32 {
        character.rope.chain.as_ref().unwrap().length.units()
    }

    /// One look at the keys in open air.
    fn pulled(mut character: Character, controls: Controls) -> Character {
        let (land, rules) = (open(), Rules::default());
        pull(
            &mut character,
            &controls,
            &[],
            &Scene { kegs: &[], frame: 1, land: &land, rules: &rules },
        );
        character
    }

    #[test]
    fn its_rest_length_is_seven_eighths_of_the_drop_less_50_pixels() {
        assert_eq!(rest_length(Fixed::from_pixels(240)), Fixed::from_pixels(160));
    }

    #[test]
    fn in_the_frame_of_its_attaching_only_the_spring_acts() {
        // 30 pixels of 65536 over 300 are 6553, and the rope still has 1000 from its last use.
        let character = hanging(130, 1000, &open());
        assert_eq!(character.state, State::SpringRope);
        assert_eq!(length(&character), 100 * 65536 + 7553);
        // 7553 * 65208 / 65536 is 7515.2.
        assert_eq!(character.rope.spring.speed.units(), 7515);
        assert_eq!(character.position, Vector::ZERO.offset_pixels(500, 160) + vector(0, 7553));
    }

    #[test]
    fn left_and_right_push_the_swing_and_up_and_down_the_spring() {
        // At its rest length, a spring without speed stays as it is.
        let still = || hanging(100, 0, &open());
        assert_eq!(length(&pulled(still(), NOTHING)), 100 * 65536);
        let right = pulled(still(), Controls { right: true, ..NOTHING });
        assert_eq!((right.velocity, length(&right)), (vector(3276, 0), 100 * 65536));
        assert_eq!(pulled(still(), Controls { left: true, ..NOTHING }).velocity, vector(-3276, 0));
        let down = pulled(still(), Controls { down: true, ..NOTHING });
        // 3276 * 65208 / 65536 is 3259.6, and -3276 rounds down to -3260.
        assert_eq!((length(&down), down.rope.spring.speed.units()), (100 * 65536 + 3276, 3259));
        let up = pulled(still(), Controls { up: true, ..NOTHING });
        assert_eq!((length(&up), up.rope.spring.speed.units()), (100 * 65536 - 3276, -3260));
    }

    #[test]
    fn the_spring_is_never_faster_than_four_pixels() {
        let character = hanging(130, 600000, &open());
        assert_eq!(length(&character), 104 * 65536);
        // 262144 * 65208 / 65536 is 260832.
        assert_eq!(character.rope.spring.speed.units(), 260832);
    }

    #[test]
    fn a_spring_without_room_turns_back() {
        // The feet are in row 166 and the floor begins right under them.
        let floor = land_where(|_, row| row >= 167);
        let character = hanging(400, 65536, &floor);
        assert_eq!(length(&character), 100 * 65536);
        // 65536 + 300 * 65536 / 300 is 131072. Of that -3/5 is -78643, and 65208 of those -78250 (rounded
        // down).
        assert_eq!(character.rope.spring.speed.units(), -78250);
    }

    #[test]
    fn it_swings_with_a_damping_of_its_own() {
        let mut swinger = hanging(100, 0, &open());
        swinger.velocity = vector(100000, 0);
        let world = World::new(Rules::default(), open(), vec![swinger]);
        let after = world.advance(&[Orders::default()]).character(0).clone();
        assert_eq!(after.state, State::SpringRope);
        // 100000 * 65208 / 65536 is 99499.5. An ordinary rope would leave 98498, and a swing this close to
        // the bottom loses next to nothing by its turning.
        assert!((99480..=99499).contains(&after.velocity.x.units()), "{:?}", after.velocity);
    }

    #[test]
    fn it_slows_down_a_rise_almost_anywhere() {
        // A rope that points to the right and a little down, 20000 from straight up, where an ordinary one
        // is not slowed down.
        let speed_up = |state| {
            let anchor = Vector::ZERO.offset_pixels(500, 200);
            let angle = Angle::from_units(20000);
            let chain = Chain::straight(anchor, Fixed::from_pixels(100), angle).unwrap();
            let mut swinger = Character::standing_at(chain.pivot().swung_to(angle), Facing::Right);
            swinger.state = state;
            swinger.velocity = vector(0, -200000);
            swinger.rope.spring.rest = Fixed::from_pixels(100);
            swinger.rope.chain = Some(chain);
            let mut world = World::new(Rules::default(), open(), vec![swinger]);
            world.rules.gravity = Fixed::ZERO;
            -world.advance(&[Orders::default()]).character(0).velocity.y.units()
        };
        let (spring, ordinary) = (speed_up(State::SpringRope), speed_up(State::Rope));
        assert!(spring < ordinary * 97 / 100, "{spring} {ordinary}");
    }

    #[test]
    fn the_fire_key_adds_the_speed_of_the_spring_to_the_fall() {
        let mut hanger = hanging(100, 0, &open());
        hanger.rope.spring.speed = Fixed::from_units(-90000);
        let controls = Controls { fire: true, ..NOTHING };
        let situation = Situation { has_turn: true, ..Situation::default() };
        let world = World::new(Rules::default(), open(), vec![hanger]);
        let world = world.advance(&[Orders { controls, situation }]);
        let faller = world.character(0);
        // It hung still, so the swing has taken all of gravity.
        assert_eq!((faller.state, faller.velocity), (State::Falling, vector(0, -90000)));
        assert_eq!(faller.rope.chain, None);
    }

    #[test]
    fn whoever_is_thrown_by_a_blast_is_off_the_spring_rope() {
        let mut hanger = hanging(100, 0, &open());
        hanger.enter(State::Blown);
        assert_eq!(hanger.rope.chain, None);
    }
}
