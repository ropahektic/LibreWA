//! Written from specs/09-turn.md. Where a count of frames is expected, it is worked out from there.

use super::*;
use crate::aim::GroundAim;
use crate::angle::Angle;
use crate::character::{Character, Facing};
use crate::land::tests::{flat_floor, land_where};
use crate::land::Land;
use crate::other_weapon::{AimStep, OtherWeapon};
use crate::rules::{Rules, TurnEndHold};
use crate::vector::Vector;

mod effects;
mod endings;
mod game_end;
mod interlude;
mod order;
mod settling;
mod start;
mod tools;
mod uses;

const NOTHING: TeamInput =
    TeamInput { controls: Controls::NONE, selection: None, skips_turn: false, picks_next: false };
const SKIP: TeamInput = TeamInput { skips_turn: true, ..NOTHING };
const FIRE: Controls = Controls { fire: true, ..Controls::NONE };
const JUMP: Controls = Controls { jumps: 1, ..Controls::NONE };
const RIGHT: Controls = Controls { right: true, ..Controls::NONE };

/// Short times of different lengths, so that no test can mistake one for another.
const RULES: TurnRules = TurnRules {
    turn_time: 400,
    retreat_time: 150,
    rope_retreat_time: 200,
    start_wait: 250,
    use_freezes_clock: true,
    hurt_keeps_turn: false,
    sequels: Vec::new(),
    sides: Vec::new(),
};

/// Fires in the second frame after the key, and flies nowhere.
const QUICK_WEAPON: OtherWeapon = OtherWeapon {
    number: 0,
    lowest_aim: GroundAim::STRAIGHT_DOWN,
    highest_aim: GroundAim::STRAIGHT_UP,
    aim_step: AimStep::Still,
    is_charged: false,
    power: Fixed::from_units(3276),
    rows_after_shot: 3,
    works_in_jump: true,
    is_aimed_in_use: true,
    select_clamps: false,
};

fn keys(controls: Controls) -> TeamInput {
    TeamInput { controls, ..NOTHING }
}

fn select(weapon: Weapon) -> TeamInput {
    let selection = Selection { weapon, raised_when_idle: true, aim: None };
    TeamInput { selection: Some(selection), ..NOTHING }
}

/// Characters of these teams in a row on level ground, too far apart to meet.
fn world_of(teams: &[usize], land: Land) -> World {
    let character = |(number, &team): (usize, &usize)| {
        let place = Vector::ZERO.offset_pixels(100 + 150 * number as i32, 170);
        Character { team, ..Character::standing_at(place, Facing::Right) }
    };
    World::new(Rules::default(), land, teams.iter().enumerate().map(character).collect())
}

fn game_with(teams: &[usize], rules: TurnRules) -> Game {
    Game::new(world_of(teams, flat_floor()), rules)
}

/// The game in the running turn of character 0, begun by a key that does nothing else.
fn in_turn_with(teams: &[usize], rules: TurnRules) -> Game {
    start_turn(game_with(teams, rules))
}

fn in_turn(teams: &[usize]) -> Game {
    in_turn_with(teams, RULES)
}

fn start_turn(game: Game) -> Game {
    let waiting = until(game, |game| matches!(game.phase(), Phase::StartWait { .. }));
    let begun = waiting.advance(&keys(Controls { face_right: true, ..Controls::NONE }));
    assert_eq!(begun.phase(), Phase::Running);
    begun
}

fn play(game: Game, input: TeamInput, frames: usize) -> Game {
    (0..frames).fold(game, |game, _| game.advance(&input))
}

/// The game in the frame in which the clock of the turn runs out.
fn out_of_time(mut game: Game) -> Game {
    game.flow.clock = 1;
    let ended = game.advance(&NOTHING);
    assert!(is_between_turns(&ended));
    ended
}

/// Plays on without any keys until something holds.
fn until(game: Game, holds: impl Fn(&Game) -> bool) -> Game {
    frames_until(game, holds).1
}

fn frames_until(mut game: Game, holds: impl Fn(&Game) -> bool) -> (usize, Game) {
    for frames in 0..3000 {
        if holds(&game) {
            return (frames, game);
        }
        game = game.advance(&NOTHING);
    }
    panic!("this never happens: {:?}", game.flow);
}

fn is_between_turns(game: &Game) -> bool {
    game.phase() == Phase::BetweenTurns
}

fn is_next_wait(game: &Game) -> bool {
    matches!(game.phase(), Phase::StartWait { .. })
}

fn player(game: &Game) -> &Character {
    game.world().character(game.player().unwrap())
}

/// The character hangs on a rope of 50 pixels under a ceiling, at this speed.
fn on_rope(teams: &[usize], hold: TurnEndHold, speed: i32) -> Game {
    let land = land_where(|_, row| row >= 177 || row <= 60);
    let mut game = start_turn(Game::new(world_of(teams, land), RULES));
    game.world.rules.rope.turn_end_hold = hold;
    let hanger = game.world.character_mut(0);
    hanger.position = Vector::ZERO.offset_pixels(100, 110);
    hanger.state = State::RopeFall;
    hanger.rope.shot.direction = Angle::HALF_TURN;
    (hanger.rope.attached_this_turn, hanger.rope.shots_left) = (true, -1);
    let mut game = game.advance(&keys(FIRE));
    while game.world.character(0).state != State::Rope {
        game = game.advance(&NOTHING);
    }
    game.world.character_mut(0).velocity.x = Fixed::from_units(speed);
    game
}

/// Uses a weapon that does nothing to anybody, up to the retreat.
fn in_retreat(game: Game) -> Game {
    let game = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    until(game, |game| game.phase() != Phase::Running)
}

/// Takes health from a bystander, as the player's blast would.
fn hurt(game: &mut Game, number: usize, damage: i32) {
    game.world.character_mut(number).lose_health(damage);
}

fn is_paused(game: &Game) -> bool {
    game.phase() == Phase::DamagePause
}

/// A running turn in a game in which everybody has had one already.
fn in_later_turn(teams: &[usize]) -> Game {
    let mut game = in_turn(teams);
    game.flow.careers.iter_mut().for_each(|career| career.starting_state = None);
    game
}

/// Plays on with every turn skipped, until this character waits for its turn.
fn until_wait_of(mut game: Game, number: usize) -> Game {
    for _ in 0..10 {
        game = until(game, is_next_wait);
        if game.player() == Some(number) {
            return game;
        }
        game = game.advance(&SKIP);
    }
    panic!("character {number} never gets a turn");
}

/// The players of the next turns, each of them skipped at once.
fn players_of(mut game: Game, turns: usize) -> Vec<usize> {
    let mut players = Vec::new();
    for _ in 0..turns {
        game = until(game, is_next_wait);
        players.push(game.player().unwrap());
        game = game.advance(&SKIP);
    }
    players
}
