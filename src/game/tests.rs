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

const NOTHING: TeamInput =
    TeamInput { controls: Controls::NONE, selection: None, skips_turn: false };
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
    alliances: Vec::new(),
};

/// Fires in the second frame after the key, and flies nowhere.
const QUICK_WEAPON: OtherWeapon = OtherWeapon {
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

// The start of a turn.

#[test]
fn the_start_wait_runs_its_full_time_and_then_the_turn_starts_by_itself() {
    let waiting = until(game_with(&[0, 1], RULES), is_next_wait);
    assert_eq!(waiting.phase(), Phase::StartWait { frames_left: 250 });
    let last = play(waiting, NOTHING, 249);
    assert_eq!(last.phase(), Phase::StartWait { frames_left: 1 });
    assert_eq!((player(&last).idle_frames, last.clock()), (0, 400));
    let begun = last.advance(&NOTHING);
    // It began only after the character's step: no idle frame and no tick of the clock yet.
    assert_eq!(begun.phase(), Phase::Running);
    assert_eq!((player(&begun).idle_frames, begun.clock()), (0, 400));
    let next = begun.advance(&NOTHING);
    assert_eq!((player(&next).idle_frames, next.clock()), (1, 399));
}

#[test]
fn a_key_starts_the_turn_before_it_has_its_effect() {
    let mut waiting = until(game_with(&[0, 1], RULES), is_next_wait);
    waiting.world.character_mut(0).idle_frames = 1999;
    let begun = waiting.clone().advance(&select(Weapon::Bazooka));
    assert_eq!((begun.phase(), begun.weapon()), (Phase::Running, Weapon::Bazooka));
    assert_eq!((player(&begun).state, player(&begun).idle_frames), (State::Aiming, 1));
    let jumping = waiting.clone().advance(&keys(JUMP));
    assert_eq!(player(&jumping).state, State::Crouch);
    let walking = waiting.clone().advance(&keys(RIGHT));
    assert_eq!(player(&walking).state, State::Walking);

    // Letting go of a key is not pressing one.
    let release = Controls { fire_release: true, ..Controls::NONE };
    assert!(is_next_wait(&waiting.advance(&keys(release))));
}

#[test]
fn a_start_of_either_kind_ends_the_second_way_of_standing() {
    for input in [NOTHING, keys(Controls { face_right: true, ..Controls::NONE })] {
        let mut waiting = until(game_with(&[0, 1], RULES), is_next_wait);
        waiting = play(waiting, NOTHING, 249);
        waiting.world.character_mut(0).state = State::StandingAfterTurn;
        let begun = waiting.advance(&input);
        assert_eq!((begun.phase(), player(&begun).state), (Phase::Running, State::Standing));
    }
}

#[test]
fn only_the_player_obeys_and_only_in_its_turn() {
    let before = game_with(&[0, 1], RULES);
    let untouched = before.world.character(0).clone();
    let after = before.advance(&keys(JUMP));
    assert_eq!(after.world.character(0).state, untouched.state);
    let walked = play(in_turn(&[0, 1]), keys(RIGHT), 20);
    assert!(walked.world.character(0).position.x > untouched.position.x);
    assert_eq!(walked.world.character(1).state, State::Standing);
}

// The clock.

#[test]
fn the_turn_ends_in_the_frame_its_clock_runs_out() {
    // The key that began the turn came before the clock of its frame.
    let begun = in_turn(&[0, 1]);
    assert_eq!(begun.clock(), 399);
    let last = play(begun, NOTHING, 398);
    assert_eq!((last.clock(), last.phase()), (1, Phase::Running));
    let ended = last.advance(&NOTHING);
    // No pause came before, and nobody is picked yet.
    assert_eq!((ended.phase(), ended.player()), (Phase::BetweenTurns, None));
}

#[test]
fn a_use_freezes_the_clock_or_at_least_outlasts_it() {
    for use_freezes_clock in [true, false] {
        let rules = TurnRules { use_freezes_clock, turn_time: 60, ..RULES };
        let game = in_turn_with(&[0, 1], rules).advance(&select(Weapon::Bazooka));
        let game = play(game, NOTHING, 49);
        assert_eq!(game.clock(), 9);
        let charging = play(game, keys(FIRE), 30);
        assert_eq!(charging.phase(), Phase::Running);
        assert_eq!(player(&charging).state, State::Charging);
        assert_eq!(charging.clock(), if use_freezes_clock { 9 } else { 0 });
        // The shot is finished, and its retreat is as long as ever.
        let release = Controls { fire_release: true, ..Controls::NONE };
        let retreat =
            until(charging.advance(&keys(release)), |game| game.phase() != Phase::Running);
        assert_eq!(retreat.phase(), Phase::Retreat { frames_left: 150 });
        assert_eq!(retreat.clock(), if use_freezes_clock { 9 } else { 0 });
    }
}

#[test]
fn the_clock_goes_on_once_a_rope_shot_holds() {
    let land = land_where(|_, row| row >= 177 || row <= 60);
    let game = start_turn(Game::new(world_of(&[0, 1], land), RULES));
    let game = game.advance(&select(Weapon::Rope));
    let aim_up = keys(Controls { up: true, ..Controls::NONE });
    let shot = play(game, aim_up, 64).advance(&keys(FIRE));
    assert_eq!(player(&shot).state, State::RopeShot);
    let clock = shot.clock();
    let (frames, attached) = frames_until(shot, |game| player(game).state == State::Rope);
    assert!(frames > 1);
    // In the frame in which it takes hold, the use is over already.
    assert_eq!(attached.clock(), clock - 1);
    let hanging = play(attached, NOTHING, 5);
    assert_eq!((hanging.phase(), hanging.clock()), (Phase::Running, clock - 6));
}

// Uses and the retreat.

#[test]
fn the_retreat_begins_when_the_shooter_is_done_and_does_not_wait_for_the_projectile() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::Bazooka));
    let up = keys(Controls { up: true, ..Controls::NONE });
    let charged = play(play(game, up, 40), keys(FIRE), 40);
    let release = Controls { fire_release: true, ..Controls::NONE };
    let mut game = charged.advance(&keys(release));
    while game.phase() == Phase::Running {
        assert!(player(&game).weapon_in_use);
        assert_eq!(game.weapon(), Weapon::Bazooka);
        // From the key until the retreat, selects do nothing.
        game = game.advance(&select(Weapon::Rope));
    }
    assert_eq!(game.phase(), Phase::Retreat { frames_left: 150 });
    assert_eq!((game.weapon(), player(&game).state), (Weapon::None, State::Standing));
    assert_eq!(game.world().projectiles().count(), 1);
}

/// Uses a weapon that does nothing to anybody, up to the retreat.
fn in_retreat(game: Game) -> Game {
    let game = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    until(game, |game| game.phase() != Phase::Running)
}

