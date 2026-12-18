//! What the page draws, as plain numbers.

use loam::session::{arsenal, Session};
use loam::{Angle, Blast, Bodies, Character, Fixed, State, Vector, World};

/// How far in front of the character its sight is drawn.
const SIGHT_DISTANCE: Fixed = Fixed::from_pixels(40);

/// A blast that went off a little while ago, for as long as the page shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OldBlast {
    pub blast: Blast,
    /// In frames.
    pub age: i32,
}

/// Everything besides the characters, the blasts and the graves that the page shows, each as a plain
/// shape of its kind. The numbers are those the page's script draws by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Shot = 0,
    Walker = 1,
    Trap = 2,
    Keg = 3,
    Arrow = 4,
    Flame = 5,
    Plane = 6,
    Box = 7,
    Cloud = 8,
    /// Where a gun's shot met something in the latest frame.
    Impact = 9,
    /// The point that the player has put down.
    Target = 10,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thing {
    kind: Kind,
    position: Vector,
    /// In pixels, for what grows: a cloud's reach. 0 for the rest.
    size: i32,
}

/// Everything there is to see in the world now, in an order that stays from frame to frame.
pub fn things(world: &World, player: &Character) -> Vec<Thing> {
    let thing = |kind, position| Thing { kind, position, size: 0 };
    let bodies = &world.bodies;
    let mut things: Vec<Thing> = bodies
        .projectiles()
        .map(|shot| {
            thing(if shot.walk.is_some() { Kind::Walker } else { Kind::Shot }, shot.position)
        })
        .collect();
    things.extend(bodies.traps().map(|trap| thing(Kind::Trap, trap.position)));
    things.extend(bodies.kegs().map(|keg| thing(Kind::Keg, keg.position)));
    things.extend(bodies.arrows().map(|arrow| thing(Kind::Arrow, arrow.position)));
    things.extend(world.flames.iter().map(|flame| thing(Kind::Flame, flame.position)));
    things.extend(world.planes.iter().map(|plane| thing(Kind::Plane, plane.position())));
    things.extend(world.boxes.iter().map(|lying| thing(Kind::Box, lying.position)));
    things.extend(
        world
            .clouds
            .iter()
            .map(|cloud| Thing { size: cloud.reach(), ..thing(Kind::Cloud, cloud.position) }),
    );
    things
        .extend(world.line_shots.iter().flatten().map(|impact| thing(Kind::Impact, impact.place)));
    things.extend(player.target.map(|target| thing(Kind::Target, target)));
    things
}

/// Lengths are in 1/65536 pixel and angles in 1/65536 turn, clockwise. "Before" is one frame ago:
/// the page draws what lies in between. The order is the one the page's script takes them in:
///
/// 1. the frame
/// 2. the weapon in the player's hand, by its place in the arsenal; -1 for none of it
/// 3. the power of the shot that the player is charging, 65536 when full
/// 4. the player's speed
/// 5. its sight, seen from the player; 0, 0 while it does not aim
/// 6. the tip of its rope shot, seen from the player, before and now; 0, 0 without one
/// 7. the number of characters, and for each, the player first: position before and now, rotation
///    before and now, facing (-1 or 1), health, and for how many frames it has been dying: 0 as long
///    as it is not, -1 once it is gone
/// 8. the number of things, and for each: its [`Kind`], its size, position before and now
/// 9. the number of recent blasts, and for each: center, radius of the hole in pixels, age
/// 10. the number of graves, and for each: position before and now
/// 11. the joints of the player's rope from the anchor to where the last straight part begins, if
///     it has one
pub fn numbers(
    before: &Bodies,
    things_before: &[Thing],
    session: &Session,
    blasts: &[OldBlast],
) -> Vec<i32> {
    let world = session.world();
    let player = session.character();
    let player_before = before.characters().next().unwrap_or(player);

    let weapon = arsenal::arsenal().iter().position(|armament| armament.weapon == session.weapon());
    let mut numbers = vec![world.frame, weapon.map_or(-1, |place| place as i32)];
    numbers.push(if player.state.is_preparing_shot() { player.power.units() } else { 0 });
    numbers.extend(pair(player.velocity));
    numbers.extend(pair(sight(player)));
    // A shot that only just started came out of the character.
    let same_shot = player_before.rope.shot.length < player.rope.shot.length;
    let tip_before = if same_shot { shot_tip(player_before) } else { Vector::ZERO };
    numbers.extend(pair(tip_before));
    numbers.extend(pair(shot_tip(player)));

    numbers.push(world.characters().count() as i32);
    for (number, (before, now)) in before.characters().zip(world.characters()).enumerate() {
        numbers.extend(pair(before.position));
        numbers.extend(pair(now.position));
        numbers.extend([shown_rotation(before), shown_rotation(now)].map(Angle::units));
        let frames_dying = match now.state {
            _ if !world.bodies.is_present(number) => -1,
            State::Dying => now.frames_dying + 1,
            _ => 0,
        };
        numbers.extend([now.facing.sign(), now.health, frames_dying]);
    }

    let things_now = things(world, player);
    numbers.push(things_now.len() as i32);
    for (index, thing) in things_now.iter().enumerate() {
        // Things come and go, so only one of the same kind in the same place of the list moved here.
        let before = things_before.get(index).filter(|before| before.kind == thing.kind);
        numbers.extend([thing.kind as i32, thing.size]);
        numbers.extend(pair(before.map_or(thing.position, |before| before.position)));
        numbers.extend(pair(thing.position));
    }

    numbers.push(blasts.len() as i32);
    for OldBlast { blast, age } in blasts {
        numbers.extend(pair(blast.center));
        numbers.extend([blast.hole_radius(), *age]);
    }

    let mut places_before = before.graves().map(|grave| grave.position);
    numbers.push(world.bodies.graves().count() as i32);
    for grave in world.bodies.graves() {
        numbers.extend(pair(places_before.next().unwrap_or(grave.position)));
        numbers.extend(pair(grave.position));
    }

    if let Some(chain) = &player.rope.chain {
        numbers.extend(chain.joints_to_pivot().into_iter().flat_map(pair));
    }
    numbers
}

