//! Firing the rope, and its shot until it sticks or misses.

use super::chain::Chain;
use crate::angle::Angle;
use crate::character::{Character, State};
use crate::controls::{Orders, Weapon};
use crate::fixed::Fixed;
use crate::land::Land;
use crate::rules::Rules;
use crate::vector::Vector;
use crate::world::Scene;

/// How much further a shot reaches each frame.
const SHOT_SPEED: Fixed = Fixed::from_pixels(20);
/// Land closer than this many pixels is too near to hang from.
const NEAREST_ANCHOR: i32 = 10;

/// A shot is a straight line that grows out of the character, and moves along with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shot {
    /// 0 points down, a quarter turn to the right.
    pub direction: Angle,
    pub length: Fixed,
    /// A shot that grows this long has missed.
    pub reach: Fixed,
}

impl Shot {
    pub fn start(direction: Angle, reach: Fixed) -> Shot {
        Shot { direction, length: Fixed::ZERO, reach }
    }

    /// The point `pixels` along the line.
    fn point(&self, origin: Vector, pixels: i32) -> Vector {
        origin + Vector::new(self.direction.sin(), self.direction.cos()).times(pixels)
    }

    /// How far along the line the first solid pixel lies, if the line reaches any.
    fn distance_to_land(&self, origin: Vector, land: &Land) -> Option<i32> {
        (0..=self.length.pixel()).find(|&pixels| {
            let point = self.point(origin, pixels);
            land.is_solid(point.x.pixel(), point.y.pixel())
        })
    }
}

/// The fire key. What it does with the rope depends on whether the character stands, is in the
/// air, or has just let go of the rope.
pub fn fire(character: &mut Character, orders: &Orders, rules: &Rules) {
    let Orders { controls, situation } = orders;
    let rope_in_hand = situation.weapon == Weapon::Rope && situation.weapons_enabled;
    let gear = &character.rope;
    let first_in_the_air = !gear.shot_flying && !gear.attached_this_turn;
    let another_in_the_air = !gear.shot_flying && gear.attached_this_turn && gear.shots_left != 0;

    use State::*;
    match character.state {
        Standing | StandingAfterTurn | Aiming | Walking
            if rope_in_hand && !character.weapon_in_use =>
        {
            if let (Some(direction), false) = (controls.direction(), controls.no_turn) {
                character.facing = direction;
            }
            character.enter(RopeShot);
            if rules.rope.ground_shot_keeps_floor {
                character.aim = character.aim.kept_above(rules.rope.aim_floor);
            }
            fire_as_aimed(character, rules);
        }
        Crouch | Jumping | Landing | Falling | StopPause if rope_in_hand && first_in_the_air => {
            fire_as_aimed(character, rules);
        }
        // Any weapon may be in hand here, or none, and they need not be enabled: recorded often. Only
        // a use from the rope ends this too.
        RopeFall if another_in_the_air && !(gear.weapon_used && !situation.weapons_enabled) => {
            character.rope.start_shot(character.rope.shot.direction, rules);
        }
        _ => {}
    }
}

fn fire_as_aimed(character: &mut Character, rules: &Rules) {
    let direction = character.aim.direction(character.facing);
    character.rope.start_shot(direction, rules);
}

/// Lets a shot grow by one frame, and attaches the rope where it meets land.
///
/// The whole line is looked at again every frame, from wherever the character is by then.
pub fn fly_shot(character: &mut Character, scene: &Scene) {
    if !character.rope.shot_flying {
        return;
    }
    if !lets_shots_fly(character.state) {
        return character.end_shot();
    }
    character.rope.shot.length += SHOT_SPEED;
    let shot = character.rope.shot;
    if shot.length.pixel() >= shot.reach.pixel() {
        return character.end_shot();
    }
    if let Some(distance) = shot.distance_to_land(character.position, scene.land) {
        character.end_shot();
        if distance >= NEAREST_ANCHOR {
            attach(character, &shot, distance);
        }
    }
}

