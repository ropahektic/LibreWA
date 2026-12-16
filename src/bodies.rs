//! Who and what is in the world, in two orders: one in which everything moves, and one in which
//! characters act.
//!
//! Rules: specs/08-bodies-after-the-shot.md.

use crate::character::{Character, Group};
use crate::grave::Grave;
use crate::obstacles::Bystander;
use crate::projectile::Projectile;
use crate::vector::Vector;

/// One place in the order in which bodies move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    /// The character with this number.
    Character(usize),
    Projectile(Projectile),
    Grave(Grave),
    /// What was here has moved to the end or has left the world. Such places close up at the end
    /// of the frame.
    Empty,
}

/// Where a character is in the list that is put into the world from elsewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    BeforeProjectiles,
    BehindProjectiles,
    /// No longer in the world; only its number is still taken.
    Gone,
}

/// A character keeps its number for the whole game, and characters act in the order of their
/// numbers. The order in which bodies move is the list, and that changes: whoever enters another
/// group of states (see [`crate::character::Group`]) goes to its end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bodies {
    pub(crate) characters: Vec<Character>,
    /// New bodies go to the end. A character that is not listed is no longer in the world.
    pub(crate) list: Vec<Body>,
    /// Graves keep their numbers too, also after one of them is gone.
    graves_made: usize,
}

impl Bodies {
    /// At first, characters move in the order of their numbers too.
    pub fn new(characters: Vec<Character>) -> Bodies {
        let list = (0..characters.len()).map(Body::Character).collect();
        let mut bodies = Bodies { characters, list, graves_made: 0 };
        bodies.close_gaps();
        bodies
    }

    /// Characters whose places are known from elsewhere.
    pub fn with_places(
        characters: Vec<Character>,
        standing: impl Fn(usize) -> Standing,
        projectiles: impl IntoIterator<Item = Projectile>,
    ) -> Bodies {
        let listed = |wanted| {
            let numbers = 0..characters.len();
            numbers.filter(|&number| standing(number) == wanted).map(Body::Character).collect()
        };
        let mut list: Vec<Body> = listed(Standing::BeforeProjectiles);
        list.extend(projectiles.into_iter().map(Body::Projectile));
        let behind: Vec<Body> = listed(Standing::BehindProjectiles);
        list.extend(behind);
        let mut bodies = Bodies { characters, list, graves_made: 0 };
        bodies.sort_by_place();
        bodies
    }

    /// The same bodies and these graves, each in its own place, out of as many as were ever `made`.
    pub fn with_graves(mut self, mut graves: Vec<Grave>, made: usize) -> Bodies {
        graves.sort_by_key(|grave| grave.list_position);
        for grave in graves {
            let index = (grave.list_position - 1).clamp(0, self.list.len() as i32);
            self.list.insert(index as usize, Body::Grave(grave));
        }
        self.graves_made = made;
        self
    }

    /// Puts the characters in order after they have been given other places. Each of them stays on
    /// its side of everything else.
    pub fn sort_by_place(&mut self) {
        let Bodies { characters, list, .. } = self;
        for neighbours in list.split_mut(|body| !matches!(body, Body::Character(_))) {
            neighbours.sort_by_key(|body| match body {
                Body::Character(number) => characters[*number].list_position,
                _ => 0,
            });
        }
    }

    /// Sends a character to the end of the list if it has entered another group of states. This has
    /// to happen before anybody else does anything, as the first to change is the first in line.
    pub(crate) fn regroup(&mut self, number: usize) {
        if !std::mem::take(&mut self.characters[number].changed_group) {
            return;
        }
        let new_place = self.next_place();
        self.remove_character(number);
        self.characters[number].list_position = new_place;
        self.list.push(Body::Character(number));
    }

