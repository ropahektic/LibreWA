//! Who and what is in the world, in two orders: one in which everything moves, and one in which
//! characters act.
//!
//! Rules: specs/08-bodies-after-the-shot.md.

use crate::arrow::Arrow;
use crate::character::{Character, Group, State};
use crate::grave::Grave;
use crate::keg::Keg;
use crate::obstacles::Bystander;
use crate::outline::{Outline, CHARACTER, GRAVE, KEG, PIXEL, PROJECTILE, TRAP};
use crate::projectile::Projectile;
use crate::trap::Trap;
use crate::vector::Vector;
use crate::weapon_record::WeaponRecord;

/// One place in the order in which bodies move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    /// The character with this number.
    Character(usize),
    Projectile(Projectile),
    Arrow(Arrow),
    Trap(Trap),
    Keg(Keg),
    Grave(Grave),
    /// Something of which nothing is known but that it takes a place. It lies still and stays.
    Unknown,
    /// What was here has moved to the end or has left the world. Such places close up at the end
    /// of the frame.
    Empty,
}

/// Where a character that is put into the world from elsewhere comes in the movement order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    BeforeProjectiles,
    BehindProjectiles,
    /// No longer in the world; only its number is still taken.
    Gone,
}

/// A character keeps its number for the whole game, and characters act in the order of their
/// numbers. The movement order is another, and it changes: whoever enters another group of states (see
/// [`crate::character::Group`]) goes to its back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bodies {
    pub(crate) characters: Vec<Character>,
    /// New bodies go to the end. A character that is not listed is no longer in the world.
    pub(crate) order: Vec<Body>,
    /// Graves keep their numbers too, also after one of them is gone.
    graves_made: usize,
    /// So do the pieces that bodies break into (see [`Projectile::piece_number`]).
    pieces_made: usize,
}

impl Bodies {
    /// At first, characters move in the order of their numbers too.
    pub fn new(characters: Vec<Character>) -> Bodies {
        let order = (0..characters.len()).map(Body::Character).collect();
        let mut bodies = Bodies { characters, order, graves_made: 0, pieces_made: 0 };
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
        let mut order: Vec<Body> = listed(Standing::BeforeProjectiles);
        order.extend(projectiles.into_iter().map(Body::Projectile));
        let behind: Vec<Body> = listed(Standing::BehindProjectiles);
        order.extend(behind);
        let mut bodies = Bodies { characters, order, graves_made: 0, pieces_made: 0 };
        bodies.sort_by_place();
        bodies
    }

    /// Characters and graves in their own places among bodies that nobody has described: those are in the
    /// places that are left free, up to the `last_place`.
    pub fn among_unknown(
        characters: Vec<Character>,
        is_present: impl Fn(usize) -> bool,
        graves: Vec<Grave>,
        last_place: i32,
    ) -> Bodies {
        let graves_made = graves.iter().map(|grave| grave.number + 1).max().unwrap_or(0);
        let present = (0..characters.len()).filter(|&number| is_present(number));
        let mut described: Vec<(i32, Body)> = present
            .map(|number| (characters[number].place_in_order, Body::Character(number)))
            .chain(graves.into_iter().map(|grave| (grave.place_in_order, Body::Grave(grave))))
            .collect();
        described.sort_by_key(|&(place, _)| place);

        let mut order: Vec<Body> = Vec::new();
        for (place, body) in described {
            while (order.len() as i32) < place - 1 {
                order.push(Body::Unknown);
            }
            order.push(body);
        }
        while (order.len() as i32) < last_place {
            order.push(Body::Unknown);
        }
        let mut bodies = Bodies { characters, order, graves_made, pieces_made: 0 };
        bodies.close_gaps();
        bodies
    }

    /// The same bodies and these graves, each in its own place, out of as many as were ever `made`.
    pub fn with_graves(mut self, mut graves: Vec<Grave>, made: usize) -> Bodies {
        graves.sort_by_key(|grave| grave.place_in_order);
        for grave in graves {
            let index = (grave.place_in_order - 1).clamp(0, self.order.len() as i32);
            self.order.insert(index as usize, Body::Grave(grave));
        }
        self.graves_made = made;
        self
    }

    /// The same bodies and these traps, each in its own place.
    pub fn with_traps(mut self, mut traps: Vec<Trap>) -> Bodies {
        traps.sort_by_key(|trap| trap.place_in_order);
        for trap in traps {
            let index = (trap.place_in_order - 1).clamp(0, self.order.len() as i32);
            self.order.insert(index as usize, Body::Trap(trap));
        }
        self
    }

    /// The same bodies and this arrow, in the first place that no character or grave takes.
    pub fn with_arrow(mut self, arrow: Arrow) -> Bodies {
        let place_in_order = (1..).find(|&place| !self.is_place_taken(place)).unwrap_or(1);
        let index = (place_in_order - 1).clamp(0, self.order.len() as i32) as usize;
        self.order.insert(index, Body::Arrow(Arrow { place_in_order, ..arrow }));
        self
    }

