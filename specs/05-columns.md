# 05 Case columns and spec terms

Each case row holds the state at the start of a frame and that frame's inputs (00, "Frames").
This table names every column, the term the specs use for it, and whether the next frame depends
on it. "fx" means a 16.16 number (65536 = 1 pixel or 1.0); angles are in 1/65536 of a turn.

Columns marked "carried" are part of the state: a program must keep them from frame to frame.
Columns marked "given" are facts the case supplies on every row; they change only where a spec
rule says so, otherwise they are read from the next row. 

## What is compared

A run is exact when the values that affect play agree on every row. Compared:
- positions and speeds of characters and bodies;
- states that change what a character can do;
- health and damage;
- the land;
- clocks: the turn, the retreat and the fuses;
- whose turn it is, and the turn's phases.

Given by the case and never derived: everything random (where pieces start, the wind, what a
drop contains). A program takes these from the case and uses its own random numbers for them.

Not compared, and not to be built for matching: the `rng` column and every count of draws; looks
and their phases; idle counts; sound waits; values that are only shown (the shown health as it
eases, the order of the health bars, text lines); and any counter that never changes movement,
damage, the land, the clocks or the turn order. Where the specs describe such values, they are
for information only.

## Header values (`# key value`, constant for the run)

| key | spec term | standard value | used in |
|---|---|---|---|
| land | land image (`.pbm`, 1 = solid) | | 01 |
| land_left, land_top | pixel position of the image's top-left corner | | 01 (outside the image is empty) |
| land_width, land_height | size of the whole land | | 01 |
| gravity | gravity | 15728 | 02 |
| stop_threshold | stop threshold | 26214 | 02 |
| speed_cap | speed cap | 2097152 | 02 |
| rope_speed_cap | swing cap | 1048576 | 04 |
| water_line, kill_line | water line, kill line (pixel rows) | | 02 |
| map_left, map_right | map sides (fx) | | 04 |
| fall_damage | fall-damage value (copied into `fall_hurt_gate`) | 50 | 02, 03 |
| land_needs_support | "land needs support" option (0 = off) | 1 | 02 |
| head_contact_rule | head-contact option (0 = off) | 0 | 02 |
| fast_flight_rule | fast-flight option (negative = never tumbling) | 0 | 02 |
| walk_delay | walk-delay option (negative = on) | 0 | 03 |
| roof | the invisible roof: 0 none, 1 over the map's width, 2 everywhere | 0 | 01 |
| g<k>_team | the team of grave k, numbered as `c<k>_team`: the team of the character whose death made it. When that character is not among the run's characters, 0 (unknown). The value is a best guess from the recording (the character that left the run nearest to the grave), not a recorded fact; one recorded grave disagrees with the death in its run. It matters only for the place of the grave's behaviour step among the teams (08), and that step only sets the activity count, the water mark and the removal at the kill line, which no other body's step of the same frame reads in any recorded case; so with 0 any place gives the same rows (all such runs exact with the first team's place) | | 08 |
| start_wait | the start wait's length in seconds (09; proposed, not exported yet) | 5 or 10 seen | 09 |
| use_freezes_clock | 1: the turn clock is frozen while `weapon_in_use` is 1 (09; proposed, not exported yet) | 1 (0 in an older game) | 09 |
| turn_time | the turn clock at the turn start, in seconds (09 part 6; proposed, not exported yet) | 10, 15, 45 seen | 09 |
| retreat_time | the retreat setting, in seconds (09 part 6; proposed) | 3, 5, 10 seen | 09 |
| rope_retreat_time | the least retreat after a use from the rope or another tool, in seconds (09 part 6; proposed) | | 09 |
| retreat_frames | the retreat's actual length for the run's own use, in frames (09 part 6: weapons differ; proposed) | 1, 150, 250, 500 seen | 09 |
| hurt_keeps_turn | 1: the turn goes on when the character with the turn is hurt (09 part 2; proposed) | 0 in every recorded game | 09 |
| gravity_now (row column) | the gravity of the row's frame (09, "Effects that last a turn"); it differs from the header `gravity` only when a turn effect ends inside the run: only b459 and b424 | 15728 or 7864 | 09 |

## Row columns

