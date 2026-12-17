# 09 The turn

How a turn runs, from the waiting before it to the choice of the next character. The other specs
describe the movement of the characters inside it. This one describes the flow around that
movement: when a character has the turn, when weapons are on, when the clock runs, when the turn
ends, and when damage and deaths are dealt with. The given columns of 05 (`has_turn`, `paused`,
`weapons_on`, `weapon`, `weapon_raised`, `weapon_in_use`, `in_select`, `in_select_late`,
`in_turn_end`, `in_idle_restart`) show this flow from the outside. Most of them stay given; this
spec says what they mean and in what order they change, so that a program can read them correctly.

Status: the phases (part 1) are given rules; the order in the frame, the clocks and the "still"
test are rules not yet checked against every recording; the recorded counts say where they were.

## 1. The phases

1. **Between turns.** Nothing has the turn. Once the world is still (part 4), the game deals
   with what the turn left: damage is taken off, the characters left at no health die one after
   the other (each dying character keeps the world from being still while it dies), then objects
   may be dropped in and, late in a game, the water may rise. Then the next team and its next character
   are picked: the teams take turns in their order, and inside a team the next living character
   after the one that played its last turn.
2. **Start wait.** The new turn is set up (turn clock set to the turn time of the settings, a new wind),
   but its clock does not run yet. The start wait ends at the first key of the team in play, or when its own
   time runs out. Looking around the map and opening the weapon list are not keys here.
3. **Running turn.** The turn clock counts down by 20 ms a frame (one frame = 20 ms). The team in play
   may walk, jump, use the rope, select weapons and use them.
4. **Use of a weapon.** Most weapons end the attack part of the turn: every weapon that does
   damage. Some do not: the rope and some other tools;
   after them the running turn simply goes on. A weapon with several shots lets the character
   move between the shots; only the last shot counts as the use.
5. **Retreat.** After a use, weapons go off and a short retreat time runs (the settings' retreat
   time). The character may walk and jump, and nothing else is used; a character that used a
   weapon from the rope stays on it, and can let go and shoot the rope again (06). The turn clock
   is stopped.
6. **End of the turn.** The turn ends when the retreat time is over, when the turn clock runs
   out, when the character with the turn is hurt (any loss of health, a hard fall included),
   when it drowns or dies, or when the team skips or gives up.
7. **Settling.** After the end, the game waits for the world to be still (part 4); then back to
   phase 1.

## 2. What each phase shows in the columns

| phase | has_turn | weapons_on | turn clock | allowed |
|---|---|---|---|---|
| between turns | 0 | 0 | stopped | nothing |
| start wait | 0 | 0 (see below) | stopped | a key ends it |
| running turn | 1 | 1 | runs | everything |
| a use in progress (`weapon_in_use` 1) | 1 | 1 | frozen (see below) | the use goes on |
| retreat | 1 | 0 | stopped | walk, jump, let go of / re-shoot the rope |
| after the end | 0 | 0 | stopped | nothing |

- **Turn start** (the end of the start wait): `has_turn` becomes 1, `weapons_on` becomes 1, the
  idle count is set to 0 and the uses of the turn are cleared. A character in standing_b
  becomes standing. Where in the frame this happens depends on what ended the start wait (part 3):
  - a key: the turn starts in the input part, just before that key's event, so the character's
    behaviour step of that frame already runs with the turn (the idle count then shows 1 on the
    row, 03 step 3);
  - the start wait's own time: the turn starts in the turn logic, after the characters' steps, so
    the row shows the idle count 0; in the same place the team's weapon of its last turn is
    selected again (one of the late selects of 03, "Late selects").
- **Selects.** A select acts only on the character that has the turn at the end of its frame (03).
  Between a use and the start of its retreat the game ignores selects; in the retreat weapons are
  off. (Whether a select in the retreat still changes `weapon` is not traced yet.)
- **The use and the retreat.** A use counts when the character's own part of it is over: for a
  weapon fired from the ground, when `weapon_in_use` goes back to 0 at the end of shot_done; for
  a use from the rope or a drop in the air, in the frame of the fire event. In that same frame the
  weapon is put away (`weapon` none, `weapon_raised` 0) and, if the weapon has a retreat, the
  retreat starts in the turn logic of the same frame: `weapons_on` becomes 0 and a character in
  aiming becomes standing. The retreat does not wait for the projectile. Recorded (the whole-turn
  runs): all 52 falls of `weapons_on` to 0 came in the row in which `weapon` became
  none (12 after a ground shot at the end of shot_done, 2 in firing, 7 on the rope, 27 in
  rope_fall, 4 others).
