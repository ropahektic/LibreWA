//! Written from specs/10-weapons.md, "Block T": what the tools mean for the turn.

use super::*;

const NEXT: TeamInput = TeamInput { picks_next: true, ..NOTHING };

fn selection(weapon: Weapon) -> Selection {
    Selection { weapon, raised_when_idle: true, aim: None }
}

/// The turn of character 0 in this team game, up to the press that uses the tool.
fn pressed(teams: &[usize], weapon: Weapon) -> Game {
    let mut game = in_turn(teams);
    game.set_usable_weapons(0, vec![selection(Weapon::LAUNCHER)]);
    game.advance(&select(weapon)).advance(&keys(FIRE))
}

/// The first frame after the use, in which the team can pick.
fn picking(teams: &[usize]) -> Game {
    play(pressed(teams, Weapon::PickCharacter), NOTHING, 3)
}

#[test]
fn picking_a_character_is_a_use_of_three_frames_that_leaves_the_turn_going_on() {
    let mut game = pressed(&[0, 0, 1], Weapon::PickCharacter);
    let clock = game.clock();
    for _ in 0..3 {
        assert!(player(&game).weapon_in_use);
        assert_eq!(game.clock(), clock);
        game = game.advance(&NOTHING);
    }
    assert!(!player(&game).weapon_in_use);
    assert_eq!((game.phase(), game.clock()), (Phase::Running, clock - 1));
    // The character has what the game gives at the start of a turn.
    assert_eq!((game.player(), game.weapon()), (Some(0), Weapon::LAUNCHER));
}

#[test]
fn every_event_gives_the_turn_to_the_next_of_the_team_with_health() {
    let mut game = picking(&[0, 0, 0, 0, 1]);
    game.world.character_mut(2).health = 0;
    let clock = game.clock();
    for (count, next) in (1..).zip([1, 3, 0, 1]) {
        game = game.advance(&NEXT);
        assert_eq!(game.player(), Some(next));
        assert_eq!((game.phase(), game.clock()), (Phase::Running, clock - count));
        assert_eq!(game.weapon(), Weapon::LAUNCHER);
    }
}

#[test]
fn whoever_gives_the_turn_away_puts_its_weapon_down_and_the_other_can_play() {
    let mut game = picking(&[0, 0, 1]);
    game.world.character_mut(0).enter(State::Aiming);
    let game = game.advance(&NEXT);
    assert_eq!(game.world().character(0).state, State::Standing);
    let walked = play(game, keys(RIGHT), 10);
    assert_eq!(walked.world().character(0).state, State::Standing);
    assert_eq!(walked.world().character(1).state, State::Walking);
}

#[test]
fn any_other_key_ends_the_picking() {
    let face = keys(Controls { face_left: true, ..Controls::NONE });
    for input in [keys(RIGHT), face, select(Weapon::Rope)] {
        let game = picking(&[0, 0, 1]).advance(&input);
        assert_eq!(game.advance(&NEXT).player(), Some(0));
    }
    // And without the tool the event does nothing at all.
    assert_eq!(in_turn(&[0, 0, 1]).advance(&NEXT).player(), Some(0));
}

#[test]
fn the_next_turn_of_the_team_goes_on_from_the_character_that_was_picked() {
    let game = picking(&[0, 0, 0, 1]).advance(&NEXT);
    assert_eq!(game.player(), Some(1));
    assert_eq!(players_of(game.advance(&SKIP), 2), [3, 2]);
}

#[test]
fn somebody_who_is_alone_in_its_team_stays_the_player() {
    let game = picking(&[0, 1]);
    let before = player(&game).clone();
    let game = game.advance(&NEXT);
    assert_eq!(game.player(), Some(0));
    assert_eq!(player(&game).idle_frames, before.idle_frames + 1);
}

