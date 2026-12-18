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
   are picked: the turns go round the sides (teams that play together form one side), on each
   side to its next team, and inside a team the next living character after the one that played
   its last turn. In full: the sides are numbered in a fixed order; the side whose turn comes next is the one
   after the side that played last, and each side remembers the team it played last. The next turn goes to the first side, from the next one on and round,
   that has a team that can play; on that side, the first team after the one it played last, in
   the order of the team numbers and round (teams of other sides are passed over), that can
   play. A team can play when it has not left the game and has a character with health above 0.
   Example (the 3a sample): teams 1 and 2 on side 1, team 3 on side 2. Team 1 plays, then side 2
   (team 3), then side 1 again, whose last team was 1: team 2. So two teams on one side each play
   half as often as a team alone on its side. While some character has not had its first turn yet,
   only a team with such a character is taken. (This is the order of the turns; the order of the
   behaviour steps within a frame stays team by team, by number, 08.)
2. **Start wait.** (Changed 2026-12-17, question 115.) The turn starts at the beginning of the start
   wait: the character gets the turn, its weapon and a new wind, and the turn clock is set to the
   turn time of the settings (part 2, "Turn start"). Only the turn clock does not run yet. The
   start wait ends at the first key of the character with the turn (a select made by its team
   counts; the game's own select does not), or when its own time runs out; the key also does what
   it does. Looking around the map and opening the weapon list are not keys here.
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
| start wait | 1 | 1 | set, not running | the first key ends it and acts |
| running turn | 1 | 1 | runs | everything |
| a use in progress (`weapon_in_use` 1) | 1 | 1 | frozen (see below) | the use goes on |
| retreat | 1 | 0 | stopped | walk, jump, let go of / re-shoot the rope |
| after the end | 0 | 0 | stopped | nothing |

- **Turn start** (changed 2026-12-17, question 115; it is the beginning of the start wait, not its
  end): in the turn logic of the still frame in which the next team and character are picked
  (part 4), after the behaviour steps, all at once: the turn clock is set to the turn time and
  the retreat length to the settings' one; `has_turn` becomes 1 and `weapons_on` 1, the idle
  count is set to 0 and the uses of the turn are cleared; a character in waiting becomes
  standing; a new wind is drawn (not for a character in its starting state); the game's select
  (below); halved gravity and doubled damage go back to normal and the team's marks are cleared
  (part 2b); the start wait begins. Since this is after the behaviour steps, the row of that
  frame still shows `has_turn` 0 and the next row 1; the idle count counts from the next frame.
  Recorded (457 turn starts): all 457 at the start wait's beginning;
  at its end nothing of this happens (only the clock starts, below). The 13 whole-turn runs
  agree.
- **The start wait's end** (by a key or by its own time): only the turn clock starts. It counts
  down already in that frame, so the first row after it shows the turn time less 20 ms (question
  116), after a key as after the wait's own time: in 470 of 482 ends of a clock hold the first
  count was in the frame of the end (the other 12 are clock holds that are not start waits).
  The key ends the wait in the input part, before its own event; the wait's own time ends it
  before the turn logic of its frame.
- **The weapon at the turn start.** Every turn start selects a weapon for the character itself,
  in the same place (the turn logic, after the behaviour steps): the weapon this character chose
  last, if its team can still use it (ammunition left, no waiting turns: `t<n>_ammo_<w>`,
  `t<n>_delay_<w>`, 05); otherwise (none chosen yet, or used up) the first weapon in the game's
  weapon order (`weapon_order`, 05) that the team can use; if there is none, the hand stays
  empty (question 110; not checked on recordings). A character still in its starting state gets the placing tool instead, which is
  outside these specs. So it
  shows as a late select (`in_select_late`) on the row of that frame. This select is the game's,
  not the team's: it only takes the weapon. It never raises it (a standing character stays
  standing; aiming comes later by the idle count, 03 step 3) and it does not end the start wait.
  Only a select made by the team in play raises the weapon at once (03). Recorded: late in all 13
  whole-turn runs and in 4 settle runs (b096, b378, b424, b456); in 3 settle runs (b020, b217,
  b512) the row of the turn start shows a first select (`in_select`) and no late one, and the
  idle count is 1 on the next row: the team made a select of its own in that frame (with
  `has_turn` still 0 it acts on nobody, "Selects" below), and how the game's select shows
  there is not explained (changed 2026-12-17: these were read before as turn starts by a key). In all 7 the weapon is taken and the state is standing on the next row; in
  b217 the character goes to aiming at idle count 25.