#[test]
fn in_the_retreat_the_player_moves_but_uses_nothing() {
    let retreat = in_retreat(in_turn(&[0, 1]));
    assert_eq!(retreat.phase(), Phase::Retreat { frames_left: 150 });
    let clock = retreat.clock();
    let fired = play(retreat.clone(), keys(FIRE), 3);
    assert_eq!(player(&fired).state, State::Standing);
    let selected = retreat.clone().advance(&select(Weapon::Bazooka));
    assert_eq!(selected.weapon(), Weapon::None);
    let jumped = retreat.clone().advance(&keys(JUMP));
    assert_eq!(player(&jumped).state, State::Crouch);
    let walked = play(retreat, keys(RIGHT), 10);
    assert_eq!((player(&walked).state, walked.clock()), (State::Walking, clock));
}

#[test]
fn the_retreat_ends_with_a_pause_and_then_the_turn_ends_in_another_frame() {
    let retreat = in_retreat(in_turn(&[0, 1]));
    let last = play(retreat, keys(RIGHT), 149);
    assert_eq!(last.phase(), Phase::Retreat { frames_left: 1 });
    let paused = last.advance(&keys(RIGHT));
    assert_eq!(paused.phase(), Phase::RetreatOver);
    // Keys do nothing any more.
    let place = player(&paused).position;
    let ended = paused.advance(&keys(RIGHT));
    assert!(!ended.phase().is_turn());
    assert_eq!(ended.world().character(0).position, place);
}

#[test]
fn a_use_in_a_jump_or_from_the_rope_begins_the_retreat_in_the_frame_of_the_key() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::Described(QUICK_WEAPON)));
    let jumping = until(game.advance(&keys(JUMP)), |game| player(game).state == State::Jumping);
    let used = jumping.advance(&keys(FIRE));
    assert_eq!(used.phase(), Phase::Retreat { frames_left: 150 });
    assert_eq!((used.weapon(), player(&used).state), (Weapon::None, State::Jumping));

    let game = on_rope(&[0, 1], TurnEndHold::Nobody, 0).advance(&select(Weapon::Bazooka));
    let used = game.advance(&keys(FIRE));
    assert_eq!(used.phase(), Phase::Retreat { frames_left: 200 });
    assert_eq!((used.weapon(), player(&used).state), (Weapon::None, State::Rope));
    assert_eq!(used.world().projectiles().count(), 1);
}

#[test]
fn the_retreat_allows_to_let_go_and_to_shoot_the_rope_again() {
    let game = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    let used = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    let let_go = used.advance(&keys(JUMP));
    assert_eq!(player(&let_go).state, State::RopeFall);
    let shot = let_go.advance(&keys(FIRE));
    assert!(player(&shot).rope.shot_flying);
    assert!(matches!(shot.phase(), Phase::Retreat { .. }));
}

#[test]
fn the_rope_alone_is_no_use_that_ends_the_attack() {
    let game = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    assert_eq!(game.phase(), Phase::Running);
    let let_go = game.advance(&keys(JUMP));
    let again = let_go.advance(&keys(FIRE));
    assert!(player(&again).rope.shot_flying);
    assert_eq!(play(again, NOTHING, 5).phase(), Phase::Running);
}

// The end of the turn, and the rope in it.

/// What the character on the rope is doing after the pause of its retreat, and after the turn.
fn after_retreat_on_rope(hold: TurnEndHold, speed: i32, health: i32) -> (State, State) {
    let game = on_rope(&[0, 1], hold, 0);
    let used = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    let mut last = play(used, NOTHING, 199);
    let hanger = last.world.character_mut(0);
    hanger.velocity.x = Fixed::from_units(speed);
    hanger.gravity_applied = speed != 0;
    if health == 0 {
        // Otherwise the loss itself would end the turn.
        last.flow.rules.hurt_keeps_turn = true;
        last.world.character_mut(0).health = 0;
    }
    let paused = last.advance(&NOTHING);
    assert_eq!(paused.phase(), Phase::RetreatOver);
    let ended = paused.clone().advance(&NOTHING);
    (paused.world().character(0).state, ended.world().character(0).state)
}

#[test]
fn the_end_of_the_retreat_takes_a_swinger_off_the_rope_unless_the_rope_outlasts_turns() {
    use State::*;
    let swing = 200000;
    assert_eq!(after_retreat_on_rope(TurnEndHold::Nobody, swing, 100), (Falling, Falling));
    for hold in [TurnEndHold::Swingers, TurnEndHold::Everybody] {
        assert_eq!(after_retreat_on_rope(hold, swing, 100), (Rope, Rope));
        assert_eq!(after_retreat_on_rope(hold, swing, 0).0, Falling);
    }
}

#[test]
fn whoever_falls_off_the_rope_at_the_end_of_the_retreat_lands_and_does_not_slide() {
    use State::*;
    let game = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    let used = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    let mut game = play(used, NOTHING, 199);
    game.world.character_mut(0).velocity.x = Fixed::from_units(200000);
    let mut states = vec![Rope];
    while states.last() != Some(&Standing) {
        game = game.advance(&NOTHING);
        let state = game.world().character(0).state;
        if states.last() != Some(&state) {
            states.push(state);
        }
    }
    assert_eq!(states, [Rope, Falling, Landing, Standing]);
}

#[test]
fn the_clock_running_out_on_the_rope_ends_the_turn_without_a_pause() {
    let after = |hold, speed| {
        let mut game = on_rope(&[0, 1], hold, speed);
        game.flow.clock = 1;
        let ended = game.advance(&NOTHING);
        assert_eq!(ended.phase(), Phase::BetweenTurns);
        ended.world().character(0).state
    };
    assert_eq!(after(TurnEndHold::Nobody, 200000), State::Tumbling);
    assert_eq!(after(TurnEndHold::Swingers, 200000), State::Rope);
    assert_eq!(after(TurnEndHold::Everybody, 200000), State::Rope);
}

#[test]
fn being_hurt_ends_the_turn_at_once_unless_the_settings_keep_it() {
    for hurt_keeps_turn in [true, false] {
        let game = in_turn_with(&[0, 1], TurnRules { hurt_keeps_turn, ..RULES });
        let mut game = game.advance(&select(Weapon::Bazooka)).advance(&keys(FIRE));
        assert_eq!(player(&game).state, State::Charging);
        game.world.character_mut(0).health -= 1;
        let after = game.advance(&NOTHING);
        assert_eq!(after.phase().is_turn(), hurt_keeps_turn);
        if !hurt_keeps_turn {
            // No retreat, and no pause before it.
            assert_eq!(after.world().character(0).state, State::Standing);
            assert_eq!(after.weapon(), Weapon::None);
        }
    }
}