    /// Characters that came with places of their own may have gaps between them, for bodies that
    /// nobody told about.
    fn next_place(&self) -> i32 {
        let known = self.list.iter().filter_map(|body| match body {
            Body::Character(number) => Some(self.characters[*number].list_position),
            Body::Grave(grave) => Some(grave.list_position),
            _ => None,
        });
        known.max().unwrap_or(0).max(self.list.len() as i32) + 1
    }

    /// Takes a character out of the world. Its place stays empty for the rest of the frame.
    pub(crate) fn remove_character(&mut self, number: usize) {
        if let Some(index) = self.index_of(number) {
            self.list[index] = Body::Empty;
        }
    }

    /// The end of a frame: everybody moves up to fill the empty places.
    pub(crate) fn close_gaps(&mut self) {
        self.list.retain(|body| *body != Body::Empty);
        for (place, body) in (1..).zip(&mut self.list) {
            match body {
                Body::Character(number) => self.characters[*number].list_position = place,
                Body::Grave(grave) => grave.list_position = place,
                _ => {}
            }
        }
    }

    /// All characters in the order of their numbers, also those that are no longer in the world.
    pub fn characters(&self) -> impl Iterator<Item = &Character> {
        self.characters.iter()
    }

    pub fn projectiles(&self) -> impl Iterator<Item = &Projectile> {
        self.list.iter().filter_map(|body| match body {
            Body::Projectile(projectile) => Some(projectile),
            _ => None,
        })
    }

    fn index_of(&self, number: usize) -> Option<usize> {
        self.list
            .iter()
            .position(|body| matches!(body, Body::Character(listed) if *listed == number))
    }

    pub fn is_present(&self, number: usize) -> bool {
        self.index_of(number).is_some()
    }

    /// Where the character with this number is in the list.
    pub fn standing(&self, number: usize) -> Standing {
        let Some(index) = self.index_of(number) else {
            return Standing::Gone;
        };
        if self.list[..index].iter().any(|body| matches!(body, Body::Projectile(_))) {
            Standing::BehindProjectiles
        } else {
            Standing::BeforeProjectiles
        }
    }

    pub fn graves(&self) -> impl Iterator<Item = &Grave> {
        self.list.iter().filter_map(|body| match body {
            Body::Grave(grave) => Some(grave),
            _ => None,
        })
    }

    pub(crate) fn graves_mut(&mut self) -> impl Iterator<Item = &mut Grave> {
        self.list.iter_mut().filter_map(|body| match body {
            Body::Grave(grave) => Some(grave),
            _ => None,
        })
    }

    /// How many graves there have been, with those that are gone.
    pub fn graves_made(&self) -> usize {
        self.graves_made
    }

    /// Puts a new grave where somebody of this team has died.
    pub(crate) fn add_grave(&mut self, place: Vector, team: usize) {
        let grave = Grave::rising_from(place, self.graves_made);
        let list_position = self.next_place();
        self.list.push(Body::Grave(Grave { team, list_position, ..grave }));
        self.graves_made += 1;
    }

    pub(crate) fn add_projectile(&mut self, projectile: Projectile) {
        self.list.push(Body::Projectile(projectile));
    }

    /// Goes on without the projectiles, for a world that is to hold nothing but characters.
    pub fn forget_projectiles(&mut self) {
        self.list.retain(|body| !matches!(body, Body::Projectile(_)));
    }

    /// Tells a grave its place, if it is known from elsewhere.
    pub fn set_grave_place(&mut self, number: usize, list_position: i32) {
        if let Some(grave) = self.graves_mut().find(|grave| grave.number == number) {
            grave.list_position = list_position;
        }
    }

    /// The teams in the order in which they act, also those that have nobody left.
    pub(crate) fn teams(&self) -> Vec<usize> {
        let mut teams: Vec<usize> =
            self.characters.iter().map(|character| character.team).collect();
        teams.sort_unstable();
        teams.dedup();
        teams
    }

    /// The numbers of the characters in the world, in the order in which they act.
    pub(crate) fn acting(&self) -> Vec<usize> {
        (0..self.characters.len()).filter(|&number| self.is_present(number)).collect()
    }