    fn is_place_taken(&self, place: i32) -> bool {
        self.order.iter().any(|body| match body {
            Body::Character(number) => self.characters[*number].place_in_order == place,
            Body::Grave(grave) => grave.place_in_order == place,
            Body::Trap(trap) => trap.place_in_order == place,
            _ => false,
        })
    }

    /// Puts the characters in order after they have been given other places. Each of them stays on
    /// its side of everything else.
    pub fn sort_by_place(&mut self) {
        let Bodies { characters, order, .. } = self;
        for neighbours in order.split_mut(|body| !matches!(body, Body::Character(_))) {
            neighbours.sort_by_key(|body| match body {
                Body::Character(number) => characters[*number].place_in_order,
                _ => 0,
            });
        }
    }

    /// Sends a character to the back of the movement order if it has entered another group of states.
    /// This has to happen before anybody else does anything, as the first to change is the first in line.
    pub(crate) fn regroup(&mut self, number: usize) {
        if !std::mem::take(&mut self.characters[number].changed_group) {
            return;
        }
        let new_place = self.next_place();
        self.remove_character(number);
        self.characters[number].place_in_order = new_place;
        self.order.push(Body::Character(number));
    }

    /// Characters that came with places of their own may have gaps between them, for bodies that
    /// nobody told about.
    fn next_place(&self) -> i32 {
        let known = self.order.iter().filter_map(|body| match body {
            Body::Character(number) => Some(self.characters[*number].place_in_order),
            Body::Trap(trap) => Some(trap.place_in_order),
            Body::Keg(keg) => Some(keg.place_in_order),
            Body::Grave(grave) => Some(grave.place_in_order),
            Body::Arrow(arrow) => Some(arrow.place_in_order),
            Body::Projectile(projectile) => Some(projectile.place_in_order),
            _ => None,
        });
        known.max().unwrap_or(0).max(self.order.len() as i32) + 1
    }

    /// Takes a character out of the world. Its place stays empty for the rest of the frame.
    pub(crate) fn remove_character(&mut self, number: usize) {
        if let Some(index) = self.index_of(number) {
            self.order[index] = Body::Empty;
        }
    }

    /// The end of a frame: everybody moves up to fill the empty places.
    pub(crate) fn close_gaps(&mut self) {
        self.move_projectiles_up();
        self.order.retain(|body| *body != Body::Empty);
        for (place, body) in (1..).zip(&mut self.order) {
            match body {
                Body::Character(number) => self.characters[*number].place_in_order = place,
                Body::Trap(trap) => trap.place_in_order = place,
                Body::Keg(keg) => keg.place_in_order = place,
                Body::Grave(grave) => grave.place_in_order = place,
                Body::Arrow(arrow) => arrow.place_in_order = place,
                _ => {}
            }
        }
    }

    /// A projectile comes up by as many places as are empty before it. Counting it through like the others
    /// would lose its place among bodies that nobody told about.
    fn move_projectiles_up(&mut self) {
        let mut empty_places = 0;
        for body in &mut self.order {
            match body {
                Body::Empty => empty_places += 1,
                Body::Projectile(projectile) => projectile.place_in_order -= empty_places,
                _ => {}
            }
        }
    }

    /// All characters in the order of their numbers, also those that are no longer in the world.
    pub fn characters(&self) -> impl Iterator<Item = &Character> {
        self.characters.iter()
    }

    pub fn projectiles(&self) -> impl Iterator<Item = &Projectile> {
        self.order.iter().filter_map(|body| match body {
            Body::Projectile(projectile) => Some(projectile),
            _ => None,
        })
    }

    fn index_of(&self, number: usize) -> Option<usize> {
        self.order
            .iter()
            .position(|body| matches!(body, Body::Character(listed) if *listed == number))
    }

    pub fn is_present(&self, number: usize) -> bool {
        self.index_of(number).is_some()
    }

    /// Where the character with this number is in the movement order.
    pub fn standing(&self, number: usize) -> Standing {
        let Some(index) = self.index_of(number) else {
            return Standing::Gone;
        };
        if self.order[..index].iter().any(|body| matches!(body, Body::Projectile(_))) {
            Standing::BehindProjectiles
        } else {
            Standing::BeforeProjectiles
        }
    }

    pub fn arrows(&self) -> impl Iterator<Item = &Arrow> {
        self.order.iter().filter_map(|body| match body {
            Body::Arrow(arrow) => Some(arrow),
            _ => None,
        })
    }

