//! A character: everything it carries from one frame to the next, and what entering a state does.
//!
//! Rules: specs/03-standing-walking-jumping.md.

mod clock;
mod state;

pub use clock::{Clock, ClockKind};
pub use state::{Group, State};

use crate::aim::GroundAim;
use crate::angle::Angle;
use crate::controls::Weapon;
use crate::digger::Digging;
use crate::fixed::Fixed;
use crate::looks::{standing_look, Look, Looks};
use crate::other_weapon::{AimPauses, OtherWeapon};
use crate::rope::RopeGear;
use crate::thruster::Thruster;
use crate::unrecorded::{HERD_SIZE_AT_START, THROW_SETTINGS_AT_START};
use crate::vector::Vector;
use crate::walking::Walk;
use crate::weapon_record::ThrowSettings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

impl Facing {
    /// -1 for left, +1 for right, as x grows to the right.
    pub fn sign(self) -> i32 {
        match self {
            Facing::Left => -1,
            Facing::Right => 1,
        }
    }

    pub fn turned(self) -> Facing {
        match self {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        }
    }

    /// `distance` forward in this direction.
    pub fn toward(self, distance: Fixed) -> Fixed {
        match self {
            Facing::Left => -distance,
            Facing::Right => distance,
        }
    }
}

/// Which way a crouch will take off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JumpKind {
    Forward,
    Back,
    /// Straight up, or the second back jump when [`Character::double_back_jump`] is set.
    Hop,
}

/// The health a character starts with.
pub const FULL_HEALTH: i32 = 100;

/// Contacts at or above this vertical speed need the long recovery.
const LONG_LANDING_SPEED: Fixed = Fixed::from_pixels(6);
/// Slides that hit anything faster than this need the long way of getting up.
const LONG_GET_UP_SPEED: Fixed = Fixed::from_pixels(8);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Character {
    /// Characters are numbered team by team, so this never goes down from one to the next.
    pub team: usize,
    /// The point the outline is anchored to.
    pub position: Vector,
    /// Pixels per frame.
    pub velocity: Vector,
    pub state: State,
    pub facing: Facing,
    /// The frame a contact last turned the character round; it will not do so again for a while.
    pub turned_by_contact_at: i32,
    /// How far the figure is rotated. For show in flight; on the rope it follows the rope, and
    /// letting go takes the direction of the next shot from it.
    pub rotation: Angle,
    pub in_water: bool,
    /// How much of its speed water leaves the character each frame. Everybody has their own.
    pub water_damping: Fixed,
    /// Gravity pulled in the latest frame and nothing held against it.
    pub gravity_applied: bool,
    /// At rest: flight can be skipped until something moves the character.
    pub resting: bool,
    /// The character's place in the movement order, from 1 on. Spreads the wake-ups of resting bodies
    /// over several frames.
    pub place_in_order: i32,
    /// It has entered another group of states, for which it still has to go to the back of the movement
    /// order.
    pub changed_group: bool,
    /// The fastest contact on each axis since the character last stood.
    pub hardest_contact: Vector,
    /// The latest fall ended in a steep hard landing.
    pub hard_landing: bool,
    /// What a hard contact would cost; 0 while falls cannot hurt.
    pub fall_hurt: i32,
    /// Frames without moving or being given anything to do.
    pub idle_frames: i32,
    pub walk: Walk,
    pub jump_kind: JumpKind,
    /// Back jump was pressed twice: do the second back jump, which goes higher.
    pub double_back_jump: bool,
    /// Runs during a crouch, a landing and getting up. A finished recovery leaves its clock behind
    /// for one frame, which has no effect.
    pub clock: Option<Clock>,
    pub health: i32,
    /// What it has lost at one time each, until the world takes note of it.
    pub fresh_losses: Vec<i32>,
    /// Where a shot from the ground goes.
    pub aim: GroundAim,
    /// Keeps a weapon that is aimed in wide steps from taking one in every frame.
    pub aim_pauses: AimPauses,
    /// How far the next shot is charged, up to 1.0.
    pub power: Fixed,
    /// What the player has set for the bodies that this character throws.
    pub throw_settings: ThrowSettings,
    /// What the latest shot from the ground was begun with. The weapon in hand may be gone before the
    /// shot is over.
    pub shot_weapon: Weapon,
    /// So many frames of firing are left before the one in which the shot leaves.
    pub wait_before_shot: i32,
    /// How many shots are left of a weapon that has several in one use.
    pub shots_left: i32,
    /// So many more frames than one it stays as it is after the shot.
    pub wait_after_shot: i32,
    /// The good place that the player has put down for a tool.
    pub target: Option<Vector>,
    /// The picture of the beam that the player has turned it to.
    pub beam_picture: usize,
    /// The way that the plane of a strike will fly, as the player has put it down with the target.
    pub strike_direction: Facing,
    /// How many herd walkers the player has chosen to drop in one use.
    pub herd_size: i32,
    /// How far a jump to another place has got, up to 1.0.
    pub jump_progress: Fixed,
    pub thruster: Thruster,
    pub digging: Digging,
    /// How long it has been dying.
    pub frames_dying: i32,
    /// The health that a sickness takes from it before each turn; 0 when it is well.
    pub sick_dose: i32,
    /// Busy with a weapon: not idle, and free neither to aim nor to shoot the rope from the ground.
    pub weapon_in_use: bool,
    pub rope: RopeGear,
    /// What it shows while it stands about, and what it waits for before it sounds a contact. `None`
    /// where nobody follows that: then it draws no random numbers for it either.
    pub looks: Option<Looks>,
}