| column | spec term | type | kind | spec |
|---|---|---|---|---|
| frame | frame number | integer | carried (+1 a frame) | 00 |
| x, y | position | fx | carried | 00, 02 |
| vx, vy | speed | fx per frame | carried | 02 |
| state | state (words in 03, "States") | word | carried | 02, 03, 04 |
| facing | facing (-1 left, +1 right) | integer | carried | 02, 03 |
| facing_set_frame | frame of the last turn by a contact | integer | carried | 02 |
| angle | rolling angle (02); on the rope, the rope's angle (04) | angle | carried | 02, 04 |
| in_water | "in water" flag | 0/1 | carried | 02 |
| gravity_applied | "gravity applied" flag | 0/1 | carried | 00 (moving), 02 |
| rest_counter | resting mark (above 0 = resting) | integer | carried | 02 |
| list_index | the place in the movement order (08), counted from 1, as it is at the start of the row's frame (see below). An aid for reading the runs step by step, not something the game shows | integer | given | 02, 08 |
| max_contact_vx, max_contact_vy | the side peak and the vertical peak: the largest contact speeds since the character last stood | fx | carried | 02, 03 |
| hard_landing | hard-landing mark | 0/1 | carried | 02 |
| fall_hurt_gate | fall-hurt value | integer | carried | 02, 03, 04 |
| idle_count | idle count | integer | carried | 03 |
| input_lock | input lock | integer | given | 03 |
| walk_phase | walk phase | fx | carried | 03 |
| walk_anchor_x | walk anchor | fx | carried | 03 |
| walk_cycle | remembered cycle | integer | carried | 03 |
| walk_dir_last | previous walk direction | integer | carried | 03 |
| jump_kind | jump kind: 1 forward, -1 back, 0 hop | integer | carried | 03 |
| double_back_jump | double-back-jump mark | 0/1 | carried | 03 |
| clock_kind | kind of clock running: `crouch`, `land_short`, `land_long`, `land_after_fire`, `land_gentle`, `getup`, `getup_long`, `getup_hard`, `walk`, `jump_after_fire` (the jump pose after a weapon was fired in the air; its landing is `land_after_fire`), else `other` | word | carried | 03 |
| clock | the clock of that kind (0 when the kind is `other`) | fx | carried | 03 |
| shot_flying | a rope shot is flying (walk steps wait) | 0/1 | given | 03, 04 |
| has_turn, paused, weapon, weapons_on | facts per frame: has the turn, turn paused, selected weapon (none / rope / other), weapons enabled | | given | 03, 04 |
| weapon_raised | 1 if the selected weapon is one an idle character raises (goes to aiming after the idle count); 0 if not, or no weapon | 0/1 | given | 03 |
| weapon_in_use | a weapon use is in progress (the idle count does not rise) | 0/1 | given | 03, 04 |
| mid_x, mid_y, mid_vx, mid_vy, mid_state | the state right after the physics pass (02), before the inputs; `mid_state` uses the same words as `state`. An aid for reading the runs step by step (it shows where a difference starts within the frame), not something the game shows | | compared, not carried | |
| in_left, in_right, in_up, in_down | held keys (count of events this frame; more than 0 = held) | integer | input | 03, 04 |
| in_face_left, in_face_right | face events | integer | input | 03 |
| in_jump, in_backjump | jump and back-jump events | integer | input | 03, 04 |
| in_fire | fire events | integer | input | 04 |
| in_no_turn | no-turn events | integer | input | 03, 04 |
| in_select | weapon selects in this frame (0 or 1 recorded); the weapon chosen is the next row's `weapon` | integer | input | 03 |

Order of the events within one row (measured over every case row with more than one kind of
event, never reversed): up, down, left, right, no turn, then jump or back jump. Fire never comes
with jump, back jump or no turn in these runs, jump never with back jump, and face events do not
occur, so those relative places are not measured. A weapon select (`in_select`) comes before
all of them (03, "Input events").

`state` and `mid_state` take the words of 03 or `other` (any state outside milestone 1).
Not in the cases: whether a weapon other than the rope can be aimed with up and down; if a run
needs it, note it in `QUESTIONS.md`.

The shipped header, in order:
`frame x y vx vy state facing facing_set_frame angle in_water gravity_applied rest_counter
list_index max_contact_vx max_contact_vy hard_landing fall_hurt_gate idle_count input_lock
walk_phase walk_anchor_x walk_cycle walk_dir_last jump_kind double_back_jump clock_kind clock shot_flying
has_turn paused weapon weapon_raised weapon_in_use weapons_on mid_x mid_y mid_vx mid_vy mid_state in_left in_right in_up
in_down in_face_left in_face_right in_jump in_backjump in_fire in_no_turn`.
Header keys, in order: `land land_left land_top land_width land_height gravity stop_threshold
speed_cap rope_speed_cap water_line kill_line map_left map_right fall_damage land_needs_support
head_contact_rule fast_flight_rule walk_delay roof`.

## Rope runs (group 1c)

Rope cases carry these extra header keys after the others, in this order:

