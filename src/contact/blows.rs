//! Running into other characters: some are set going by it, others are as solid as land.
//!
//! Rules: specs/08-bodies-after-the-shot.md, "Contact between characters".

use super::{
    choose_flight_after_contact, lose_grip, rebound, remember_contact_speed, respond,
    turn_with_motion, Around,
};
use crate::character::{Character, State};
use crate::fixed::Fixed;
use crate::obstacles::Obstacle;
use crate::sweep::Face;
use crate::vector::Vector;

/// A jumper or a thruster that hits somebody's feet from further below than this throws that character up.
const HEAD_BUTT_DEPTH: Fixed = Fixed::from_pixels(8);

/// How somebody is set going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    /// It takes over the way the mover moves, but only the speed to the side.
    Knock { speed: Fixed, state: State },
    /// It is thrown straight up.
    HeadButt { speed: Fixed },
}

impl Blow {
    /// Whoever has the turn never tumbles for a knock.
    pub fn hit(self, struck: &mut Character, has_turn: bool) {
        match self {
            Blow::Knock { speed, state } => {
                struck.velocity.x += speed;
                match state {
                    _ if has_turn => struck.enter(State::Sliding),
                    State::Tumbling => struck.tumble(),
                    state => struck.enter(state),
                }
            }
            Blow::HeadButt { speed } => {
                struck.velocity = Vector::new(Fixed::ZERO, speed);
                struck.tumble();
            }
        }
    }
}

/// Running into a character on its feet. Returns whether that set it going; if not, it was like
/// land.
pub fn run_into(mover: &mut Character, struck: usize, face: Face, around: &mut Around) -> bool {
    lose_grip(mover);
    if set_going(mover, struck, face, around) {
        return true;
    }
    if mover.state == State::Jumping && face == Face::Top {
        // Somebody overhead takes less speed from a jumper than a ceiling does.
        rebound(mover, face, around);
    } else {
        respond(mover, face, around);
    }
    false
}

/// Whoever has no control, or jumps from below, sets somebody in its way going, and goes on as if
/// nothing had been there. Returns whether the mover is one to do so.
fn set_going(mover: &mut Character, struck: usize, face: Face, around: &mut Around) -> bool {
    let blow = match mover.state {
        State::Sliding | State::Tumbling | State::Blown | State::Skimmed => {
            let blow = Blow::Knock { speed: mover.velocity.x, state: mover.state };
            remember_contact_speed(mover);
            choose_flight_after_contact(mover, face, around.scene);
            turn_with_motion(mover, around.scene);
            blow
        }
        State::Jumping | State::Thrusting
            if is_right_below(mover, around.obstacles.place_of(struck)) =>
        {
            Blow::HeadButt { speed: mover.velocity.y }
        }
        _ => return false,
    };
    around.obstacles.remove(struck);
    around.blows.push((struck, blow));
    true
}

fn is_right_below(mover: &Character, struck: Option<Vector>) -> bool {
    struck.is_some_and(|place| {
        let offset = mover.position - place;
        offset.y > HEAD_BUTT_DEPTH && offset.x.divided_by(offset.y).abs() < Fixed::ONE
    })
}

