//! Whose turn it is, and everything that goes on around the characters' movement: waiting for a player,
//! the clock, the retreat after a shot, settling, and the choice of the next character.
//!
//! The [`World`] knows nothing of turns. A [`Game`] tells it in each frame what every character may do,
//! looks at what came of it, and decides what that means for the turn.
//!
//! Rules: specs/09-turn.md. What it leaves open is in `unrecorded.rs`.

mod accounts;

use crate::character::State;
use crate::controls::{Controls, Orders, Selection, Situation, TurnStart, Weapon};
use crate::fixed::Fixed;
use crate::unrecorded::{
    ends_start_wait, holds_up_turn_end, leads_to_retreat, was_last_shot, SELECTS_COUNT_IN_RETREAT,
};
use crate::world::World;
use accounts::{Accounts, Work};

pub const FRAMES_PER_SECOND: i32 = 50;

/// The settings of the turn, in frames. No value is standard: every game brings its own. What becomes
/// of a rope at the end of a turn is in [`crate::RopeRules`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnRules {
    pub turn_time: i32,
    /// How long a character may still run away after using a weapon.
    pub retreat_time: i32,
    /// How long a turn waits for the first key of its player.
    pub start_wait: i32,
    /// The clock stands still during the use of a weapon. If not, it runs on, but the turn does not end
    /// before the use is over.
    pub use_freezes_clock: bool,
    /// A character that loses health loses the turn too.
    pub hurt_ends_turn: bool,
}

/// What the team in play does in one frame. Looking around the map and opening the list of weapons are
/// not part of this.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TeamInput {
    pub controls: Controls,
    /// The weapon it takes in hand.
    pub selection: Option<Selection>,
    /// It skips the rest of its turn, or gives up.
    pub ends_turn: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Nobody has the turn. The game waits for the world to be still, deals with what the latest turn
    /// left, and then picks the next character.
    BetweenTurns,
    /// The next character is picked, and its turn waits for a key.
    StartWait {
        frames_left: i32,
    },
    Running,
    /// Somebody else was hurt, and the game deals with that before the turn goes on.
    DamagePause,
    Retreat {
        frames_left: i32,
    },
    /// The retreat is over and the turn is paused, about to end.
    RetreatOver,
}

impl Phase {
    /// Whether the picked character has the turn.
    pub fn is_turn(self) -> bool {
        !matches!(self, Phase::BetweenTurns | Phase::StartWait { .. })
    }

    /// Whether the turn is paused. The player's keys do nothing then.
    pub fn is_paused(self) -> bool {
        matches!(self, Phase::DamagePause | Phase::RetreatOver)
    }
}

/// A shot from the ground, from the key that began it until the character is free again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shot {
    weapon: Weapon,
    has_left: bool,
}

/// What the game remembers about a team from one turn to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Team {
    /// The character that played its last turn.
    last_player: Option<usize>,
    /// The weapon it had in hand last.
    last_weapon: Option<Selection>,
    /// It has halved the gravity for its turn.
    halves_gravity: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    world: World,
    flow: Flow,
}

/// Everything about the game that is not in the world.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Flow {
    rules: TurnRules,
    phase: Phase,
    /// The character that has the turn, or is about to have it. Between turns, the latest one.
    player: Option<usize>,
    /// The team of the player.
    team: usize,
    /// Frames left of the turn.
    clock: i32,
    weapon: Option<Selection>,
    shot: Option<Shot>,
    /// What the player had left when last looked at.
    player_health: i32,
    accounts: Accounts,
    /// By the number of the team.
    teams: Vec<Team>,
    /// What the gravity is when nobody changes it.
    full_gravity: Fixed,
    next_wind: Option<Fixed>,
}

impl Game {
    /// A game before its first turn. The teams play in the order of their numbers.
    pub fn new(world: World, rules: TurnRules) -> Game {
        let teams = world.characters().map(|character| character.team + 1).max().unwrap_or(0);
        let flow = Flow {
            rules,
            phase: Phase::BetweenTurns,
            player: None,
            team: 0,
            clock: 0,
            weapon: None,
            shot: None,
            player_health: 0,
            accounts: Accounts::of(&world),
            teams: vec![Team::default(); teams],
            full_gravity: world.rules.gravity,
            next_wind: None,
        };
        Game { world, flow }
    }

