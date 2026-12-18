//! The numbers and options a game can be set up with.
//!
//! Rules: the tables at the top of specs/02, 03 and 04. The defaults are the standard settings.

use crate::aim::GroundAim;
use crate::cloud::CloudRules;
use crate::fixed::Fixed;
use crate::flame::FireRules;
use crate::picture::{Cut, Picture};
use crate::thruster::ThrusterRules;

/// The settings that shape movement. [`Rules::default`] is an endless map with the standard
/// settings: its sides and its water are far away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rules {
    /// Added to the downward speed each frame of flight.
    pub gravity: Fixed,
    /// How much speed along a surface survives hitting it, in percent.
    pub friction: i32,
    /// How much speed a wall gives back.
    pub wall_bounce: Fixed,
    /// How much speed a floor or ceiling gives back.
    pub floor_bounce: Fixed,
    /// After a bounce, a body slower than this (horizontal plus vertical) stops.
    pub stop_threshold: Fixed,
    /// Neither speed component ever exceeds this.
    pub speed_cap: Option<Fixed>,
    /// Sideways speed that the air gives a projectile each frame, positive to the right.
    pub wind: Fixed,
    /// Bodies are in the water below this pixel row, but not yet in the row itself.
    pub water_row: i32,
    /// A body that gets down to this pixel row is gone.
    pub kill_row: i32,
    /// How many points a hard fall takes; 0 turns fall damage off.
    pub fall_damage: i32,
    /// How many times the usual health every loss takes: 2 while a team has doubled the damage.
    pub damage_factor: i32,
    /// A jumper needs ground right below to land, so it cannot land on the side of a corner.
    pub landing_needs_support: bool,
    /// Hitting the head turns a tumble into a slide, or back, like any other contact.
    pub head_contact_changes_tumble: bool,
    /// Fast bodies tumble instead of slide after a contact.
    pub fast_contact_tumbles: bool,
    /// A new walk in the same direction has to wait until a steady walk would have come as far.
    pub walks_need_a_pause: bool,
    /// How far from a character the middle of its beam may be, in pixels across and down together. 0
    /// means anywhere.
    pub beam_range: i32,
    pub thruster: ThrusterRules,
    /// How much of the wind a glider gets, in percent.
    pub glider_wind_share: i32,
    /// The shapes of all beams, by their numbers.
    pub beam_pictures: Vec<Picture>,
    /// What the tools that dig cut out of the land. No spec gives these shapes.
    pub cut_pictures: Vec<(Cut, Picture)>,
    /// How likely each thing is that a box can hold, when chance decides it. Empty: nobody draws.
    pub box_weights: Vec<i32>,
    pub clouds: CloudRules,
    /// The sides of the map. Only the rope cares about them.
    pub map_left: Fixed,
    pub map_right: Fixed,
    pub rope: RopeRules,
    pub fire: FireRules,
    /// How hard seekers are pulled toward their target. At 0 they are not.
    pub seek_scale: i32,
    /// New bodies start unsettled: not resting, and pulled down even where they lie, until they first
    /// come to rest (10, Block P, "The resting mark at the start: -1").
    pub bodies_start_unsettled: bool,
    /// How many random draws a blast makes for each character it hurts, in 500ths of the damage (07,
    /// "Random draws"). Nothing depends on them but what comes later.
    pub hit_draw_share: i32,
    /// Which of its two records the small splitter has (10, Block P): the stronger one with five pieces.
    pub strong_splitter: bool,
}

/// The settings of the rope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RopeRules {
    /// The longest shot, and the longest rope.
    pub reach: Fixed,
    /// How often the rope may stick in one turn after the first time. A negative number means as
    /// often as you like.
    pub extra_shots: i32,
    pub turn_end_hold: TurnEndHold,
    /// Nobody on the ground aims lower than this.
    pub aim_floor: GroundAim,
    /// Firing from the ground brings the aim up to the floor first.
    pub ground_shot_keeps_floor: bool,
    /// How much speed is left after each frame on the rope.
    pub damping: Fixed,
    /// How much speed land gives back to a character that swings into it.
    pub bounce: Fixed,
    /// The fastest swing.
    pub swing_cap: Option<Fixed>,
}

/// Who stays on the rope when the turn ends. If anybody does, having used the rope also still counts
/// after the turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TurnEndHold {
    #[default]
    Nobody,
    /// Whoever is moving. Whoever hangs still stands up.
    Swingers,
    Everybody,
}

impl Rules {
    /// How much speed along a surface is left to a body that has `share` percent of the friction. Both
    /// divisions round, each on its own.
    pub fn friction_share(&self, share: i32) -> Fixed {
        Fixed::ratio(self.friction * share / 100, 100)
    }

    /// The same for a character: 62914 with the standard friction.
    pub fn full_friction(&self) -> Fixed {
        self.friction_share(100)
    }

    /// How much speed survives stepping over a one-pixel edge: 58981 with the standard friction.
    pub fn step_friction(&self) -> Fixed {
        self.full_friction().fraction_of(30, 32)
    }
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            gravity: Fixed::ratio(24, 100), // 15728
            friction: 96,
            wall_bounce: Fixed::ratio(6, 10), // 39321
            floor_bounce: Fixed::ZERO,
            stop_threshold: Fixed::ratio(4, 10), // 26214
            speed_cap: Some(Fixed::from_pixels(32)),
            wind: Fixed::ZERO,
            water_row: i32::MAX,
            kill_row: i32::MAX,
            fall_damage: 50,
            damage_factor: 1,
            landing_needs_support: true,
            head_contact_changes_tumble: false,
            fast_contact_tumbles: true,
            walks_need_a_pause: false,
            beam_range: 0,
            thruster: ThrusterRules::default(),
            glider_wind_share: 100,
            beam_pictures: Vec::new(),
            cut_pictures: Vec::new(),
            box_weights: Vec::new(),
            clouds: CloudRules::default(),
            map_left: Fixed::from_pixels(-16384),
            map_right: Fixed::from_pixels(16384),
            rope: RopeRules::default(),
            fire: FireRules::default(),
            seek_scale: 0,
            bodies_start_unsettled: false,
            hit_draw_share: 25,
            strong_splitter: true,
        }
    }
}

impl Default for RopeRules {
    fn default() -> RopeRules {
        RopeRules {
            reach: Fixed::from_pixels(462),
            extra_shots: -1,
            turn_end_hold: TurnEndHold::Nobody,
            aim_floor: GroundAim::LEVEL,
            ground_shot_keeps_floor: true,
            damping: Fixed::ratio(985, 1000), // 64552
            bounce: Fixed::ratio(6, 10),      // 39321
            swing_cap: Some(Fixed::from_pixels(16)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_over_an_edge_costs_a_little_more_than_friction() {
        assert_eq!(Rules::default().step_friction(), Fixed::from_units(58981));
    }

    #[test]
    fn the_standard_numbers_are_those_of_the_specs() {
        let rules = Rules::default();
        let flight =
            [rules.gravity, rules.full_friction(), rules.wall_bounce, rules.stop_threshold];
        assert_eq!(flight.map(Fixed::units), [15728, 62914, 39321, 26214]);
        assert_eq!([rules.rope.damping, rules.rope.bounce].map(Fixed::units), [64552, 39321]);
    }

    #[test]
    fn a_share_of_the_friction_is_first_a_whole_percentage() {
        // 96 * 33 / 100 is 31.68, and 31 * 65536 / 100 is 20316.16.
        let shares = [100, 33, 0].map(|share| Rules::default().friction_share(share).units());
        assert_eq!(shares, [62914, 20316, 0]);
    }
}
