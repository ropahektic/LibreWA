# 03 Standing, walking, jumping (milestone 1b)

This file is the behaviour step (00, "Frames", part 3) and the input events (part 2) of a
character that is not on the rope, plus what each state change does. Flight itself is 02.

## States

| state | what it is |
|---|---|
| standing | still on the ground, ready |
| waiting | standing while waiting for the next turn, set by some game events and ended at the turn start (09); behaves as standing, except that leaving it for standing does not reset anything (below) |
| aiming | standing with a weapon raised (entered by itself after a short idle time when a weapon is selected, or by the up / down keys) |
| walking | moving along the ground by key |
| stop_pause | the one frame after a walk step found no ground: standing still, about to fall |
| crouch | the wind-up before a jump |
| jumping | in the air after a jump |
| landing | the recovery after a jump or fall lands |
| falling | in the air without control (walked off, or the ground went away) |
| sliding | slow tumbling flight after a hard contact (02) |
| tumbling | tumbling flight at high speed |
| getting_up | getting up after a slide stops or after a steep hard landing |
| rope_shot | standing still while a rope shot fired from the ground flies (04) |
| rope | hanging on the rope (04) |
| rope_fall | let go of the rope (04) |
| blown | thrown by a blast; flies like tumbling (02) and stands when it stops |
| skimmed | thrown off the water by a skim (02, "Water"); every rule of blown holds for it: the tumbling group in contacts (its first contact on any face but top makes it sliding or tumbling, 02), the flying group (08), and the blown rules of steps 8 and 9 below |
| drowning | in the water, sinking to the kill line (08, "Drowning") |

These words are the values of the case column `state` (05). Any other value in a case means the
run is outside milestone 1 from that row on.

"Idle" means: standing, waiting, aiming, walking or stop_pause.

## What a state change does

Every state change that enters a state applies these effects, in addition to anything the rule
that caused it says:
- **Entering standing** (or waiting, or stop_pause) from anything other than
  waiting: the largest contact speeds (the side peak and the vertical peak), the hard-landing mark and the fall-hurt
  value are reset to 0.
- **Entering tumbling** (and entering rope_fall): the angle becomes 0.
- **Entering crouch**: if left or right (exactly one of them) is already held this frame, the
  facing becomes that direction (a press of the "no turn" event this frame prevents this). The
  crouch clock starts at 0.
- **Entering landing, getting_up**: their clocks start at 0 and the length is chosen (below).
- **Entering any state other than the rope's**: if a rope is attached it is let go (04) and the
  fall-hurt value takes the settings' fall-damage value.

## Facts given per frame

Besides the character's own state, these rules read facts that the case gives on every row:
whether the character has the turn, whether its turn is paused, which weapon is selected (none,
the rope, or another one), whether that weapon is one that is held up when idle, whether
weapons are enabled, whether a weapon use is in progress, and the input lock (`input_lock`). They change only where a rule says so.

## Input events (part 2 of the frame)

A case row gives, per kind of event, how many came in the frame, not their order. Apply them in
this order: held keys, the no-turn event, face events, jump events, back-jump events, fire events
(04). (Held keys before jump events is what every recorded case shows; the place of the others is
not yet confirmed by a case that has two of them together.)
**A weapon select comes first**, before the held keys and every other input event of the frame.
In the recorded games 367 frames have a select together with another input event for the same
character: in 269 the select came before all of them (with left or right held, with up or down
held, with both); in the other 98 the select came after the character's whole step of that frame,
each right after another event (most of them after a fire event), so it is not a select that
frame's movement could see. So with up held and a select to the rope, the rope's aim
floor comes first and the aim step after it. How the 98 late selects show on their row is not
checked by a case.
**Late selects.** The 98 late ones are not input: the turn logic selects a weapon itself, after the
character's step of that frame, and in the recordings this happened after a fire event, at the
end of a weapon's use, or at a turn start, which is the beginning of the start wait (09, "The weapon at the turn
start": the character's last weapon is selected again, in the turn logic; in three settle runs
the same select shows as a first select, 09). That description is not shown to pick out every late select without
exception, so do not build a rule on it. The cases give the two kinds apart: `in_select` counts
only the selects that come first, `in_select_late` the late ones (05). (The earlier 1g files counted both
in `in_select`.) Seen so far (not a rule): w024 frame 36386 and w094 frame 21933 are late selects,
right after the rope took hold from the air, and left the idle count as it was (5, 4); of 72
recorded air attaches with a select in the frame, 70 kept the count, and the 2 that went to 0 had an
input event in the frame (a fire, or a select that came first, with up held).

