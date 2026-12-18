//! What no recording shows yet about the turn. Each open point has its answer here and nowhere else, so
//! that it can be changed alone once the answer is known.
//!
//! Rules: specs/04-rope.md, 09-turn.md and 10-weapons.md, where they say "not recorded" or "open".

use crate::character::{Character, State};
use crate::controls::{Controls, Selection, Weapon};
use crate::fixed::Fixed;
use crate::game::Sequel;
use crate::land::Land;
use crate::outline::{Outline, PIXEL};
use crate::rope::keys::lose_hold;
use crate::rules::{Rules, TurnEndHold};
use crate::vector::Vector;
use crate::weapon_record::ThrowSettings;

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

/// Whether this input is a key that ends the wait at the start of a turn. A select is one, and here every
/// other key as well. Letting go of a key is not pressing one.
pub(crate) fn is_key(controls: &Controls, selection: Option<&Selection>) -> bool {
    // Whether a setting key ends it is not known.
    selection.is_some()
        || Controls { fire_release: false, setting: false, ..*controls } != Controls::NONE
}

/// What follows the use of a weapon for which the settings say nothing. All weapons that do damage end
/// the attack part of the turn. Nobody says which of the described ones do none, nor how long a retreat
/// any weapon has of its own.
pub(crate) fn usual_sequel(weapon: Weapon) -> Sequel {
    match weapon {
        Weapon::None | Weapon::Rope | Weapon::PickCharacter => Sequel::TurnGoesOn,
        Weapon::JumpTo => Sequel::TurnEnds,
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

/// Whether a display of damage is a first one, which always brings a message. The game keeps a mark for
/// that, and nobody has traced when it is cleared. Here it is never cleared.
pub(crate) fn is_first_display(has_displayed: bool) -> bool {
    !has_displayed
}

/// What everybody has set for thrown weapons when a game begins. The recorded runs give the settings of
/// every frame, but not where they come from.
pub(crate) const THROW_SETTINGS_AT_START: ThrowSettings =
    ThrowSettings { fuse_seconds: 3, bounces_high: false };

/// How many herd walkers a character drops in one use until the player chooses. The cases give the choice
/// (`in_herd`), but not what it is before.
pub(crate) const HERD_SIZE_AT_START: i32 = 1;

/// For so long the world is active after every display of damage. That is what a display without a message
/// takes until the next step, 84 frames later, less the 12 that the world then needs to be still. Nobody
/// says what it is that moves for so long.
pub(crate) const ACTIVE_FRAMES_AFTER_DISPLAY: i32 = 72;

/// The frame of dying in which a random number is drawn for a sound. The spec says: about a quarter of the
/// way through.
pub(crate) const FRAME_OF_DEATH_DRAW: i32 = 21;

/// Whether the panel with the health of the teams is in view in a game that is taken up between two turns.
/// Mostly it is not, as it leaves soon after the first key of a turn.
pub(crate) const PANEL_IS_IN_VIEW_MIDWAY: bool = false;

/// The shape that an arrow has for its hits, which turns with the flight. There are 32 of them, and the
/// spec does not give them yet. Until it does, an arrow is as small there as in its flight.
pub(crate) fn turned_arrow(_velocity: Vector) -> &'static Outline {
    &PIXEL
}

/// What an arrow adds to the land where it stays. The 32 pictures for that are not given either, and here
/// it is the one pixel that it was in.
pub(crate) fn leave_arrow_in_land(place: Vector, land: &mut Land) {
    land.fill(place.x.pixel(), place.y.pixel());
}

/// Where a jump to another place leads if the player puts down this point. The spec says that it is moved
/// to a free place near by, but not how that is found. Until it does, only the point itself will do.
pub(crate) fn free_place_near(point: Vector, land: &Land) -> Option<Vector> {
    (!land.blocks(point)).then_some(point)
}

/// What becomes of somebody on the spring rope when the turn ends. Nobody says; here the rope lets go, as it
/// does for somebody with a thruster.
pub(crate) fn leave_spring_rope_after_turn(character: &mut Character, rules: &Rules) {
    lose_hold(character, rules);
    character.enter(State::Falling);
}

/// How many frames more than one the uppercut stays in after_shot once it is still. The spec says that
/// this lasts as long as its pictures, which it does not give. On flat ground the use ends 70 frames after
/// the take-off, and the fall back takes 50 of them; so after_shot shows for 19 rows, and shot_done for one.
pub(crate) const UPPERCUT_WAIT_AT_REST: i32 = 18;

/// Whether a character that a flame hits now cries out, which takes a random number. It does not if it
/// already did in the last 24 frames; the spec leaves open how that clock counts. Here the cry of 24 frames
/// ago no longer counts.
pub(crate) fn cries_out(last_cry: Option<i32>, frame: i32) -> bool {
    last_cry.is_none_or(|last| frame.wrapping_sub(last) >= 24)
}

/// Frames from one shot of the small gun and of the quick gun to the next. The spec gives only the rapid
/// gun's 4, and the cases are to mark each shot. These follow from the recorded ends of the uses (154 and 58
/// frames after the first shot) and the waits of 2 after the last: 5 gaps of 30, and 9 of 6.
pub(crate) const SMALL_GUN_GAP: i32 = 30;
pub(crate) const QUICK_GUN_GAP: i32 = 6;

/// How much speed a sinking keg keeps in each frame. The spec gives none of the values of its body, so it
/// sinks as most things do.
pub(crate) const KEG_WATER_DAMPING: Fixed = Fixed::ratio(8, 10);
