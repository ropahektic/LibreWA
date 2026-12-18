use super::*;

fn standing_at(phase: i32) -> Looks {
    Looks { phase, ..Looks::standing(Look::Standing) }
}

fn idling(looks: &mut Looks, standing_look: Look, random: &mut Random) {
    let bearing = Bearing { state: State::Standing, has_turn: false, standing_look };
    looks.step(bearing, random, 900);
}

#[test]
fn each_look_moves_on_by_its_pictures_and_their_rate() {
    // 1310 * 25 / 39, as recorded, and 1310 for the looks of 25 pictures.
    assert_eq!(
        [Look::Standing, Look::StandingWeak, Look::Idle(10)].map(Look::step),
        [839, 1310, 534]
    );
    let mut looks = standing_at(235759);
    idling(&mut looks, Look::Standing, &mut Random::default());
    assert_eq!((looks.look, looks.phase), (Look::Standing, 236598));
}

#[test]
fn at_the_end_of_a_loop_the_next_look_takes_over_with_the_rest_of_the_frame() {
    // The example of 08: t = 839 * 39 / 25 = 1308, and look_4 starts at 1308 * 25 / 29.
    let mut looks = Looks { queue: vec![Look::Idle(4), Look::Standing], ..standing_at(196326) };
    looks.move_on();
    assert_eq!((looks.look, looks.phase, looks.queue), (Look::Idle(4), 1127, vec![Look::Standing]));
    // Without a loop end it stays.
    let mut looks = Looks { queue: vec![Look::Idle(4)], ..standing_at(1000) };
    looks.move_on();
    assert_eq!((looks.look, looks.phase), (Look::Standing, 1839));
}

#[test]
fn a_character_without_the_turn_picks_an_idle_look_near_the_end_of_a_loop() {
    // Far from the end of the loop nothing is drawn, and a wait only counts down.
    let mut random = Random::after(77);
    let mut looks = standing_at(65536 * 3 + 1000);
    idling(&mut looks, Look::Standing, &mut random);
    assert_eq!(random, Random::after(77));
    let mut waiting = Looks { wait: 5, ..standing_at(65536 - 100) };
    idling(&mut waiting, Look::Standing, &mut random);
    assert_eq!((waiting.wait, random), (4, Random::after(77)));

    let mut looks = standing_at(65536 - 6553);
    let mut drawn = random;
    idling(&mut looks, Look::Standing, &mut random);
    let wait = (drawn.draw(900) % 65536 % 100) as i32 + 200;
    let share = (drawn.draw(900) / 256) % 65536;
    let chosen = chosen_by_weight(&looks_and_weights(), share).unwrap();
    assert_eq!((looks.wait, random), (wait, drawn));
    // It comes once the standing look has ended its loop.
    assert_eq!((looks.look, looks.queue), (Look::Standing, vec![chosen, Look::Standing]));
}

fn looks_and_weights() -> Vec<(Look, i32)> {
    (1..=13).map(|number| (Look::Idle(number), IDLE_WEIGHTS[number - 1])).collect()
}

#[test]
fn the_choice_goes_by_the_running_sum_of_the_weights() {
    let choices = looks_and_weights();
    // The weights add up to 325: the first look takes the shares below 50 * 65536 / 325, rounded down.
    assert_eq!(chosen_by_weight(&choices, 10081), Some(Look::Idle(1)));
    assert_eq!(chosen_by_weight(&choices, 10082), Some(Look::Idle(2)));
    assert_eq!(chosen_by_weight(&choices, 65535), Some(Look::Idle(13)));
    assert_eq!(chosen_by_weight(&[], 0), None);
}