#[test]
fn drowning_ends_the_turn_at_once_or_if_the_settings_keep_it_when_the_player_is_gone() {
    for hurt_keeps_turn in [false, true] {
        let rules = TurnRules { hurt_keeps_turn, ..RULES };
        let mut game = in_turn_with(&[0, 1, 2], rules);
        game.world.rules.water_row = 150;
        let sinker = game.world.character_mut(0);
        (sinker.resting, sinker.state) = (false, State::Falling);
        let mut after = until(game, |game| game.world().character(0).state == State::Drowning);
        assert_eq!(after.phase().is_turn(), hurt_keeps_turn);
        after.world.bodies.remove_character(0);
        assert_eq!(after.advance(&NOTHING).phase(), Phase::BetweenTurns);
    }
}

#[test]
fn a_dying_player_keeps_the_turn_until_it_is_dead_if_the_settings_keep_it() {
    let mut game = in_turn_with(&[0, 1, 2], TurnRules { hurt_keeps_turn: true, ..RULES });
    hurt(&mut game, 0, 100);
    let dying = until(game, |game| game.world().character(0).state == State::Dying);
    assert!(dying.phase().is_turn());
    let (frames, ended) = frames_until(dying, |game| !game.phase().is_turn());
    assert_eq!((frames, ended.world().bodies.is_present(0)), (86, false));
}

/// The player has let go of the rope and falls onto the ground, with this speed to the side and down in
/// pixels. Returns the first frame in which it is in another state, or has lost the turn.
fn after_landing_from_rope([aside, down]: [i32; 2], hurt_keeps_turn: bool) -> Game {
    let mut game = in_turn_with(&[0, 1], TurnRules { hurt_keeps_turn, ..RULES });
    let faller = game.world.character_mut(0);
    (faller.state, faller.resting) = (State::RopeFall, false);
    faller.position = Vector::ZERO.offset_pixels(100, 150);
    faller.velocity = Vector::new(Fixed::from_pixels(aside), Fixed::from_pixels(down));
    until(game, |game| {
        game.world().character(0).state != State::RopeFall || !game.phase().is_turn()
    })
}

#[test]
fn a_landing_that_makes_the_player_tumble_ends_the_turn_in_that_frame_without_any_damage() {
    let hard = after_landing_from_rope([7, 7], false);
    let player = hard.world().character(0);
    assert_eq!((player.state, player.health), (State::Tumbling, 100));
    assert_eq!((hard.phase(), hard.shown_health(0)), (Phase::BetweenTurns, 100));
    assert_eq!(after_landing_from_rope([7, 7], true).phase(), Phase::Running);

    let soft = after_landing_from_rope([1, 1], false);
    assert_ne!(soft.world().character(0).state, State::Tumbling);
    assert_eq!(soft.phase(), Phase::Running);
}

#[test]
fn a_hard_landing_straight_down_keeps_the_turn_because_the_player_gets_up_in_the_same_frame() {
    let landed = after_landing_from_rope([0, 7], false);
    assert_eq!(player(&landed).state, State::GettingUp);
    assert_eq!(landed.phase(), Phase::Running);
}

#[test]
fn whoever_loses_control_loses_the_turn_but_not_whoever_slides_lands_or_falls() {
    use State::*;
    let keeps_turn = |state| {
        let mut game = in_turn(&[0, 1]);
        let character = game.world.character_mut(0);
        // High up, so that nothing changes the state in this frame.
        character.position = Vector::ZERO.offset_pixels(100, 100);
        (character.state, character.resting) = (state, false);
        let after = game.advance(&NOTHING);
        assert_eq!(after.world().character(0).state, state);
        after.phase() == Phase::Running
    };
    assert_eq!([Tumbling, Blown, BlownOffWater].map(keeps_turn), [false; 3]);
    assert_eq!([Sliding, Falling, Jumping, RopeFall].map(keeps_turn), [true; 4]);

    let jumped = in_turn(&[0, 1]).advance(&keys(JUMP));
    let landing = until(jumped, |game| game.world().character(0).state == Landing);
    assert_eq!(landing.phase(), Phase::Running);
}

#[test]
fn being_hurt_on_the_rope_ends_the_turn_there_as_the_clock_does() {
    let after = |hold| {
        let mut game = on_rope(&[0, 1], hold, 200000);
        hurt(&mut game, 0, 1);
        let ended = game.advance(&NOTHING);
        assert_eq!(ended.phase(), Phase::BetweenTurns);
        ended.world().character(0).state
    };
    assert_eq!(after(TurnEndHold::Nobody), State::Tumbling);
    assert_eq!(after(TurnEndHold::Everybody), State::Rope);
}

#[test]
fn the_turn_passes_also_while_the_player_still_moves() {
    let mut game =
        until(in_turn(&[0, 1]).advance(&keys(JUMP)), |game| player(game).state == State::Jumping);
    game.flow.clock = 1;
    let ended = game.advance(&NOTHING);
    assert_eq!(ended.phase(), Phase::BetweenTurns);
    assert_eq!(ended.world().character(0).state, State::Jumping);
    assert!(ended.world().character(0).velocity.x > Fixed::ZERO);
}

// Still, and what is done then.

/// Takes health from a bystander, as the player's blast would.
fn hurt(game: &mut Game, number: usize, damage: i32) {
    game.world.character_mut(number).lose_health(damage);
}

#[test]
fn a_death_in_the_pause_is_over_before_the_turn_goes_on() {
    let mut game = in_turn(&[0, 1, 1]);
    hurt(&mut game, 2, 100);
    let dying = until(game, |game| game.world().character(2).state == State::Dying);
    assert_eq!(dying.phase(), Phase::DamagePause);
    let resumed = until(dying, |game| game.phase() == Phase::Running);
    assert!(!resumed.world().bodies.is_present(2) && resumed.world().is_settled());
    assert_eq!(resumed.player(), Some(0));
    assert!(resumed.world().bodies.graves().all(|grave| grave.resting));
}

#[test]
fn the_pause_waits_for_the_end_of_a_use_and_for_whoever_is_on_the_rope() {
    let mut charging = in_turn(&[0, 1]).advance(&select(Weapon::Bazooka)).advance(&keys(FIRE));
    hurt(&mut charging, 1, 30);
    charging.world.unrest = 0;
    assert_eq!(charging.advance(&NOTHING).phase(), Phase::Running);

    let mut hanging = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    hurt(&mut hanging, 1, 30);
    let hanging = play(hanging, NOTHING, 40);
    assert_eq!((hanging.phase(), player(&hanging).state), (Phase::Running, State::Rope));
}

#[test]
fn damage_in_the_retreat_waits_for_its_end() {
    let mut retreat = in_retreat(in_turn(&[0, 1]));
    hurt(&mut retreat, 1, 30);
    let last = play(retreat, NOTHING, 149);
    assert!(last.world().is_settled());
    assert_eq!((last.phase(), last.shown_health(1)), (Phase::Retreat { frames_left: 1 }, 100));
    let next = until(last, is_next_wait);
    assert_eq!((next.player(), next.shown_health(1)), (Some(1), 70));
}

