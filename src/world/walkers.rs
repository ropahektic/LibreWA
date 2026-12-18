//! Walkers in the world: the keys of whoever dropped them, the herd, and the walker that a launched one
//! turns into.
//!
//! Rules: specs/10-weapons.md, "Block W".

use super::World;
use crate::bodies::Body;
use crate::character::Facing;
use crate::controls::Orders;
use crate::fixed::Fixed;
use crate::launcher::drop_body;
use crate::projectile::Projectile;
use crate::unrecorded::THROW_SETTINGS_AT_START;
use crate::walker::OWNERS_JUMP;
use crate::weapon_record::{FireKey, WeaponRecord, HERD_WALKER};

/// Frames from one herd walker to the next.
const HERD_GAP: i32 = 25;

/// Herd walkers that are still to come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Herd {
    /// The number of the character that drops them.
    pub owner: usize,
    pub left: i32,
    /// Frames until the next one.
    pub clock: i32,
}

impl World {
    /// The keys of a character with bodies out reach those first. A press of the fire key that one of them
    /// takes does nothing else, and nor do left and right while a walker of its flies.
    pub(super) fn reach_bodies_out(&mut self, number: usize, orders: &mut Orders) {
        let controls = &mut orders.controls;
        let is_idle = self.bodies.characters[number].state.is_idle();
        let jumps = is_idle && controls.jumps + controls.back_jumps > 0;
        let turns = i32::from(controls.right) - i32::from(controls.left);
        let (frame, random) = (self.frame, &mut self.random);
        let (mut took_fire, mut flies) = (false, false);
        for body in &mut self.bodies.order {
            let Body::Projectile(projectile) = body else {
                continue;
            };
            if projectile.owner != Some(number) {
                continue;
            }
            if controls.fire {
                took_fire |= press_fire_on(projectile);
            }
            let Some(walk) = &mut projectile.walk else {
                continue;
            };
            if walk.heading.is_some() {
                walk.turn(turns);
                flies = true;
            } else if jumps && walk.walks() {
                projectile.velocity = walk.jump(OWNERS_JUMP, random, frame);
            }
        }
        if took_fire {
            controls.fire = false;
        }
        if flies {
            (controls.left, controls.right) = (false, false);
        }
    }

    /// The first herd walker sets the herd going; the others follow from wherever the character is.
    pub(super) fn start_herd(&mut self, owner: usize, record: &'static WeaponRecord) {
        let is_running = self.herds.iter().any(|herd| herd.owner == owner);
        let left = self.bodies.characters[owner].herd_size - 1;
        if record == HERD_WALKER && !is_running && left > 0 {
            self.herds.push(Herd { owner, left, clock: HERD_GAP });
        }
    }

    pub(super) fn run_herds(&mut self) {
        for index in 0..self.herds.len() {
            let herd = &mut self.herds[index];
            herd.clock -= 1;
            if herd.clock > 0 {
                continue;
            }
            (herd.clock, herd.left) = (HERD_GAP, herd.left - 1);
            let owner = herd.owner;
            if !self.bodies.is_present(owner) {
                continue;
            }
            let walker = drop_body(&mut self.bodies.characters[owner], HERD_WALKER);
            self.bodies.add_projectile(Projectile { owner: Some(owner), ..walker });
        }
        self.herds.retain(|herd| herd.left > 0);
    }

    /// A launched walker comes down as a walker, with its speed, walking the way it flew.
    pub(super) fn land_walker(&mut self, from: &Projectile, record: &'static WeaponRecord) {
        let facing = if from.velocity.x >= Fixed::ZERO { Facing::Right } else { Facing::Left };
        let walker =
            Projectile::launch(record, THROW_SETTINGS_AT_START, from.position, from.velocity);
        self.bodies.add_projectile(Projectile { owner: from.owner, ..walker.walking(facing) });
    }
}

/// Returns whether the body took the press.
fn press_fire_on(projectile: &mut Projectile) -> bool {
    match projectile.record.fire_key {
        FireKey::Nothing => false,
        FireKey::SetsOff | FireKey::Lands => {
            projectile.spent = true;
            true
        }
        FireKey::Flies => {
            let Some(walk) = &mut projectile.walk else {
                return false;
            };
            if walk.released {
                return false;
            }
            walk.take_off_or_let_go(&mut projectile.velocity);
            true
        }
    }
}