#[test]
fn a_jump_to_another_place_ends_the_turn_without_a_retreat() {
    let target = Some(Vector::ZERO.offset_pixels(700, 170));
    let place = keys(Controls { target, ..Controls::NONE });
    let game = in_turn(&[0, 1]).advance(&select(Weapon::JumpTo)).advance(&place);
    let clock = game.clock();
    // The press, and 122 frames later the use is over.
    let game = play(game.advance(&keys(FIRE)), NOTHING, 121);
    assert_eq!((game.phase(), game.clock()), (Phase::Running, clock));
    let over = game.advance(&NOTHING);
    assert!(!player(&over).weapon_in_use);
    assert_eq!(over.weapon(), Weapon::None);
    // Without a retreat is the same as with one of a single frame.
    assert_eq!(over.phase(), Phase::Retreat { frames_left: 1 });
    assert!(is_between_turns(&play(over, NOTHING, 2)));
}

#[test]
fn a_tool_without_its_place_is_not_used() {
    for weapon in [Weapon::JumpTo, Weapon::Beam] {
        let game = play(pressed(&[0, 1], weapon), NOTHING, 10);
        assert_eq!((game.phase(), game.weapon()), (Phase::Running, weapon));
        assert_eq!(player(&game).state, State::Aiming);
    }
}

#[test]
fn the_retreat_begins_in_the_frame_in_which_the_beam_becomes_land() {
    let target = Some(Vector::ZERO.offset_pixels(150, 100));
    let place = keys(Controls { target, ..Controls::NONE });
    let mut game = in_turn(&[0, 1]);
    game.world.rules.beam_pictures = vec![crate::tools::BeamPicture::new(1, vec![true])];
    let game = game.advance(&select(Weapon::Beam)).advance(&place).advance(&keys(FIRE));
    let game = play(game, NOTHING, 2);
    assert_eq!(game.phase(), Phase::Running);
    assert!(!game.world().land.is_solid(150, 100));
    let game = game.advance(&NOTHING);
    assert_eq!(game.phase(), Phase::Retreat { frames_left: 150 });
    assert!(game.world().land.is_solid(150, 100));
}

#[test]
fn an_open_glider_gives_back_the_weapon_that_was_held_before_it() {
    let game = in_turn(&[0, 1]).advance(&select(Weapon::Rope)).advance(&select(Weapon::Glider));
    let in_the_air = |game: &Game| player(game).state == State::Jumping;
    let jumping = until(game.advance(&keys(JUMP)), in_the_air);
    assert_eq!(jumping.weapon(), Weapon::Glider);
    let opened = jumping.advance(&keys(FIRE));
    assert_eq!((player(&opened).state, opened.weapon()), (State::Gliding, Weapon::Rope));
    // It does not end the turn, and the clock runs on.
    let clock = opened.clock();
    let gliding = opened.advance(&NOTHING);
    assert_eq!((gliding.phase(), gliding.clock()), (Phase::Running, clock - 1));
    // The next press closes it, and for another opening it has to be selected again.
    let closed = gliding.advance(&keys(FIRE));
    assert_eq!(player(&closed).state, State::Falling);
    let again = closed.advance(&select(Weapon::Glider)).advance(&keys(FIRE));
    assert_eq!(player(&again).state, State::Gliding);
}

#[test]
fn a_flight_with_the_thruster_does_not_end_the_turn() {
    let game = pressed(&[0, 1], Weapon::Thruster);
    let flying = until(game, |game| player(game).state == State::Thrusting);
    let up = play(flying, keys(Controls { up: true, ..Controls::NONE }), 30);
    assert_eq!((up.phase(), player(&up).state), (Phase::Running, State::Thrusting));
    let off = up.advance(&keys(FIRE));
    assert_eq!((off.phase(), player(&off).state), (Phase::Running, State::Falling));
    let down = until(off, |game| player(game).state == State::Aiming);
    assert_eq!((down.phase(), down.weapon()), (Phase::Running, Weapon::Thruster));
}
