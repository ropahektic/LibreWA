//! What no recording shows yet about the turn. Each open point has its answer here and nowhere else, so
//! that it can be changed alone once the answer is known.
//!
//! Rules: specs/09-turn.md and specs/04-rope.md, where they say "not recorded" or "open".

use crate::controls::{Controls, Selection, Weapon};
use crate::game::Sequel;
use crate::rules::TurnEndHold;

/// Whether the rope still holds when the turn becomes paused. Recorded are [`TurnEndHold::Nobody`], which
/// lets go, and [`TurnEndHold::Everybody`], but not the values between them.
pub(crate) fn rope_outlasts_pause(hold: TurnEndHold, health: i32) -> bool {
    hold != TurnEndHold::Nobody && health > 0
}

/// Whether the rope still holds when the turn ends. Recorded are a swinger under
/// [`TurnEndHold::Nobody`], and [`TurnEndHold::Everybody`]. Not recorded are the values between them, and
/// somebody who hangs still under [`TurnEndHold::Nobody`].
pub(crate) fn rope_outlasts_turn(hold: TurnEndHold, is_moving: bool) -> bool {
    match hold {
        TurnEndHold::Nobody => false,
        TurnEndHold::Swingers => is_moving,
        TurnEndHold::Everybody => true,
    }
}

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

/// Whether the display of damage after so many others is a first one, which always brings a message. The
/// game keeps a mark for that, and nobody has traced when it is cleared. Here it lasts for the whole
/// game.
pub(crate) fn is_first_display(displays_before: u32) -> bool {
    displays_before == 0
}

/// Who counts as hurt last when several are hurt in the same frame. Nobody says; here it is the last one
/// in the order of the characters.
pub(crate) fn last_of_those_hurt_together(numbers: &[usize]) -> Option<usize> {
    numbers.last().copied()
}
