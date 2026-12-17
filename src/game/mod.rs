//! Whose turn it is, and everything that goes on around the characters' movement: waiting for a player,
//! the clock, the retreat after a shot, settling, the choice of the next character, and the game's end.
//!
//! The [`World`] knows nothing of turns. A [`Game`] tells it in each frame what every character may do,
//! looks at what came of it, and decides what that means for the turn.
//!
//! Rules: specs/09-turn.md. What it leaves open is in `unrecorded.rs`. Objects that drop in between turns
//! and water that rises are not there yet: both belong before the next turn is set up.

mod accounts;
mod interlude;
mod order;
mod turn_rules;

use crate::bodies::Bodies;
use crate::character::{Character, State};
use crate::controls::{Controls, Orders, Selection, Situation, TurnStart, Weapon};
use crate::fixed::Fixed;
use crate::unrecorded::{ends_start_wait, was_last_shot, SELECTS_COUNT_IN_RETREAT};
use crate::world::{World, FRAMES_TO_SETTLE};
pub use accounts::TeamLoss;
use accounts::{Accounts, Work};
pub use interlude::{CharacterPast, Interlude, TeamPast};
use order::SideOrder;
pub use turn_rules::{Sequel, TurnRules, FRAMES_PER_SECOND};

/// How long the world takes to settle after the end of a turn in which nothing moves any more.
const FRAMES_AFTER_TURN: i32 = 100;
/// The same while somebody is waiting for its next turn.
const FRAMES_AFTER_TURN_IF_WAITING: i32 = 36;

/// What the team in play does in one frame. Looking around the map and opening the list of weapons are
/// not part of this.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TeamInput {
    pub controls: Controls,
    /// The weapon it takes in hand.
    pub selection: Option<Selection>,
    /// It skips the rest of its turn, which then ends in the next frame. For a team that gives up there is
    /// [`Game::surrender`].
    pub skips_turn: bool,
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

    /// Whether the player's weapons work.
    pub fn allows_weapons(self) -> bool {
        matches!(self, Phase::Running | Phase::DamagePause)
    }
}

/// Something that happens to a character from outside the turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stroke {
    pub health_gained: i32,
    /// The count of its idle frames starts again.
    pub idling_restarts: bool,
}

/// What came of one frame, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub game: Game,
    /// Everybody after the first half of the frame, when all had moved and nobody had acted.
    pub flown: Bodies,
    /// What every character was told, with what the turn did to it at the end of the frame.
    pub orders: Vec<Orders>,
}

/// A shot from the ground, from the key that began it until the character is free again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shot {
    weapon: Weapon,
    has_left: bool,
}

/// The use of a weapon that has just ended, and what comes after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Use {
    sequel: Sequel,
    from_rope: bool,
}

/// What the game remembers about a team from one turn to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Team {
    /// The character that played its last turn.
    last_player: Option<usize>,
    /// It has surrendered or left.
    is_out: bool,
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
    /// The state it began the game in, for as long as it has kept that and has not had its first turn.
    starting_state: Option<State>,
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
    /// The player has skipped the rest of its turn, which is a use that ends the turn in the next frame.
    is_skipping: bool,
    accounts: Accounts,
    order: SideOrder,
    /// By the number of the team.
    teams: Vec<Team>,
    /// By the number of the character.
    careers: Vec<Career>,
    /// What the gravity is when nobody changes it.
    full_gravity: Fixed,
    next_wind: Option<Fixed>,
    weapon_instead: Option<Selection>,
}

impl Game {
    /// A game before its first turn.
    pub fn new(world: World, rules: TurnRules) -> Game {
        let teams = world.characters().map(|character| character.team + 1).max().unwrap_or(0);
        let begin_career = |character: &Character| Career {
            starting_state: Some(character.state),
            ..Career::default()
        };
        let flow = Flow {
            order: SideOrder::at_start(teams, &rules),
            rules,
            phase: Phase::BetweenTurns,
            next_turn_is_due: false,
            player: None,
            team: 0,
            clock: 0,
            weapon: None,
            shot: None,
            is_skipping: false,
            accounts: Accounts::at_start(&world, teams),
            teams: vec![Team::default(); teams],
            careers: world.characters().map(begin_career).collect(),
            full_gravity: world.rules.gravity,
            next_wind: None,
            weapon_instead: None,
        };
        Game { world, flow }
    }

    /// The game one frame later.
    pub fn advance(self, input: &TeamInput) -> Game {
        self.play_frame(input, &[]).game
    }