**What a late select does** (`in_select_late`): nothing in its frame. The state, the idle count
and the aim are those the frame gives without it; the weapon it chooses shows on the next row's
`weapon` as for any select. Recorded (every character, 2,819 late
selects): aim kept in all 2,819; the idle count kept in 2,258; the other 561 changed with
something else in the same frame: the end of a turn (to 0, about 390), the rope taking hold (to 1,
169, as at every attach, 04). No state change came from a late select: the ones seen in its frames
are a rope taking hold, the end of after-shot rows, and a jump turning into another flight state.

- **Left, right, up, down held**: raise the "held this frame" flag for that key. Nothing else
  happens now.
- **Face left / face right**: the facing becomes -1 / +1 at once.
- **No turn**: for the rest of this frame, a walk step, the crouch entry and the rope fire event
  (04) do not change the facing. It is cleared at the end of the direction-key part (step 7).
- **Jump**:
  - idle states: the jump kind becomes "forward", the double-back-jump mark is cleared, state crouch.
  - crouch: the jump kind becomes "back" (whatever it was).
  - rope: let go (04).
  - rope_fall: nothing.
  - any other state: nothing.
- **Back jump**:
  - crouch with jump kind "hop" (neither forward nor back): the double-back-jump mark is set.
  - idle states: state crouch, then the jump kind becomes "hop" and the double-back-jump mark is cleared.
  - any other state: nothing.
