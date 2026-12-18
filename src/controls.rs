//! What the player asks for in a frame, and what the keys that act at once do.
//!
//! Rules: specs/03-standing-walking-jumping.md.

mod select;

pub(crate) use select::receive_weapon;

use crate::aim::GroundAim;
use crate::arrow;
use crate::character::{Character, Facing, JumpKind, State};
use crate::close_hit;
use crate::digger;
use crate::glider;
use crate::launcher::{press_trigger, release_trigger, Shot};
use crate::other_weapon::OtherWeapon;
use crate::rope::keys::let_go;
use crate::rope::shot::fire;
use crate::rope::spring;
use crate::rules::Rules;
use crate::strike::StrikeRecord;
use crate::thruster;
use crate::twin_gun::{self, GunRecord};
use crate::vector::Vector;
use crate::weapon_record::{self, Throw, WeaponRecord};
use select::select_weapon;

/// The input events of one character in one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub face_left: bool,
    pub face_right: bool,
    /// Walk and crouch without turning round this frame.
    pub no_turn: bool,
    pub fire: bool,
    /// The fire key went up.
    pub fire_release: bool,
    /// How often the jump key was pressed. Twice is not the same as once.
    pub jumps: u32,
    pub back_jumps: u32,
    /// The point that the player puts down for a tool that needs one, in whole pixels.
    pub target: Option<Vector>,
    /// Which way a beam will lie, if the player turns it: the number of its picture.
    pub beam_picture: Option<usize>,
    /// The way that the plane of a strike is to fly, put down with its target.
    pub strike_direction: Option<Facing>,
    /// How many herd walkers the next use drops, if the player chooses that now.
    pub herd_size: Option<i32>,
    /// A key that sets the fuse or the bounce of what is thrown next. Whoever brings the settings
    /// themselves says so here.
    pub setting: bool,
}

impl Controls {
    /// No key is touched.
    pub const NONE: Controls = Controls {
        left: false,
        right: false,
        up: false,
        down: false,
        face_left: false,
        face_right: false,
        no_turn: false,
        fire: false,
        fire_release: false,
        jumps: 0,
        back_jumps: 0,
        target: None,
        beam_picture: None,
        strike_direction: None,
        herd_size: None,
        setting: false,
    };

    /// The direction held. Holding both is like holding neither.
    pub fn direction(&self) -> Option<Facing> {
        match (self.left, self.right) {
            (true, false) => Some(Facing::Left),
            (false, true) => Some(Facing::Right),
            _ => None,
        }
    }