    /// The game one frame later.
    pub fn advance(self, input: &TeamInput) -> Game {
        let Game { world, mut flow } = self;
        let mut orders = flow.orders(&world, input);
        flow.note_input(&orders);
        let mut world = world.after_flight(&orders).after_steps(&orders);
        flow.decide(&mut world, input, &mut orders);
        Game { world: world.after_turn_events(&orders), flow }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn phase(&self) -> Phase {
        self.flow.phase
    }

    /// The character that has the turn or waits for it to begin.
    pub fn player(&self) -> Option<usize> {
        self.flow.player.filter(|_| self.flow.phase != Phase::BetweenTurns)
    }

    /// Frames left of the turn.
    pub fn clock(&self) -> i32 {
        self.flow.clock
    }

    pub fn weapon(&self) -> Weapon {
        self.flow.weapon.map_or(Weapon::None, |selection| selection.weapon)
    }

    /// The health that the game shows for a character. It falls behind the true one until the game deals
    /// with the damage.
    pub fn shown_health(&self, number: usize) -> i32 {
        self.flow.accounts.shown_health(number)
    }

    /// The wind of the next turn. No spec says how it is drawn, so whoever runs the game brings it. Without
    /// it, the wind stays as it is.
    pub fn set_next_wind(&mut self, wind: Fixed) {
        self.flow.next_wind = Some(wind);
    }

    /// Halves the gravity for the rest of the turn, as some tools do. It stays so for a while after the
    /// turn.
    pub fn halve_gravity(&mut self) {
        if self.flow.phase.is_turn() {
            self.flow.teams[self.flow.team].halves_gravity = true;
        }
    }
}

impl Flow {
    /// What every character is told for the next frame.
    fn orders(&self, world: &World, input: &TeamInput) -> Vec<Orders> {
        let mut orders = vec![Orders::default(); world.characters().count()];
        if let Some(number) = self.accounts.next_death() {
            orders[number].situation.starts_dying = true;
        }
        let Some(player) = self.player.filter(|_| self.phase != Phase::BetweenTurns) else {
            return orders;
        };
        let starts = matches!(self.phase, Phase::StartWait { .. })
            && (ends_start_wait(&input.controls, input.selection.as_ref()) || input.ends_turn);
        if !self.phase.is_turn() && !starts {
            return orders;
        }
        let may_play = !self.phase.is_paused();
        orders[player] = Orders {
            controls: if may_play { input.controls } else { Controls::NONE },
            situation: Situation {
                has_turn: self.phase.is_turn(),
                turn_starts: starts.then_some(TurnStart::ByKey),
                turn_paused: self.phase.is_paused(),
                weapon: self.weapon.map_or(Weapon::None, |selection| selection.weapon),
                weapon_raised_when_idle: self.weapon.is_some_and(|held| held.raised_when_idle),
                weapons_enabled: matches!(self.phase, Phase::Running | Phase::DamagePause),
                selection: input.selection.filter(|_| starts || self.allows_selects()),
                ..orders[player].situation
            },
        };
        orders
    }

    /// From the key that begins a shot until its retreat, the weapon stays what it is.
    fn allows_selects(&self) -> bool {
        match self.phase {
            Phase::Running => self.shot.is_none(),
            Phase::Retreat { .. } => SELECTS_COUNT_IN_RETREAT,
            _ => false,
        }
    }

    /// Follows what the player's keys change before anybody acts.
    fn note_input(&mut self, orders: &[Orders]) {
        let Some(player) = self.player else {
            return;
        };
        let situation = &orders[player].situation;
        if situation.turn_starts.is_some() {
            self.phase = Phase::Running;
        }
        if situation.selection.is_some() {
            self.weapon = situation.selection;
            self.teams[self.team].last_weapon = self.weapon;
        }
    }