- **The clock stops** while a use is announced but not yet in retreat, during the retreat, while
  the turn is paused (`paused` 1), during the start wait and after the end.
- **The clock during a use.** A use in progress is what `weapon_in_use` shows: 1 from the row
  after the fire press (charging, firing, after_shot, shot_done; also the flight of a rope shot
  fired from the ground, rope_shot). While it is 1 the turn can never run out: a character that
  starts charging with one second left finishes the shot as it likes. How the clock itself
  behaves then is a game setting (`use_freezes_clock`, proposed header key): 1, the clock is
  frozen while `weapon_in_use` is 1 and runs again when it goes back to 0 without a retreat (the
  rope shot once it holds, a tool that does not end the turn); 0, the clock keeps counting but
  stops at 0 without ending the turn until `weapon_in_use` is 0. Which weapons freeze it is
  therefore not a list: every weapon whose use sets `weapon_in_use`. Recorded (turn-logic traces
  of 4 games, every frame with the turn): with 1 (3 games), the clock was frozen in all 1,335
  frames with a use in progress and ran in 50,193 of 59,238 other frames of running turns; with
  0 (1 game), it ran in 3,122 of 5,530 use frames. Between the shots of a several-shot weapon
  `weapon_in_use` follows the shots (not counted separately yet).
- **The retreat's end** is a pause, then a turn end, in two separate frames. In frame N the turn
  is paused (`in_pause`); what that does to a character on the rope, by `turn_end_hold`, is 04
  "Losing the turn on the rope" (with 0: falling, speeds kept, so it lands on the ground and does
  not slide, unlike a character that let go by hand). In a later frame, the first in which the
  team's characters are settled (checked every frame), the turn ends (`in_turn_end`, 04
  "Contacts end the turn's rope"); a falling character is not
  changed by it. Recorded (whole-turn runs, setting 0): 14 retreat ends on the rope; 13 became
  falling with `paused` 1 on the next row and `has_turn` still 1, 12 of them with the turn end on
  the next frame; 1 had already let go in that frame (rope_fall) and stayed so. The landing after
  it is not recorded yet (the runs stop at the turn end).
- **The turn's end** (`in_turn_end`): `has_turn` 0, `paused` 0, `weapons_on` 0; a character in a
  shot state or aiming becomes standing (04); a weapon still held is put away. On the rope: 04,
  "Contacts end the turn's rope", with `turn_end_hold`.
- **Hurt ends the turn at once**: the turn logic checks every frame whether the character with
  the turn has lost health this turn, or is dying; if so the turn ends in that frame, without a
  retreat (unless an option of the settings keeps the turn). Drowning ends it the same way.
- **The clock running out, hurt, dying** (only possible with no use in progress): the turn ends
  in that frame (`in_turn_end`) with no retreat and no pause before it, so 04 "Contacts end the turn's rope"
  applies as written: aiming becomes standing, and a character on the rope or another tool
  is handled by `turn_end_hold` as 04 says there (values 1 to 3 not recorded). Tumbling is not in the landing
  group: such a character slides on the ground. A walking, jumping, falling or rope_fall
  character keeps its state and motion; it only loses the turn. Recorded (the whole-turn
  runs, turn ends on rope or rope_fall with weapons still on, no pause before and no health lost,
  so the clock ran out): 34; setting 0: 1 from rope to tumbling, 7 from rope_fall to tumbling, 6
  rope_fall kept; setting 10: 6 rope kept, 3 rope_fall to tumbling, 11 rope_fall kept (the
  rope_fall to tumbling ones are not explained by the turn end; open). What follows the turn end
  is not recorded (the runs stop there).

## 2b. Effects that last a turn

Some tools change the world for the rest of the turn: halved gravity and doubled
damage. They are not undone at the turn's end. The turn logic applies them again in every frame
while a team has the turn (from that team's marks), and sets them back to normal at the first of:
- the first death after the turn (a character at no health starts dying, part 4);
- an object dropped in between turns;
- the next turn's first frame, when its team has no such mark.
So after the turn ends, the half gravity still pulls on everything until one of these. Recorded
(2b-settle runs): 17 runs with half gravity; in 16 it holds for the whole run; in 1 (b459,
question 84) the turn ends at row 230, everything moves with half gravity until it is still, a
character starts dying at row 495 and from then on gravity is full again (its grave falls with
15728). For a case this means the gravity can change inside a run: the case should give it per
row (05, proposed column `gravity_now`), or the header gravity until a given row.

## 3. The order within a frame

The order of the characters' parts is 00 "Frames" (all physics passes in body-list order, then
the input events, then the behaviour steps in the fixed character order, 08). The turn logic adds
two places to it:
1. At the frame's start, before the physics passes, the world's activity count (part 4) steps
   one toward 0.