- While the input lock (`input_lock`) is set, both jump keys are ignored (except on the rope).
- **Weapon select** (`in_select`; the weapon chosen is the one the next row shows in `weapon`,
  and `weapon_raised` follows it there too; both stay given):
  - **Only the character that has the turn.** A select (first or late) acts only on a character
    whose `has_turn` is 1 on the next row, that is, which has the turn at the end of the frame (a
    turn that starts in the frame starts before the select). For any other character a select
    in its columns changes nothing: idle count, state, aim and weapon all stay as they were.
    Recorded (every character of a set of whole games): `has_turn` 0 on the row and on the next, 15
    selects (12 first, 3 late), all 15 kept everything (two characters with idle counts 1999 and
    211 kept them through four selects each); `has_turn` 0 then 1 (the turn starts in that frame), 7 selects, the weapon
    taken in all 7, the idle count 1 after a first select and 0 after a late one (the first ones are the three
    runs of 09, "The weapon at the turn start"), and the state standing in all 7; `has_turn` 1 then 0: none (09 part 6 gives the rule).
  - **The game's own selects only take the weapon.** The select in the frame of a turn start is
    the game selecting the character's last weapon (09, "The weapon at the turn start"); it comes in the turn logic, so it is late (in three
    settle runs it shows as a first select, 09). It and every
    late select (all of them the game's) set `weapon` and nothing else: no raise to aiming, no
    reset of the idle count. The one exception is the clamp of a weapon with `o<j>_select_clamp`
    1 (05): it comes with every select of that weapon, the game's too (not recorded). The rules below are for the selects made by the team in play.
    Recorded: the 7 turn starts above (b217 then goes to aiming at idle count 25, step 3).
  - The idle count is set back to 0, like the other events listed in step 3 of the behaviour step;
    that step then adds one where its conditions hold, so an idle character shows 1 on the row.
    The exceptions in the recordings follow from step 3 itself: in `shot_done` it stays 0, on the
    rope it stays 0, and in rope_shot it stays 0 too (step 3 does not count while `weapon_in_use` is
    1, 04). Recorded: all 128 selects in rope_shot came in the frame the rope took hold, and the
    next row shows rope with the count 1, as at every attach (04; also 25 of 25 attaches without a
    select); the 2,081 other rope_shot rows keep 0.
  - **The setting keys** (question 134) set the idle count back to 0 in the same way, for the
    character that has the turn: the fuse setting (1 to 5 seconds, or the next one), the
    bounce setting, the second setting of a weapon that has one (such as how many come out),
    and the direction or point a strike is given. These keys are not columns yet, so a row
    whose idle count goes back to 1 with no select and no other event in its frame is one of
    them. The cases of the question fit this (which key was pressed is not checked on
    recordings): f002 rows 512 and 513 (a select, then a key in the next frame), f007 row 1740,
    f018 row 1150 and f048 row 2260 (no select). Proposed: a column
    `in_setting` (1 in the frame of such a key) in a later export; no case has it yet.
  - `weapons_on`: every recorded select (1,584 rows) came with `weapons_on` 1, so whether a select
    with `weapons_on` 0 still raises the weapon (standing to aiming) is not known; raise it, as
    below, until a case shows otherwise.
  - Standing (or waiting) with a weapon that is held up when idle (`weapon_raised` 1 on the next
    row): the state becomes aiming at once, without waiting for the idle count.
  - Aiming with a weapon that is not held up (`weapon_raised` 0): the state becomes standing.
  - `shot_done` (after a shot): the state becomes standing at once.
  - Other states (walking, crouch, landing, getting_up, rope, rope_shot, rope_fall, jumping,
    falling, sliding) keep their state.
  - The aim: selecting the rope raises an aim below the rope's aim floor (`rope_aim_floor`,
    32768) to it only when the character is aiming, standing or waiting when the select is applied. In
    every other state the aim is kept. Recorded, selects of the rope that came first, with an aim
    below the floor (the games of the 1g turns, every character): raised in aiming 15 of 15 (one
    then moved by its up key, one walking by the end of the frame) and in standing 1 of 1; kept in
    walking 8 of 8, jumping 2 of 2, crouch 1 of 1, landing 1 of 1, and in 2 states outside milestone
    1. Not recorded, so open (the rule above keeps the aim): getting_up, sliding, falling, tumbling,
    blown, stop_pause, `shot_done`, rope_shot, rope_fall and the shot states. waiting is not recorded either; it is raised like standing because the same thing happens to it: the select puts it in aiming and 04's entry clamp on entering aiming from waiting raises the aim (04, "Aiming on the ground"). Some other weapons round the aim to steps of their own when the select puts the character in
    aiming (05, `o<j>_aim_step`). An up / down key in the same frame still moves the aim by its
    usual step, after the select.

  Measured (979 selects in whole turns: 169 to the rope, 810 to other weapons, 107 of them on the
  rope): idle states 566, all with idle count 1 on the row; standing to aiming 65 (23 of them from a
  weapon that was not held up); standing kept or aiming to standing 105 + 11; `shot_done` to standing
  81, idle count 0; moving and rope states 160, state kept; the rope's aim floor 7 of 7; other
  fixed aims 9 (40960 seven times, 24576 and 32768 once each).

So: jump = forward jump; jump, then jump again during the crouch = back jump; back jump = hop;
back jump, then back jump again during the crouch = double back jump; back jump then jump = back jump;
jump then back jump = still forward.

## The behaviour step (part 3)

In this order (parts for the rope are in 04):

1. **Values taken**: vy0 = the vertical speed after the physics pass.
2. **Rope shot flight** (04).
3. **Idle count**: if the character has the turn, its turn is not paused, no weapon use is in
   progress and it is not moving (00), the idle count goes up by one; at 25 or more, if a weapon
   that is held up when idle (`weapon_raised` = 1) is selected and weapons are enabled and the state
   is standing or waiting, the state becomes aiming (with the rope selected: see 04, "Aim"). Input events for left, right, jump,
   back jump, fire, face left / right (and up / down when weapons are enabled) set the idle count
   back to 0 when they are applied.
   **Idle restart** (given event `in_idle_restart`, 05): in a frame
   whose row has `in_idle_restart` 1, the idle count is set to 0 at the very start of the frame,
   before the physics pass; step 3 then adds one as usual (the row after shows 1). What causes it
   lies outside the rules of movement, so the cases give it. It has come only to a character that
   has the turn, is not paused, is not moving and has an idle count of 500 or more. Recorded once
   (w009, frame 15281); 8 other counts reached 500 without it.
