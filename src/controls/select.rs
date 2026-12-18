//! Taking another weapon in hand, by a key or by the game itself.
//!
//! Rules: specs/03-standing-walking-jumping.md, "Weapon select" and "Late selects".

use super::{Selection, Situation, Weapon};
use crate::behaviour::raise_weapon;
use crate::character::{Character, State};
use crate::rules::Rules;

/// Takes another weapon in hand, if the player asks for one. Whoever stands around raises it or
/// lowers the old one at once; in all other states only the aim can change. A select does nothing to
/// anybody who does not have the turn. What the game itself selects does not come here: it is simply the
/// weapon in hand from then on, after [`receive_weapon`].
pub(super) fn select_weapon(character: &mut Character, situation: &mut Situation, rules: &Rules) {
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
    let looks_ahead = matches!(character.state, State::Standing | State::Waiting | State::Aiming);
    if weapon == Weapon::Rope && looks_ahead {
        character.aim = character.aim.max(rules.rope.aim_floor);
    }
    receive_weapon(character, &weapon);
    match character.state {
        State::Standing | State::Waiting if raised_when_idle => {
            raise_weapon(character, situation, rules);
        }
        State::Aiming if !raised_when_idle => character.stand(),
        State::ShotDone => character.stand_before_shot_is_over(),
        _ => {}
    }
    // Also for somebody who was aiming before.
    if character.state == State::Aiming {
        character.aim = match weapon {
            Weapon::Described(weapon) => weapon.settle(character.aim),

            weapon => weapon
                .aim_range()
                .map_or(character.aim, |(lowest, highest)| character.aim.max(lowest).min(highest)),
        };
    }
    if let Some(aim) = aim {
        character.aim = aim;
    }
}

/// What every select does to the aim, also when the game itself hands over the weapon.
pub(crate) fn receive_weapon(character: &mut Character, weapon: &Weapon) {
    if *weapon != Weapon::None {
        character.shots_left = weapon.shots_per_use();
    }
    if let Weapon::Described(weapon) = weapon {
        character.aim = weapon.aim_at_select(character.aim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aim::GroundAim;
    use crate::character::Facing;
    use crate::controls::{obey, Controls, Orders, TurnStart};
    use crate::fixed::Fixed;
    use crate::land::tests::flat_floor;
    use crate::vector::Vector;
    use crate::world::World;

    const NOTHING: Controls = Controls::NONE;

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
            assert_eq!(
                after(state, false, Some(TurnStart::BeforeSteps), false),
                (Aiming, 1, 32768)
            );
        }
        // In the last frame of the turn it acts as ever. Then the end puts the weapon away.
        for state in [Standing, Aiming] {
            assert_eq!(after(state, true, None, true), (Standing, 1, 32768));
        }

        // The weapon stays the old one for the rest of the frame too.
        let situation = Situation { has_turn: false, weapon: Weapon::LAUNCHER, ..in_turn(ROPE) };
        let mut orders = Orders { controls: NOTHING, situation };
        obey(&mut idle_for(0, Standing), &mut orders, &Rules::default());
        assert_eq!(orders.situation, situation);
    }

    #[test]
    fn a_select_starts_the_idle_count_again() {
        for state in [State::Standing, State::Waiting, State::Aiming] {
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
    fn a_setting_key_starts_the_idle_count_again_as_well() {
        let idle_after = |controls| {
            let situation =
                Situation { has_turn: true, weapons_enabled: true, ..Situation::default() };
            let world =
                World::new(Rules::default(), flat_floor(), vec![idle_for(44, State::Aiming)]);
            world.advance(&[Orders { controls, situation }]).character(0).idle_frames
        };
        assert_eq!(idle_after(NOTHING), 45);
        assert_eq!(idle_after(Controls { setting: true, ..NOTHING }), 1);
        let point = Some(Vector::ZERO.offset_pixels(10, 10));
        assert_eq!(idle_after(Controls { target: point, ..NOTHING }), 1);
    }

    #[test]
    fn a_standing_character_raises_a_selected_weapon_at_once() {
        for state in [State::Standing, State::Waiting] {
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
        assert_eq!([Standing, Waiting, Aiming].map(aim_after), [32768; 3]);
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
}
