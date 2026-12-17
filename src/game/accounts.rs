//! What a turn leaves to deal with once the world is still: damage that is not shown yet, the order of the
//! teams by health, and characters without health that have yet to die.
//!
//! Rules: specs/09-turn.md, part 4; who dies first in 08.

use super::Interlude;
use crate::character::State;
use crate::unrecorded::is_first_display;
use crate::world::{Loss, World};
use std::cmp::Reverse;

/// For so long everybody can read what the damage was. Nothing shortens it.
const FRAMES_OF_MESSAGE: i32 = 100;
/// So long two bars take to swap places: 3932 of 65536 a frame.
const FRAMES_OF_SWAP: i32 = 17;

/// What was dealt with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Damage,
    Swap,
    Death,
    /// There is nothing left to do.
    Nothing,
}

/// Health that somebody in a team has lost at one time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamLoss {
    pub team: usize,
    pub points: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accounts {
    /// By the number of the character. It is more than the true health by the damage not shown yet.
    shown_health: Vec<i32>,
    /// The true health when last looked at.
    seen_health: Vec<i32>,
    /// The largest single loss of health since the latest turn was set up.
    worst_loss: Option<TeamLoss>,
    /// How often damage has been shown. `None` if the game was taken up midway and nobody knows.
    displays: Option<u32>,
    /// The most that any team has had so far, with the damage that was not shown yet.
    largest_total: i32,
    /// The teams in the order in which the bars of their health are shown, the healthiest first.
    ranking: Vec<usize>,
    /// For so many frames a bar still moves.
    bars_move_for: i32,
    /// The character that begins to die in the next frame.
    next_death: Option<usize>,
}

impl Accounts {
    /// At the start of a game with so many teams.
    pub fn at_start(world: &World, teams: usize) -> Accounts {
        let health = health_of_all(world);
        let totals = health_of_teams(teams, &health, world);
        let mut ranking: Vec<usize> = (0..teams).collect();
        ranking.sort_by_key(|&team| Reverse(totals[team]));
        Accounts {
            shown_health: health.clone(),
            seen_health: health,
            worst_loss: None,
            displays: Some(0),
            largest_total: largest_of(&totals),
            ranking,
            bars_move_for: 0,
            next_death: None,
        }
    }

    /// In a game that is taken up between two turns.
    pub fn taken_up(world: &World, interlude: &Interlude) -> Accounts {
        let health = health_of_all(world);
        let open_damage = interlude.characters.iter().map(|character| character.open_damage);
        let mut ranking: Vec<usize> = (0..interlude.teams.len()).collect();
        // A team without a bar has nobody left.
        ranking.sort_by_key(|&team| interlude.teams[team].bar_place.unwrap_or(usize::MAX));
        Accounts {
            shown_health: health.iter().zip(open_damage).map(|(now, open)| now + open).collect(),
            seen_health: health,
            worst_loss: interlude.worst_loss,
            displays: None,
            largest_total: interlude.largest_total,
            ranking,
            bars_move_for: 0,
            next_death: None,
        }
    }

    fn totals(&self, health: &[i32], world: &World) -> Vec<i32> {
        health_of_teams(self.ranking.len(), health, world)
    }

    pub fn shown_health(&self, number: usize) -> i32 {
        self.shown_health[number]
    }

    pub fn next_death(&self) -> Option<usize> {
        self.next_death
    }

    /// It has begun.
    pub fn forget_next_death(&mut self) {
        self.next_death = None;
    }

    /// Whether the character has lost health that is not shown yet.
    pub fn has_open_damage(&self, number: usize, world: &World) -> bool {
        world.character(number).health < self.shown_health[number]
    }

    pub fn are_open(&self, world: &World) -> bool {
        self.any_open_damage(world) || world.next_to_die().is_some()
    }

    fn any_open_damage(&self, world: &World) -> bool {
        (0..self.shown_health.len()).any(|number| self.has_open_damage(number, world))
    }