4. **Clocks**: the clock of a crouch, landing or getting_up advances by one frame (see "Clocks").
5. **Water**: a character whose pixel row of y (after the physics pass) is at the kill line or
   below is removed (08, "Drowning"). A character with the "in water" flag becomes drowning a
   little later in this step and sinks for many frames before that (08).
6. **Fall checks**: in the states jumping, falling and sliding, the fall-hurt value becomes the
   settings' fall-damage value; then if vy0 >= 8 px (524288) the state becomes tumbling.
7. **Direction keys**:
   - If left and right are both held, both count as not held; the same for up and down.
   - No left / right held: if the state is walking it becomes standing. If up or down is held and
     the state is idle, the aim moves (04, "Aim"; for the `other` weapons 05, `o<j>_aim_step`;
     nothing happens without a weapon or with one whose `o<j>_aim_step` is -1). In the states with
     `weapon_in_use` 1 the aim keys follow 06, "Aiming" (05, `o<j>_aim_in_use`).
   - Left or right held: if a rope shot is flying nothing happens; if the state is not idle
     nothing happens; otherwise exactly one walk step ("Walking"). (A fast-walk utility, not part
     of milestone 1, would allow more than one step per frame.)
   - All held flags are cleared, and so is the "no turn" event.
8. **State rule**:
   - crouch: if the crouch has finished ("Clocks"), take off ("Jumps").
   - landing: if finished, standing.
   - getting_up: if finished, standing. Before that, in getting_up, the hard-landing mark is
     cleared in the first frame in which the clock is 44136 or more (recorded once, 1 of 1, w043
     frame 41504, in the hard variant: its 66th step of 668 makes 44088, the 67th 44756; for the
     other variants not recorded).
   - sliding: if not moving, getting_up (normal or long variant, "Clocks").
   - blown, skimmed: vx < -26214 makes the facing -1 and vx > 26214 makes it +1 (every frame, no 10-frame
     limit; vx as it is now).
   - other states: nothing that moves the character.
9. **Final check** on the state as it is now:
    - jumping, falling, tumbling, blown, skimmed, rope_fall: if not moving, standing. (Also, when it becomes
      standing here: the turn's "rope attached" mark (04) is cleared unless a rope shot is
      flying.)
    - rope: nothing.
    - every other state (the idle states, crouch, landing, getting_up): if moving, falling.

## Walking

The walk does not use a speed: the character's x follows a stride table measured from an anchor
x, and every target point is placed on the ground by a probe.

### The ground probe

"Blocked" in the probe means blocked by land or by a solid character, except one the walker
already overlaps (08, "Walking over a character"): a walker climbs over another character's head by this probe as over land.

"Probe by dx from (x, y) with depth 8" means:
- nx = x + dx (saturating addition).
- If the outline is blocked at (nx, y): try (nx, y - 1 px), (nx, y - 2 px), ... up to (nx, y - 8 px);
  the first free one is the result ("moved", y changed by that many whole pixels). If all 8 are
  blocked, the result is "blocked" (nothing changes).
- If the outline is free at (nx, y): look down for support: for k = 1 to 8, if the outline is
  blocked at (nx, y + k px) the result is "moved" to (nx, y + (k - 1) px). If none of the 8 is
  blocked the result is "no ground": x becomes nx, y stays.
The fraction bits of y are kept through all of this: only whole pixels are added or taken.

### The stride table

Entry i (i = 0 .. 14) is the x offset from the anchor:

| i | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| px | 0.5 | 1 | 1.5 | 2 | 3.5 | 5.25 | 6.75 | 8 | 8.25 | 8.5 | 8.75 | 9 | 9 | 9 | 9 |
| value | 32768 | 65536 | 98304 | 131072 | 229376 | 344064 | 442368 | 524288 | 540672 | 557056 | 573440 | 589824 | 589824 | 589824 | 589824 |

The walk phase is a fixed-point number; its fraction (low 16 bits) picks the entry:
i = (fraction times 15) divided by 65536, rounded down.

### One walk step

dir = +1 if right is held, -1 if left (after the cancelling rule). x0 = the current x.

1. **Restart test**: the walk restarts if the state is not walking, or if dir differs from the
   direction of the previous walk step. Then dir is remembered as the previous direction.
