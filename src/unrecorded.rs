//! What no recording shows yet about the turn. Each open point has its answer here and nowhere else, so
//! that it can be changed alone once the answer is known.
//!
//! Rules: specs/09-turn.md and specs/04-rope.md, where they say "not recorded" or "open".

use crate::character::State;
use crate::controls::{Controls, Selection, Weapon};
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

/// Whether using this weapon ends the attack part of the turn, so that the retreat follows. All weapons
/// that do damage end it. Nobody says which of the described ones do none.
pub(crate) fn leads_to_retreat(weapon: Weapon) -> bool {
    !matches!(weapon, Weapon::None | Weapon::Rope)
}

/// Whether the player can still take another weapon in hand during the retreat.
pub(crate) const SELECTS_COUNT_IN_RETREAT: bool = false;

/// Whether somebody of the team in play still holds up the end of the turn, once the retreat is over.
/// All recorded turns end in the next frame, also for those who walk, jump or fall by then.
pub(crate) fn holds_up_turn_end(weapon_in_use: bool) -> bool {
    weapon_in_use
}
