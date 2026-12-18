//! Shooting and throwing, from the key to the moment in which something leaves. The launcher and most
//! thrown weapons are charged: the longer the fire key is held, the faster the shot. Others go through the
//! same states at their own pace.
//!
//! Rules: specs/06-projectile.md; thrown weapons and the twin gun in 10, other weapons in 05.

use crate::aim::GroundAim;
use crate::angle::Angle;
use crate::character::{Character, Facing, State};
use crate::close_hit::{self, CloseHit};
use crate::controls::{Controls, Situation, Weapon};
use crate::fixed::Fixed;
use crate::projectile::Projectile;
use crate::strike::StrikeRecord;
use crate::thruster;
use crate::tools;
use crate::twin_gun::{self, GunRecord, TWIN_GUN};
use crate::vector::Vector;
use crate::weapon_record::{Throw, WeaponRecord};

/// Power gained per frame: 873. At full power, 1.0, the shot goes by itself: in the 76th frame, as 75 of
/// these steps, rounded down, fall just short of it.
const CHARGE: Fixed = Fixed::ratio(1, 75);
/// Pixels per frame at full power.
pub(crate) const FULL_SPEED: i32 = 24;
/// A shot from the rope that would be weaker than this (655) is dropped.
const WEAKEST_THROW: Fixed = Fixed::ratio(1, 100);
/// What is dropped always leaves with this much power, and this far round from straight down to the side
/// that the thrower faces: up and a little to that side.
const DROPPING_POWER: Fixed = Fixed::from_units(3276);
const DROPPING_ANGLE: Angle = Angle::from_degrees(144);
/// As after everything that is dropped.
const WAIT_AFTER_DROP: i32 = 5;

/// What leaves a character at the end of firing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shot {
    Body(Projectile),
    /// A trap that falls beside the character.
    Trap {
        position: Vector,
        velocity: Vector,
    },
    /// A shot of a gun along a line, aimed so. Chance may turn it a little first.
    Line {
        gun: &'static GunRecord,
        aim: GroundAim,
        facing: Facing,
    },
    /// An arrow, which flies in this direction. Its length is 1.
    Arrow(Vector),
    /// A hit of whoever is right beside the character.
    Close(CloseHit),
    /// A plane sets out for the target.
    Strike {
        record: &'static StrikeRecord,
        target: Vector,
        direction: Facing,
    },
}

/// The fire key goes down. On the ground that begins a shot, on the rope it is one already.
pub fn press_trigger(
    character: &mut Character,
    controls: &Controls,
    situation: &Situation,
) -> Option<Shot> {
    if !situation.weapons_enabled || situation.has_no_target {
        return None;
    }
    use State::*;
    match (character.state, situation.weapon) {
        (Standing | Waiting | Aiming | Walking, weapon) if can_begin(character, weapon) => {
            if let (Some(direction), false) = (controls.direction(), controls.no_turn) {
                character.facing = direction;
            }
            begin_shot(character, weapon);
            None
        }
        // The swing or the jump goes on as if nothing had happened, and so does its clock.
        (Rope, Weapon::Thrown(record)) => Some(Shot::Body(match record.throw {
            Throw::Dropped => drop_body(character, record),
            Throw::Charged | Throw::AtPower(_) => shot_from_rope(character, record),
        })),
        (Rope | Jumping, Weapon::Trap) => Some(drop_trap(character)),
        // The specs do not say yet which other weapons can be used on the rope, or what they do.
        (Rope, Weapon::Described(weapon)) => {
            character.power = weapon.power;
            None
        }
        (Jumping, Weapon::Thrown(record)) if record.throw == Throw::Dropped => {
            Some(Shot::Body(drop_body(character, record)))
        }
        (Jumping, Weapon::Described(weapon)) if weapon.works_in_jump => {
            character.power = weapon.power;
            None
        }
        _ => None,
    }
}