// Who is next, and what a turn leaves behind.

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

#[test]
fn teams_take_turns_and_so_do_the_characters_of_each_team() {
    assert_eq!(players_of(game_with(&[0, 0, 1, 1, 1], RULES), 7), [0, 2, 1, 3, 0, 4, 1]);
}

#[test]
fn the_dead_and_teams_without_anybody_are_passed_over() {
    let mut game = game_with(&[0, 0, 0, 1, 2], RULES);
    for number in [1, 3] {
        game.world.bodies.remove_character(number);
    }
    assert_eq!(players_of(game, 5), [0, 4, 2, 4, 0]);
    let mut nobody = game_with(&[0], RULES);
    nobody.world.bodies.remove_character(0);
    assert_eq!(nobody.advance(&NOTHING).phase(), Phase::GameOver);
}

fn is_paused(game: &Game) -> bool {
    game.phase() == Phase::DamagePause
}

#[test]
fn a_shot_at_a_bystander_goes_through_every_phase_of_the_turn() {
    // At full power the shot flies level and hits the next character, 150 pixels away.
    let aiming = in_turn(&[0, 1]).advance(&select(Weapon::Bazooka));
    let mut game = aiming.advance(&keys(FIRE));
    let mut phases = vec![game.phase()];
    while phases.len() < 5 {
        game = game.advance(&NOTHING);
        let kind = std::mem::discriminant(&game.phase());
        if phases.last().is_none_or(|last| std::mem::discriminant(last) != kind) {
            phases.push(game.phase());
        }
    }
    let (retreat, wait) =
        (Phase::Retreat { frames_left: 150 }, Phase::StartWait { frames_left: 250 });
    let expected = [Phase::Running, retreat, Phase::RetreatOver, Phase::BetweenTurns, wait];
    assert_eq!(phases, expected);
    let health = game.world().character(1).health;
    assert!(health < 100);
    assert_eq!((game.player(), game.shown_health(1)), (Some(1), health));
    assert_eq!(game.world().character(0).health, 100);
}

#[test]
fn the_same_input_gives_the_same_game() {
    let run = || {
        let game = play(in_turn(&[0, 1, 0]), keys(RIGHT), 30).advance(&select(Weapon::Bazooka));
        play(play(game, keys(FIRE), 80), NOTHING, 900)
    };
    assert_eq!(run(), run());
}

// The weapon at the start of a turn.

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

#[test]
fn every_turn_starts_with_the_last_weapon_of_the_character_itself() {
    let game = in_turn(&[0, 1, 0]).advance(&select(Weapon::Bazooka)).advance(&SKIP);
    // Neither the other team nor the team mate has chosen any.
    for number in [1, 2] {
        let begun = until(until_wait_of(game.clone(), number), |game| game.phase().is_turn());
        assert_eq!((begun.player(), begun.weapon()), (Some(number), Weapon::None));
    }
    let waiting = until_wait_of(game, 0);
    assert_eq!(waiting.weapon(), Weapon::None);

    // It comes after the step if the turn starts by itself, and before the key otherwise. Nobody raises
    // it for that: the character does so once it has been idle for 25 frames.
    let by_itself = until(waiting.clone(), |game| game.phase().is_turn());
    let key = Controls { face_right: true, ..Controls::NONE };
    let by_key = waiting.advance(&keys(key));
    for (begun, idle) in [(by_itself, 0), (by_key, 1)] {
        assert_eq!(begun.weapon(), Weapon::Bazooka);
        assert_eq!((player(&begun).state, player(&begun).idle_frames), (State::Standing, idle));
        let (frames, _) = frames_until(begun, |game| player(game).state == State::Aiming);
        assert_eq!(frames, 25 - idle as usize);
    }
}

#[test]
fn the_key_that_starts_a_turn_already_finds_the_last_weapon() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::Bazooka)).advance(&SKIP);
    let mut waiting = until_wait_of(game, 0);
    waiting.world.character_mut(0).state = State::Aiming;
    let begun = waiting.clone().advance(&keys(FIRE));
    assert_eq!(player(&begun).state, State::Charging);
    // A select of the player still comes after the game's own, and raises the weapon.
    waiting.world.character_mut(0).state = State::Standing;
    let begun = waiting.advance(&select(Weapon::Rope));
    assert_eq!((begun.weapon(), player(&begun).state), (Weapon::Rope, State::Aiming));
}

#[test]
fn somebody_whose_last_weapon_is_used_up_gets_another_for_one_turn() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::Bazooka)).advance(&SKIP);
    let mut waiting = until_wait_of(game, 0);
    let rope = Selection { weapon: Weapon::Rope, raised_when_idle: true, aim: None };
    waiting.set_weapon_instead(rope);
    let begun = start_turn(waiting);
    assert_eq!(begun.weapon(), Weapon::Rope);
    let next = start_turn(until_wait_of(begun.advance(&SKIP), 0));
    assert_eq!(next.weapon(), Weapon::Bazooka);
}

#[test]
fn a_select_in_the_last_frame_of_a_turn_acts_before_the_weapon_is_put_away() {
    let mut game = play(in_turn(&[0, 1]), NOTHING, 10);
    game.flow.clock = 1;
    game.world.character_mut(0).aim = GroundAim::from_units(24576);
    let ended = game.advance(&select(Weapon::Rope));
    assert_eq!((ended.phase(), ended.weapon()), (Phase::BetweenTurns, Weapon::None));
    let character = ended.world().character(0);
    assert_eq!((character.state, character.idle_frames), (State::Standing, 1));
    assert_eq!(character.aim, GroundAim::LEVEL);
    assert_eq!(start_turn(until_wait_of(ended, 0)).weapon(), Weapon::Rope);
}

// How long the retreat is, and what holds up its end.

/// The phase after the use of a weapon with this entry, on the ground or on the rope.
fn phase_after_use(sequel: Option<Sequel>, on_the_rope: bool) -> Phase {
    let weapon = Weapon::Described(QUICK_WEAPON);
    let mut game =
        if on_the_rope { on_rope(&[0, 1], TurnEndHold::Nobody, 0) } else { in_turn(&[0, 1]) };
    game.flow.rules.sequels.extend(sequel.map(|sequel| (weapon, sequel)));
    let fired = game.advance(&select(weapon)).advance(&keys(FIRE));
    until(fired, |game| !player(game).weapon_in_use).phase()
}

#[test]
fn the_retreat_is_the_longest_that_the_weapon_the_settings_and_the_rope_ask_for() {
    let frames = |frames_left| Phase::Retreat { frames_left };
    let retreat = |at_least| Some(Sequel::Retreat { at_least });
    let on_the_ground = [None, retreat(149), retreat(170), retreat(300)];
    assert_eq!(
        on_the_ground.map(|sequel| phase_after_use(sequel, false)),
        [150, 150, 170, 300].map(frames)
    );
    assert_eq!(
        on_the_ground.map(|sequel| phase_after_use(sequel, true)),
        [200, 200, 200, 300].map(frames)
    );
}

