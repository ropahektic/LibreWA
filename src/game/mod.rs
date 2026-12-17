//! Whose turn it is, and everything that goes on around the characters' movement: waiting for a player,
//! the clock, the retreat after a shot, settling, the choice of the next character, and the game's end.
//!
//! The [`World`] knows nothing of turns. A [`Game`] tells it in each frame what every character may do,
//! looks at what came of it, and decides what that means for the turn.
//!
//! Rules: specs/09-turn.md. What it leaves open is in `unrecorded.rs`. Objects that drop in between turns
//! and water that rises are not there yet: both belong before the next turn is set up.

mod accounts;
mod turn_rules;

use crate::character::State;
use crate::controls::{Controls, Orders, Selection, Situation, TurnStart, Weapon};
use crate::fixed::Fixed;
use crate::unrecorded::{
    ends_start_wait, frames_after_turn, was_last_shot, SELECTS_COUNT_IN_RETREAT,
    USE_WITHOUT_RETREAT_PAUSES,
};
use crate::world::World;
use accounts::{Accounts, Work};
pub use turn_rules::{Sequel, TurnRules, FRAMES_PER_SECOND};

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
    /// No turn will come any more.
    GameOver,
}

impl Phase {
    /// Whether the picked character has the turn.
    pub fn is_turn(self) -> bool {
        !matches!(self, Phase::BetweenTurns | Phase::StartWait { .. } | Phase::GameOver)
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

/// The use of a weapon that has just ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Use {
    weapon: Weapon,
    from_rope: bool,
}

/// What the game remembers about a team from one turn to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Team {
    /// The character that played its last turn.
    last_player: Option<usize>,
    /// What it has done to the world for its latest turn.
    marks: Marks,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Marks {
    halved_gravity: bool,
    doubled_damage: bool,
}

/// What the game remembers about a character.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Career {
    /// The weapon it chose last.
    last_weapon: Option<Selection>,
    has_played: bool,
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
    /// Between turns: everything is dealt with, and the next turn may be set up.
    next_turn_is_due: bool,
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
    /// By the number of the character.
    careers: Vec<Career>,
    /// What the gravity is when nobody changes it.
    full_gravity: Fixed,
    next_wind: Option<Fixed>,
    weapon_instead: Option<Selection>,
    is_called_off: bool,
}

impl Game {
    /// A game before its first turn. The teams play in the order of their numbers.
    pub fn new(world: World, rules: TurnRules) -> Game {
        let teams = world.characters().map(|character| character.team + 1).max().unwrap_or(0);
        let flow = Flow {
            rules,
            phase: Phase::BetweenTurns,
            next_turn_is_due: false,
            player: None,
            team: 0,
            clock: 0,
            weapon: None,
            shot: None,
            player_health: 0,
            accounts: Accounts::of(&world),
            teams: vec![Team::default(); teams],
            careers: vec![Career::default(); world.characters().count()],
            full_gravity: world.rules.gravity,
            next_wind: None,
            weapon_instead: None,
            is_called_off: false,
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
        self.flow.active_player()
    }

    /// Frames left of the turn.
    pub fn clock(&self) -> i32 {
        self.flow.clock
    }

    pub fn weapon(&self) -> Weapon {
        self.flow.weapon_in_hand()
    }

    /// The health that the game shows for a character. It falls behind the true one until the game deals
    /// with the damage.
    pub fn shown_health(&self, number: usize) -> i32 {
        self.flow.accounts.shown_health(number)
    }

    /// The teams that still have somebody alive. Once the game is over they are the winners, and none
    /// means a draw.
    pub fn teams_left(&self) -> Vec<usize> {
        let living = |&team: &usize| self.flow.next_of_team(team, &self.world).is_some();
        (0..self.flow.teams.len()).filter(living).collect()
    }

    /// The wind of the next turn. No spec says how it is drawn, so whoever runs the game brings it. Without
    /// it, the wind stays as it is.
    pub fn set_next_wind(&mut self, wind: Fixed) {
        self.flow.next_wind = Some(wind);
    }

    /// What the next player gets when its turn starts, as its team has no more of the weapon it chose last.
    /// No spec says what a team has or how the game picks, so whoever runs the game does both.
    pub fn set_weapon_instead(&mut self, weapon: Selection) {
        self.flow.weapon_instead = Some(weapon);
    }

    /// Halves the gravity for the rest of the turn, as some tools do. It stays so for a while after the
    /// turn.
    pub fn halve_gravity(&mut self) {
        if let Some(marks) = self.flow.marks_of_turn() {
            marks.halved_gravity = true;
        }
    }

    /// Doubles all damage in the same way.
    pub fn double_damage(&mut self) {
        if let Some(marks) = self.flow.marks_of_turn() {
            marks.doubled_damage = true;
        }
    }

    /// Ends the game although more than one side is left, as when somebody surrenders.
    pub fn call_off(&mut self) {
        self.flow.is_called_off = true;
    }
}

impl Flow {
    fn active_player(&self) -> Option<usize> {
        let is_active = self.phase.is_turn() || matches!(self.phase, Phase::StartWait { .. });
        self.player.filter(|_| is_active)
    }

