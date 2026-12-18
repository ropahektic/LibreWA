//! What is left of a character: a stone that jumps up, falls, and bounces until it lies still.
//!
//! Rules: specs/08-bodies-after-the-shot.md, "The grave" and "The grave's movement".

use crate::fixed::Fixed;
use crate::flight::is_wake_up_frame;
use crate::land::Land;
use crate::outline::GRAVE;
use crate::rules::Rules;
use crate::sweep::{move_until_contact, MAX_CONTACTS_PER_FRAME};
use crate::vector::Vector;
use crate::water;
use crate::world::Scene;

/// The speed it starts with: 131072 upward.
const RISE: Fixed = Fixed::from_pixels(-2);
/// How much speed land gives back: 39321.
const BOUNCE: Fixed = Fixed::ratio(6, 10);
/// How much speed is left after each frame in the water: 52428.
const WATER_DAMPING: Fixed = Fixed::ratio(8, 10);

/// Nothing but land is in the way of a grave, and a grave is in nobody's way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grave {
    /// How many graves were made before it.
    pub number: usize,
    /// That of the character that died. The grave acts right after its team.
    pub team: usize,
    pub position: Vector,
    /// Pixels per frame. Nothing ever moves a grave sideways, so it only touches floors and ceilings,
    /// and friction has nothing to slow down.
    pub speed_down: Fixed,
    pub in_water: bool,
    /// It has been in the water for long enough that nothing stops or pushes it any more.
    pub lost: bool,
    /// Gravity pulled in the latest frame and nothing held against it.
    pub gravity_applied: bool,
    /// At rest: flight can be skipped until something moves it.
    pub resting: bool,
    /// Its place in the movement order, from 1 on.
    pub place_in_order: i32,
}

impl Grave {
    pub fn rising_from(position: Vector, number: usize) -> Grave {
        Grave {
            number,
            team: 0,
            position,
            speed_down: RISE,
            in_water: false,
            lost: false,
            gravity_applied: false,
            resting: false,
            place_in_order: 0,
        }
    }

    pub fn is_moving(&self) -> bool {
        self.speed_down != Fixed::ZERO || self.in_water || self.gravity_applied
    }

    /// Moves through one frame.
    pub fn fly(&mut self, scene: &Scene) {
        let Scene { land, rules, .. } = *scene;
        if self.resting && !self.is_moving() && !is_wake_up_frame(self.place_in_order, scene) {
            return;
        }
        // Skipping off the water takes speed along it, which a grave does not have.
        self.in_water = self.position.y.pixel() > rules.water_row;
        self.gravity_applied = !self.in_water && !self.lies_still(land);
        if self.in_water {
            self.speed_down = water::sunk(self.velocity(), WATER_DAMPING).y;
        } else if self.gravity_applied {
            self.speed_down += rules.gravity;
        }

        self.travel(land, rules);
        if !self.in_water && self.position.y.pixel() >= rules.kill_row {
            self.position.y = Fixed::from_pixels(rules.kill_row);
            self.in_water = true;
        }
        self.speed_down = self.velocity().limited_to(rules.speed_cap).y;
        if self.lies_still(land) {
            self.gravity_applied = false;
        }
        self.resting = !self.is_moving();
    }

    fn velocity(&self) -> Vector {
        Vector::new(Fixed::ZERO, self.speed_down)
    }

    fn is_blocked(&self, place: Vector, land: &Land) -> bool {
        !self.lost && land.overlaps(&GRAVE, place)
    }

    fn lies_still(&self, land: &Land) -> bool {
        self.speed_down == Fixed::ZERO && self.is_blocked(self.position.offset_pixels(0, 1), land)
    }

    /// Covers the frame's distance, and bounces off whatever land is above or below.
    fn travel(&mut self, land: &Land, rules: &Rules) {
        let mut time_left = Fixed::ONE;
        for _ in 0..MAX_CONTACTS_PER_FRAME {
            let mut position = self.position;
            let obstacle_at = |place| self.is_blocked(place, land).then_some(());
            let contact =
                move_until_contact(&mut position, self.velocity(), &mut time_left, obstacle_at);
            self.position = position;
            if contact.is_none() {
                return;
            }
            self.speed_down = -self.speed_down.scaled_by(BOUNCE);
            if self.speed_down.abs() < rules.stop_threshold {
                self.speed_down = Fixed::ZERO;
            }
        }
    }

    /// What it does after its team has acted.
    pub fn act(&mut self) {
        self.lost |= self.in_water;
    }