impl Character {
    /// A stand-in (52428) for characters whose own value nobody gives.
    pub const USUAL_WATER_DAMPING: Fixed = Fixed::ratio(8, 10);

    /// A character standing still at `position`.
    pub fn standing_at(position: Vector, facing: Facing) -> Character {
        Character {
            team: 0,
            position,
            velocity: Vector::ZERO,
            state: State::Standing,
            facing,
            turned_by_contact_at: 0,
            rotation: Angle::ZERO,
            in_water: false,
            water_damping: Character::USUAL_WATER_DAMPING,
            gravity_applied: false,
            resting: false,
            place_in_order: 0,
            changed_group: false,
            hardest_contact: Vector::ZERO,
            hard_landing: false,
            fall_hurt: 0,
            idle_frames: 0,
            walk: Walk::none(position.x),
            jump_kind: JumpKind::Forward,
            double_back_jump: false,
            clock: None,
            health: FULL_HEALTH,
            fresh_losses: Vec::new(),
            aim: GroundAim::default(),
            aim_pauses: AimPauses::default(),
            power: Fixed::ZERO,
            throw_settings: THROW_SETTINGS_AT_START,
            shot_weapon: Weapon::LAUNCHER,
            wait_before_shot: 0,
            shots_left: 0,
            wait_after_shot: 0,
            target: None,
            beam_picture: 0,
            strike_direction: Facing::Right,
            herd_size: HERD_SIZE_AT_START,
            jump_progress: Fixed::ZERO,
            thruster: Thruster::default(),
            digging: Digging::default(),
            frames_dying: 0,
            sick_dose: 0,
            weapon_in_use: false,
            rope: RopeGear::default(),
            looks: None,
        }
    }

    /// The standing look that suits it now.
    pub fn standing_look(&self) -> Look {
        standing_look(self.health, self.sick_dose)
    }

    /// Whether the character counts as moving. A character held in mid-air by a bump on the head
    /// does, although its speed is 0: gravity still has it.
    pub fn is_moving(&self) -> bool {
        !self.velocity.is_zero() || self.in_water || self.gravity_applied
    }

    /// Nobody goes below 0, and staying there is not the end yet.
    pub fn lose_health(&mut self, points: i32) {
        if points > 0 && self.health > 0 {
            let lost = points.min(self.health);
            self.health -= lost;
            self.fresh_losses.push(lost);
        }
    }

    /// Whether others have to wait for the character. Nobody waits for one that stands or walks.
    pub fn is_active(&self) -> bool {
        match self.state {
            State::Rope => self.is_moving(),
            state => !state.is_idle(),
        }
    }

    pub fn stop(&mut self) {
        self.velocity = Vector::ZERO;
    }

