//! Everything in a game, and the order in which a frame happens.
//!
//! Rules: specs/08-bodies-after-the-shot.md.

use crate::behaviour::{self, Deed};
use crate::blast::Blast;
use crate::bodies::{Bodies, Body};
use crate::character::{Character, State};
use crate::controls::{self, Orders};
use crate::flight;
use crate::land::Land;
use crate::projectile::{Fate, Projectile};
use crate::rules::Rules;

/// The world is settled once nothing has happened in it for this many frames.
pub(crate) const FRAMES_TO_SETTLE: i32 = 12;

/// The whole state of a game. The next state depends on this and on the players' orders, and on
/// nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    /// Frames since the game began; 50 of them make a second.
    pub frame: i32,
    pub rules: Rules,
    pub land: Land,
    pub bodies: Bodies,
    /// How many frames the world still needs to settle if nothing happens in them. Below 0 it is a
    /// hold: as many frames that nothing can shorten.
    pub unrest: i32,
    /// What went off in the latest frame. Nothing in the game depends on it: it is for those who
    /// watch.
    pub blasts: Vec<Blast>,
    /// Who used a weapon in the latest frame without any shot states, from the rope or a jump. This
    /// too is only for those who watch.
    pub used_at_once: Vec<usize>,
    /// What everybody has lost in the latest frame, one by one and in the order in which it happened.
    /// For those who watch, like the two above.
    pub losses: Vec<Loss>,
}

/// Health that a character has lost at one time, through a single hit or fall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loss {
    /// The number of the character.
    pub number: usize,
    pub points: i32,
}

/// What a body can see of the world while it moves.
#[derive(Clone, Copy, Debug)]
pub struct Scene<'a> {
    pub frame: i32,
    pub land: &'a Land,
    pub rules: &'a Rules,
}

impl World {
    pub fn new(rules: Rules, land: Land, characters: Vec<Character>) -> World {
        let bodies = Bodies::new(characters);
        World {
            frame: 0,
            rules,
            land,
            bodies,
            unrest: 0,
            blasts: Vec::new(),
            used_at_once: Vec::new(),
            losses: Vec::new(),
        }
    }

    pub fn characters(&self) -> impl Iterator<Item = &Character> {
        self.bodies.characters()
    }

    pub fn projectiles(&self) -> impl Iterator<Item = &Projectile> {
        self.bodies.projectiles()
    }

    /// The character with this number.
    pub fn character(&self, number: usize) -> &Character {
        &self.bodies.characters[number]
    }

    pub fn character_mut(&mut self, number: usize) -> &mut Character {
        &mut self.bodies.characters[number]
    }

    /// Nobody has done anything for a while, and nothing is in the air.
    pub fn is_settled(&self) -> bool {
        self.unrest == 0
    }

    /// Lets the world settle in this many frames, or 12 after whatever still happens in it.
    pub fn settle_in(&mut self, frames: i32) {
        self.unrest = frames;
    }

    /// Keeps the world from settling for this many frames, whatever happens in it.
    pub fn hold_for(&mut self, frames: i32) {
        self.unrest = -frames;
    }

    /// Something outside the world goes on that it has to wait for.
    pub fn stir(&mut self) {
        self.unrest = stirred(self.unrest);
    }

    /// The character without health that is the next to die, now or once the world has settled: the
    /// leftmost one.
    pub fn next_to_die(&self) -> Option<usize> {
        let doomed = |&number: &usize| {
            self.character(number).health == 0 && self.character(number).state != State::Dying
        };
        self.bodies
            .acting()
            .into_iter()
            .filter(doomed)
            .min_by_key(|&number| self.character(number).position.x)
    }

    /// The world one frame later. `orders` holds one entry per character, by number.
    pub fn advance(self, orders: &[Orders]) -> World {
        self.after_flight(orders).after_orders(orders)
    }

    /// The first half of a frame: everything moves, one body after the other. Keys pressed in this
    /// frame play no part yet; only who has the turn does.
    pub fn after_flight(mut self, orders: &[Orders]) -> World {
        self.unrest -= self.unrest.signum();
        self.losses.clear();
        for (character, orders) in self.bodies.characters.iter_mut().zip(orders) {
            character.aim_pauses.run_down();
            if orders.situation.idling_restarts {
                character.idle_frames = 0;
            }
        }
        // Whoever goes to the back of the movement order in the meantime still moves only once.
        let mut has_moved = vec![false; self.bodies.characters.len()];
        let mut index = 0;
        while index < self.bodies.order.len() {
            // A projectile runs into characters where their own move of this frame left them.
            let obstacles = match self.bodies.order[index] {
                Body::Projectile(_) => self.bodies.character_positions(),
                _ => Vec::new(),
            };
            let scene = Scene { frame: self.frame, land: &self.land, rules: &self.rules };
            match &mut self.bodies.order[index] {
                &mut Body::Character(number) => {
                    let is_dying = self.bodies.characters[number].state == State::Dying;
                    if !std::mem::replace(&mut has_moved[number], true) && !is_dying {
                        flight::fly(&mut self.bodies, number, orders, &scene);
                        self.note_losses(number);
                    }
                }
                Body::Projectile(projectile) => projectile.fly(&obstacles, &scene),
                Body::Grave(grave) => grave.fly(&scene),
                Body::Empty => {}
            }
            index += 1;
        }
        self
    }

