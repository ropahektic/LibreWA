//! The range and the steps of the aim.

use super::*;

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
    for state in [State::Standing, State::Waiting, State::Aiming] {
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
            turn_starts: Some(TurnStart::BeforeSteps),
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
        world = play(world.clone(), holding(WIDE), if is_held(frame) { DOWN } else { NOTHING }, 1);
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
    // Recorded (w069): aiming with the rope, such a weapon is selected with up held.
    let world = select(State::Aiming, 51712, WITHOUT_AIM, false, UP);
    let not_held_up = Situation { weapon_raised_when_idle: false, ..holding(WITHOUT_AIM) };
    for frames in [0, 10] {
        let world = play(world.clone(), not_held_up, UP, frames);
        let character = world.character(0);
        assert_eq!((character.state, character.aim.units()), (State::Standing, 51712));
        assert_eq!(character.idle_frames, 1, "the key still is something to do");
    }
}
