//! What no recording shows yet about the turn. Each open point has its answer here and nowhere else, so
//! that it can be changed alone once the answer is known.
//!
//! Rules: specs/09-turn.md and specs/04-rope.md, where they say "not recorded" or "open".

use crate::character::State;
use crate::controls::{Controls, Selection, Weapon};
use crate::game::Sequel;
use crate::rules::TurnEndHold;

/// Whether the rope still holds when the turn becomes paused. Only letting go, with
/// [`TurnEndHold::Nobody`], is recorded.
pub(crate) fn rope_outlasts_pause(hold: TurnEndHold, health: i32) -> bool {
    hold != TurnEndHold::Nobody && health > 0
}

/// Whether the rope still holds when the turn ends. Recorded are a swinger under
/// [`TurnEndHold::Nobody`], and [`TurnEndHold::Everybody`].
pub(crate) fn rope_outlasts_turn(hold: TurnEndHold, is_moving: bool) -> bool {
    match hold {
        TurnEndHold::Nobody => false,
        TurnEndHold::Swingers => is_moving,
        TurnEndHold::Everybody => true,
    }
}

/// How a swinger leaves the rope at the end of the retreat. This decides its landing too, which the
/// recordings stop short of: from here on it is a fall like any other.
pub(crate) const OFF_ROPE_AT_PAUSE: State = State::Falling;

/// Whether the end of the turn makes somebody in rope_fall tumble. Where this seems recorded, the rules of
/// flight already give it in the same frame, so the end of the turn adds nothing.
pub(crate) const TURN_END_TUMBLES_ROPE_FALL: bool = false;

/// Whether this input ends the wait before a turn. A select does, and here every other key as well.
/// Letting go of a key is not pressing one.
pub(crate) fn ends_start_wait(controls: &Controls, selection: Option<&Selection>) -> bool {
    selection.is_some() || Controls { fire_release: false, ..*controls } != Controls::NONE
}

/// Whether a finished shot was the last one of its weapon. No weapon with several shots is known yet.
pub(crate) fn was_last_shot(_weapon: Weapon) -> bool {
    true
}

/// What follows the use of a weapon for which the settings say nothing. All weapons that do damage end
/// the attack part of the turn. Nobody says which of the described ones do none, nor how long a retreat
/// any weapon has of its own.
pub(crate) fn usual_sequel(weapon: Weapon) -> Sequel {
    match weapon {
        Weapon::None | Weapon::Rope => Sequel::TurnGoesOn,
        _ => Sequel::Retreat { at_least: 0 },
    }
}

/// How long the retreat after a use from the rope is. Whether the setting for that is the least length or
/// the only one is not recorded.
pub(crate) fn retreat_from_rope(on_the_ground: i32, setting: i32) -> i32 {
    on_the_ground.max(setting)
}

/// Whether the player can still take another weapon in hand during the retreat.
pub(crate) const SELECTS_COUNT_IN_RETREAT: bool = false;

/// Whether somebody in this state will not have its first turn any more, so that no turn's end waits less
/// for it. Dying does that. A drowning character is taken for dying, which nobody says.
pub(crate) fn loses_first_turn(state: State) -> bool {
    matches!(state, State::Dying | State::Drowning)
}

/// Whether the game says something about the damage when it shows it. Three recorded displays came
/// without any message, and so without the hold. Nobody says when that happens.
pub(crate) const DAMAGE_BRINGS_MESSAGE: bool = true;

/// For how many frames the bars of the teams' health move to their new totals, at a hundredth of the
/// largest total a frame. The largest is taken to be that of the moment before.
pub(crate) fn frames_of_moving_bars(before: &[i32], after: &[i32]) -> i32 {
    let largest = before.iter().copied().max().unwrap_or(0).max(1);
    let way = before.iter().zip(after).map(|(before, after)| (before - after).abs()).max();
    (way.unwrap_or(0) * 100 + largest - 1).div_euclid(largest)
}
