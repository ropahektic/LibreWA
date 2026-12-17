//! What the player asks for in a frame, and what the keys that act at once do.
//!
//! Rules: specs/03-standing-walking-jumping.md.

use crate::aim::GroundAim;
use crate::bazooka::{press_trigger, release_trigger};
use crate::behaviour::raise_weapon;
use crate::character::{Character, Facing, JumpKind, State};
use crate::other_weapon::OtherWeapon;
use crate::projectile::Projectile;
use crate::rope::keys::let_go;
use crate::rope::shot::fire;
use crate::rules::Rules;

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
    Bazooka,
    /// The one that can be used in a jump. Only what that does to the jump is known so far.
    JumpWeapon,
    /// Any other weapon, as far as somebody describes it.
    Described(OtherWeapon),
    /// Any other weapon of which nothing is known.
    Other,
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

/// What ended the wait before a turn. It decides when in the frame the turn begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnStart {
    /// A key of the player: the turn begins just before that key has its effect.
    ByKey,
    /// The wait was over: the turn begins at the end of the frame.
    ByItself,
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
    if orders.situation.turn_starts == Some(TurnStart::ByKey) {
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
    // A locked character can still let go of the rope.
    if character.state == State::Rope {
        if controls.jumps > 0 {
            let_go(character, rules);
        }
    } else if !situation.input_locked {
        for _ in 0..controls.jumps {
            press_jump(character, controls);
        }
        for _ in 0..controls.back_jumps {
            press_back_jump(character, controls);
        }
    }
    if controls.fire && situation.recorded_shot.is_none() {
        fire(character, orders, rules);
    }
    let used_weapon = controls.fire && can_use_at_once(character, situation);
    if used_weapon && situation.weapon == Weapon::JumpWeapon {
        character.use_weapon_in_jump();
    }
    let projectile = controls.fire.then(|| press_trigger(character, controls, situation));
    if controls.fire_release {
        release_trigger(character);
    }
    Fired { projectile: projectile.flatten(), used_weapon }
}

/// What the fire key did in the frame in which it went down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fired {
    pub projectile: Option<Projectile>,
    /// A weapon was used, and its use is already over.
    pub used_weapon: bool,
}

/// Whether fire uses the weapon in hand without any of the shot states: from the rope, and for some
/// weapons from a jump.
fn can_use_at_once(character: &Character, situation: &Situation) -> bool {
    situation.weapons_enabled
        && match (character.state, situation.weapon) {
            (State::Rope, Weapon::Bazooka | Weapon::Described(_)) => true,
            (State::Jumping, Weapon::JumpWeapon) => true,
            (State::Jumping, Weapon::Described(weapon)) => weapon.works_in_jump,
            _ => false,
        }
}

/// Takes another weapon in hand, if the player asks for one. Whoever stands around raises it or
/// lowers the old one at once; in all other states only the aim can change. A select does nothing to
/// anybody who does not have the turn. What the game itself selects does not come here: it is simply the
/// weapon in hand from then on, after [`receive_weapon`].
fn select_weapon(character: &mut Character, situation: &mut Situation, rules: &Rules) {
    let Some(Selection { weapon, raised_when_idle, aim }) = situation.selection else {
        return;
    };
    if !situation.has_turn {
        return;
    }
    situation.weapon = weapon;
    situation.weapon_raised_when_idle = raised_when_idle;
    character.idle_frames = 0;
    // Whoever is doing something else keeps its aim, even if the rope cannot be aimed that low.
    let looks_ahead =
        matches!(character.state, State::Standing | State::StandingAfterTurn | State::Aiming);
    if weapon == Weapon::Rope && looks_ahead {
        character.aim = character.aim.max(rules.rope.aim_floor);
    }
    receive_weapon(character, &weapon);
    match character.state {
        State::Standing | State::StandingAfterTurn if raised_when_idle => {
            raise_weapon(character, situation, rules);
        }
        State::Aiming if !raised_when_idle => character.stand(),
        State::ShotDone => character.stand_before_shot_is_over(),
        _ => {}
    }
    // Also for somebody who was aiming before.
    if let (Weapon::Described(weapon), State::Aiming) = (weapon, character.state) {
        character.aim = weapon.settle(character.aim);
    }
    if let Some(aim) = aim {
        character.aim = aim;
    }
}

/// What every select does to the aim, also when the game itself hands over the weapon.
pub(crate) fn receive_weapon(character: &mut Character, weapon: &Weapon) {
    if let Weapon::Described(weapon) = weapon {
        character.aim = weapon.aim_at_select(character.aim);
    }
}

