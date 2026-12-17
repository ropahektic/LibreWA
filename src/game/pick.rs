//! Picking another character of the same team to play the rest of the turn.
//!
//! Rules: specs/10-weapons.md, "Pick character".

use super::{Flow, TeamInput};
use crate::controls::{Orders, TurnStart, Weapon};
use crate::unrecorded::is_key;
use crate::world::World;

impl Flow {
    /// The use of the tool is over, and from now on the team may go from one character to the next.
    pub(super) fn begin_picking(&mut self, player: usize, orders: &mut [Orders]) {
        self.is_picking = true;
        self.hand_out_weapon(player, orders);
    }

    /// Puts in hand what the game gives to a player.
    pub(super) fn hand_out_weapon(&mut self, player: usize, orders: &mut [Orders]) {
        self.weapon = self.teams[self.team].weapon_at_start(self.careers[player].last_weapon);
        orders[player].situation.late_weapon = self.weapon_in_hand();
    }

    /// The first thing that the player does ends the picking.
    pub(super) fn go_on_picking(
        &mut self,
        world: &World,
        input: &TeamInput,
        orders: &mut [Orders],
    ) {
        let Some(player) = self.active_player().filter(|_| self.is_picking) else {
            return;
        };
        let has_other_key = input.skips_turn || is_key(&input.controls, input.selection.as_ref());
        if has_other_key || world.character(player).is_moving() {
            self.is_picking = false;
        } else if input.picks_next {
            self.hand_over_turn(player, world, orders);
        }
    }

    /// For the one this is the end of a turn and for the other the start of one, but the turn itself goes
    /// on.
    fn hand_over_turn(&mut self, player: usize, world: &World, orders: &mut [Orders]) {
        let next = self.next_of_team(self.team, world).filter(|&next| next != player);
        let Some(next) = next else {
            return;
        };
        orders[player].situation.turn_ends = true;
        orders[next].situation.turn_starts = Some(TurnStart::AfterSteps);
        self.player = Some(next);
        self.teams[self.team].last_player = Some(next);
        self.hand_out_weapon(next, orders);
    }
}

/// Whether this tool leads to the picking.
pub(super) fn begins_picking(weapon: Weapon) -> bool {
    weapon == Weapon::PickCharacter
}