fn pair(vector: Vector) -> [i32; 2] {
    [vector.x.units(), vector.y.units()]
}

/// The simulation keeps turning the figure in states that show it upright.
fn shown_rotation(character: &Character) -> Angle {
    use State::*;
    match character.state {
        Sliding | Tumbling | Rope | RopeFall | Blown | Skimmed => character.rotation,
        _ => Angle::ZERO,
    }
}

fn sight(character: &Character) -> Vector {
    if !character.state.is_idle() && !character.state.is_preparing_shot() {
        return Vector::ZERO;
    }
    along(character.aim.direction(character.facing), SIGHT_DISTANCE)
}

fn shot_tip(character: &Character) -> Vector {
    if !character.rope.shot_flying {
        return Vector::ZERO;
    }
    along(character.rope.shot.direction, character.rope.shot.length)
}

/// 0 points down here, as for a rope shot.
fn along(direction: Angle, distance: Fixed) -> Vector {
    Vector::new(direction.sin(), direction.cos()).scaled_by(distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use loam::maps::MapKind;
    use loam::Controls;

    /// Where the list of characters begins, and how many numbers each one has.
    const CHARACTERS: usize = 11;
    const PER_CHARACTER: usize = 9;

    fn numbers_now(session: &Session, blasts: &[OldBlast]) -> Vec<i32> {
        numbers(&session.world().bodies, &[], session, blasts)
    }

    #[test]
    fn the_player_comes_first_and_shows_its_sight() {
        let session = Session::begin(MapKind::Practice, 0);
        let numbers = numbers_now(&session, &[]);
        assert_eq!(numbers[..5], [0; 5]);
        assert_eq!(numbers[5..7], [40 * 65536, 0]);

        let count = session.world().characters().count();
        assert_eq!(numbers[CHARACTERS], count as i32);
        let place = pair(session.character().position);
        let player = &numbers[CHARACTERS + 1..][..PER_CHARACTER];
        assert_eq!(player, [&place[..], &place, &[0, 0], &[1, 100, 0]].concat());
        // Neither things nor blasts nor graves nor a rope.
        assert_eq!(numbers[CHARACTERS + 1 + PER_CHARACTER * count..], [0, 0, 0]);
    }

    #[test]
    fn blasts_are_listed_with_their_holes() {
        let session = Session::begin(MapKind::Practice, 0);
        let blast = Blast::of_launcher(Vector::ZERO.offset_pixels(3, 4));
        let numbers = numbers_now(&session, &[OldBlast { blast, age: 2 }]);
        assert_eq!(numbers[numbers.len() - 6..], [1, 3 * 65536, 4 * 65536, 49, 2, 0]);
    }

    #[test]
    fn the_weapon_in_hand_is_named_by_its_place_in_the_arsenal() {
        let mut session = Session::begin(MapKind::Practice, 0);
        assert_eq!(numbers_now(&session, &[])[1], 0);
        let last = arsenal::arsenal().len() - 1;
        session.select_weapon(arsenal::arsenal()[last].weapon);
        assert_eq!(numbers_now(&session, &[])[1], last as i32);
    }

    #[test]
    fn a_shot_in_flight_is_a_thing_that_moved_since_the_frame_before() {
        let mut session = Session::begin(MapKind::Practice, 0);
        session.select_weapon(loam::Weapon::BOUNCER);
        let fire = Controls { fire: true, ..Controls::NONE };
        let mut session = session.advance(fire).advance(Controls::NONE);
        while session.world().projectiles().next().is_none() {
            session = session.advance(Controls::NONE);
        }
        let before = things(session.world(), session.character());
        let session = session.advance(Controls::NONE);
        let now = things(session.world(), session.character());
        let numbers = numbers(&session.world().bodies, &before, &session, &[]);
        let count = session.world().characters().count();
        let list = &numbers[CHARACTERS + 1 + PER_CHARACTER * count..];
        assert_eq!(list[0], now.len() as i32);
        assert_eq!(list[1..3], [Kind::Shot as i32, 0]);
        assert_eq!(list[3..7], [pair(before[0].position), pair(now[0].position)].concat());
    }
}