    /// The second half of a frame, for those who know beforehand what the turn brings.
    pub fn after_orders(self, orders: &[Orders]) -> World {
        self.after_steps(orders).after_turn_events(orders)
    }

    /// Characters obey their orders, projectiles go off, and then the characters act and change state.
    /// Characters take turns by number, not by their places in the movement order. The graves of a team
    /// act after its last character.
    pub fn after_steps(mut self, orders: &[Orders]) -> World {
        // Obeying may change them, as whoever takes another weapon in hand acts with that one.
        let mut orders = orders.to_vec();
        self.used_at_once.clear();
        for number in self.bodies.acting() {
            self.obey(number, &mut orders[number]);
        }
        self.run_projectiles();
        for team in self.bodies.teams() {
            for number in self.bodies.acting() {
                if self.bodies.characters[number].team == team {
                    self.act(number, &orders[number]);
                }
            }
            self.look_after_graves(team);
        }
        self
    }

    /// The very end of a frame. A turn starts, pauses or ends only after everybody has acted.
    pub fn after_turn_events(mut self, orders: &[Orders]) -> World {
        for number in self.bodies.acting() {
            let character = &mut self.bodies.characters[number];
            behaviour::react_to_turn(character, &orders[number].situation, &self.rules);
            self.bodies.regroup(number);
        }
        self.bodies.close_gaps();
        self.frame = self.frame.wrapping_add(1);
        self
    }

    /// One character does what its pressed keys ask for.
    fn obey(&mut self, number: usize, orders: &mut Orders) {
        let fired = controls::obey(&mut self.bodies.characters[number], orders, &self.rules);
        self.bodies.regroup(number);
        if let Some(projectile) = fired.projectile {
            self.bodies.add_projectile(projectile);
        }
        if fired.used_weapon {
            self.used_at_once.push(number);
        }
    }

    /// One character does what its state calls for, and the world sees to what comes of it.
    fn act(&mut self, number: usize, orders: &Orders) {
        let scene = Scene { frame: self.frame, land: &self.land, rules: &self.rules };
        let bystanders = self.bodies.bystanders(number);
        let character = &mut self.bodies.characters[number];
        let deed = behaviour::act(character, orders, &bystanders, &scene);
        if character.is_active() {
            self.unrest = stirred(self.unrest);
        }
        self.note_losses(number);
        self.bodies.regroup(number);
        match deed {
            Some(Deed::Shoots(projectile)) => self.bodies.add_projectile(projectile),
            Some(Deed::Dies) => self.end_life(number),
            Some(Deed::Sinks) => self.bodies.remove_character(number),
            None => {}
        }
    }

    /// The character goes off and leaves a grave. The blast may set others going, who then come
    /// before the grave in the movement order.
    fn end_life(&mut self, number: usize) {
        let Character { position: place, team, .. } = self.bodies.characters[number];
        self.set_off(Blast::of_death(place));
        self.bodies.remove_character(number);
        self.bodies.add_grave(place, team);
    }

    /// The world waits for graves to come to rest. Those that have sunk to the kill line are gone.
    fn look_after_graves(&mut self, team: usize) {
        for body in &mut self.bodies.order {
            let Body::Grave(grave) = body else {
                continue;
            };
            if grave.team != team {
                continue;
            }
            if grave.is_moving() {
                self.unrest = stirred(self.unrest);
            }
            if !grave.act(&self.rules) {
                *body = Body::Empty;
            }
        }
    }

    /// Lets every projectile fly on, sink or go off.
    fn run_projectiles(&mut self) {
        self.blasts.clear();
        for index in 0..self.bodies.order.len() {
            let Body::Projectile(projectile) = &mut self.bodies.order[index] else {
                continue;
            };
            self.unrest = stirred(self.unrest);
            match projectile.act(&self.land, &self.rules) {
                Fate::FliesOn => {}
                Fate::Sinks => self.bodies.order[index] = Body::Empty,
                Fate::GoesOff(blast) => {
                    self.bodies.order[index] = Body::Empty;
                    self.set_off(blast);
                }
            }
        }
    }

    fn set_off(&mut self, blast: Blast) {
        let blast = Blast { factor: self.rules.damage_factor, ..blast };
        blast.dig(&mut self.land);
        for number in self.bodies.acting() {
            blast.hit(&mut self.bodies.characters[number], &self.rules);
            self.note_losses(number);
            self.bodies.regroup(number);
        }
        self.bodies.graves_mut().for_each(|grave| blast.push_grave(grave));
        self.blasts.push(blast);
    }

    /// Takes note of what a character has just lost, before anybody else can lose something.
    fn note_losses(&mut self, number: usize) {
        for points in self.bodies.characters[number].fresh_losses.drain(..) {
            self.losses.push(Loss { number, points });
        }
    }
}