/// Whether the press begins a shot from the ground.
fn can_begin(character: &Character, weapon: Weapon) -> bool {
    let has_shot = match weapon {
        Weapon::Thrown(_) | Weapon::Trap | Weapon::Described(_) => true,
        Weapon::PickCharacter | Weapon::JumpTo | Weapon::Beam | Weapon::Thruster => true,
        Weapon::Swing | Weapon::Uppercut | Weapon::Chop | Weapon::Strike(_) => true,
        Weapon::Cutter | Weapon::Borer => true,
        Weapon::Glider | Weapon::SpringRope => false,
        Weapon::TwinGun | Weapon::Burst(_) | Weapon::Arrow => character.shots_left > 0,
        Weapon::None | Weapon::Rope | Weapon::JumpWeapon | Weapon::Other => false,
    };
    has_shot && !character.weapon_in_use
}

fn begin_shot(character: &mut Character, weapon: Weapon) {
    character.shot_weapon = weapon;
    if let Weapon::Described(weapon) = weapon {
        character.raise_described(&weapon);
    } else if let Some(range) = weapon.aim_range() {
        character.raise_within(range);
    }
    match power_of_press(weapon) {
        Some(power) => {
            character.enter(State::Firing);
            character.power = power;
        }
        None => character.enter(State::Charging),
    }
    match weapon {
        Weapon::TwinGun => character.wait_before_shot = twin_gun::WAIT_BEFORE_SHOT,
        Weapon::JumpTo => character.wait_before_shot = tools::WAIT_BEFORE_JUMP,
        Weapon::Thruster => character.wait_before_shot = thruster::WAIT_BEFORE_START,
        Weapon::Uppercut => character.wait_before_shot = close_hit::FRAMES_TO_UPPERCUT,
        Weapon::Chop => character.wait_before_shot = close_hit::FRAMES_OF_CHOP_FIRING,
        _ => {}
    }
}

/// The fire key goes up.
pub fn release_trigger(character: &mut Character) {
    if character.state == State::Charging {
        character.enter(State::Firing);
    }
}

pub fn charge(character: &mut Character) {
    let step = match character.shot_weapon {
        Weapon::Described(weapon) => weapon.power,
        _ => CHARGE,
    };
    character.power = (character.power + step).min(Fixed::ONE);
    if character.power == Fixed::ONE {
        character.enter(State::Firing);
    }
}

/// One frame of firing. The shot leaves in the last one, which is the second for most weapons. What a
/// weapon without rules of its own sends off is not known.
pub fn fire(character: &mut Character) -> Option<Shot> {
    if character.wait_before_shot > 0 {
        character.wait_before_shot -= 1;
        return None;
    }
    if let Weapon::Burst(gun) = character.shot_weapon {
        return Some(burst_shot(character, gun));
    }
    let direction = unit_vector(character.aim.direction(character.facing));
    character.enter(State::AfterShot);
    match character.shot_weapon {
        Weapon::Thrown(record) => {
            character.wait_after_shot = record.wait_after_shot;
            Some(Shot::Body(match record.throw {
                Throw::Dropped => drop_body(character, record),
                Throw::Charged | Throw::AtPower(_) => {
                    shot(character, record, direction, character.power)
                }
            }))
        }
        Weapon::Trap => {
            character.wait_after_shot = WAIT_AFTER_DROP;
            Some(drop_trap(character))
        }
        Weapon::TwinGun => {
            character.wait_after_shot = TWIN_GUN.wait_after_shot;
            character.shots_left -= 1;
            Some(line_shot(character, TWIN_GUN))
        }
        Weapon::Arrow => {
            character.wait_after_shot = 0;
            character.shots_left -= 1;
            Some(Shot::Arrow(direction))
        }
        Weapon::Described(weapon) => {
            if weapon.rows_after_shot <= 0 {
                character.enter(State::ShotDone);
            }
            character.wait_after_shot = (weapon.rows_after_shot - 1).max(0);
            None
        }
        Weapon::PickCharacter | Weapon::Beam | Weapon::Chop => {
            character.wait_after_shot = 0;
            None
        }
        Weapon::Swing => {
            character.wait_after_shot = close_hit::SWING_WAIT_AFTER_SHOT;
            Some(Shot::Close(CloseHit::swing(character)))
        }
        Weapon::Uppercut => {
            close_hit::take_off(character);
            None
        }
        Weapon::Strike(record) => {
            character.wait_after_shot = 0;
            let direction = character.strike_direction;
            character.target.map(|target| Shot::Strike { record, target, direction })
        }
        Weapon::Burst(_)
        | Weapon::None
        | Weapon::Rope
        | Weapon::JumpWeapon
        | Weapon::JumpTo
        | Weapon::Thruster
        | Weapon::Cutter
        | Weapon::Borer
        | Weapon::Glider
        | Weapon::SpringRope
        | Weapon::Other => None,
    }
}