#[test]
fn the_turn_goes_on_after_a_tool_that_does_no_damage() {
    for on_the_rope in [false, true] {
        assert_eq!(phase_after_use(Some(Sequel::TurnGoesOn), on_the_rope), Phase::Running);
    }
}

#[test]
fn only_what_was_fired_holds_up_the_end_of_the_retreat() {
    // The shot is still in the air when the short retreat is over.
    let rules = TurnRules { retreat_time: 5, ..RULES };
    let game = in_turn_with(&[0, 1], rules).advance(&select(Weapon::Bazooka));
    let up = keys(Controls { up: true, ..Controls::NONE });
    let charged = play(play(game, up, 40), keys(FIRE), 40);
    let release = Controls { fire_release: true, ..Controls::NONE };
    let mut game = until(charged.advance(&keys(release)), |game| {
        !game.phase().is_turn() || { game.phase() == Phase::RetreatOver }
    });
    let mut frames = 0;
    while game.world().projectiles().count() == 1 {
        assert_eq!(game.phase(), Phase::RetreatOver);
        game = game.advance(&NOTHING);
        frames += 1;
    }
    assert!(frames > 20);
    // It went off in this very frame.
    assert_eq!((game.phase(), game.world().blasts.len()), (Phase::BetweenTurns, 1));

    // Whoever jumps does not hold it up.
    let last = play(in_retreat(in_turn(&[0, 1])), NOTHING, 149 - 20);
    let paused = until(last.advance(&keys(JUMP)), |game| game.phase() == Phase::RetreatOver);
    assert_eq!(player(&paused).state, State::Jumping);
    let ended = paused.advance(&NOTHING);
    assert_eq!(ended.phase(), Phase::BetweenTurns);
    assert_eq!(ended.world().character(0).state, State::Jumping);
}

// How long everything takes after the turn.

/// A running turn in a game in which everybody has had one already.
fn in_later_turn(teams: &[usize]) -> Game {
    let mut game = in_turn(teams);
    game.flow.careers.iter_mut().for_each(|career| career.starting_state = None);
    game
}

#[test]
fn the_next_start_wait_begins_one_frame_after_the_first_still_one() {
    let frames_to_wait = |game: Game| {
        let ended = out_of_time(game);
        frames_until(ended, is_next_wait).0
    };
    assert_eq!(frames_to_wait(in_later_turn(&[0, 1])), 100 + 1);
    // It is shorter while somebody has not played, or stands in the second way.
    assert_eq!(frames_to_wait(in_turn(&[0, 1])), 12 + 1);
    let mut game = in_later_turn(&[0, 1]);
    game.world.character_mut(1).state = State::StandingAfterTurn;
    assert_eq!(frames_to_wait(game), 36 + 1);
}

#[test]
fn whoever_moves_after_the_turn_cuts_the_wait_to_12_frames_from_then_on() {
    let jumping = until(in_later_turn(&[0, 1]).advance(&keys(JUMP)), |game| {
        player(game).state == State::Jumping
    });
    let ended = out_of_time(jumping);
    let landed = until(ended, |game| game.world().character(0).state == State::Standing);
    // Landing became standing in the latest frame, so the one before was the last active one. The
    // frames after it count down from 11, the 12th is still, and the one after it sets up the turn.
    assert_eq!(frames_until(landed, is_next_wait).0, 11 + 1);
}

#[test]
fn damage_to_a_bystander_pauses_the_turn_until_it_has_been_shown_for_100_frames() {
    let mut game = in_turn(&[0, 1]);
    hurt(&mut game, 1, 30);
    assert_eq!(game.shown_health(1), 100);
    let paused = game.advance(&NOTHING);
    assert_eq!((paused.phase(), paused.shown_health(1)), (Phase::DamagePause, 100));
    let clock = paused.clock();
    // The clock stands still, and keys do nothing.
    let shown = paused.advance(&keys(JUMP));
    assert_eq!((shown.phase(), shown.shown_health(1)), (Phase::DamagePause, 70));
    assert_eq!(shown.world().character(0).state, State::Standing);
    let (frames, resumed) = frames_until(shown, |game| game.phase() != Phase::DamagePause);
    assert_eq!(frames, 100);
    assert_eq!((resumed.phase(), resumed.player()), (Phase::Running, Some(0)));
    assert_eq!(resumed.clock(), clock);
    assert_eq!(play(resumed, NOTHING, 5).phase(), Phase::Running);
}

#[test]
fn after_the_turn_comes_the_damage_then_one_death_after_the_other_and_then_the_next_turn() {
    let mut game = in_later_turn(&[0, 1, 1, 1]);
    hurt(&mut game, 1, 100);
    hurt(&mut game, 3, 100);
    let ended = out_of_time(game);
    let is_dying =
        |number: usize| move |game: &Game| game.world().character(number).state == State::Dying;
    // The damage comes first, with all characters still there.
    let (frames, shown) = frames_until(ended, |game| game.shown_health(1) == 0);
    assert_eq!((frames, shown.shown_health(3)), (100, 0));
    // The hold is over after 100 frames, and the leftmost begins to die when it acts in the next.
    let (frames, first) = frames_until(shown, is_dying(1));
    assert_eq!(frames, 100 + 1);
    assert_eq!(first.world().character(3).state, State::Standing);
    let (frames, gone) = frames_until(first, |game| !game.world().bodies.is_present(1));
    assert_eq!(frames, 86);
    let resting = until(gone, |game| game.world().bodies.graves().all(|grave| grave.resting));
    // The grave has moved until the frame before this one.
    let (frames, second) = frames_until(resting, is_dying(3));
    assert_eq!(frames, 11 + 1);
    let next = until(second, is_next_wait);
    assert_eq!((next.player(), next.world().bodies.graves().count()), (Some(2), 2));
}

// What a turn leaves behind.

#[test]
fn a_turn_brings_the_wind_it_was_given_unless_it_is_the_first_of_its_character() {
    let mut game = in_turn(&[0, 1]);
    game.set_next_wind(Fixed::from_units(1872));
    let wind = |game: &Game| game.world().rules.wind.units();
    let second = until(game.advance(&SKIP), is_next_wait);
    assert_eq!((second.player(), wind(&second)), (Some(1), 0));
    let third = until(second.advance(&SKIP), is_next_wait);
    assert_eq!((third.player(), wind(&third)), (Some(0), 1872));
    let fourth = until(third.advance(&SKIP), is_next_wait);
    assert_eq!((fourth.player(), wind(&fourth)), (Some(1), 1872));
}

/// The gravity, and how many times the usual damage is done.
fn effects(game: &Game) -> (i32, i32) {
    (game.world().rules.gravity.units(), game.world().rules.damage_factor)
}

const NO_EFFECTS: (i32, i32) = (15728, 1);