    /// Whether anybody or anything is at this pixel.
    pub(crate) fn cover(&self, pixel: Vector) -> bool {
        let covers = |outline: &Outline, position: Vector| PIXEL.meets(pixel, outline, position);
        self.order.iter().any(|body| match body {
            Body::Character(number) => covers(&CHARACTER, self.characters[*number].position),
            Body::Projectile(projectile) => covers(&PROJECTILE, projectile.position),
            Body::Arrow(arrow) => covers(&PIXEL, arrow.position),
            Body::Trap(trap) => covers(&TRAP, trap.position),
            Body::Keg(keg) => covers(&KEG, keg.position),
            Body::Grave(grave) => covers(&GRAVE, grave.position),
            Body::Unknown | Body::Empty => false,
        })
    }

    pub fn traps(&self) -> impl Iterator<Item = &Trap> {
        self.order.iter().filter_map(|body| match body {
            Body::Trap(trap) => Some(trap),
            _ => None,
        })
    }

    pub fn kegs(&self) -> impl Iterator<Item = &Keg> {
        self.order.iter().filter_map(|body| match body {
            Body::Keg(keg) => Some(keg),
            _ => None,
        })
    }

    /// Where kegs stand in the way.
    pub(crate) fn keg_positions(&self) -> Vec<Vector> {
        self.kegs().map(|keg| keg.position).collect()
    }

    /// Something that was shot or thrown has not done its work yet.
    pub(crate) fn has_shot_under_way(&self) -> bool {
        self.order.iter().any(|body| matches!(body, Body::Projectile(_) | Body::Arrow(_)))
    }

    pub fn graves(&self) -> impl Iterator<Item = &Grave> {
        self.order.iter().filter_map(|body| match body {
            Body::Grave(grave) => Some(grave),
            _ => None,
        })
    }