- **Selects.** A select acts only on the character that has the turn at the end of its frame (03).
  Between a use and the start of its retreat the game ignores selects; in the retreat weapons are
  off. (Whether a select in the retreat still changes `weapon` is not recorded yet.)
- **The use and the retreat.** A use counts when the character's own part of it is over: for a
  weapon fired from the ground, when `weapon_in_use` goes back to 0 at the end of shot_done; for
  a use from the rope or a drop in the air, in the frame of the fire event. In that same frame the
  weapon is put away (`weapon` none, `weapon_raised` 0) and, if the weapon has a retreat, the
  retreat starts in the turn logic of the same frame: `weapons_on` becomes 0 and a character in
  aiming becomes standing. The retreat does not wait for the projectile. Recorded (the turn runs): 52 falls of `weapons_on` to 0, all in the row in which
  `weapon` became none. 13 are retreat starts (`has_turn` stays 1): 12 at the end of shot_done
  after a ground shot, 1 after a use in a jump. The other 39 are turn ends (`in_turn_end`, part
  2), none of them a use: 27 in rope_fall, 7 on the rope, 2 in firing, 3 others. No use in
  rope_fall is recorded, and there is none: the fire key in rope_fall only shoots the rope again
  (04, 06), whatever weapon is in hand.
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
  therefore not a list: every weapon whose use sets `weapon_in_use`. Recorded (every frame with the turn): with 1, the clock was frozen in all 1,335
  frames with a use in progress and ran in 50,193 of 59,238 other frames of running turns; with
  0, it ran in 3,122 of 5,530 use frames. Between the shots of a several-shot weapon
  `weapon_in_use` follows the shots (not counted separately yet).
- **The retreat's end** is a pause, then a turn end, in two separate frames. In frame N the turn
  is paused (`in_pause`); what that does to a character on the rope, by `turn_end_hold`, is 04
  "Losing the turn on the rope" (with 0: falling, speeds kept, so it lands on the ground and does
  not slide, unlike a character that let go by hand). In a later frame, checked every frame from frame N + 1 on, the turn ends
  (`in_turn_end`, 04 "Contacts end the turn's rope") as soon as no fired projectile is in flight
  anywhere in the world (a fired projectile counts from when it starts until it is gone); the characters' motion plays no part, so a
  falling, jumping, walking or landing character does not delay it. A falling character is not
  changed by the end. Recorded, two separate sets: (a) the settle and turn runs: all 55
  retreat ends come in frame N + 1 (16 of them falling, others jumping, crouch, landing,
  walking); (b) the whole-turn recordings (setting 0), retreat ends with the character on the
  rope: 14; 13 became falling with `paused` 1 on the next row and `has_turn` still 1, 1 had
  already let go in that frame (rope_fall) and stayed so; 13 of the 14 ended in frame N + 1. The
  fourteenth ended 750 frames after its pause (pause frame 8277, the use from the rope at 8027),
  the character standing still from frame 8311 on: the rule above allows that if a projectile of
  its use was still in flight, but what flew is not checked (not recorded as a body). So 68 of
  69 ends in frame N + 1, and none against the rule. Followed on until the world was still
  (setting 0): 28 of 32 retreat ends on the rope land (falling, then
  landing, then standing) without sliding.
- **The turn's end** (`in_turn_end`): `has_turn` 0, `paused` 0, `weapons_on` 0; a character in a
  shot state or aiming becomes standing (04); a weapon still held is put away. On the rope: 04,
  "Contacts end the turn's rope", with `turn_end_hold`.
