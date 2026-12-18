use super::*;
use crate::character::State;

const NOTHING: Controls = Controls::NONE;

fn play(session: Session, controls: Controls, frames: usize) -> Session {
    (0..frames).fold(session, |session, _| session.advance(controls))
}

fn some_play() -> Session {
    let session = Session::begin(MapKind::Caves, 3);
    let session = play(session, Controls { right: true, ..NOTHING }, 30);
    let session = play(session, Controls { right: true, jumps: 2, ..NOTHING }, 1);
    let session = play(session, NOTHING, 40);
    let session = play(session, Controls { fire: true, ..NOTHING }, 1);
    let mut session = play(session, Controls { up: true, left: true, ..NOTHING }, 50);
    session.set_wind(Fixed::from_units(1872));
    session.select_weapon(Weapon::LAUNCHER);
    let session = play(session, Controls { fire: true, ..NOTHING }, 1);
    let session = play(session, NOTHING, 30);
    play(session, Controls { fire_release: true, ..NOTHING }, 1)
}

#[test]
fn a_replay_ends_where_the_session_did() {
    let session = some_play();
    let recording = Recording::parse(&session.recording()).unwrap();
    let replayed = recording.replay().unwrap();
    assert_eq!(replayed.world, session.world);
    assert_eq!(replayed.summary(), recording.end);
    assert_eq!(replayed.recording(), session.recording());
    assert_eq!(session.world.frame, 154);
}

#[test]
fn a_recording_lists_stretches_of_equal_keys() {
    let session = some_play();
    let text = session.recording();
    let stretches: Vec<&str> = text.lines().skip(5).take(5).collect();
    assert_eq!(stretches, ["30 right", "1 right jump jump", "40 -", "1 fire", "50 left up"]);
}

#[test]
fn every_rope_length_comes_back_from_its_recording() {
    let fire = Controls { fire: true, ..NOTHING };
    for reach in [462, 378, 336] {
        let mut session = some_play().with_rope_reach(Fixed::from_pixels(reach));
        assert_eq!((session.world.frame, session.weapon()), (0, Weapon::LAUNCHER));
        session.select_weapon(Weapon::Rope);
        let session = play(play(session, fire, 1), NOTHING, 2);
        assert_eq!(session.character().rope.shot.reach.pixel(), reach);

        let recording = Recording::parse(&session.recording()).unwrap();
        let replayed = recording.replay().unwrap();
        assert_eq!(replayed.world, session.world);
        assert_eq!(replayed.recording(), session.recording());
        assert!(session.recording().contains(&format!("\nrope {reach}\n")));
        assert_eq!(session.restarted().world.rules.rope.reach.pixel(), reach);
    }
}

#[test]
fn a_restart_goes_back_to_the_first_frame() {
    let mut fresh = Session::begin(MapKind::Caves, 3);
    fresh.select_weapon(Weapon::LAUNCHER);
    fresh.set_wind(Fixed::from_units(1872));
    assert_eq!(some_play().restarted().recording(), fresh.recording());
}

#[test]
fn the_launcher_digs_holes_and_hurts_targets() {
    let fire = Controls { fire: true, ..NOTHING };
    let release = Controls { fire_release: true, ..NOTHING };
    let down = Controls { down: true, ..NOTHING };
    let mut session = Session::begin(MapKind::Practice, 0);
    session.select_weapon(Weapon::LAUNCHER);
    session.set_wind(Fixed::from_units(-1872));
    // One target stands where the shot will hit, right in front of the player.
    let place = session.character().position.offset_pixels(60, 0);
    session.world.character_mut(1).position = place;
    let session = play(session, down, 5);
    let session = play(session, fire, 1);
    assert!(!session.clone().restarted().character().weapon_in_use);
    let mut session = play(play(session, NOTHING, 20), release, 1);
    session.select_weapon(Weapon::Rope);
    assert_eq!(session.weapon(), Weapon::LAUNCHER, "the player is busy");
    let session = play(session, NOTHING, 60);
    assert!(session.world.character(1).health < 100);
    assert_ne!(check_land(&session.world.land), session.start.land_check);
    assert_ne!(session.character().state, State::AfterShot);

    let restarted = session.restarted();
    assert_eq!(check_land(&restarted.world.land), restarted.start.land_check);
    assert_eq!((restarted.weapon(), restarted.wind().units()), (Weapon::LAUNCHER, -1872));
    let lines: Vec<String> = restarted.recording().lines().map(String::from).collect();
    assert_eq!(lines[4..7], ["rope 462", "weapon launcher", "wind -1872"]);
}