    fn weapon_in_hand(&self) -> Weapon {
        self.weapon.map_or(Weapon::None, |selection| selection.weapon)
    }

    fn marks_of_turn(&mut self) -> Option<&mut Marks> {
        self.phase.is_turn().then(|| &mut self.teams[self.team].marks)
    }

    /// What every character is told for the next frame.
    fn orders(&self, world: &World, input: &TeamInput) -> Vec<Orders> {
        let mut orders = vec![Orders::default(); world.characters().count()];
        if let Some(number) = self.accounts.next_death() {
            orders[number].situation.starts_dying = true;
        }
        let Some(player) = self.active_player() else {
            return orders;
        };
        let starts = matches!(self.phase, Phase::StartWait { .. })
            && (ends_start_wait(&input.controls, input.selection.as_ref()) || input.ends_turn);
        if !self.phase.is_turn() && !starts {
            return orders;
        }
        // The weapon of the start comes before the key that starts the turn.
        let weapon = if starts { self.weapon_at_start(player) } else { self.weapon };
        let may_play = !self.phase.is_paused();
        orders[player] = Orders {
            controls: if may_play { input.controls } else { Controls::NONE },
            situation: Situation {
                has_turn: self.phase.is_turn(),
                turn_starts: starts.then_some(TurnStart::ByKey),
                turn_paused: self.phase.is_paused(),
                weapon: weapon.map_or(Weapon::None, |selection| selection.weapon),
                weapon_raised_when_idle: weapon.is_some_and(|held| held.raised_when_idle),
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

    /// The weapon that a character finds in hand when its turn starts. The game selects it, not the player:
    /// so nobody raises it for that.
    fn weapon_at_start(&self, player: usize) -> Option<Selection> {
        self.weapon_instead.or(self.careers[player].last_weapon)
    }

    /// Follows what the player's keys change before anybody acts.
    fn note_input(&mut self, orders: &[Orders]) {
        let Some(player) = self.player else {
            return;
        };
        let situation = &orders[player].situation;
        if situation.turn_starts.is_some() {
            self.begin_turn(player);
        }
        if situation.selection.is_some() {
            self.weapon = situation.selection;
            self.careers[player].last_weapon = self.weapon;
        }
    }

    fn begin_turn(&mut self, player: usize) {
        self.phase = Phase::Running;
        self.weapon = self.weapon_at_start(player);
        self.weapon_instead = None;
        self.careers[player].has_played = true;
        self.teams[self.team].marks = Marks::default();
    }

    /// Looks at what everybody did in this frame, and decides what it means for the turn. `orders` take up
    /// what that does to the characters at the end of the frame.
    ///
    /// The order is part of the rules: the clocks, what ends the turn, a use of a weapon, the end of the
    /// retreat, then what needs a still world, and last a turn that starts by itself.
    fn decide(&mut self, world: &mut World, input: &TeamInput, orders: &mut [Orders]) {
        self.keep_up_effects(world);
        let used = self.finished_use(world);
        self.run_clocks(world, used.is_some());
        if self.phase.is_turn() {
            if self.loses_turn(world, input, used.is_some()) {
                self.end_turn(world, orders);
            } else if let Some(used) = used {
                self.put_weapon_away(used, world, orders);
            } else {
                self.finish_retreat(world, orders);
            }
        }
        self.accounts.forget_next_death();
        if world.is_settled() {
            self.use_stillness(world, orders);
        }
        if matches!(self.phase, Phase::StartWait { frames_left } if frames_left <= 0) {
            self.start_turn_by_itself(orders);
        }
    }

    /// Whoever has the turn decides on the gravity and the damage, in every frame anew. After the turn both
    /// stay as they are, until somebody begins to die.
    fn keep_up_effects(&self, world: &mut World) {
        let marks = if self.phase.is_turn() {
            self.teams[self.team].marks
        } else if self.phase == Phase::BetweenTurns && self.accounts.next_death().is_some() {
            Marks::default()
        } else {
            return;
        };
        let share = if marks.halved_gravity { 2 } else { 1 };
        world.rules.gravity = self.full_gravity.fraction_of(1, share);
        world.rules.damage_factor = if marks.doubled_damage { 2 } else { 1 };
    }

    /// The use that is over in this frame, if it is one that counts.
    fn finished_use(&mut self, world: &World) -> Option<Use> {
        let player = self.player.filter(|_| self.phase == Phase::Running)?;
        let weapon = self.weapon_in_hand();
        let character = world.character(player);
        if world.used_at_once.contains(&player) {
            return Some(Use { weapon, from_rope: character.state == State::Rope });
        }
        if character.state.is_shooting() && character.state != State::RopeShot {
            let shot = self.shot.get_or_insert(Shot { weapon, has_left: false });
            shot.has_left |= matches!(character.state, State::AfterShot | State::ShotDone);
        }
        if character.weapon_in_use {
            return None;
        }
        let Shot { weapon, has_left } = self.shot.take()?;
        (has_left && was_last_shot(weapon)).then_some(Use { weapon, from_rope: false })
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
        if is_lost || is_hurt && !self.rules.hurt_keeps_turn {
            return true;
        }
        let is_free = !use_is_over && !self.is_busy(world);
        self.phase == Phase::Running && is_free && (self.clock == 0 || input.ends_turn)
    }

    fn end_turn(&mut self, world: &mut World, orders: &mut [Orders]) {
        if let Some(player) = self.player {
            orders[player].situation.turn_ends = true;
        }
        (self.weapon, self.shot) = (None, None);
        self.phase = Phase::BetweenTurns;

        let in_world = world.bodies.acting();
        let somebody_never_played = in_world.iter().any(|&number| !self.careers[number].has_played);
        let somebody_stands_after_turn = in_world
            .iter()
            .any(|&number| world.character(number).state == State::StandingAfterTurn);
        world.settle_in(frames_after_turn(somebody_never_played, somebody_stands_after_turn));
    }

    /// A use is over. If it ends the attack, the retreat begins, without waiting for what was shot.
    fn put_weapon_away(&mut self, used: Use, world: &mut World, orders: &mut [Orders]) {
        self.weapon = None;
        match self.rules.sequel_of(used.weapon) {
            Sequel::TurnGoesOn => return,
            Sequel::TurnEnds => {
                self.phase = Phase::RetreatOver;
                if USE_WITHOUT_RETREAT_PAUSES {
                    self.order_pause(orders);
                }
            }
            Sequel::Retreat { at_least } => {
                let frames_left = self.rules.retreat_frames(at_least, used.from_rope);
                self.phase = Phase::Retreat { frames_left };
            }
        }
        if let Some(player) = self.player {
            let character = world.character_mut(player);
            if character.state == State::Aiming {
                character.stand();
            }
        }
    }

    /// The end of a retreat takes two frames: first the turn is paused, and then it ends. What was fired
    /// holds that up while it flies, but nobody's movement does.
    fn finish_retreat(&mut self, world: &mut World, orders: &mut [Orders]) {
        match self.phase {
            Phase::Retreat { frames_left } if frames_left <= 0 => {
                self.phase = Phase::RetreatOver;
                self.order_pause(orders);
            }
            Phase::RetreatOver if world.projectiles().next().is_none() => {
                self.end_turn(world, orders);
            }
            _ => {}
        }
    }

    fn order_pause(&self, orders: &mut [Orders]) {
        if let Some(player) = self.player {
            orders[player].situation.turn_pauses = true;
        }
    }

    /// Nothing has happened for a while: time to see whether the game is over, and to deal with the damage,
    /// one thing in each still frame.
    fn use_stillness(&mut self, world: &mut World, orders: &mut [Orders]) {
        if self.phase == Phase::GameOver {
            return;
        }
        if self.is_decided(world) {
            if self.phase.is_turn() {
                return self.end_turn(world, orders);
            }
            self.phase = Phase::BetweenTurns;
        }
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
            Phase::BetweenTurns => self.go_on_between_turns(world),
            _ => {}
        }
    }

    /// Fewer than two sides have anybody left, or the game was called off.
    fn is_decided(&self, world: &World) -> bool {
        let living = |&team: &usize| self.next_of_team(team, world).is_some();
        let mut sides = (0..self.teams.len()).filter(living).map(|team| self.rules.side_of(team));
        let first = sides.next();
        self.is_called_off || sides.all(|side| Some(side) == first)
    }

    /// Damage to somebody else interrupts the turn, but never a use or somebody on the rope.
    fn has_to_pause(&self, world: &World) -> bool {
        let is_on_rope =
            self.player.is_some_and(|player| world.character(player).state == State::Rope);
        self.accounts.are_open(world) && !self.is_busy(world) && !is_on_rope
    }

    /// The damage and the deaths come first, and then the next turn in two frames.
    fn go_on_between_turns(&mut self, world: &mut World) {
        if self.accounts.settle_next(world) != Work::Nothing {
            return;
        }
        if self.is_decided(world) {
            self.phase = Phase::GameOver;
        } else if !self.next_turn_is_due {
            self.next_turn_is_due = true;
            // Halved gravity stays even now.
            world.rules.damage_factor = 1;
        } else {
            self.set_up_next_turn(world);
        }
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
        self.next_turn_is_due = false;
        self.phase = Phase::StartWait { frames_left: self.rules.start_wait };
        // The wind does not change before anybody's first turn.
        if self.careers[player].has_played {
            world.rules.wind = self.next_wind.take().unwrap_or(world.rules.wind);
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

    /// The wait was over before any key came.
    fn start_turn_by_itself(&mut self, orders: &mut [Orders]) {
        if let Some(player) = self.player {
            orders[player].situation.turn_starts = Some(TurnStart::ByItself);
            self.begin_turn(player);
        }
    }
}

#[cfg(test)]
mod tests;