/// The end of a turn whose player has halved the gravity and doubled the damage.
fn after_turn_with_effects(teams: &[usize]) -> Game {
    let mut game = in_turn(teams);
    game.halve_gravity();
    game.double_damage();
    assert_eq!(effects(&game), NO_EFFECTS);
    let game = game.advance(&NOTHING);
    assert_eq!(effects(&game), (7864, 2));
    out_of_time(play(game, NOTHING, 20))
}

#[test]
fn doubled_damage_ends_one_frame_before_the_next_start_wait_and_halved_gravity_after_it() {
    let ended = after_turn_with_effects(&[0, 1]);
    let last = play(ended, NOTHING, 11);
    assert_eq!(effects(&last), (7864, 2));
    let due = last.advance(&NOTHING);
    assert!(is_between_turns(&due));
    assert_eq!(effects(&due), (7864, 1));
    let waiting = due.advance(&NOTHING);
    assert!(is_next_wait(&waiting));

    // The first frame with the turn ends it. After a start by itself that is the frame after it.
    let by_key = start_turn(waiting.clone());
    assert_eq!(effects(&by_key), NO_EFFECTS);
    let by_itself = until(waiting, |game| game.phase().is_turn());
    assert_eq!(effects(&by_itself), (7864, 1));
    assert_eq!(effects(&by_itself.advance(&NOTHING)), NO_EFFECTS);
}

#[test]
fn the_effects_of_a_turn_do_not_come_back_with_the_next_turn_of_the_team() {
    let again = until_wait_of(after_turn_with_effects(&[0, 1]), 0);
    let again = start_turn(again);
    assert_eq!(effects(&again), NO_EFFECTS);
    assert_eq!(effects(&play(again, NOTHING, 5)), NO_EFFECTS);
}

#[test]
fn the_effects_of_a_turn_end_with_the_first_death_after_it() {
    let mut game = in_turn(&[0, 1, 1, 1]);
    game.halve_gravity();
    game.double_damage();
    let mut game = play(game, NOTHING, 2);
    hurt(&mut game, 2, 100);
    // A death in the pause of the turn itself does not end them.
    let mut resumed = until(until(game, is_paused), |game| game.phase() == Phase::Running);
    assert!(!resumed.world().bodies.is_present(2));
    assert_eq!(effects(&resumed), (7864, 2));

    hurt(&mut resumed, 1, 100);
    let mut dying = out_of_time(resumed);
    while dying.world().character(1).state != State::Dying {
        // The frame in which it begins to die still moves everything with half of the gravity.
        assert_eq!(effects(&dying), (7864, 2));
        dying = dying.advance(&NOTHING);
    }
    assert_eq!(effects(&dying), NO_EFFECTS);
}

#[test]
fn nobody_can_change_the_world_between_turns() {
    let mut game = game_with(&[0, 1], RULES);
    game.halve_gravity();
    game.double_damage();
    assert_eq!(effects(&play(game, NOTHING, 5)), NO_EFFECTS);
}

// The end of the game.

#[test]
fn a_running_turn_ends_at_once_when_only_one_side_is_left() {
    let mut game = in_turn(&[0, 1, 0]);
    hurt(&mut game, 1, 100);
    // Everything was still. There is no pause and no retreat.
    let ended = game.advance(&NOTHING);
    assert_eq!((ended.phase(), ended.shown_health(1)), (Phase::BetweenTurns, 100));
    // The damage is still shown, and the dead still die.
    let dying = until(ended, |game| game.world().character(1).state == State::Dying);
    assert_eq!((dying.phase(), dying.shown_health(1)), (Phase::BetweenTurns, 0));
    let over = until(dying, |game| game.phase() == Phase::GameOver);
    assert_eq!(over.world().bodies.graves().count(), 1);
    assert_eq!((over.teams_left(), over.player()), (vec![0], None));
    let later = play(over, keys(JUMP), 300);
    assert_eq!(later.phase(), Phase::GameOver);
    assert_eq!(later.world().character(0).state, State::Standing);
}

#[test]
fn the_retreat_ends_too_once_the_game_is_decided_and_still() {
    let mut retreat = in_retreat(in_turn(&[0, 1]));
    hurt(&mut retreat, 1, 100);
    let (frames, ended) = frames_until(retreat, |game| !game.phase().is_turn());
    assert!(frames <= 12);
    assert_eq!(until(ended, |game| game.phase() == Phase::GameOver).teams_left(), [0]);
}

#[test]
fn teams_that_play_together_win_together() {
    for allied in [true, false] {
        let alliances = if allied { vec![vec![2, 0]] } else { Vec::new() };
        let mut game = in_turn_with(&[0, 1, 2], TurnRules { alliances, ..RULES });
        hurt(&mut game, 1, 100);
        let later = until(game.advance(&SKIP), |game| {
            is_next_wait(game) || game.phase() == Phase::GameOver
        });
        assert_eq!(later.phase() == Phase::GameOver, allied);
        assert_eq!(later.teams_left(), [0, 2]);
    }
}

#[test]
fn nobody_wins_if_all_die() {
    let mut game = in_turn(&[0, 1]);
    hurt(&mut game, 0, 100);
    hurt(&mut game, 1, 100);
    let over = until(game, |game| game.phase() == Phase::GameOver);
    assert_eq!(over.teams_left(), []);
    assert_eq!(over.world().bodies.graves().count(), 2);
}

#[test]
fn a_game_is_not_over_while_the_world_is_busy() {
    let game = in_turn(&[0, 1]).advance(&keys(JUMP));
    let mut jumping = until(game, |game| player(game).state == State::Jumping);
    hurt(&mut jumping, 1, 100);
    assert_eq!(jumping.advance(&NOTHING).phase(), Phase::Running);
}

#[test]
fn a_team_that_surrenders_is_no_side_any_more() {
    let waiting = until(game_with(&[0, 1], RULES), is_next_wait);
    for (game, team) in
        [(waiting.clone(), 0), (waiting.clone(), 1), (start_turn(waiting.clone()), 0)]
    {
        let mut game = game;
        game.surrender(team);
        let ended = game.advance(&NOTHING);
        assert!(!is_next_wait(&ended) && !ended.phase().is_turn());
        let over = until(ended, |game| game.phase() == Phase::GameOver);
        assert_eq!(over.teams_left(), [1 - team]);
        // Its characters are still there.
        assert_eq!(over.world().character(team).health, 100);
    }
}

