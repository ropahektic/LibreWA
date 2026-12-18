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
    /// Damage has been shown before in this game.
    pub has_displayed: bool,
    /// What the gravity is when nobody changes it. The world may still be under that of the latest turn.
    pub full_gravity: Fixed,
    /// The latest turn used a weapon that ends the attack and hurt nobody, so the game will say so
    /// first.
    pub turn_message: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamPast {
    /// The character that played its last turn.
    pub last_player: Option<usize>,
    /// Where the bar of its health is shown, counted from the top. `None` if it has none.
    pub bar_place: Option<usize>,
    /// What it can use when its next turn starts, in the order of the game.
    pub usable_weapons: Vec<Selection>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CharacterPast {
    /// The weapon it chose last.
    pub last_weapon: Option<Selection>,
    /// It is still in the state in which it began the game, and has had no turn.
    pub is_as_at_start: bool,
    /// Health that it has lost and the game has not shown yet.
    pub open_damage: i32,
    /// What the panel shows of its health, which may still be on its way. `None`: all that is shown.
    pub displayed_health: Option<Fixed>,
    /// The health that a sickness takes from it before each turn.
    pub sick_dose: i32,
}

impl Game {
    /// Goes on with a game in which a turn has just ended.
    pub fn take_up(mut world: World, rules: TurnRules, interlude: Interlude) -> Game {
        let characters = world.characters().count();
        for (number, past) in interlude.characters.iter().enumerate().take(characters) {
            world.character_mut(number).sick_dose = past.sick_dose;
        }
        let teams = interlude.teams.iter().map(|past| Team {
            last_player: past.last_player,
            usable_weapons: Some(past.usable_weapons.clone()),
            ..Team::default()
        });
        let careers =
            interlude.characters.iter().zip(world.characters()).map(|(past, character)| Career {
                last_weapon: past.last_weapon,
                starting_state: past.is_as_at_start.then_some(character.state),
            });
        let flow = Flow {
            accounts: Accounts::taken_up(&world, &interlude, &rules),
            rules,
            phase: Phase::BetweenTurns,
            next_turn_is_due: false,
            player: None,
            // Without one, a number that no team has.
            team: interlude.latest_team.unwrap_or(usize::MAX),
            clock: interlude.clock,
            weapon: None,
            weapon_before: None,
            shot: None,
            is_skipping: false,
            is_picking: false,
            has_attacked: interlude.turn_message,
            teams: teams.collect(),
            careers: careers.collect(),
            full_gravity: interlude.full_gravity,
            next_wind: None,
            order: SideOrder { next_side: interlude.next_side, last_teams: interlude.last_teams },
        };
        Game { world, flow }
    }
}