2. **Restart**: the anchor x becomes x0, the remembered cycle becomes -1, the phase becomes 0.
   **Walk delay**: the character keeps two more values: the walk distance R (signed, the sum of the
   x changes of its walk steps since the last restart) and the frame F of the last restart. If the
   walk-delay option is on (header key `walk_delay` negative) and R does not point against dir
   (dir is +1 and R >= 0, or dir is -1 and R < 0), the restart is refused while
   (frame - F) < (abs(R) * 50 + 1769471) / 1769472, a plain integer division rounded down (not 00's
   `div`); 1769472 is 27 px. So a walk of 27 px forbids a new walk in the same
   direction until 50 frames after it began. A refused restart ends the walk step here:
   no turning, no move, no state change, and the anchor, cycle, phase, R and F stay; only the
   remembered previous direction has changed. An accepted restart sets R to 0 and F to this frame.
   With the option off every restart is accepted; R and F are kept all the same.
3. **Turning**: the facing becomes dir (unless the "no turn" event came this frame).
4. If the input lock is set, stop here (the character turns but does not move).
5. **Target**: dx = stride[i of the phase] times dir, minus x0, plus the anchor; probe by dx from
   (x0, y) with depth 8.
6. **No ground**: if the probe says "no ground", probe again by 1 px in the walk direction from
   (x0, y), depth 8. If that also says "no ground", the state becomes stop_pause, and the
   position becomes (x0 + 1 px in the walk direction, y unchanged). The reset of "Entering
   standing" applies here even when the previous state was waiting. Otherwise the step
   counts as "moved": to the second probe's place if it moved, or to (x0, y) if the second probe was
   blocked (the state is then still walking, although the position stays).
7. **Blocked**: if the result is "blocked", nothing moves, and the state becomes standing unless it
   already is standing or waiting (so a blocked step ends aiming and walking).
8. **Moved**: if the state is not walking it becomes walking. The position becomes the probe's
   result.
   In each of the cases 6 to 8 the character is then put at the resulting position (the same
   position when blocked) if the outline is free there, which it is unless the character already
   overlapped land; putting it there clears the resting mark (02, step 1). This is why a
   stop_pause falls on the very next frame instead of waiting for the 13-frame wake.
9. **Phase**: if the state is now walking and the state was already walking at the start of this
   step, the phase grows by 3932 (a direction change does not prevent this: the step that reverses
   a walk restarts it and still advances the phase). If the whole part of the phase (the phase
   divided by 65536, rounded down) now differs from the remembered cycle, the anchor becomes the
   new x and the remembered cycle becomes that whole part.

So the phase does not advance on the very first step of a walk from standing or aiming.
(With some weapons outside milestone 2 selected, walking off an edge does something else; not covered here.)

Worked example: standing at x = 100.0 px, flat ground, right held from frame N.
- Frame N: restart, anchor 100.0, phase 0, stride[0] = 0.5: x = 100.5 px, state walking, no
  phase step (the walk was not showing yet).
- Frame N+1: no restart; i = 0 again: dx = 0.5 - 100.5 + 100.0 = 0: x stays 100.5. Phase 3932;
  its whole part 0 differs from -1: anchor = 100.5 px, cycle 0.
- Frame N+2: i = (3932 * 15) / 65536 = 0: target anchor + 0.5 = 101.0 px. Phase 7864.
- Frames go on: i = 1 at phase 4370 or more (frame N+3 uses phase 7864: i = 1 -> 101.5 px), and
  so on through the table; when the phase passes 65536 its whole part becomes 1, the anchor moves
  to the current x and the stride starts over (entry 0 = +0.5 px from the new anchor).
On a slope the probe changes y by whole pixels and the x keeps following the table.

### Walking off

The stop_pause has no ground under it; the physics pass of the next frame finds no support,
applies gravity (vy = 15728; the move stays inside the pixel), and that frame's final check turns
it into falling. If the walk key is still held in that frame, the walk step runs first (stop_pause
is idle): it restarts from the new position, finds no ground again, moves 1 px further and
stays in stop_pause; then the final check makes it falling. Recorded example: walking left,
row x = 613.0 px; next row stop_pause at 612.0 px, vy 0; next row falling at 611.0 px, y
larger by 15728 (moved down), vy = 15728 (key still held). With the key released the second 1 px is not taken.

## Clocks