/// Whether `place` is free, or becomes so because the mover knocks everybody there out of the way.
pub(super) fn make_room(
    mover: &mut Character,
    place: Vector,
    face: Face,
    around: &mut Around,
) -> bool {
    loop {
        match around.obstacles.at(place) {
            None => return true,
            Some(Obstacle::Character(struck)) if set_going(mover, struck, face, around) => {}
            Some(_) => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{touch, vector};
    use super::*;
    use crate::character::Facing;
    use crate::controls::Orders;
    use crate::land::tests::{flat_floor, land_where};
    use crate::land::Land;
    use crate::obstacles::Obstacles;
    use crate::rules::Rules;
    use crate::world::{Scene, World};

    const FLOOR: i32 = 11206655;

    fn body(state: State, position: Vector, velocity: Vector) -> Character {
        let mut body = Character::standing_at(position, Facing::Right);
        (body.state, body.velocity) = (state, velocity);
        body
    }

    /// One frame over `land`, in which the character with this number has the turn, if any.
    fn after_a_frame(land: Land, characters: &[Character], player: Option<usize>) -> World {
        let mut orders = vec![Orders::default(); characters.len()];
        if let Some(player) = player {
            orders[player].situation.has_turn = true;
        }
        World::new(Rules::default(), land, characters.to_vec()).advance(&orders)
    }

    /// The worked example of specs/08, "Knock": the slide first touches the floor and then runs
    /// into somebody.
    fn slide_into_stander() -> (Character, Character) {
        let slider = body(State::Sliding, vector(13107200, FLOOR), vector(-65613, 0));
        let stander = body(State::Standing, vector(190 * 65536, FLOOR), Vector::ZERO);
        (slider, stander)
    }

    #[test]
    fn a_slide_takes_somebody_along() {
        let (slider, stander) = slide_into_stander();
        let world = after_a_frame(flat_floor(), &[stander.clone(), slider], None);
        let (struck, mover) = (world.character(0), world.character(1));
        assert_eq!((struck.state, struck.velocity), (State::Sliding, vector(-62988, 0)));
        assert_eq!((struck.position, struck.health), (stander.position, 100));
        assert_eq!((mover.state, mover.velocity), (State::Sliding, vector(-62988, 0)));
        assert_eq!(mover.hardest_contact, vector(65613, 15728));
        // The struck character has changed its group, and its place with it.
        assert_eq!((struck.place_in_order, mover.place_in_order), (2, 1));
    }

    #[test]
    fn a_slide_goes_on_after_the_floor_and_a_knock_in_one_frame() {
        let (slider, stander) = slide_into_stander();
        let world = after_a_frame(flat_floor(), &[stander, slider], None);
        // The floor is touched at column 199 with 77 / 65536 of the frame left, and the stander right
        // after that. The rest of the way is -62988 * 77 / 65536, rounded down to -75.
        assert_eq!(world.character(1).position, vector(199 * 65536 - 75, FLOOR));
    }

    #[test]
    fn one_character_can_set_several_going_in_a_frame() {
        let in_air = |column| vector(column * 65536, 100 * 65536);
        let standers = [189, 180].map(|column| body(State::Standing, in_air(column), Vector::ZERO));
        let mover = body(State::Blown, in_air(200), vector(-20 * 65536, 0));
        let land = land_where(|column, row| row >= 107 && column < 194);
        let [near, far] = standers;
        let world = after_a_frame(land, &[near, far, mover], None);
        // The first knock turns the mover into a tumbler, and that is what the second one passes on.
        let struck = [0, 1].map(|number| world.character(number));
        assert_eq!(struck.map(|struck| struck.state), [State::Blown, State::Tumbling]);
        assert!(struck.iter().all(|struck| struck.velocity == vector(-20 * 65536, 0)));
        // Contacts at columns 198 and 189, after 6553 and then 32767 / 65536 of the time left. That
        // leaves 29493 / 65536 of the frame, and every part of the way rounds down.
        let mover = world.character(2);
        assert_eq!(mover.position, vector(189 * 65536 - 20 * 29493, 100 * 65536 + 15727));
        assert_eq!(mover.velocity, vector(-20 * 65536, 15728));
    }

    #[test]
    fn somebody_who_stays_put_counts_as_a_contact_like_land() {
        let in_air = |column| vector(column * 65536, 100 * 65536);
        let standers = [190, 210].map(|column| body(State::Standing, in_air(column), Vector::ZERO));
        let jumper = body(State::Jumping, in_air(200), vector(20 * 65536, 0));
        let land = land_where(|column, row| row >= 107 && !(195..=205).contains(&column));
        let [left, right] = standers;
        let world = after_a_frame(land, &[left, right, jumper], None);
        // Thrown back at column 201 and again at 199, it loses the rest of the frame there. Its speed
        // is 1310720, then 786420, then 471844.8, which rounds away from 0 here.
        let jumper = world.character(2);
        assert_eq!((jumper.state, jumper.position.x.units()), (State::Jumping, 199 * 65536));
        assert_eq!(jumper.velocity.x.units(), 471845);
    }

    #[test]
    fn a_jumper_lands_on_the_shoulder_of_somebody_beside_it() {
        // The stander is 6 rows lower. At 8 columns the outlines are just apart there, and one row
        // lower they touch, which is ground enough.
        let stander = body(State::Standing, vector(210 * 65536, 106 * 65536), Vector::ZERO);
        let jumper = body(State::Jumping, vector(200 * 65536, 100 * 65536), vector(400000, 0));
        let land = land_where(|column, row| row >= 113 && column > 208);
        let world = after_a_frame(land, &[stander, jumper], None);
        let jumper = world.character(1);
        assert_eq!((jumper.state, jumper.velocity), (State::Landing, Vector::ZERO));
        assert_eq!(jumper.position.x.units(), 203 * 65536 - 1);
        assert_eq!(world.character(0).state, State::Standing);
    }

    #[test]
    fn a_jumper_under_somebody_loses_only_its_way_up() {
        // The recorded example of specs/08: the side first, then the top face. The same from the
        // other side rounds to the other recorded pair.
        for (column, speed, expected) in [(19365888, 147465, -84938), (20447232, -147465, 84938)] {
            let jumper = body(State::Jumping, vector(column, 24473764), vector(speed, -255384));
            let stander = body(State::Standing, vector(19906560, 23920639), Vector::ZERO);
            let land = land_where(|column, row| row >= 371 && column == 303);
            let world = after_a_frame(land, &[stander, jumper], None);
            let jumper = world.character(1);
            assert_eq!((jumper.state, jumper.velocity), (State::Jumping, vector(expected, 0)));
            let struck = world.character(0);
            assert_eq!((struck.state, struck.velocity), (State::Standing, Vector::ZERO));
        }
        // The third recorded pair. Only a jumper under a character keeps its speed to the side.
        let place = vector(0, 0);
        let land = Land::empty(100, 100);
        let scene =
            Scene { kegs: &[], boxes: &[], frame: 100, land: &land, rules: &Rules::default() };
        let after = |state| {
            let mut mover = body(state, place, vector(-27796, -100000));
            let obstacles = Obstacles::from(place, &land, &[]);
            let mut around = Around { obstacles, scene: &scene, blows: Vec::new() };
            assert!(!run_into(&mut mover, 0, Face::Top, &mut around));
            (mover.state, mover.velocity)
        };
        assert_eq!(after(State::Jumping), (State::Jumping, vector(-26684, 0)));
        assert_eq!(after(State::Falling), (State::Falling, Vector::ZERO));
        let mut under_land = body(State::Jumping, place, vector(-27796, -100000));
        touch(&mut under_land, Face::Top, &land);
        assert_eq!(under_land.velocity, Vector::ZERO);
    }

    /// The recorded contact of specs/08: somebody in `state` comes to an edge of one row from x 1146.43.
    /// The ground is higher up to column 1143, where the `standers` are.
    fn come_to_edge(state: State, velocity: Vector, standers: &[i32]) -> World {
        let stander = |&column: &i32| {
            body(State::Standing, vector(column * 65536, 582 * 65536 - 1), Vector::ZERO)
        };
        let mut characters: Vec<Character> = standers.iter().map(stander).collect();
        characters.push(body(state, vector(75132436, 583 * 65536 - 1), velocity));
        let higher_side = |pixel: usize| pixel % 2000 <= 1143;
        let solid = (0..2000 * 1000).map(|at| at / 2000 >= if higher_side(at) { 588 } else { 589 });
        let land = Land::empty(2000, 1000).with_window(0, 0, 2000, solid.collect());
        after_a_frame(land, &characters, None)
    }

    #[test]
    fn a_slider_knocks_away_who_blocks_its_step_over_an_edge() {
        // Recorded with one. Of two in the same place, the second is met when the first is gone.
        for standers in [&[1137][..], &[1137, 1137]] {
            let world = come_to_edge(State::Sliding, vector(-36031, 0), standers);
            for number in 0..standers.len() {
                let struck = world.character(number);
                assert_eq!((struck.state, struck.velocity), (State::Sliding, vector(-36031, 0)));
            }
            let slider = world.character(standers.len());
            assert_eq!((slider.state, slider.velocity), (State::Sliding, vector(-31131, 0)));
            // Recorded: (1144.5052, 582.0).
            assert_eq!(slider.position, vector(1145 * 65536 - 32428, 582 * 65536 - 1));
        }
    }

    #[test]
    fn a_faller_does_not_step_over_an_edge_where_somebody_stands() {
        // It still rises too fast to land there.
        let speed = vector(-200000, -90000);
        let free = come_to_edge(State::Falling, speed, &[]);
        assert_eq!(free.character(0).velocity.x.units(), -179996);
        let blocked = come_to_edge(State::Falling, speed, &[1137]);
        assert_eq!(blocked.character(1).velocity.x.units(), 119999);
        let stander = blocked.character(0);
        assert_eq!((stander.state, stander.velocity), (State::Standing, Vector::ZERO));
    }

    #[test]
    fn whoever_moves_after_the_mover_goes_along_at_once() {
        let (slider, stander) = slide_into_stander();
        let world = after_a_frame(flat_floor(), &[slider, stander.clone()], None);
        let struck = world.character(1);
        // Its own contact with the floor has taken some of the speed already.
        assert_eq!(
            struck.velocity.x,
            Fixed::from_units(-62988).scaled_by(Rules::default().full_friction())
        );
        assert!(struck.position.x < stander.position.x);
    }

    #[test]
    fn the_struck_character_moves_like_the_mover_unless_it_has_the_turn() {
        let struck_state = |state, player| {
            let mover = body(state, vector(13107200, 100 * 65536), vector(-400000, 0));
            let stander = body(State::Standing, vector(189 * 65536, 100 * 65536), Vector::ZERO);
            let land = land_where(|column, row| row >= 107 && column < 193);
            let world = after_a_frame(land, &[stander, mover], player);
            assert_eq!(world.character(1).velocity, vector(-400000, 15728), "the mover goes on");
            assert_eq!(world.character(0).velocity, vector(-400000, 0));
            world.character(0).state
        };
        for (state, expected) in [
            (State::Tumbling, State::Tumbling),
            (State::Blown, State::Blown),
            (State::Skimmed, State::Skimmed),
            (State::RopeFall, State::Tumbling),
            (State::Sliding, State::Sliding),
        ] {
            assert_eq!(struck_state(state, None), expected);
            assert_eq!(struck_state(state, Some(1)), expected);
            assert_eq!(struck_state(state, Some(0)), State::Sliding);
        }
    }

    #[test]
    fn characters_in_flight_pass_through_each_other() {
        let mover = body(State::Tumbling, vector(13107200, 6553600), vector(-400000, 0));
        let other = body(State::Jumping, vector(189 * 65536, 6553600), vector(0, -100000));
        let world = after_a_frame(flat_floor(), &[mover, other], None);
        assert_eq!(world.character(0).position.x, Fixed::from_units(13107200 - 400000));
        assert_eq!(world.character(1).velocity, vector(0, -100000 + 15728));
    }

    #[test]
    fn a_jump_from_below_throws_somebody_up() {
        // The stander has its feet on the very end of a ledge, the jumper comes up past it.
        let ledge = || land_where(|column, row| row >= 107 && column <= 98);
        let stander = body(State::Standing, vector(6553600, 6553600), Vector::ZERO);
        let jump_at = |column, row| {
            let place = Vector::ZERO.offset_pixels(column, row);
            let jumper = body(State::Jumping, place, vector(0, -280000));
            let world = after_a_frame(ledge(), &[stander.clone(), jumper], None);
            (world.character(0).clone(), world.character(1).clone())
        };
        let (struck, jumper) = jump_at(104, 118);
        assert_eq!((struck.state, struck.velocity), (State::Tumbling, vector(0, -280000 + 15728)));
        assert_eq!((jumper.state, jumper.velocity), (State::Jumping, struck.velocity));
    }

    #[test]
    fn a_jump_goes_on_after_throwing_two_characters_up() {
        // Two standers on the ends of two ledges, and the jumper comes up through the gap.
        let land = land_where(|column, row| row >= 107 && !(95..=105).contains(&column));
        let stander =
            |column: i32| body(State::Standing, vector(column * 65536, 100 * 65536), Vector::ZERO);
        let jumper = body(State::Jumping, vector(100 * 65536, 118 * 65536), vector(0, -280000));
        let world = after_a_frame(land, &[stander(96), stander(104), jumper], None);
        for struck in [0, 1].map(|number| world.character(number)) {
            assert_eq!((struck.state, struck.velocity), (State::Tumbling, vector(0, -264272)));
        }
        // Both are touched from row 116, with 33032 / 65536 of the frame left for -264272.
        let jumper = world.character(2);
        assert_eq!(jumper.position, vector(100 * 65536, 116 * 65536 - 133201));
        assert_eq!((jumper.state, jumper.velocity), (State::Jumping, vector(0, -264272)));
    }

    #[test]
    fn a_jumper_bounces_off_somebody_beside_it() {
        let stander = body(State::Standing, vector(13107200, FLOOR), Vector::ZERO);
        let jumper =
            body(State::Jumping, vector(188 * 65536, 160 * 65536), vector(400000, -100000));
        let world = after_a_frame(flat_floor(), &[stander.clone(), jumper], None);
        // 400000 * 39321 / 65536 rounds down to 239996.
        assert_eq!(world.character(1).velocity.x, Fixed::from_units(-239996));
        assert_eq!(
            (world.character(0).state, world.character(0).velocity),
            (State::Standing, Vector::ZERO)
        );
    }

    #[test]
    fn a_faller_can_land_and_stay_on_somebodys_head() {
        let stander = body(State::Standing, vector(13107200, FLOOR), Vector::ZERO);
        let faller = body(State::Falling, vector(13107200, 140 * 65536), Vector::ZERO);
        let mut world = World::new(Rules::default(), flat_floor(), vec![stander, faller]);
        for _ in 0..60 {
            world = world.advance(&[Orders::default(); 2]);
        }
        let (below, above) = (world.character(0), world.character(1));
        assert_eq!((above.state, above.position.y.pixel()), (State::Standing, 154));
        assert_eq!((above.health, below.health, below.velocity), (100, 100, Vector::ZERO));
    }
}