/// One shot of a burst. The character stays in firing until the last one.
fn burst_shot(character: &mut Character, gun: &'static GunRecord) -> Shot {
    character.shots_left -= 1;
    if character.shots_left > 0 {
        character.wait_before_shot = gun.gap - 1;
    } else {
        character.enter(State::AfterShot);
        character.wait_after_shot = gun.wait_after_shot;
    }
    line_shot(character, gun)
}

fn line_shot(character: &Character, gun: &'static GunRecord) -> Shot {
    Shot::Line { gun, aim: character.aim, facing: character.facing }
}

/// All the power of a weapon that the press alone sends off. `None` for one that is charged.
fn power_of_press(weapon: Weapon) -> Option<Fixed> {
    match weapon {
        Weapon::Thrown(record) => match record.throw {
            Throw::Charged => None,
            Throw::AtPower(power) => Some(power),
            Throw::Dropped => Some(DROPPING_POWER),
        },
        Weapon::Trap => Some(DROPPING_POWER),
        Weapon::Described(weapon) => (!weapon.is_charged).then_some(weapon.power),
        _ => Some(Fixed::ZERO),
    }
}

fn power_from_rope(character: &Character) -> Fixed {
    character.velocity.coarse_length().fraction_of(1, FULL_SPEED)
}

pub(crate) fn drop_body(character: &mut Character, record: &'static WeaponRecord) -> Projectile {
    let velocity = velocity_of_drop(character);
    let body = Projectile::launch(record, character.throw_settings, character.position, velocity);
    body.walking(character.facing)
}

fn drop_trap(character: &mut Character) -> Shot {
    let velocity = velocity_of_drop(character);
    Shot::Trap { position: character.position, velocity }
}

/// The character lets go of something, with a toss that is always the same. Only the speed of a jump adds
/// to it, and never that of a rope.
fn velocity_of_drop(character: &mut Character) -> Vector {
    character.power = DROPPING_POWER;
    let direction = unit_vector(match character.facing {
        Facing::Right => DROPPING_ANGLE,
        Facing::Left => -DROPPING_ANGLE,
    });
    let mut velocity = direction.scaled_by(DROPPING_POWER).times(FULL_SPEED);
    if character.state == State::Jumping {
        velocity.y += character.velocity.y;
    }
    velocity
}

/// A shot from the rope needs no aim: it goes the way the character swings, and as fast.
fn shot_from_rope(character: &mut Character, record: &'static WeaponRecord) -> Projectile {
    let power = power_from_rope(character);
    character.power = power;
    let direction = if power < WEAKEST_THROW {
        unit_vector(Angle::ZERO)
    } else {
        character.velocity.divided_by_length(character.velocity.coarse_length())
    };
    shot(character, record, direction, power)
}

fn shot(
    character: &Character,
    record: &'static WeaponRecord,
    direction: Vector,
    power: Fixed,
) -> Projectile {
    let muzzle = character.position + direction.times(record.muzzle);
    let velocity = direction.scaled_by(power).times(FULL_SPEED);
    Projectile::launch(record, character.throw_settings, muzzle, velocity)
        .aimed_at(character.target)
}

/// An angle of 0 points down.
pub(crate) fn unit_vector(direction: Angle) -> Vector {
    Vector::new(direction.sin(), direction.cos())
}