#[test]
fn a_session_is_over_in_the_water() {
    let mut session = Session::begin(MapKind::Practice, 0);
    session.world.character_mut(0).position = Vector::ZERO.offset_pixels(830, 500);
    session.world.character_mut(0).state = State::Falling;
    let session = play(session, NOTHING, 100);
    assert_eq!(session.character().state, State::Drowning);
    assert!(!session.is_over());
    let session = play(session, NOTHING, 200);
    assert!(session.is_over());
    let frame = session.world.frame;
    assert_eq!(play(session, NOTHING, 5).world.frame, frame);
}

#[test]
fn the_dead_go_one_by_one_before_the_next_shot() {
    let mut session = Session::begin(MapKind::Practice, 0);
    session.select_weapon(Weapon::LAUNCHER);
    // The second and the third character have no health left, and the third is further left.
    for (number, distance) in [(1, 300), (2, 250)] {
        let place = session.character().position.offset_pixels(distance, 0);
        let character = session.world.character_mut(number);
        (character.position, character.health, character.state) = (place, 0, State::Falling);
    }
    session.has_shot = true;
    let mut deaths = Vec::new();
    let mut session = play(session, NOTHING, 1);
    while session.has_shot {
        let before = session.clone();
        session = play(session, NOTHING, 1);
        let is_present = |session: &Session, number| session.world.bodies.is_present(number);
        let dies = |number: &usize| is_present(&before, *number) && !is_present(&session, *number);
        deaths.extend((1..=2).filter(dies));
        assert!(session.has_shot || session.world.is_settled());
        assert!(session.world.frame < 1000);
    }
    assert_eq!(deaths, [2, 1]);
    assert_eq!(session.world.bodies.graves().count(), 2);
    let fire = Controls { fire: true, ..NOTHING };
    assert_eq!(play(session, fire, 1).character().state, State::Charging);
}

#[test]
fn a_session_is_over_after_the_death_of_the_player() {
    let mut session = Session::begin(MapKind::Practice, 0);
    session.world.character_mut(0).health = 0;
    let session = play(session, NOTHING, 87);
    assert!(!session.world.bodies.is_present(0) && !session.is_over());
    let session = play(session, NOTHING, 200);
    assert!(session.is_over());
}

#[test]
fn damaged_recordings_are_refused() {
    let text = some_play().recording();
    let damaged = |from: &str, to: &str| {
        let recording = Recording::parse(&text.replacen(from, to, 1));
        recording.and_then(|recording| recording.replay()).is_err()
    };
    assert!(!damaged("", ""));
    assert!(damaged("loam recording 16", "loam recording 15"));
    assert!(damaged("rope 462", "rope long"));
    assert!(damaged("rope 462", "rope 0"));
    assert!(damaged("map caves 3", "map caves 4"));
    assert!(damaged("map caves", "map moon"));
    assert!(damaged("40 -", "40 sing"));
    assert!(damaged("40 -", "many -"));
    assert!(damaged("40 -", "weapon spoon"));
    assert!(damaged("40 -", "wind strong"));
    assert!(damaged("40 -", "throw 3 sideways"));
    assert!(damaged("40 -", "1 target 3"));
    assert!(damaged("40 -", "1 strike up"));
    assert!(damaged("end frame", "frame"));
}

/// A use of every weapon that needs a setting, each with its setting, from one place.
fn every_setting_used() -> Session {
    let fire = Controls { fire: true, ..NOTHING };
    let mut session = Session::begin(MapKind::Caves, 3);
    let here = session.character().position;
    let point = |right: i32, up: i32| Some(here.offset_pixels(right, -up));
    session.set_throw_settings(ThrowSettings { fuse_seconds: 2, bounces_high: true });
    session.select_weapon(Weapon::BOUNCER);
    let mut session = play(play(session, fire, 1), NOTHING, 200);
    session.select_weapon(Weapon::Beam);
    let beam = Controls { target: point(30, 20), beam_picture: Some(3), ..NOTHING };
    let mut session = play(play(play(session, beam, 1), fire, 1), NOTHING, 60);
    session.select_weapon(Weapon::Strike(crate::strike::BOMB_STRIKE));
    let strike =
        Controls { target: point(-60, 0), strike_direction: Some(Facing::Left), ..NOTHING };
    let mut session = play(play(session, strike, 1), NOTHING, 300);
    session.select_weapon(Weapon::Thrown(crate::weapon_record::HERD_WALKER));
    let herd = Controls { herd_size: Some(2), ..fire };
    play(play(session, herd, 1), NOTHING, 100)
}