- **Losing control ends the turn at once**: the turn logic checks every frame, after the
  behaviour steps, two things about the character with the turn: (a) it has lost health that
  the damage display has not shown yet; (b) its state at that moment is tumbling, blown,
  skimmed, dying or drowning. Either one ends the turn in that frame (`in_turn_end`), with no
  retreat and no pause. With `hurt_keeps_turn` 1 neither (a) nor (b) ends it: the turn goes on
  through tumbling, blown, dying and drowning, and ends only when the character is gone (dead
  after dying, or removed after drowning). The state is the one at the moment of the turn logic,
  after the behaviour step: a character that becomes tumbling in the movement and leaves
  tumbling in its own behaviour step of the same frame (for example to getting_up) keeps the
  turn. Not recorded: in all 29 frames with the turn in which `mid_state` became tumbling (the
  runs and whole-turn recordings) the state was still tumbling at the end, and the turn ended.
  So a character that starts tumbling
  in a frame, from a landing in rope_fall, a jump or a slide, loses the turn in that same frame
  with no health lost: this is how a fall that is too hard ends the turn. Sliding, landing and falling
  do not end it. Rule (a) does not follow from (b): health can go without such a state (fall
  damage while sliding, 02/08), so both are needed. Recorded (every row with `has_turn` 1
  whose next row is in one of those states, the runs and the whole-turn recordings): 13 + 28, the
  turn ended in that frame in all of them, none with health lost (from rope_fall 10 + 19, from
  a jump 1 + 5, from sliding 2 + 2; from the rope 1 + 2, which are other ends turning the
  character to tumbling, 04). None went on. These are 10 of the 26 ends not otherwise explained.
- **The clock running out, hurt, dying** (only possible with no use in progress): the turn ends
  in that frame (`in_turn_end`) with no retreat and no pause before it, so 04 "Contacts end the turn's rope"
  applies as written: aiming becomes standing, and a character on the rope or another tool
  is handled by `turn_end_hold` as 04 says there (values 1 to 3 not recorded). With 0 a moving
  character on the rope becomes tumbling, not falling: this end does not take it off like the
  retreat's end (falling, then it lands); tumbling is not in the landing group, so it slides on
  the ground. A walking, jumping, falling or rope_fall character keeps its state and motion; it
  only loses the turn. Recorded (the whole-turn runs, turn ends on rope or rope_fall with
  weapons still on, no pause before and no health lost): 34. 10 of them are not clock ends but
  the tumbling rule above (7 with setting 0, 3 with 10: the character touched land in rope_fall
  in that frame's movement, `mid_state` already tumbling). The other 24: setting 0, 1 on the
  rope (w089, frame 15899), tumbling on the next row while `mid_state` is still rope, so the end
  itself made it tumbling, and 5 rope_fall kept; setting 10, 6 rope kept, 12 rope_fall kept.
  Followed on: with setting 0, a clock end on the rope made the
  character tumbling at once in 6 of 6 (w089 is one such end), and an end by lost health on the
  rope made it tumbling or blown at once in 14 of 14; with setting 10 it stayed on the rope.

## 2b. Effects that last a turn

Some tools change the world for the rest of the turn: halved gravity and doubled
damage. They are not undone at the turn's end. The turn logic applies them again in every frame
while a team has the turn (from that team's marks), and sets them back to normal at the first of:
- the first death after the turn (a character at no health starts dying, part 4);
- an object dropped in between turns;
- the turn start of the next turn (the beginning of its start wait), when its team has no such
  mark.
The rule behind these (question 112): while a team has the turn, from its turn start (the
beginning of the start wait) to its end, the turn logic sets the gravity in every frame: half
when the team has the halved-gravity mark, else full; doubled damage likewise. Between turns
nobody sets it, so it stays as it was, except that it is set back to full (and damage to
normal) when a death starts between turns, and when an object is dropped in. The turn logic
comes after the physics passes, so the change shows in the movement of the next frame. In the
cases the header `gravity` is the gravity of row 0 (half in a run that starts under halved
gravity); the full value it returns to is the header key `gravity_full` (05).
Doubled damage also ends at the first step of the next turn's sequence (part 4, step 3), which
halved gravity does not. So after the turn ends, the half gravity still pulls on everything until one of these. Recorded
(the gravity in force was read in every row of every run): it changes inside 2
runs; in the 15 other settle runs with half gravity it holds for the whole run.
Rows are counted from the first row of the file as row 0 (the `frame` value in parentheses).
- b459 (question 84), the first moment, a death: the turn ends on row 230 (`in_turn_end`,
  frame 76892), everything moves with half gravity until it is still, and a character starts
  dying: `in_die` 1 on row 494 (frame 77156), its state dying from row 495. The first 495 rows
  (0 to 494) are at half, from row 495 (frame 77157) on full (its grave falls with 15728). The
  gravity changes on the row after `in_die`, the same row as the dying state: it is set back in
  the turn logic of the frame in which the death starts, after that frame's physics passes, so
  that frame still moves with half gravity and the next with full.
- b424, the third moment, the next turn's start (changed 2026-12-17: it is the beginning of the
  start wait): the turn starts in the frame of row 0 (frame 14316), so `has_turn` is 1 from row
  1. The first two rows (0 and 1) are at half, from row 2 (frame 14318) on full: the turn logic
  of row 1's frame, the first with the new team in play, sets it, after that frame's movement.
  In the whole-turn run f001 the same: turn start on row 336, full gravity from row 338.
- The second moment (an object dropped in) is not recorded inside a run.
For a case this means the gravity can change inside a run: the case gives it per row (05,
column `gravity_now`).

## 3. The order within a frame

The order of the characters' parts is 00 "Frames" (all physics passes in the movement order, then
the input events, then the behaviour steps in the fixed character order, 08). The turn logic adds
two places to it:
1. At the frame's start, before the physics passes, the world's activity count (part 4) steps
   one toward 0.
