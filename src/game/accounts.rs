//! What a turn leaves to deal with once the world is still: damage that is not shown yet, the order of the
//! teams by health, and characters without health that have yet to die.
//!
//! Rules: specs/09-turn.md, part 4; who dies first in 08.

use super::bars::Bars;
use super::lines::Lines;
use super::panel::HealthPanel;
use super::{Interlude, TurnRules};
use crate::character::State;
use crate::fixed::Fixed;
use crate::unrecorded::{is_first_display, ACTIVE_FRAMES_AFTER_DISPLAY};
use crate::world::{Loss, World};

/// For so long everybody can read what the damage was. Nothing shortens it.
pub(super) const FRAMES_OF_MESSAGE: i32 = 100;

/// What was dealt with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    /// Nothing yet, as the panel has to come into view first.
    PanelComes,
    Damage,
    Swap,
    Death,
    /// The game still tells of somebody who has died.
    Line,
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
    pub panel: HealthPanel,
    /// By the number of the character. It is more than the true health by the damage not shown yet.
    shown_health: Vec<i32>,
    /// What the panel shows of each one's health, by the number of the character. It follows
    /// `shown_health` a tenth of the way at a time.
    displayed: Vec<Fixed>,
    /// The true health when last looked at.
    seen_health: Vec<i32>,
    /// The largest single loss of health since the latest turn began.
    worst_loss: Option<TeamLoss>,
    /// The damage to be shown comes from a sickness, about which the game says nothing.
    is_sickness: bool,
    /// Damage has been shown before in this game.
    has_displayed: bool,
    /// The most that any team has had so far, with the damage that was not shown yet.
    largest_total: i32,
    /// How many there are.
    teams: usize,
    bars: Bars,
    /// Who was there when last looked at, by number.
    were_there: Vec<bool>,
    lines: Lines,
    /// For so many frames the world stays active after damage was shown.
    active_for: i32,
    /// The character that begins to die in the next frame.
    next_death: Option<usize>,
}

impl Accounts {
    /// At the start of a game with so many teams.
    pub fn at_start(world: &World, teams: usize, rules: &TurnRules) -> Accounts {
        let health = health_of_all(world);
        let totals = health_of_teams(teams, &health, world);
        let nobody_is_out = vec![false; teams];
        Accounts {
            panel: HealthPanel::default(),
            displayed: health.iter().map(|&points| Fixed::from_pixels(points)).collect(),
            shown_health: health.clone(),
            seen_health: health,
            worst_loss: None,
            is_sickness: false,
            has_displayed: false,
            largest_total: largest_of(&totals),
            bars: Bars::in_order(&counts_of_teams(&totals, &nobody_is_out), rules),
            were_there: presence_of_all(world),
            lines: Lines::default(),
            teams,
            active_for: 0,
            next_death: None,
        }
    }

    /// In a game that is taken up between two turns.
    pub fn taken_up(world: &World, interlude: &Interlude, rules: &TurnRules) -> Accounts {
        let health = health_of_all(world);
        let open_damage = interlude.characters.iter().map(|character| character.open_damage);
        let places: Vec<_> = interlude.teams.iter().map(|team| team.bar_place).collect();
        let shown_health: Vec<i32> =
            health.iter().zip(open_damage).map(|(now, open)| now + open).collect();
        let displayed = interlude
            .characters
            .iter()
            .zip(&shown_health)
            .map(|(past, &points)| past.displayed_health.unwrap_or(Fixed::from_pixels(points)));
        Accounts {
            panel: HealthPanel::midway(),
            displayed: displayed.collect(),
            shown_health,
            seen_health: health,
            worst_loss: interlude.worst_loss,
            is_sickness: false,
            has_displayed: interlude.has_displayed,
            largest_total: interlude.largest_total,
            bars: Bars::at_places(&places, rules),
            were_there: presence_of_all(world),
            lines: Lines::default(),
            teams: interlude.teams.len(),
            active_for: 0,
            next_death: None,
        }
    }

    fn totals(&self, health: &[i32], world: &World) -> Vec<i32> {
        health_of_teams(self.teams, health, world)
    }

    pub fn shown_health(&self, number: usize) -> i32 {
        self.shown_health[number]
    }

    pub fn displayed_health(&self, number: usize) -> Fixed {
        self.displayed[number]
    }

