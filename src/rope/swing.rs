//! Swinging: how a character on the rope moves in the flight part of a frame.
//!
//! The character keeps only its speed along the arc. It goes along the arc in small turns; the
//! rope may wrap round land or unwind from it on the way, and the character may hit land.

use super::chain::{Chain, Pivot};
use super::shot::figure_angle;
use super::spring;
use crate::angle::{Angle, FULL_TURN_LENGTH};
use crate::character::{Character, State};
use crate::fixed::Fixed;
use crate::obstacles::{Bystander, Obstacles};
use crate::vector::Vector;
use crate::world::Scene;

/// Wraps, unwraps and hits each start a new pass. This many are handled in one frame.
const MAX_PASSES_PER_FRAME: usize = 10;
/// A rope this short does not swing.
const SHORTEST_SWING: Fixed = Fixed::PIXEL;
/// The rope never turns further than this (6553), in full turns, in one pass.
const MAX_TURN: Fixed = Fixed::ratio(1, 10);
/// Within this angle (15073) of pointing straight up from its pivot, a rising rope is slowed down:
/// nearly 83 degrees, so in almost all of the upper half of the circle.
const ASCENT_GATE: Angle = Angle::of_turn(23, 100);
/// Marks a wrap that bends by nothing at all: a full turn, with the sign of the swing.
const WRAP_WITHOUT_BEND: Angle = Angle::FULL_TURN;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pass {
    Finished,
    /// The rope or the speed changed on the way; the rest of the frame starts over with them.
    Interrupted,
}

/// Moves a character that hangs on `chain` through one frame: gravity, then the swing.
/// Bystanders stop it like land does; the rope itself only bends round land.
pub fn swing(
    character: &mut Character,
    chain: &mut Chain,
    bystanders: &[Bystander],
    scene: &Scene,
) {
    character.velocity.y += scene.rules.gravity;
    character.gravity_applied = true;
    let (damping, ascent_gate) = match character.state {
        State::SpringRope => (spring::DAMPING, spring::ASCENT_GATE),
        _ => (scene.rules.rope.damping, ASCENT_GATE),
    };
    character.velocity = character.velocity.scaled_by(damping);

    for _ in 0..MAX_PASSES_PER_FRAME {
        let obstacles = Obstacles::in_scene(character.position, scene, bystanders);
        if swing_pass(character, chain, &obstacles, scene) == Pass::Finished {
            break;
        }
    }
    character.rotation = figure_angle(chain);
    slow_steep_ascent(character, chain.end_angle(), ascent_gate);
}

/// What one pass would do if nothing got in the way: turn the free part of the rope round its pivot.
struct Arc {
    pivot: Pivot,
    /// The angle of the rope before the pass.
    start: Angle,
    /// The speed of the character along the arc, positive when it goes clockwise.
    speed: Fixed,
    /// How far the rope turns, in full turns.
    turn: Fixed,
}

impl Arc {
    fn new(pivot: Pivot, start: Angle, speed: Fixed) -> Arc {
        let circumference = FULL_TURN_LENGTH.scaled_by(pivot.radius);
        let turn = speed.divided_by(circumference).clamp(-MAX_TURN, MAX_TURN);
        Arc { pivot, start, speed, turn }
    }

    fn is_clockwise(&self) -> bool {
        self.speed > Fixed::ZERO
    }

    /// The angles the rope goes through. One for every pixel of speed keeps it from sweeping over
    /// corners.
    fn angles(&self) -> impl Iterator<Item = Angle> + '_ {
        let parts = self.speed.abs().pixel() + 1;
        let share = move |part| Fixed::ONE.fraction_of(part, parts);
        (1..=parts).map(move |part| self.start.turned_by(self.turn.scaled_by(share(part))))
    }
}