#[cfg(test)]
impl Shot {
    /// The thrown body, for a shot that is one.
    pub(crate) fn body(self) -> Option<Projectile> {
        match self {
            Shot::Body(projectile) => Some(projectile),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aim::GroundAim;

    use crate::controls::Orders;
    use crate::land::tests::{flat_floor, land_where};
    use crate::other_weapon::{AimStep, OtherWeapon};
    use crate::rules::Rules;
    use crate::weapon_record::{ThrowSettings, BOUNCER, LAUNCHER};
    use crate::world::World;

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    fn orders(controls: Controls) -> [Orders; 1] {
        let situation = Situation {
            has_turn: true,
            weapon: Weapon::LAUNCHER,
            weapon_raised_when_idle: true,
            weapons_enabled: true,
            ..Situation::default()
        };
        [Orders { controls, situation }]
    }

    fn press() -> Controls {
        Controls { fire: true, ..Controls::default() }
    }

    fn release() -> Controls {
        Controls { fire_release: true, ..Controls::default() }
    }

    /// What is thrown in the last frame of firing.
    fn body_from(thrower: &mut Character) -> Projectile {
        match fire(thrower) {
            Some(Shot::Body(projectile)) => projectile,
            other => panic!("not a body: {other:?}"),
        }
    }

    fn on_floor() -> World {
        let place = Vector::ZERO.offset_pixels(500, 170);
        let shooter = Character::standing_at(place, Facing::Right);
        World::new(Rules::default(), flat_floor(), vec![shooter])
    }

    fn play(world: World, controls: Controls, frames: usize) -> World {
        (0..frames).fold(world, |world, _| world.advance(&orders(controls)))
    }

    #[test]
    fn a_shot_from_the_ground_starts_at_the_muzzle() {
        // The worked example of specs/06, "The start of the flight (from the ground)".
        let mut character = Character::standing_at(vector(62488576, 33554432), Facing::Left);
        character.aim = GroundAim::from_units(49152);
        character.power = Fixed::from_units(46269);
        character.enter(State::Firing);
        assert_eq!(fire(&mut character), None);
        let projectile = body_from(&mut character);
        assert_eq!(projectile.position, vector(61839816, 32905672));
        assert_eq!(projectile.velocity, vector(-785208, -785208));
        assert_eq!((projectile.fuse, projectile.in_water), (9000, false));
        assert_eq!(character.state, State::AfterShot);
    }

    #[test]
    fn a_bouncer_starts_at_the_thrower_itself_with_what_the_thrower_has_set() {
        // As above, but for the start: specs/10, "The start of the flight".
        let start = vector(62488576, 33554432);
        let mut character = Character::standing_at(start, Facing::Left);
        character.aim = GroundAim::from_units(49152);
        character.power = Fixed::from_units(46269);
        character.shot_weapon = Weapon::BOUNCER;
        character.throw_settings = ThrowSettings { fuse_seconds: 2, bounces_high: true };
        fire(&mut character);
        let thrown = body_from(&mut character);
        // Later changes of the settings do not reach it.
        character.throw_settings.fuse_seconds = 5;
        assert_eq!((thrown.position, thrown.velocity), (start, vector(-785208, -785208)));
        assert_eq!((thrown.fuse, thrown.floor_bounce.units()), (2000, 39321));
        assert_eq!((thrown.in_water, thrown.resting), (false, false));
    }

    #[test]
    fn a_bouncer_from_the_rope_starts_at_the_thrower_itself_too() {
        let mut character = Character::standing_at(vector(6553600, 6553600), Facing::Right);
        character.state = State::Rope;
        character.velocity = vector(-524288, 147237);
        let situation = Situation { weapon: Weapon::BOUNCER, ..orders(press())[0].situation };
        let thrown =
            press_trigger(&mut character, &press(), &situation).and_then(Shot::body).unwrap();
        // The speed is that of the launcher's shot from there.
        assert_eq!(thrown.position, vector(6553600, 6553600));
        assert_eq!(thrown.velocity, vector(-21846 * 24, 6134 * 24));
        assert_eq!(thrown.record, BOUNCER);
    }

    /// The frame in which the key goes down is the first.
    fn frames_until_bouncer_goes_off(mut world: World, with_weapon: &[Orders]) -> usize {
        world.character_mut(0).throw_settings.fuse_seconds = 1;
        world = world.advance(with_weapon);
        let thrown_at = (0..).find(|_| {
            let is_out = world.projectiles().count() == 1;
            if !is_out {
                world = world.clone().advance(&orders(release()));
            }
            is_out
        });
        assert!(thrown_at.is_some());
        let without = [Orders::default()];
        (1..)
            .find(|_| {
                world = world.clone().advance(&without);
                !world.blasts.is_empty()
            })
            .expect("the fuse is short")
    }

    #[test]
    fn the_fuse_begins_to_burn_a_frame_earlier_when_thrown_from_the_rope() {
        let mut with_bouncer = orders(press());
        with_bouncer[0].situation.weapon = Weapon::BOUNCER;
        assert_eq!(frames_until_bouncer_goes_off(on_floor(), &with_bouncer), 51);
        assert_eq!(frames_until_bouncer_goes_off(on_the_rope(), &with_bouncer), 50);
    }

    #[test]
    fn the_record_says_how_long_the_thrower_waits_after_the_shot() {
        let rows_after = |record| {
            let mut world = on_floor();
            let mut begin = orders(Controls { fire_release: true, ..press() });
            begin[0].situation.weapon = Weapon::Thrown(record);
            world = world.advance(&begin);
            let mut rows = 0;
            while world.character(0).state != State::ShotDone {
                world = play(world, Controls::default(), 1);
                rows += usize::from(world.character(0).state == State::AfterShot);
            }
            rows
        };
        assert_eq!((rows_after(LAUNCHER), rows_after(BOUNCER)), (1, 6));
    }

    #[test]
    fn a_released_shot_leaves_two_frames_later() {
        let nothing = Controls::default();
        let world = play(on_floor(), press(), 1);
        let shooter = world.character(0);
        assert_eq!((shooter.state, shooter.power.units()), (State::Charging, 873));
        let world = play(world, nothing, 9);
        assert_eq!(world.character(0).power.units(), 8730);

        let world = play(world, release(), 1);
        let shooter = world.character(0);
        assert_eq!((shooter.state, shooter.power.units()), (State::Firing, 8730));
        assert_eq!(world.projectiles().count(), 0);

        let world = play(world, nothing, 1);
        assert_eq!(world.character(0).state, State::AfterShot);
        let start = world.projectiles().next().unwrap().clone();
        assert_eq!(start.position.x.pixel(), 514);
        assert_eq!(start.fuse, 9000);
        // It first moves, and burns, in the next frame.
        let moved = play(world, nothing, 1).projectiles().next().unwrap().clone();
        assert_eq!(moved.position.x, start.position.x + start.velocity.x);
        assert_eq!(moved.fuse, 8980);
    }

    #[test]
    fn at_full_power_the_shot_goes_by_itself() {
        let nothing = Controls::default();
        let mut world = play(on_floor(), press(), 1);
        let mut states = vec![(world.character(0).state, world.character(0).power.units())];
        while world.projectiles().count() == 0 {
            world = play(world, nothing, 1);
            states.push((world.character(0).state, world.character(0).power.units()));
        }
        let full = 65536;
        assert_eq!(states.len(), 78);
        assert_eq!(states[74], (State::Charging, 873 * 75));
        assert_eq!(states[75..77], [(State::Firing, full); 2]);
        assert_eq!(states[77], (State::AfterShot, full));
    }

    #[test]
    fn the_aim_can_still_move_until_the_shot_leaves() {
        let up = Controls { up: true, ..Controls::default() };
        let world = play(on_floor(), Controls { up: true, ..press() }, 1);
        assert_eq!(world.character(0).aim.units(), 32768 + 512);
        let mut disarmed = world.clone();
        disarmed.character_mut(0).weapon_in_use = false;
        assert_eq!(play(disarmed, up, 1).character(0).aim.units(), 32768 + 512);
        let aside = play(world.clone(), Controls { left: true, ..up }, 1);
        let shooter = aside.character(0);
        assert_eq!(
            (shooter.aim, shooter.facing),
            (GroundAim::from_units(32768 + 512), Facing::Right)
        );

        let world = play(world, Controls { up: true, ..release() }, 1);
        assert_eq!(world.character(0).aim.units(), 32768 + 1024);
        let world = play(world, up, 1);
        let shooter = world.character(0);
        assert_eq!((shooter.state, shooter.aim.units()), (State::AfterShot, 32768 + 1536));
        // The shot went with the aim of its own frame.
        let expected = shot(
            shooter,
            LAUNCHER,
            unit_vector(shooter.aim.direction(Facing::Right)),
            shooter.power,
        );
        // It comes after the shooter in the movement order.
        let expected = Projectile { place_in_order: 2, owner: Some(0), ..expected };
        assert_eq!(world.projectiles().next(), Some(&expected));
    }

    #[test]
    fn the_aim_moves_on_after_the_shot_until_the_character_stands_again() {
        for (key, step) in [
            (Controls { up: true, ..Controls::default() }, 512),
            (Controls { down: true, ..Controls::default() }, -512),
        ] {
            let aim_of = |world: &World| world.character(0).aim.units();
            let mut world = play(play(on_floor(), press(), 1), release(), 1);
            world = play(world, Controls::default(), 1);
            for state in [State::AfterShot, State::ShotDone] {
                let before = aim_of(&world);
                assert_eq!(world.character(0).state, state);
                // A key to the side stops that.
                let aside = play(world.clone(), Controls { right: true, ..key }, 1);
                assert_eq!(aim_of(&aside), before);
                world = play(world, key, 1);
                assert_eq!(aim_of(&world), before + step);
            }
            // The power is still that of the shot, and the weapon was not raised anew.
            let shooter = world.character(0);
            assert_eq!((shooter.state, shooter.power.units()), (State::Standing, 873));
        }
    }

    #[test]
    fn a_shot_needs_a_weapon_that_may_be_used() {
        let pressed_left = Controls { left: true, ..press() };
        let press_when = |weapon_in_use, weapons_enabled| {
            let mut shooter = on_floor().character(0).clone();
            shooter.weapon_in_use = weapon_in_use;
            let situation = Situation { weapons_enabled, ..orders(pressed_left)[0].situation };
            press_trigger(&mut shooter, &pressed_left, &situation);
            (shooter.state, shooter.facing)
        };
        assert_eq!(press_when(false, true), (State::Charging, Facing::Left));
        assert_eq!(press_when(true, true), (State::Standing, Facing::Right));
        assert_eq!(press_when(false, false), (State::Standing, Facing::Right));
    }

    #[test]
    fn a_shot_is_a_weapon_use_until_the_character_stands_again() {
        let world = play(on_floor(), press(), 1);
        let shooter = world.character(0);
        assert_eq!((shooter.weapon_in_use, shooter.idle_frames), (true, 0));
        let mut world = play(world, release(), 1);
        for state in [State::Firing, State::AfterShot, State::ShotDone] {
            let shooter = world.character(0);
            assert_eq!(
                (shooter.state, shooter.weapon_in_use, shooter.idle_frames),
                (state, true, 0)
            );
            world = play(world, Controls::default(), 1);
        }
        let shooter = world.character(0);
        assert_eq!((shooter.state, shooter.weapon_in_use), (State::Standing, false));
    }

    #[test]
    fn another_press_does_not_disturb_the_shot() {
        let mut world = play(on_floor(), press(), 5);
        assert_eq!(world.character(0).power.units(), 5 * 873);
        for state in [State::Firing, State::AfterShot, State::ShotDone] {
            world.character_mut(0).state = state;
            press_trigger(world.character_mut(0), &press(), &orders(press())[0].situation);
            let shooter = world.character(0);
            assert_eq!((shooter.state, shooter.power.units()), (state, 5 * 873));
        }
    }

    #[test]
    fn a_press_released_at_once_shoots_without_power() {
        let world = play(on_floor(), Controls { fire_release: true, ..press() }, 1);
        assert_eq!(world.character(0).state, State::Firing);
        let world = play(world, Controls::default(), 1);
        let projectile = world.projectiles().next().unwrap();
        assert_eq!((projectile.position.x.pixel(), projectile.velocity), (514, Vector::ZERO));
    }

    #[test]
    fn the_launcher_aims_all_the_way_down_and_up() {
        let hold = |controls| play(on_floor(), controls, 200);
        let down = hold(Controls { down: true, ..Controls::default() });
        assert_eq!((down.character(0).aim.units(), down.character(0).state), (0, State::Aiming));
        let up = hold(Controls { up: true, ..Controls::default() });
        assert_eq!(up.character(0).aim, GroundAim::STRAIGHT_UP);
    }

    #[test]
    fn taking_aim_settles_it_and_forgets_the_power() {
        let mut world = on_floor();
        world.character_mut(0).aim = GroundAim::from_units(40000);
        world.character_mut(0).power = Fixed::from_units(5000);
        let world = play(world, Controls::default(), 25);
        let shooter = world.character(0);
        assert_eq!((shooter.state, shooter.aim.units()), (State::Aiming, 39936));
        assert_eq!(shooter.power, Fixed::ZERO);
    }

    #[test]
    fn a_shooter_first_turns_to_the_held_direction() {
        let world = play(on_floor(), Controls { left: true, ..press() }, 1);
        assert_eq!(world.character(0).facing, Facing::Left);
        assert_eq!(world.character(0).position, on_floor().character(0).position);
    }

    #[test]
    fn nothing_is_fired_from_the_air_or_with_weapons_disabled() {
        use State::*;
        for state in [Crouch, Jumping, Landing, Falling, StopPause, RopeFall] {
            let mut character = on_floor().character(0).clone();
            character.state = state;
            let situation = orders(press())[0].situation;
            assert_eq!(press_trigger(&mut character, &press(), &situation), None);
            assert_eq!(character.state, state);
        }
        let mut character = on_floor().character(0).clone();
        let disabled = Situation { weapon: Weapon::LAUNCHER, ..Situation::default() };
        press_trigger(&mut character, &press(), &disabled);
        assert_eq!(character.state, Standing);
    }

    #[test]
    fn a_shot_from_the_rope_flies_as_the_character_swings() {
        let mut character = Character::standing_at(vector(6553600, 6553600), Facing::Right);
        character.state = State::Rope;
        character.velocity = vector(-524288, 147237);
        let situation = orders(press())[0].situation;
        let mut thrown = |velocity| {
            character.velocity = velocity;
            let projectile =
                press_trigger(&mut character, &press(), &situation).and_then(Shot::body).unwrap();
            (projectile, character.power.units())
        };
        // The coarse length is 540672, so the power is 22528 and the direction (-63550, 17846).
        let (projectile, power) = thrown(vector(-524288, 147237));
        assert_eq!(power, 22528);
        assert_eq!(projectile.position, vector(6553600 - 14 * 63550, 6553600 + 14 * 17846));
        assert_eq!(projectile.velocity, vector(-21846 * 24, 6134 * 24));

        // Hanging still, it only drops, however slightly the character moves.
        let (dropped, power) = thrown(vector(-15000, 0));
        assert_eq!(dropped.position, vector(6553600, 6553600 + 14 * 65536));
        assert_eq!((dropped.velocity, power), (vector(0, 624 * 24), 624));
        let (dropped, power) = thrown(Vector::ZERO);
        assert_eq!((dropped.velocity, power), (Vector::ZERO, 0));
    }

    /// Somebody on a rope of 50 pixels under a ceiling, with down held.
    fn on_the_rope() -> World {
        let land = land_where(|_, row| row >= 177 || row <= 100);
        let place = Vector::ZERO.offset_pixels(500, 150);
        let mut hanger = Character::standing_at(place, Facing::Right);
        hanger.state = State::RopeFall;
        hanger.rope.chain = None;
        hanger.rope.shot.direction = Angle::HALF_TURN;
        (hanger.rope.attached_this_turn, hanger.rope.shots_left) = (true, -1);
        let mut world = World::new(Rules::default(), land, vec![hanger]);
        world = play(world, press(), 1);
        while world.character(0).state != State::Rope {
            world = play(world, Controls::default(), 1);
        }
        world
    }

    /// Some other weapon than the launcher. Nothing flies off when it is used.
    const DESCRIBED: OtherWeapon = OtherWeapon {
        number: 0,
        lowest_aim: GroundAim::STRAIGHT_DOWN,
        highest_aim: GroundAim::STRAIGHT_UP,
        aim_step: AimStep::Still,
        is_charged: false,
        power: Fixed::from_units(3276),
        rows_after_shot: 6,
        works_in_jump: false,
        is_aimed_in_use: true,
        select_clamps: false,
    };

    fn use_on_rope(world: World, weapon: Weapon) -> World {
        let mut orders = orders(press());
        orders[0].situation.weapon = weapon;
        world.advance(&orders)
    }

    /// As the rows of a case say after such a use: no weapon in hand, and none enabled.
    fn play_without_weapon(world: World, controls: Controls) -> World {
        let situation = Situation { has_turn: true, ..Situation::default() };
        world.advance(&[Orders { controls, situation }])
    }

    #[test]
    fn a_use_from_the_rope_only_sets_the_power_of_the_character() {
        // The power follows from the speed after the physics pass of the same frame.
        let swinging = || {
            let mut world = on_the_rope();
            world.character_mut(0).velocity = vector(-524288, 147237);
            world
        };
        let plain = swinging()
            .advance(&[Orders { situation: orders(press())[0].situation, ..Orders::default() }]);
        let flown = swinging().after_flight(&orders(press()));
        let from_speed = flown.character(0).velocity.coarse_length().units() / 24;
        assert!(from_speed > 10000);
        for (weapon, power, shots) in
            [(Weapon::LAUNCHER, from_speed, 1), (Weapon::Described(DESCRIBED), 3276, 0)]
        {
            let used = use_on_rope(swinging(), weapon);
            assert_eq!(used.projectiles().count(), shots);
            let mut expected = plain.character(0).clone();
            assert_eq!((expected.state, expected.weapon_in_use), (State::Rope, false));
            assert!(expected.rope.chain.is_some());
            expected.power = Fixed::from_units(power);
            assert_eq!(*used.character(0), expected);
        }
    }

    #[test]
    fn after_a_use_from_the_rope_fire_uses_nothing_more_but_still_shoots_the_rope_again() {
        let let_go = Controls { jumps: 1, ..Controls::default() };
        for (weapon, shots) in [(Weapon::LAUNCHER, 1), (Weapon::Described(DESCRIBED), 0)] {
            let used = use_on_rope(on_the_rope(), weapon);
            let power = used.character(0).power;
            let pressed = play_without_weapon(used, press());
            let presser = pressed.character(0);
            assert_eq!((presser.state, presser.power), (State::Rope, power));
            assert!(!presser.rope.shot_flying);
            assert_eq!(pressed.projectiles().count(), shots);

            let shot = play_without_weapon(play_without_weapon(pressed, let_go), press());
            assert_eq!(shot.character(0).state, State::RopeFall);
            assert!(shot.character(0).rope.shot_flying);
        }
    }

    #[test]
    fn roping_goes_on_for_the_rest_of_the_turn_after_a_use_from_the_rope() {
        let let_go = Controls { jumps: 1, ..Controls::default() };
        let mut world = use_on_rope(on_the_rope(), Weapon::Described(DESCRIBED));
        for _ in 0..3 {
            world = play_without_weapon(world, let_go);
            assert_eq!(world.character(0).state, State::RopeFall);
            world = play_without_weapon(world, press());
            while world.character(0).rope.shot_flying {
                world = play_without_weapon(world, Controls::default());
            }
            assert_eq!(world.character(0).state, State::Rope);
        }
    }
}
