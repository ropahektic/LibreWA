//! The order in which the bars of the teams' health are shown: the teams of a side stand together, the
//! strongest first, and so do the sides.
//!
//! Rules: specs/09-turn.md, part 4.

use super::TurnRules;
use std::cmp::Reverse;

/// How far a swap gets in a frame, of 65536: it is over in its 17th frame.
const SWAP_PER_FRAME: i32 = 3932;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Bars {
    /// The sides from the top, each with its teams from the top.
    sides: Vec<Vec<usize>>,
    /// The order that a swap under way leads to, and how far it has got.
    swap: Option<(Vec<Vec<usize>>, i32)>,
}

impl Bars {
    /// In order, for teams with these counts. Equal ones stand in the order of their numbers.
    pub fn in_order(counts: &[i32], rules: &TurnRules) -> Bars {
        let mut sides = teams_by_side(counts.len(), rules);
        for teams in &mut sides {
            teams.sort_by_key(|&team| Reverse(counts[team]));
        }
        sides.sort_by_key(|teams| Reverse(count_of_side(teams, counts)));
        Bars { sides, swap: None }
    }

    /// As they are shown already. A team without a place has nobody left, and comes last.
    pub fn at_places(places: &[Option<usize>], rules: &TurnRules) -> Bars {
        let place = |team: usize| places[team].unwrap_or(usize::MAX);
        let mut sides = teams_by_side(places.len(), rules);
        for teams in &mut sides {
            teams.sort_by_key(|&team| place(team));
        }
        sides.sort_by_key(|teams| teams.first().map(|&team| place(team)));
        Bars { sides, swap: None }
    }

    /// As shown: a swap under way does not count before it is over.
    pub fn sides(&self) -> &[Vec<usize>] {
        &self.sides
    }

    pub fn are_swapping(&self) -> bool {
        self.swap.is_some()
    }

    /// Begins to let two neighbours change places if some are out of order: two teams of a side, or else
    /// two whole sides. Says whether it did. The swap moves on from the next frame.
    pub fn swap_next(&mut self, counts: &[i32]) -> bool {
        let mut sides = self.sides.clone();
        let swaps_teams = |teams: &mut Vec<usize>| swap_first(teams, |&team| counts[team]);
        let swaps = sides.iter_mut().any(swaps_teams)
            || swap_first(&mut sides, |teams| count_of_side(teams, counts));
        if swaps {
            self.swap = Some((sides, 0));
        }
        swaps
    }

    /// One frame of a swap under way. The new order counts in the frame in which the swap is over.
    pub fn move_on(&mut self) {
        let Some((sides, progress)) = &mut self.swap else {
            return;
        };
        *progress += SWAP_PER_FRAME;
        if *progress > 65535 {
            self.sides = std::mem::take(sides);
            self.swap = None;
        }
    }
}

/// By the numbers of the sides, and in each by the numbers of the teams. A side without teams has no bars.
fn teams_by_side(teams: usize, rules: &TurnRules) -> Vec<Vec<usize>> {
    let sides = (0..teams).map(|team| rules.side_of(team) + 1).max().unwrap_or(0);
    let mut by_side = vec![Vec::new(); sides];
    for team in 0..teams {
        by_side[rules.side_of(team)].push(team);
    }
    by_side.retain(|teams| !teams.is_empty());
    by_side
}

fn count_of_side(teams: &[usize], counts: &[i32]) -> i32 {
    teams.iter().map(|&team| counts[team]).sum()
}

/// Swaps the first two neighbours of which the upper one counts less, if there are any.
fn swap_first<T>(bars: &mut [T], count: impl Fn(&T) -> i32) -> bool {
    let upper = bars.windows(2).position(|pair| count(&pair[0]) < count(&pair[1]));
    if let Some(upper) = upper {
        bars.swap(upper, upper + 1);
    }
    upper.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Teams 0 and 2 against teams 1 and 3.
    fn two_sides() -> TurnRules {
        TurnRules {
            turn_time: 0,
            retreat_time: 0,
            rope_retreat_time: 0,
            start_wait: 0,
            use_freezes_clock: false,
            hurt_keeps_turn: false,
            sequels: Vec::new(),
            sides: vec![0, 1, 0, 1],
        }
    }

    /// The bars after each swap that these counts call for.
    fn swaps(mut bars: Bars, counts: &[i32]) -> Vec<Vec<Vec<usize>>> {
        let mut seen = Vec::new();
        while bars.swap_next(counts) {
            while bars.are_swapping() {
                bars.move_on();
            }
            seen.push(bars.sides.clone());
        }
        seen
    }

    #[test]
    fn a_swap_shows_in_its_17th_frame() {
        let mut bars = Bars::in_order(&[2, 1], &two_sides());
        assert!(bars.swap_next(&[1, 2]));
        let mut frames = 0;
        while bars.are_swapping() {
            assert_eq!(bars.sides, [[0], [1]]);
            bars.move_on();
            frames += 1;
        }
        assert_eq!((frames, bars.sides.clone()), (17, vec![vec![1], vec![0]]));
    }

    #[test]
    fn the_stronger_side_stands_first_and_in_it_the_stronger_team() {
        // Team 1 is the strongest of all, but its side has only 211 against 302.
        let bars = Bars::in_order(&[101, 201, 201, 10], &two_sides());
        assert_eq!(bars.sides, [[2, 0], [1, 3]]);
        assert_eq!(swaps(bars, &[101, 201, 201, 10]).len(), 0);
    }

    #[test]
    fn a_whole_side_swaps_at_once_after_the_teams_inside_the_sides() {
        let bars = Bars::in_order(&[101, 51, 201, 101], &two_sides());
        assert_eq!(bars.sides, [[2, 0], [3, 1]]);
        // Team 2 falls behind team 0, team 3 behind team 1, and 111 is less than 112.
        let seen = swaps(bars, &[61, 61, 50, 51]);
        assert_eq!(seen, [[[0, 2], [3, 1]], [[0, 2], [1, 3]], [[1, 3], [0, 2]]]);
    }

    #[test]
    fn equal_neighbours_keep_their_places() {
        let bars = Bars::at_places(&[Some(3), Some(1), Some(2), Some(0)], &two_sides());
        assert_eq!(bars.sides, [[3, 1], [2, 0]]);
        assert_eq!(swaps(bars, &[50, 50, 50, 50]).len(), 0);
    }

    #[test]
    fn a_team_without_a_bar_comes_last_on_its_side() {
        let bars = Bars::at_places(&[None, Some(1), Some(0), Some(2)], &two_sides());
        assert_eq!(bars.sides, [[2, 0], [1, 3]]);
    }
}