/// Swings until the frame is used up or something gets in the way.
fn swing_pass(
    character: &mut Character,
    chain: &mut Chain,
    obstacles: &Obstacles,
    scene: &Scene,
) -> Pass {
    let pivot = chain.pivot();
    if pivot.radius <= SHORTEST_SWING {
        return Pass::Finished;
    }
    let speed = speed_along_arc(character.velocity, chain.end_angle());
    if speed == Fixed::ZERO {
        character.stop();
        return Pass::Finished;
    }
    let speed = scene.rules.rope.swing_cap.map_or(speed, |cap| speed.clamp(-cap, cap));
    let arc = Arc::new(pivot, chain.end_angle(), speed);

    for angle in arc.angles() {
        if unwinds(chain, &arc, angle, obstacles) {
            unwind(chain, &arc.pivot);
            return Pass::Interrupted;
        }
        if let Some(link) = link_that_wraps(chain, &arc.pivot, angle, scene) {
            wrap(chain, link, &arc, angle);
            return Pass::Interrupted;
        }
        if obstacles.block(arc.pivot.swung_to(angle)) {
            bounce(character, scene);
            return Pass::Interrupted;
        }
        swing_to(character, chain, &arc, angle);
    }
    Pass::Finished
}

/// Turns the free part of the rope to this angle, with the character at its end.
fn swing_to(character: &mut Character, chain: &mut Chain, arc: &Arc, angle: Angle) {
    chain.links[arc.pivot.link].bend = angle - arc.pivot.angle;
    character.position = arc.pivot.swung_to(angle);
    character.velocity =
        Vector::new(arc.speed.scaled_by(angle.cos()), arc.speed.scaled_by(angle.sin()));
}

/// The speed across the rope, positive when it turns clockwise. The rest of the speed is lost: the
/// rope holds it.
fn speed_along_arc(velocity: Vector, rope: Angle) -> Fixed {
    velocity.y.scaled_by(rope.sin()) + velocity.x.scaled_by(rope.cos())
}

/// Whether swinging to `angle` takes the rope off its last wrap: it has to swing back the way it
/// came, past the direction of the rope before the wrap, with room for the character there.
fn unwinds(chain: &Chain, arc: &Arc, angle: Angle, obstacles: &Obstacles) -> bool {
    let Arc { pivot, start, .. } = arc;
    if pivot.link == 0 {
        return false;
    }
    let wrapped_clockwise = chain.links[pivot.link - 1].wrap >= Angle::ZERO;
    let passes_pivot_angle = (*start <= pivot.angle && angle > pivot.angle)
        || (*start >= pivot.angle && angle < pivot.angle);
    wrapped_clockwise != arc.is_clockwise()
        && passes_pivot_angle
        && !obstacles.block(pivot.swung_to(pivot.angle))
}

/// Takes the rope off its last wrap. From there on it is straight.
fn unwind(chain: &mut Chain, pivot: &Pivot) {
    chain.links[pivot.link].bend = Angle::ZERO;
    chain.links[pivot.link - 1].wrap = Angle::ZERO;
}

/// The first free link whose end would lie in land with the rope at `angle`. The last link ends at
/// the character and does not count.
fn link_that_wraps(chain: &Chain, pivot: &Pivot, angle: Angle, scene: &Scene) -> Option<usize> {
    let mut free_links = pivot.link..chain.links.len() - 1;
    free_links.find(|link| {
        let end = pivot.link_end(angle, link - pivot.link + 1);
        scene.land.is_solid(end.x.pixel(), end.y.pixel())
    })
}

/// Lays the rope round land at the end of this link. The mark is how far the rope was about to turn
/// from where it has got to.
fn wrap(chain: &mut Chain, link: usize, arc: &Arc, angle: Angle) {
    let reached = arc.pivot.angle + chain.links[arc.pivot.link].bend;
    chain.links[link].wrap = wrap_mark(angle - reached, arc.is_clockwise());
}

fn wrap_mark(bend: Angle, clockwise: bool) -> Angle {
    match (bend, clockwise) {
        (Angle::ZERO, true) => WRAP_WITHOUT_BEND,
        (Angle::ZERO, false) => -WRAP_WITHOUT_BEND,
        _ => bend,
    }
}