    /// Looks at what everybody did in this frame, and decides what it means for the turn. `orders` take up
    /// what that does to the characters at the end of the frame.
    ///
    /// The order is part of the rules: the clocks, what ends the turn, a use of a weapon, the end of the
    /// retreat, and then what needs a still world.
    fn decide(&mut self, world: &mut World, input: &TeamInput, orders: &mut [Orders]) {
        let used = self.finished_use(world);
        self.run_clocks(world, used.is_some());
        if self.phase.is_turn() {
            if self.loses_turn(world, input, used.is_some()) {
                self.end_turn(orders);
            } else if let Some(weapon) = used {
                self.put_weapon_away(weapon, world);
            } else {
                self.finish_retreat(world, orders);
            }
        } else if matches!(self.phase, Phase::StartWait { frames_left } if frames_left <= 0) {
            self.start_turn_by_itself(orders);
        }
        self.accounts.forget_next_death();
        if world.is_settled() {
            self.use_stillness(world, orders);
        }
        self.apply_effects(world);
    }

    /// The weapon whose use is over in this frame, if it is one that counts.
    fn finished_use(&mut self, world: &World) -> Option<Weapon> {
        let player = self.player.filter(|_| self.phase == Phase::Running)?;
        let weapon = self.weapon.map_or(Weapon::None, |selection| selection.weapon);
        if world.used_at_once.contains(&player) {
            return Some(weapon);
        }
        let character = world.character(player);
        if character.state.is_shooting() && character.state != State::RopeShot {
            let shot = self.shot.get_or_insert(Shot { weapon, has_left: false });
            shot.has_left |= matches!(character.state, State::AfterShot | State::ShotDone);
        }
        if character.weapon_in_use {
            return None;
        }
        let shot = self.shot.take()?;
        (shot.has_left && was_last_shot(shot.weapon)).then_some(shot.weapon)
    }

    fn run_clocks(&mut self, world: &World, use_is_over: bool) {
        match &mut self.phase {
            Phase::StartWait { frames_left } | Phase::Retreat { frames_left } => *frames_left -= 1,
            Phase::Running => {
                let stands_still = self.rules.use_freezes_clock && self.is_busy(world);
                if !use_is_over && !stands_still {
                    self.clock = (self.clock - 1).max(0);
                }
            }
            _ => {}
        }
    }

    /// Whether the player is using a weapon. The shot of a rope from the ground is a use as well.
    fn is_busy(&self, world: &World) -> bool {
        self.player.is_some_and(|player| world.character(player).weapon_in_use)
    }

    fn loses_turn(&mut self, world: &World, input: &TeamInput, use_is_over: bool) -> bool {
        let Some(player) = self.player else {
            return false;
        };
        let character = world.character(player);
        let is_lost = matches!(character.state, State::Dying | State::Drowning)
            || !world.bodies.is_present(player);
        let is_hurt = character.health < self.player_health;
        self.player_health = character.health;
        if is_lost || is_hurt && self.rules.hurt_ends_turn {
            return true;
        }
        let is_free = !use_is_over && !self.is_busy(world);
        self.phase == Phase::Running && is_free && (self.clock == 0 || input.ends_turn)
    }

    fn end_turn(&mut self, orders: &mut [Orders]) {
        if let Some(player) = self.player {
            orders[player].situation.turn_ends = true;
        }
        self.teams[self.team].halves_gravity = false;
        (self.weapon, self.shot) = (None, None);
        self.phase = Phase::BetweenTurns;
    }

    /// A use is over. If it ends the attack, the retreat begins, without waiting for what was shot.
    fn put_weapon_away(&mut self, weapon: Weapon, world: &mut World) {
        self.weapon = None;
        if !leads_to_retreat(weapon) {
            return;
        }
        self.phase = Phase::Retreat { frames_left: self.rules.retreat_time };
        if let Some(player) = self.player {
            let character = world.character_mut(player);
            if character.state == State::Aiming {
                character.stand();
            }
        }
    }

