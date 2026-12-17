//! The world's random numbers. They follow from where the sequence stands and from the frame, so the same
//! game always draws the same ones.
//!
//! Rules: specs/10-weapons.md, "Pieces"; who draws when is in 06, 07, 08 and 10, "Random draws".

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Random {
    /// The latest number drawn.
    latest: u32,
}

impl Random {
    /// A sequence that goes on after this number.
    pub const fn after(latest: u32) -> Random {
        Random { latest }
    }

    pub const fn latest(self) -> u32 {
        self.latest
    }

    pub fn draw(&mut self, frame: i32) -> u32 {
        let moved = self.latest.wrapping_add_signed(frame);
        self.latest = moved.wrapping_mul(1664525).wrapping_add(1013904223);
        self.latest
    }

    /// Lets so many draws go by that decide nothing here, but after which all others come out differently.
    pub fn skip(&mut self, draws: i32, frame: i32) {
        for _ in 0..draws {
            self.draw(frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_number_follows_from_the_one_before_and_the_frame() {
        let mut random = Random::default();
        // (0 + 0) * 1664525 + 1013904223, and then (1013904223 + 2) * 1664525 + 1013904223 modulo 2^32.
        assert_eq!(random.draw(0), 1013904223);
        let second = (1013904225_u64 * 1664525 + 1013904223) % (1 << 32);
        assert_eq!(u64::from(random.draw(2)), second);
        assert_eq!(u64::from(random.latest()), second);
    }

    #[test]
    fn skipped_draws_count() {
        let (mut drawn, mut skipped) = (Random::after(77), Random::after(77));
        for _ in 0..3 {
            drawn.draw(500);
        }
        skipped.skip(3, 500);
        assert_eq!(drawn, skipped);
    }
}
