//! The columns of traps (`m<i>_`): where each one is, and how far it is from going off.

use crate::columns::Row;
use loam::trap::{Arming, Trap, TrapFuse};
use loam::{Vector, World};

impl Row<'_> {
    /// The traps on the row, in the order of their columns. No column tells a trap's phase, its place in
    /// the movement order, its grip or whether it rests, so those come from the trap with the same number
    /// in `known`, the world of the frame before. A trap that is new there is as one just dropped.
    pub fn traps(&self, known: &[Trap], frame: i32) -> Result<Vec<Trap>, String> {
        let mut traps = Vec::new();
        for number in 0.. {
            let column = |name: &str| format!("m{number}_{name}");
            if !self.has(&column("on")) {
                break;
            }
            if !self.flag(&column("on"))? {
                continue;
            }
            let position = Vector::new(self.fixed(&column("x"))?, self.fixed(&column("y"))?);
            let velocity = Vector::new(self.fixed(&column("vx"))?, self.fixed(&column("vy"))?);
            let arming = match self.flag(&column("armed"))? {
                true => Arming::Done,
                false => Arming::In(self.number(&column("arm"))?),
            };
            let before = known.get(traps.len()).cloned();
            let trap = before.unwrap_or_else(|| Trap::dropped(position, velocity, frame));
            traps.push(Trap {
                position,
                velocity,
                arming,
                fuse: TrapFuse::Lasts(self.number(&column("fuse"))?),
                is_triggered: self.flag(&column("triggered"))?,
                ..trap
            });
        }
        Ok(traps)
    }
}

/// The value of a trap's column, or `None` if `column` is not one.
pub fn trap_value(world: &World, column: &str) -> Option<String> {
    let (number, name) = column.strip_prefix('m')?.split_once('_')?;
    let number: usize = number.parse().ok()?;
    let trap = world.bodies.traps().nth(number);
    let shown = |value: fn(&Trap) -> i32| trap.map_or(0, value);
    let value = match name {
        "on" => trap.is_some().into(),
        "x" => shown(|trap| trap.position.x.units()),
        "y" => shown(|trap| trap.position.y.units()),
        "vx" => shown(|trap| trap.velocity.x.units()),
        "vy" => shown(|trap| trap.velocity.y.units()),
        "arm" => shown(|trap| match trap.arming {
            Arming::In(time) => time,
            Arming::AtRest | Arming::Done => 0,
        }),
        "fuse" => shown(|trap| match trap.fuse {
            TrapFuse::Lasts(time) => time,
            TrapFuse::Random => 0,
        }),
        "triggered" => shown(|trap| trap.is_triggered.into()),
        "armed" => shown(|trap| trap.is_armed().into()),
        _ => return None,
    };
    Some(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use loam::{Bodies, Land, Rules};

    #[test]
    fn a_trap_shows_how_long_until_it_is_armed() {
        let mut world = World::new(Rules::default(), Land::empty(100, 100), Vec::new());
        let trap = Trap::dropped(Vector::ZERO, Vector::ZERO, 0);
        world.bodies = Bodies::default().with_traps(vec![trap]);
        assert_eq!(trap_value(&world, "m0_on").as_deref(), Some("1"));
        assert_eq!(trap_value(&world, "m0_arm").as_deref(), Some("4000"));
        assert_eq!(trap_value(&world, "m0_fuse").as_deref(), Some("3000"));
        assert_eq!(trap_value(&world, "m1_on").as_deref(), Some("0"));
        assert_eq!(trap_value(&world, "max_speed"), None);
    }
}
