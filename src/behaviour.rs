//! The last part of a frame: the character does what its state and the held keys call for.
//!
//! Rules: specs/03-standing-walking-jumping.md; shooting in 06, dying in 08.

use crate::aim::GroundAim;
use crate::bazooka;
use crate::character::{Character, State};
use crate::contact::direction_of_motion;
use crate::controls::{Orders, Situation, TurnStart, Vertical, Weapon};
use crate::fixed::Fixed;
use crate::jumping::take_off;
use crate::obstacles::Bystander;
use crate::projectile::Projectile;
use crate::rope::keys::{fall_off, lose_hold, pull, stop_beside_map};
use crate::rope::shot::fly_shot;
use crate::rules::{Rules, TurnEndHold};
use crate::unrecorded::{rope_outlasts_pause, rope_outlasts_turn, TURN_END_TUMBLES_ROPE_FALL};
use crate::walking::walk;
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
    Shoots(Projectile),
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
        character.health = 0;
        return Some(Deed::Sinks);
    }
    drown_in_water(character, scene.rules);
    lose_control_when_falling_fast(character, scene);
    follow_direction_keys(character, orders, bystanders, scene);
    let deed = take_time(character);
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
fn take_time(character: &mut Character) -> Option<Deed> {
    match character.state {
        State::Charging => {
            bazooka::charge(character);
            None
        }
        State::Firing => bazooka::fire(character).map(Deed::Shoots),
        State::AfterShot => {
            if character.wait_after_shot > 0 {
                character.wait_after_shot -= 1;
            } else {
                character.enter(State::ShotDone);
            }
            None
        }
        State::ShotDone => {
            // One shot per turn. A weapon with more to come would stay raised.
            character.stand();
            None
        }
        State::Dying => {
            character.frames_dying += 1;
            (character.frames_dying == FRAMES_OF_DYING).then_some(Deed::Dies)
        }
        _ => None,
    }
}

