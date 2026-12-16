//! Telling by one number whether two worlds are the same.

use crate::land::Land;
use crate::world::World;
use std::fmt::{self, Write};

/// A number that comes out different for nearly any two different texts.
struct Checksum(u64);

impl Checksum {
    fn new() -> Checksum {
        Checksum(0xCBF2_9CE4_8422_2325)
    }

    fn add(&mut self, byte: u8) {
        self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3);
    }
}

impl Write for Checksum {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        text.bytes().for_each(|byte| self.add(byte));
        Ok(())
    }
}

/// Goes through the debug text because that has every field, also those added later, and is the
/// same on every machine.
pub fn check_world(world: &World) -> u64 {
    let mut check = Checksum::new();
    write!(check, "{:?} {}", world.bodies, world.unrest).expect("a checksum takes any text");
    add_land(&mut check, &world.land);
    check.0
}

pub fn check_land(land: &Land) -> u64 {
    let mut check = Checksum::new();
    add_land(&mut check, land);
    check.0
}

fn add_land(check: &mut Checksum, land: &Land) {
    land.window_pixels().iter().for_each(|&solid| check.add(solid.into()));
}
