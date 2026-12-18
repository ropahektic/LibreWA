//! Written from specs/10-weapons.md, "Block C", "Boxes lying on the land".

use super::*;
use crate::character::Facing;
use crate::outline::{BOX, PIXEL};

fn pixels(column: i32, row: i32) -> Vector {
    Vector::ZERO.offset_pixels(column, row)
}

fn lying_at(column: i32, row: i32, holds: Option<usize>) -> SupplyBox {
    SupplyBox { number: 0, position: pixels(column, row), holds }
}

#[test]
fn a_box_has_29_rows_of_24_pixels_and_22_at_the_top_and_the_bottom() {
    let place = pixels(100, 100);
    let covers = |column, row| PIXEL.meets(pixels(column, row), &BOX, place);
    // Its rows go from 19 above to 9 below its own.
    assert!(covers(100, 81) && !covers(100, 80));
    assert!(covers(100, 109) && !covers(100, 110));
    // Every row but the first and the last from 12 left to 11 right.
    assert!(covers(88, 82) && !covers(87, 82));
    assert!(covers(111, 108) && !covers(112, 108));
    for row in [81, 109] {
        assert!(covers(89, row) && !covers(88, row));
        assert!(covers(110, row) && !covers(111, row));
    }
}

#[test]
fn a_box_is_near_within_32_pixels_both_ways() {
    let lying = lying_at(100, 100, None);
    let near =
        |x: i32, y: i32| lying.is_near(Vector::new(Fixed::from_units(x), Fixed::from_units(y)));
    let at_box = 100 * 65536;
    assert!(near(at_box + 2097151, at_box - 2097151));
    assert!(!near(at_box + 2097152, at_box));
    assert!(!near(at_box, at_box - 2097152));
}

#[test]
fn only_the_player_in_control_of_itself_takes_boxes() {
    let character = Character::standing_at(pixels(100, 100), Facing::Right);
    assert!(picks_up(&character, true));
    assert!(!picks_up(&character, false));
    for state in [State::Jumping, State::Falling, State::Rope, State::Firing] {
        assert!(picks_up(&Character { state, ..character.clone() }, true), "{state:?}");
    }
    for state in [State::Sliding, State::Tumbling, State::Blown, State::Skimmed, State::Dying] {
        assert!(!picks_up(&Character { state, ..character.clone() }, true), "{state:?}");
    }
}

#[test]
fn the_weights_share_out_the_draw_between_0_and_65536() {
    // Weights 1, 2 and 1: the first quarter, the next half, the last quarter.
    let weights = [1, 2, 1];
    let at = |point: u32| chosen_by_weight(&weights, point * 256);
    assert_eq!([at(0), at(16383), at(16384), at(49151), at(49152), at(65535)], [0, 0, 1, 1, 2, 2]);
    // Only bits 8 to 23 of the draw count.
    assert_eq!(chosen_by_weight(&weights, 0xFF00_0000 + 255), 0);
    assert_eq!(chosen_by_weight(&weights, (16384 << 8) + 0x0100_0000), 1);
}

#[test]
fn a_box_draws_what_it_holds_only_when_nothing_says_so_already() {
    let weights = [3, 1];
    let random = Random::after(5);
    let mut drawn = random;
    let expected = chosen_by_weight(&weights, drawn.clone().draw(9));
    assert_eq!(lying_at(0, 0, None).open(&weights, &mut drawn, 9), Some(expected));
    assert_ne!(drawn, random);
    let mut untouched = random;
    assert_eq!(lying_at(0, 0, Some(7)).open(&weights, &mut untouched, 9), Some(7));
    assert_eq!(lying_at(0, 0, None).open(&[], &mut untouched, 9), None);
    assert_eq!(untouched, random);
}
