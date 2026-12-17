//! Who plays next: the turns go round the sides, on each side round its teams, and in each team round its
//! characters.
//!
//! Rules: specs/09-turn.md, part 1; when a side is out of the game in part 6.

use super::{Flow, TurnRules};
use crate::world::World;

/// How far the turns have got on their way round the sides.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SideOrder {
    /// The side whose turn comes next, if it has a team that can play.
    pub next_side: usize,
    /// The team that each side played last, by the number of the side. `None` before its first turn.
    pub last_teams: Vec<Option<usize>>,
}

impl SideOrder {
    /// Before the first turn of a game with so many teams.
    pub fn at_start(teams: usize, rules: &TurnRules) -> SideOrder {
        let sides = (0..teams).map(|team| rules.side_of(team) + 1).max().unwrap_or(0);
        SideOrder { next_side: 0, last_teams: vec![None; sides] }
    }

    /// This team of this side gets the turn.
    pub fn note_turn(&mut self, side: usize, team: usize) {
        self.last_teams[side] = Some(team);
        self.next_side = (side + 1) % self.last_teams.len();
    }
}

impl Flow {
    /// `None` if nobody can play at all.
    pub(super) fn next_player(&self, world: &World) -> Option<usize> {
        let sides = self.order.last_teams.len();
        let mut from_next_on = (0..sides).map(|offset| (self.order.next_side + offset) % sides);
        let team = from_next_on.find_map(|side| self.next_of_side(side, world))?;
        self.next_of_team(team, world)
    }

    /// The team of this side that is the next to play. For as long as somebody in the game waits for its
    /// first turn, only teams in which somebody does are taken.
    fn next_of_side(&self, side: usize, world: &World) -> Option<usize> {
        let newcomers = self.waiting_for_first_turn(world);
        let has_newcomer =
            |team| newcomers.iter().any(|&number| world.character(number).team == team);
        let can_play = |&team: &usize| {
            self.rules.side_of(team) == side
                && self.next_of_team(team, world).is_some()
                && (newcomers.is_empty() || has_newcomer(team))
        };
        let teams = || (0..self.teams.len()).filter(can_play);
        next_in_round(teams, self.order.last_teams[side])
    }

    /// The character that this team would play now. Nobody plays for a team that has given up.
    pub(super) fn next_of_team(&self, team: usize, world: &World) -> Option<usize> {
        if self.teams[team].is_out {
            return None;
        }
        let can_play = |&number: &usize| {
            let character = world.character(number);
            character.team == team && character.health > 0 && world.bodies.is_present(number)
        };
        let living = || (0..world.characters().count()).filter(can_play);
        next_in_round(living, self.teams[team].last_player)
    }

    /// The characters that have not had their first turn, in the teams that are still in the game.
    pub(super) fn waiting_for_first_turn(&self, world: &World) -> Vec<usize> {
        let waits = |&number: &usize| {
            self.careers[number].starting_state.is_some()
                && !self.teams[world.character(number).team].is_out
        };
        world.bodies.acting().into_iter().filter(waits).collect()
    }

    /// Fewer than two sides have anybody left.
    pub(super) fn is_decided(&self, world: &World) -> bool {
        let living = |&team: &usize| self.next_of_team(team, world).is_some();
        let mut sides = (0..self.teams.len()).filter(living).map(|team| self.rules.side_of(team));
        let first = sides.next();
        sides.all(|side| Some(side) == first)
    }
}

/// The first of these numbers after the last one that had its turn, or else the first of all. They come in
/// rising order.
fn next_in_round<I: Iterator<Item = usize>>(
    numbers: impl Fn() -> I,
    last: Option<usize>,
) -> Option<usize> {
    let after_last = numbers().find(|&number| last.is_none_or(|last| number > last));
    after_last.or_else(|| numbers().next())
}
