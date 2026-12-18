//! How a character looks while it stands about, and the sounds of its hard contacts. Nothing in the game
//! depends on either, but the idle looks are picked by chance and the sounds take random numbers too,
//! so whoever follows the random numbers has to follow these.
//!
//! Rules: specs/08-bodies-after-the-shot.md, "Random draws".

use crate::character::State;
use crate::random::Random;

/// An animation that a character can show. Only the looks of standing matter here; all others are
/// [`Look::Other`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Standing,
    /// With little health left.
    StandingWeak,
    StandingSick,
    /// Played once before [`Look::StandingSick`].
    SickStart,
    /// One of the 13 looks a character picks by chance while it idles, numbered from 1.
    Idle(usize),
    HurtBig,
    HurtSmall,
    SickLook,
    Other,
}

/// One whole loop of a look's phase.
const LOOP: i32 = 65536;
/// One frame of the phase of a look that has as many pictures as it shows in a second.
const FRAME_OF_PHASE: i32 = 1310;
/// Near the end of its loop a standing look may give way to an idle one: in its last tenth.
const LAST_PART_OF_LOOP: i32 = 6553;
/// After an idle choice, the next one comes so many frames later at least, and up to 99 more.
const LEAST_LOOK_WAIT: i32 = 200;
const LOOK_WAIT_SPREAD: u32 = 100;
/// The idle looks by number: how many pictures, and how often they are chosen.
const IDLE_PICTURES: [i32; 13] = [11, 31, 29, 29, 19, 33, 29, 29, 54, 98, 60, 33, 39];
const IDLE_WEIGHTS: [i32; 13] = [50, 20, 50, 20, 20, 30, 50, 20, 30, 20, 5, 5, 5];
/// Hurt by more than this since its last idle choice, a character shows the big hurt look.
const SMALL_HURT: i32 = 25;
/// A hard contact is heard only above this speed, and then not again for so many frames.
const LOUD_CONTACT_SPEED: i32 = 196608;
const SOUND_WAIT: i32 = 12;
/// The dying look's phase grows so much a frame; when it passes the point of the cry, that takes a draw.
const DYING_PHASE_STEP: i32 = 764;
const DYING_CRY: i32 = 17245;

const NAMES: [(Look, &str); 8] = [
    (Look::Standing, "standing"),
    (Look::StandingWeak, "standing_weak"),
    (Look::StandingSick, "standing_sick"),
    (Look::SickStart, "sick_start"),
    (Look::HurtBig, "hurt_big"),
    (Look::HurtSmall, "hurt_small"),
    (Look::SickLook, "sick_look"),
    (Look::Other, "other"),
];
const IDLE_PREFIX: &str = "look_";

impl Look {
    /// The word of the cases.
    pub fn name(self) -> String {
        match self {
            Look::Idle(number) => format!("{IDLE_PREFIX}{number}"),
            _ => NAMES
                .iter()
                .find(|(look, _)| *look == self)
                .map_or("other", |(_, word)| word)
                .into(),
        }
    }

    pub fn named(word: &str) -> Option<Look> {
        if let Some(number) = word.strip_prefix(IDLE_PREFIX) {
            let number: usize = number.parse().ok()?;
            return (1..=IDLE_PICTURES.len()).contains(&number).then_some(Look::Idle(number));
        }
        NAMES.iter().find(|(_, known)| *known == word).map(|(look, _)| *look)
    }

    /// How many pictures it has, and how many of them it shows in a second.
    fn pictures(self) -> (i32, i32) {
        match self {
            Look::Standing => (39, 25),
            Look::StandingWeak | Look::StandingSick => (25, 25),
            Look::SickStart => (15, 25),
            Look::Idle(number) => {
                let rate = if number == 10 || number == 12 { 40 } else { 25 };
                (IDLE_PICTURES[number - 1], rate)
            }
            Look::HurtBig => (33, 25),
            Look::HurtSmall => (36, 25),
            Look::SickLook => (13, 25),
            // It never moves on.
            Look::Other => (1, 0),
        }
    }

    /// How far its phase moves on in a frame.
    fn step(self) -> i32 {
        let (pictures, rate) = self.pictures();
        FRAME_OF_PHASE * rate / pictures
    }

    fn is_standing(self) -> bool {
        matches!(self, Look::Standing | Look::StandingWeak | Look::StandingSick)
    }

    fn is_idle(self) -> bool {
        matches!(self, Look::Idle(_) | Look::HurtBig | Look::HurtSmall | Look::SickLook)
    }
}

/// The standing look that suits a character in this health.
pub fn standing_look(health: i32, sick_dose: i32) -> Look {
    if sick_dose != 0 {
        Look::StandingSick
    } else if health < 30 {
        Look::StandingWeak
    } else {
        Look::Standing
    }
}

/// What a character shows, and what it waits for before it shows or sounds anything new.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Looks {
    pub look: Look,
    /// The place in the look's loop, in 65536ths, and how many loops it has gone through.
    pub phase: i32,
    /// The looks that come next, one after the other.
    pub queue: Vec<Look>,
    /// Frames until the next idle look may be chosen.
    pub wait: i32,
    /// The damage of blasts since the last idle choice.
    pub hurt: i32,
    /// Frames until a hard contact can be heard again.
    pub sound_wait: i32,
}

/// What the character is about in its behaviour step, as far as its looks care.
#[derive(Clone, Copy, Debug)]
pub struct Bearing {
    /// The state after its flight.
    pub state: State,
    pub has_turn: bool,
    pub standing_look: Look,
}

impl Looks {
    /// A character that has just started to stand.
    pub fn standing(look: Look) -> Looks {
        let mut looks =
            Looks { look, phase: 0, queue: Vec::new(), wait: 0, hurt: 0, sound_wait: 0 };
        looks.start_standing(look);
        looks
    }