2. In the input part: the end of the start wait by a key comes just before that key's own event
   (changed 2026-12-17: the turn start is not here).
3. After every behaviour step (and the projectiles' steps, 06): the turn logic. The clocks (turn,
   retreat); the checks that end the turn (hurt, dying, drowned); the start of a retreat after a
   use; the retreat's end (the pause of part 2); if the world is still, the settling work of
   part 4; and last the turn start with the start of its start wait (with the game's late select,
   03 "Late selects"). The start wait's end by its own time comes before all of this, so that
   frame's clock already counts.

## 4. "Still": the settling window

The world keeps one activity count, a number of frames.
- At the start of every frame it moves one step toward 0.
- Anything active sets it to 12 in its step: a character that is moving or in a shot
  state (charging, firing, after_shot and the like) or on a tool, a projectile or another moving object, a
  blast, a dying character, a shaking of the whole map, a health total still counting down on
  the display. Setting it puts it at 12 even when it was higher.
- Two steps of the turn logic set longer values. The turn's end sets it to 100 (36 while some
  character is in waiting, 12 while some character has not had its first turn yet; if both,
  12). "Has not had its first turn" is the character's starting state, which it keeps until its
  first turn starts or it starts dying or drowning (any change of state ends it, question 109:
  a character pushed, thrown or hurt before its first turn, which therefore changed state, no
  longer counts although it has had no turn; the same holds for the choice of the next team,
  part 1); a character in that state counts whatever its health,
  while its team is still in the game; anything
  still active afterwards cuts that to 12 again. The damage display (below) sets a hold that
  nothing shortens: exactly 100 frames (it counts up from -100 to 0, and an active thing only
  sets 12 once the hold has come up to -12).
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