fn lets_shots_fly(state: State) -> bool {
    use State::*;
    matches!(
        state,
        Standing
            | StandingAfterTurn
            | RopeShot
            | RopeFall
            | Crouch
            | Jumping
            | Landing
            | Falling
            | StopPause
    )
}

/// Hangs the character on a straight rope. Its speed stays as it is.
fn attach(character: &mut Character, shot: &Shot, distance: i32) {
    let anchor = shot.point(character.position, distance);
    let Some(chain) = Chain::straight(anchor, Fixed::from_pixels(distance), -shot.direction) else {
        return;
    };
    character.rotation = figure_angle(&chain);
    character.enter(State::Rope);
    character.resting = false;

    let gear = &mut character.rope;
    gear.chain = Some(chain);
    gear.pushing = false;
    gear.attached_this_turn = true;
    if gear.shots_left > 0 {
        gear.shots_left -= 1;
    }
}

/// How a character that hangs on this rope is rotated: upright, at 0, below its pivot.
pub fn figure_angle(chain: &Chain) -> Angle {
    (chain.end_angle() - Angle::HALF_TURN).within_one_turn()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aim::GroundAim;
    use crate::character::Facing;
    use crate::controls::{Controls, Situation};
    use crate::land::tests::land_where;
    use crate::world::World;

    const FIRE: Controls = Controls { fire: true, ..Controls::NONE };
    const NOTHING: Controls = Controls::NONE;

    fn orders(controls: Controls) -> [Orders; 1] {
        let situation = Situation {
            has_turn: true,
            weapon: Weapon::Rope,
            weapons_enabled: true,
            ..Situation::default()
        };
        [Orders { controls, situation }]
    }

    /// A floor below row 177 and a ceiling down to `ceiling`, with a character that aims straight
    /// up at it, anchored in row 170.
    fn under_ceiling(ceiling: i32) -> World {
        let land = land_where(move |_, row| row >= 177 || row <= ceiling);
        let mut character =
            Character::standing_at(Vector::ZERO.offset_pixels(500, 170), Facing::Right);
        character.aim = GroundAim::STRAIGHT_UP;
        World::new(Rules::default(), land, vec![character])
    }

    #[test]
    fn a_shot_grows_until_it_sticks() {
        let mut world = under_ceiling(120).advance(&orders(FIRE));
        assert_eq!(world.character(0).state, State::RopeShot);
        assert!(world.character(0).rope.shot_flying);
        assert_eq!(world.character(0).rope.shot.length, Fixed::from_pixels(20));
        world = world.advance(&orders(NOTHING));
        assert_eq!(world.character(0).state, State::RopeShot);
        world = world.advance(&orders(NOTHING));

        let character = world.character(0);
        let chain = character.rope.chain.as_ref().unwrap();
        assert_eq!(character.state, State::Rope);
        assert!(!character.rope.shot_flying);
        assert!(character.rope.attached_this_turn);
        assert_eq!(chain.length, Fixed::from_pixels(50));
        assert_eq!(chain.links.len(), 7);
        // The probe point is in row 120 exactly: it starts at 170.0 and goes up by whole pixels.
        assert_eq!(chain.anchor, Vector::ZERO.offset_pixels(500, 120));
        assert_eq!(character.rotation, Angle::ZERO);
    }

    #[test]
    fn near_land_is_hit_in_the_frame_of_the_shot() {
        let world = under_ceiling(155).advance(&orders(FIRE));
        assert_eq!(world.character(0).state, State::Rope);
        assert_eq!(world.character(0).rope.chain.as_ref().unwrap().length, Fixed::from_pixels(15));
    }

    #[test]
    fn land_under_ten_pixels_away_ends_the_shot() {
        // The outline reaches nine rows up, so a ceiling can be ten pixels away but not nearer.
        assert_eq!(under_ceiling(160).advance(&orders(FIRE)).character(0).state, State::Rope);

        let mut world = under_ceiling(120);
        world.character_mut(0).aim = GroundAim::from_units(0);
        world.rules.rope.aim_floor = GroundAim::from_units(0);
        let world = world.advance(&orders(FIRE));
        assert_eq!(world.character(0).state, State::Aiming);
        assert_eq!(world.character(0).rope.chain, None);
    }

    #[test]
    fn a_shot_into_the_open_misses_at_the_end_of_its_reach() {
        let mut world = under_ceiling(-1).advance(&orders(FIRE));
        let mut frames = 1;
        while world.character(0).state == State::RopeShot {
            world = world.advance(&orders(NOTHING));
            frames += 1;
        }
        // 462 pixels would be reached by the 24th step of 20.
        assert_eq!((frames, world.character(0).state), (24, State::Aiming));
        assert!(!world.character(0).rope.shot_flying);
        assert!(!world.character(0).rope.attached_this_turn);
    }

    #[test]
    fn a_shot_that_misses_without_a_weapon_leaves_the_character_standing() {
        let mut world = under_ceiling(-1).advance(&orders(FIRE));
        while world.character(0).state == State::RopeShot {
            world = world.advance(&[Orders::default()]);
        }
        assert_eq!(world.character(0).state, State::Standing);
    }

    #[test]
    fn firing_on_the_ground_turns_to_the_held_direction_first() {
        let world = under_ceiling(120).advance(&orders(Controls { left: true, ..FIRE }));
        assert_eq!(world.character(0).facing, Facing::Left);
        let held = Controls { left: true, no_turn: true, ..FIRE };
        let world = under_ceiling(120).advance(&orders(held));
        assert_eq!(world.character(0).facing, Facing::Right);
    }

    #[test]
    fn a_jumper_fires_only_until_the_rope_has_stuck() {
        let fires = |attached| {
            let mut character = under_ceiling(120).character(0).clone();
            character.state = State::Jumping;
            character.rope.attached_this_turn = attached;
            fire(&mut character, &orders(FIRE)[0], &Rules::default());
            assert_eq!(character.state, State::Jumping);
            character.rope.shot_flying
        };
        assert!(fires(false));
        assert!(!fires(true));
    }

    #[test]
    fn after_letting_go_the_next_shot_follows_the_swing() {
        let mut character = under_ceiling(120).character(0).clone();
        character.state = State::RopeFall;
        character.rope.shot.direction = Angle::from_units(27232);
        character.rope.shots_left = -1;

        // No weapon is needed in hand for this one, only a rope that has stuck before.
        fire(&mut character, &Orders { controls: FIRE, ..Orders::default() }, &Rules::default());
        assert!(!character.rope.shot_flying);
        character.rope.attached_this_turn = true;
        fire(&mut character, &Orders { controls: FIRE, ..Orders::default() }, &Rules::default());
        assert!(character.rope.shot_flying);
        let reach = Fixed::from_pixels(462);
        assert_eq!(character.rope.shot, Shot::start(Angle::from_units(27232), reach));
        assert_eq!(character.state, State::RopeFall);
    }

    #[test]
    fn landing_loses_the_shot_but_allows_a_new_first_one() {
        let mut world = under_ceiling(-1);
        let jumper = world.character_mut(0);
        jumper.state = State::Jumping;
        jumper.velocity.y = Fixed::from_pixels(2);
        jumper.rope.attached_this_turn = true;
        jumper.rope.shot = Shot::start(Angle::HALF_TURN, Fixed::from_pixels(462));
        jumper.rope.shot_flying = true;
        let world = world.advance(&orders(NOTHING));
        let lander = world.character(0);
        assert_eq!(lander.state, State::Landing);
        assert!(!lander.rope.shot_flying && !lander.rope.attached_this_turn);
    }

    #[test]
    fn the_settings_can_count_the_shots() {
        let mut world = under_ceiling(155);
        world.rules.rope.extra_shots = 1;
        let world = world.advance(&orders(FIRE));
        assert_eq!(world.character(0).rope.shots_left, 1);
    }
}