    /// Whom the character with this number can run into.
    pub(crate) fn bystanders(&self, number: usize) -> Vec<Bystander> {
        let solid = |body: &Body| match *body {
            Body::Character(other) if other != number => {
                let Character { state, position, .. } = self.characters[other];
                (state.group() == Group::Solid).then_some(Bystander { number: other, position })
            }
            _ => None,
        };
        self.list.iter().filter_map(solid).collect()
    }

    /// Two different characters at once.
    pub(crate) fn pair_mut(
        &mut self,
        one: usize,
        other: usize,
    ) -> (&mut Character, &mut Character) {
        let [one, other] =
            self.characters.get_disjoint_mut([one, other]).expect("these are two characters");
        (one, other)
    }

    /// Where the characters in the world are, for a projectile to run into.
    pub(crate) fn character_positions(&self) -> Vec<Vector> {
        let place_of = |body: &Body| match body {
            Body::Character(number) => Some(self.characters[*number].position),
            _ => None,
        };
        self.list.iter().filter_map(place_of).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Facing, State};

    fn in_place(list_position: i32) -> Character {
        let place = Vector::ZERO.offset_pixels(list_position, 0);
        Character { list_position, ..Character::standing_at(place, Facing::Right) }
    }

    fn projectile() -> Projectile {
        Projectile::launch(Vector::ZERO, Vector::ZERO)
    }

    /// The numbers of the characters in the order of the list, with -1 for a projectile.
    fn order(bodies: &Bodies) -> Vec<i32> {
        let shown = |body: &Body| match body {
            Body::Character(number) => Some(*number as i32),
            Body::Projectile(_) => Some(-1),
            _ => None,
        };
        bodies.list.iter().filter_map(shown).collect()
    }

    #[test]
    fn characters_keep_their_numbers_whatever_their_places() {
        let characters = [7, 2, 5, 9, 8].map(in_place).to_vec();
        let standing = |number| match number {
            2 => Standing::Gone,
            3 | 4 => Standing::BehindProjectiles,
            _ => Standing::BeforeProjectiles,
        };
        let mut bodies = Bodies::with_places(characters, standing, [projectile()]);
        assert_eq!(order(&bodies), [1, 0, -1, 4, 3]);
        assert_eq!(bodies.acting(), [0, 1, 3, 4]);
        assert!((0..5).all(|number| bodies.standing(number) == standing(number)));

        bodies.characters[1].list_position = 8;
        bodies.sort_by_place();
        assert_eq!(order(&bodies), [0, 1, -1, 4, 3]);
    }

    #[test]
    fn only_a_change_of_group_moves_a_character_to_the_end() {
        let mut bodies = Bodies::new([0; 3].map(in_place).to_vec());
        bodies.add_projectile(projectile());
        bodies.characters[0].enter(State::Walking);
        bodies.regroup(0);
        assert_eq!(order(&bodies), [0, 1, 2, -1]);

        bodies.characters[1].enter(State::Sliding);
        bodies.regroup(1);
        bodies.characters[0].tumble();
        bodies.regroup(0);
        bodies.characters[1].tumble();
        bodies.regroup(1);
        assert_eq!(order(&bodies), [2, -1, 1, 0]);

        // Two places are empty until the end of the frame, and they count.
        assert_eq!(
            (bodies.characters[1].list_position, bodies.characters[0].list_position),
            (5, 6)
        );
        bodies.close_gaps();
        let places: Vec<i32> =
            bodies.characters().map(|character| character.list_position).collect();
        assert_eq!(places, [4, 3, 1]);
    }

    #[test]
    fn there_and_back_is_a_change_too() {
        let mut bodies = Bodies::new([0; 2].map(in_place).to_vec());
        bodies.characters[0].enter(State::Falling);
        bodies.characters[0].stand();
        bodies.regroup(0);
        assert_eq!(order(&bodies), [1, 0]);
    }
}
