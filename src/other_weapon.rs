//! How a weapon without rules of its own is aimed and used. What its shot does is not known, so
//! nothing leaves it.
//!
//! Rules: specs/05-columns.md, "How an `other` weapon is aimed and used".

use crate::aim::GroundAim;
use crate::character::{Character, State};
use crate::controls::Vertical;
use crate::fixed::Fixed;

/// A held key moves the aim by a wide step once in so many frames.
const FRAMES_PER_WIDE_STEP: i32 = 16;

/// What the up and down keys do to the aim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AimStep {
    /// Nothing at all: they do not even raise the weapon.
    NoAim,
    /// They raise the weapon, and leave the aim as it is.
    Still,
    /// They move it a little in every frame, as with the rope.
    Notch,
    /// They move it by so many units now and then, and it only takes multiples of that.
    Wide(i32),
}

/// So many frames each of the two keys still has to wait before it takes another wide step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AimPauses {
    up: i32,
    down: i32,
}

impl AimPauses {
    /// A frame begins. Whether a key is held does not matter.
    pub fn run_down(&mut self) {
        self.up = (self.up - 1).max(0);
        self.down = (self.down - 1).max(0);
    }

    /// Whether the key may take a step. If so, its next pause begins.
    fn take_step(&mut self, key: Vertical) -> bool {
        let pause = match key {
            Vertical::Up => &mut self.up,
            Vertical::Down => &mut self.down,
        };
        let is_over = *pause == 0;
        if is_over {
            *pause = FRAMES_PER_WIDE_STEP;
        }
        is_over
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OtherWeapon {
    /// Where it can be aimed. If both are the same, the aim does not move.
    pub lowest_aim: GroundAim,
    pub highest_aim: GroundAim,
    pub aim_step: AimStep,
    /// Holding the fire key charges it. If not, it fires on the press.
    pub is_charged: bool,
    /// Power gained per frame of charging, or all the power of a press.
    pub power: Fixed,
    /// How many rows the character shows the state after the shot. Below 0 nobody knows, which counts
    /// as 0.
    pub rows_after_shot: i32,
    /// It can be used in a jump.
    pub works_in_jump: bool,
    /// Up and down still move the aim while it is in use, until the character is free again.
    pub is_aimed_in_use: bool,
    /// Whoever selects it gets an aim within its range at once, whatever it is doing. Otherwise only
    /// raising the weapon changes the aim.
    pub select_clamps: bool,
}

impl OtherWeapon {
    /// The aim that a select leaves to somebody with this one. It is not rounded: only raising does that.
    pub fn aim_at_select(&self, aim: GroundAim) -> GroundAim {
        if self.select_clamps {
            aim.max(self.lowest_aim).min(self.highest_aim)
        } else {
            aim
        }
    }

    /// What becomes of this aim when the weapon is raised or has been moved.
    pub fn settle(&self, aim: GroundAim) -> GroundAim {
        match self.aim_step {
            AimStep::NoAim | AimStep::Still => aim,
            AimStep::Notch => aim.settled_within(self.lowest_aim, self.highest_aim),
            AimStep::Wide(step) => aim.on_nearest(step).max(self.lowest_aim).min(self.highest_aim),
        }
    }

    /// A frame with up or down held, for somebody who may aim.
    pub fn move_aim(&self, character: &mut Character, key: Vertical) {
        let is_using_it = character.state.is_using_weapon();
        if is_using_it && !self.is_aimed_in_use {
            return;
        }
        let is_raised = character.state == State::Aiming || is_using_it;
        let units = match self.aim_step {
            AimStep::NoAim => return,
            AimStep::Still => 0,
            AimStep::Notch => {
                if !is_raised {
                    character.aim = self.settle(character.aim);
                }
                GroundAim::NOTCH
            }
            // Settling first would lead elsewhere: a wide step starts from the aim as it was.
            AimStep::Wide(step) => {
                if !character.aim_pauses.take_step(key) {
                    // A key that waits still raises the weapon.
                    if !is_raised {
                        character.raise_described(self);
                    }
                    return;
                }
                step
            }
        };
        if !is_raised {
            character.enter(State::Aiming);
        }
        character.aim = self.settle(character.aim.moved(key, units));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Character, Clock, ClockKind, Facing, State};
    use crate::controls::{Controls, Orders, Selection, Situation, TurnStart, Weapon};
    use crate::land::tests::flat_floor;
    use crate::rules::Rules;
    use crate::vector::Vector;
    use crate::world::World;

    const NOTHING: Controls = Controls::NONE;
    const PRESS: Controls = Controls { fire: true, ..NOTHING };
    const UP: Controls = Controls { up: true, ..NOTHING };
    const DOWN: Controls = Controls { down: true, ..NOTHING };

    /// Kind A of the spec. The others differ from it in one thing or another.
    const AIMED: OtherWeapon = OtherWeapon {
        lowest_aim: GroundAim::from_units(32768),
        highest_aim: GroundAim::from_units(55296),
        aim_step: AimStep::Notch,
        is_charged: false,
        power: Fixed::ZERO,
        rows_after_shot: 26,
        works_in_jump: false,
        is_aimed_in_use: true,
        select_clamps: false,
    };
    const LEVEL_ONLY: OtherWeapon = OtherWeapon {
        lowest_aim: GroundAim::from_units(40960),
        highest_aim: GroundAim::from_units(40960),
        ..AIMED
    };
    /// Kind B: it only takes the aims 24576, 32768 and 40960.
    const WIDE: OtherWeapon = OtherWeapon {
        lowest_aim: GroundAim::from_units(24576),
        highest_aim: GroundAim::from_units(40960),
        aim_step: AimStep::Wide(8192),
        ..AIMED
    };
    const STILL: OtherWeapon = OtherWeapon {
        lowest_aim: GroundAim::STRAIGHT_DOWN,
        highest_aim: GroundAim::STRAIGHT_UP,
        aim_step: AimStep::Still,
        ..AIMED
    };
    const WITHOUT_AIM: OtherWeapon = OtherWeapon { aim_step: AimStep::NoAim, ..STILL };
    const CHARGED: OtherWeapon = OtherWeapon {
        is_charged: true,
        power: Fixed::from_units(873),
        rows_after_shot: 6,
        ..AIMED
    };
    const FOR_JUMPS: OtherWeapon = OtherWeapon {
        power: Fixed::from_units(3276),
        rows_after_shot: 6,
        works_in_jump: true,
        ..AIMED
    };

    fn holding(weapon: OtherWeapon) -> Situation {
        Situation {
            has_turn: true,
            weapon: Weapon::Described(weapon),
            weapon_raised_when_idle: true,
            weapons_enabled: true,
            ..Situation::default()
        }
    }

    fn somebody(state: State, aim: i32) -> World {
        let place = Vector::ZERO.offset_pixels(500, 170);
        let mut character = Character::standing_at(place, Facing::Right);
        (character.state, character.aim) = (state, GroundAim::from_units(aim));
        World::new(Rules::default(), flat_floor(), vec![character])
    }

    fn play(world: World, situation: Situation, controls: Controls, frames: usize) -> World {
        (0..frames).fold(world, |world, _| world.advance(&[Orders { controls, situation }]))
    }

    /// State and aim after so many frames.
    fn aim_after(world: World, weapon: OtherWeapon, controls: Controls, frames: usize) -> i32 {
        let world = play(world, holding(weapon), controls, frames);
        assert_eq!(world.character(0).state, State::Aiming);
        world.character(0).aim.units()
    }

    /// The states that the character goes through, each with the number of rows that show it, until
    /// it stands.
    fn rows_until_standing(mut world: World, situation: Situation) -> Vec<(State, usize)> {
        let mut rows: Vec<(State, usize)> = Vec::new();
        while world.character(0).state != State::Standing {
            let state = world.character(0).state;
            match rows.last_mut() {
                Some((last, count)) if *last == state => *count += 1,
                _ => rows.push((state, 1)),
            }
            assert_eq!(world.projectiles().count(), 0);
            world = play(world, situation, NOTHING, 1);
        }
        rows
    }

    #[test]
    fn the_aim_of_another_weapon_stays_in_its_range() {
        let standing = |aim| somebody(State::Standing, aim);
        assert_eq!(aim_after(standing(40000), AIMED, UP, 1), 39936 + 512);
        assert_eq!(aim_after(standing(65536), AIMED, DOWN, 1), 55296 - 512);
        assert_eq!(aim_after(standing(40960), AIMED, UP, 60), 55296);
        assert_eq!(aim_after(standing(40960), AIMED, DOWN, 60), 32768);
        // The idle time makes it aim as well.
        assert_eq!(aim_after(standing(65536), AIMED, NOTHING, 25), 55296);
    }

    #[test]
    fn an_aim_that_does_not_move_is_taken_on_entering_aiming() {
        for aim in [32768, 38400, 65536] {
            let standing = somebody(State::Standing, aim);
            assert_eq!(aim_after(standing.clone(), LEVEL_ONLY, UP, 30), 40960);
            assert_eq!(aim_after(standing, LEVEL_ONLY, DOWN, 1), 40960);
        }
    }

    #[test]
    fn selecting_another_weapon_brings_the_aim_into_its_range() {
        let aim_after = |state, aim, weapon| {
            let weapon = Weapon::Described(weapon);
            let selection = Some(Selection { weapon, raised_when_idle: true, aim: None });
            let situation = Situation { selection, ..holding(AIMED) };
            play(somebody(state, aim), situation, NOTHING, 1).character(0).aim.units()
        };
        for state in [State::Standing, State::StandingAfterTurn, State::Aiming] {
            assert_eq!(aim_after(state, 57344, AIMED), 55296);
            assert_eq!(aim_after(state, 32768, LEVEL_ONLY), 40960);
        }
        // Whoever does something else does not aim yet.
        assert_eq!(aim_after(State::Walking, 57344, AIMED), 57344);
    }

    #[test]
    fn a_weapon_may_bring_the_aim_into_its_range_at_every_select() {
        // Recorded: b277, and a select in aiming, which rounds as well.
        let clamping =
            OtherWeapon { highest_aim: GroundAim::from_units(55705), select_clamps: true, ..AIMED };
        let aim_after = |state, aim, weapon| {
            let mut world = somebody(state, aim);
            world.character_mut(0).clock = Some(Clock::start(ClockKind::GetUp));
            let world = {
                let weapon = Weapon::Described(weapon);
                let selection = Some(Selection { weapon, raised_when_idle: true, aim: None });
                play(world, Situation { selection, ..holding(AIMED) }, NOTHING, 1)
            };
            (world.character(0).state, world.character(0).aim.units())
        };
        assert_eq!(aim_after(State::GettingUp, 60928, clamping), (State::GettingUp, 55705));
        assert_eq!(aim_after(State::GettingUp, 20001, clamping), (State::GettingUp, 32768));
        assert_eq!(aim_after(State::GettingUp, 40001, clamping), (State::GettingUp, 40001));
        assert_eq!(aim_after(State::Aiming, 57344, clamping), (State::Aiming, 55296));
        assert_eq!(aim_after(State::Standing, 55808, clamping), (State::Aiming, 55296));
        assert_eq!(aim_after(State::GettingUp, 60928, AIMED), (State::GettingUp, 60928));
    }

    #[test]
    fn up_and_down_move_the_aim_during_a_use_for_as_long_as_the_weapon_allows() {
        let aims = |is_aimed_in_use| {
            let weapon = OtherWeapon { is_aimed_in_use, rows_after_shot: 1, ..AIMED };
            let mut world = play(somebody(State::Aiming, 40960), holding(weapon), PRESS, 1);
            [State::Firing, State::AfterShot, State::ShotDone].map(|state| {
                assert_eq!(world.character(0).state, state);
                world = play(world.clone(), holding(weapon), UP, 1);
                world.character(0).aim.units() - 40960
            })
        };
        assert_eq!([false, true].map(aims), [[0; 3], [512, 1024, 1536]]);

        // Not beyond its range.
        let fired = play(somebody(State::Aiming, 55296), holding(AIMED), PRESS, 1);
        assert_eq!(play(fired, holding(AIMED), UP, 10).character(0).aim.units(), 55296);
    }

    #[test]
    fn the_game_brings_the_aim_into_the_range_as_well_when_it_hands_over_the_weapon() {
        let highest_aim = GroundAim::from_units(55705);
        let clamping = OtherWeapon { highest_aim, select_clamps: true, ..AIMED };
        for (weapon, aim) in [(clamping, 55705), (AIMED, 60928)] {
            let by_key = Situation {
                turn_starts: Some(TurnStart::ByKey),
                has_turn: false,
                weapon_raised_when_idle: true,
                ..holding(weapon)
            };
            let late = Situation { late_weapon: Weapon::Described(weapon), ..holding(AIMED) };
            for (situation, idle_frames) in [(by_key, 1), (late, 8)] {
                let mut world = somebody(State::Standing, 60928);
                world.character_mut(0).idle_frames = 7;
                let world = play(world, situation, NOTHING, 1);
                let character = world.character(0);
                // It does nothing else: the weapon stays down, and only a turn's start ends the idling.
                assert_eq!((character.state, character.aim.units()), (State::Standing, aim));
                assert_eq!(character.idle_frames, idle_frames);
            }
        }
    }

    /// Somebody in `state` takes `weapon` in hand and presses keys in the same frame.
    fn select(state: State, aim: i32, weapon: OtherWeapon, held_up: bool, keys: Controls) -> World {
        let weapon = Weapon::Described(weapon);
        let selection = Some(Selection { weapon, raised_when_idle: held_up, aim: None });
        let situation = Situation { selection, weapon: Weapon::Rope, ..holding(AIMED) };
        play(somebody(state, aim), situation, keys, 1)
    }

    #[test]
    fn a_wide_step_rounds_the_aim_when_the_weapon_is_raised() {
        // The entries without a key that specs/05 lists, and a tie, which goes up.
        for (aim, expected) in [
            (3072, 24576),
            (8192, 24576),
            (20992, 24576),
            (28160, 24576),
            (33792, 32768),
            (36863, 32768),
            (36864, 40960),
            (38400, 40960),
            (39936, 40960),
            (48128, 40960),
            (61440, 40960),
        ] {
            let idler = somebody(State::Standing, aim);
            assert_eq!(aim_after(idler, WIDE, NOTHING, 25), expected, "{aim}");
            for state in [State::Standing, State::Aiming] {
                let world = select(state, aim, WIDE, true, NOTHING);
                let character = world.character(0);
                assert_eq!((character.state, character.aim.units()), (State::Aiming, expected));
            }
        }
    }

    #[test]
    fn a_wide_step_by_key_starts_from_the_aim_as_it_was() {
        let walker = |aim| somebody(State::Walking, aim);
        assert_eq!(aim_after(walker(35840), WIDE, UP, 1), 40960);
        // 16384 is below the range. Had the aim been rounded first, this would be 32768.
        assert_eq!(aim_after(walker(8192), WIDE, UP, 1), 24576);
        assert_eq!(aim_after(walker(32768), WIDE, DOWN, 1), 24576);
        // A select comes before the key and has rounded it already: to 40960 here.
        let selected = select(State::Aiming, 52224, WIDE, true, DOWN);
        assert_eq!(selected.character(0).aim.units(), 32768);
        // Another step and range.
        let wider = OtherWeapon {
            lowest_aim: GroundAim::from_units(16384),
            highest_aim: GroundAim::from_units(49152),
            aim_step: AimStep::Wide(16384),
            ..WIDE
        };
        assert_eq!(aim_after(walker(20000), wider, UP, 1), 32768);
        assert_eq!(aim_after(walker(45000), wider, UP, 1), 49152);
    }

    #[test]
    fn a_held_key_takes_a_wide_step_every_16_frames() {
        let mut world = somebody(State::Aiming, 24576);
        let mut aims = Vec::new();
        for _ in 0..40 {
            world = play(world, holding(WIDE), UP, 1);
            aims.push(world.character(0).aim.units());
        }
        assert_eq!(aims[..16], [32768; 16]);
        assert_eq!(aims[16..], [40960; 24]);
    }

    #[test]
    fn the_two_keys_wait_apart_and_whether_they_are_held_or_not() {
        let stepped = play(somebody(State::Aiming, 24576), holding(WIDE), UP, 1);
        let pressed_after = |frames, key| {
            let world = play(stepped.clone(), holding(WIDE), NOTHING, frames);
            play(world, holding(WIDE), key, 1).character(0).aim.units()
        };
        // Pressed again 15 frames after its last step, the key does nothing; 16 after, it does.
        assert_eq!(pressed_after(14, UP), 32768);
        assert_eq!(pressed_after(15, UP), 40960);
        assert_eq!(pressed_after(0, DOWN), 24576);
    }

    /// The aims after each of so many frames, with down held only in some of them.
    fn aims_with_down(frames: usize, is_held: impl Fn(usize) -> bool) -> Vec<i32> {
        let mut world = somebody(State::Aiming, 40960);
        let next = |frame| {
            world =
                play(world.clone(), holding(WIDE), if is_held(frame) { DOWN } else { NOTHING }, 1);
            world.character(0).aim.units()
        };
        (0..frames).map(next).collect()
    }

    #[test]
    fn down_held_for_17_frames_steps_in_the_first_and_the_last() {
        // Recorded, specs/05.
        let aims = aims_with_down(17, |_| true);
        assert_eq!(aims[..16], [32768; 16]);
        assert_eq!(aims[16], 24576);
    }

    #[test]
    fn down_pressed_again_after_8_frames_does_not_step_but_after_16_it_does() {
        // Recorded, specs/05.
        let aims = aims_with_down(18, |frame| matches!(frame, 0..=3 | 8..=11 | 16..));
        assert_eq!(aims[..16], [32768; 16]);
        assert_eq!(aims[16..], [24576; 2]);
    }

    #[test]
    fn a_key_that_waits_still_raises_the_weapon() {
        for state in [State::Standing, State::Walking] {
            let mut world = play(somebody(State::Aiming, 24576), holding(WIDE), UP, 1);
            let character = world.character_mut(0);
            (character.state, character.aim) = (state, GroundAim::from_units(33792));
            // Rounded as on any entry. The step would lead to 40960.
            assert_eq!(aim_after(world.clone(), WIDE, UP, 1), 32768);
            assert_eq!(aim_after(world.clone(), WIDE, UP, 14), 32768);
            assert_eq!(aim_after(world, WIDE, UP, 16), 40960);
        }
    }

    #[test]
    fn without_steps_the_aim_stays_as_it_is_however_the_weapon_is_raised() {
        for weapon in [STILL, WITHOUT_AIM] {
            let narrow = OtherWeapon { lowest_aim: GroundAim::from_units(50000), ..weapon };
            let aim = 40001;
            assert_eq!(aim_after(somebody(State::Standing, aim), narrow, NOTHING, 25), aim);
            for state in [State::Standing, State::Aiming] {
                let selected = select(state, aim, narrow, true, NOTHING);
                assert_eq!(selected.character(0).state, State::Aiming);
                assert_eq!(selected.character(0).aim.units(), aim);
                let fired = play(somebody(state, aim), holding(narrow), PRESS, 1);
                assert_eq!(fired.character(0).state, State::Firing);
                assert_eq!(fired.character(0).aim.units(), aim);
            }
        }
    }

    #[test]
    fn a_step_of_zero_raises_the_weapon_and_leaves_the_aim() {
        for key in [UP, DOWN] {
            for state in [State::Standing, State::Walking, State::Aiming] {
                assert_eq!(aim_after(somebody(state, 40000), STILL, key, 20), 40000);
            }
        }
    }

    #[test]
    fn the_keys_do_nothing_with_a_weapon_that_has_no_aim() {
        for key in [UP, DOWN] {
            for state in [State::Standing, State::Aiming] {
                let world = play(somebody(state, 40000), holding(WITHOUT_AIM), key, 20);
                let character = world.character(0);
                assert_eq!((character.state, character.aim.units()), (state, 40000));
            }
        }
        // Recorded (t069): aiming with the rope, such a weapon is selected with up held.
        let world = select(State::Aiming, 51712, WITHOUT_AIM, false, UP);
        let not_held_up = Situation { weapon_raised_when_idle: false, ..holding(WITHOUT_AIM) };
        for frames in [0, 10] {
            let world = play(world.clone(), not_held_up, UP, frames);
            let character = world.character(0);
            assert_eq!((character.state, character.aim.units()), (State::Standing, 51712));
            assert_eq!(character.idle_frames, 1, "the key still is something to do");
        }
    }

    #[test]
    fn a_weapon_that_is_not_charged_fires_on_the_press() {
        for weapon in [AIMED, FOR_JUMPS] {
            let world = play(somebody(State::Aiming, 40960), holding(weapon), PRESS, 1);
            assert_eq!(world.character(0).power, weapon.power);
            let rows = weapon.rows_after_shot as usize;
            let expected = [(State::Firing, 1), (State::AfterShot, rows), (State::ShotDone, 1)];
            assert_eq!(rows_until_standing(world.clone(), holding(weapon)), expected);
            // Also if the weapon is gone from the hand right after the press.
            let empty_handed = Situation { weapon: Weapon::None, ..holding(weapon) };
            assert_eq!(rows_until_standing(world, empty_handed), expected);
        }
    }

    #[test]
    fn a_charged_weapon_gains_its_own_power() {
        let slow = OtherWeapon { power: Fixed::from_units(500), ..CHARGED };
        for weapon in [CHARGED, slow] {
            let world = play(somebody(State::Standing, 40960), holding(weapon), PRESS, 1);
            let world = play(world, holding(weapon), NOTHING, 5);
            let shooter = world.character(0);
            assert_eq!(shooter.state, State::Charging);
            assert_eq!(shooter.power.units(), 6 * weapon.power.units());

            let release = Controls { fire_release: true, ..NOTHING };
            let world = play(world, holding(weapon), release, 1);
            assert_eq!(world.character(0).power.units(), 6 * weapon.power.units());
            let expected = [(State::Firing, 1), (State::AfterShot, 6), (State::ShotDone, 1)];
            assert_eq!(rows_until_standing(world, holding(weapon)), expected);
        }
    }

    /// Somebody 20 pixels above the floor.
    fn in_the_air(state: State) -> World {
        let mut world = somebody(state, 40960);
        world.character_mut(0).position = Vector::ZERO.offset_pixels(500, 150);
        world
    }

    #[test]
    fn only_some_other_weapons_work_in_a_jump() {
        let power_after_press = |weapon, state| {
            let world = play(in_the_air(state), holding(weapon), PRESS, 1);
            let character = world.character(0);
            assert_eq!((character.state, character.clock), (state, None));
            character.power.units()
        };
        assert_eq!(power_after_press(FOR_JUMPS, State::Jumping), 3276);
        assert_eq!(power_after_press(FOR_JUMPS, State::Falling), 0);
        assert_eq!(power_after_press(AIMED, State::Jumping), 0);
    }

    #[test]
    fn another_weapon_used_in_a_jump_only_sets_the_power() {
        let jump = |controls| play(in_the_air(State::Jumping), holding(FOR_JUMPS), controls, 1);
        let (mut fired, mut plain) = (jump(PRESS), jump(NOTHING));
        let mut landings = 0;
        for _ in 0..60 {
            let expected = Character { power: FOR_JUMPS.power, ..plain.character(0).clone() };
            assert_eq!(*fired.character(0), expected);
            if let (State::Landing, Some(clock)) = (expected.state, expected.clock) {
                assert_eq!(clock.kind, ClockKind::LandShort);
                landings += 1;
            }
            // Later on it would stand idle and raise the weapon.
            if expected.state == State::Standing {
                break;
            }
            fired = play(fired, holding(FOR_JUMPS), NOTHING, 1);
            plain = play(plain, holding(FOR_JUMPS), NOTHING, 1);
        }
        assert!(landings > 0);
        assert_eq!(fired.character(0).state, State::Standing);
    }

    #[test]
    fn an_unknown_time_after_the_shot_counts_as_none() {
        for rows_after_shot in [-1, 0] {
            let weapon = OtherWeapon { rows_after_shot, ..AIMED };
            let world = play(somebody(State::Aiming, 40960), holding(weapon), PRESS, 1);
            let expected = [(State::Firing, 1), (State::ShotDone, 1)];
            assert_eq!(rows_until_standing(world, holding(weapon)), expected);
        }
    }

    #[test]
    fn after_letting_go_of_the_rope_fire_shoots_it_again_whatever_the_weapon() {
        for weapon in [AIMED, CHARGED, FOR_JUMPS].map(Weapon::Described) {
            let mut world = in_the_air(State::RopeFall);
            let faller = world.character_mut(0);
            (faller.rope.attached_this_turn, faller.rope.shots_left) = (true, -1);
            let situation = Situation { weapon, ..holding(AIMED) };
            let world = play(world, situation, PRESS, 1);
            let faller = world.character(0);
            assert_eq!((faller.state, faller.rope.shot_flying), (State::RopeFall, true));
            assert_eq!(faller.power, Fixed::ZERO);
        }
    }
}