    /// The end of a retreat takes two frames: first the turn is paused, and then it ends.
    fn finish_retreat(&mut self, world: &World, orders: &mut [Orders]) {
        match self.phase {
            Phase::Retreat { frames_left } if frames_left <= 0 => {
                self.phase = Phase::RetreatOver;
                self.order_pause(orders);
            }
            Phase::RetreatOver => {
                let mut team_mates =
                    world.characters().filter(|character| character.team == self.team);
                if !team_mates.any(|character| holds_up_turn_end(character.weapon_in_use)) {
                    self.end_turn(orders);
                }
            }
            _ => {}
        }
    }

    fn order_pause(&self, orders: &mut [Orders]) {
        if let Some(player) = self.player {
            orders[player].situation.turn_pauses = true;
        }
    }

    /// Nothing has happened for a while: time to deal with the damage, one thing in each still frame.
    fn use_stillness(&mut self, world: &mut World, orders: &mut [Orders]) {
        match self.phase {
            Phase::Running if self.has_to_pause(world) => {
                self.phase = Phase::DamagePause;
                self.order_pause(orders);
            }
            Phase::DamagePause => {
                if self.accounts.settle_next(world) == Work::Nothing {
                    self.phase = Phase::Running;
                }
            }
            Phase::BetweenTurns => match self.accounts.settle_next(world) {
                Work::Damage => {}
                // What the last turn did to the gravity ends with the first death after it.
                Work::Death => world.rules.gravity = self.full_gravity,
                Work::Nothing => self.set_up_next_turn(world),
            },
            _ => {}
        }
    }

    /// Damage to somebody else interrupts the turn, but never a use or somebody on the rope.
    fn has_to_pause(&self, world: &World) -> bool {
        let is_on_rope =
            self.player.is_some_and(|player| world.character(player).state == State::Rope);
        self.accounts.are_open(world) && !self.is_busy(world) && !is_on_rope
    }

    fn set_up_next_turn(&mut self, world: &mut World) {
        let Some(player) = self.next_player(world) else {
            return;
        };
        let team = world.character(player).team;
        (self.player, self.team) = (Some(player), team);
        self.teams[team].last_player = Some(player);
        self.player_health = world.character(player).health;
        self.clock = self.rules.turn_time;
        self.phase = Phase::StartWait { frames_left: self.rules.start_wait };
        if let Some(wind) = self.next_wind.take() {
            world.rules.wind = wind;
        }
    }

    /// The teams take turns, and so do the characters of each team. Whoever is gone is passed over. `None`
    /// if nobody is left at all.
    fn next_player(&self, world: &World) -> Option<usize> {
        let first = if self.player.is_some() { self.team + 1 } else { 0 };
        let teams = (0..self.teams.len()).map(|offset| (first + offset) % self.teams.len());
        teams.filter_map(|team| self.next_of_team(team, world)).next()
    }

    fn next_of_team(&self, team: usize, world: &World) -> Option<usize> {
        let can_play = |&number: &usize| {
            let character = world.character(number);
            character.team == team && character.health > 0 && world.bodies.is_present(number)
        };
        let living = || (0..world.characters().count()).filter(can_play);
        let last = self.teams[team].last_player;
        let after_last = living().find(|&number| last.is_none_or(|last| number > last));
        after_last.or_else(|| living().next())
    }

    /// The wait was over before any key came. The team gets the weapon of its last turn back.
    fn start_turn_by_itself(&mut self, orders: &mut [Orders]) {
        if let Some(player) = self.player {
            orders[player].situation.turn_starts = Some(TurnStart::ByItself);
        }
        self.weapon = self.teams[self.team].last_weapon;
        self.phase = Phase::Running;
    }

    /// Whoever has the turn decides on the gravity, in every frame anew. After the turn it stays as it is.
    fn apply_effects(&self, world: &mut World) {
        if self.phase.is_turn() {
            let is_halved = self.teams[self.team].halves_gravity;
            let share = if is_halved { 2 } else { 1 };
            world.rules.gravity = self.full_gravity.fraction_of(1, share);
        }
    }
}

#[cfg(test)]
mod tests;