    /// Follows in every frame what happens to everybody's health. Only damage waits to be shown.
    pub fn watch(&mut self, world: &World) {
        let health = health_of_all(world);
        for (number, (&now, &before)) in health.iter().zip(&self.seen_health).enumerate() {
            self.shown_health[number] += (now - before).max(0);
        }
        for &loss in &world.losses {
            // Of equal ones the first counts.
            if self.worst_loss.is_none_or(|worst| loss.points > worst.points) {
                let Loss { number, points } = loss;
                self.worst_loss = Some(TeamLoss { team: world.character(number).team, points });
            }
        }
        self.seen_health = health;
        let totals = self.totals(&self.shown_health, world);
        self.largest_total = self.largest_total.max(largest_of(&totals));
    }

    /// A new turn is set up. What was lost in the one before does not count any more.
    pub fn forget_losses(&mut self) {
        self.worst_loss = None;
    }

    /// The world is busy while a bar moves.
    pub fn move_bars(&mut self, world: &mut World) {
        if self.bars_move_for > 0 {
            self.bars_move_for -= 1;
            world.stir();
        }
    }

    /// Takes one step: all damage at once, then one swap after the other, then one death after the other.
    /// Each of them keeps the world busy, so that the next step has to wait until it is over.
    pub fn settle_next(&mut self, world: &mut World, team_in_play: usize) -> Work {
        if self.any_open_damage(world) {
            self.show_damage(world, team_in_play);
            return Work::Damage;
        }
        let totals = self.totals(&self.shown_health, world);
        let is_out_of_order = |pair: &[usize]| totals[pair[0]] < totals[pair[1]];
        if let Some(upper) = self.ranking.windows(2).position(is_out_of_order) {
            self.ranking.swap(upper, upper + 1);
            world.hold_for(FRAMES_OF_SWAP);
            return Work::Swap;
        }
        self.next_death = world.next_to_die();
        if self.next_death.is_some() {
            Work::Death
        } else {
            Work::Nothing
        }
    }

    fn show_damage(&mut self, world: &mut World, team_in_play: usize) {
        if self.damage_brings_message(world, team_in_play) {
            world.hold_for(FRAMES_OF_MESSAGE);
        }
        let health = health_of_all(world);
        let before = self.totals(&self.shown_health, world);
        let after = self.totals(&health, world);
        self.bars_move_for = frames_of_moving_bars(&before, &after, self.largest_total);
        self.shown_health = health;
        self.displays = self.displays.map(|displays| displays + 1);
    }

    /// Whether the game says something about the damage. Mostly it does, but not about a team that the
    /// damage has wiped out.
    fn damage_brings_message(&self, world: &World, team_in_play: usize) -> bool {
        let totals = self.totals(&health_of_all(world), world);
        // The turn may have been that of a team nobody knows.
        let has_health = |team: usize| totals.get(team).is_some_and(|&total| total > 0);
        let hurt: Vec<_> = world
            .characters()
            .enumerate()
            .filter(|&(number, _)| self.has_open_damage(number, world))
            .map(|(_, character)| character)
            .collect();
        let team_hurt_most = self.worst_loss.map(|loss| loss.team);
        let hurt_itself = hurt.iter().any(|character| character.team == team_in_play);
        hurt_itself && has_health(team_in_play)
            || is_first_display(self.displays)
            || hurt.iter().any(|character| character.state == State::Drowning)
            || team_hurt_most.is_some_and(has_health)
    }
}

/// The bars of the teams' health move to their new totals all at the same time, at a hundredth of the
/// largest total a frame.
fn frames_of_moving_bars(before: &[i32], after: &[i32], largest_total: i32) -> i32 {
    let largest = largest_total.max(1);
    let way = before.iter().zip(after).map(|(before, after)| (before - after).abs()).max();
    (way.unwrap_or(0) * 100 + largest - 1).div_euclid(largest)
}

fn largest_of(totals: &[i32]) -> i32 {
    totals.iter().copied().max().unwrap_or(0)
}

fn health_of_all(world: &World) -> Vec<i32> {
    world.characters().map(|character| character.health).collect()
}

/// What the characters of each team have together, by the number of the team.
fn health_of_teams(teams: usize, health: &[i32], world: &World) -> Vec<i32> {
    let mut totals = vec![0; teams];
    for (character, health) in world.characters().zip(health) {
        totals[character.team] += health;
    }
    totals
}
