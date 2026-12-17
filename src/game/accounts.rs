//! What a turn leaves to deal with once the world is still: damage that is not shown yet, the order of the
//! teams by health, and characters without health that have yet to die.
//!
//! Rules: specs/09-turn.md, part 4; who dies first in 08.

use crate::unrecorded::{frames_of_moving_bars, DAMAGE_BRINGS_MESSAGE};
use crate::world::World;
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accounts {
    /// By the number of the character.
    shown_health: Vec<i32>,
    /// The teams in the order in which the bars of their health are shown, the healthiest first.
    ranking: Vec<usize>,
    /// For so many frames a bar still moves.
    bars_move_for: i32,
    /// The character that begins to die in the next frame.
    next_death: Option<usize>,
}

impl Accounts {
    pub fn of(world: &World) -> Accounts {
        let shown_health = health_of_all(world);
        let totals = health_of_teams(&shown_health, world);
        let mut ranking: Vec<usize> = (0..totals.len()).collect();
        ranking.sort_by_key(|&team| Reverse(totals[team]));
        Accounts { shown_health, ranking, bars_move_for: 0, next_death: None }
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

    pub fn are_open(&self, world: &World) -> bool {
        self.shown_health != health_of_all(world) || world.next_to_die().is_some()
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
    pub fn settle_next(&mut self, world: &mut World) -> Work {
        let health = health_of_all(world);
        let totals = health_of_teams(&health, world);
        if self.shown_health != health {
            let before = health_of_teams(&self.shown_health, world);
            self.bars_move_for = frames_of_moving_bars(&before, &totals);
            self.shown_health = health;
            if DAMAGE_BRINGS_MESSAGE {
                world.hold_for(FRAMES_OF_MESSAGE);
            }
            return Work::Damage;
        }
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
}

fn health_of_all(world: &World) -> Vec<i32> {
    world.characters().map(|character| character.health).collect()
}

/// What the characters of each team have together, by the number of the team.
fn health_of_teams(health: &[i32], world: &World) -> Vec<i32> {
    let teams = world.characters().map(|character| character.team + 1).max().unwrap_or(0);
    let mut totals = vec![0; teams];
    for (character, health) in world.characters().zip(health) {
        totals[character.team] += health;
    }
    totals
}