    /// Whether it has sunk as far as anything can, where it leaves the world.
    pub fn is_at_kill_line(&self, rules: &Rules) -> bool {
        self.position.y.pixel() >= rules.kill_row
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::tests::{flat_floor, land_where};

    /// A grave at 100.0 pixels from the left.
    fn grave_at(y: i32, speed_down: i32) -> Grave {
        let position = Vector::new(Fixed::from_pixels(100), Fixed::from_units(y));
        let speed_down = Fixed::from_units(speed_down);
        Grave { speed_down, ..Grave::rising_from(position, 0) }
    }

    fn fly(grave: &mut Grave, frame: i32, land: &Land, rules: &Rules) {
        grave.fly(&Scene { kegs: &[], boxes: &[], frame, land, rules });
    }

    fn place_and_speed(grave: &Grave) -> (i32, i32) {
        (grave.position.y.units(), grave.speed_down.units())
    }

    #[test]
    fn a_grave_is_five_rows_tall_and_seven_columns_wide() {
        let rules = Rules::default();
        let falls_past = |land: &Land| {
            let mut grave = grave_at(150 * 65536, 10 * 65536);
            fly(&mut grave, 1, land, &rules);
            grave.position.y.pixel() > 155
        };
        for column in [97, 103] {
            assert!(!falls_past(&land_where(|at, row| at == column && row == 157)));
        }
        for column in [96, 104] {
            assert!(falls_past(&land_where(|at, row| at == column && row == 157)));
        }
        // Two rows below the anchor, and as many above it: the next pixel is free or a contact.
        let turns_round = |row: i32, pixels: i32| {
            let mut grave = grave_at(row * 65536, pixels * 65536);
            let gap = land_where(|_, row| !(146..155).contains(&row));
            fly(&mut grave, 1, &gap, &rules);
            grave.speed_down.units().signum() != pixels.signum()
        };
        assert!(!turns_round(151, 1) && turns_round(152, 1));
        assert!(!turns_round(149, -1) && turns_round(148, -1));
    }

    #[test]
    fn a_ceiling_throws_a_grave_back_down() {
        // The outline just fits under row 147: the first pixel upward is a contact.
        let cave = land_where(|_, row| row <= 147);
        let mut grave = grave_at(150 * 65536, -131072);
        fly(&mut grave, 1, &cave, &Rules::default());
        // 115344 * 39321 / 65536 is 69205.3, and upward that rounds to 69206.
        assert_eq!(place_and_speed(&grave), (150 * 65536 + 69206, 69206));
    }

    #[test]
    fn a_weak_bounce_is_none() {
        let (land, rules) = (flat_floor(), Rules::default());
        let floor = 175 * 65536 - 1;
        // Gravity makes 43114 and 43692 of these: 25868 and 26214 come back, and from 26214 on it goes.
        let mut stopped = grave_at(floor, 27386);
        fly(&mut stopped, 1, &land, &rules);
        assert_eq!(place_and_speed(&stopped), (floor, 0));
        assert!(stopped.resting && !stopped.is_moving());
        let mut bounced = grave_at(floor, 43692 - 15728);
        fly(&mut bounced, 1, &land, &rules);
        assert_eq!(place_and_speed(&bounced), (floor - 26214, -26214));
    }

    #[test]
    fn a_resting_grave_notices_missing_ground_only_on_its_wake_up_frame() {
        let (floor, open, rules) = (flat_floor(), Land::empty(1000, 400), Rules::default());
        let mut grave = Grave { place_in_order: 3, ..grave_at(174 * 65536, 0) };
        fly(&mut grave, 1, &floor, &rules);
        assert!(grave.resting);
        fly(&mut grave, 22, &open, &rules);
        assert_eq!((grave.resting, place_and_speed(&grave)), (true, (174 * 65536, 0)));
        fly(&mut grave, 23, &open, &rules);
        assert_eq!((grave.resting, place_and_speed(&grave)), (false, (174 * 65536 + 15728, 15728)));
    }

    #[test]
    fn a_grave_meets_land_in_the_water_only_at_first() {
        let rules = Rules { water_row: 100, kill_row: 180, ..Rules::default() };
        let land = flat_floor();
        let mut grave = grave_at(172 * 65536, 327680);
        fly(&mut grave, 1, &land, &rules);
        // 327680 * 52428 / 65536 + 19660 is 281800, and 39321 / 65536 of that come back.
        assert_eq!(grave.speed_down.units(), -169077);
        assert!(grave.position.y.pixel() <= 174);
        assert!(grave.in_water && !grave.lost);
        grave.act();
        assert!(grave.lost);

        // From -169077 on: each product rounds down.
        let mut speeds = Vec::new();
        while !grave.is_at_kill_line(&rules) {
            fly(&mut grave, 2, &land, &rules);
            grave.act();
            speeds.push(grave.speed_down.units());
        }
        assert_eq!(speeds[..4], [-115600, -72819, -38595, -11216]);
        assert!(speeds.iter().skip(4).all(|&speed| speed > 0));
        assert_eq!(grave.position.y.pixel(), 180);
    }

    #[test]
    fn the_kill_line_holds_a_grave_that_comes_from_the_air() {
        let rules = Rules { water_row: 151, kill_row: 153, ..Rules::default() };
        let mut grave = grave_at(150 * 65536, 10 * 65536);
        fly(&mut grave, 1, &Land::empty(1000, 400), &rules);
        assert_eq!((grave.position.y.units(), grave.in_water), (153 * 65536, true));
        assert!(grave.is_at_kill_line(&rules));
    }

    #[test]
    fn a_grave_falls_no_faster_than_the_cap() {
        let mut grave = grave_at(0, 2097152);
        fly(&mut grave, 1, &Land::empty(1000, 400), &Rules::default());
        assert_eq!(place_and_speed(&grave), (2097152 + 15728, 2097152));
    }
}