**One step per still frame, and how long each holds.** Each still frame does the first thing
on this list that is still to do, and then waits for the next still frame. The lengths are as recorded (frames counted from the frame of the step before):
1. The damage display, if any character took damage since the last one: all of it is taken
   off at once (each character's lost health is cleared in that frame). **How the shown health
   moves** (question 130): the display sets each character's goal to `health` times 65536. Then,
   in each frame in which `shown_health` differs from the goal, the character's step sets it to
   (goal times 6553, divided by 65536 and rounded down) plus (`shown_health` times 58982, divided
   by 65536 and rounded down); if the result is less than 65536 away from the goal, it becomes
   the goal. So it moves by about a tenth of what is left each frame and ends with a jump of
   less than one point. Recorded: f002 c4 from 4915200 (75 points) to `health` 50: 4751300, 4603791, 4471033 ..
   3345756 on rows 120 to 149, then 3276800 on row 150 (31 steps; the first on the second row
   after the display's frame). The same steps hold for a gain: when a character's `health` is
   above the whole points of `shown_health` outside a display (a heal), the goal becomes
   `health` times 65536 at once and it moves up the same way. With it the game shows a
   message about the damage, and that message starts the 100-frame hold above; without a message there is
   no hold and the step only waits for the world to be still. A message comes with nearly every
   display: always when the team in play hurt itself and still has health, at a first display with
   damage (a mark the game keeps; when it is cleared is not recorded), after a drowning, and after other damage while the team hurt most still
   has health. None: the damage of the display was taken by a team that now has no health left
   (and none of the others holds), or there was no damage this turn at all.
   ("The team hurt most": of all losses of health this turn, the team that took the largest
   single one; on a tie, the first to take it, in the order the losses are dealt with in the
   frame (08). So several characters hurt in one frame do not make the last one count. A loss
   counts the health really taken off, not the hit's value: 50 points of damage to a character
   with 10 left count as 10. A drowning counts as the loss of all the health that was left. Not
   recorded.) Recorded: 3 of 80
   displays before a death had no hold (85 frames). The bar of each team's health
   then moves toward its new total by 1/100 of the largest team total a frame, and while a bar
   moves the world is active (12); the largest team total is the largest a team has had at any
   time in the game, counting health not yet taken off by a display (so normally the start
   totals; it only grows); within the hold that only matters if a bar still moves in
   its last 12 frames (a loss of about 88 % of the largest total). Then, one per still frame:
   if the bars of the teams' health are out of order, two neighbours swap places, which takes
   17 frames (3932 of 65536 a frame), and the next still frame looks again. The order
   (`bar_order`) changes when the swap is over, in the 17th frame (the frame its progress passes
   65535), not in the first; `activity` stays 0 meanwhile, and the next step waits for the end
   of the swap (question 144; recorded: f008
   rows 259 to 276 and the other runs listed with the question). The bars stand in
   groups, one group per side (teams that play together), the teams of a side next to each
   other. Each team counts its total health plus 1 (0 when it has no health left or is out of
   the game); each side counts the sum of its teams' counts. A neighbour pair is out of order
   when the first counts strictly less than the second (a tie stays). The step of a still frame
   is the first of these that applies: inside the first side (in the shown order) whose teams
   are out of order, its first pair out of order swaps; else, if the sides are out of order, the
   first pair of sides out of order swaps as a whole group, in one swap of 17 frames whatever
   the number of teams in each. At row 0 the bars are in this order in every recorded whole
   turn (the side with the larger count first, its teams by count). Recorded (295
   displays followed by no death): 100 frames to the next step in 194, 117 in 32 and
   134 in 1 (one or two swaps), 160 in 50, 177 in 11, 194 to 237 in 7 (160 is not explained).
2. The deaths, one per still frame: the character at no health that is furthest left is chosen
   in a still frame and starts dying in its own behaviour step of the next frame. Recorded (77
   deaths after a display): 101 frames after the display in 58, 118 in 15 and 135 in 1 (after
   one or two swaps), 85 in 3 (no message, so no hold). Dying takes 86 frames to its removal, in all
   90; the dying character keeps the world active, so the next step waits for the removal plus
   the settling. After the last death the next step came 160 frames after the removal in 43 of
   57 (64 to 281 in the others, with other things moving). The 60 frames beyond the 100 are the
   line of text the death puts on the screen: see "The lines of text" below. A drowning character
   is not on this list: it dies in the water at once and is removed when it has sunk (63 to 163
   frames); its damage display followed the removal by 31 frames in 7 of 13.
   **The lines of text.** Each death and each drowning puts one line of text in a queue (up to
   20). The game shows them one at a time, one step a frame: 1 frame to start a line; fading in
   by 19660 of 65536 a frame (4 frames); shown while a counter, 0 at first and +20 a frame, is at
   most the show time; fading out by 19660 a frame (4 frames); then the line leaves the queue. The
   show time is 1000 while the queue holds only this line, 875 while it holds two and 750 while
   it holds three or more, counted again in every frame. So a single line takes 60 frames
   (1 + 4 + 51 + 4), and two lines back to back about 120. After the deaths (none dying any
   more), the next step waits until the queue is empty: it comes before the bars' drop of a
   team left with no health and before the next turn's sequence. (The moment a death or a
   drowning puts its line in is not checked on recordings; at the removal fits the recorded 160.
   Some lines show three times longer; none is expected in these runs.)
   Open (question 129): why f023 and f028 have no wait for the line where f012 has one, and
   the 60 frames more in f051 (a drowning that left a team with nobody).
3. In a running turn (the damage pause): the pause is lifted (`paused` 0) and the turn goes on.
   Otherwise, between turns, the next turn's sequence, one step per still frame: the message
   about a turn with no damage, when it comes (100-frame hold; see question 128 below); then the sickness step (below); then rising water and
   objects dropped in (an object dropped in keeps the world active until it is still: the drop
   fell for 32 to 59 frames, then 1 to 28 more frames, 27 cases); then the turn start (part 2)
   with the start wait, in the frame after the sickness step when nothing else comes (301 of
   437; the 85 or 105 frames that 09 called unexplained before are the sickness step's display,
   changed 2026-12-17). Doubled damage ends at the first step of this sequence.
4. The next team and character are picked and the start wait begins (part 1).
So the turn logic does one thing per still frame; what it must add is the
hold of each step: 100 frames after the damage display when a message comes with it, 17 frames for
each swap of the teams' health bars (a whole side's swap counts once), and each death's own 86 frames.

