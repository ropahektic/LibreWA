//! The last part of a frame: the character does what its state and the held keys call for.
//!
//! Rules: specs/03-standing-walking-jumping.md; shooting in 06, dying in 08.

use crate::aim::GroundAim;
use crate::character::{Character, State};
use crate::close_hit::{self, CloseHit};
use crate::contact::direction_of_motion;
use crate::controls::{receive_weapon, Orders, Situation, TurnStart, Vertical, Weapon};
use crate::digger::{self, CutterStep};
use crate::fixed::Fixed;
use crate::glider;
use crate::jumping::take_off;
use crate::launcher::{self, Shot};
use crate::obstacles::Bystander;
use crate::picture::Cut;
use crate::rope::keys::{fall_off, lose_hold, pull, stop_beside_map};
use crate::rope::shot::fly_shot;
use crate::rope::spring;
use crate::rules::{Rules, TurnEndHold};
use crate::thruster;
use crate::tools;
use crate::unrecorded::{
    leave_spring_rope_after_turn, rope_outlasts_pause, rope_outlasts_turn, UPPERCUT_WAIT_AT_REST,
};
use crate::vector::Vector;
use crate::walking::walk;
use crate::weapon_record;
use crate::world::Scene;

/// Falling this fast, a character loses control and tumbles.
const TUMBLING_FALL_SPEED: Fixed = Fixed::from_pixels(8);
/// After this many idle frames a standing character raises its weapon.
const IDLE_FRAMES_BEFORE_AIMING: i32 = 25;
/// So many frames after it has begun to die, a character goes off.
const FRAMES_OF_DYING: i32 = 86;
/// How far somebody has to have got up for the hard landing not to count any more. Recorded once, so
/// the true limit may be anywhere from 44089 to 44756.
const HARD_LANDING_IS_OVER: Fixed = Fixed::from_units(44136);

/// What a character may do that reaches beyond itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deed {
    Shoots(Shot),
    /// It hits whoever is beside it and cuts the land.
    Digs {
        hit: CloseHit,
        cut: Cut,
        place: Vector,
    },
    /// The cutter hits and cuts ahead, and the character follows it if it can.
    Cuts(CutterStep),
    /// The borer takes its frame, which needs the world's random numbers.
    Bores,
    /// It lays the beam that it has in hand.
    LaysBeam,
    /// Its glider opens without any key.
    OpensGlider,
    /// It goes off, and is gone.
    Dies,
    /// It is gone in the water, without a blast or a grave.
    Sinks,
}

/// Goes through what one character does in a frame, and returns what the world has to see to. The
/// order of these parts matters: swapping any two changes what the character does. `bystanders` are
/// the others on their feet, as whoever acted earlier in this frame has left them.
pub fn act(
    character: &mut Character,
    orders: &Orders,
    bystanders: &[Bystander],
    scene: &Scene,
) -> Option<Deed> {
    fly_shot(character, scene);
    count_idle_frame(character, &orders.situation, scene.rules);
    character.run_clock();
    // Whoever got to the kill line in a single frame is gone without ever having drowned.
    if character.position.y.pixel() >= scene.rules.kill_row {
        character.lose_health(character.health);
        return Some(Deed::Sinks);
    }
    drown_in_water(character, scene.rules);
    let opens_glider = lose_control_when_falling_fast(character, &orders.situation, scene);
    follow_direction_keys(character, orders, bystanders, scene);
    let deed = take_time(character, scene);
    move_on_to_next_state(character, &orders.situation);
    react_to_moving_or_stopping(character);
    if character.state == State::Rope {
        stop_beside_map(character, scene.rules);
    }
    // Whoever acts later in this frame already passes through the dying.
    if orders.situation.starts_dying {
        character.start_dying();
    }
    character.finish_weapon_use();
    if opens_glider {
        return Some(Deed::OpensGlider);
    }
    deed
}

fn drown_in_water(character: &mut Character, rules: &Rules) {
    if !character.in_water || character.state == State::Drowning {
        return;
    }
    // Its shot may have stuck in this very frame.
    if character.state == State::Rope {
        lose_hold(character, rules);
    }
    character.start_drowning();
}

