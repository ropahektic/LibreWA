use super::*;
use loam::{Bodies, Land, Rules};

/// What a row with these columns says about its projectile, written back.
fn read_and_shown(row: &str) -> Result<String, String> {
    let words = |nth: usize| -> Vec<String> {
        row.split_whitespace().skip(nth).step_by(2).map(str::to_string).collect()
    };
    let (columns, values) = (words(0), words(1));
    let projectile = Row { columns: &columns, values: &values, prefix: "" }.projectile()?;
    let mut world = World::new(Rules::default(), Land::empty(100, 100), Vec::new());
    world.bodies = Bodies::with_places(Vec::new(), |_| unreachable!(), projectile);
    let shown = columns
        .iter()
        .map(|column| format!("{column} {}", projectile_value(&world, None, column).unwrap()));
    Ok(shown.collect::<Vec<_>>().join(" "))
}

#[test]
fn a_row_tells_all_about_a_bouncer() {
    let row = "p_on 1 p_x 100 p_y 200 p_vx 0 p_vy 0 p_in_water 0 p_fuse 1980 p_kind bouncer \
        p_floor_bounce 19660 p_resting 1 p_list_index 7";
    assert_eq!(read_and_shown(row), Ok(row.to_string()));
}

#[test]
fn without_a_projectile_there_is_no_kind_and_the_rest_is_zero() {
    let row = "p_on 0 p_x 0 p_fuse 0 p_kind none p_floor_bounce 0 p_resting 0 p_list_index 0";
    assert_eq!(read_and_shown(row), Ok(row.to_string()));
}

#[test]
fn a_row_tells_the_rest_clock_of_a_big_bouncer() {
    let row = "p_on 1 p_x 100 p_y 200 p_vx 0 p_vy 0 p_in_water 0 p_fuse 0 p_kind big_bouncer \
        p_rest 1240";
    assert_eq!(read_and_shown(row), Ok(row.to_string()));
}

#[test]
fn the_generator_is_a_whole_32_bit_number() {
    let random = |value: &str| {
        let (columns, values) = (["rng".to_string()], [value.to_string()]);
        Row { columns: &columns, values: &values, prefix: "" }.random()
    };
    assert_eq!(random("4294967295"), Ok(Some(Random::after(u32::MAX))));
    assert!(random("-1").is_err() && random("4294967296").is_err());
    let mut world = World::new(Rules::default(), Land::empty(100, 100), Vec::new());
    world.random = Random::after(3730645989);
    assert_eq!(projectile_value(&world, None, "rng"), Some("3730645989".to_string()));
}

#[test]
fn an_unknown_kind_is_refused() {
    let row = "p_on 1 p_x 100 p_y 200 p_vx 0 p_vy 0 p_in_water 0 p_fuse 20 p_kind anvil";
    assert!(read_and_shown(row).unwrap_err().contains("anvil"));
}

#[test]
fn a_shot_without_flight_shows_what_it_met_and_where() {
    let shown = |line_shots: Vec<Option<Impact>>| {
        let mut world = World::new(Rules::default(), Land::empty(100, 100), Vec::new());
        world.line_shots = line_shots;
        ["shot", "shot_met", "shot_x", "shot_y"]
            .map(|column| projectile_value(&world, None, column).unwrap())
            .join(" ")
    };
    let place = Vector::new(Fixed::from_units(300), Fixed::from_units(400));
    assert_eq!(shown(Vec::new()), "0 0 0 0");
    assert_eq!(shown(vec![None]), "1 0 0 0");
    assert_eq!(shown(vec![Some(Impact { place, met: Met::Land })]), "1 1 300 400");
    assert_eq!(shown(vec![Some(Impact { place, met: Met::Character(4) })]), "1 2 300 400");
}