    pub fn stand(&mut self) {
        if self.state != State::Waiting {
            self.forget_fall();
        }
        self.enter(State::Standing);
    }

    /// Its turn begins: whatever it has been doing nothing for does not count.
    pub fn begin_turn(&mut self) {
        self.idle_frames = 0;
        if self.state == State::Waiting {
            self.stand();
        }
    }

    /// Stands up early at the end of a shot. The weapon counts as in use until the frame is over.
    pub fn stand_before_shot_is_over(&mut self) {
        let weapon_in_use = self.weapon_in_use;
        self.stand();
        self.weapon_in_use = weapon_in_use;
    }

    /// The end of a frame: nobody is using a weapon any more who is not shooting.
    pub fn finish_weapon_use(&mut self) {
        self.weapon_in_use &= self.state.is_shooting() || self.rope.shot_flying;
    }

    /// Stops past the edge of the ground, about to fall. On the way it was falling for a moment, so it
    /// has changed its group twice, and goes to the back of the movement order now (08, "Walking off an
    /// edge").
    pub fn pause_past_edge(&mut self) {
        self.forget_fall();
        self.changed_group = true;
        self.enter(State::StopPause);
    }

    /// Enters a state that has no effects of its own.
    pub fn enter(&mut self, state: State) {
        self.change_state(state);
        self.clock = None;
    }

    pub fn crouch(&mut self) {
        self.enter_timed(State::Crouch, ClockKind::Crouch);
    }

    /// Lands after a contact at vertical speed `speed`.
    pub fn land(&mut self, speed: Fixed) {
        let recovery = if self.fired_in_jump() {
            ClockKind::LandAfterFire
        } else if self.state == State::Gliding {
            // At any speed (10, "The glider").
            ClockKind::LandGentle
        } else if speed.abs() >= LONG_LANDING_SPEED {
            ClockKind::LandLong
        } else {
            ClockKind::LandShort
        };
        self.enter_timed(State::Landing, recovery);
    }

    pub fn tumble(&mut self) {
        self.enter(State::Tumbling);
        self.rotation = Angle::ZERO;
    }

    pub fn start_dying(&mut self) {
        self.stop();
        self.enter(State::Dying);
    }

    /// Is lost from now on, though it still sinks for a while.
    pub fn start_drowning(&mut self) {
        self.enter(State::Drowning);
        self.lose_health(self.health);
    }

    /// Gets up once a slide has ended.
    pub fn get_up_from_slide(&mut self) {
        let long = self.hardest_contact.y > LONG_GET_UP_SPEED;
        let recovery = if long { ClockKind::GetUpLong } else { ClockKind::GetUp };
        self.enter_timed(State::GettingUp, recovery);
    }

    /// Gets up, slowly, from a landing that stopped a steep fall dead.
    pub fn get_up_from_hard_landing(&mut self) {
        self.hard_landing = true;
        self.enter_timed(State::GettingUp, ClockKind::GetUpHard);
    }

    fn enter_timed(&mut self, state: State, clock: ClockKind) {
        self.change_state(state);
        self.clock = Some(Clock::start(clock));
    }

    /// Starts aiming a weapon that can be aimed between these two, if the character does not aim yet.
    pub fn raise_within(&mut self, (lowest, highest): (GroundAim, GroundAim)) {
        if self.state != State::Aiming {
            self.aim = self.aim.settled_within(lowest, highest);
            self.enter(State::Aiming);
        }
    }

    /// The same for a weapon that may have steps of its own too.
    pub fn raise_described(&mut self, weapon: &OtherWeapon) {
        if self.state != State::Aiming {
            self.aim = weapon.settle(self.aim);
            self.enter(State::Aiming);
        }
    }

    /// Moves the clock on in the states that run by one, and puts a leftover clock away.
    pub fn run_clock(&mut self) {
        let runs_now = match self.state {
            State::Crouch | State::Landing | State::GettingUp => true,
            State::Jumping => self.fired_in_jump(),
            _ => false,
        };
        if !runs_now {
            self.clock = None;
        }
        if let Some(clock) = &mut self.clock {
            clock.advance();
        }
    }

