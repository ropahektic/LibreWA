//! What a blast does: a hole in the land, damage and a push.
//!
//! Rules: specs/07-blast.md; the blast of a dying character in 08.

use crate::character::{Character, State};
use crate::contact::direction_of_motion;
use crate::fixed::Fixed;
use crate::grave::Grave;
use crate::land::Land;
use crate::rope::keys::{let_go, lose_hold};
use crate::rules::Rules;
use crate::vector::Vector;

/// Characters pushed this fast (horizontal plus vertical) fly off; slower ones tumble.
const BLOWN_SPEED: Fixed = Fixed::from_pixels(7);
/// How much of a push a grave takes: 32768.
const GRAVE_SHARE: Fixed = Fixed::ratio(1, 2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blast {
    pub center: Vector,
    /// The health it takes right at the center. How far it reaches depends on this too.
    pub damage: i32,
    /// How hard it pushes, in percent.
    pub strength: i32,
}

impl Blast {
    pub fn of_bazooka(center: Vector) -> Blast {
        Blast { center, damage: 50, strength: 100 }
    }

    /// The end of a character at `position`.
    pub fn of_death(position: Vector) -> Blast {
        Blast { center: position.offset_pixels(0, 10), damage: 30, strength: 100 }
    }

    /// How far characters feel it.
    fn reach(&self) -> Fixed {
        Fixed::from_pixels((self.damage + 2) * 2)
    }

    /// The radius of the hole, in pixels: near the damage. This odd way to get there is the rule, with
    /// every division rounding down before the next step.
    pub fn hole_radius(&self) -> i32 {
        self.damage * 15 / 100 * 94 / 15 + 6
    }

    pub fn dig(&self, land: &mut Land) {
        land.remove_disc(self.center.x.pixel(), self.center.y.pixel(), self.hole_radius());
    }

    /// Hurts and pushes one character, however much land there is in between.
    pub fn hit(&self, character: &mut Character, rules: &Rules) {
        if matches!(character.state, State::Dying | State::Drowning) {
            return;
        }
        let (damage, push) = self.effect_at(character.position, Fixed::ONE);
        character.velocity = character.velocity + push;
        if character.state == State::Rope && self.reaches_rope(character) {
            let_go(character, rules);
        }
        if damage > 0 {
            self.hurt(character, damage, rules);
        }
    }

    /// Pushes a grave up or down, half as hard as it would push a character there.
    pub fn push_grave(&self, grave: &mut Grave) {
        if !grave.lost {
            grave.speed_down += self.effect_at(grave.position, GRAVE_SHARE).1.y;
        }
    }

    /// The damage at this place, and the push for a body that takes this `share` of it. Where there is
    /// no damage there is no push.
    fn effect_at(&self, position: Vector, share: Fixed) -> (i32, Vector) {
        let offset = position - self.center;
        let distance = offset.coarse_length();
        let damage = self.damage_at(distance);
        (damage, self.push(offset.divided_by_length(distance), damage, share))
    }

    /// The share of the reach that is left at this distance is the share of the damage done.
    fn damage_at(&self, distance: Fixed) -> i32 {
        let reach = self.reach();
        if distance > reach {
            return 0;
        }
        let closeness = (reach - distance).divided_by(reach);
        closeness.times(self.damage).pixel()
    }

    /// The speed given in `direction`, a vector of length 1.
    fn push(&self, direction: Vector, damage: i32, share: Fixed) -> Vector {
        let along = |part: Fixed| self.share_of_push(part.fraction_of(damage, 5), share);
        Vector::new(along(direction.x), along(direction.y))
    }

    /// The share comes before the strength, and each of the two rounds on its own.
    fn share_of_push(&self, full: Fixed, share: Fixed) -> Fixed {
        full.scaled_by(share).fraction_of(self.strength, 100)
    }

    /// Takes health and breaks off whatever the character was doing.
    fn hurt(&self, character: &mut Character, damage: i32, rules: &Rules) {
        character.lose_health(damage);
        if character.state == State::Rope {
            lose_hold(character, rules);
        }
        let Vector { x, y } = character.velocity;
        if x.abs() + y.abs() >= BLOWN_SPEED {
            character.enter(State::Blown);
        } else {
            character.tumble();
        }
        if let Some(direction) = direction_of_motion(character) {
            character.facing = direction;
        }
    }

    /// Whether the character or one of the points that its rope runs through is near enough to
    /// tear it off. Distance is measured along the axes here. The rope's own end is not looked at.
    fn reaches_rope(&self, character: &Character) -> bool {
        let is_near = |point: Vector| {
            let Vector { x, y } = point - self.center;
            x.abs() + y.abs() < self.reach()
        };
        let mut points = character.rope.chain.iter().flat_map(|chain| chain.points_before_end());
        is_near(character.position) || points.any(is_near)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::angle::Angle;
    use crate::character::Facing;
    use crate::rope::chain::Chain;

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    fn hit(blast: Blast, character: &Character) -> Character {
        let mut character = character.clone();
        blast.hit(&mut character, &Rules::default());
        character
    }

    /// 104 pixels is where the bazooka's blast ends.
    fn standing_away(pixels: i32) -> Character {
        Character::standing_at(Vector::ZERO.offset_pixels(pixels, 0), Facing::Left)
    }

    #[test]
    fn a_close_hit_throws_the_character_away() {
        // The first worked example of specs/07, "Damage and push".
        let blast = Blast::of_bazooka(vector(34668544, 6537435));
        let before = Character::standing_at(vector(34144256, 6684672), Facing::Right);
        let after = hit(blast, &before);
        assert_eq!((after.health, after.velocity), (54, vector(-584660, 164183)));
        assert_eq!((after.state, after.facing), (State::Blown, Facing::Left));
        assert_eq!(after.position, before.position);
    }

    #[test]
    fn a_grave_takes_half_the_push_rounded_down() {
        let pushed = |strength, push, share| {
            let blast = Blast { strength, ..Blast::of_bazooka(Vector::ZERO) };
            blast.share_of_push(Fixed::from_units(push), share).units()
        };
        // The four recorded pairs.
        for (full, half) in [(49181, 24590), (253075, 126537), (371265, 185632), (-87162, -43581)] {
            assert_eq!(pushed(100, full, GRAVE_SHARE), half);
            assert_eq!(pushed(100, full, Fixed::ONE), full);
        }
        // Down is toward minus infinity, and comes before the strength: -3 gives -2, and half of that.
        assert_eq!([pushed(100, -3, GRAVE_SHARE), pushed(50, -3, GRAVE_SHARE)], [-2, -1]);
    }

    #[test]
    fn a_grave_only_gets_the_push_up_or_down() {
        // The same place as in the first worked example, where a character gets (-584660, 164183).
        let blast = Blast::of_bazooka(vector(34668544, 6537435));
        let place = vector(34144256, 6684672);
        let before = Grave { speed_down: Fixed::from_units(1000), ..Grave::rising_from(place, 0) };
        let mut grave = before.clone();
        blast.push_grave(&mut grave);
        let speed_down = Fixed::from_units(1000 + 82091);
        assert_eq!(grave, Grave { speed_down, ..before.clone() });

        for (far, lost) in [(103, false), (0, true)] {
            let position = before.position.offset_pixels(far, 0);
            let before = Grave { position, lost, ..before.clone() };
            let mut grave = before.clone();
            Blast::of_bazooka(place.offset_pixels(0, 10)).push_grave(&mut grave);
            assert_eq!(grave, before);
        }
    }

    #[test]
    fn a_distant_hit_makes_the_character_tumble() {
        // The second worked example.
        let blast = Blast::of_bazooka(vector(55688501, 35782655));
        let mut before = Character::standing_at(vector(49643520, 35848192), Facing::Left);
        before.state = State::Walking;
        let after = hit(blast, &before);
        assert_eq!((after.health, after.velocity), (95, vector(-65706, 712)));
        assert_eq!((after.state, after.facing), (State::Tumbling, Facing::Left));
    }

    #[test]
    fn a_blast_right_on_the_character_hurts_most_but_does_not_push() {
        let after = hit(Blast::of_bazooka(Vector::ZERO), &standing_away(0));
        assert_eq!((after.health, after.velocity), (50, Vector::ZERO));
        assert_eq!(after.state, State::Tumbling);
    }

    #[test]
    fn at_the_edge_of_its_reach_a_blast_does_nothing() {
        for pixels in [103, 104, 105, 500] {
            let before = standing_away(pixels);
            assert_eq!(hit(Blast::of_bazooka(Vector::ZERO), &before), before, "{pixels}");
        }
    }

    #[test]
    fn health_stops_at_zero_and_is_not_given_back() {
        let health_after = |health| {
            let before = Character { health, ..standing_away(10) };
            hit(Blast::of_bazooka(Vector::ZERO), &before).health
        };
        assert_eq!([20, 0, -3].map(health_after), [0, 0, -3]);
    }

    #[test]
    fn the_drowning_are_left_alone() {
        let before = Character { state: State::Drowning, ..standing_away(10) };
        assert_eq!(hit(Blast::of_bazooka(Vector::ZERO), &before), before);
    }

    /// Hangs 200 pixels below an anchor, far to the right of the map's corner.
    fn hanging() -> Character {
        let position = Vector::ZERO.offset_pixels(500, 300);
        let anchor = position.offset_pixels(0, -200);
        let chain = Chain::straight(anchor, Fixed::from_pixels(200), Angle::ZERO).unwrap();
        let mut character = Character::standing_at(position, Facing::Right);
        character.state = State::Rope;
        character.rope.chain = Some(chain);
        character
    }

    #[test]
    fn a_blast_near_the_rope_cuts_it_without_hurting() {
        let near_anchor = |right| hanging().position.offset_pixels(right, -200);
        let after = hit(Blast::of_bazooka(near_anchor(103)), &hanging());
        assert_eq!((after.state, after.health), (State::RopeFall, 100));
        assert_eq!((after.rope.chain, after.velocity), (None, Vector::ZERO));

        let missed = hit(Blast::of_bazooka(near_anchor(104)), &hanging());
        assert_eq!(missed, hanging());
    }

    #[test]
    fn a_character_that_is_hit_lets_go_of_the_rope() {
        let blast = Blast::of_bazooka(hanging().position.offset_pixels(-10, 0));
        let after = hit(blast, &hanging());
        assert_eq!((after.state, after.rope.chain), (State::Blown, None));
        assert_eq!(after.fall_hurt, Rules::default().fall_damage);
        assert_eq!(after.facing, Facing::Right);
    }

    #[test]
    fn the_hole_grows_with_the_damage() {
        let radius = |damage| Blast { center: Vector::ZERO, damage, strength: 100 }.hole_radius();
        assert_eq!([50, 75, 100].map(radius), [49, 74, 100]);
    }
}