/// Shooting and dying take their frames, whatever the player does.
fn take_time(character: &mut Character, scene: &Scene) -> Option<Deed> {
    match character.state {
        State::Charging => {
            launcher::charge(character);
            None
        }
        State::Firing => finish_firing(character, scene),
        State::Chopping => chop(character),
        State::JumpingTo => {
            tools::jump_on(character);
            None
        }
        State::Uppercut if character.velocity.y < Fixed::ZERO => Some(Deed::Digs {
            hit: CloseHit::uppercut(character),
            cut: Cut::Uppercut,
            place: close_hit::uppercut_cut_place(character),
        }),
        State::Cutting => Some(Deed::Cuts(digger::cutter_step(character))),
        State::Boring => Some(Deed::Bores),
        State::AfterShot => {
            if character.wait_after_shot > 0 {
                character.wait_after_shot -= 1;
            } else if character.shot_weapon == Weapon::Thrown(weapon_record::HERD_WALKER) {
                // The herd walker's use has no row of shot_done.
                character.stand();
            } else {
                character.enter(State::ShotDone);
            }
            None
        }
        State::ShotDone => {
            if character.shots_left > 0 {
                // There is more to come, and the weapon stays raised.
                character.enter(State::Aiming);
            } else {
                character.stand();
                if character.shot_weapon == Weapon::Beam {
                    return Some(Deed::LaysBeam);
                }
            }
            None
        }
        State::Dying => {
            character.frames_dying += 1;
            (character.frames_dying == FRAMES_OF_DYING).then_some(Deed::Dies)
        }
        _ => None,
    }
}

/// Some tools take the character elsewhere at the end of firing, where others send something off.
fn finish_firing(character: &mut Character, scene: &Scene) -> Option<Deed> {
    match character.shot_weapon {
        Weapon::JumpTo if character.wait_before_shot == 0 => {
            tools::begin_jump(character, scene.land, scene.rules);
            None
        }
        Weapon::Thruster if character.wait_before_shot == 0 => {
            thruster::start(character, scene.rules);
            None
        }
        // A digging tool digs in the frame in which it starts.
        Weapon::Cutter if character.wait_before_shot == 0 => {
            digger::start_cutter(character);
            Some(Deed::Cuts(digger::cutter_step(character)))
        }
        Weapon::Borer if character.wait_before_shot == 0 => {
            digger::start_borer(character);
            Some(Deed::Bores)
        }
        // Firing shows only in the frame of the press; then the chop has a state of its own.
        Weapon::Chop => chop(character),
        _ => launcher::fire(character).map(Deed::Shoots),
    }
}

fn chop(character: &mut Character) -> Option<Deed> {
    close_hit::chop_on(character).map(|hit| Deed::Shoots(Shot::Close(hit)))
}

/// What the game around the character has in store for it at the end of the frame.
pub fn react_to_turn(character: &mut Character, situation: &Situation, rules: &Rules) {
    let hold = rules.rope.turn_end_hold;
    if situation.turn_starts == Some(TurnStart::AfterSteps) {
        character.begin_turn();
    }
    receive_weapon(character, &situation.late_weapon);
    if situation.turn_pauses
        && character.state == State::Rope
        && !rope_outlasts_pause(hold, character.health)
    {
        fall_off(character, rules);
    }
    // A retreat ends with a pause.
    if situation.turn_pauses && character.state == State::Thrusting {
        character.enter(State::Falling);
    }
    if situation.turn_ends {
        character.end_shot();
        if hold == TurnEndHold::Nobody {
            character.rope.attached_this_turn = false;
        }
        match character.state {
            State::Rope => end_turn_on_rope(character, rules),
            State::Thrusting => character.enter(State::Falling),
            State::SpringRope => leave_spring_rope_after_turn(character, rules),
            State::Gliding => character.stand(),
            // Whatever it had in hand is put away.
            state if state == State::Aiming || state.is_shooting() => character.stand(),
            _ => {}
        }
    }
}

fn end_turn_on_rope(character: &mut Character, rules: &Rules) {
    let is_moving = character.is_moving();
    if rope_outlasts_turn(rules.rope.turn_end_hold, is_moving) {
        return;
    }
    lose_hold(character, rules);
    if is_moving {
        character.tumble();
    } else {
        character.stand();
    }
}

fn count_idle_frame(character: &mut Character, situation: &Situation, rules: &Rules) {
    let at_play = situation.has_turn && !situation.turn_paused;
    if !at_play || character.weapon_in_use || character.is_moving() {
        return;
    }
    character.idle_frames += 1;
    let bored = character.idle_frames >= IDLE_FRAMES_BEFORE_AIMING;
    let armed = situation.weapon_raised_when_idle && situation.weapons_enabled;
    if bored && armed && matches!(character.state, State::Standing | State::Waiting) {
        raise_weapon(character, situation, rules);
    }
}

/// Starts aiming. A rope that is taken up from rest is first brought into the range that can be
/// aimed at.
pub(crate) fn raise_weapon(character: &mut Character, situation: &Situation, rules: &Rules) {
    let from_rest = matches!(character.state, State::Standing | State::Waiting | State::StopPause);
    match situation.weapon {
        Weapon::Rope if from_rest => {
            character.aim = character.aim.settled(rules.rope.aim_floor);
            character.enter(State::Aiming);
        }
        Weapon::Described(weapon) => character.raise_described(&weapon),
        weapon => match weapon.aim_range() {
            Some(range) => character.raise_within(range),
            None => character.enter(State::Aiming),
        },
    }
}