Crouch, landing and getting_up end by a clock (a 16.16 number; its case column is named in 05). The
clock becomes 0 when the state is entered. In part 3, step 4 of every frame (including the frame
of entry, when the state was entered in that frame's physics pass or input events) it grows by
the step of its variant; the state ends in the state rule (step 8) of the first frame in which it
is 65536 or more.

| state and variant | step | rows that show the state |
|---|---|---|
| crouch | 3275 | 20 (entered by an input event) |
| landing, short: abs(vy) at the landing contact < 6 px (393216) | 5458 | 12 (entered in the physics pass) |
| landing, long: abs(vy) >= 6 px | 3638 | 18 |
| getting_up, normal: entered from sliding with a vertical peak of 8 px (524288) or less | 1488 | 45 (entered in the state rule, after the clock step) |
| getting_up, long: entered from sliding with a vertical peak above 8 px | 909 | 73 |
| getting_up, hard: after a steep hard landing (02) | 668 | 98 (entered in the physics pass) |

"Rows" counts the case rows N + 1 .. N + k for a state entered in frame N; the numbers follow
from the steps (for example 44 steps of 1488 make 65472, the 45th reaches 66960). The vertical peak is the
largest vertical contact speed since the character last stood (02). The variant is chosen when the
state is entered and the clock is not affected by anything else.

Measured: crouch 87 of 87 and landing 101 of 101; getting_up normal 45 rows
(452 cases), long 73 (114), hard 98 (19), and the variant rule in 1,742 case
entries with no exception.

After a landing or getting_up ends by its clock, the clock columns keep the finished clock on the
first row of the new state; the clock is gone from the next frame on (kind `other`, value 0, or
the clock of the state entered then). The leftover has no effect on anything. A crouch that takes
off and a walk that stops show `other` 0 at once.

Kinds that no milestone-1 event starts: `land_gentle` is a landing with the short step (5458). It
occurs in runs that begin inside such a landing and behaves as a short one. `jump_after_fire` and
`land_after_fire` follow a weapon fired in the air; the cases do not contain them.

## Jumps

The crouch ends with the take-off: speeds are **added** to the current speeds (which are 0 for a
standing character), then the state becomes jumping. The character does not move in that frame; the
next frame's physics pass (gravity, then the move) is the first frame of flight.

The take-off speed comes from a launch angle a and a launch speed of 4.5 px (294912):
X = (cos(a) times 294912) shifted right by 16 (rounded down), Y = (sin(a) times 294912) shifted
right by 16. With f = the facing (+1 right, -1 left):

| jump | a | X, Y | added vx | added vy |
|---|---|---|---|---|
| forward | 10922 | 147465, 255384 | f * X = f * 147465 | -Y = -255384 |
| back | 14563 | 51223, 290425 | -(f * X) = -f * 51223 | -290425 |
| double back jump | 15728 | 18531, 294322 | -(f * X * 3) / 2, rounded toward zero: -f * 27796 | (-Y * 4) / 3 rounded toward zero = -392429 |
| hop | 16384 | 0, 294912 | 0 | -294912 |

Which one: jump kind forward -> forward; back -> back; hop with the double-back-jump mark -> double back jump; hop
without -> hop. (The facing is the one at take-off time.)

## Landing

A jump or fall lands as 02 says (bottom face, or a side face with support). Landing sets the
speeds to 0 and the state to landing; with support below the physics pass ends with the
character not moving. The landing clock's length is picked from abs(vy) at the contact. During
landing the character ignores direction keys and jump keys (it is not idle); at the end it
stands.

## Turning round

The facing changes only by: the face-left / face-right events; a walk step (to the walk
direction, even when blocked or locked); the crouch entry with left or right held; the rope fire
event on the ground with left or right held (04); the blown state's own rule (step 8); contacts in flight (02, "Facing after a
contact", not in the jumping state). The facing decides the take-off
direction, the walk is by key (not by facing).

## Falling start

A character in any idle state, crouch, landing or getting_up that is moving at the final check
becomes falling: for example when the land under a standing character is removed, or one frame
after stop_pause. Falling flight and its landing follow 02's landing group; once its vy
reaches 8 px at the start of a behaviour step it becomes tumbling (step 6) and the tumbling
rules (and fall hurt) apply from then on.