/// Something happens, and the world has to settle anew, even if it had longer to go. Only a hold goes
/// on first, until no more than that time is left of it.
fn stirred(unrest: i32) -> i32 {
    if unrest >= -FRAMES_TO_SETTLE {
        FRAMES_TO_SETTLE
    } else {
        unrest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::angle::Angle;
    use crate::bodies::Standing;
    use crate::character::{Clock, ClockKind, Facing};
    use crate::controls::{Controls, Situation, Weapon};
    use crate::fixed::Fixed;
    use crate::grave::Grave;
    use crate::land::tests::{flat_floor, land_where};
    use crate::vector::Vector;

    fn world_with(land: Land, character: Character) -> World {
        World::new(Rules::default(), land, vec![character])
    }

    fn standing_at(column: i32) -> Character {
        Character::standing_at(Vector::ZERO.offset_pixels(column, 170), Facing::Right)
    }

    fn press(controls: Controls) -> [Orders; 1] {
        [Orders { controls, situation: Situation::default() }]
    }

    /// How many frames the character shows `state`, starting with the next one.
    fn frames_in(state: State, mut world: World) -> (usize, World) {
        let mut frames = 0;
        while world.character(0).state == state {
            world = world.advance(&press(Controls::default()));
            frames += 1;
        }
        (frames, world)
    }

    #[test]
    fn a_jump_crouches_flies_lands_and_stands() {
        let jump = press(Controls { jumps: 1, ..Controls::default() });
        let world = world_with(flat_floor(), standing_at(100)).advance(&jump);
        let (crouched, world) = frames_in(State::Crouch, world);
        assert_eq!(crouched, 20);
        assert_eq!(world.character(0).position, Vector::ZERO.offset_pixels(100, 170));
        let (_, world) = frames_in(State::Jumping, world);
        let (landed, world) = frames_in(State::Landing, world);
        assert_eq!(landed, 12);
        let stander = world.character(0);
        assert_eq!(stander.state, State::Standing);
        assert!(stander.position.x.pixel() > 100);

        // The finished clock can still be seen for this one frame.
        assert_eq!(stander.clock.unwrap().elapsed, Fixed::from_units(70954));
        let world = world.advance(&press(Controls::default()));
        assert_eq!(world.character(0).clock, None);
    }

    #[test]
    fn a_weapon_used_in_a_jump_changes_only_its_clock_and_its_landing() {
        let nothing = press(Controls::default());
        let jump = press(Controls { jumps: 1, ..Controls::default() });
        let mut plain = world_with(flat_floor(), standing_at(100)).advance(&jump);
        for _ in 0..22 {
            plain = plain.advance(&nothing);
        }
        assert_eq!(plain.character(0).state, State::Jumping);
        let mut fire = press(Controls { fire: true, ..Controls::default() });
        fire[0].situation.weapon = Weapon::JumpWeapon;
        fire[0].situation.weapons_enabled = true;
        let mut fired = plain.clone().advance(&fire);
        plain = plain.advance(&nothing);

        let mut elapsed = 0;
        while plain.character(0).state == State::Jumping {
            elapsed += 2977;
            let (jumper, other) = (fired.character(0), plain.character(0));
            let clock =
                Clock { kind: ClockKind::JumpAfterFire, elapsed: Fixed::from_units(elapsed) };
            assert_eq!(*jumper, Character { clock: Some(clock), ..other.clone() });
            (fired, plain) = (fired.advance(&nothing), plain.advance(&nothing));
        }
        let lander = fired.character(0);
        let clock = Clock { kind: ClockKind::LandAfterFire, elapsed: Fixed::from_units(3638) };
        assert_eq!((lander.state, lander.clock), (State::Landing, Some(clock)));
        assert_eq!(frames_in(State::Landing, fired).0, 18);
    }

    #[test]
    fn walking_off_an_edge_falls_two_frames_later() {
        // Anchored at row 176, the widest rows of the outline just rest on the corner.
        let ledge = land_where(|column, row| row >= 177 && column >= 617);
        let walker = Character::standing_at(Vector::ZERO.offset_pixels(613, 176), Facing::Left);
        let left = press(Controls { left: true, ..Controls::default() });

        let world = world_with(ledge, walker).advance(&left);
        let paused = world.character(0).clone();
        assert_eq!((paused.state, paused.position.x.pixel()), (State::StopPause, 612));
        assert_eq!(paused.velocity, Vector::ZERO);

        let fallen = world.advance(&left).character(0).clone();
        assert_eq!((fallen.state, fallen.position.x.pixel()), (State::Falling, 611));
        assert_eq!(fallen.velocity.y, Rules::default().gravity);
        assert_eq!(fallen.position.y - paused.position.y, Fixed::from_units(15728));
    }

    #[test]
    fn a_long_fall_turns_into_a_tumble() {
        let mut faller = standing_at(100);
        faller.position.y = Fixed::ZERO;
        faller.state = State::Falling;
        faller.velocity.y = Fixed::from_units(524288 - 15728);
        let world = world_with(flat_floor(), faller).advance(&press(Controls::default()));
        assert_eq!(world.character(0).state, State::Tumbling);
    }

    #[test]
    fn characters_act_by_number_and_not_by_place() {
        let mut world =
            World::new(Rules::default(), flat_floor(), [100, 200].map(standing_at).to_vec());
        for (number, place) in [(0, 2), (1, 1)] {
            let shooter = world.character_mut(number);
            (shooter.state, shooter.about_to_shoot, shooter.place_in_order) =
                (State::Firing, true, place);
        }
        world.bodies.sort_by_place();
        assert_eq!(world.bodies.order, [Body::Character(1), Body::Character(0)]);
        let world = world.advance(&[Orders::default(); 2]);
        let columns: Vec<i32> = world.projectiles().map(|shot| shot.position.x.pixel()).collect();
        assert_eq!(columns, [114, 214]);
    }

    #[test]
    fn a_thrown_shooter_moves_behind_its_shot_only_if_it_changes_its_group() {
        let characters = [100, 200].map(standing_at).to_vec();
        let mut world = World::new(Rules::default(), flat_floor(), characters);
        let shooter = world.character_mut(0);
        (shooter.state, shooter.about_to_shoot) = (State::Firing, true);
        let mut world = world.advance(&[Orders::default(); 2]);
        let places = |world: &World| [0, 1].map(|number| world.character(number).place_in_order);
        assert_eq!(places(&world), [1, 2]);

        // The blast throws both, but the shooter was in the flying group already.
        world.set_off(Blast::of_launcher(Vector::ZERO.offset_pixels(150, 170)));
        assert!([0, 1].iter().all(|&number| world.character(number).health < 100));
        assert_eq!(places(&world), [1, 4]);
        assert_eq!(world.bodies.order[1], Body::Empty);
        world.bodies.close_gaps();
        assert_eq!(places(&world), [1, 3]);
        assert_eq!(world.bodies.standing(0), Standing::BeforeProjectiles);
        assert_eq!(world.bodies.standing(1), Standing::BehindProjectiles);
    }

    #[test]
    fn the_world_settles_12_frames_after_the_last_action() {
        let wait = |mut world: World| {
            let mut quiet_frames = 0;
            while !world.is_settled() {
                let was_active =
                    world.character(0).is_active() || world.projectiles().next().is_some();
                quiet_frames = if was_active { 1 } else { quiet_frames + 1 };
                world = world.advance(&press(Controls::default()));
            }
            quiet_frames
        };
        let fresh = world_with(flat_floor(), standing_at(100));
        assert!(fresh.is_settled());
        let walking =
            fresh.clone().advance(&press(Controls { right: true, ..Controls::default() }));
        assert!(walking.is_settled(), "a walk is nothing to wait for");
        let jump = fresh.advance(&press(Controls { jumps: 1, ..Controls::default() }));
        assert_eq!(jump.unrest, 12);
        assert_eq!(wait(jump), 12);
    }

    /// The count after so many frames, with the only character jumping in the last of them or not.
    fn unrest_after(mut world: World, frames: i32, jumps_at_last: bool) -> i32 {
        for frame in 1..=frames {
            let jumps = (jumps_at_last && frame == frames).into();
            world = world.advance(&press(Controls { jumps, ..Controls::default() }));
        }
        world.unrest
    }

    #[test]
    fn whatever_happens_cuts_a_long_settling_short() {
        let mut world = world_with(flat_floor(), standing_at(100));
        world.settle_in(100);
        assert_eq!(unrest_after(world.clone(), 99, false), 1);
        assert_eq!(unrest_after(world.clone(), 100, false), 0);
        assert_eq!(unrest_after(world, 10, true), 12);
    }

    #[test]
    fn nothing_shortens_a_hold_until_its_last_12_frames() {
        let mut world = world_with(flat_floor(), standing_at(100));
        world.hold_for(100);
        assert!(!world.is_settled());
        assert_eq!(unrest_after(world.clone(), 99, false), -1);
        assert_eq!(unrest_after(world.clone(), 100, false), 0);
        assert_eq!(unrest_after(world.clone(), 87, true), -13);
        assert_eq!(unrest_after(world, 88, true), 12);
    }

    #[test]
    fn single_losses_are_noted_one_by_one_in_the_order_in_which_they_happen() {
        let mut world =
            World::new(Rules::default(), flat_floor(), vec![standing_at(500), standing_at(540)]);
        world.character_mut(1).health = 60;
        let blast = Blast::of_launcher(world.character(1).position);
        world.set_off(blast);
        let after_first = [0, 1].map(|number| world.character(number).health);
        world.set_off(blast);
        let after_both = [0, 1].map(|number| world.character(number).health);
        let loss = |number, points| Loss { number, points };
        assert_eq!(
            world.losses,
            [
                loss(0, 100 - after_first[0]),
                loss(1, 60 - after_first[1]),
                loss(0, after_first[0] - after_both[0]),
                // No more than is left.
                loss(1, 10),
            ]
        );
        assert!(world.advance(&[Orders::default(); 2]).losses.is_empty());
    }

    #[test]
    fn every_blast_is_as_strong_as_the_rules_of_the_moment_say() {
        let mut world = world_with(flat_floor(), standing_at(100));
        world.rules.damage_factor = 2;
        // The blast of a death, 8 pixels away with a reach of (2 * 30 + 2) * 2 = 124: H = 28.
        world.set_off(Blast {
            center: standing_at(108).position,
            damage: 30,
            strength: 100,
            factor: 1,
        });
        assert_eq!(world.character(0).health, 100 - 2 * 28);
        assert_eq!(world.blasts[0].hole_radius(), 62);
    }

    #[test]
    fn a_fall_past_the_water_in_one_frame_ends_without_drowning() {
        let mut faller = standing_at(100);
        (faller.state, faller.velocity.y) = (State::Falling, Fixed::from_pixels(5));
        let rules = Rules { water_row: 171, kill_row: 173, ..Rules::default() };
        let world = World::new(rules, Land::empty(1000, 400), vec![faller, standing_at(300)]);
        let world = world.advance(&[Orders::default(); 2]);
        assert!(!world.bodies.is_present(0) && world.bodies.is_present(1));
        assert_eq!((world.character(0).state, world.character(0).health), (State::Falling, 0));
        assert_eq!(world.character(1).place_in_order, 1);
        assert!(world.blasts.is_empty() && world.bodies.graves().next().is_none());
    }

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    /// Below row 100 is water, down to `kill_row`.
    fn flooded(kill_row: i32, land: Land, characters: Vec<Character>) -> World {
        World::new(Rules { water_row: 100, kill_row, ..Rules::default() }, land, characters)
    }

    /// Water leaves this character 50000 / 65536 of its speed.
    fn swimmer(state: State, column: i32, row: i32, velocity: Vector) -> Character {
        Character {
            state,
            velocity,
            in_water: state == State::Drowning,
            water_damping: Fixed::from_units(50000),
            ..Character::standing_at(Vector::ZERO.offset_pixels(column, row), Facing::Right)
        }
    }

    #[test]
    fn whoever_enters_the_water_still_meets_the_ground_but_sinks_into_it_later() {
        let faller = swimmer(State::Falling, 100, 170, vector(0, 65536));
        let orders = [Orders::default()];
        let flown = flooded(300, flat_floor(), vec![faller]).after_flight(&orders);
        // It wants to go down by 50000 + 19660 and lands on the floor, like out of the water.
        let lander = flown.character(0);
        assert_eq!((lander.state, lander.velocity), (State::Landing, Vector::ZERO));
        assert_eq!((lander.position, lander.in_water), (vector(6553600, 11206655), true));

        let world = flown.after_orders(&orders);
        let drowning = world.character(0).clone();
        assert_eq!((drowning.state, drowning.health), (State::Drowning, 0));
        assert_eq!((drowning.position, drowning.clock), (vector(6553600, 11206655), None));

        // From now on only place, speed and the figure's turn change. 19660 * 50000 / 65536 rounds
        // down to 14999. The figure turns by a third of the speed times 65536 / 6588384: 65, then 114.
        let world = world.advance(&orders);
        let sinking = |down, speed, turn| Character {
            position: vector(6553600, 11206655 + down),
            velocity: vector(0, speed),
            rotation: drowning.rotation + Angle::from_units(turn),
            ..drowning.clone()
        };
        assert_eq!(*world.character(0), sinking(19660, 19660, 65));
        let world = world.advance(&orders);
        assert_eq!(*world.character(0), sinking(19660 + 34659, 34659, 65 + 114));
    }

    #[test]
    fn whoever_skips_off_the_water_goes_to_the_back_of_the_order_and_looks_ahead() {
        // Recorded: -414823 after the skim turns the facing. A jumper changes its group by it.
        let jumper = swimmer(State::Jumping, 500, 101, vector(-518536, 0));
        let mut other = standing_at(300);
        (other.position.y, other.resting) = (Fixed::ZERO, true);
        let world = flooded(300, Land::empty(1000, 400), vec![jumper, other]);
        let world = world.advance(&[Orders::default(); 2]);
        let skimmer = world.character(0);
        assert_eq!((skimmer.state, skimmer.facing), (State::Skimmed, Facing::Left));
        assert_eq!(skimmer.velocity, vector(-414823, 15728));
        assert_eq!((skimmer.place_in_order, world.character(1).place_in_order), (2, 1));
    }

    #[test]
    fn whoever_enters_the_water_still_runs_into_others_but_not_later() {
        // The stander rests with nothing under it and is not looked at in this frame.
        let stander =
            Character { resting: true, ..swimmer(State::Standing, 189, 110, Vector::ZERO) };
        let after_a_frame = |state| {
            // A little too slow to skip off the water.
            let mover = swimmer(state, 200, 110, vector(-390000, 0));
            let world = flooded(300, Land::empty(1000, 400), vec![stander.clone(), mover]);
            let world = world.advance(&[Orders::default(); 2]);
            (world.character(0).clone(), world.character(1).clone())
        };
        // 390000 * 50000 / 65536 is 297546.4, and -297547 rounded down.
        let slowed = vector(-297547, 19660);
        let (struck, mover) = after_a_frame(State::Sliding);
        assert_eq!((struck.state, struck.velocity), (State::Sliding, vector(-297547, 0)));
        assert_eq!((mover.state, mover.velocity), (State::Drowning, slowed));
        // The knock comes after 28869 / 65536 of the way, at column 198; each part rounds down.
        assert_eq!(mover.position, vector(12809652, 110 * 65536 + 19659));
        assert_ne!(mover.rotation, Angle::ZERO);

        let (passed, mover) = after_a_frame(State::Drowning);
        assert_eq!((passed.state, passed.velocity), (State::Standing, Vector::ZERO));
        assert_eq!((mover.state, mover.velocity), (State::Drowning, slowed));
        assert_eq!(mover.position, vector(13107200 - 297547, 110 * 65536 + 19660));
        // 297547 * 65536 / 6588384
        assert_eq!(mover.rotation.units(), -2959);
    }

    #[test]
    fn drowning_comes_before_the_end_of_a_fast_fall() {
        // 800000 * 50000 / 65536 is 610351: this would be a tumble in the air.
        let faller = swimmer(State::Falling, 100, 101, vector(0, 800000));
        let world = flooded(300, Land::empty(1000, 400), vec![faller]);
        let world = world.advance(&[Orders::default()]);
        let drowning = world.character(0);
        assert_eq!((drowning.state, drowning.fall_hurt), (State::Drowning, 0));
        assert_eq!(drowning.velocity, vector(0, 610351 + 19660));
        assert!(world.bodies.is_present(0));
    }

    #[test]
    fn the_drowning_are_gone_at_the_kill_line_and_the_world_waits_for_them() {
        let orders = [Orders::default(); 2];
        let faller = swimmer(State::Falling, 100, 101, Vector::ZERO);
        let mut world = flooded(104, Land::empty(1000, 400), vec![faller, standing_at(300)]);
        world.character_mut(1).position.y = Fixed::ZERO;
        world.character_mut(1).resting = true;
        // The speeds are 19660, 34659, 46102, 54833, 61494: 216748 in all is the first sum past the
        // three rows from 101 to 104.
        let mut places = Vec::new();
        while world.bodies.is_present(0) {
            world = world.advance(&orders);
            assert_eq!((world.unrest, world.character(0).health), (12, 0));
            assert_eq!(world.character(0).state, State::Drowning);
            places.push(world.character(0).position.y.units() - 101 * 65536);
        }
        assert_eq!(places, [19660, 54319, 100421, 155254, 216748]);
        assert_eq!(world.character(1).place_in_order, 1);
        assert!(world.blasts.is_empty() && world.bodies.graves().next().is_none());
        assert_eq!(world.next_to_die(), None);
    }

    #[test]
    fn the_leftmost_character_without_health_dies_first() {
        let mut world = World::new(
            Rules::default(),
            flat_floor(),
            [300, 100, 200, 100].map(standing_at).to_vec(),
        );
        assert_eq!(world.next_to_die(), None);
        for (number, expected) in [(0, 0), (2, 2), (3, 3), (1, 1)] {
            world.character_mut(number).health = 0;
            assert_eq!(world.next_to_die(), Some(expected));
        }
        world.character_mut(1).state = State::Dying;
        assert_eq!(world.next_to_die(), Some(3));
    }

    #[test]
    fn only_those_who_act_later_pass_through_the_dying_at_once() {
        // Both walkers are 9 columns from the one who dies, and touch it with the next whole pixel.
        let mut characters = [100, 109, 118].map(standing_at).to_vec();
        for walker in [0, 2] {
            characters[walker].position.x = characters[walker].position.x.last_in_pixel();
        }
        characters[2].position.x = characters[2].position.x.first_in_pixel();
        characters[1].health = 0;
        let toward = |right: bool| Controls { left: !right, right, ..Controls::default() };
        let mut orders = vec![Orders::default(); 3];
        (orders[0].controls, orders[2].controls) = (toward(true), toward(false));
        orders[1].situation.starts_dying = true;
        let world = World::new(Rules::default(), flat_floor(), characters.clone());
        let world = world.advance(&orders);
        assert_eq!(world.character(1).state, State::Dying);

        let walkers = [0, 2].map(|number| world.character(number).clone());
        assert_eq!(walkers.clone().map(|walker| walker.state), [State::Walking; 2]);
        // The first one had to climb, and the other did not.
        let half_pixel = Vector::new(Fixed::from_units(32768), Fixed::ZERO);
        let climbed = characters[0].position.offset_pixels(0, -6) + half_pixel;
        assert_eq!(walkers[0].position, climbed);
        assert_eq!(walkers[1].position, characters[2].position - half_pixel);
    }

    #[test]
    fn a_death_takes_86_frames_and_ends_in_a_blast_and_a_grave() {
        // The second character dies. The first is in reach of the blast, as is the third.
        let mut characters = [180, 200, 230, 400].map(standing_at).to_vec();
        characters[1].health = 0;
        let mut orders = vec![Orders::default(); 4];
        orders[1].situation.starts_dying = true;
        let mut world = World::new(Rules::default(), flat_floor(), characters).advance(&orders);
        assert_eq!(world.character(1).state, State::Dying);
        assert_eq!(world.character(1).place_in_order, 4);
        orders[1].situation.starts_dying = false;

        for _ in 0..85 {
            world = world.advance(&orders);
            assert_eq!((world.character(1).state, world.blasts.len()), (State::Dying, 0));
            assert_eq!(world.unrest, 12);
        }
        let place = world.character(1).position;
        let world = world.advance(&orders);
        assert_eq!(
            world.blasts,
            [Blast { center: place.offset_pixels(0, 10), damage: 30, strength: 100, factor: 1 }]
        );
        assert!(!world.bodies.is_present(1));
        assert!([0, 2].iter().all(|&number| world.character(number).health < 100));
        assert_eq!(world.character(3).health, 100);
        let last = world.bodies.order.last();
        let grave = Grave { place_in_order: 4, ..Grave::rising_from(place, 0) };
        assert_eq!(last, Some(&Body::Grave(grave)));
        // Whoever acts after the dead one already does so as the blast left it.
        assert_eq!(world.character(2).state, State::Tumbling);
        let places = [3, 0, 2].map(|number| world.character(number).place_in_order);
        assert_eq!(places, [1, 2, 3]);

        let mut world = world;
        while !world.is_settled() {
            world = world.advance(&orders);
        }
        assert!(world.bodies.graves().next().unwrap().resting);
    }

    /// A world in which the only character, at `place` on a floor from `floor_row` on, goes off in the
    /// next frame.
    fn about_to_leave_a_grave(place: Vector, floor_row: i32, rules: Rules) -> World {
        let solid = (0..200 * 700).map(|pixel| pixel / 200 >= floor_row).collect();
        let land = Land::empty(200, 700).with_window(0, 0, 200, solid);
        let mut dying = Character::standing_at(place, Facing::Right);
        (dying.state, dying.health, dying.frames_dying) = (State::Dying, 0, 85);
        World::new(rules, land, vec![dying])
    }

    fn the_grave(world: &World) -> &Grave {
        world.bodies.graves().next().expect("there is a grave")
    }

    #[test]
    fn a_grave_bounces_to_rest_in_the_hole_that_the_death_has_made() {
        // The worked example of specs/08, "The grave's movement". The hole goes down to row 637.
        let orders = [Orders::default()];
        let place = vector(100 * 65536, 39190527);
        let mut world = about_to_leave_a_grave(place, 604, Rules::default()).advance(&orders);
        let mut seen = vec![(39190527, -131072)];
        while !the_grave(&world).resting {
            let grave = the_grave(&world);
            assert_eq!((grave.position.x, world.unrest), (place.x, 12));
            world = world.advance(&orders);
            let grave = the_grave(&world);
            seen.push((grave.position.y.units(), grave.speed_down.units()));
        }
        assert_eq!(seen[1], (39075183, -115344));
        // The first contact comes 27 frames after the grave was made, and the second 24 frames later.
        assert_eq!((seen[27].1, seen[28].1), (293584, -185584));
        assert_eq!(seen[27 + 24..=28 + 24], [(41578961, 176160), (41587602, -115131)]);

        let bounces: Vec<(i32, i32)> = seen
            .windows(2)
            .map(|pair| (pair[0].1, pair[1].1))
            .filter(|(before, after)| before > after)
            .collect();
        let expected = [
            (293584, -185584),
            (176160, -115131),
            (105061, -72472),
            (69080, -50884),
            (43484, -35526),
            (27386, 0),
        ];
        assert_eq!(bounces, expected);
        // It has moved for 89 frames, the one in which it was made among them, and rests in the 90th.
        assert_eq!((seen.len(), world.unrest), (90, 11));
        let floor = 636 * 65536 - 1;
        assert_eq!(*seen.last().unwrap(), (floor, 0));
    }

    #[test]
    fn a_blast_moves_a_grave_again_and_the_world_waits_for_it() {
        let orders = [Orders::default()];
        let place = Vector::ZERO.offset_pixels(100, 170);
        let mut world = about_to_leave_a_grave(place, 177, Rules::default()).advance(&orders);
        while !world.is_settled() {
            world = world.advance(&orders);
        }
        let before = the_grave(&world).clone();
        let center = before.position.offset_pixels(10, 20);
        let spent = Projectile { fuse: 0, ..Projectile::launch(center, Vector::ZERO) };
        world.rules.gravity = Fixed::ZERO;
        world.bodies.add_projectile(spent);
        let world = world.advance(&orders);
        let grave = the_grave(&world).clone();
        assert_eq!((grave.position, world.unrest), (before.position, 12));
        assert!(grave.speed_down < Fixed::ZERO);
        let moved = world.advance(&orders);
        let pushed = the_grave(&moved);
        assert_eq!(pushed.position, before.position + Vector::new(Fixed::ZERO, grave.speed_down));
    }

    #[test]
    fn a_grave_and_the_others_pass_through_each_other() {
        // It falls onto somebody's head, and a projectile flies through it.
        let place = Vector::ZERO.offset_pixels(100, 150);
        let mut world = World::new(Rules::default(), flat_floor(), vec![standing_at(100)]);
        world.bodies.add_grave(place, 0);
        world
            .bodies
            .add_projectile(Projectile::launch(place.offset_pixels(-10, 0), vector(20 * 65536, 0)));
        let mut world = world.advance(&[Orders::default()]);
        let projectile = world.projectiles().next().unwrap();
        assert_eq!(projectile.position.x, place.offset_pixels(10, 0).x);
        while !the_grave(&world).resting {
            world = world.advance(&[Orders::default()]);
        }
        assert_eq!(the_grave(&world).position.y.pixel(), 174);
        let stander = world.character(0);
        assert_eq!((stander.state, stander.position), (State::Standing, standing_at(100).position));
    }

    #[test]
    fn a_grave_in_the_water_is_gone_at_the_kill_line() {
        let rules = Rules { water_row: 140, kill_row: 160, ..Rules::default() };
        let place = Vector::ZERO.offset_pixels(100, 150);
        let orders = [Orders::default()];
        let mut world = about_to_leave_a_grave(place, 699, rules).advance(&orders);
        // The place of the dead has closed up behind it.
        assert_eq!((the_grave(&world).lost, the_grave(&world).place_in_order), (false, 1));
        world = world.advance(&orders);
        // -131072 * 52428 / 65536 is -104856, and the water pulls with 19660.
        let grave = the_grave(&world);
        assert_eq!((grave.speed_down.units(), grave.lost), (-104856 + 19660, true));
        while world.bodies.graves().next().is_some() {
            assert_eq!(world.unrest, 12);
            assert!(the_grave(&world).position.y.pixel() < 160);
            world = world.advance(&orders);
        }
        assert_eq!((world.bodies.order.len(), world.bodies.graves_made()), (0, 1));
        // It was still moving in the frame in which it went.
        assert_eq!(world.unrest, 12);
    }

    #[test]
    fn a_grave_acts_right_after_its_own_team() {
        // The grave gets into the water in the frame in which somebody beside it goes off.
        let speed_after_blast_of_team = |team| {
            let place = Vector::ZERO.offset_pixels(100, 150);
            let mut dying = Character::standing_at(place, Facing::Right);
            (dying.state, dying.health, dying.frames_dying) = (State::Dying, 0, 85);
            dying.team = team;
            let rules = Rules { water_row: 140, kill_row: 300, ..Rules::default() };
            let mut world =
                World::new(rules, Land::empty(1000, 400), vec![standing_at(900), dying]);
            world.character_mut(0).position.y = Fixed::ZERO;
            world.bodies.add_grave(place, 0);
            world.bodies.graves_mut().for_each(|grave| grave.speed_down = Fixed::ZERO);
            let world = world.advance(&[Orders::default(); 2]);
            let graves: Vec<&Grave> = world.bodies.graves().collect();
            assert_eq!([graves[0].team, graves[1].team], [0, team]);
            assert!(graves[0].lost && graves[0].in_water);
            graves[0].speed_down.units()
        };
        // Somebody of its own team comes before its step, and the blast throws it up.
        assert!(speed_after_blast_of_team(0) < 0);
        // By the time the next team acts, it takes no blasts any more.
        assert_eq!(speed_after_blast_of_team(1), 19660);
    }

    #[test]
    fn nothing_touches_a_character_that_is_dying() {
        let mut dying = standing_at(200);
        (dying.state, dying.health) = (State::Dying, 0);
        let mut world = World::new(Rules::default(), Land::empty(1000, 400), vec![dying.clone()]);
        world.set_off(Blast::of_launcher(dying.position));
        let world = world.advance(&[Orders::default()]);
        assert_eq!(
            (world.character(0).position, world.character(0).velocity),
            (dying.position, Vector::ZERO)
        );
        assert_eq!(world.character(0).state, State::Dying);
    }

    #[test]
    fn projectiles_go_off_after_they_moved_and_before_characters_act() {
        let dropping_from = |row| {
            let velocity = Vector::new(Fixed::ZERO, Fixed::PIXEL);
            let place = Vector::ZERO.offset_pixels(100, row);
            Projectile { fuse: 0, ..Projectile::launch(place, velocity) }
        };
        let mut world = world_with(flat_floor(), standing_at(160));
        for row in [50, 100] {
            world.bodies.add_projectile(dropping_from(row));
        }
        let world = world.advance(&press(Controls { right: true, ..Controls::default() }));

        let rows: Vec<i32> = world.blasts.iter().map(|blast| blast.center.y.pixel()).collect();
        assert_eq!(rows, [51, 101]);
        assert_eq!(world.projectiles().count(), 0);
        // The character was hit before it could take its step.
        let character = world.character(0);
        assert!(character.health < 100);
        assert_eq!(character.position, standing_at(160).position);
        assert!(world.advance(&press(Controls::default())).blasts.is_empty());
    }
}