#[test]
fn hurt_sickness_and_weakness_change_the_choice() {
    let near_end = 65536 - 10;
    let mut hurt = Looks { hurt: 26, ..standing_at(near_end) };
    idling(&mut hurt, Look::Standing, &mut Random::default());
    assert_eq!((hurt.look, hurt.hurt), (Look::HurtBig, 0));
    let mut a_little = Looks { hurt: 25, ..standing_at(near_end) };
    idling(&mut a_little, Look::Standing, &mut Random::default());
    assert_eq!(a_little.look, Look::HurtSmall);

    // The sick look takes one more draw, and the weak one takes both draws for nothing.
    let mut random = Random::default();
    let mut sick = Looks { look: Look::StandingSick, ..standing_at(near_end) };
    idling(&mut sick, Look::StandingSick, &mut random);
    assert_eq!((sick.look, sick.queue.clone()), (Look::SickLook, vec![Look::StandingSick]));
    let mut drawn = Random::default();
    drawn.skip(3, 900);
    assert_eq!(random, drawn);
    let mut random = Random::default();
    let mut weak = Looks { look: Look::StandingWeak, ..standing_at(near_end) };
    idling(&mut weak, Look::StandingWeak, &mut random);
    assert_eq!((weak.look, weak.queue.len(), weak.wait > 0), (Look::StandingWeak, 0, true));
    let mut drawn = Random::default();
    drawn.skip(2, 900);
    assert_eq!(random, drawn);
}

#[test]
fn whoever_has_the_turn_or_does_something_else_does_not_idle() {
    let mut random = Random::default();
    let mut shooter = Looks { wait: 3, ..standing_at(65536 - 10) };
    let bearing = Bearing { state: State::Standing, has_turn: true, standing_look: Look::Standing };
    shooter.step(bearing, &mut random, 900);
    assert_eq!((shooter.wait, random), (3, Random::default()));

    let mut jumper = Looks { wait: 3, sound_wait: 4, ..standing_at(5000) };
    let bearing = Bearing { state: State::Jumping, has_turn: false, standing_look: Look::Standing };
    jumper.step(bearing, &mut random, 900);
    assert_eq!((jumper.look, jumper.phase, jumper.wait, jumper.sound_wait), (Look::Other, 0, 3, 3));
}

#[test]
fn back_on_its_feet_a_character_starts_its_standing_look_from_the_beginning() {
    let mut looks = Looks { look: Look::Other, phase: 0, ..standing_at(0) };
    idling(&mut looks, Look::Standing, &mut Random::default());
    assert_eq!((looks.look, looks.phase), (Look::Standing, 0));
    // The sick one begins with its start.
    let mut looks = Looks { look: Look::Standing, ..standing_at(0) };
    idling(&mut looks, Look::StandingSick, &mut Random::default());
    assert_eq!((looks.look, looks.queue), (Look::SickStart, vec![Look::StandingSick]));
    // An idle look plays to its end.
    let mut looks = Looks { look: Look::Idle(3), ..standing_at(100) };
    idling(&mut looks, Look::Standing, &mut Random::default());
    assert_eq!(looks.look, Look::Idle(3));
}

#[test]
fn a_hard_crash_is_heard_and_then_not_again_for_12_frames() {
    let mut looks = standing_at(0);
    assert!(!looks.hear_crash(196608));
    assert!(looks.hear_crash(196609));
    assert_eq!(looks.sound_wait, 12);
    assert!(!looks.hear_crash(500000));
}

#[test]
fn the_dying_cry_comes_in_the_23rd_step_of_dying() {
    assert_eq!((1..100).filter(|&steps| cries_in_dying_step(steps)).collect::<Vec<_>>(), [23]);
}

#[test]
fn looks_have_the_words_of_the_cases() {
    for look in [Look::Standing, Look::SickStart, Look::Idle(1), Look::Idle(13), Look::HurtBig] {
        assert_eq!(Look::named(&look.name()), Some(look));
    }
    assert_eq!(Look::Idle(7).name(), "look_7");
    assert_eq!([Look::named("look_14"), Look::named("look_0"), Look::named("smile")], [None; 3]);
}
