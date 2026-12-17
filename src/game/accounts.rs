//! What a turn leaves to deal with once the world is still: damage that is not shown yet, and characters
//! without health that have yet to die.
//!
//! Rules: specs/09-turn.md, part 4; who dies first in 08.

use crate::world::World;

/// For so long everybody can look at what the damage was. Nothing shortens it.
const FRAMES_OF_DISPLAY: i32 = 100;

/// What was dealt with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Damage,
    Death,
    /// There is nothing left to do.
    Nothing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accounts {
    /// By the number of the character.
    shown_health: Vec<i32>,
    /// The character that begins to die in the next frame.
    next_death: Option<usize>,
}

impl Accounts {
    pub fn of(world: &World) -> Accounts {
        Accounts { shown_health: health_of_all(world), next_death: None }
    }

    pub fn shown_health(&self, number: usize) -> i32 {
        self.shown_health[number]
    }

    pub fn next_death(&self) -> Option<usize> {
        self.next_death
    }

    /// It has begun.
    pub fn forget_next_death(&mut self) {
        self.next_death = None;
    }

    pub fn are_open(&self, world: &World) -> bool {
        self.shown_health != health_of_all(world) || world.next_to_die().is_some()
    }

    /// Takes one step: all damage at once, then one death after the other. Each of them keeps the world
    /// busy, so that the next step has to wait until it is over.
    pub fn settle_next(&mut self, world: &mut World) -> Work {
        let health = health_of_all(world);
        if self.shown_health != health {
            self.shown_health = health;
            world.hold_for(FRAMES_OF_DISPLAY);
            return Work::Damage;
        }
        self.next_death = world.next_to_die();
        if self.next_death.is_some() {
            Work::Death
        } else {
            Work::Nothing
        }
    }
}

fn health_of_all(world: &World) -> Vec<i32> {
    world.characters().map(|character| character.health).collect()
}