    /// The same, for those who want to know more about the frame. `strokes` tells what else happens to the
    /// characters, by their numbers; whoever is not in it is left alone.
    pub fn play_frame(self, input: &TeamInput, strokes: &[Stroke]) -> Frame {
        let Game { world, mut flow } = self;
        let mut orders = flow.orders(&world, input);
        for (orders, stroke) in orders.iter_mut().zip(strokes) {
            orders.situation.health_gained = stroke.health_gained;
            orders.situation.idling_restarts = stroke.idling_restarts;
        }
        flow.note_input(&orders);
        let world = world.after_flight(&orders);
        let flown = world.bodies.clone();
        let mut world = world.after_steps(&orders);
        flow.decide(&mut world, input, &mut orders);
        Frame { game: Game { world: world.after_turn_events(&orders), flow }, flown, orders }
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

    /// Whether the weapon in hand is one that a character with nothing to do holds up.
    pub fn weapon_is_raised_when_idle(&self) -> bool {
        self.flow.weapon.is_some_and(|held| held.raised_when_idle)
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

    /// The wind from now on, for whoever knows that of every frame.
    pub fn set_wind(&mut self, wind: Fixed) {
        self.world.rules.wind = wind;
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

    /// Takes a team out of the game, because it gives up or leaves. It gets no more turns and counts for
    /// no side, and a turn of its own ends in the next frame. What becomes of its characters no spec says:
    /// they stay where they are.
    pub fn surrender(&mut self, team: usize) {
        self.flow.teams[team].is_out = true;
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
            && (ends_start_wait(&input.controls, input.selection.as_ref()) || input.skips_turn);
        if !self.phase.is_turn() && !starts {
            return orders;
        }
        // The weapon of the start comes before the key that starts the turn.
        let weapon = if starts { self.weapon_at_start(player) } else { self.weapon };
        orders[player] = Orders {
            controls: self.keys_that_count(&input.controls),
            situation: Situation {
                has_turn: self.phase.is_turn(),
                turn_starts: starts.then_some(TurnStart::ByKey),
                turn_paused: self.phase.is_paused(),
                weapon: weapon.map_or(Weapon::None, |selection| selection.weapon),
                weapon_raised_when_idle: weapon.is_some_and(|held| held.raised_when_idle),
                weapons_enabled: self.phase.allows_weapons(),
                selection: input.selection.filter(|_| starts || self.allows_selects()),
                ..orders[player].situation
            },
        };
        orders
    }

    /// Nobody plays in a pause, and during the use that skips the turn nothing else can be begun.
    fn keys_that_count(&self, controls: &Controls) -> Controls {
        if self.phase.is_paused() {
            Controls::NONE
        } else if self.is_skipping {
            Controls { fire: false, jumps: 0, back_jumps: 0, ..*controls }
        } else {
            *controls
        }
    }

    /// From the key that begins a use until its retreat, the weapon stays what it is.
    fn allows_selects(&self) -> bool {
        match self.phase {
            Phase::Running => self.shot.is_none() && !self.is_skipping,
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
        self.careers[player].starting_state = None;
        self.teams[self.team].marks = Marks::default();
    }

    /// Looks at what everybody did in this frame, and decides what it means for the turn. `orders` take up
    /// what that does to the characters at the end of the frame.
    ///
    /// The order is part of the rules: the clocks, what ends the turn, a use of a weapon, the end of the
    /// retreat, then what needs a still world, and last a turn that starts by itself.
    fn decide(&mut self, world: &mut World, input: &TeamInput, orders: &mut [Orders]) {
        self.keep_up_effects(world);
        self.accounts.watch(world);
        self.accounts.move_bars(world);
        self.follow_first_states(world);
        let used = self.finished_use(world);
        let has_skipped = self.is_skipping;
        self.is_skipping |= used.is_none() && self.begins_to_skip(world, input);
        self.run_clocks(world, used.is_some());
        if self.phase.is_turn() {
            if has_skipped || self.loses_turn(world, used.is_some()) {
                self.end_turn(world, orders);
            } else if let Some(used) = used {
                self.put_weapon_away(used, world);
            } else {
                self.finish_retreat(world, orders);
            }
        } else if matches!(self.phase, Phase::StartWait { .. }) && self.teams[self.team].is_out {
            self.phase = Phase::BetweenTurns;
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
            return Some(Use {
                sequel: self.rules.sequel_of(weapon),
                from_rope: is_on_rope(character),
            });
        }
        if character.state.is_using_weapon() {
            let shot = self.shot.get_or_insert(Shot { weapon, has_left: false });
            shot.has_left |= matches!(character.state, State::AfterShot | State::ShotDone);
        }
        if character.weapon_in_use {
            return None;
        }
        let Shot { weapon, has_left } = self.shot.take()?;
        (has_left && was_last_shot(weapon))
            .then(|| Use { sequel: self.rules.sequel_of(weapon), from_rope: false })
    }

    /// Skipping the turn is the use of a tool that does nothing else. It has to wait until another use is
    /// over.
    fn begins_to_skip(&self, world: &World, input: &TeamInput) -> bool {
        input.skips_turn && self.phase == Phase::Running && !self.is_busy(world)
    }

    /// Whoever is not any more as it began the game does not count as waiting for its first turn.
    fn follow_first_states(&mut self, world: &World) {
        for (career, character) in self.careers.iter_mut().zip(world.characters()) {
            career.starting_state = career.starting_state.filter(|state| *state == character.state);
        }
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

    /// Whether the player is using a weapon. The shot of a rope from the ground is a use as well, and so is
    /// skipping.
    fn is_busy(&self, world: &World) -> bool {
        self.is_skipping || self.player.is_some_and(|player| world.character(player).weapon_in_use)
    }

    /// Whether the turn ends in this frame, without a retreat and without a pause.
    fn loses_turn(&self, world: &World, use_is_over: bool) -> bool {
        let Some(player) = self.player else {
            return false;
        };
        if self.teams[self.team].is_out || !world.bodies.is_present(player) {
            return true;
        }
        if !self.rules.hurt_keeps_turn && self.has_lost_control(player, world) {
            return true;
        }
        let is_free = !use_is_over && !self.is_busy(world);
        self.phase == Phase::Running && is_free && self.clock == 0
    }

    /// Neither of the two is enough: a slide may hurt somebody who keeps its feet, and a hard landing makes
    /// somebody tumble whom it does not hurt yet.
    fn has_lost_control(&self, player: usize, world: &World) -> bool {
        use State::*;
        let state = world.character(player).state;
        self.accounts.has_open_damage(player, world)
            || matches!(state, Tumbling | Blown | Skimmed | Dying | Drowning)
    }

    fn end_turn(&mut self, world: &mut World, orders: &mut [Orders]) {
        if let Some(player) = self.player {
            orders[player].situation.turn_ends = true;
        }
        (self.weapon, self.shot, self.is_skipping) = (None, None, false);
        self.phase = Phase::BetweenTurns;

        world.settle_in(self.frames_after_turn(world));
    }

    fn frames_after_turn(&self, world: &World) -> i32 {
        if !self.waiting_for_first_turn(world).is_empty() {
            return FRAMES_TO_SETTLE;
        }
        let is_waiting = |&number: &usize| world.character(number).state == State::Waiting;
        if world.bodies.acting().iter().any(is_waiting) {
            FRAMES_AFTER_TURN_IF_WAITING
        } else {
            FRAMES_AFTER_TURN
        }
    }

    /// A use is over. If it ends the attack, the retreat begins, without waiting for what was shot.
    fn put_weapon_away(&mut self, used: Use, world: &mut World) {
        self.weapon = None;
        let Some(frames_left) = self.rules.retreat_frames(used.sequel, used.from_rope) else {
            return;
        };
        self.phase = Phase::Retreat { frames_left };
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
            Phase::DamagePause => self.go_on_in_pause(world),
            Phase::BetweenTurns => self.go_on_between_turns(world),
            _ => {}
        }
    }

    /// Once there is nothing left to deal with, the turn goes on.
    fn go_on_in_pause(&mut self, world: &mut World) {
        if self.accounts.settle_next(world, self.team) == Work::Nothing {
            self.phase = Phase::Running;
        }
    }

    /// Damage to somebody else interrupts the turn, but never a use or somebody on the rope.
    fn has_to_pause(&self, world: &World) -> bool {
        let is_on_rope = self.player.is_some_and(|player| is_on_rope(world.character(player)));
        self.accounts.are_open(world) && !self.is_busy(world) && !is_on_rope
    }

    /// The damage and the deaths come first, and then the next turn in two frames.
    fn go_on_between_turns(&mut self, world: &mut World) {
        if self.accounts.settle_next(world, self.team) != Work::Nothing {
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
        self.order.note_turn(self.rules.side_of(team), team);
        self.clock = self.rules.turn_time;
        self.accounts.forget_losses();
        self.next_turn_is_due = false;
        self.phase = Phase::StartWait { frames_left: self.rules.start_wait };
        // The wind does not change before anybody's first turn.
        if self.careers[player].starting_state.is_none() {
            world.rules.wind = self.next_wind.take().unwrap_or(world.rules.wind);
        }
    }

    /// The wait was over before any key came.
    fn start_turn_by_itself(&mut self, orders: &mut [Orders]) {
        if let Some(player) = self.player {
            self.begin_turn(player);
            let situation = &mut orders[player].situation;
            situation.turn_starts = Some(TurnStart::ByItself);
            situation.late_weapon = self.weapon_in_hand();
        }
    }
}

fn is_on_rope(character: &Character) -> bool {
    character.state == State::Rope
}

#[cfg(test)]
mod tests;