/// Hitting land throws the character back, twice as fast if it pushes itself off.
fn bounce(character: &mut Character, scene: &Scene) {
    let bounced = character.velocity.scaled_by(scene.rules.rope.bounce);
    character.velocity = Vector::new(-bounced.x, -bounced.y);
    if character.rope.pushing {
        character.velocity = character.velocity.times(2);
        // Without a limit to the swing speed, a push lasts for all hits of a frame.
        character.rope.pushing = scene.rules.rope.swing_cap.is_none();
    }
}

/// Takes a twentieth of its speed from a character that swings up over its pivot, so that full circles
/// are hard.
fn slow_steep_ascent(character: &mut Character, rope: Angle, gate: Angle) {
    let rope = rope.within_one_turn();
    let turning = speed_along_arc(character.velocity, rope);
    let (from_top, away_from_top) =
        if rope > Angle::HALF_TURN { (Angle::FULL_TURN - rope, -turning) } else { (rope, turning) };
    if from_top < gate && away_from_top < Fixed::ZERO {
        let Vector { x, y } = character.velocity;
        character.velocity = Vector::new(x.fraction_of(19, 20), y.fraction_of(19, 20));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Facing;
    use crate::land::tests::land_where;
    use crate::land::Land;
    use crate::rules::Rules;

    const ANCHOR: Vector = Vector::new(Fixed::from_pixels(500), Fixed::from_pixels(100));

    fn vector(x: i32, y: i32) -> Vector {
        Vector::new(Fixed::from_units(x), Fixed::from_units(y))
    }

    /// A character on a straight rope of 100 pixels that points along `angle`.
    fn swinger(angle: Angle, velocity: Vector) -> (Character, Chain) {
        let chain = Chain::straight(ANCHOR, Fixed::from_pixels(100), angle).unwrap();
        let mut character = Character::standing_at(chain.pivot().swung_to(angle), Facing::Right);
        character.state = State::Rope;
        character.velocity = velocity;
        (character, chain)
    }

    fn swing_over(land: &Land, character: &mut Character, chain: &mut Chain) {
        swing(
            character,
            chain,
            &[],
            &Scene { kegs: &[], boxes: &[], frame: 1, land, rules: &Rules::default() },
        );
    }

    #[test]
    fn a_level_rope_starts_to_swing_down() {
        let (mut character, mut chain) = swinger(Angle::QUARTER_TURN, Vector::ZERO);
        swing_over(&Land::empty(1000, 400), &mut character, &mut chain);
        // Gravity after damping is 15491; on a circle of 41177400 that turns the rope by 24.
        // There the sine is 65535 and the cosine -151.
        assert_eq!(chain.end_angle(), Angle::from_units(16384 + 24));
        assert_eq!(character.velocity, vector(-36, 15490));
        assert_eq!(character.position, ANCHOR + vector(65535 * 100, 151 * 100));
        assert_eq!(character.rotation, Angle::from_units(65536 - 16384 + 24));
    }

    #[test]
    fn a_rope_straight_down_hangs_still() {
        let (mut character, mut chain) = swinger(Angle::HALF_TURN, Vector::ZERO);
        let start = character.position;
        swing_over(&Land::empty(1000, 400), &mut character, &mut chain);
        assert_eq!((character.position, character.velocity), (start, Vector::ZERO));
    }

    #[test]
    fn a_swing_goes_from_side_to_side_and_dies_down() {
        let (mut character, mut chain) = swinger(Angle::QUARTER_TURN, Vector::ZERO);
        let land = Land::empty(1000, 400);
        let (mut leftmost, mut angles) = (character.position.x, Vec::new());
        for _ in 0..2000 {
            swing_over(&land, &mut character, &mut chain);
            leftmost = leftmost.min(character.position.x);
            angles.push(chain.end_angle());
        }
        assert!(leftmost < ANCHOR.x - Fixed::from_pixels(50));
        assert!(leftmost > ANCHOR.x - Fixed::from_pixels(100));
        let off_centre = |angle: &Angle| (angle.units() - Angle::HALF_TURN.units()).abs();
        assert!(angles[1900..].iter().all(|angle| off_centre(angle) < 500));
    }

    #[test]
    fn the_rope_wraps_round_a_corner_and_unwinds_again() {
        let rock = land_where(|column, row| column <= 495 && (124..=140).contains(&row));
        let (mut character, mut chain) = swinger(Angle::HALF_TURN, vector(-300000, 0));

        let mut frames = 0;
        while chain.pivot().link == 0 {
            swing_over(&rock, &mut character, &mut chain);
            frames += 1;
            assert!(frames < 100, "the rope never wraps");
        }
        // Below the anchor, swinging to the left is clockwise.
        let pivot = chain.pivot();
        assert!(chain.links[pivot.link - 1].wrap > Angle::ZERO);
        assert!(pivot.radius < chain.length);

        while chain.links.iter().any(|link| link.wrap != Angle::ZERO) {
            swing_over(&rock, &mut character, &mut chain);
            frames += 1;
            assert!(frames < 400, "the rope never unwinds");
        }
        assert_eq!(chain.pivot().point, ANCHOR);
        assert!(character.velocity.x > Fixed::ZERO);
    }

    #[test]
    fn land_throws_a_swinging_character_back() {
        let wall = land_where(|column, _| column <= 495);
        let speed_after_hit = |pushing| {
            let (mut character, mut chain) = swinger(Angle::HALF_TURN, vector(-200000, 0));
            character.rope.pushing = pushing;
            swing_over(&wall, &mut character, &mut chain);
            assert!(character.position.x > ANCHOR.x);
            assert!(!character.rope.pushing);
            character.velocity.x.units()
        };
        // Damping leaves 197000 of the speed, the wall 0.6 of that, and a push doubles it.
        let (plain, pushed) = (speed_after_hit(false), speed_after_hit(true));
        assert!((115000..119000).contains(&plain), "{plain}");
        assert!((230000..238000).contains(&pushed), "{pushed}");
    }

    #[test]
    fn a_bounce_rounds_down_before_it_turns_round() {
        let bounced = |pushing| {
            let (mut character, _) = swinger(Angle::HALF_TURN, vector(-100001, 50000));
            character.rope.pushing = pushing;
            let (land, rules) = (Land::empty(0, 0), Rules::default());
            bounce(
                &mut character,
                &Scene { kegs: &[], boxes: &[], frame: 1, land: &land, rules: &rules },
            );
            character.velocity
        };
        assert_eq!(bounced(false), vector(60000, -29999));
        assert_eq!(bounced(true), vector(120000, -59998));
    }

    #[test]
    fn a_wrap_that_does_not_bend_is_still_a_wrap() {
        assert_eq!(wrap_mark(Angle::from_units(-3), false), Angle::from_units(-3));
        assert_eq!(wrap_mark(Angle::ZERO, true), Angle::from_units(65536));
        assert_eq!(wrap_mark(Angle::ZERO, false), Angle::from_units(-65536));
    }

    #[test]
    fn only_rising_to_the_top_costs_extra_speed() {
        let speed_after = |rope, speed| {
            let (mut character, _) = swinger(Angle::HALF_TURN, vector(speed, 0));
            slow_steep_ascent(&mut character, Angle::from_units(rope), ASCENT_GATE);
            character.velocity.x.units()
        };
        // Right of the top, left is up; left of it, right is.
        assert_eq!(speed_after(1000, -20000), -19000);
        assert_eq!(speed_after(1000, 20000), 20000);
        assert_eq!(speed_after(-1000, 20000), 19000);
        assert_eq!(speed_after(-1000, -20000), -20000);
        assert_eq!(speed_after(15073, -20000), -20000);
    }

    #[test]
    fn a_character_stuck_in_a_shaft_only_loses_speed() {
        // No room to either side: every pass of the frame ends in a hit.
        let shaft = land_where(|column, _| !(496..=504).contains(&column));
        let (mut character, mut chain) = swinger(Angle::HALF_TURN, vector(-1000000, 0));
        swing_over(&shaft, &mut character, &mut chain);
        assert_eq!(character.position.x.pixel(), 500);
        assert!(character.velocity.x.abs() < Fixed::from_units(100000));
    }
}
