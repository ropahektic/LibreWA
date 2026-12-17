//! Taking up a game that is already under way, between two of its turns.
//!
//! Rules: specs/05-columns.md, "Start values". What they mean for the turn is in specs/09-turn.md.

use super::accounts::{Accounts, TeamLoss};
use super::order::SideOrder;
use super::{Career, Flow, Game, Phase, Team, TurnRules};
use crate::controls::Selection;
use crate::fixed::Fixed;
use crate::world::World;

/// What a game remembers between two turns and the world does not show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interlude {
    /// The frames that were left of the latest turn.
    pub clock: i32,
    /// The team that had the latest turn. `None` if nobody in the world is in it.
    pub latest_team: Option<usize>,
    pub next_side: usize,
    /// The team that each side played last, by the number of the side.
    pub last_teams: Vec<Option<usize>>,
    /// By the number of the team.
    pub teams: Vec<TeamPast>,
    /// By the number of the character.
    pub characters: Vec<CharacterPast>,
    /// The most health that any team has had in this game.
    pub largest_total: i32,
    /// The largest single loss of the latest turn.
    pub worst_loss: Option<TeamLoss>,
    /// What the gravity is when nobody changes it. The world may still be under that of the latest turn.
    pub full_gravity: Fixed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TeamPast {
    /// The character that played its last turn.
    pub last_player: Option<usize>,
    /// Where the bar of its health is shown, counted from the top. `None` if it has none.
    pub bar_place: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CharacterPast {
    /// The weapon it chose last, if its team still has that.
    pub last_weapon: Option<Selection>,
    pub has_had_turn: bool,
    /// Health that it has lost and the game has not shown yet.
    pub open_damage: i32,
}

impl Game {
    /// Goes on with a game in which a turn has just ended. Whoever has not had a turn yet counts as still
    /// being as it began the game.
    pub fn take_up(world: World, rules: TurnRules, interlude: Interlude) -> Game {
        let teams = interlude
            .teams
            .iter()
            .map(|past| Team { last_player: past.last_player, ..Team::default() });
        let careers =
            interlude.characters.iter().zip(world.characters()).map(|(past, character)| Career {
                last_weapon: past.last_weapon,
                starting_state: (!past.has_had_turn).then_some(character.state),
            });
        let flow = Flow {
            rules,
            phase: Phase::BetweenTurns,
            next_turn_is_due: false,
            player: None,
            // Without one, a number that no team has.
            team: interlude.latest_team.unwrap_or(usize::MAX),
            clock: interlude.clock,
            weapon: None,
            shot: None,
            is_skipping: false,
            accounts: Accounts::taken_up(&world, &interlude),
            teams: teams.collect(),
            careers: careers.collect(),
            full_gravity: interlude.full_gravity,
            next_wind: None,
            weapon_instead: None,
            order: SideOrder { next_side: interlude.next_side, last_teams: interlude.last_teams },
        };
        Game { world, flow }
    }
}