/// What the game around the character has in store for it at the end of the frame.
pub fn react_to_turn(character: &mut Character, situation: &Situation, rules: &Rules) {
    let hold = rules.rope.turn_end_hold;
    if situation.turn_starts == Some(TurnStart::ByItself) {
        character.begin_turn();
    }
    if situation.turn_pauses
        && character.state == State::Rope
        && !rope_outlasts_pause(hold, character.health)
    {
        fall_off(character, rules);
    }
    if situation.turn_ends {
        character.end_shot();
        if hold == TurnEndHold::Nobody {
            character.rope.attached_this_turn = false;
        }
        match character.state {
            State::Rope => end_turn_on_rope(character, rules),
            // Whatever it had in hand is put away.
            state if state == State::Aiming || state.is_shooting() => character.stand(),
            State::RopeFall if TURN_END_TUMBLES_ROPE_FALL => character.tumble(),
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
    if bored && armed && matches!(character.state, State::Standing | State::StandingAfterTurn) {
        raise_weapon(character, situation, rules);
    }
}

/// Starts aiming. A rope that is taken up from rest is first brought into the range that can be
/// aimed at.
pub(crate) fn raise_weapon(character: &mut Character, situation: &Situation, rules: &Rules) {
    let from_rest =
        matches!(character.state, State::Standing | State::StandingAfterTurn | State::StopPause);
    match situation.weapon {
        Weapon::Bazooka => character.raise_bazooka(),
        Weapon::Rope if from_rest => {
            character.aim = character.aim.settled(rules.rope.aim_floor);
            character.enter(State::Aiming);
        }
        Weapon::Described(weapon) => character.raise_described(&weapon),
        _ => character.enter(State::Aiming),
    }
}

fn is_shot_flying(character: &Character, situation: &Situation) -> bool {
    situation.recorded_shot.unwrap_or(character.rope.shot_flying)
}

/// Up and down aim the weapon, also while it charges.
fn move_aim(character: &mut Character, key: Vertical, situation: &Situation, rules: &Rules) {
    let preparing_shot = character.state.is_preparing_shot();
    let may_aim = if preparing_shot {
        // The game around the character may have taken the weapon away.
        character.weapon_in_use
    } else {
        situation.weapons_enabled && !character.weapon_in_use
    };
    if !may_aim {
        return;
    }
    let floor = match situation.weapon {
        Weapon::Rope => rules.rope.aim_floor,
        Weapon::Bazooka => GroundAim::STRAIGHT_DOWN,
        Weapon::Described(weapon) => return weapon.move_aim(character, key),
        Weapon::None | Weapon::JumpWeapon | Weapon::Other => return,
    };
    if !preparing_shot && character.state != State::Aiming {
        raise_weapon(character, situation, rules);
    }
    character.aim = character.aim.moved(key, GroundAim::NOTCH).settled(floor);
}

fn lose_control_when_falling_fast(character: &mut Character, scene: &Scene) {
    if matches!(character.state, State::Jumping | State::Falling | State::Sliding) {
        character.fall_hurt = scene.rules.fall_damage;
        if character.velocity.y >= TUMBLING_FALL_SPEED {
            character.tumble();
        }
    }
}

fn follow_direction_keys(
    character: &mut Character,
    orders: &Orders,
    bystanders: &[Bystander],
    scene: &Scene,
) {
    let Orders { controls, situation } = orders;
    if character.state == State::Rope {
        return pull(character, controls, bystanders, scene);
    }
    if let (None, Some(step), true) =
        (controls.direction(), controls.vertical(), character.state.is_preparing_shot())
    {
        return move_aim(character, step, situation, scene.rules);
    }
    // A character waits for its rope shot.
    if !character.state.is_idle() || is_shot_flying(character, situation) {
        return;
    }
    if let Some(direction) = controls.direction() {
        let may_turn = !controls.no_turn;
        walk(character, direction, may_turn, situation.input_locked, bystanders, scene);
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
        State::Blown | State::BlownOffWater => {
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
        Jumping | Falling | Tumbling | Blown | BlownOffWater | RopeFall if !moving => {
            character.stand();
            if !character.rope.shot_flying {
                character.rope.attached_this_turn = false;
            }
        }
        Crouch | Landing | GettingUp | RopeShot | Charging | Firing | AfterShot | ShotDone
            if moving =>
        {
            character.enter(Falling)
        }
        state if state.is_idle() && moving => character.enter(Falling),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::angle::Angle;
    use crate::character::Facing;
    use crate::controls::{Controls, Selection};
    use crate::land::tests::{flat_floor, land_where};
    use crate::rope::chain::Chain;
    use crate::rope::shot::Shot;
    use crate::vector::Vector;
    use crate::world::World;

    fn with_rope(controls: Controls) -> Orders {
        let situation = Situation {
            has_turn: true,
            weapon: Weapon::Rope,
            weapons_enabled: true,
            ..Situation::default()
        };
        Orders { controls, situation }
    }

    fn standing_in_row_170() -> Character {
        Character::standing_at(Vector::ZERO.offset_pixels(500, 170), Facing::Right)
    }

    #[test]
    fn the_first_step_of_the_aim_starts_from_a_notch() {
        let aim_after = |state, aim, controls| {
            let mut character = standing_in_row_170();
            character.state = state;
            character.aim = GroundAim::from_units(aim);
            let (land, rules) = (flat_floor(), Rules::default());
            let scene = Scene { frame: 1, land: &land, rules: &rules };
            follow_direction_keys(&mut character, &with_rope(controls), &[], &scene);
            assert_eq!(character.state, State::Aiming);
            character.aim.units()
        };
        let up = Controls { up: true, ..Controls::default() };
        let down = Controls { down: true, ..Controls::default() };
        assert_eq!(aim_after(State::Walking, 40000, up), 39936 + 512);
        assert_eq!(aim_after(State::Standing, 100, up), 32768 + 512);
        assert_eq!(aim_after(State::Aiming, 100, up), 32768);
        assert_eq!(aim_after(State::Standing, 65536, up), 65536);
        assert_eq!(aim_after(State::Standing, 40960, down), 40960 - 512);
    }

    #[test]
    fn an_idle_character_raises_only_some_weapons_and_none_while_busy() {
        let after_25th_frame = |weapon_raised_when_idle, weapon_in_use| {
            let mut character = standing_in_row_170();
            character.idle_frames = 24;
            character.weapon_in_use = weapon_in_use;
            let situation = Situation {
                has_turn: true,
                weapon: Weapon::Other,
                weapons_enabled: true,
                weapon_raised_when_idle,
                ..Situation::default()
            };
            count_idle_frame(&mut character, &situation, &Rules::default());
            (character.state, character.idle_frames)
        };
        assert_eq!(after_25th_frame(true, false), (State::Aiming, 25));
        assert_eq!(after_25th_frame(false, false), (State::Standing, 25));
        assert_eq!(after_25th_frame(true, true), (State::Standing, 24));
    }

    #[test]
    fn the_blown_look_where_they_fly_and_stand_once_they_stop() {
        let (land, rules) = (flat_floor(), Rules::default());
        let scene = Scene { frame: 1, land: &land, rules: &rules };
        for state in [State::Blown, State::BlownOffWater] {
            let after = |facing, speed| {
                let mut character = standing_in_row_170();
                (character.state, character.facing) = (state, facing);
                character.velocity.x = Fixed::from_units(speed);
                act(&mut character, &Orders::default(), &[], &scene);
                (character.state, character.facing)
            };
            assert_eq!(after(Facing::Right, -26214), (state, Facing::Right));
            assert_eq!(after(Facing::Right, -26215), (state, Facing::Left));
            assert_eq!(after(Facing::Left, 26214), (state, Facing::Left));
            assert_eq!(after(Facing::Left, 26215), (state, Facing::Right));
            assert_eq!(after(Facing::Left, 0), (State::Standing, Facing::Left));
        }
    }

    #[test]
    fn the_end_of_the_turn_ends_aiming_and_every_shot() {
        use State::*;
        let after_turn_end = |state: State| {
            let mut character = standing_in_row_170();
            (character.state, character.weapon_in_use) = (state, state.is_shooting());
            character.rope.shot_flying = state == RopeShot;
            let situation = Situation { turn_ends: true, ..with_rope(Controls::NONE).situation };
            react_to_turn(&mut character, &situation, &Rules::default());
            assert!(!character.rope.shot_flying);
            (character.state, character.weapon_in_use)
        };
        for state in [Charging, Firing, AfterShot, ShotDone, RopeShot, Aiming] {
            assert_eq!(after_turn_end(state), (Standing, false), "{state:?}");
        }
        for state in [StandingAfterTurn, Walking, Crouch, Jumping, Landing, Falling, Dying] {
            assert_eq!(after_turn_end(state), (state, false), "{state:?}");
        }
    }

    #[test]
    fn a_busy_character_neither_aims_nor_fires_the_rope() {
        let mut character = standing_in_row_170();
        let (land, rules) = (flat_floor(), Rules::default());
        let scene = Scene { frame: 1, land: &land, rules: &rules };
        let mut orders = with_rope(Controls { up: true, fire: true, ..Controls::default() });
        character.weapon_in_use = true;
        crate::controls::obey(&mut character, &mut orders, &rules);
        follow_direction_keys(&mut character, &orders, &[], &scene);
        assert_eq!((character.state, character.rope.shot_flying), (State::Standing, false));
    }

    #[test]
    fn a_standing_character_ignores_all_directions_while_its_shot_flies() {
        let mut character = standing_in_row_170();
        character.rope.shot_flying = true;
        let before = character.clone();
        let (land, rules) = (flat_floor(), Rules::default());
        let scene = Scene { frame: 1, land: &land, rules: &rules };
        let held = Controls { up: true, right: true, ..Controls::default() };
        for controls in [held, Controls { right: false, ..held }] {
            follow_direction_keys(&mut character, &with_rope(controls), &[], &scene);
            assert_eq!(character, before);
        }
    }

    #[test]
    fn a_character_shoots_swings_lets_go_and_shoots_again() {
        let land = land_where(|_, row| row >= 177 || row <= 100);
        let mut character = standing_in_row_170();
        character.aim = GroundAim::STRAIGHT_UP;
        let mut world = World::new(Rules::default(), land, vec![character]);
        let mut play = |controls: Controls, frames: usize| {
            for _ in 0..frames {
                world = world.clone().advance(&[with_rope(controls)]);
            }
            world.character(0).clone()
        };
        let nothing = Controls::default();
        let fire = Controls { fire: true, ..nothing };
        let up = Controls { up: true, ..nothing };
        let right = Controls { right: true, ..nothing };
        let let_go_and_fire = Controls { jumps: 1, ..fire };

        // The ceiling is 70 pixels away: the fourth frame of the shot gets there.
        assert_eq!(play(fire, 1).state, State::RopeShot);
        assert_eq!(play(nothing, 2).state, State::RopeShot);
        assert_eq!(play(nothing, 1).state, State::Rope);
        let reeled_in = play(up, 5);
        assert_eq!(reeled_in.rope.chain.as_ref().unwrap().length, Fixed::from_pixels(50));
        let swinging = play(right, 10);
        assert!(swinging.position.x > reeled_in.position.x);

        let falling = play(let_go_and_fire, 1);
        assert_eq!((falling.state, &falling.rope.chain), (State::RopeFall, &None));
        assert!(falling.rope.shot_flying);
        assert!(falling.velocity.x > Fixed::ZERO);
        let caught = play(nothing, 3);
        assert_eq!(caught.state, State::Rope);
        assert!(caught.rope.chain.unwrap().anchor.x > Fixed::from_pixels(500));
    }

    /// State, idle count and weapon use one frame after `character` gets `controls`, under a
    /// ceiling whose lowest row is `ceiling`.
    fn after_a_frame(character: Character, controls: Controls, ceiling: i32) -> (State, i32, bool) {
        let land = land_where(move |_, row| row >= 177 || row <= ceiling);
        let world = World::new(Rules::default(), land, vec![character]);
        let after = world.advance(&[with_rope(controls)]).character(0).clone();
        (after.state, after.idle_frames, after.weapon_in_use)
    }

    /// Looks straight up, one frame after the last key.
    fn aiming_up() -> Character {
        let mut character = standing_in_row_170();
        character.state = State::Aiming;
        character.idle_frames = 1;
        character.aim = GroundAim::STRAIGHT_UP;
        character
    }

    /// Waits for a shot that is `pixels` long and goes straight up.
    fn waiting_for_shot(pixels: i32) -> Character {
        let mut character = aiming_up();
        character.enter(State::RopeShot);
        character.idle_frames = 0;
        character.rope.shot = Shot::start(Angle::HALF_TURN, Fixed::from_pixels(462));
        character.rope.shot.length = Fixed::from_pixels(pixels);
        character.rope.shot_flying = true;
        character
    }

    #[test]
    fn a_character_is_busy_from_the_shot_until_the_rope_holds() {
        let nothing = Controls::default();
        let fire = Controls { fire: true, ..nothing };
        assert_eq!(after_a_frame(aiming_up(), fire, 120), (State::RopeShot, 0, true));
        assert_eq!(after_a_frame(waiting_for_shot(40), nothing, 120), (State::Rope, 1, false));
        assert_eq!(after_a_frame(aiming_up(), fire, 155), (State::Rope, 1, false));
    }

    #[test]
    fn a_select_in_a_rope_shot_counts_as_idle_only_once_the_rope_holds() {
        let after_select = |shot_length| {
            let mut orders = with_rope(Controls::default());
            let selection = Selection { weapon: Weapon::Rope, raised_when_idle: true, aim: None };
            orders.situation.selection = Some(selection);
            let land = land_where(|_, row| row >= 177 || row <= 120);
            let shooter = waiting_for_shot(shot_length);
            let world = World::new(Rules::default(), land, vec![shooter]).advance(&[orders]);
            (world.character(0).state, world.character(0).idle_frames)
        };
        // The ceiling is 50 pixels above, and a shot grows by 20 a frame.
        assert_eq!(after_select(0), (State::RopeShot, 0));
        assert_eq!(after_select(40), (State::Rope, 1));
    }

    #[test]
    fn a_rope_that_sticks_in_the_water_does_not_save_anybody() {
        let mut character = waiting_for_shot(40);
        character.in_water = true;
        let land = land_where(|_, row| row <= 120);
        let scene = Scene { frame: 1, land: &land, rules: &Rules::default() };
        assert_eq!(act(&mut character, &with_rope(Controls::default()), &[], &scene), None);
        assert_eq!((character.state, character.health), (State::Drowning, 0));
        assert_eq!((character.rope.chain, character.fall_hurt), (None, 50));
        assert!(character.rope.attached_this_turn);
    }

    #[test]
    fn a_miss_frees_a_waiting_character_only_as_it_stops_waiting() {
        let after = after_a_frame(waiting_for_shot(450), Controls::default(), -1);
        assert_eq!(after, (State::Aiming, 0, false));
        // One that does not wait is free at once.
        let mut stander = waiting_for_shot(450);
        stander.state = State::Standing;
        let after = after_a_frame(stander, Controls::default(), -1);
        assert_eq!(after, (State::Standing, 1, false));
    }

    #[test]
    fn taking_off_with_a_shot_in_the_air_is_a_weapon_use() {
        let mut jumper = standing_in_row_170();
        take_off(&mut jumper);
        assert!(!jumper.weapon_in_use);
        jumper.rope.shot_flying = true;
        take_off(&mut jumper);
        assert!(jumper.weapon_in_use);
        jumper.end_shot();
        assert!(!jumper.weapon_in_use);
    }

    #[test]
    fn the_end_of_a_turn_may_clear_the_rope_mark_but_a_pause_does_not() {
        let mut character = standing_in_row_170();
        character.state = State::RopeFall;
        character.rope.attached_this_turn = true;
        let paused = Situation { turn_pauses: true, ..Situation::default() };
        react_to_turn(&mut character, &paused, &Rules::default());
        assert_eq!(character.state, State::RopeFall);
        assert!(character.rope.attached_this_turn);
        let ended = Situation { turn_ends: true, ..Situation::default() };
        let mut lasting = Rules::default();
        for hold in [TurnEndHold::Swingers, TurnEndHold::Everybody] {
            lasting.rope.turn_end_hold = hold;
            react_to_turn(&mut character, &ended, &lasting);
            assert!(character.rope.attached_this_turn);
        }
        react_to_turn(&mut character, &ended, &Rules::default());
        assert!(!character.rope.attached_this_turn);
    }

    #[test]
    fn the_end_of_a_turn_on_the_rope_depends_on_the_hold_and_on_moving() {
        let after_turn = |turn_end_hold, velocity| {
            let mut character = standing_in_row_170();
            character.state = State::Rope;
            character.velocity = velocity;
            character.rotation = Angle::from_units(61548);
            let anchor = character.position.offset_pixels(0, -100);
            character.rope.chain = Chain::straight(anchor, Fixed::from_pixels(100), Angle::ZERO);
            character.rope.attached_this_turn = true;
            let mut rules = Rules::default();
            rules.rope.turn_end_hold = turn_end_hold;
            let ended = Situation { turn_ends: true, ..Situation::default() };
            react_to_turn(&mut character, &ended, &rules);
            assert_eq!(character.velocity, velocity);
            let mark = character.rope.attached_this_turn;
            assert_eq!(mark, turn_end_hold != TurnEndHold::Nobody);
            let on_rope = character.rope.chain.is_some();
            (character.state, on_rope, character.rotation.units(), character.fall_hurt)
        };
        // The speed recorded in t089 as its turn ended.
        let swing = Vector::new(Fixed::from_units(-404581), Fixed::from_units(166674));
        let held = (State::Rope, true, 61548, 0);
        assert_eq!(after_turn(TurnEndHold::Nobody, swing), (State::Tumbling, false, 0, 50));
        assert_eq!(after_turn(TurnEndHold::Swingers, swing), held);
        assert_eq!(after_turn(TurnEndHold::Everybody, swing), held);
        for hold in [TurnEndHold::Nobody, TurnEndHold::Swingers] {
            let (state, on_rope, _, _) = after_turn(hold, Vector::ZERO);
            assert_eq!((state, on_rope), (State::Standing, false));
        }
        assert_eq!(after_turn(TurnEndHold::Everybody, Vector::ZERO), held);
    }

    #[test]
    fn a_hard_landing_is_forgotten_two_thirds_of_the_way_up() {
        let mut character = standing_in_row_170();
        character.get_up_from_hard_landing();
        let mut world = World::new(Rules::default(), flat_floor(), vec![character]);
        for step in 1..=67 {
            world = world.advance(&[Orders::default()]);
            let character = world.character(0);
            assert_eq!(character.state, State::GettingUp);
            assert_eq!(character.clock.unwrap().elapsed.units(), 668 * step);
            // 66 steps make 44088, and 67 make 44756.
            assert_eq!(character.hard_landing, step <= 66, "{step}");
        }
    }

    #[test]
    fn an_idle_restart_comes_before_the_frame_is_counted() {
        let idle_after = |idling_restarts| {
            let mut character = aiming_up();
            character.idle_frames = 500;
            let mut orders = with_rope(Controls::default());
            orders.situation.idling_restarts = idling_restarts;
            let world = World::new(Rules::default(), flat_floor(), vec![character]);
            world.advance(&[orders]).character(0).idle_frames
        };
        assert_eq!(idle_after(true), 1);
        assert_eq!(idle_after(false), 501);
    }
}