2. In the input part: the end of the start wait by a key, with the turn start, comes just before
   that key's own event.
3. After every behaviour step (and the projectiles' steps, 06): the turn logic. The clocks (turn,
   retreat); the checks that end the turn (hurt, dying, drowned); the start of a retreat after a
   use; the retreat's end (the pause of part 2); if the world is still, the settling work of
   part 4; and last the start of the next turn's start wait, or the turn start when the start
   wait ran out (with its late select, 03 "Late selects").

## 4. "Still": the settling window

The world keeps one activity count, a number of frames.
- At the start of every frame it moves one step toward 0.
- Anything active sets it to at least 12 in its step: a character that is moving or in a shot
  state (charging, firing, after_shot and the like) or on a tool, a projectile or another moving object, a
  blast, a dying character, a shaking of the whole map. It is never lowered by being set.
- The world is still in a frame whose turn logic finds the count at 0. So after the last active
  frame F, the frames F+1 .. F+11 still count down (11, 10, .. 1) and frame F+12 is the first still
  frame, if nothing became active again. Only real activity counts: a key held or pressed does
  not, but the movement it causes does (a walking, jumping or roping character is moving), so the
  character with the turn can delay the settling as long as it keeps moving.

What the turn logic does in a still frame:
- **During the running turn: the damage pause.** If some character has taken damage this turn
  (a bystander: damage to the character with the turn ends the turn at once, part 2) and the
  character with the turn has no use in progress and is not on the rope or another tool, the turn is paused (`paused` 1): the turn clock stops and the team's input is
  ignored. In the following still frames the game deals with the damage (it is taken off the
  shown totals, characters at no health die, one at a time, each making the world active again
  until its death is over). When all of that is done and the world is still again, the pause is
  lifted (`paused` 0) and the same turn goes on with the same character, its clock where it
  stopped. It is not a turn end. A character charging (a use in progress) gets no pause then;
  the pause waits for a later still frame. Otherwise nothing happens in a still frame of the
  running turn.
  Recorded (the 2b-settle runs): 5 pauses inside a running turn that end inside their
  run, all 5 resumed with the same character (`has_turn` 1 and `weapons_on` 1 throughout; the
  pause rows seen: 7, 9, 22, 26, 37, each run starting inside its pause); 4 more still paused at
  the end of their run (124 to 216 rows, others still moving or dying meanwhile). Separately, 40
  turn ends show `paused` 1 on the row of the end only (the pause of the retreat's end or of the
  clock, part 2, in the same frame as the end); none of the 45 is a pause that ended the turn
  later.
- **During the retreat**: nothing; the retreat runs its time (pending damage waits for its end).
- **After the end** (and between turns): teams with no characters left go out, then the damage of the turn is taken
  off and the characters at no health start dying, one at a time, each one making the world
  active again until its death is over; then the next turn's sequence (objects dropped in, the
  water rising, the next team and character, the start wait).

Note for the columns: `health` drops at the hit itself (07, 08); what waits for the still frame is
the death of a character at 0 and the turn's own end work, not the health value.

## 5. The open questions as seen from here

| question | where it falls |
|---|---|
| 59 (rope below the water line) | not a turn matter: 02/04 water test (settled) |
| 81 (re-shoot after a use from the rope) | phase 5: the retreat allows letting go and re-shooting; the re-shot needs only the rope's own conditions (04), not weapons (settled in 06) |
| 82 (idle count at the turn start) | part 2 "Turn start": a key ends the start wait before the step (idle 1 on the row), the start wait's own time ends it after the step (idle 0); turn start sets the idle count to 0 |
| b020, b512, b217 (select while standing kept standing) | start wait: the selects before the turn start act on nobody (has_turn 0 at the frame's end); the select that ends the start wait comes after the turn start and acts (03) |
| b096, b378 (idle count at a late select) | the start wait ran out: turn start and the team's select both after the step, idle 0 |
| b118, b459 (aim key in after_shot / shot_done) | open, not a turn-flow matter; stays on the list |
| b277 (select while getting up) | open; stays on the list |

- **The start wait's length** is a game setting in seconds (`start_wait`, proposed header key,
  times 50 frames). Recorded (turn-logic traces): the longest start waits were exactly 250 frames
  in two games and 500 in another (the full setting, 5 s and 10 s); all the others ended earlier,
  by a key (101 start waits in 4 games).

Open: whether every key ends the start wait (a select does, b020); which weapons keep
`weapon_in_use` 1 between the shots of a several-shot weapon.