#[test]
fn a_game_goes_on_without_the_team_that_surrendered_while_two_sides_are_left() {
    let mut game = in_turn(&[0, 1, 2, 0]);
    game.surrender(0);
    let ended = game.advance(&NOTHING);
    assert_eq!(ended.phase(), Phase::BetweenTurns);
    assert_eq!(players_of(ended.clone(), 4), [1, 2, 1, 2]);

    // Its turn is also taken away while it waits for a key. Nobody waits for its second character.
    let mut waiting = until_wait_of(in_turn(&[0, 1, 2, 0]), 3);
    waiting.surrender(0);
    assert_eq!(players_of(waiting.advance(&NOTHING), 3), [1, 2, 1]);
    let mut running = in_turn(&[0, 1, 2, 0]);
    (1..3).for_each(|number| running.flow.careers[number].starting_state = None);
    running.surrender(0);
    assert_eq!(running.advance(&NOTHING).world().unrest, 100);
}

// Skipping, and weapons without a retreat.

#[test]
fn a_weapon_without_a_retreat_pauses_the_turn_one_frame_after_its_use_and_ends_it_in_the_next() {
    let rules =
        TurnRules { sequels: vec![(Weapon::Described(QUICK_WEAPON), Sequel::TurnEnds)], ..RULES };
    let used = in_retreat(in_turn_with(&[0, 1], rules));
    assert_eq!((used.phase(), used.weapon()), (Phase::Retreat { frames_left: 1 }, Weapon::None));
    let paused = used.advance(&NOTHING);
    assert_eq!(paused.phase(), Phase::RetreatOver);
    assert_eq!(paused.advance(&NOTHING).phase(), Phase::BetweenTurns);
}

#[test]
fn skipping_ends_the_turn_in_the_next_frame_without_a_retreat_or_a_pause() {
    let aiming = in_turn(&[0, 1, 2]).advance(&select(Weapon::Bazooka));
    let clock = aiming.clock();
    let mut skipped = aiming.advance(&SKIP);
    assert_eq!((skipped.phase(), skipped.clock()), (Phase::Running, clock));
    // It is a use: nothing else can begin, and no damage interrupts it.
    hurt(&mut skipped, 1, 10);
    let ended = skipped.advance(&keys(Controls { fire: true, ..JUMP }));
    assert_eq!((ended.phase(), ended.clock()), (Phase::BetweenTurns, clock));
    assert_eq!((ended.weapon(), ended.world().character(0).state), (Weapon::None, State::Standing));
    // The team is still in the game, and the weapon is still the one it chose last.
    assert_eq!(ended.teams_left(), [0, 1, 2]);
    assert_eq!(start_turn(until_wait_of(ended, 0)).weapon(), Weapon::Bazooka);
}

#[test]
fn nobody_skips_the_turn_during_a_shot() {
    let charging = in_turn(&[0, 1]).advance(&select(Weapon::Bazooka)).advance(&keys(FIRE));
    let later = play(charging, SKIP, 5);
    assert_eq!((later.phase(), player(&later).state), (Phase::Running, State::Charging));
}

#[test]
fn giving_up_on_the_rope_leaves_no_retreat_and_goes_by_the_rule_of_the_rope() {
    let after = |hold, surrenders| {
        let game = on_rope(&[0, 1, 2], hold, 200000);
        let ended = if surrenders {
            let mut pressed = game.advance(&NOTHING);
            pressed.surrender(0);
            pressed.advance(&NOTHING)
        } else {
            game.advance(&SKIP).advance(&NOTHING)
        };
        assert_eq!(ended.phase(), Phase::BetweenTurns);
        assert_eq!(ended.teams_left().contains(&0), !surrenders);
        ended.world().character(0).state
    };
    for surrenders in [false, true] {
        assert_eq!(after(TurnEndHold::Nobody, surrenders), State::Tumbling);
        assert_eq!(after(TurnEndHold::Everybody, surrenders), State::Rope);
    }
}

#[test]
fn from_the_rope_a_use_leaves_the_retreat_of_the_rope_at_least() {
    let retreat = Phase::Retreat { frames_left: 200 };
    assert_eq!(phase_after_use(Some(Sequel::TurnEnds), true), retreat);
    // It is no more than the least length: the one of the ground stays if it is longer.
    let mut game = on_rope(&[0, 1], TurnEndHold::Nobody, 0);
    game.flow.rules.rope_retreat_time = 100;
    let used = game.advance(&select(Weapon::Described(QUICK_WEAPON))).advance(&keys(FIRE));
    assert_eq!(used.phase(), Phase::Retreat { frames_left: 150 });
}

// The damage display and the first turns, more closely.

/// The frames from the damage display until the next step, which is the pause's end here.
fn frames_of_display(teams: &[usize], damage: &[(usize, i32)]) -> usize {
    let mut game = in_later_turn(teams);
    damage.iter().for_each(|&(number, damage)| hurt(&mut game, number, damage));
    let shown = game.advance(&NOTHING).advance(&NOTHING);
    let (number, damage) = damage[0];
    assert_eq!(shown.shown_health(number), 100 - damage);
    frames_until(shown, |game| game.phase() != Phase::DamagePause).0
}

#[test]
fn every_swap_of_the_teams_after_the_damage_takes_17_more_frames() {
    // Equal teams are in the order of their numbers. The last one keeps its place; one before it falls
    // behind all that come after it.
    assert_eq!(frames_of_display(&[0, 1, 2], &[(2, 30)]), 100);
    assert_eq!(frames_of_display(&[0, 1, 2], &[(1, 30)]), 100 + 17);
    assert_eq!(frames_of_display(&[0, 1, 2, 3], &[(1, 30)]), 100 + 2 * 17);
}

#[test]
fn a_death_comes_after_the_swaps() {
    let mut game = in_later_turn(&[1, 0, 1, 0, 0]);
    // 300 against 200 become 190 against 200.
    hurt(&mut game, 1, 100);
    hurt(&mut game, 3, 10);
    let shown = until(game, |game| game.shown_health(1) == 0);
    let is_dying = |game: &Game| game.world().character(1).state == State::Dying;
    assert_eq!(frames_until(shown, is_dying).0, 100 + 17 + 1);
}

#[test]
fn only_a_bar_that_moves_for_more_than_88_frames_outlasts_the_message() {
    let frames_to_death = |damage| {
        // Two characters lose this much of the 200 that the largest team has.
        let mut game = in_later_turn(&[0, 0, 1, 1]);
        hurt(&mut game, 2, 100);
        hurt(&mut game, 3, damage);
        let shown = until(game, |game| game.shown_health(2) == 0);
        let is_dying = |game: &Game| game.world().character(2).state == State::Dying;
        frames_until(shown, is_dying).0
    };
    assert_eq!(frames_to_death(76), 100 + 1);
    // The bar moves for 89 frames. The 12 after the last of them reach one frame further.
    assert_eq!(frames_to_death(78), 100 + 1 + 1);
}