    /// The same for up and down.
    pub fn vertical(&self) -> Option<Vertical> {
        match (self.up, self.down) {
            (true, false) => Some(Vertical::Up),
            (false, true) => Some(Vertical::Down),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vertical {
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weapon {
    #[default]
    None,
    Rope,
    /// A weapon that sends off a body, with the record of that body.
    Thrown(&'static WeaponRecord),
    /// It falls beside the character and waits for somebody to come near.
    Trap,
    TwinGun,
    /// A gun that fires its shots one after the other in a single use.
    Burst(&'static GunRecord),
    Arrow,
    /// Lets the team go on with another of its characters.
    PickCharacter,
    /// Takes the character to a place that the player has put down.
    JumpTo,
    /// Makes a piece of land.
    Beam,
    /// An engine that carries the character through the air.
    Thruster,
    /// It opens in the air and lets the character down slowly.
    Glider,
    /// A rope that catches whoever walks off a high edge with it in hand.
    SpringRope,
    /// Close hits, through a box in front of the character.
    Swing,
    Uppercut,
    Chop,
    /// Tools that dig through the land for a while, and hit whoever is beside them.
    Cutter,
    Borer,
    /// A plane flies over the target that the player puts down, and lets something fall there.
    Strike(&'static StrikeRecord),
    /// The one that can be used in a jump. Only what that does to the jump is known so far.
    JumpWeapon,
    /// Any other weapon, as far as somebody describes it.
    Described(OtherWeapon),
    /// Any other weapon of which nothing is known.
    Other,
}

impl Weapon {
    pub const LAUNCHER: Weapon = Weapon::Thrown(weapon_record::LAUNCHER);
    pub const BOUNCER: Weapon = Weapon::Thrown(weapon_record::BOUNCER);

    /// How low and how high it can be aimed, for one that up and down aim in notches.
    pub(crate) fn aim_range(self) -> Option<(GroundAim, GroundAim)> {
        match self {
            Weapon::Thrown(record) => Some((GroundAim::STRAIGHT_DOWN, record.highest_aim)),
            Weapon::TwinGun | Weapon::Burst(_) => {
                Some((GroundAim::STRAIGHT_DOWN, GroundAim::STRAIGHT_UP))
            }
            Weapon::Arrow => Some((arrow::LOWEST_AIM, arrow::HIGHEST_AIM)),
            Weapon::Swing => {
                Some((GroundAim::LEVEL, GroundAim::from_units(close_hit::SWING_HIGHEST_AIM)))
            }
            Weapon::Cutter => Some((digger::CUTTER_LOWEST_AIM, digger::CUTTER_HIGHEST_AIM)),
            _ => None,
        }
    }

    /// How far one step of up or down moves the aim.
    pub(crate) fn aim_notch(self) -> i32 {
        match self {
            Weapon::Cutter => digger::CUTTER_NOTCH,
            _ => GroundAim::NOTCH,
        }
    }

    /// How often it shoots before its use is over, for one that does so more than once. The player can
    /// move and aim in between.
    pub(crate) fn shots_per_use(self) -> i32 {
        match self {
            Weapon::TwinGun => twin_gun::SHOTS_PER_USE,
            Weapon::Burst(gun) => gun.shots_per_use,
            Weapon::Arrow => arrow::SHOTS_PER_USE,
            _ => 0,
        }
    }
}

/// A weapon that the player takes in hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub weapon: Weapon,
    /// It is one that a character with nothing to do holds up.
    pub raised_when_idle: bool,
    /// Some weapons come with an aim of their own.
    pub aim: Option<GroundAim>,
}

/// When in the frame a turn begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnStart {
    /// Before the character's own step and its input. Only three recorded runs look like that, and nobody
    /// can say yet how the turn began there.
    BeforeSteps,
    /// After the steps, where the game picks the next player.
    AfterSteps,
}

/// What the game around the character allows it to do right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Situation {
    /// It has the turn when the frame begins.
    pub has_turn: bool,
    /// Its turn begins in this frame.
    pub turn_starts: Option<TurnStart>,
    pub turn_paused: bool,
    /// The weapon in hand when the frame begins.
    pub weapon: Weapon,
    /// The weapon that takes its place during the frame.
    pub selection: Option<Selection>,
    /// What the game itself puts in hand when the frame ends, not the player.
    pub late_weapon: Weapon,
    /// The selected weapon is one that a character with nothing to do holds up.
    pub weapon_raised_when_idle: bool,
    pub weapons_enabled: bool,
    /// The weapon needs a place that the player has put down, and there is no good one. The fire key then
    /// begins no use.
    pub has_no_target: bool,
    /// Set when the rope is not simulated but somebody else says whether a shot is flying, as
    /// recorded runs without rope data do. The fire key then does nothing to the rope.
    pub recorded_shot: Option<bool>,
    /// The character may turn but not walk or jump.
    pub input_locked: bool,
    /// The turn is paused when this frame ends.
    pub turn_pauses: bool,
    /// This character is the next to die, and begins to when it acts in this frame.
    pub starts_dying: bool,
    /// The turn is over when this frame ends.
    pub turn_ends: bool,
    /// Something outside the rules of movement starts the count of idle frames again, before
    /// anything else happens in this frame.
    pub idling_restarts: bool,
    /// Health that the character is given in this frame.
    pub health_gained: i32,
}

/// Everything one character is told for one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Orders {
    pub controls: Controls,
    pub situation: Situation,
}

/// Applies the events that act at once: a weapon select, facing, the jump keys and the fire key. Held
/// direction keys have their effect later in the frame, in [`crate::behaviour`]. From a select on, the
/// `orders` tell of the new weapon.
///
/// Returns what the fire key did at once. A shot from the ground takes longer.
pub fn obey(character: &mut Character, orders: &mut Orders, rules: &Rules) -> Fired {
    if orders.situation.turn_starts == Some(TurnStart::BeforeSteps) {
        character.begin_turn();
        receive_weapon(character, &orders.situation.weapon);
        orders.situation.has_turn = true;
        orders.situation.weapons_enabled = true;
    }
    // A select is input too, and comes before all the rest, so that every other event finds the new
    // weapon. What the turn logic selects after the step is no input ("Late selects" in spec 03).
    select_weapon(character, &mut orders.situation, rules);
    character.health += orders.situation.health_gained;

    let Orders { controls, situation } = &*orders;
    if gives_something_to_do(controls, situation) {
        character.idle_frames = 0;
    }
    if controls.face_left {
        character.facing = Facing::Left;
    }
    if controls.face_right {
        character.facing = Facing::Right;
    }
    // What the fire key does from these tools is open (10, Block M); here it does nothing.
    let was_in_tool =
        matches!(character.state, State::Thrusting | State::Gliding | State::SpringRope);
    // A locked character can still let go of the rope.
    if character.state == State::Rope {
        if controls.jumps > 0 {
            let_go(character, rules);
        }
    } else if was_in_tool {
        if controls.jumps > 0 {
            leave_tool(character, rules);
        }
    } else if !situation.input_locked {
        for _ in 0..controls.jumps {
            press_jump(character, controls);
        }
        for _ in 0..controls.back_jumps {
            press_back_jump(character, controls);
        }
    }
    let opened_glider = controls.fire && !was_in_tool && glider::can_open(character, situation);
    if opened_glider {
        glider::open(character);
    }
    let fires = controls.fire && !was_in_tool && !opened_glider;
    if fires && situation.recorded_shot.is_none() {
        fire(character, orders, rules);
    }
    let used_weapon = fires && can_use_at_once(character, situation);
    if used_weapon && situation.weapon == Weapon::JumpWeapon {
        character.use_weapon_in_jump();
    }
    let shot = fires.then(|| press_trigger(character, controls, situation));
    if controls.fire_release {
        release_trigger(character);
    }
    Fired { shot: shot.flatten(), used_weapon, opened_glider }
}

/// What the fire key did in the frame in which it went down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fired {
    pub shot: Option<Shot>,
    /// A weapon was used, and its use is already over.
    pub used_weapon: bool,
    pub opened_glider: bool,
}

/// The jump key ends every flight with a tool.
fn leave_tool(character: &mut Character, rules: &Rules) {
    match character.state {
        State::Thrusting => thruster::switch_off(character),
        State::Gliding => glider::close(character),
        State::SpringRope => spring::let_go(character, rules),
        _ => {}
    }
}

/// Whether fire uses the weapon in hand without any of the shot states: from the rope, and for some
/// weapons from a jump.
fn can_use_at_once(character: &Character, situation: &Situation) -> bool {
    situation.weapons_enabled
        && match (character.state, situation.weapon) {
            (State::Rope, Weapon::Thrown(_) | Weapon::Trap | Weapon::Described(_)) => true,
            (State::Jumping, Weapon::Trap) => true,
            (State::Jumping, Weapon::JumpWeapon) => true,
            (State::Jumping, Weapon::Thrown(record)) => record.throw == Throw::Dropped,
            (State::Jumping, Weapon::Described(weapon)) => weapon.works_in_jump,
            _ => false,
        }
}

fn gives_something_to_do(controls: &Controls, situation: &Situation) -> bool {
    let moves = controls.left || controls.right || controls.jumps > 0 || controls.back_jumps > 0;
    let aims = situation.weapons_enabled && (controls.up || controls.down);
    // The setting keys count too: the fuse, the bounce, how many come out, and where and which way a
    // strike goes (03, "The setting keys").
    let sets = controls.setting
        || controls.target.is_some()
        || controls.strike_direction.is_some()
        || controls.herd_size.is_some();
    moves || aims || sets || controls.fire || controls.face_left || controls.face_right
}

/// Jump is a forward jump; pressed again during the crouch, it becomes a jump backward.
fn press_jump(character: &mut Character, controls: &Controls) {
    if character.state.is_idle() {
        prepare_jump(character, JumpKind::Forward, controls);
    } else if character.state == State::Crouch {
        character.jump_kind = JumpKind::Back;
    }
}

/// Back jump is a hop straight up; pressed again during the crouch, it becomes the second back jump.
fn press_back_jump(character: &mut Character, controls: &Controls) {
    if character.state.is_idle() {
        prepare_jump(character, JumpKind::Hop, controls);
    } else if character.state == State::Crouch && character.jump_kind == JumpKind::Hop {
        character.double_back_jump = true;
    }
}

fn prepare_jump(character: &mut Character, kind: JumpKind, controls: &Controls) {
    character.jump_kind = kind;
    character.double_back_jump = false;
    character.crouch();
    if let (Some(direction), false) = (controls.direction(), controls.no_turn) {
        character.facing = direction;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Clock, ClockKind};

    const JUMP: Controls = Controls { jumps: 1, ..NOTHING };
    const BACK_JUMP: Controls = Controls { back_jumps: 1, ..NOTHING };
    const NOTHING: Controls = Controls::NONE;

    fn press(character: &mut Character, controls: Controls) {
        obey(
            character,
            &mut Orders { controls, situation: Situation::default() },
            &Rules::default(),
        );
    }

    fn jump_after(presses: &[Controls]) -> (JumpKind, bool) {
        let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
        for &controls in presses {
            press(&mut character, controls);
        }
        assert_eq!(character.state, State::Crouch);
        (character.jump_kind, character.double_back_jump)
    }

    #[test]
    fn the_jump_keys_combine_into_four_jumps() {
        assert_eq!(jump_after(&[JUMP]), (JumpKind::Forward, false));
        assert_eq!(jump_after(&[JUMP, JUMP]), (JumpKind::Back, false));
        assert_eq!(jump_after(&[BACK_JUMP]), (JumpKind::Hop, false));
        assert_eq!(jump_after(&[BACK_JUMP, BACK_JUMP]), (JumpKind::Hop, true));
        assert_eq!(jump_after(&[BACK_JUMP, JUMP]), (JumpKind::Back, false));
        assert_eq!(jump_after(&[JUMP, BACK_JUMP]), (JumpKind::Forward, false));
    }

    #[test]
    fn a_crouch_turns_to_the_held_direction() {
        let facing_after = |controls| {
            let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
            press(&mut character, controls);
            character.facing
        };
        assert_eq!(facing_after(Controls { left: true, ..JUMP }), Facing::Left);
        assert_eq!(facing_after(Controls { left: true, right: true, ..JUMP }), Facing::Right);
        assert_eq!(facing_after(Controls { left: true, no_turn: true, ..JUMP }), Facing::Right);
    }

    #[test]
    fn only_a_jumper_with_the_right_weapon_uses_it_in_the_air() {
        let fire = Controls { fire: true, ..NOTHING };
        let after_fire_if = |weapons_enabled, state, weapon| {
            let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
            character.state = state;
            let situation = Situation { weapon, weapons_enabled, ..Situation::default() };
            obey(&mut character, &mut Orders { controls: fire, situation }, &Rules::default());
            assert!(!character.weapon_in_use);
            (character.state, character.clock)
        };
        let after_fire = |state, weapon| after_fire_if(true, state, weapon);
        let disabled = after_fire_if(false, State::Jumping, Weapon::JumpWeapon);
        assert_eq!(disabled, (State::Jumping, None));
        let started = Some(Clock::start(ClockKind::JumpAfterFire));
        assert_eq!(after_fire(State::Jumping, Weapon::JumpWeapon), (State::Jumping, started));
        for weapon in [Weapon::None, Weapon::Rope, Weapon::LAUNCHER, Weapon::Other] {
            assert_eq!(after_fire(State::Jumping, weapon), (State::Jumping, None));
        }
        for state in [State::Standing, State::Falling, State::Tumbling, State::RopeFall] {
            assert_eq!(after_fire(state, Weapon::JumpWeapon), (state, None));
        }
    }

    #[test]
    fn locked_input_ignores_the_jump_keys() {
        let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
        let situation = Situation { input_locked: true, ..Situation::default() };
        obey(&mut character, &mut Orders { controls: JUMP, situation }, &Rules::default());
        assert_eq!(character.state, State::Standing);
    }
}
