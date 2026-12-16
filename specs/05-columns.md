# 05 Case columns and spec terms

Each case row holds the state at the start of a frame and that frame's inputs (00, "Frames").
This table names every column, the term the specs use for it, and whether the next frame depends
on it. "fx" means a 16.16 number (65536 = 1 pixel or 1.0); angles are in 1/65536 of a turn.

Columns marked "carried" are part of the state: a program must keep them from frame to frame.
Columns marked "given" are facts the case supplies on every row; they change only where a spec
rule says so, otherwise they are read from the next row. 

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
| top_border | top-border option (the byte the rule reads; 0 = off) | 0 | 01 |
| roof_a, roof_b | the two conditions the top border also needs (cave map, border option) | 0 or 1, 0 | 01 |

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
| list_index | list position, counted from 1, as it is at the start of the row's frame (see below) | integer | given | 02, 08 |
| max_contact_vx, max_contact_vy | max_ax, max_ay | fx | carried | 02, 03 |
| hard_landing | hard-landing mark | 0/1 | carried | 02 |
| fall_hurt_gate | fall-hurt value | integer | carried | 02, 03, 04 |
| idle_count | idle count | integer | carried | 03 |
| input_lock | input lock | integer | given | 03 |
| walk_phase | walk phase | fx | carried | 03 |
| walk_anchor_x | walk anchor | fx | carried | 03 |
| walk_cycle | remembered cycle | integer | carried | 03 |
| walk_dir_last | previous walk direction | integer | carried | 03 |
| jump_kind | jump kind: 1 forward, -1 back, 0 hop | integer | carried | 03 |
| backflip | backflip mark | 0/1 | carried | 03 |
| clock_kind | kind of clock running: `crouch`, `land_short`, `land_long`, `land_after_fire`, `land_chute`, `getup`, `getup_long`, `getup_hard`, `walk`, `jump_after_fire` (the jump pose after a weapon was fired in the air; its landing is `land_after_fire`), else `other` | word | carried | 03 |
| clock | the clock of that kind (0 when the kind is `other`) | fx | carried | 03 |
| shot_flying | a rope shot is flying (walk steps wait) | 0/1 | given | 03, 04 |
| has_turn, paused, weapon, weapons_on | facts per frame: has the turn, turn paused, selected weapon (none / rope / other), weapons enabled | | given | 03, 04 |
| weapon_raised | 1 if the selected weapon is one an idle character raises (goes to aiming after the idle count); 0 if not, or no weapon | 0/1 | given | 03 |
| weapon_in_use | a weapon use is in progress (the idle count does not rise) | 0/1 | given | 03, 04 |
| mid_x, mid_y, mid_vx, mid_vy, mid_state | the state right after the physics pass (02), before the inputs; `mid_state` uses the same words as `state` | | compared, not carried | |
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
walk_phase walk_anchor_x walk_cycle walk_dir_last jump_kind backflip clock_kind clock shot_flying
has_turn paused weapon weapon_raised weapon_in_use weapons_on mid_x mid_y mid_vx mid_vy mid_state in_left in_right in_up
in_down in_face_left in_face_right in_jump in_backjump in_fire in_no_turn`.
Header keys, in order: `land land_left land_top land_width land_height gravity stop_threshold
speed_cap rope_speed_cap water_line kill_line map_left map_right fall_damage land_needs_support
head_contact_rule fast_flight_rule walk_delay top_border roof_a roof_b`.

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

## Shot runs (milestone 2, group 2a: one bazooka shot and its blast)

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

`charging`, `firing`, `after_shot` (06), and `idle_d` (a second state after the shot, 08). The words
of 03 keep their meaning; `blown` and `tumbling` are what a blast sets (07). `blown_b` is what a
water skim sets (02, "Water"; 03 gives its rules: those of blown).

### When `list_index` is taken

`list_index` is the body's place at the start of the row's frame, before that frame's physics
passes. Places left empty by bodies removed in the previous frame are closed up by then.

Within the frame, the program works out the place itself:
- A body moved to the end of the list before its physics pass (08, "Moving to the end") has the
  number of places at that moment, empty ones included, plus 1. That is the place its resting
  skip (02) uses.
- A body removed in this frame leaves its place empty until the frame ends, so the places of the
  others do not change before the next frame.

### Order and names

One row per frame: first `frame`, then the projectile columns, then one group of columns per
character, each name with the prefix `c0_`, `c1_`, ... (`c0_x`, `c1_x`). A number belongs to one
character for the whole run. The numbers follow the order in which characters take their behaviour
steps (06), which never changes; the body list order does change, and `c<k>_list_index` gives it. Only the shooter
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
| present | the character is still in the body list (0 after drowning or its death blast) | 0/1 | carried | 08 |

`weapon` gains the word `bazooka`. `state` gains `dying` (08); a character that is removed (death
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

The cases do not carry it: no outcome of a bazooka run depends on a draw (06, 07, "Random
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
| `to_weapon` | the row before a weapon other than the rope is used from the rope |
| `to_throw` | the row before the character is thrown by something the run does not hold |
| `to_contact` | the row before the character first meets another character (the others are not in the run) |

### Given event columns

| column | meaning | unit | carried / given | file |
|---|---|---|---|---|
| in_select | weapon selects in this frame (as above; 03, "Input events"). For now it also counts the late selects of 03, "Late selects"; the next export moves those to a column of their own | integer | input | 03 |
| in_heal | health gained in this frame from outside the movement (0 else); `health` on row N + 1 = `health` on row N + `in_heal` | whole points | input | 08 |

### Coming with the next export (given input columns)

| column | meaning | unit | file |
|---|---|---|---|
| in_select_late | late weapon selects in this frame (03, "Late selects"); `in_select` then counts only the selects that come first | integer | 03 |
| in_idle_restart | 1 in a frame whose idle count is set back to 0 at its start (03, step 3, "Idle restart") | 0/1 | 03 |
| other_kind | the j of the selected `other` weapon (below), -1 for none | integer | 05 |

Two selects of one character in one frame (both columns 1, or either one 2) are not recorded: 0 in the 8,390 selects of the 38 games of the 1g turns. No further column is needed; a case that shows it may be refused.

### How an `other` weapon is aimed and used (header keys, coming with the next export)

So that the weapons that are not the rope or the bazooka can stay `other` in the cases, a run
carries one set of keys for each `other` weapon used in it, `o<j>_...` (j = 0, 1, ... in the order
they are first selected), and the given column `other_kind` (the j of the selected `other` weapon,
-1 for none). Settled against the 14 runs that wait on them (question 73); final list:

| key | meaning |
|---|---|
| o<j>_aim_low, o<j>_aim_high | the aim's range while aiming. As for the rope (04, "Aiming on the ground"): entering aiming (a key, the idle time, or a select that puts the character in aiming) keeps the aim within the range and rounds it down to a multiple of 512, before the key's step; up and down then step by 512 and the aim is kept within the range. A weapon whose aim does not move has low = high |
| o<j>_charged | 1: the fire key charges as for the bazooka (06), the power growing by `o<j>_power` a frame; 0: it fires on the press, and the power becomes `o<j>_power` |
| o<j>_power | see `o<j>_charged` |
| o<j>_after_shot | the rows of after_shot after the shot; then shot_done for one row, then standing |
| o<j>_in_air | 1: usable in a jump (08, "The jump and landing after a weapon used in the air") |

Values seen in the recordings (unknown where no run reaches them, and no waiting run depends on
those):
- kind A (t004, t051, t096): range 32768 .. 55296, not charged, power 0, after_shot 26. Measured:
  50 steps, 8 frames held at each limit, a select in aiming at 57344 brought to 55296, three shots
  firing 1, after_shot 26, shot_done 1.
- kind B (t005, t076): range 40960 .. 40960 (30 frames with up held stay at 40960; entering
  aiming from 32768 and 38400 gives 40960). Never fired.
- kind C (t013, t014): charged, power 873 a frame (873 .. 5238 in t013), after_shot 6; range not
  reached (10 up steps).
- kind D (t016, t030): not charged, power 3276, after_shot 6, in_air 1.
- kind E (t081, t082): not charged, power 0. Its after_shot is not seen: the turn ends in the frame
  of the press, and the end of a turn makes a character in a shot state stand (04, "When the turn
  ends"). So `o<j>_after_shot` of 0 is not what those rows show.
- other kinds in t039, t060, t076 are only selected, held up, or stepped by 512 a few times
  (t039 59904 -> 60416, t060 43008 -> 43520), never fired and never at a limit: the full range
  serves for them.
- An unknown value stands as: aim range 0 .. 65536 (claims nothing), charged 0, power 0,
  after_shot -1, in_air 0. A run in which an unknown value would matter is dropped from the
  export. Should a program still meet `o<j>_after_shot` -1, it predicts as with 0 and reports
  the difference there; it does not refuse the case.
- Use from the attached rope (the fire event in state rope, 04, "Keys"): not inside any 1g run (48
  runs end the row before, `to_weapon`). What such a use does is not recorded yet; a later weapon
  spec will give it, for the weapons that can be used there. No key for now; if such runs are wanted, a key
  `o<j>_on_rope` (1: usable there). The fire events with an `other` weapon selected in rope_fall
  (t004, t014, t060, t099: 21 seen) shoot the rope again, as 04 says, whatever the weapon.
- Left out: the kind of t099. One press gives it many shots, with the aim moving between them;
  it would need more keys. Drop t099.

### Case words

From this group on, four words of the cases are new; they mean exactly what the old ones mean in
the specs:

| new word | old word | kind |
|---|---|---|
| `shot_done` | `idle_d` | state |
| `standing_alt` | `standing_b` | state |
| `land_gentle` | `land_chute` | clock kind |
| `double_back_jump` | `backflip` | column |

The groups exported before (1a to 1e, 2a) still use the old words. A reader must accept both
until those groups are exported again.