/// The frames from a display, which is not the first of the game, until the next step. The player's team
/// 0 has 300, team 1 has 100 and team 2 has 99, so nothing swaps when that one dies. Characters 3 and 4
/// are teams 1 and 2. Each list is the damage of one frame, and whoever drowns is gone at once.
fn frames_of_later_display(damage: [&[(usize, i32)]; 2], drowned: Option<usize>) -> usize {
    let mut game = in_later_turn(&[0, 0, 0, 1, 2]);
    hurt(&mut game, 4, 1);
    let first = until(game, is_paused);
    let mut game = until(first, |game| game.phase() == Phase::Running);
    for hits in damage {
        hits.iter().for_each(|&(number, damage)| hurt(&mut game, number, damage));
        if let Some(number) = drowned {
            game.world.character_mut(number).state = State::Drowning;
            game.world.bodies.remove_character(number);
        }
        game = game.advance(&NOTHING);
    }
    let victim = damage[0][0].0;
    assert_eq!(game.shown_health(victim), game.world().character(victim).health);
    let is_dying = |game: &Game| game.world().characters().any(|one| one.state == State::Dying);
    frames_until(game, |game| is_dying(game) || game.phase() == Phase::Running).0
}

#[test]
fn nothing_is_said_about_a_team_that_the_damage_has_wiped_out() {
    // The bar moves for 33 frames, 99 of the largest 300. The 12th after them is still, and the death
    // begins in the next one.
    assert_eq!(frames_of_later_display([&[(4, 99)], &[]], None), 33 + 12 + 1);
    // The player's team was hurt too, or the victim drowned: then there is a message.
    assert_eq!(frames_of_later_display([&[(1, 10), (4, 99)], &[]], None), 100 + 1);
    assert_eq!(frames_of_later_display([&[(4, 99)], &[]], Some(4)), 100);
}

#[test]
fn the_message_goes_by_the_team_that_took_the_largest_single_loss_of_the_turn_first() {
    let with_message = 100 + 1;
    let without = 33 + 12 + 1;
    // Another team that was hurt less does not count, before or after.
    assert_eq!(frames_of_later_display([&[(3, 98)], &[(4, 99)]], None), without);
    assert_eq!(frames_of_later_display([&[(4, 99)], &[(3, 98)]], None), without);
    // Several smaller losses do not add up.
    assert_eq!(frames_of_later_display([&[(3, 98), (3, 1), (4, 99)], &[]], None), without);
    // Of equal ones the first counts, in one frame as in two.
    assert_eq!(frames_of_later_display([&[(3, 99), (4, 99)], &[]], None), with_message);
    assert_eq!(frames_of_later_display([&[(4, 99)], &[(3, 99)]], None), without);
}

#[test]
fn the_losses_of_an_earlier_turn_do_not_count_for_the_message() {
    let mut game = in_later_turn(&[0, 0, 0, 1, 2]);
    hurt(&mut game, 3, 99);
    hurt(&mut game, 4, 1);
    let mut next = start_turn(out_of_time(game));
    assert_eq!(next.player(), Some(3));
    hurt(&mut next, 4, 99);
    let shown = until(next, |game| game.shown_health(4) == 0);
    let is_dying = |game: &Game| game.world().character(4).state == State::Dying;
    // Teams 1 and 2 swap places in between.
    assert_eq!(frames_until(shown, is_dying).0, 33 + 12 + 17 + 1);
}

#[test]
fn the_largest_total_is_the_largest_of_the_whole_game() {
    let frames_to_death = |health_gained| {
        let mut game = in_later_turn(&[0, 0, 0, 1, 2]);
        // It only grows: what is gained counts, and what is lost again does not matter.
        game.world.character_mut(1).health += health_gained;
        let mut game = game.advance(&NOTHING);
        assert_eq!(game.shown_health(1), 100 + health_gained);
        // In small parts, so that the team hurt most is the one that dies later.
        (0..4).for_each(|_| hurt(&mut game, 1, health_gained / 4));
        hurt(&mut game, 1, 90);
        hurt(&mut game, 2, 90);
        let first = until(game, is_paused);
        let mut game = until(first, |game| game.phase() == Phase::Running);
        hurt(&mut game, 4, 100);
        let shown = until(game, |game| game.shown_health(4) == 0);
        let is_dying = |game: &Game| game.world().character(4).state == State::Dying;
        frames_until(shown, is_dying).0
    };
    assert_eq!(frames_to_death(0), 34 + 12 + 1);
    assert_eq!(frames_to_death(200), 20 + 12 + 1);
}

#[test]
fn only_whoever_is_still_as_at_the_start_waits_for_its_first_turn() {
    use State::*;
    let unrest_after_turn = |state, health| {
        let mut game = in_later_turn(&[0, 1, 1]);
        game.flow.careers[2].starting_state = Some(Standing);
        let character = game.world.character_mut(2);
        (character.state, character.health) = (state, health);
        if state != Standing {
            // In the air, so that it does not stand again at once.
            character.position.y = Fixed::from_pixels(100);
            character.resting = false;
        }
        out_of_time(game).world().unrest
    };
    assert_eq!(unrest_after_turn(Standing, 100), 12);
    assert_eq!(unrest_after_turn(Standing, 0), 12);
    for state in [Dying, Drowning, Tumbling] {
        assert_eq!(unrest_after_turn(state, 0), 100);
    }

    // Whoever has got up again is not as at the start any more, and its first turn may bring a wind.
    let mut game = in_turn(&[0, 1]);
    game.set_next_wind(Fixed::from_units(1872));
    let faller = game.world.character_mut(1);
    (faller.state, faller.resting) = (Falling, false);
    faller.position.y = Fixed::from_pixels(160);
    let mut up = until(game.advance(&NOTHING), |game| game.world().character(1).state == Standing);
    up.flow.clock = 1;
    let ended = up.advance(&NOTHING);
    assert_eq!(ended.world().unrest, 100);
    let waiting = until(ended, is_next_wait);
    assert_eq!((waiting.player(), waiting.world().rules.wind.units()), (Some(1), 1872));

    // A wait for a first turn goes before somebody who stands in the second way.
    let mut game = in_later_turn(&[0, 1, 1]);
    game.flow.careers[2].starting_state = Some(Standing);
    game.world.character_mut(1).state = StandingAfterTurn;
    assert_eq!(out_of_time(game).world().unrest, 12);
}

#[test]
fn the_weapon_at_the_start_of_a_turn_brings_the_aim_into_its_range_if_it_clamps() {
    for (select_clamps, aim) in [(true, 50000), (false, 60000)] {
        let highest_aim = GroundAim::from_units(50000);
        let weapon = Weapon::Described(OtherWeapon { highest_aim, select_clamps, ..QUICK_WEAPON });
        let game = in_turn(&[0, 1]).advance(&select(weapon)).advance(&SKIP);
        let mut waiting = until_wait_of(game, 0);
        waiting.world.character_mut(0).aim = GroundAim::from_units(60000);
        let by_itself = until(waiting.clone(), |game| game.phase().is_turn());
        for begun in [start_turn(waiting), by_itself] {
            assert_eq!(begun.weapon(), weapon);
            assert_eq!((player(&begun).state, player(&begun).aim.units()), (State::Standing, aim));
        }
    }
}