    /// The jump goes on as it was, but its landing will be a long one.
    pub fn use_weapon_in_jump(&mut self) {
        self.clock = Some(Clock::start(ClockKind::JumpAfterFire));
    }

    fn fired_in_jump(&self) -> bool {
        self.clock.is_some_and(|clock| clock.kind == ClockKind::JumpAfterFire)
    }

    /// Stands up at the end of a landing or of getting up.
    pub fn finish_recovery(&mut self) {
        let finished_clock = self.clock;
        self.stand();
        self.clock = finished_clock;
    }

    /// Shooting is using a weapon, and so is anything begun while a rope shot flies. A rope shot that
    /// misses does not end the wait for it; leaving the state does.
    fn change_state(&mut self, state: State) {
        if state.is_shooting() || self.rope.shot_flying {
            self.weapon_in_use = true;
        } else if self.state.is_shooting() {
            self.weapon_in_use = false;
        }
        match state {
            State::Aiming | State::Charging => self.power = Fixed::ZERO,
            State::Firing => self.wait_before_shot = 1,
            State::Dying => self.frames_dying = 0,
            _ => {}
        }
        if self.state == State::SpringRope && state != State::SpringRope {
            self.rope.chain = None;
        }
        self.changed_group |= state.group() != self.state.group();
        self.state = state;
    }

    /// The shot on its way, if there is one, is over.
    pub fn end_shot(&mut self) {
        if self.rope.shot_flying && self.state != State::RopeShot {
            self.weapon_in_use = false;
        }
        self.rope.shot_flying = false;
    }

    /// Back on its feet: the last fall no longer counts.
    fn forget_fall(&mut self) {
        self.hardest_contact = Vector::ZERO;
        self.hard_landing = false;
        self.fall_hurt = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn character() -> Character {
        Character::standing_at(Vector::ZERO, Facing::Right)
    }

    /// Frames until the character's clock is finished.
    fn frames_to_finish(character: Character) -> usize {
        let mut clock = character.clock.expect("a clock is running");
        (1..)
            .find(|_| {
                clock.advance();
                clock.is_finished()
            })
            .expect("clocks end")
    }

    #[test]
    fn recoveries_take_as_long_as_the_fall_was_hard() {
        let landing_at = |units| {
            let mut faller = character();
            faller.land(Fixed::from_units(units));
            frames_to_finish(faller)
        };
        assert_eq!(landing_at(393215), 13);
        assert_eq!(landing_at(393216), 19);

        let slide_ending_after = |units| {
            let mut slider = character();
            slider.hardest_contact.y = Fixed::from_units(units);
            slider.get_up_from_slide();
            frames_to_finish(slider)
        };
        assert_eq!(slide_ending_after(524288), 45);
        assert_eq!(slide_ending_after(524289), 73);

        let mut faller = character();
        faller.get_up_from_hard_landing();
        assert_eq!(frames_to_finish(faller), 99);
    }

    #[test]
    fn a_weapon_used_in_a_jump_makes_the_landing_long() {
        let mut jumper = character();
        jumper.state = State::Jumping;
        jumper.clock = Some(Clock::start(ClockKind::JumpAfterFire));
        for frame in 1..=40 {
            jumper.run_clock();
            assert_eq!(jumper.clock.unwrap().elapsed, Fixed::from_units(2977 * frame));
        }
        let mut thrown = jumper.clone();
        thrown.tumble();
        assert_eq!(thrown.clock, None);

        jumper.land(Fixed::from_units(1000));
        assert_eq!(jumper.clock, Some(Clock::start(ClockKind::LandAfterFire)));
        jumper.run_clock();
        assert_eq!(jumper.clock.unwrap().elapsed, Fixed::from_units(3638));
        assert_eq!(1 + frames_to_finish(jumper), 19);
    }

    #[test]
    fn standing_up_forgets_the_fall_except_from_the_second_standing_state() {
        let mut faller = character();
        faller.fall_hurt = 50;
        faller.state = State::Waiting;
        faller.stand();
        assert_eq!(faller.fall_hurt, 50);
        faller.state = State::Landing;
        faller.stand();
        assert_eq!(faller.fall_hurt, 0);
    }
}
