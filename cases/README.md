# Cases

Recorded runs of one character, frame by frame, from recorded games. A run is cut before anything
else can touch the character (another object near it, a blast, damage, water, a change of turn).

Every group has been exported again with the names of the current specs, and the runs of each
group are numbered without gaps.

- `1a-flight/` (`a001` to `a500`) runs without inputs (flying, sliding, landing, standing still).
- `1b-walk/` (`k001` to `k251`) runs with inputs (walking, crouching, jumping).
- `1c-rope/` (`r001` to `r367`) runs with the rope: aiming, the shot, attaching, swinging,
  wrapping, reeling, letting go, shooting again, and the flight and contact after.
- `1e-schemes/` (`e001` to `e679`) flight, walking and rope runs from games with other settings
  (options, gravity, rope power and mode, limited rope shots, the roof, water heights).
- `1g-turns/` (`w001` to `w110`) whole turns of one character (walking, jumping, rope, aiming,
  firing, weapon selects), each to one of the ends of 05, "Whole turns".
- `2a-launcher/` (`l001` to `l087`) one launcher shot each: from the fire press to the row after
  the blast, with every character in reach.
- `2b-settle/` (`b001` to `b538`) several characters until everything has come to rest: after a
  shot, or after an event between characters or with the land or the water (05, 07, 08).
- `3a-flow/` (`f001` to `f051`) whole turns with the turn flow: from the end of one turn to the
  end of the next (05, "Whole turns with the turn flow"; 09).
- `4a-bouncer/` (`x001` to `x028`, more to come) one bouncer thrown each, to its blast and until
  every character has settled (10, Block B).
- `4b-twin-gun/` (`y001` to `y020`) one use of the twin gun each: both shots, then every
  character to rest (10, Block G).
- `4c-arrow/` (`j001` to `j013`) one arrow use each (10, Block A), ending before the arrow
  becomes land.
- `4d-tools/` (`u001` to `u052`) jump-to uses (10, Block T).
- `4e-movement/` (`m001` to `m029`) the glider (`m001` to `m020`), the thruster and the spring
  rope (`m021` to `m029`): until every character is still (10, Block M).
- `4f-pieces/` (`z001` to `z013`) the other thrown and dropped bodies of 10, Block P: dropped
  charges, big bouncers, small splitters and one urn.
- `4g-placed/` (`v001` to `v005`) dropped traps (10, Block D).
- `4h-close/` (`h001` to `h028`) the swing, the chop and the uppercut: from the fire press until
  every character is still (10, Block H).
- `4k-seekers/` (`s001` to `s006`) the seeking shot and the flying seeker (10, Block S).
- `4i-strikes-flames/` (`i001` to `i006`) a bomb strike and fire bottles (10, Block F).
- `4j-burst-guns/` (`g001` to `g011`) the quick gun, the rapid gun and the small gun (10, Block K).
- `4l-walkers/` (`q001` to `q010`) the walker, the flying walker and the herd (10, Block W).
- `4m-diggers/` (`d001` to `d009`) the cutter and the borer (10, Block X).
- `4n-boxes-sickness/` (`c001` to `c005`) weapon boxes picked up (10, Block C).
- `land/<id>.pbm` the land around each run; `land/<id>.after.pbm` (2a, 2b, 3a, 4a to 4n) the land
  after the last row.

## File format

`<id>.tsv`, tab separated, plain text.

1. Lines `# key value`: values constant for the whole run (the land file, the land window, the
   rules of the game). `land` names the `.pbm` in `land/`; `land_left`, `land_top` give the pixel
   position of the image's top-left corner in the map. Everything outside the image is empty.
2. One header row with the column names.
3. One row per frame: the state at the start of the frame plus the inputs of that frame. Row N+1
   is the answer for row N.

Numbers are integers. Positions and speeds are 16.16 fixed point (65536 = 1 pixel); angles are
in 1/65536 of a turn. Words are used for states and clock kinds. The land image is a binary PBM
(P4), 1 = solid.