fn is_shot_flying(character: &Character, situation: &Situation) -> bool {
    situation.recorded_shot.unwrap_or(character.rope.shot_flying)
}

/// Up and down aim the weapon, also during its use.
fn move_aim(character: &mut Character, key: Vertical, situation: &Situation, rules: &Rules) {
    let is_using_weapon = character.state.is_using_weapon();
    let may_aim = if is_using_weapon {
        // The game around the character may have taken the weapon away.
        character.weapon_in_use
    } else {
        situation.weapons_enabled && !character.weapon_in_use
    };
    if !may_aim {
        return;
    }
    let (lowest, highest) = match situation.weapon {
        Weapon::Rope => (rules.rope.aim_floor, GroundAim::STRAIGHT_UP),

        Weapon::Described(weapon) => return weapon.move_aim(character, key),
        weapon => match weapon.aim_range() {
            Some(range) => range,
            None => return,
        },
    };
    if !is_using_weapon && character.state != State::Aiming {
        raise_weapon(character, situation, rules);
    }
    let notch = situation.weapon.aim_notch();
    character.aim = character.aim.moved(key, notch).settled_within(lowest, highest);
}

/// Returns whether the glider has opened instead of the tumble.
fn lose_control_when_falling_fast(
    character: &mut Character,
    situation: &Situation,
    scene: &Scene,
) -> bool {
    if matches!(character.state, State::Jumping | State::Falling | State::Sliding) {
        character.fall_hurt = scene.rules.fall_damage;
        if character.velocity.y >= TUMBLING_FALL_SPEED {
            // The angle goes on, and the glider's keys already act in this frame.
            if glider::opens_by_itself(situation) {
                glider::open(character);
                return true;
            }
            character.tumble();
        }
    }
    false
}

fn follow_direction_keys(
    character: &mut Character,
    orders: &Orders,
    bystanders: &[Bystander],
    scene: &Scene,
) {
    let Orders { controls, situation } = orders;
    match character.state {
        State::Rope => return pull(character, controls, bystanders, scene),
        State::SpringRope => return spring::pull(character, controls, bystanders, scene),
        State::Thrusting => return thruster::steer(character, controls, scene.rules),
        State::Gliding => return glider::steer(character, controls, scene.rules),
        _ => {}
    }
    if let (None, Some(step), true) =
        (controls.direction(), controls.vertical(), character.state.is_using_weapon())
    {
        return move_aim(character, step, situation, scene.rules);
    }
    // A character waits for its rope shot.
    if !character.state.is_idle() || is_shot_flying(character, situation) {
        return;
    }
    if let Some(direction) = controls.direction() {
        let may_turn = !controls.no_turn;
        let is_past_edge =
            walk(character, direction, may_turn, situation.input_locked, bystanders, scene);
        if is_past_edge && situation.has_turn && situation.weapon == Weapon::SpringRope {
            spring::catch(character, bystanders, scene);
        }
        return;
    }
    if character.state == State::Walking {
        character.stand();
    }
    if let Some(step) = controls.vertical() {
        move_aim(character, step, situation, scene.rules);
    }
}

/// States that end by themselves.
fn move_on_to_next_state(character: &mut Character, situation: &Situation) {
    let clock_finished = character.clock.is_some_and(|clock| clock.is_finished());
    if character.state == State::GettingUp
        && character.clock.is_some_and(|clock| clock.elapsed >= HARD_LANDING_IS_OVER)
    {
        character.hard_landing = false;
    }
    match character.state {
        State::Crouch if clock_finished => take_off(character),
        State::Landing | State::GettingUp if clock_finished => character.finish_recovery(),
        State::Sliding if !character.is_moving() => character.get_up_from_slide(),
        State::RopeShot if !is_shot_flying(character, situation) => match situation.weapon {
            Weapon::None => character.stand(),
            _ => character.enter(State::Aiming),
        },
        State::Blown | State::Skimmed => {
            if let Some(direction) = direction_of_motion(character) {
                character.facing = direction;
            }
        }
        _ => {}
    }
}

/// Flight ends when the character has stopped; anything on the ground ends when it moves.
fn react_to_moving_or_stopping(character: &mut Character) {
    use State::*;
    let moving = character.is_moving();
    match character.state {
        Uppercut if !moving => {
            character.enter(AfterShot);
            character.wait_after_shot = UPPERCUT_WAIT_AT_REST;
        }
        Jumping | Falling | Tumbling | Blown | Skimmed | RopeFall | Gliding if !moving => {
            character.stand();
            if !character.rope.shot_flying {
                character.rope.attached_this_turn = false;
            }
        }
        Crouch | Landing | GettingUp | RopeShot | Charging | Firing | AfterShot | ShotDone
        | JumpingTo | Chopping
            if moving =>
        {
            character.enter(Falling)
        }
        state if state.is_idle() && moving => character.enter(Falling),
        _ => {}
    }
}

#[cfg(test)]
mod tests;