    pub(crate) fn graves_mut(&mut self) -> impl Iterator<Item = &mut Grave> {
        self.order.iter_mut().filter_map(|body| match body {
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
        let place_in_order = self.next_place();
        self.order.push(Body::Grave(Grave { team, place_in_order, ..grave }));
        self.graves_made += 1;
    }

    pub(crate) fn add_trap(&mut self, trap: Trap) {
        let place_in_order = self.next_place();
        self.order.push(Body::Trap(Trap { place_in_order, ..trap }));
    }

    /// Puts down a keg, which a map has from the beginning.
    pub fn add_keg(&mut self, keg: Keg) {
        let place_in_order = self.next_place();
        self.order.push(Body::Keg(Keg { place_in_order, ..keg }));
    }

    pub(crate) fn add_arrow(&mut self, arrow: Arrow) {
        let place_in_order = self.next_place();
        self.order.push(Body::Arrow(Arrow { place_in_order, ..arrow }));
    }

    pub(crate) fn add_projectile(&mut self, projectile: Projectile) {
        let place_in_order = self.next_place();
        self.order.push(Body::Projectile(Projectile { place_in_order, ..projectile }));
    }

    /// Puts a piece of a body that went off at the end, with the next number.
    pub(crate) fn add_piece(&mut self, piece: Projectile) {
        let piece_number = Some(self.pieces_made);
        self.add_projectile(Projectile { piece_number, ..piece });
        self.pieces_made += 1;
    }

    /// A piece that goes off where it is made never becomes a body, but it still takes its number.
    pub(crate) fn count_unplaced_piece(&mut self) {
        self.pieces_made += 1;
    }

    /// How many pieces there have been, with those that are gone.
    pub fn pieces_made(&self) -> usize {
        self.pieces_made
    }

    /// The same bodies, after as many pieces as were ever `made`.
    pub fn with_pieces_made(self, made: usize) -> Bodies {
        Bodies { pieces_made: made, ..self }
    }

    /// The piece with this number, if it is still there.
    pub fn piece_mut(&mut self, number: usize) -> Option<&mut Projectile> {
        self.order.iter_mut().find_map(|body| match body {
            Body::Projectile(piece) if piece.piece_number == Some(number) => Some(piece),
            _ => None,
        })
    }

    /// Goes on without the projectiles, for a world that is to hold nothing but characters.
    pub fn forget_projectiles(&mut self) {
        self.order.retain(|body| !matches!(body, Body::Projectile(_)));
    }

    /// Tells a grave its place, if it is known from elsewhere.
    pub fn set_grave_place(&mut self, number: usize, place_in_order: i32) {
        if let Some(grave) = self.graves_mut().find(|grave| grave.number == number) {
            grave.place_in_order = place_in_order;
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
        self.order.iter().filter_map(solid).collect()
    }

    /// The numbers of the characters in the world, in the order in which they move.
    pub(crate) fn moving_characters(&self) -> impl Iterator<Item = usize> + '_ {
        self.order.iter().filter_map(|body| match body {
            Body::Character(number) => Some(*number),
            _ => None,
        })
    }

    /// All characters in the world, whatever they do, in the order in which they move.
    pub(crate) fn everybody(&self) -> Vec<Bystander> {
        let place_of = |number| Bystander { number, position: self.characters[number].position };
        self.moving_characters().map(place_of).collect()
    }

    /// Where the characters in the world are, for a projectile to run into.
    pub(crate) fn character_positions(&self) -> Vec<Vector> {
        let place_of = |body: &Body| match body {
            Body::Character(number) => Some(self.characters[*number].position),
            _ => None,
        };
        self.order.iter().filter_map(place_of).collect()
    }

    /// Where the characters are that a body with this record runs into (10, Block P, "Which characters
    /// a body meets").
    pub(crate) fn positions_met_by(&self, record: &WeaponRecord) -> Vec<Vector> {
        let place_of = |body: &Body| match body {
            Body::Character(number) => {
                let Character { state, position, .. } = self.characters[*number];
                let hangs = matches!(state, State::Rope | State::RopeFall | State::SpringRope);
                (!(hangs && record.passes_hanging)).then_some(position)
            }
            _ => None,
        };
        self.order.iter().filter_map(place_of).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Facing, State};
    use crate::projectile::tests::launch;

    fn in_place(place_in_order: i32) -> Character {
        let place = Vector::ZERO.offset_pixels(place_in_order, 0);
        Character { place_in_order, ..Character::standing_at(place, Facing::Right) }
    }

    fn projectile() -> Projectile {
        launch(Vector::ZERO, Vector::ZERO)
    }

    /// The numbers of the characters in the movement order, with -1 for a projectile.
    fn order(bodies: &Bodies) -> Vec<i32> {
        let shown = |body: &Body| match body {
            Body::Character(number) => Some(*number as i32),
            Body::Projectile(_) => Some(-1),
            _ => None,
        };
        bodies.order.iter().filter_map(shown).collect()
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

        bodies.characters[1].place_in_order = 8;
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
            (bodies.characters[1].place_in_order, bodies.characters[0].place_in_order),
            (5, 6)
        );
        bodies.close_gaps();
        let places: Vec<i32> =
            bodies.characters().map(|character| character.place_in_order).collect();
        assert_eq!(places, [4, 3, 1]);
    }

    #[test]
    fn characters_keep_their_places_among_bodies_that_nobody_has_described() {
        let characters = [6, 2, 5].map(in_place).to_vec();
        let grave = Grave { place_in_order: 3, ..Grave::rising_from(Vector::ZERO, 1) };
        let mut bodies = Bodies::among_unknown(characters, |number| number != 2, vec![grave], 7);
        let places = |bodies: &Bodies| [0, 1].map(|it| bodies.characters[it].place_in_order);
        assert_eq!(places(&bodies), [6, 2]);
        assert_eq!(bodies.order.len(), 7);
        assert_eq!(bodies.acting(), [0, 1]);
        assert_eq!((bodies.graves().next().unwrap().place_in_order, bodies.graves_made()), (3, 2));

        // Who changes its group goes behind all of them, and they move up.
        bodies.characters[1].enter(State::Sliding);
        bodies.regroup(1);
        bodies.close_gaps();
        assert_eq!(places(&bodies), [5, 7]);
        assert_eq!(bodies.graves().next().unwrap().place_in_order, 2);
    }

    #[test]
    fn a_projectile_moves_up_when_somebody_before_it_goes_to_the_back() {
        // Something that nobody has described is somewhere before the fourth place.
        let mut bodies =
            Bodies::with_places([1, 4].map(in_place).to_vec(), |_| Standing::BeforeProjectiles, []);
        bodies.add_projectile(projectile());
        let place = |bodies: &Bodies| bodies.projectiles().next().unwrap().place_in_order;
        assert_eq!(place(&bodies), 5);
        bodies.characters[1].enter(State::Sliding);
        bodies.regroup(1);
        // Until the end of the frame its place stays.
        assert_eq!((place(&bodies), bodies.characters[1].place_in_order), (5, 6));
        bodies.close_gaps();
        assert_eq!(place(&bodies), 4);
    }

    #[test]
    fn bouncing_bodies_pass_through_whoever_hangs_on_a_rope() {
        use crate::weapon_record::{BOUNCER, DROPPED_CHARGE, LAUNCHER, LOBBER, SMALL_SPLITTER};
        let mut bodies = Bodies::new([1, 2, 3, 4].map(in_place).to_vec());
        bodies.characters[1].state = State::Rope;
        bodies.characters[2].state = State::RopeFall;
        bodies.characters[3].state = State::SpringRope;
        let met = |record| bodies.positions_met_by(record).len();
        assert_eq!([met(DROPPED_CHARGE), met(BOUNCER)], [1, 1]);
        let piece = SMALL_SPLITTER.pieces.unwrap().record;
        assert_eq!([met(LAUNCHER), met(LOBBER), met(piece)], [4, 4, 4]);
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