    pub fn bars(&self) -> &[Vec<usize>] {
        self.bars.sides()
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
        for (displayed, &points) in self.displayed.iter_mut().zip(&self.shown_health) {
            *displayed = moved_toward(*displayed, Fixed::from_pixels(points));
        }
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
        let are_there = presence_of_all(world);
        for (before, now) in self.were_there.iter().zip(&are_there) {
            if *before && !now {
                self.lines.add();
            }
        }
        self.were_there = are_there;
        let totals = self.totals(&self.shown_health, world);
        self.largest_total = self.largest_total.max(largest_of(&totals));
    }

    /// Whether anybody has lost health since the latest turn began.
    pub fn has_losses(&self) -> bool {
        self.worst_loss.is_some()
    }

    /// A new turn begins. What was lost in the one before does not count any more, and everybody can see
    /// the panel.
    pub fn begin_turn(&mut self) {
        self.worst_loss = None;
        self.panel = HealthPanel::default();
    }

    /// A sickness has just taken its dose.
    pub fn note_sickness(&mut self) {
        self.is_sickness = true;
    }

    /// The world is active while a bar moves toward its new total. Two bars that swap places do not
    /// keep it active.
    pub fn move_bars(&mut self, world: &mut World) {
        if self.active_for > 0 {
            self.active_for -= 1;
            world.stir();
        }
        self.bars.move_on();
    }

    /// Takes one step: all damage at once, then one swap after the other, then one death after the other, and
    /// then what the game has to tell about the dead.
    /// The damage and the deaths keep the world busy, and a swap is waited for, so that the next step comes
    /// when they are over (question 144).
    pub fn settle_next(&mut self, world: &mut World, team_in_play: usize, is_out: &[bool]) -> Work {
        if self.bars.are_swapping() {
            return Work::Swap;
        }
        if self.any_open_damage(world) {
            if !self.panel.is_ready() {
                return Work::PanelComes;
            }
            self.show_damage(world, team_in_play);
            return Work::Damage;
        }
        let totals = self.totals(&self.shown_health, world);
        if self.bars.swap_next(&counts_of_teams(&totals, is_out)) {
            return Work::Swap;
        }
        self.next_death = world.next_to_die();
        if self.next_death.is_some() {
            Work::Death
        } else if self.lines.show() {
            Work::Line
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
        let bars_move_for = frames_of_moving_bars(&before, &after, self.largest_total);
        self.active_for = bars_move_for.max(ACTIVE_FRAMES_AFTER_DISPLAY);
        self.shown_health = health;
        (self.has_displayed, self.is_sickness) = (true, false);
    }

    /// Whether the game says something about the damage. Mostly it does, but not about a team that the
    /// damage has wiped out, and never about a sickness.
    fn damage_brings_message(&self, world: &World, team_in_play: usize) -> bool {
        if self.is_sickness {
            return false;
        }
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
            || is_first_display(self.has_displayed)
            || hurt.iter().any(|character| character.state == State::Drowning)
            || team_hurt_most.is_some_and(has_health)
    }
}

/// One frame of the shown health on its way to the goal: a tenth of the way, nearly, and the last bit
/// of less than a point at once (09, part 4, question 130).
fn moved_toward(displayed: Fixed, goal: Fixed) -> Fixed {
    let part = |value: Fixed, share: i64| (i64::from(value.units()) * share).div_euclid(65536);
    let moved = part(goal, 6553) + part(displayed, 58982);
    if (moved - i64::from(goal.units())).abs() < 65536 {
        goal
    } else {
        Fixed::from_units(moved as i32)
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

fn presence_of_all(world: &World) -> Vec<bool> {
    (0..world.characters().count()).map(|number| world.bodies.is_present(number)).collect()
}

fn health_of_all(world: &World) -> Vec<i32> {
    world.characters().map(|character| character.health).collect()
}

/// What counts for the order of the bars, from the health of every team. A team without any, or one that
/// is out of the game, counts for nothing.
fn counts_of_teams(totals: &[i32], is_out: &[bool]) -> Vec<i32> {
    let count = |(&total, &is_out): (&i32, &bool)| if total > 0 && !is_out { total + 1 } else { 0 };
    totals.iter().zip(is_out).map(count).collect()
}

/// What the characters of each team have together, by the number of the team.
fn health_of_teams(teams: usize, health: &[i32], world: &World) -> Vec<i32> {
    let mut totals = vec![0; teams];
    for (character, health) in world.characters().zip(health) {
        totals[character.team] += health;
    }
    totals
}
