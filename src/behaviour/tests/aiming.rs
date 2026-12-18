//! Raising a weapon, aiming it, and the idle count that raises it by itself.

use super::*;

#[test]
fn the_first_step_of_the_aim_starts_from_a_notch() {
    let aim_after = |state, aim, controls| {
        let mut character = standing_in_row_170();
        character.state = state;
        character.aim = GroundAim::from_units(aim);
        let (land, rules) = (flat_floor(), Rules::default());
        let scene = Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules };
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
