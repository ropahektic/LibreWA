//! How a weapon without rules of its own is aimed and used.
//!
//! Rules: specs/05-columns.md, "Proposed: how an `other` weapon is aimed and used". That is a
//! proposal, which may still change. So cases can be read with it, but nothing acts on it yet.

use crate::aim::GroundAim;
use crate::fixed::Fixed;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OtherWeapon {
    /// Up and down move the aim.
    pub aim_moves: bool,
    pub lowest_aim: GroundAim,
    pub highest_aim: GroundAim,
    /// The aim that it comes with. Without one, the character keeps its own.
    pub own_aim: Option<GroundAim>,
    /// Holding the fire key charges it. If not, it fires on the press.
    pub is_charged: bool,
    /// Power gained per frame of charging, or all the power of a press.
    pub power_step: Fixed,
    /// How often it can be used before the shot is over.
    pub shots: i32,
    /// How many frames the character waits after a use. With none it stands at once.
    pub frames_after_shot: i32,
    /// It can be used in a jump.
    pub works_in_jump: bool,
}