    /// The part of a character's behaviour step that comes before everything else.
    pub fn step(&mut self, bearing: Bearing, random: &mut Random, frame: i32) {
        let Bearing { state, has_turn, standing_look } = bearing;
        self.follow_state(state);
        let idles = matches!(state, State::Standing | State::Waiting) && !has_turn;
        if idles && self.look.is_standing() {
            self.check_idling(standing_look, random, frame);
        }
        self.move_on();
        self.sound_wait = (self.sound_wait - 1).max(0);
        if matches!(state, State::Standing | State::StopPause) {
            self.keep_standing(standing_look);
        }
    }

    /// Only standing and the states like it have the looks that are followed here. In any other state the
    /// character shows something else, from the moment it enters it.
    pub fn follow_state(&mut self, state: State) {
        if !matches!(state, State::Standing | State::StopPause | State::Waiting) {
            (self.look, self.phase) = (Look::Other, 0);
            self.queue.clear();
        }
    }

    /// A walk that ends shows the standing look at once.
    pub fn end_walk(&mut self, standing_look: Look) {
        self.start_standing(standing_look);
    }

    /// Blasts make a character show that it is hurt, when it next idles.
    pub fn take_hurt(&mut self, damage: i32) {
        self.hurt += damage;
    }

    /// A character of the tumbling group hits something at this speed (the sum of both). Returns whether
    /// that is heard, which takes a random number.
    pub fn hear_crash(&mut self, speed: i32) -> bool {
        let heard = speed > LOUD_CONTACT_SPEED && self.sound_wait == 0;
        if heard {
            self.sound_wait = SOUND_WAIT;
        }
        heard
    }

    /// Now and then the standing look gives way to another one, by chance.
    fn check_idling(&mut self, standing_look: Look, random: &mut Random, frame: i32) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        if LOOP - self.phase.rem_euclid(LOOP) > LAST_PART_OF_LOOP {
            return;
        }
        self.wait = ((random.draw(frame) % 65536) % LOOK_WAIT_SPREAD) as i32 + LEAST_LOOK_WAIT;
        let choices = self.choices();
        let share = (random.draw(frame) / 256) % 65536;
        let Some(chosen) = chosen_by_weight(&choices, share) else {
            return;
        };
        self.queue = vec![chosen, standing_look];
        if chosen == Look::SickLook {
            random.draw(frame);
        }
    }

    /// What may come instead of the standing look, and how often.
    fn choices(&mut self) -> Vec<(Look, i32)> {
        match self.look {
            Look::Standing if self.hurt != 0 => {
                let hurt = std::mem::take(&mut self.hurt);
                vec![(if hurt <= SMALL_HURT { Look::HurtSmall } else { Look::HurtBig }, 10)]
            }
            Look::Standing => (1..=IDLE_WEIGHTS.len())
                .map(|number| (Look::Idle(number), IDLE_WEIGHTS[number - 1]))
                .collect(),
            Look::StandingSick => vec![(Look::SickLook, 10)],
            _ => Vec::new(),
        }
    }

    /// The phase moves on, and at the end of a loop the next look of the queue takes over with what is
    /// left of the frame.
    fn move_on(&mut self) {
        let mut old = self.phase;
        self.phase = old + self.look.step();
        while !self.queue.is_empty() && self.has_ended_loop(old) {
            let (pictures, rate) = self.look.pictures();
            let time_left = (self.phase - old) * pictures / rate;
            self.look = self.queue.remove(0);
            let (pictures, rate) = self.look.pictures();
            (old, self.phase) = (0, time_left * rate / pictures);
            if time_left == 0 {
                break;
            }
        }
    }

    fn has_ended_loop(&self, old: i32) -> bool {
        self.phase / LOOP != old / LOOP
    }

    /// Whatever else a character showed gives way to the standing look once it stands, unless it is an
    /// idle look or the start of the sick one.
    fn keep_standing(&mut self, standing_look: Look) {
        let starts_sickness = self.look == Look::SickStart && standing_look == Look::StandingSick;
        if self.look != standing_look && !self.look.is_idle() && !starts_sickness {
            self.start_standing(standing_look);
        }
    }

    fn start_standing(&mut self, standing_look: Look) {
        (self.phase, self.queue) = (0, Vec::new());
        if standing_look == Look::StandingSick {
            self.look = Look::SickStart;
            self.queue.push(Look::StandingSick);
        } else {
            self.look = standing_look;
        }
    }
}

/// A character that stands somewhere outside of what is played, and only idles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outsider {
    /// How many of the characters in play take their behaviour steps before its own.
    pub before: usize,
    pub state: State,
    pub health: i32,
    pub sick_dose: i32,
    pub looks: Looks,
}

impl Outsider {
    pub fn bearing(&self) -> Bearing {
        let standing_look = standing_look(self.health, self.sick_dose);
        Bearing { state: self.state, has_turn: false, standing_look }
    }
}

/// Whether the dying look passes the point of its cry in this step, the so-manyth in dying.
pub fn cries_in_dying_step(steps: i32) -> bool {
    DYING_PHASE_STEP * (steps - 1) <= DYING_CRY && DYING_PHASE_STEP * steps > DYING_CRY
}

/// The first look whose running sum of weights is above `share`, in 65536ths of the whole sum.
fn chosen_by_weight(choices: &[(Look, i32)], share: u32) -> Option<Look> {
    let whole: i64 = choices.iter().map(|&(_, weight)| i64::from(weight)).sum();
    let mut sum = 0;
    choices.iter().find_map(|&(look, weight)| {
        sum += i64::from(weight);
        (i64::from(share) < sum * 65536 / whole).then_some(look)
    })
}

#[cfg(test)]
mod tests;