**The time from the end to the next start wait, as one sequence** (question 117; recorded over
437 turn ends with a next turn; frames from the turn's end E):
- The end's own hold: 100 frames (36 or 12 as above). The first still frame is E + 100 when
  nothing else moves.
- The damage display waits for the teams' health panel to be in view. The panel is in view at
  the turn start; 50 frames after the first key of the turn it slides out, and it slides back in
  over 20 frames when a still step needs it (by 3276 of 65536 a frame, the last part at once:
  the 20th frame). It stays in view after that, so only the first step waits. Recorded: the
  display at E + 120 in 102 ends, at E + 100 (panel still in view) in 29, later in the others
  (something still moving).
- After a display with a message: 100 frames (the hold), then the next step. Recorded: 195 at
  exactly 100, 32 at 117 and 1 at 134 (one or two swaps of the bars), 50 at 160 and 11 at 177
  (a death or drowning came before; the 60 frames more are not explained).
- With no damage and no message: the next step at the first still frame (E + 100 in 42). A
  turn with no damage can still bring a message in the next turn's sequence, with the same
  100-frame hold (question 128): when the team in play used a weapon that ends the attack (10,
  "Which weapons end the attack") and nobody lost health in the whole turn, the first step of
  the next turn's sequence is that message: `activity` becomes 100 and counts down as after a
  display. It makes one draw of the main generator in that frame. A turn with no such use (only
  tools, a pass) brings none. Other events that bring such a message without damage exist but
  are rare: open. The runs of 3a-flow start after the end of the turn before, so they do not
  show what that turn did: f009, f021, f022, f024, f033 and f041 have the message, f010, f031,
  f038, f040 and f042 do not. Their cases need it as a start value (header key
  `turn_message`, 05: 1 when the message comes). Why f009's comes
  60 frames after the first still frame: open.
- Each death: chosen in a still frame, removed 86 frames later; the next step 160 frames after
  the removal in 43 of 57 (not explained: something stays active for about 148 frames after a
  death; the death's blast and smoke are candidates, not checked).
- The sickness step (question 118): every sick character loses its sickness dose, but never
  below 1 health (so sickness never kills). It is damage like any other: a display of its own
  follows, without a message, and the turn start comes 85 frames later (105 when the panel has
  to slide in first) instead of 1. Recorded: 69 losses in that step, 67 of 5 points and 2 down
  to 1; none outside it. What makes a character sick (a weapon or object outside these specs)
  and its dose are start values of a run (05).
- The turn start then comes in the next frame (301 of 437), or after an object dropped in
  (61 to 138 frames).

Note for the columns: `health` drops at the hit itself (07, 08); what waits for the still frame is
the death of a character at 0 and the turn's own end work, not the health value.

## 5. The open questions as seen from here

| question | where it falls |
|---|---|
| 59 (rope below the water line) | not a turn matter: 02/04 water test (settled) |
| 81 (re-shoot after a use from the rope) | phase 5: the retreat allows letting go and re-shooting; the re-shot needs only the rope's own conditions (04), not weapons (settled in 06) |
| 82 (idle count at the turn start) | part 2 "Turn start": the turn starts in the turn logic, so the idle count is 0 on that row and counts from the next (changed 2026-12-17) |
| b020, b512, b217 (select while standing kept standing) | the game's select at the turn start (part 2): it takes the weapon but does not raise it; in these three it shows as a first select, not explained |
| b096, b378 (idle count at a late select) | the turn start and the game's select both in the turn logic, after the step: idle 0 |
| b118, b459 (aim key in after_shot / shot_done) | not a turn-flow matter: the aim keys move the aim while `weapon_in_use` is 1 (06, "Aiming"; 05 `o<j>_aim_in_use`) |
| b277 (select while getting up) | not a turn-flow matter: 05 `o<j>_select_clamp` (proposed; its file follows) |

- **The start wait's length** is a game setting in seconds (`start_wait`, proposed header key,
  times 50 frames). Recorded: the longest start waits were exactly 250 frames
  in some games and 500 in another (the full setting, 5 s and 10 s); all the others ended earlier,
  by a key (101 start waits).

Open: whether every key ends the start wait (a select does, b020); which weapons keep
`weapon_in_use` 1 between the shots of a several-shot weapon.

## 6. Settings, effects and the end of the game

**Header keys** (proposed; the cases do not carry them yet, names may change):
- `turn_time`: the turn clock at the turn start, in seconds (recorded 10, 15, 45).
- `retreat_time`: the retreat's length, in seconds (retreats recorded: 3, 5 and 10 s).
- `rope_retreat_time`: the retreat after a use from the rope or another tool, in seconds. A
  separate setting from `retreat_time`; the two may differ either way.
- `hurt_keeps_turn`: 1 if the settings keep the turn when the character with the turn is hurt
  (part 2, "Losing control ends the turn at once"); 0 otherwise (every recorded game).
The retreat is not the same for every weapon. Each weapon has its own entry: no retreat at all,
or a length of its own. From the ground the retreat is the longer of the weapon's own length and
`retreat_time`; a weapon without a retreat gets none. From the rope or another tool it is then
made at least `rope_retreat_time`: the longer of the two applies (so `rope_retreat_time` is a
least value, not a replacement; with it below `retreat_time` a use from the rope still gets
`retreat_time`, and a weapon without a retreat used there gets `rope_retreat_time`). Recorded:
in every game the longer retreats are at or above the ground one (3 and 5 s, 5 and 10 s, 3 and
10 s; in others only the ground length), so which of "least value" or "replacement" holds is not told apart by a recording: the
least value above is not recorded.
**A weapon without a retreat** ends the turn the same way as a retreat of one frame: frame U
of the use starts it (`weapons_on` 0, part 2); in frame U + 1 its time is over and the turn is
paused (`in_pause`, with what that does on the rope: 04 "Losing the turn on the rope"); the turn
ends in frame U + 2 or, with a fired projectile still flying, later (part 2, "The retreat's
end"). Recorded: 32 such ends, the pause at U + 1 in all 32, the end at U + 2 in 30,
878 and 1,114 frames later in 2. Recorded (120 retreats): 18 of one frame (weapons without a retreat); in
some games two different lengths (5 and 10 s; 3 and 5 s). A case with a retreat should therefore
give its length (proposed header key `retreat_frames`, the length for the run's own use), not
only the setting.

**Doubled damage**: a factor m (1, or 2 while it holds). What is multiplied is the
damage D in three places, not the push strength and not the hole's radius:
- the hole: 07's formula is applied to m * D (D = 50 gives the hole of D = 100: i = 15,
  q = 94, r = 100, not 2 * 49);
- the reach: R = (m * D + 2) * 2 px (D = 50: 204 px instead of 104);
- the health: H is 07's value with the undoubled D but this larger R, H = D * (R - d) / R at
  distance d; the character then loses m * H (every other loss too: hits, fall damage);
- the push: 07's push from that undoubled H and the strength S, so it is not doubled, but it
  is larger than without doubling at the same distance because R is (and it reaches further).
Other effects measured from the damage grow the same way. Recorded: no blast known to be under doubled damage
(none found; not searched in every game), so this is not recorded. It is
set again every frame of the turn of the team that used it and ends as part 2b says.

**The game's end** is checked in every still frame, during a running turn too: the game is over
when fewer than two sides (teams that play together count as one side) still have a character
with health above 0, or when the game is ended by other means (a surrender, for example).
A running turn then ends at once (as a turn end with no retreat), the damage display and the
deaths still run, and no next turn starts. A draw (no side left) is possible.

**What the turn needs from the other events** (the rest is outside the turn):
- objects dropped in: only between turns, in the drop check of part 4 step 3; a dropped object
  keeps the world active while it falls, and it ends halved gravity (part 2b);
- rising water: only between turns, before the drop check; while the water rises the world is
  active. A run that spans it needs the water line per row (no such case yet);
- the wind: a new wind is drawn at each turn start for the start wait (part 1, phase 2), not
  when the character has not had its first turn yet; it is constant through the turn. A run
  that spans a turn start needs it per row or per turn;
- a team's mark (part 2b) is cleared when that team's next turn begins; its effect only acts
  while that team has the turn, and until the resets of part 2b.

**A select in the frame in which the turn ends**: it acts as any select of the character with
the turn (the turn is still on during the behaviour steps; the end comes in the turn logic after
them): the weapon is taken, a standing character with a weapon held up goes to aiming, the idle
count goes back. Then the turn's end in that frame puts the weapon away (`weapon` none) and
aiming becomes standing, as at any end (04, "Contacts end the turn's rope"). Not recorded (03:
no select with `has_turn` 1 then 0).

**Giving up** (questions 95, 100): skipping and surrendering are uses of tools, but not like a
weapon without a retreat: the turn ends in the frame after the fire press (the frame in which
`weapon_in_use` would first show 1 ends it), with no retreat and no pause, like a hurt end; so on
the rope 04 "Contacts end the turn's rope" applies, and `rope_retreat_time` plays no part.
Recorded: 7 skips, 1 surrender and 2 uses of one more tool that ends the
turn the same way; all 10 end in the frame after the fire press, none with a pause. Skipping
does nothing else. Surrendering, or leaving the game, takes the team out of the game: it no
longer counts as a side for the game's end, and its characters get no more turns. A team that
leaves ends the turn in that frame the same way (4 recorded); the case gives the end
(`in_turn_end`), so nothing more is needed for the rows. The game ends only when fewer than two sides are left, so
with two other sides still in, it goes on. What happens to the characters of a team that is out
is not covered (not recorded).

**Objects dropped in and rising water** (question 97): the turn flow needs only when they come
(part 4, step 3, and part 6 above) and that each keeps the world active until it has settled; a
run that spans one needs the object as a body, or the water line per row. What they are, where
and how they fall and how far the water rises is left to a spec of its own.