**Given land changes.** In some runs the land changes during the run in a way that is not what
the group tests (an arrow becoming land, a beam, the uppercut's or the dive's holes). Such a run
gives each change instead of asking you to make it:
- a header line `# land_change <row> <left> <top> <width> <height>`, in land pixels, in the same
  frame as `land_left` and `land_top`, clipped to the land image; at most one line per row, the
  box around every pixel that changed in that row's step;
- a file `land/<id>.c<row>.pbm` (`width` by `height`, 1 = solid): that rectangle as it is after
  the row's step.
Replace exactly that rectangle at the end of row `<row>`, before row `<row>` + 1 starts. A land
change is a given input, never a difference. Every carve or burn whose exact shape is not a
rule of the specs (the cutter's and the borer's cuts, the uppercut's hole, the burns of flames
and strikes, an arrow or a beam becoming land) is given this way, row by row, and not compared.
10 gives a plain shape by rule for each of them; use it only when a run gives no land change for
that row. The land after the last row is still compared. A run without such lines works as
before.

**The start of a body.** Every run of `2a-launcher/`, `2b-settle/`, `3a-flow/` and of every `4`
group now has the header key `body_rest_start` (-1 or 0; 10, Block P, "The resting mark
at the start: -1"); a run without it means 0. About half of `2b-settle/` and most of `3a-flow/`
have -1.

## Columns

Column prefixes for bodies: `c<k>_` a character, `g<k>_` a grave, `p_` the thrown or launched
body, `q<k>_` a piece (Block P), `m<k>_` a trap (Block D), `k<k>_` a box (Block C), `d<i>_` a strike's drop and `f<i>_` a
flame (Block F), `w<i>_` a walker (Block W). Each is compared as a body (a box's `holds` is given).

- **Inputs** (`in_*`): events of this frame, counts (above 0 = happened / held). `in_left`,
  `in_right`, `in_up`, `in_down`, `in_face_left`, `in_face_right`, `in_jump`, `in_backjump`,
  `in_fire`, `in_no_turn`, and in newer files `in_select` (weapon selects; the weapon chosen is
  the next row's `weapon`; 03, "Input events"). A file without `in_select` has no selects.
- **Roof:** the header key `roof` (01): 0 none, 1 a roof over the map's width, 2 everywhere.
- **Given facts** (read from the row, change only where a rule says so): `list_index`,
  `input_lock`, `shot_flying`, `has_turn`, `paused`, `weapon` (`none`, `rope`, `other`),
  `weapon_raised` (the selected weapon is one an idle character raises), `weapon_in_use` (a
  weapon use is in progress), `weapons_on`.
- **Predicted** (carried from frame to frame): every other column except `mid_*`.
- **`mid_x`, `mid_y`, `mid_vx`, `mid_vy`, `mid_state`**: the character right after the movement
  part of the previous frame, before inputs and behaviour. Row N+1 holds the mid values of the
  frame that went from row N to row N+1; row 0 holds those of the frame before the run. They are
  compared like the rest but not carried.
- `state` and `mid_state` use the words of the specs; `other` is any state outside milestone 1.
- `clock_kind` names which clock runs (`crouch`, `land_short`, `land_long`, `land_after_fire`,
  `land_gentle`, `getup`, `getup_long`, `getup_hard`, `walk`, `jump_after_fire`, else `other`);
  `clock` is its value (0 for `other`).

- **Grave columns** (newer files): one group per grave, `g<k>_x`, `g<k>_y`, `g<k>_vx`, `g<k>_vy`
  (05, "Grave columns"; 08, "The grave"). A given `g<k>_list_index` will follow later (08).

## Order of the inputs within a frame

Measured over all rows with more than one kind of event: the order is always the same,
**up, down, left, right, no turn, jump or back jump**, never reversed in any row. Fire never
came together with jump, back jump or no turn, and jump never with back jump, so their relative
order is not measured. Face events do not occur in these runs. A weapon select comes before all of them (03).

## Commands

A program under test answers these commands, each printing the header row and then one
predicted row per row of the run except the last:

- `step <run.tsv>`: predict row N+1 from the recorded row N (every frame starts from the truth).
- `free <run.tsv>`: start from row 0 and keep going on your own predictions; only the inputs and
  the given facts come from the file.
- `flow <run.tsv>` (`3a-flow/` only): start from the header and row 0; of the later rows only the
  input columns come from the file (05, "Whole turns with the turn flow").

A run counts as exact when every compared value of every frame matches.

## Rope runs (`1c-rope/`)

Extra header keys after the others: `rope_reach` (whole pixels), `rope_shots` (negative = no
limit), `rope_aim_floor`, `rope_damping`, `aim_fold_rule`, `shot_clamp_rule`, `turn_end_hold`.

Extra columns after `in_no_turn`: `aim`, `shot_tip`, `shot_dir`, `shot_reach`, `shots_left`,
`rope_attached`, `push`, `rope_on`, `anchor_x`, `anchor_y`, `rope_len`, `links`, `links_mark`,
`links_bend`, then the inputs `in_pause` and `in_turn_end`.

- In rope runs `shot_flying` and all the rope columns are predicted (carried), except the two
  inputs. `in_pause` / `in_turn_end` are 1 on row N when the turn becomes paused / ends at the
  very end of frame N; `paused` / `has_turn` show it from row N + 1.
- `links_mark` and `links_bend` list one value per link, `;` between. While no rope is attached
  (`rope_on` 0) they are `-` and `anchor_x`, `anchor_y`, `rope_len`, `links` are 0; the two lists
  are compared only while a rope is attached.
- The land image of a rope run covers everything the run can reach: every run was checked by
  playing it again with all land outside the image removed.

## Runs with other settings (`1e-schemes/`)

Every run has the rope header keys and columns of `1c-rope/` (rope runs or not), and one more
header key, `kind`: `flight`, `walk` or `rope` (which of the three kinds of run it is). The
header keys differ between runs here: read them per run, none is fixed. Two more carried
columns right after `walk_cycle`: `walk_distance` (x moved since the walk last restarted, 16.16)
and `walk_start_frame` (the `frame` of that restart).

## Launcher shots (`2a-launcher/`)

Columns as 05 "Shot runs": `frame`, the projectile columns, then one group per character with the
prefix `c0_`, `c1_`, ... The numbers follow the order of the behaviour steps (team by team, each
team's characters in turn) and belong to one character for the whole run; `c<k>_list_index` gives
the place in the movement order. Each group has the rope-run columns plus `health`, `power`, `in_fire_up`; in
runs from games with a walk delay also `walk_distance` and `walk_start_frame` (as 1e). Header keys:
those of `1c-rope/` plus `wind`, `carve_left`, `carve_top`, `carve_right`, `carve_bottom`,
`land_indestructible`, `bodies` (the number of character groups).

- Every run starts on the row of the fire press (no run starts while charging). Only the shooter
  has inputs. `p_mid_x`, `p_mid_y` on row N + 1 are the projectile's place after frame N's
  physics pass; 0 on the row where it first appears. `blast` is 1 on the row after the blast's
  frame (the last row).
- The land image covers every character's place, every projectile place and the whole crater.
  The judge compares the land after the last row with `land/<id>.after.pbm` (`--land-after
  <file>` on `step` and `free`), as its own line, apart from the columns.
- Every run was played again with every other body moved away and the land outside the image
  removed; nothing changed. No other kind of body, grave or other projectile is in the scene.
- `health` is compared on every row. The other characters' input columns are all 0.

## Whole turns (`1g-turns/`)

Columns as `1c-rope/` plus `health`, `power`, `in_fire_up` (as `2a-launcher/`), `in_select`,
`in_select_late`, `in_heal`, `in_idle_restart` and `other_kind` (05, "Whole turns"). Header keys:
those of `1c-rope/` plus `ends`, which says how the run ends (`turn_end`, `to_shot`, `to_weapon`,
`to_throw`, `to_contact`; 05), and one set `o<j>_aim_low`, `o<j>_aim_high`, `o<j>_aim_step`,
`o<j>_charged`, `o<j>_power`, `o<j>_after_shot`, `o<j>_in_air`, `o<j>_aim_in_use`,
`o<j>_select_clamp` for each `other` weapon of the run (05, "How an `other` weapon is aimed and
used"). The last two are new in every run of 1g and 2b; where a weapon's value is not recorded
they hold the default (1 and 0).

- `in_select` counts only the selects that come first in their frame; `in_select_late` counts
  the late ones (03, "Late selects").
- `w109` and `w110` were picked by hand for the 16-frame key repeat of `o<j>_aim_step` (05);
  `w110` starts in the middle of a turn.
- `in_idle_restart` is read from the result of its frame, so it is given, not a check: it is 1 in
  one row of one run, and that row says nothing about whether a program would predict it.

- Only the character of the turn is in the run; `health` is compared on every row.
- A weapon select in `in_select` comes before every other input event of its frame (03, "Input events").

## Several characters to the settle (`2b-settle/`)

538 runs, `b001` to `b538`, each with `land/<id>.pbm` and `land/<id>.after.pbm`. Columns as
`2a-launcher/` (`frame`, the projectile columns, `blast`, then one group `c<k>_` per character)
with the whole-turn columns of `1g-turns/` in every group, plus `c<k>_in_die` and `c<k>_present`
(08), and one group `g<k>_x`, `g<k>_y`, `g<k>_vx`, `g<k>_vy` per grave (05, "Grave columns").
Header keys: those of `2a-launcher/`, plus `c<k>_water_damping` and `c<k>_team` per character, the
`o<j>_` keys of each `other` weapon of the run (05), and `g<k>_team` per grave: the team of the
character whose death made it, as `c<k>_team`, or 0 when that character is not in the run.

What the runs hold:
- 131 runs with a shot: from the row where the projectile appears to the settle, with its blast;
- 407 runs with an event and no shot: characters running into each other, falls, slides, water;
- among all of them, 68 with a grave, 32 with a death and 18 with a drowning.
Runs whose recording held something the specs do not cover were left out.

- `in_idle_restart` is 0 everywhere in this group.
- `gravity_now` (row column, 05): the gravity of the row's frame. Only `b424` and `b459` have it;
  in every other run the header `gravity` holds for every row.

## Whole turns with the turn flow (`3a-flow/`)

51 runs, `f001` to `f051`, each with `land/<id>.pbm` and `land/<id>.after.pbm`; the land is the
whole map, and every character and grave of the map is a body. Columns as `2b-settle/` plus the
turn-flow columns and input columns of 05, "Whole turns with the turn flow"; header keys as
`2b-settle/` plus the settings and start values listed there. Run them with `flow`: the header,
row 0 and the input columns are all a program gets. If a start value a rule needs is missing, ask.

Exported again on 2026-12-17 (same ids, same rows): `in_select_team` and `in_select_weapon` now
name only a team's own weapon selects; `bar_order` (the bars' order) is a new column, given on
row 0 and compared on every later row.

Exported again on 2026-12-18 (same ids, same rows): every weapon 10 describes is written by its
word (`c<k>_weapon`, `in_select_weapon`, `weapon_order`, `t<n>_ammo_<w>`, `t<n>_delay_<w>`,
`<w>_raised`); `o<j>` keys stay only for weapons 10 does not describe. New: per character
`c<k>_fuse_setting` and `c<k>_bounce_high` (as in `4a-bouncer/`), and the header key `turn_message`
(05, 09 part 4). `c<k>_in_select` and `c<k>_in_select_late` are no longer compared (05).

`f035`: a fire bottle's flames burn the land and the run gives no land changes, so its land after
the last row is not compared (the burns are not rules, 10, Block F); every row is.

## Bouncer throws (`4a-bouncer/`)

Columns as `2a-launcher/` and `2b-settle/` (header keys, the projectile columns, one `c<k>_` group
per character, `g<k>_` groups for graves), plus the columns of 10, Block B, "Columns the cases
need": `p_kind` (`bouncer`, or `none` on rows without a body), `p_floor_bounce`, `p_resting`,
`p_list_index`, `p_contacts`, and per character `c<k>_fuse_setting` (0 .. 4, the seconds minus 1)
and `c<k>_bounce_high`.

- Every run starts on the row of the fire press. All throws so far are from the ground; throws
  from the rope will be added when there are any.
- `blast` is 1 on the row after the blast's frame; the run then goes on until every character has
  settled, as in `2b-settle/`. A bouncer that reaches the water sinks and is removed without a
  blast (one run, `x020`).
- A character that is gone (drowned, or its death blast) has `present` 0 and all its other
  columns 0 from the next row on, as in 05.
- The land after the last row is `land/<id>.after.pbm`, compared as in `2a-launcher/`.

## Twin gun uses (`4b-twin-gun/`)

Columns as `4a-bouncer/` without the bouncer columns, plus:
- `shot`: 1 on the row after the frame in which a shot went out (as `blast`); `shot_met` (0
  nothing, 1 land, 2 a character), `shot_x`, `shot_y` (the meeting point, fx) on that row, 0 on
  every other row;
- per character `c<k>_gun_shots_left` (2 at the select, then 1, then 0; 0 for the others);
- row columns `turn_clock` and `retreat_clock` (as in `3a-flow/`, ms) and `paused`;
- `clock_kind` `gun_wait` and `gun_fire` with `clock` while firing (10, Block G).

- Every run starts on the row of the first fire press and has one use: the first shot, the time
  between the shots (the character may move and aim), the second shot, then every character to
  rest. Fire presses while firing do nothing.
- The land changes where a shot meets something; the land after the last row is
  `land/<id>.after.pbm`.

## Movement tools (`4e-movement/`)

Columns as `4a-bouncer/` without the bouncer columns, plus the columns of 10, Block M, "Columns
the cases need": header keys `thrust_fuel_start`, `thrust_speed_cap`, `glider_wind_share`; per
character `thrust_fuel`, `thrust_side`, `thrust_up`, `spring_v`, and `spring_rest` (given).
`state` and `weapon` take the words `glider`, `thruster` and `spring_rope`.

- `m001` to `m020`: the glider.
- Thruster: `m021`, `m022`, `m025`, `m026`, `m028`. Spring rope: `m023`, `m024`, `m027`, `m029`.
- None of these runs changes the land. Some runs carry `walk_distance` and `walk_start_frame` per
  character (05) where the glider runs did not.

## Thrown and dropped bodies (`4f-pieces/`)

Columns as `4a-bouncer/`, plus the columns of 10, Block P, "Columns the cases need": `p_rest`
(the rest clock), `rng` (the world generator, compared), and per piece `q<i>_...` with the given
start columns. `weapon` and `p_kind` take the words of Block P.

- `z001` to `z004` dropped charges, `z005` to `z008` big bouncers, `z009` a small splitter (5 pieces),
  `z010` an urn (3 pieces), `z011` to `z013` small splitters whose pieces go off in the frame they
  appear (beside a character), so no piece is ever on a row and these runs have no `q<i>_`
  columns. Splitter-5 and lobber runs come if any are found.
- Every run starts on the row of the fire press.
- Some runs have `body_rest_start -1` (see "The start of a body" above).
- Every run has the header keys `hit_draw_share` (25 or 100: how many draws a blast makes for each
  character it hurts, 07) and `strong_splitter` (1 or 0: which of the two small splitter records
  of 10, Block P, the game uses). `z005` to `z008` and `z011` have 100 and 0, the others 25 and 1.
- Per character `c<k>_fuse_setting` and `c<k>_bounce_high` (given, as `4a-bouncer/`); per grave
  `g<k>_x`, `g<k>_y`, `g<k>_vx`, `g<k>_vy` and `g<k>_list_index` (08).
- The character draws of 08, "Random draws": per character `c<k>_look`, `c<k>_look_phase`,
  `c<k>_look_next`, `c<k>_look_wait`, `c<k>_look_hurt`, `c<k>_sound_wait`, `c<k>_sick_dose`
  (first row = start values, later rows compared), and per character outside the run `u<i>_before`,
  `u<i>_state`, `u<i>_health`, `u<i>_sick_dose`, `u<i>_look`, `u<i>_look_phase`, `u<i>_look_next`,
  `u<i>_look_wait`, `u<i>_look_hurt` (same meaning; `before` = how many of the run's characters
  have their behaviour step before its own). Looks that are not standing looks show as `other`.

## Close hits (`4h-close/`)

Columns as `4a-bouncer/` without the bouncer columns, plus per character `hit_close` (1 on the
row of the frame in which the character was hit, compared). `weapon` takes the words `swing`,
`chop` and `uppercut`; `state` the words `uppercut` and `chopping` (the chop, from the press to the
end of the use). Header keys `c<k>_water_damping` per character, as in `2b-settle/`.

- `h001` to `h020`: the swing, each from the fire press until every character is still; one swing
  hits nobody.
- The chop: `h021`, `h023`, `h024`, `h027` hit a character, `h028` misses.
- The uppercut: `h022`, `h025`, `h026`, all hits. Its hole is given (`# land_change`, see "Given
  land changes"): `h022` has one; `h025` and `h026` cut no land.

## Dropped traps (`4g-placed/`)

Columns as `4a-bouncer/` without the bouncer columns, plus per trap `m0_on`, `m0_x`, `m0_y`,
`m0_vx`, `m0_vy`, `m0_arm`, `m0_fuse`, `m0_triggered`, `m0_armed` (10, Block D). `weapon` takes the
word `trap`.

- Each run starts on the row of the fire press and ends when the trap is armed and at rest; some
  traps are triggered inside the run, none goes off inside it.
- Not in these files: `m<i>_phase` and the trap's water damping (no trap reaches the water).

## Arrows (`4c-arrow/`)

Columns as `4b-twin-gun/`, plus the columns of 10, Block A, "Columns the cases need": `p_turn`
(given), `p_gravity`, `p_spent`, `hit_body`, and `p_kind` with the word `arrow`. `weapon` takes the
word `arrow`.

- Each run ends before the frame in which the arrow would become land, so no run changes the
  land; runs that do will give the change as described under "Given land changes".

## Tools (`4d-tools/`)

Columns as `4a-bouncer/` without the bouncer columns, plus the columns of 10, Block T, "Columns
the cases need": the input columns `in_target_x`, `in_target_y`, the given `target_x`,
`target_y`, the carried `jump_progress`, the header key `beam_range`. `weapon` takes the word
`jump_to`, `state` the word `jumping_to`.

- All 52 runs are jump-to uses. The character that uses it is not always `c0`: in many runs
  another character jumps and `c0` only stands by. Pick-character and beam runs come later.

## Diggers (`4m-diggers/`)

Columns as `4h-close/` without the graves, plus the columns of 10, Block X, "Columns the cases
need": `rng` (compared on every row), per character `tool_time`, `cut_progress`, `cut_base`,
`cut_count` (carried) and `hit_close`. `weapon` takes the word `cutter`, `state` the word
`cutting` (the borer's will be `borer` and `boring`).

- The cutter: `d001` and `d002` hit no one; `d003` to `d005` hit a character.
- The borer: `d006` to `d009`, all hit a character (`weapon` `borer`, `state` `boring`).
- The cuts and bites are given: each carving row has a `# land_change` line and a `land/<id>.c<row>.pbm`
  file as described under "Given land changes" (up to about 160 per run). Apply them; what the
  group checks is the motion, the timing, the hits and the draws. The land after the last row is
  compared as usual.

## Seekers (`4k-seekers/`)

Columns as `2a-launcher/`, plus the columns of 10, Block S, "Columns the cases need": `p_kind`,
`p_delay`, `p_steer_time`, `p_sx`, `p_sy`, `rng` (compared), per character `in_target_x`,
`in_target_y` (input) and `target_x`, `target_y`, and the header key `seek_scale`. `weapon` and
`p_kind` take the words `seeking_shot` and `flying_seeker`.

- `s001` to `s005`: the seeking shot; `s006`: the flying seeker. One blast each, compared as in
  `2a-launcher/`; no land change is given.

## Boxes (`4n-boxes-sickness/`)

Columns as `2a-launcher/`, plus the columns of 10, Block C, "Columns the cases need": per box
`k<i>_on`, `k<i>_x`, `k<i>_y`, `k<i>_holds` (given at row 0) and `k<i>_got` (compared on the row
after the pickup), `rng` (compared), per character `sick` and `sick_dose`, and the header key
`box_weights`.

- Weapon boxes only, picked up by touch or from near: `c001` to `c005`, one to three pickups each.
  Contents are weapon words of 10 or `o<j>`; `drawn` means the box draws its contents at the
  pickup.
- No character is sick in these runs, and no cloud appears; sickness and cloud runs come later.

## Burst guns (`4j-burst-guns/`)

Columns as `4b-twin-gun/` without `gun_shots_left`, `turn_clock`, `retreat_clock`, the projectile
and blast columns, plus the columns of 10, Block K, "Columns the cases need": per character
`burst_shots` (carried), `rng` (compared). `shot`, `shot_met`, `shot_x`, `shot_y` as in
`4b-twin-gun/`. `weapon` takes the words `quick_gun` and `rapid_gun`.

- The quick gun: `g001`, `g003`, `g008`, `g009` (10 shots each). The rapid gun: `g002`, `g004` to
  `g007` (20 shots each). The small gun: `g010`, `g011` (1 shot each).
- The holes the shots make are a rule (10, Block G), so they are not given: make them; the land
  after the last row is compared.

## Strikes and flames (`4i-strikes-flames/`)

Columns as `2a-launcher/`, plus the columns of 10, Block F, "Columns the cases need": per
character `in_target_x`, `in_target_y`, `in_strike_dir` (input) and `target_x`, `target_y`; per
drop `d<i>_...` (as the launcher's projectile); per flame `f<i>_on`, `f<i>_x`, `f<i>_y`, `f<i>_vx`,
`f<i>_vy`, `f<i>_s`, `f<i>_t`, `f<i>_c`, `f<i>_k`, `f<i>_side`, `f<i>_moving`, `f<i>_landed`,
`f<i>_b` (given when made); `rng` (compared); header keys `fire_cap`, `fire_hit_cost`,
`fire_turn_cost`. `weapon` takes the words `bomb_strike` and `fire_bottle`.

- `i001`: a bomb strike; `i002` to `i006`: fire bottles. No fire strike runs yet.
- Flames are numbered in the order they are made.
- The blasts' holes are a rule (07), so they are not given; the land after the last row is
  compared. No flame burns land in these runs, so none has a `# land_change` line; burns, where
  a later run has them, are given.

## Walkers (`4l-walkers/`)

Columns as `2a-launcher/`, plus the columns of 10, Block W, "Columns the cases need": the input
`in_herd`; per walker `w<i>_on`, `w<i>_x`, `w<i>_y`, `w<i>_vx`, `w<i>_vy`, `w<i>_dir`, `w<i>_fuse`,
`w<i>_resting`, `w<i>_flying`, `w<i>_heading` (carried); `rng` (compared). `weapon` takes the words
`walker`, `flying_walker` and `herd_walker`.

- The walker: `q001` to `q004`, `q006`. The flying walker: `q005`, `q007` to `q009`. The herd:
  `q010` (three blasts).
- Every run ends with the walker's blast; the blasts' holes are a rule (07), so they are not
  given, and the land after the last row is compared.