fn gives_something_to_do(controls: &Controls, situation: &Situation) -> bool {
    let moves = controls.left || controls.right || controls.jumps > 0 || controls.back_jumps > 0;
    let aims = situation.weapons_enabled && (controls.up || controls.down);
    moves || aims || controls.fire || controls.face_left || controls.face_right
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
    use crate::fixed::Fixed;
    use crate::land::tests::flat_floor;
    use crate::vector::Vector;
    use crate::world::World;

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
        for weapon in [Weapon::None, Weapon::Rope, Weapon::Bazooka, Weapon::Other] {
            assert_eq!(after_fire(State::Jumping, weapon), (State::Jumping, None));
        }
        for state in [State::Standing, State::Falling, State::Tumbling, State::RopeFall] {
            assert_eq!(after_fire(state, Weapon::JumpWeapon), (state, None));
        }
    }

    /// Another weapon that idle characters hold up, and one that they do not.
    const RAISED: Selection =
        Selection { weapon: Weapon::Other, raised_when_idle: true, aim: None };
    const NOT_RAISED: Selection = Selection { raised_when_idle: false, ..RAISED };
    const ROPE: Selection = Selection { weapon: Weapon::Rope, ..RAISED };

    /// The character with the turn, on level ground in this state, for as long as it has been idle.
    fn idle_for(idle_frames: i32, state: State) -> Character {
        let place = Vector::ZERO.offset_pixels(500, 170);
        let mut character = Character::standing_at(place, Facing::Right);
        (character.state, character.idle_frames) = (state, idle_frames);
        character
    }

    /// The character after a frame in which it takes another weapon in hand. Before, it has one that
    /// it does not hold up.
    fn after_select(character: Character, selection: Selection, controls: Controls) -> Character {
        let situation = Situation {
            has_turn: true,
            weapon: Weapon::Other,
            weapons_enabled: true,
            selection: Some(selection),
            ..Situation::default()
        };
        let world = World::new(Rules::default(), flat_floor(), vec![character]);
        world.advance(&[Orders { controls, situation }]).character(0).clone()
    }

    /// Nothing but a select by somebody who has the turn.
    fn in_turn(selection: Selection) -> Situation {
        Situation { has_turn: true, selection: Some(selection), ..Situation::default() }
    }

    #[test]
    fn a_select_acts_only_on_whoever_has_the_turn() {
        let after = |state, has_turn, turn_starts, turn_ends| {
            let aim = GroundAim::from_units(24576);
            let character = Character { aim, ..idle_for(1999, state) };
            let situation = Situation { has_turn, turn_starts, turn_ends, ..in_turn(ROPE) };
            let world = World::new(Rules::default(), flat_floor(), vec![character]);
            let world = world.advance(&[Orders { controls: NOTHING, situation }]);
            let character = world.character(0);
            (character.state, character.idle_frames, character.aim.units())
        };
        use State::*;
        for state in [Standing, Aiming, Walking] {
            let kept = if state == Walking { Standing } else { state };
            assert_eq!(after(state, false, None, false), (kept, 1999, 24576));
        }
        for state in [Standing, Aiming] {
            assert_eq!(after(state, true, None, false), (Aiming, 1, 32768));
            assert_eq!(after(state, false, Some(TurnStart::ByKey), false), (Aiming, 1, 32768));
        }
        // In the last frame of the turn it acts as ever. Then the end puts the weapon away.
        for state in [Standing, Aiming] {
            assert_eq!(after(state, true, None, true), (Standing, 1, 32768));
        }

        // The weapon stays the old one for the rest of the frame too.
        let situation = Situation { has_turn: false, weapon: Weapon::Bazooka, ..in_turn(ROPE) };
        let mut orders = Orders { controls: NOTHING, situation };
        obey(&mut idle_for(0, Standing), &mut orders, &Rules::default());
        assert_eq!(orders.situation, situation);
    }

    #[test]
    fn a_select_starts_the_idle_count_again() {
        for state in [State::Standing, State::StandingAfterTurn, State::Aiming] {
            for selection in [RAISED, NOT_RAISED, ROPE] {
                let idler = after_select(idle_for(10, state), selection, NOTHING);
                assert_eq!(idler.idle_frames, 1);
            }
        }
        // Whoever moves is not idle.
        let faller = Character {
            velocity: Vector::new(Fixed::PIXEL, Fixed::ZERO),
            ..idle_for(10, State::Jumping)
        };
        assert_eq!(after_select(faller, RAISED, NOTHING).idle_frames, 0);
    }

    #[test]
    fn a_standing_character_raises_a_selected_weapon_at_once() {
        for state in [State::Standing, State::StandingAfterTurn] {
            assert_eq!(after_select(idle_for(0, state), RAISED, NOTHING).state, State::Aiming);
            assert_eq!(after_select(idle_for(0, state), NOT_RAISED, NOTHING).state, state);
        }
    }

    #[test]
    fn a_select_raises_the_weapon_even_while_weapons_are_not_enabled() {
        // No recorded case shows this; 03 asks for it until one does.
        for selection in [RAISED, ROPE] {
            let mut character = idle_for(0, State::Standing);
            let situation = in_turn(selection);
            assert!(!situation.weapons_enabled);
            obey(&mut character, &mut Orders { controls: NOTHING, situation }, &Rules::default());
            assert_eq!(character.state, State::Aiming);
        }
    }

    #[test]
    fn an_aiming_character_lowers_its_weapon_for_one_that_is_not_held_up() {
        let after = |selection| after_select(idle_for(0, State::Aiming), selection, NOTHING).state;
        assert_eq!(after(NOT_RAISED), State::Standing);
        assert_eq!(after(RAISED), State::Aiming);
    }

    #[test]
    fn a_select_ends_the_last_frame_of_a_shot() {
        for selection in [RAISED, NOT_RAISED, ROPE] {
            let shooter = Character { weapon_in_use: true, ..idle_for(0, State::ShotDone) };
            // It stands at once, so that a walk key already has its effect in this frame.
            let walk = Controls { right: true, ..NOTHING };
            let walker = after_select(shooter.clone(), selection, walk);
            assert_eq!(walker.state, State::Walking);
            // But the weapon is still in use while idle frames are counted.
            let stander = after_select(shooter, selection, NOTHING);
            assert_eq!((stander.state, stander.idle_frames), (State::Standing, 0));
            assert!(!stander.weapon_in_use);
        }
    }

    #[test]
    fn all_other_states_go_on_through_a_select() {
        use State::*;
        for state in [
            Walking, Crouch, Landing, GettingUp, Rope, RopeShot, RopeFall, Jumping, Falling,
            Sliding,
        ] {
            for selection in [RAISED, NOT_RAISED, ROPE] {
                let mut character = idle_for(10, state);
                let mut orders = Orders { controls: NOTHING, situation: in_turn(selection) };
                obey(&mut character, &mut orders, &Rules::default());
                assert_eq!((character.state, character.idle_frames), (state, 0));
                // The rest of the frame goes by the new weapon.
                assert_eq!(orders.situation.weapon, selection.weapon);
                assert_eq!(orders.situation.weapon_raised_when_idle, selection.raised_when_idle);
            }
        }
    }

    #[test]
    fn only_the_standing_and_the_aiming_lift_their_aim_for_the_rope() {
        use State::*;
        let aim_after = |state| {
            let aim = GroundAim::from_units(24576);
            let mut character = Character { aim, ..idle_for(0, state) };
            let mut orders = Orders { controls: NOTHING, situation: in_turn(ROPE) };
            obey(&mut character, &mut orders, &Rules::default());
            character.aim.units()
        };
        assert_eq!([Standing, StandingAfterTurn, Aiming].map(aim_after), [32768; 3]);
        for state in [
            Walking, Crouch, Landing, GettingUp, Jumping, Falling, Sliding, Tumbling, Blown,
            StopPause, ShotDone, Rope, RopeShot, RopeFall, Charging, Firing, AfterShot,
        ] {
            assert_eq!(aim_after(state), 24576, "{state:?}");
        }
    }

    #[test]
    fn selecting_the_rope_lifts_the_aim_to_its_floor() {
        let aim_after = |state, aim, selection, controls| {
            let character = Character { aim: GroundAim::from_units(aim), ..idle_for(0, state) };
            after_select(character, selection, controls).aim.units()
        };
        for state in [State::Standing, State::Aiming] {
            assert_eq!(aim_after(state, 24576, ROPE, NOTHING), 32768);
            assert_eq!(aim_after(state, 40960, ROPE, NOTHING), 40960);
            assert_eq!(aim_after(state, 24576, RAISED, NOTHING), 24576);
        }
        // The key then moves the aim from the floor.
        let up = Controls { up: true, ..NOTHING };
        assert_eq!(aim_after(State::Aiming, 24576, ROPE, up), 32768 + 512);
        // A weapon with an aim of its own, which may be below that floor.
        let fixed = Selection { aim: Some(GroundAim::from_units(24576)), ..RAISED };
        assert_eq!(aim_after(State::Standing, 40960, fixed, NOTHING), 24576);
    }

    #[test]
    fn locked_input_ignores_the_jump_keys() {
        let mut character = Character::standing_at(Vector::ZERO, Facing::Right);
        let situation = Situation { input_locked: true, ..Situation::default() };
        obey(&mut character, &mut Orders { controls: JUMP, situation }, &Rules::default());
        assert_eq!(character.state, State::Standing);
    }
}