| key | spec term (04) | unit | standard value |
|---|---|---|---|
| rope_reach | reach | whole pixels (not fixed point) | 462 |
| rope_shots | shots (negative = no limit) | integer | -1 |
| rope_aim_floor | aim floor | angle | 32768 |
| rope_damping | rope damping | fx | 64552 |
| aim_fold_rule | aim fold-over option (0 = off) | integer | 0 |
| shot_clamp_rule | option that skips the aim clamp when a ground shot starts (0 = off: the clamp applies) | integer | 0 |
| turn_end_hold | turn-end hold setting (04, "Contacts end the turn's rope"; 0 = off) | integer | 0 |

The swing cap is the header key `rope_speed_cap` (above).

And these extra columns after `in_no_turn`, in this order, all carried except the last two:

| column | spec term (04) | type |
|---|---|---|
| aim | ground aim A | angle |
| shot_tip | tip length of the flying shot | fx (whole pixels = shot_tip >> 16) |
| shot_dir | direction of the flying shot; after a let-go, the stored next shot direction | angle |
| shot_reach | the reach the flying shot was fired with | whole pixels |
| shots_left | shots left this turn (negative = no limit) | integer |
| rope_attached | the turn's "rope attached" mark | 0/1 |
| push | push flag | 0/1 |
| rope_on | a rope is attached | 0/1 |
| anchor_x, anchor_y | anchor | fx |
| rope_len | rope length | fx |
| links | link count n | integer |
| links_mark | wrap marks m(0); m(1); ... one per link, `;` between, `-` when no rope is attached | angles |
| links_bend | bends b(0); b(1); ... same form | angles |
| in_pause | 1 when the turn becomes paused at the very end of this frame (input, not carried; 04, "Losing the turn on the rope") | 0/1 |
| in_turn_end | 1 when the turn ends at the very end of this frame (input, not carried; 04, "Contacts end the turn's rope") | 0/1 |