#[test]
fn every_setting_comes_back_from_the_recording() {
    let session = every_setting_used();
    let text = session.recording();
    for words in ["throw 2 high", "weapon beam", "beam 3", "strike left", "herd 2", "target "] {
        assert!(text.contains(words), "{words:?} is not in the recording");
    }
    let replayed = Recording::parse(&text).unwrap().replay().unwrap();
    assert_eq!(replayed.world, session.world);
    assert_eq!(replayed.recording(), text);
}

#[test]
fn every_weapon_on_offer_has_a_name_of_its_own() {
    let all = arsenal::arsenal();
    for armament in &all {
        assert_eq!(arsenal::named(armament.name), Some(armament.weapon), "{}", armament.name);
        let mut session = Session::begin(MapKind::Caves, 3);
        session.select_weapon(armament.weapon);
        let session = play(session, NOTHING, 1);
        let replayed = Recording::parse(&session.recording()).unwrap().replay().unwrap();
        assert_eq!(replayed.weapon(), armament.weapon);
    }
    let mut names: Vec<&str> = all.iter().map(|armament| armament.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), all.len());
}

#[test]
fn only_the_rope_the_launcher_and_the_bouncer_are_proven() {
    let proven: Vec<Weapon> = arsenal::arsenal()
        .into_iter()
        .filter(|armament| armament.proof == arsenal::Proof::Proven)
        .map(|armament| armament.weapon)
        .collect();
    assert_eq!(proven, [Weapon::Rope, Weapon::LAUNCHER, Weapon::BOUNCER]);
}

#[test]
fn each_weapon_asks_for_the_settings_it_goes_by() {
    use arsenal::{needs, Needs};
    let bouncer = Needs { fuse: true, bounce: true, ..Needs::default() };
    assert_eq!(needs(Weapon::BOUNCER), bouncer);
    assert_eq!(needs(Weapon::LAUNCHER), Needs::default());
    assert_eq!(needs(Weapon::JumpTo), Needs { target: true, ..Needs::default() });
    let beam = Needs { target: true, beam_shape: true, ..Needs::default() };
    assert_eq!(needs(Weapon::Beam), beam);
    let strike = Needs { target: true, strike_direction: true, ..Needs::default() };
    assert_eq!(needs(Weapon::Strike(crate::strike::FIRE_STRIKE)), strike);
    let herd = Weapon::Thrown(crate::weapon_record::HERD_WALKER);
    assert_eq!(needs(herd), Needs { herd_size: true, ..Needs::default() });
    let seeker = Weapon::Thrown(crate::weapon_record::SEEKING_SHOT);
    assert_eq!(needs(seeker), Needs { target: true, ..Needs::default() });
}

#[test]
fn a_gun_is_full_again_once_its_use_is_over() {
    let fire = Controls { fire: true, ..NOTHING };
    let mut session = Session::begin(MapKind::Caves, 3);
    session.select_weapon(Weapon::TwinGun);
    let session = play(session, NOTHING, 2);
    assert_eq!(session.character().shots_left, 2);
    let session = play(play(play(session, fire, 1), NOTHING, 80), fire, 1);
    let session = play(session, NOTHING, 200);
    assert!(!session.character().weapon_in_use);
    assert_eq!(play(session, NOTHING, 1).character().shots_left, 2);
}

#[test]
fn the_practice_map_has_shapes_for_beams_and_cuts() {
    let session = Session::begin(MapKind::Caves, 3);
    assert_eq!(session.world.rules.beam_pictures.len(), 5);
    assert_eq!(super::BEAM_COUNT, 5, "known before a session begins");
    assert_eq!(session.world.rules.cut_pictures.len(), 8);
}
