//! From keys going down and up to what the player asks for in a frame.

use loam::{Character, Controls, State};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Enter,
    BackJump,
    Space,
}

impl Key {
    /// In the order in which the page's script numbers them.
    const ALL: [Key; 7] =
        [Key::Left, Key::Right, Key::Up, Key::Down, Key::Enter, Key::BackJump, Key::Space];

    pub fn numbered(number: u32) -> Option<Key> {
        Key::ALL.get(number as usize).copied()
    }

    /// The key acts once, when it goes down, however long it is held.
    fn acts_once(self) -> bool {
        matches!(self, Key::Enter | Key::BackJump | Key::Space)
    }
}

/// What the player is doing decides what the keys that act once mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    /// On the ground, or in the air without a rope.
    Free,
    Hanging,
    /// No key that acts once does anything until the weapon has been used.
    UsingWeapon,
}

impl From<&Character> for Player {
    fn from(character: &Character) -> Player {
        match character.state {
            _ if character.weapon_in_use => Player::UsingWeapon,
            State::Rope => Player::Hanging,
            _ => Player::Free,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Press(Key),
    ReleaseSpace,
}

#[derive(Clone, Debug, Default)]
pub struct Keyboard {
    held: [bool; Key::ALL.len()],
    /// The direction keys that went down since the last frame.
    tapped: [bool; Key::ALL.len()],
    /// What the game has not been told yet, oldest first.
    actions: VecDeque<Action>,
}

impl Keyboard {
    /// Computers repeat a key that stays down. Those repeats are not presses.
    pub fn press(&mut self, key: Key) {
        if self.held[key as usize] {
            return;
        }
        self.held[key as usize] = true;
        if key.acts_once() {
            self.actions.push_back(Action::Press(key));
        } else {
            self.tapped[key as usize] = true;
        }
    }

    pub fn release(&mut self, key: Key) {
        if key == Key::Space && self.held[key as usize] {
            self.actions.push_back(Action::ReleaseSpace);
        }
        self.held[key as usize] = false;
    }

    pub fn release_all(&mut self) {
        Key::ALL.into_iter().for_each(|key| self.release(key));
    }

    /// The controls for the next frame.
    ///
    /// What a press means depends on what the player is doing. One press may change
    /// that for the next, so a frame gets only one of them.
    pub fn next_controls(&mut self, player: Player) -> Controls {
        let tapped = std::mem::take(&mut self.tapped);
        // A key that was only tapped between two frames still counts as held for one.
        let held = |key: Key| self.held[key as usize] || tapped[key as usize];
        let mut controls = Controls {
            left: held(Key::Left),
            right: held(Key::Right),
            up: held(Key::Up),
            down: held(Key::Down),
            ..Controls::default()
        };
        match (self.actions.pop_front(), player) {
            (Some(Action::ReleaseSpace), _) => controls.fire_release = true,
            (Some(Action::Press(Key::BackJump)), Player::Free | Player::Hanging) => {
                controls.back_jumps = 1;
            }
            (Some(Action::Press(Key::Space)), Player::Free)
            | (Some(Action::Press(Key::Enter)), Player::Hanging) => controls.fire = true,
            (Some(Action::Press(Key::Enter)), Player::Free)
            | (Some(Action::Press(Key::Space)), Player::Hanging) => controls.jumps = 1,
            _ => {}
        }
        controls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JUMP: Controls = Controls { jumps: 1, ..NOTHING };
    const FIRE: Controls = Controls { fire: true, ..NOTHING };
    const RELEASE: Controls = Controls { fire_release: true, ..NOTHING };
    const NOTHING: Controls = Controls::NONE;

    #[test]
    fn direction_keys_count_while_they_are_down() {
        let mut keyboard = Keyboard::default();
        keyboard.press(Key::Left);
        let left = Controls { left: true, ..NOTHING };
        assert_eq!([(); 3].map(|_| keyboard.next_controls(Player::Free)), [left; 3]);
        keyboard.release(Key::Left);
        assert_eq!(keyboard.next_controls(Player::Free), NOTHING);
    }

    #[test]
    fn a_short_tap_is_not_lost() {
        let mut keyboard = Keyboard::default();
        keyboard.press(Key::Up);
        keyboard.release(Key::Up);
        assert!(keyboard.next_controls(Player::Free).up);
        assert!(!keyboard.next_controls(Player::Free).up);
    }

    #[test]
    fn space_and_enter_change_places_on_the_rope() {
        let pressed = |key, player| {
            let mut keyboard = Keyboard::default();
            keyboard.press(key);
            keyboard.next_controls(player)
        };
        let pressed_by_each = |key| {
            [Player::Free, Player::Hanging, Player::UsingWeapon].map(|player| pressed(key, player))
        };
        assert_eq!(pressed_by_each(Key::Space), [FIRE, JUMP, NOTHING]);
        assert_eq!(pressed_by_each(Key::Enter), [JUMP, FIRE, NOTHING]);
    }

    #[test]
    fn a_weapon_in_use_still_hears_the_key_go_up() {
        let mut keyboard = Keyboard::default();
        keyboard.press(Key::Space);
        assert_eq!(keyboard.next_controls(Player::Free), FIRE);
        keyboard.press(Key::Enter);
        keyboard.press(Key::BackJump);
        keyboard.release(Key::Space);
        let next = [(); 3].map(|_| keyboard.next_controls(Player::UsingWeapon));
        assert_eq!(next, [NOTHING, NOTHING, RELEASE]);
    }

    #[test]
    fn the_press_that_lets_go_does_not_fire_as_well() {
        let mut keyboard = Keyboard::default();
        keyboard.press(Key::Space);
        assert_eq!(keyboard.next_controls(Player::Hanging), JUMP);
        // The computer repeats the key, which is still down.
        keyboard.press(Key::Space);
        assert_eq!(keyboard.next_controls(Player::Free), NOTHING);
        keyboard.release(Key::Space);
        keyboard.press(Key::Space);
        assert_eq!([(); 3].map(|_| keyboard.next_controls(Player::Free)), [RELEASE, FIRE, NOTHING]);
    }

    #[test]
    fn two_quick_presses_take_two_frames() {
        let mut keyboard = Keyboard::default();
        for _ in 0..2 {
            keyboard.press(Key::Space);
            keyboard.release(Key::Space);
        }
        assert_eq!(keyboard.next_controls(Player::Hanging), JUMP);
        assert_eq!(
            [(); 4].map(|_| keyboard.next_controls(Player::Free)),
            [RELEASE, FIRE, RELEASE, NOTHING]
        );
    }

    #[test]
    fn a_window_that_loses_the_keys_releases_them() {
        let mut keyboard = Keyboard::default();
        keyboard.press(Key::Space);
        keyboard.press(Key::Right);
        assert_eq!(keyboard.next_controls(Player::Free), Controls { right: true, ..FIRE });
        keyboard.release_all();
        assert_eq!([(); 2].map(|_| keyboard.next_controls(Player::Free)), [RELEASE, NOTHING]);
    }
}