With no rope attached (`rope_on` 0), `anchor_x`, `anchor_y`, `rope_len` and `links` are 0 and both link
lists are `-`. `shot_tip`, `shot_dir` and `shot_reach` keep their last values after a shot ends, however
it ends: a shot that attaches or misses shows the tip length already grown in that frame (04, "The shot
in flight", step 2); one dropped by a contact keeps the length it had. A let-go changes only `shot_dir`
(the stored next direction). `push` keeps its value after a let-go.

`shot_flying` (above) is the "shot flying" flag. In a rope run it is carried, like the columns here:
the program simulates the shot itself and the judge compares it. On the first row of a rope run every one of
these is given, so a run never starts from a guess.

## Runs with other settings (group 1e)

Every 1e run has the rope header keys and columns of group 1c, rope run or not, and one more
header key:

| key | meaning | values |
|---|---|---|
| kind | which kind of run | `flight`, `walk` or `rope` |

The header values differ between runs (gravity, fall damage, land needs support, the borders and
roofs, walk delay, rope reach / shots / aim floor / damping); none is fixed in this group.

Two more columns, right after `walk_cycle`:

| column | meaning | unit | carried / given | file |
|---|---|---|---|---|
| walk_distance | x moved since the walk last restarted (signed: the sum of the walk steps' x changes) | 16.16 | carried | 03 |
| walk_start_frame | the frame of that restart (the same counter as the `frame` column: the restart in the frame of row N stores row N's `frame`) | integer | carried | 03 |

Both are written by a walk restart (03, "One walk step", step 2: distance 0, start frame = this
frame) and by the walk step's move (distance grows by the x change); nothing else changes them
during a run. They decide the walk-delay option (`walk_delay` negative, 03).

## Start values a run needs

Every carried column above is on the first row, so a run never starts from a guess. Values that
are not columns yet and that a rule reads (all for 04) are listed as open in 04, "Not yet
specified", until the cases carry them.

## Shot runs (milestone 2, group 2a: one launcher shot and its blast)

A shot run holds several bodies: every character that can matter, and the projectile once it
exists. The terms are these.

### New header keys (after the others, in this order)

| key | spec term | standard value | used in |
|---|---|---|---|
| wind | the turn's wind (fx per frame, positive = right) | -18724 .. 18724 | 06 |
| carve_left, carve_top, carve_right, carve_bottom | the carvable rectangle (pixels; right and bottom not included) | 0 0 1920 696 (also 0 8 1920 696, 8 8 1912 688) | 07 |
| land_indestructible | whole-map indestructible option (0 = off) | 0 | 07 |
| bodies | number of characters in the run (each has its own column group) | | |
| c<k>_water_damping | the water damping d of character k (08, "Drowning"), one key per character | 49152 .. 52416 | 02, 08 |
| c<k>_team | the team of character k: 1, 2, ... numbered in the order the teams take their behaviour steps; equal numbers = one team. A grave has the team of the character whose death made it (08), so it needs no key of its own (proposed; the export does not write it yet) | | 08 |

### New state words

`charging`, `firing`, `after_shot` (06), and `shot_done` (a second state after the shot, 08). The words
of 03 keep their meaning; `blown` and `tumbling` are what a blast sets (07). `skimmed` is what a
water skim sets (02, "Water"; 03 gives its rules: those of blown).

### When `list_index` is taken

`list_index` is the body's place at the start of the row's frame, before that frame's physics
passes. Places left empty by bodies removed in the previous frame are closed up by then.

Within the frame, the program works out the place itself:
- A body sent to the back before its physics pass (08, "Going to the back") has the
  number of places at that moment, empty ones included, plus 1. That is the place its resting
  skip (02) uses.
- A body removed in this frame leaves its place empty until the frame ends, so the places of the
  others do not change before the next frame.

### Order and names

One row per frame: first `frame`, then the projectile columns, then one group of columns per
character, each name with the prefix `c0_`, `c1_`, ... (`c0_x`, `c1_x`). A number belongs to one
character for the whole run. The numbers follow the order in which characters take their behaviour
steps (06), which never changes; the movement order does change, and `c<k>_list_index` gives it. Only the shooter
has inputs; the input columns of the others are 0. No run starts in the state `firing`.

### Character columns

Each character has the milestone-1 columns (rope columns included) plus:

| column | spec term | type | kind | spec |
|---|---|---|---|---|
| health | health | integer | carried | 07, 08 |
| power | shot power P | fx | carried | 06 |
| aim | ground aim A (already a rope-run column) | angle | carried | 04, 06 |
| in_fire_up | fire released events | integer | input | 06 |
| in_die | 1 on the row where this character starts dying (given by turn logic) | 0/1 | input | 08 |
| present | the character is still in the movement order (0 after drowning or its death blast) | 0/1 | carried | 08 |

`weapon` gains the word `launcher`. `state` gains `dying` (08); a character that is removed (death
blast, drowning) has `present` 0 and all its other columns 0 from the next row on. `clock_kind` gains
`jump_after_fire` and `land_after_fire` (08).

### Projectile columns

| column | spec term | type | kind | spec |
|---|---|---|---|---|
| p_on | a projectile exists | 0/1 | carried | 06 |
| p_x, p_y, p_vx, p_vy | its position and speed | fx | carried | 06 |
| p_in_water | its "in water" flag | 0/1 | carried | 06 |
| p_fuse | its fuse clock (ms) | integer | carried | 06 |
| p_mid_x, p_mid_y | its position after its physics pass (the blast point in the blast frame) | fx | compared | 06, 07 |
| blast | 1 on the row of the frame in which a blast happened | 0/1 | compared | 07 |

With no projectile, the `p_` columns are 0.

### Grave columns

One group per grave made in the run (where the header row puts it), numbered in the
order they are made: `g<k>_x`, `g<k>_y`, `g<k>_vx`, `g<k>_vy` (fx, carried; 0 before the grave
exists). They follow "The grave's movement" (08) and are compared as a check; no character column
depends on them.

### Land

The land image is given once in the header. A blast changes it: the judge compares the land after
each blast frame with the program's (07); the case gives no land rows.

### Random generator

The cases do not carry it: no outcome of a launcher run depends on a draw (06, 07, "Random
draws").

## Whole turns (group 1g)

A run of this group is one character's whole turn, or the part of it up to one of the ends below.
Only that character is in the run. The header and the columns are those of the groups before,
with the rope columns (1c), `health`, `power`, `in_fire_up` (2a) and the following.

### Header key `ends` (after the others)

| value | the run ends at |
|---|---|
| `turn_end` | the row after the turn ends (`in_turn_end` is 1 on the row before) |
| `to_shot` | the row before the frame of the first blast |
| `to_weapon` | the row before a weapon other than the rope is used from the rope, or before an `other` weapon is used from the ground when what its use does is not covered by these specs (w109, w110) |
| `to_throw` | the row before the character is thrown by something the run does not hold |
| `to_contact` | the row before the character first meets another character (the others are not in the run) |

### Given event columns

| column | meaning | unit | carried / given | file |
|---|---|---|---|---|
| in_select | weapon selects in this frame (as above; 03, "Input events"). Only the selects that come first; the late ones are in `in_select_late` | integer | input | 03 |
| in_heal | health gained in this frame from outside the movement (0 else); `health` on row N + 1 = `health` on row N + `in_heal` | whole points | input | 08 |

### More given input columns

| column | meaning | unit | file |
|---|---|---|---|
| in_select_late | late weapon selects in this frame (03, "Late selects") | integer | 03 |
| in_idle_restart | 1 in a frame whose idle count is set back to 0 at its start (03, step 3, "Idle restart") | 0/1 | 03 |
| other_kind | the j of the selected `other` weapon (below), -1 for none | integer | 05 |

Two selects of one character in one frame (both columns 1, or either one 2) are not recorded: 0 in 8,390 selects. No further column is needed; a case that shows it may be refused.

### How an `other` weapon is aimed and used (header keys)

So that the weapons that are not the rope or the launcher can stay `other` in the cases, a run
carries one set of keys for each `other` weapon used in it, `o<j>_...` (j = 0, 1, ... in the order
they are first selected), and the given column `other_kind` (the j of the selected `other` weapon,
-1 for none). Settled against the 14 runs that wait on them (question 73); final list:

| key | meaning |
|---|---|
| o<j>_aim_low, o<j>_aim_high | the aim's range while aiming (how it is kept there: `o<j>_aim_step`). A weapon whose aim does not move has low = high |
| o<j>_aim_step | how entering aiming and the up / down keys treat the aim. **512** (most weapons): as for the rope (04, "Aiming on the ground"): entering aiming (a key, the idle time, or a select that puts the character in aiming or keeps it there) keeps the aim within the range and rounds it down to a multiple of 512; up and down step it by 512 in every frame they are held, and the aim is kept within the range. **A larger step** (several weapons share this rule, each with its own step and range; only 8192 is recorded): the aim takes only the multiples of the step inside the range (8192 with range 24576 .. 40960: 24576, 32768, 40960). Entering aiming without a key rounds the aim to the nearest of them (a tie going up; no tie is recorded), and below or above the range to its end (from standing 8192 gives 24576; 33792 gives 32768; 38400 and 39936 give 40960; 48128 .. 61440 give 40960). In a frame with a key the step is added first and the sum is then rounded the same way and kept within the range (walking with up from 35840: 44032, rounded 40960; from 8192 with up: 16384, rounded 24576, not 32768). A select comes before the keys of its frame (03), so a select into aiming with a key rounds first and then steps (aiming at 52224, a select with down: 40960, then 32768). Such a key steps in the frame it is pressed and then once every 16 frames while it is held; each of up and down has its own count: a step sets it to 16, it goes down by one at the start of every frame (whether the key is held or not), and the key steps only in a frame where its count has reached 0, so pressing it again less than 16 frames after its last step does not step. Such a waiting key still puts a standing or walking character in aiming, with the rounding of an entry, only without the step (not recorded). Recorded twice, both outside the 1g runs: down held for 17 frames from 40960 steps in the first frame (32768) and in the 17th (24576), not in between; down held in frames 0 to 3 steps in frame 0 (to 32768), held again in frames 8 to 11 does not step, held again from frame 16 steps (to 24576). The separate counts of up and down are not recorded. **0**: up and down put the character in aiming as usual but leave the aim as it is (not recorded with a key). **-1**: the weapon has no aim: up and down do nothing at all (no step, and they do not put the character in aiming). With 0 or -1 the aim is never kept within the range nor rounded, however aiming is entered (a key, the idle time, a select, the fire key): it stays as it is (not recorded, apart from the select of w069 below) |
| o<j>_charged | 1: the fire key charges as for the launcher (06), the power growing by `o<j>_power` a frame; 0: it fires on the press, and the power becomes `o<j>_power` |
| o<j>_power | see `o<j>_charged` |
| o<j>_after_shot | the rows of after_shot after the shot; then shot_done for one row, then standing |
| o<j>_in_air | 1: usable in a jump (08, "The jump and landing after a weapon used in the air") |
| o<j>_aim_in_use | default 1. 1: up and down go on moving the aim (by `o<j>_aim_step`, kept within the range) in every row with `weapon_in_use` 1 (firing, after_shot, shot_done), as for the projectile weapon of 06; 0: they do nothing while `weapon_in_use` is 1. Most aimed weapons have 1; recorded 0 for one swung weapon (11 after_shot rows with up held and the aim inside its range, kept) and 1 for one several-shot weapon (8 rows in firing, after_shot and shot_done, each moved 512). A walk key held in the same frame stops it (not recorded). In the cases: 0 only for the weapon with range 32768 .. 55705, 1 for every other |
| o<j>_select_clamp | default 0. 1: a select of this weapon puts the aim into [`o<j>_aim_low`, `o<j>_aim_high`] at once, in every state (getting_up too), with no rounding; when the character is then in aiming, the entry's rounding follows (05 `o<j>_aim_step`). 0 (most weapons): a select changes the aim only by entering aiming. Recorded: b277 (getting_up, aim 60928, select: 55705 on the next row, still no aiming) and 3 selects in aiming from above 55705 (for example 57344 and 55808) to 55296, that is 55705 rounded down to 512; 1 weapon has it (the swung one above); the one with range 16384 .. 49152 has 0 (its selects in the runs do not clamp). In the cases: 1 only for the weapon with range 32768 .. 55705, 0 for every other |

Values seen in the recordings (unknown where no run reaches them, and no waiting run depends on
those):
- kind A (w004, w051, w096): range 32768 .. 55705, step 512, not charged, power 0, after_shot 26. Measured:
  50 steps, 8 frames held at each limit, a select in aiming at 57344 brought to 55296 (55705 kept within the range, then rounded down to 512; keys and entries never go above 55296), three shots
  firing 1, after_shot 26, shot_done 1.
- kind B (w005, w076, w103, w104, w108): range 24576 .. 40960, step 8192. Measured in the games
  of these runs (every character, the whole game): 15 entries into aiming by a select, the idle
  time or a key (8192, 3072, 20992, 28160 -> 24576; 33792 -> 32768; 35840 with up, 37376, 38400,
  44032, 51712, 55296, 56832, 58368 -> 40960; 52224 and 64000 with down -> 32768) and 47 key steps,
  each to the next multiple, a held key 16 frames after the last (with up held at 40960 the aim
  stays: w005, 30 frames). The old note "entering aiming from 32768 gives 40960" was the up key.
  Not fired in any of these runs.
- kind C (w013, w014): step 512, charged, power 873 a frame (873 .. 5238 in w013), after_shot 6; range not
  reached (10 up steps).
- kind D (w016, w030): step 0, not charged, power 3276, after_shot 6, in_air 1.
- kind E (w081, w082): step -1, not charged, power 0. Its after_shot is not seen: the turn ends in the frame
  of the press, and the end of a turn makes a character in a shot state stand (04, "When the turn
  ends"). So `o<j>_after_shot` of 0 is not what those rows show.
- the other kinds in w039, w060, w076: two of them are measured elsewhere as well: one charged,
  power 873 a frame, after_shot 6, step 512; one not charged, power 3276, after_shot 6, step 0.
  A third (w060) has step -1: up and down do nothing with it (w069: aiming at 51712 with the
  rope, a select of it and up in one frame: the select makes the character stand, as for any
  weapon that is not held up (03), and the up key then does nothing: standing, 51712; held 10
  more frames, still standing at 51712). None of them is fired in those runs and none reaches a
  limit there; their measured values change nothing in those runs.
- An unknown value stands as: aim range 0 .. 65536 (claims nothing), step 512, charged 0, power 0,
  after_shot -1, in_air 0. A run in which an unknown value would matter is dropped from the
  export. Should a program still meet `o<j>_after_shot` -1, it predicts as with 0 and reports
  the difference there; it does not refuse the case.
- Use from the attached rope (the fire event in state rope, 04, "Keys"): not inside any 1g run (48
  runs end the row before, `to_weapon`). What such a use does is not recorded yet; a later weapon
  spec will give it, for the weapons that can be used there. No key for now; if such runs are wanted, a key
  `o<j>_on_rope` (1: usable there). The fire events with an `other` weapon selected in rope_fall
  (w004, w014, w060 and one run no longer among the cases: 21 seen) shoot the rope again, as 04 says, whatever the weapon.
- Left out: a weapon kind where one press gives many shots, with the aim moving between them;
  it would need more keys, so its run is not among the cases.

## Whole turns with the turn flow (group 3a)

A run of this group starts in the frame in which one turn ends and stops on the row after the
next turn ends. In between: the damage display and the deaths of the first turn, the next
team's and character's choice, the start wait, the running turn, the retreat, the settling and
the end (09, parts 1 to 4). Every character and grave of the map is a body (rows and body columns
as in 2a and 2b); the land is the whole map. Not in this group: turns during which water rises
or something is dropped in, turns that use a weapon other than `launcher` or the rope (a skip
counts as neither and is allowed), and ends other than the two clocks, hurt, losing control,
drowning and skipping.

In this group a program predicts the turn flow itself.
- **What it gets:** the header (settings and start values below), the column header row, row 0
  whole, and of rows 1 to the end only the input columns (every other value is `?`).
- **What it gives back:** `loam flow <run.tsv>` prints the run in the same form as `loam free`:
  its predicted rows 1 to the end, every column in the file's order.
- **How long row 0 holds:** row 0 and the header are the only state given. From row 1 on the
  program carries every value itself from its own predictions, as in `loam free`; no later row
  gives a value back.
- **Missing start values:** if a rule needs a value that row 0 and the header do not give, ask
  for it (`QUESTIONS.md`) instead of guessing or fixing it in the code.
What the turn flow made in the groups before (the selects of the turn start, `in_turn_end`,
`in_pause`, the gravity in force) is predicted here, not given.

### Settings (header, constant)

- `turn_time`, `retreat_time`, `rope_retreat_time`, `start_wait`, `hurt_keeps_turn`: as 09
  part 6, in seconds or 0/1.
- `use_freezes_clock`: 1 when the turn clock stands while `weapon_in_use` is 1 (09 part 2); 1 in
  every run so far.
- `turn_end_hold` and the `o<j>_` keys: as before; the `o<j>_` list also holds every weapon a
  character's `c<k>_last_weapon` names.

### Start values (header, the state row 0 cannot show)

| key | meaning | unit |
|---|---|---|
| retreat_frames | the retreat length the run's own use gets (09 part 6); -1 when the run has no retreat | frames |
| last_team | the team whose turn ends in row 0 (the numbers of `c<k>_team`; 0: a team not in the run) | team |
| activity_count | the activity count (09 part 4) at the start of row 0's frame, that is after the frame before; below 0 during a hold (down to -100) | frames |
| largest_team_total | the largest team total so far in the game, health not yet taken off counted (09 part 4) | health |
| teams | the number of teams in the run | count |
| t<n>_side | teams with the same number play together | number |
| t<n>_last_char | the character `k` that played the team's last turn; -1 when it is not a body | k |
| c<k>_index | the character's place in its team, from 1 | 1.. |
| c<k>_last_weapon | the weapon the character held last: `none`, or the weapon's word (`launcher`, `rope`, a word of 10, or `other j` for a weapon 10 does not describe). The turn start's own select gives it back (09 part 2) | word |
| c<k>_has_last_weapon | 1: its team can still use that weapon at row 0 | 0/1 |
| c<k>_start_state | 1: the character is still in its starting state at row 0 (09 part 4: "has not had its first turn"; any change of state ended it) | 0/1 |
| c<k>_sick_dose | the health the character loses in each sickness step between turns (09 part 4); 0 not sick | health |
| t<n>_ammo_<w>, t<n>_delay_<w> | for each weapon w of the run, by its word (`launcher`, `rope`, the words of 10, `o<j>` for a weapon 10 does not describe): the team's ammunition (-1 unlimited) and the turns it must still wait before it can use w; teams of one side share them | count |
| weapon_order | the run's weapons in the order in which the game looks for a weapon to give (09 part 2, "The weapon at the turn start"), as words (`launcher`, `rope`, the words of 10, `o<j>`) separated by commas | words |
| <w>_raised | for each weapon w of the run but the launcher and the rope, by its word (`twin_gun_raised`, `o0_raised`, ...): 1: an idle character raises this weapon (goes to aiming by the idle count, 03); 0: it does not | 0/1 |
| gravity_full | the full gravity, to which halved gravity returns (09 part 2b) | fx |
| first_display_done | 1: the game has had a damage display with damage before row 0 (09 part 4, the message rule) | 0/1 |
| other_places | the places in the movement order (08) held at row 0 by things that are not bodies of the case, as place:word, separated by commas; the word says what kind of thing it is: `game` or `team` (kept by the game itself), `character`, `projectile`, `object` (a thing lying on the map), `effect` (smoke, clouds and the like). They count for the places of the others (02, resting skip) | list |
| g<k>_place | a grave's place in the movement order at row 0; -1 when it is not there yet | place |
| c<k>_damage_pending | lost health not yet taken off by a display: `c<k>_shown_health` minus `health` times 65536 in row 0 | health times 65536 |
| turn_message | 1: the turn that ended before row 0 brings the message of 09 part 4 (a weapon that ends the attack was used, nobody lost health) as the first step of the next turn; 0: it does not | 0/1 |

Teams are numbered from 1 in the game's own team order. Turns do not simply go round the teams
in that order: they go round the sides (teams with the same `t<n>_side`), and on each side to
that side's next team (recorded in the sample: from team 1, side 1, to team 3, side 2, past team
2, side 1); the rule is in 09 part 1. It needs one more start value per side:

| key | meaning | unit |
|---|---|---|
| sides | the number of sides | count |
| next_side | the side whose turn comes next (after side a comes a + 1, after the last side 1) | side |
| s<a>_last_team | for each side a: the team that side played last; 0 when none, or a team not in the run | team |
| t<n>_bar_place | the place of the team's health bar at row 0, 1 = top; 0 = no bar shown | 1.. |
| hurt_most_team | the team that took the largest single loss of the turn that ends in row 0 (09 part 4); 0 none | team |
| hurt_most_amount | that loss | health |
| self_hurt | 1 when `hurt_most_team` is the team that played the turn ending in row 0 | 0/1 |

Internal by nature (kept by the rules of 09, not shown by the game; they are given or compared
because the rules read them): `activity_count`, `activity`, `start_wait_clock`, `next_side`,
`s<a>_last_team`, `hurt_most_team`, `hurt_most_amount`, `self_hurt`, `largest_team_total`,
`first_display_done`, `other_places`, `g<k>_place`.
Every other key and column describes what anyone watching the game can see or tell.

### Columns

New compared columns (predicted from row 1 on):

| column | meaning | unit |
|---|---|---|
| phase | `between`, `start_wait`, `turn`, `retreat` or `settle_pause` (09 part 1) | word |
| turn_clock | the turn clock; down 20 a frame while it runs | ms |
| retreat_clock | the retreat clock; 0 outside the retreat | ms |
| start_wait_on | 1 while the start wait is on | 0/1 |
| start_wait_clock | `start_wait` times 1000, less 20 a frame since the start wait began; 0 when it is off. The game shows no such clock; it is counted from the start wait's frames | ms |
| char_on_turn | the character `k` with the turn; -1 between turns | k |
| activity | the activity count at the end of the frame (09 part 4) | frames |
| bar_order | the order of the teams' health bars, top first: sides separated by `,`, the teams of a side by `/` (team numbers as `t<n>_`). A result of 09 part 4 ("the bars of the teams' health"): row 0 is its start value, every later row is compared, never an input | word |
| c<k>_shown_health | the health the display shows, times 65536; from the display step on it counts toward `health` (09 part 4) | health times 65536 |

Compared here, given in the groups before: `gravity_now`, `c<k>_in_pause`, `c<k>_in_turn_end`, and
as always `has_turn`, `paused`, `weapons_on`, `weapon`. `c<k>_in_select` and `c<k>_in_select_late`
are not compared here (a select reaches every character of the team, and a character without the
turn changes nothing by it); the select is given by `in_select_team` and `in_select_weapon`, and
its result, the weapon of the character with the turn, is compared.

New input columns (given in every row):

| column | meaning | unit |
|---|---|---|
| wind | the wind of the row; a new value is drawn at each turn start, and given here | fixed |
| in_select_team | the team that makes a weapon select of its own in this row (from its keys); 0 none. The selects of the turn start are not inputs, and neither is the select that comes with picking another character with a key (that pick is not covered yet) | team |
| in_select_weapon | what that select picked: `none` or the weapon's word (`launcher`, `rope`, a word of 10, or `other j` for a weapon 10 does not describe); `-` with no select | word |
| in_skip, in_surrender | the character with the turn fires the skip or the surrender tool in this row | 0/1 |

### Reading

Every non-input column that "What is compared" (above) names is compared from row 1 on. The difference report gives the columns
`phase`, `turn_clock`, `retreat_clock`, `start_wait_clock` and `char_on_turn` apart, as "the turn
flow alone", so a program can tell a flow error from a motion error.

Open, not yet start values (a run that depends on one may be refused):
- whether a damage display gives the message (09 part 4, and with it the 100-frame hold): the
  rule reads more marks of the turn than the start values carry, so the cases give it as an
  input column `in_damage_message`: 1 in the row of a display that starts the 100-frame hold
  (`activity` -100 at the end of that row), 0 else. A program that predicts the message itself
  may ignore the column; the hold is then compared as usual;
- the marks for halved gravity and doubled damage (row 0's `gravity_now` shows halved gravity;
  no run starts under doubled damage);
- runs that reach the game's round time are left out, so none goes past the end of the round time;
- the wait 09 part 4 leaves unexplained (160 frames after a death, or after a display that
  follows one): a program cannot predict it yet.

## Weapon runs (milestone 4, groups 4a onward)

The columns of each weapon group are listed in 10 under "Columns the cases need". New header
keys, constant for the run:

| key | spec term | standard value | used in |
|---|---|---|---|
| beam_range | the beam's range from the character, abs(dx) + abs(dy) in px (0 = any) | | 10 (Block T) |
| thrust_fuel_start | the thruster's fuel setting (times 65536 at the start; 0 = never runs out) | 30 | 10 (Block M) |
| thrust_speed_cap | the thruster's speed cap per axis (fx; 0 = none) | 327680 | 10 (Block M) |
| glider_wind_share | % of the turn's wind on the glider | 100 | 10 (Block M) |
