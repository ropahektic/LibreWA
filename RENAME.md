# Names to change in the existing code

The specs in this hand-over use neutral words. The code and notes still use some older words;
please change them to the new ones. Behaviour must not change: every case group and every test
must stay exact. The case files themselves keep their column names and words until they are
re-exported, so the readers and writers keep the old spellings for now.

## Words

| where | now | change to |
|---|---|---|
| `src/rules.rs` lines 3, 8, 124 (doc comments, test name) | "ranked game", `the_ranked_numbers_are_those_of_the_specs` | "the standard settings", `the_standard_numbers_are_those_of_the_specs` |
| `src/bin/loam/case.rs` lines 98–119, 281 | comment "as in a ranked game"; variable `ranked`; test `rope_settings_are_ranked_unless_the_case_says_otherwise` | "standard settings"; `standard`; `rope_settings_are_standard_unless_the_case_says_otherwise` |
| `src/rope/shot.rs` line 300 | test `a_scheme_can_count_the_shots` | `the_settings_can_count_the_shots` |
| `src/character/clock.rs` lines 13–14, 57, 75 | doc "A landing with a parachute"; `ClockKind::LandChute` | "A landing that nothing in milestones 1 and 2 starts"; a neutral name such as `LandGentle` (the column word stays `land_chute` until the cases change) |
| `src/character/mod.rs` 47, 92–93, 132; `src/controls.rs` 163–200; `src/jumping.rs` 10–59 | `backflip`, `BACKFLIP_ANGLE` | the spec's words: "the second back jump" / `double_back_jump`, `DOUBLE_BACK_JUMP_ANGLE` (the column `backflip` keeps its name until the cases change) |
| `play/page.html` line 60 | "twice: backflip" | "twice: a higher back jump" |
| `src/character/state.rs` 58, 75; `play/page.js` 293; `tests/shot_case.rs` 30 | `StandingB`, `IdleD` | names by meaning, e.g. `StandingAfterTurn`, `ShotDone`; the column words `standing_b` and `idle_d` stay until the cases change |
| `QUESTIONS.md` 10 | "the scheme's value" | "the settings' value" |
| `QUESTIONS.md` 3; commit d572c27 | "parachute landing" | leave history as it is; use the new word from now on |

## Comments that cite a constant's origin

- `src/character/clock.rs` (`ALMOST_ONE = 65500`): say that it is the one number whose quotients
  give every clock step of 03 and 08, or list the steps of the spec directly.
- `src/angle.rs`: the sine table is written out as numbers. Generate it from the formula of 00
  (truncated 65536 · sin), or add a test that checks the table against that formula.
- Ratios and degree forms (`Fixed::ratio(96, 100)`, `Angle::of_turn(23, 100)`,
  `Angle::from_degrees(60)`, and the like): next to each, name the spec value it stands for.
