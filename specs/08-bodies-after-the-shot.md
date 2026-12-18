# 08 Characters and each other, and after the shot (milestone 2)

This file covers what happens between several characters, and from a shot until everything is
still again:
- contact between characters (knocks);
- fall damage and when health is subtracted;
- the movement order;
- settling;
- dying, as far as it acts on other bodies (the death blast);
- the end of the shooter's shot states (after_shot, `shot_done`);
- what the projectile can hit among the characters;
- the jump and landing clocks that follow a weapon used in the air.

The words for states are those of 03 and 06. Values are those of the recorded games; header names in
`code font` are case keys (05).

## Every character is simulated in every frame

All characters on the map take part in every frame (00 "Frames", 06 "The movement order"):
- the physics passes run in the movement order (below);
- the behaviour steps run in the fixed character order of 06: team by team, by number within a
  team. This is the `c<k>_` order of 05, and the movement order does not change it.

Having the turn does not matter for this. A character with the turn and one without it go
through the same physics pass and behaviour step. Only the input events belong to one character.

After the shot, the turn character's inputs stop and nothing else changes. Characters thrown by
the blast fly, slide and land by 02 and 03 until they stop.

## The movement order

The bodies make their moves (their physics passes) one after another, in the movement order. Each
character is in one of these groups by its state; the group decides when the character changes
its place in the order, and who can run into it (below).

| group | states |
|---|---|
| solid | standing, walking, aiming, crouch, landing, stop_pause, waiting |
| flying | getting_up, falling, sliding, tumbling, blown, skimmed (03; set only by a water skim, 02), dying, drowning, and the shot states charging, firing, after_shot, shot_done, rope_shot |
| jumping | jumping |
| roping | rope, rope_fall |

States outside these specs belong to one of these groups or to one more of their own; no run
has them.

**Going to the back.** A new body (a projectile, a grave, an effect) joins the order at the
back. A character goes to the back (after every other body) when a state change puts it into
another group, whatever caused the change (03, 04, 07, this file); a change within one group
(for example sliding to tumbling) does not move it. If several characters change group in one
frame, they go to the back in the order of their changes. Each body moves at most once a frame:
one sent to the back before its move this frame moves at its new place, later in the same
round; one sent to the back after its move does not move again that frame. The behaviour steps
do not follow this order: they keep the fixed character order (06).

**Walking off an edge** (question 122). In the frame a walking character finds no land under
it, it becomes falling and, in the same frame, stop_pause (or standing, 03). That is two group
changes in one frame (solid to flying, then flying back to solid), so the character goes to
the back on the stop_pause row, not one row later when it falls. When it then falls (stop_pause
to falling), it changes group again and goes to the back again, where it normally is already,
so its place does not grow then. Recorded: f010 row 1351 (c6 from place 9 to 14) and the 3a-flow and
2b-settle runs listed with the question.

**Leaving.** A body that leaves (a character that drowns, sinking to the kill line, "Drowning"
below, or dies, below; a grave or projectile that is gone) leaves its place empty until the end
of the frame: within the frame the places of the others do not change, and they close up before
the next frame. A grave (see "Dying and the death blast") is a body too; characters that go to
the back after it is made come after it.

The place in the order matters in two ways: who moves first within a frame, and the resting
skip of 02, which uses the number of the place.

Measured, every recorded frame with a group change: in all but 208 the characters that changed
were the last bodies of the order at the end of the frame (38,466 frames); in those 208 they
were together at the back, with a body made later in the same frame after them (a projectile, a
grave or an effect).

**One blast, several characters.** A blast reaches the characters one after another in the fixed
character order (team, then number), and each one's state change happens as it is reached. So
characters thrown out of the solid group by one blast go to the back in that order.
Measured: 495 of 496 blast frames that sent two or more characters to the back had them in team and
number order (the other one had a knock in the same frame).

**Places the case does not show.** Projectiles, graves and effects take places too, and cases give
no column for some of them, so a program cannot always know the exact number a character gets at
the back. It does not need it within the frame: a body sent to the back comes after every body
there, which fixes the order of the remaining passes. The number itself matters only for the
resting skip of 02 in later frames, and `list_index` is given on every row, so take it from there.

## Contact between characters

A character's sweep (02) tests the outlines of other characters as well as land. It tests only
characters in the **solid** group: two outlines (01) touch when they share a pixel. Characters in
the flying, jumping and roping groups are never run into: moving characters pass through each
other. Any moving character can run into a solid one, whatever its own group.

A character that already overlaps a solid character at the start of a sweep ignores that character
for the whole sweep, as with the projectile (06).

**Land first.** At each test position of the sweep, land is tested first: if the outline is blocked
by land there, that is the contact, even if a solid character is touched at the same position.
Only when land is free are the solid characters tested, in the movement order; the first one touched
is the contact. (A test position blocked by both was not looked for in the recordings.)

**Every outline test sees solid characters.** Not only the sweep: every test of 02, 03 and 04 that
asks "is the outline blocked at (x, y)" counts solid characters as blocking, with the same
exception for a character already overlapped at the character's own position. That includes:
- the gravity step's "blocked one pixel lower" (02, step 3) and the support check (02, step 7):
  a character can stand on another's head and stays there;
- the step over an edge in the plain rebound (02), with one addition: if the step's test position
  is blocked by a solid character (land is free there), that character first gets a contact from
  the mover, handled as in the sections below for the mover's state (a knock, a head-butt, or
  nothing). If that put the character in the flying group, the same step is tested again (and
  taken if free). If it was treated like land, the step goes on as for land (try one pixel down,
  then the bounce). This rests on one recorded contact. Example (that contact): a slider at (1146.43, 583.0) with
  vx -36031 meets a one-row land edge (land first: a land contact, left face); the step up is
  blocked by a standing character, which is knocked (sliding, vx -36031); the step is then taken
  (vx mul(-36031, 58981) = -32428), and a floor contact later in the frame gives mul(-32428,
  62914) = -31131 at (1144.5052, 582.0), as recorded;
- the walk probes (03), exactly as written there, with solid characters counted as blocking: a
  walker climbs the round outline of a solid character, crosses over its head and comes down on
  the other side, as it would over a bump of land of that shape (see "Walking over a character"
  below). An earlier version of this file said a walker is stopped as by a wall; that was wrong.
- the rope swing and reeling in or out (04): a reel step into a solid character is refused like
  one into land (not looked for in the recordings).
The rope itself (its wrapping and its line) bends only round land.

Measured:
- walkers: see "Walking over a character" below;
- 510 pairs of still characters with the upper one exactly 16 rows above the lower (the outlines
  touching) and at most 4 pixels aside, standing there for 13 frames or more in 503 of them (100
  or more in 137). The rows under the upper one are inside the lower one's outline, where there is
  no land, so the lower character is what holds it.

**What every character contact shares with a land contact.** Up to the response, a contact with a
character is handled like one with land (02, "What a contact does", "Responses"):
- the mover is put at the contact position (the last free position of the sweep), and the time
  left t is reduced the same way; dx and dy of the head-butt (below) are taken there;
- a rope shot still flying is cancelled, the "rope attached" mark is cleared and the shots left
  become 0;
- a rope_fall mover becomes tumbling first.

**Counting.** A contact with a character counts toward the two contacts of a frame (02) only if the
struck character is still outside the flying group after the response. A knock and a head-butt
always put the struck character in the flying group, so they never count: the mover's next sweep
starts at the contact position with the time left, as if nothing had been hit. A contact where the
struck character is treated like land (below) counts like a land contact.

What the contact does depends on the moving character's state at that moment.

### Walking over a character

Nothing here is special: the probe of 03 sees solid characters as blocked pixels. On level ground,
the outlines of 01 decide how high the walker must be to be free beside the other one. With dx =
the columns between the two anchors and the walker's rows counted from the other's anchor row
(negative = higher):
- 9 columns or more: free at the same height;
- 8 columns: free from 6 rows up;
- 7 columns: from 10 rows up;
- 6 columns: from 13 rows up;
- 5 columns or fewer: only fully above, 16 rows up (the walker stands on the head).
(These heights follow from the outline of 01: going up from the other's anchor row, they are the
first heights at which the two outlines share no pixel.) Each walk step may climb at most 8 rows (03), so from level ground the step from 9 to 8 columns
climbs 6 rows, and the next steps go on to 10, 13 and 16 rows up; walking on, the walker comes
down the other side the same way (the probe's 8 rows down). A walker that would need more than 8
rows in one step (it is lower than the other by more than 2 rows at 9 columns) is blocked there,
as by a step of land too high to climb (03). A walker that already overlaps the other ignores it (as for every test).

Worked example (recorded; the land is 2 rows below the other's anchor row on the right and 1 row
above it on the left). The walker comes from the right; rows relative to the
other's anchor: at 9 columns, 2 rows lower (dy +2); next step 8 columns, dy -6; then 7 columns,
dy -10; 5 columns, dy -16; on the head it walks 4, 2, 1, 0, -1, ... -5 columns at dy -16; then -7
columns dy -10, -8 columns dy -6, -9 columns dy -1, back on the land beyond.

**Measured** (every frame with a walker near a solid character):
- 2,866 frames with the walker higher than the other and at most 8 columns aside: 2,504 exactly at
  the height above (6, 10, 13 or 16 rows by the columns), 213 higher (land under the walker), 149
  overlapping from the start;
- the stops, with the direction keys of the stopping frame read: 88 walks that
  stopped near another character without crossing it. 47 stopped because no key toward the other
  was held any more (key released, turned away, or the turn over); 9 became crouch (a jump key);
  21 stopped with the key held exactly where the rule says a step is blocked (the walker more
  than 2 rows lower at 9 columns, or lower than the needed height at 8 or 7 columns); 1 walked
  under a character standing 18 rows higher (land in the way); 8 stopped with the key held where
  the rule allows the step. Land above the walker or a third character may explain these 8; that
  was not checked. They will become cases, and the rule above may change with them.

### Knock: a sliding, tumbling, blown or skimmed character runs into a solid one

A rope_fall character becomes tumbling at its first contact of any kind (02), so it knocks as a
tumbling one.

1. The struck character's vx goes up by the mover's vx at that moment. That is the speed it has
   when the contact is found: after this frame's gravity, and after any earlier contact of this
   frame had changed it. The struck character's vy does not change.
2. The struck character's state becomes the mover's state at that moment (sliding, tumbling,
   blown or skimmed). A tumbling mover that touched the floor earlier in the same frame may
   already be sliding.
   Exception: if the struck character has the turn, its state becomes sliding. A state change
   sends it to the back of the movement order (it leaves the solid group).
3. The mover is not bounced and its speed is not changed by this contact.
   - Its contact speed record still grows: the side and vertical peaks (02, tumbling group, step 1).
   - A character contact never hurts and never makes a hard landing.
   - After that, the state rule of step 5 and the facing rule of 02 apply to the mover, as for a
     land contact.
4. The struck character is now in the flying group, so the rest of the mover's sweep goes on as if
   it were not there. The knock does not count toward the two contacts of the frame ("Counting"
   above).

**When the struck character starts to move:**
- If the struck character comes before the mover in the movement order, its physics pass for this
  frame has already run. It starts to move in the next frame.
- If it comes after the mover, its own physics pass later in the same frame already uses the new
  speed: gravity, then the move.

**Measured** (still characters set going with one mover near, no blast, no fire and
no other damage in the frame):
- 387 knocks with the struck character before the mover in the order (mover sliding 201, from
  rope_fall 116, tumbling 62, blown 8). In 367 the struck vx was exactly the mover's vx at the start
  or the end of the frame, with vy 0 and the position unchanged. In the other 20 it was neither;
  every one checked by hand was the mover's vx after a floor contact earlier in the same frame
  (one friction step, 02).
- 43 with the struck character after the mover: 11 exact as above, and 32 where the struck
  character had already moved in its own pass with the new speed (as the rule says).
- New state: right in 425 of 430, including 44 struck characters that had the turn (sliding).
  The other 5 were sliding where the mover's state at the start of the frame was tumbling or
  rope_fall: the mover was already sliding at the contact (step 2).
- 35 more cases had several movers near and were not sorted out.

Worked example (recorded):
- The mover is sliding, place 15 in the movement order, at the start of the frame vx = -65613.
- A first floor contact this frame changes its vx to mul(-65613, 62914) = -62988.
- It then runs into a standing character at place 10 (no turn).
- That character ends the frame sliding with speed (-62988, 0) at the same position. Its pass had
  already run, so it moves from the next frame on.
- The mover ends with vx -62988 too: it was not bounced.

### Head-butt: a jumping character runs into a solid one

Let dx and dy be the mover's position minus the struck character's position. If dy > 8 px (the
mover is more than 8 px lower) and abs(div(dx, dy)) < 65536 (it is more below than beside), then:
- the struck character becomes tumbling, with vx = 0 and vy = the mover's vy at that moment;
- the mover is not bounced.

Otherwise the struck character is treated like land (next section).

Recorded: 25 of 25 exact (struck speed (0, the mover's vy after gravity), state tumbling).

### Any other moving character runs into a solid one

This covers falling, getting_up, a character on the rope, crouch or landing moving after a
contact, and a jumping one outside the head-butt condition. For these, the struck character is
like land: the mover gets the normal contact response of its state (02, 04). The struck character
gets nothing. A falling character lands on another character's head this way.

One exception: a **jumping** mover whose contact with the character is on its top face (moving up
into it) does not lose both speeds, as on land (02, "Jump and falling", top face); it gets the
plain rebound's top-face rule instead: vx = mul(vx, friction), vy = -(mul(vy, floor bounce)) = 0.
A falling mover's top face against a character still loses both speeds, as 02 says (not
recorded against a character). The exception rests on 3 recorded
contacts. Example (one of them: a character
jumping at (295.5, 373.44) with (147465, -255384) beside and below a standing character at
(303.75, 365.0); dy at the contact is below 8 px, so no head-butt: first a side contact, vx =
-mul(147465 + 0, 39321) = -88477, vy = mul(-239656, 62914) = -230068; then the top face: vx =
mul(-88477, 62914) = -84938, vy 0, still jumping, as recorded). Over all recordings, jumping frames whose vy went
to 0 at a contact: 3 with the top contact on a character, all 3 exact by this rule (the example,
and two more: -147465 -> 84938, -27796 -> -26684); 134 against land, all losing both speeds (5 of them
next to a character that the mover already overlapped, so the contact was with land; 3 checked
by hand).

The only difference from land: the contact never hurts (fall damage needs a contact with land).

## Fall damage

The fact "the contact hurts" of 02 (tumbling group, step 2) now has an amount:
- the state is sliding, tumbling, blown or skimmed;
- the face is top or bottom;
- the contact is with land, not a character;
- the fall-hurt value k (`fall_hurt_gate`, 50) is not 0.

Then let ay = abs(vy) at the contact (the same ay as in 02), and b = ay - 524287 - gravity. The
damage is mul(k, b) / 18 (integer division, rounding down) plus 1. It counts only when it is 1 or
more, that is when ay >= 540015 with the recorded gravity (15728).

The health becomes the larger of (health - damage) and 0, at once, inside the physics pass, at
that contact. The motion is not changed by it (02 goes on as written).

Worked example (recorded): a blown character with health 18 hits the floor at vy = 676304 (its vy
at the start of the frame, 660576, plus gravity 15728).
- b = 676304 - 524287 - 15728 = 136289.
- mul(50, 136289) = 103 (6814450 / 65536 = 103.98, rounded down); 103 / 18 = 5; damage 6.
- Health 12.
- Recorded: health 12; the character slides on with vx = mul(86002, 62914) = 82561, as 02 says.

**Measured:** 546 of 567 hurting contacts exact using the speed at the start of the frame plus
gravity (tumbling 516, rope_fall 16, blown 10, sliding 4). In all 21 others a side contact came
first in the same frame (vx reversed), and the damage was lower than this estimate: the side
contact had already changed vy before the floor contact, as 02 says. No hurting contact was
recorded against a character.

### The fall-hurt value after a standing start

The fall-hurt value k is reset to 0 whenever the character enters standing (03, "What a state
change does"). It becomes the settings' value (50) again only:
- in the behaviour step of a jumping, falling or sliding character (03, step 6);
- when a rope is let go (04).

A blast does not set it, a knock does not set it, and a head-butt does not set it. So:
- A character thrown from standing into tumbling or blown (by a blast, by a tumbling or blown
  mover, or by a head-butt) keeps k = 0. Its contacts do not hurt, however fast, until a
  behaviour step finds it jumping, falling or sliding. A tumbling character that touches the floor
  and becomes sliding (02) therefore gets k = 50 in the behaviour step of that frame; that contact
  itself did not hurt, the following ones can.
- A character knocked from standing into sliding (a sliding mover, or any mover when the struck
  character has the turn) gets k = 50 in its behaviour step of the same frame, since the knock
  happens in the physics pass, before every behaviour step.
- A character that had k = 50 before it stood keeps nothing of it: standing reset it.

So the first contact after a blast or knock from standing does not hurt unless the character
was sliding, jumping or falling in between.

**Every kind of hit, and k** (corrected 2026-12-18; the full list). A hit that reaches the
character (not ignored, not in drowning, dying or the other states that ignore hits) sets k to the
settings' value (50) in the same frame for:
- the swing and the uppercut (10, Block H), and two kinds of hit that 10 does not describe yet
  (open);
- not for: a blast (07), the chop, a shot without flight (Block G's guns), the borer's bites, the
  cutter, an arrow, a flame, and a knock by a moving character (02).
A settings switch (off in every recorded game) would make every blast and every hit set k, the
chop's only on old game versions: not recorded, open. Recorded: on the row after a swing or
uppercut hit every struck character shows k = 50 (23 runs).

**Measured**:
- Characters set going from standing with k = 0, value at the end of that frame: thrown by a blast
  into blown 1,850 and into tumbling 1,028, all still 0; knocked into sliding 274, all 50; knocked
  or head-butted into tumbling or blown 211, all 0. A change from standing to tumbling with k = 50
  came only with a hit by another weapon in the frame (513 of 513).
- First top or bottom contacts after standing at a hurting speed (ay >= 540015), no blast or hit in
  that frame: 540 with k = 0, and none of them lost health; 514 with k = 50, the health loss
  exact in all but the 17 with a side contact first (see above). Of the 514, 306 went straight from
  standing to tumbling, which with k = 50 happens only by a hit from another weapon; all the others had
  been sliding, jumping, falling or on the rope since standing.
- Later contacts with k still 0 (blown, then tumbling, never sliding): 16, none lost health.
- So none of the 546 exact hurting contacts above was a first contact after a blast or knock
  from standing: each had k = 50 from one of the rules above.

## Drowning

A character in the water does not leave at once: it becomes drowning, sinks for a while, and is
removed when it reaches the kill line. Rows show `drowning` for that whole time.

1. **Into the water** (physics pass, 02). A character whose pixel row of y is below the water line
   at the start of its pass takes the water step instead of gravity, and its "in water" flag
   becomes 1 (02, step 3). The kill-line rule of 02, step 5 sets the flag too. In this frame the
   state is not drowning yet (that happens in step 2), so the move after the water step meets land
   and characters as usual for its state, and the kill-line rule (02, step 5) runs after the move.
   This holds on the rope too: the water test comes before the swing (04, "The physics pass on the
   rope"), and drowning lets the rope go. Ending a frame below the line with the flag 0 is not
   being in the water; the next pass decides (skim or water step).
2. **Becoming drowning** (behaviour step of the same frame). After the state's own rules and before
   the fall checks (03, between steps 5 and 6): if the "in water" flag is 1 and the state is not
   drowning, the state becomes drowning. Entering drowning:
   - the health becomes 0 at once;
   - its outline meets nothing from now on: it passes through land and characters, and characters
     pass through it (it is in the flying group);
   - blasts skip it (07), and the fall checks of 03 no longer apply (they are for other states).
3. **Sinking** (every later frame). The physics pass runs with the water step every frame, wherever
   the character is, even if it was thrown above the water line again in the frame it entered (it never
   gets out; 02, "Water"):
   vx = mul(vx, d), vy = mul(vy, d) + 19660, then the move, which meets nothing. There is no skim
   (the flag was already 1) and no gravity. d is the character's water damping.
4. **Removed** (behaviour step). In 03, step 5, the first behaviour step whose position (after
   that frame's physics pass) has its pixel row of y at or below the kill line removes the
   character: no blast, no grave. Its place in the movement order stays empty until the end of the frame
   (see "Leaving" under "The movement order"), and its row has `present` 0 from the next frame on.
   This check comes before step 2 in the behaviour step. So a character that got the flag only
   through the kill-line rule (it went from above the water line to the kill line in one frame)
   is removed in that same step without a drowning row; its health is taken then. Not recorded.
5. **Activity.** A drowning character counts as active in every frame (it is moving, and drowning
   is not an idle state), so settling waits until it is removed.

**Columns while drowning:** `state` drowning; x, y, vx, vy as computed in step 3; health 0;
`present` 1; `list_index` as for any body; the rolling angle turns in every pass as 02 says ("The
rolling angle", with the speeds after the move): 36,070 of 36,070 recorded drowning rows. Everything
else is carried unchanged from the row before (facing, the fall-hurt value, the side and vertical peaks, the
clocks). If the character had the turn, the turn
ends (turn logic, given by the case). Whether an input event could still act in these rows was
not checked; no recorded case needs it.

**The water damping d** is a per-character constant (02 already says so). Recorded values lie
between 49152 and 52416 (0.75 to 0.80), different for each character, and the same in the water step
that comes before the state changes and in every drowning row. It is not derived from anything in the cases, so it is
proposed as a given header value per character, `c<k>_water_damping`.

**Measured** (22 drownings also logged row by row):
- 1,094 removals by drowning: every one in state drowning, after 74 to 165 frames in it;
- health at entry: 1,006 had health left, all at 0 in the entering frame; 88 already had 0;
- removed without a drowning row: none;
- row by row (22 drownings, 2,673 rows): vy = mul(vy, d) + 19660 and vx = mul(vx, d) exact in
  every row with one d per character (49152 to 52377), including the entering frame, whose water
  step came before the state changed.

## When health is subtracted

- By a blast: at once, in the blast (07).
- By a fall: at once, at the contact, in the physics pass.
- By drowning: the whole health, at once, in the behaviour step in which the character becomes
  drowning ("Drowning" below), long before it is removed. Recorded: 1,009 of 1,009 drownings
  ended at health 0, and in 1,006 of 1,006 entries with health left it became 0 in the frame the
  state became drowning. It has no blast.
- Other weapons also take health. They are outside milestone 2, and cases with
  them are cut.

Reaching 0 health does not remove a character. It goes on moving and stays in its group until it
dies (below).

## Settling

The world keeps an activity count.
- At the very start of each frame, before any physics pass, the count moves one step toward 0.
- In its behaviour step, a character sets the count to 12 if it is:
  - in a state outside the idle states standing, walking, aiming, stop_pause and waiting;
  - or on the rope and moving.
- Any projectile in flight sets it to 12 as well.

When it is looked at:
- A character's state is taken at the end of its behaviour step, after that step's own changes. A
  tumbling character that stopped and became standing in this step does not count; a character
  that became sliding in this step does.
- Entering a shot state (charging, firing, after_shot, `shot_done`) sets the count to 12 at once.
- A projectile sets it in every frame it flies, and also in the frame in which it goes off and in
  the frame in which it sinks below the kill line and is removed.

The world is **settled** when the count is 0 at the end of a frame: 12 frames after the last frame
in which any body was active.

Things outside movement (turn logic) can also hold the count up, so settling can come later than
12 frames, never earlier.

Measured over all recorded games:
- the count reached 0 in 15,453 frames;
- in every one, the last body activity was at least 12 frames before;
- in 8,571 of them, exactly 12.

For cases this means: a run from a shot to rest ends when no character has been active for 12
frames. What the game does next, and when, is given as an event rather than computed (05: the
death start and the turn end).

## Dying and the death blast

When the world has settled, characters with health 0 die one at a time.
- The one with the smallest x dies first. On equal x, the first in the fixed character order
  (team, then number) dies first.
- It enters the dying state from wherever it rests (standing in every recorded case).
- In dying:
  - its speeds are 0;
  - it does not take part in physics (it does not move and gets no push);
  - it is in the flying group (others pass through it, and it goes to the back of the movement order);
  - blasts skip it (07).
- On the 86th frame after the frame it entered dying, in its own behaviour step:
  - a blast goes off at (x, y + 10 px): damage 30, push strength 100 (all rules of 07; reach 64
    px, hole radius i = 4, q = 25, r = 31);
  - the character leaves the movement order, and a grave joins at the back (below).
  - Characters after it in the behaviour order (06: team, then number) take their behaviour step
    of this frame in the state the blast left them in. Characters before it in that order have
    already had theirs; the blast's effect on them shows in their next behaviour step. The
    movement order plays no part here.
- The blast usually sets others moving. Then the world must settle again before the next
  character with health 0 starts dying.

**Rows of a death.** As everywhere in the cases (05), row N holds the state at the start of frame N
and the inputs of frame N. Let F be the frame whose row has `in_die`.
- In frame F the character enters dying in its own behaviour step (in team and number order, not
  at the end of the frame), so characters after it in that order already see it dying.
- Rows F + 1 to F + 86 show `dying`: 86 rows.
- In frame F + 86 the blast goes off in its behaviour step and the character is removed. Row
  F + 87 shows the blast's effect on the others and `present` 0 for it.
Measured: 845 of 845 deaths entered dying in the frame the count was 0 at its start, and were
removed exactly 86 frames later.
The 86 frames are fixed, so a run must not begin during dying (cases do not).

**Anything else in a dying character.** The steps of 03 that read input (the idle count, the facing
and direction keys) still run in dying, but they only act for the character with the turn, and no
dying character had the turn (845 of 845). For cases nothing else happens: it does not move and its
columns stay as they were when it entered dying.

**The grave.** In the same step, right after the blast, a grave is made: a new body at the end of
the movement order.
- It starts at the dead character's position (x, y), with speed (0, -131072) (2 px a frame
  upward). It does not move in the frame it is made.
- From the next frame on it takes its physics pass in its place in the movement order. Its outline,
  its pass and its contacts are given in "The grave's movement" below.
- Its outline meets only land. Characters and projectiles pass through it, and it passes through
  them, so it never changes another body's motion.
- While it moves, it keeps the activity count up like any moving body. So the world settles only
  12 frames after the grave has come to rest.

### The grave's movement

**Outline.** The same solid block as the projectile's (06): 7 pixels wide and 5 tall, the columns
from ax - 3 to ax + 3 and the rows from ay - 2 to ay + 2 round its anchor pixel. It is blocked only
by solid land pixels, never by a character or a projectile.

**The pass.** The physics pass of 02, steps 1 to 8, with the resting skip, gravity, the sweep with
at most two contacts, the speed cap and the support check, and with these values for the grave:
- gravity: the same as a character's;
- friction (speed kept along a surface): the same as a character's;
- floor bounce and wall bounce: both 39321 (0.6);
- stop threshold: the same as a character's (26214);
- no step over an edge: a side contact always bounces.

**Contacts.** Every contact is the plain rebound of 02, with the values above. A top or bottom
contact keeps vx times friction and turns vy into -(mul(vy, 39321)). Then, if abs(vx) + abs(vy) is
below the stop threshold, both speeds become 0. The grave has no states, takes no damage and
never makes a hard landing.

So a grave bounces straight up and down, each bounce keeping 0.6 of the speed, until a bounce
leaves less than 0.4 px a frame. Then it stops, and with land one pixel below (02, step 7) it
rests.

**Its x speed is always 0.** It starts at 0, a vertical contact keeps vx times friction (still 0),
and a blast or other push never gives it an x speed (below). So it never moves sideways and never
has a side contact.

**Its behaviour step.** A grave belongs to the dead character's team (header key `c<k>_team` of that character, 05). Its behaviour step comes
right after the behaviour steps of that team's characters and before the next team's (graves of
one team in the order they were made). In it:
- if it is moving, or has the "in water" flag, it sets the activity count to 12 (so also in the
  frame in which it is removed);
- if it has the "in water" flag for the first time, it stops taking blasts and its outline stops
  meeting land (below, "Water");
- if its pixel row of y is at or below the kill line, it is removed.
A blast in the frame in which it gets the flag, before this step, still moves it. If that throws
it above the water line, it gets gravity there and meets no land on its way down. (Not recorded:
no recorded case shows the graves' place among the teams, or this case.)

**Its place in the movement order.** It joins at the back when it is made, and it never
goes to the back again (it has no groups). The place is one more than the highest place at that
moment, empty ones included, and bodies the case does not show (effects, other graves) count.
It decides the resting skip of 02 for the grave (which frame a resting grave sees that its land
is gone). Since it cannot always be derived, it is proposed as a given column
`g<k>_list_index`, like `c<k>_list_index`.

**What moves it again.**
- The land under it is removed (a blast hole): the support check (02, step 7) finds no land one
  pixel below, the resting mark goes, and it falls with gravity from the next pass.
- A blast reaches it: its vy gets the vertical part of the push of 07 with the grave's push share
  of one half (07, "Damage and push on one character", step 5): p = H * u / 5, then p is halved rounding down
  (toward minus infinity), then p = p * S / 100; its vx stays 0. It takes no damage. Recorded
  pairs (p before and after the half share, S 100): 49181 -> 24590, 253075 -> 126537,
  371265 -> 185632, -87162 -> -43581. Every grave seen in a sample carries the half share
  (characters the whole one), and 8 of 8 grave pushes there came with it.
- Nothing else. Characters never touch it.

**Water.** A grave whose pixel row of y is below the water line takes the water step of 02 instead
of gravity: vy = mul(vy, 52428) + 19660 (and vx the same factor, still 0). From the behaviour step
after it first gets the "in water" flag, blasts no longer move it and its outline no longer meets land.
It sinks, and it leaves the movement order in the first behaviour step that finds its pixel
row of y at or below the kill line. Before that it counts as a body like any other (its place in
the movement order, the activity count while it moves).

Worked example (recorded). A grave made at y = 39190527 (just under 598 px) with vy = -131072:
- next frame: vy = -131072 + 15728 = -115344, y = 39075183; then free flight, vy growing by 15728
  a frame;
- first contact: vy 293584 at the start of the frame, after gravity 309312; the floor turns it into
  -(mul(309312, 39321)) = -185584 (recorded -185584), 27 frames after it was made;
- second contact, 24 frames later: at y = 41578961 with vy 176160 at the start of the frame; after gravity vy =
  191888; the floor stops it, vy = -(mul(191888, 39321)) = -115131, and the rest of the frame is
  flown upward (recorded y = 41587602, vy = -115131);
- the next bounces: vy 105061 + 15728 = 120789 gives -72472; 69080 + 15728 = 84808 gives -50884;
  then -35526 and so on;
- the last bounce: 27386 + 15728 = 43114 would give -25868, whose size is below 26214, so both
  speeds become 0, with land below: it rests.
- It moved for 89 frames, rested in the 90th, and the count of 12 followed.

**Measured** (845 graves, every frame in which a grave moved):
- 845 of 845 made at the back of the order, at the character's position, with speed (0, -131072);
- 97,332 frame steps of moving graves: 82,136 free flight (vy + gravity), 5,018 bounces exactly
  -(mul(vy + gravity, 39321)), 10,134 water steps exactly mul(vy, 52428) + 19660; vx was 0 in
  every frame; 44 others, all at blasts or support loss, where the cause was not logged;
- the first flight lasted 89 frames in 725 of the 845 (a grave on flat land under its start);
- 330 later restarts: 53 started with vy exactly 15728 (land removed, plain gravity), 277 with
  another speed (a blast push: 138 upward, 139 downward);
- the activity count was 12 in 98,430 of the 98,507 frames with a grave moving, and 100 (a
  larger hold from outside movement) in the other 77.

What the grave means for cases: it never touches a character or the projectile, so the
characters' columns do not depend on it. Two things do:
- the places in the movement order after it (`list_index`, given per row);
- the end of settling, which waits for it, and so the moment of the next death.

With the rules above the grave can be computed. The columns `g<k>_x`, `g<k>_y`, `g<k>_vx`,
`g<k>_vy` (0 before it exists) stay in the cases as a check; they are not needed to compute the
characters.

The moment a death starts comes from turn logic. It is not movement, so cases give it as the event
`in_die` on the dying character's row (05). From that row on, everything above is computed.

**Measured:**
- 845 deaths: every one began when the world had settled (count 0), with the leftmost character at
  health 0;
- every one lasted 86 frames, with the blast exactly 10 px below the character's position.
- Characters in reach of a death blast: 211, all exact (health, speed, state).
- Out of reach: 2,677, all unchanged.
- 1,094 characters left the order by drowning, never by dying, with no blast.

## The jump and landing after a weapon used in the air

A few weapons can be used while jumping. Fire with such a weapon in the jumping state uses it at
once. In the recordings this was always one weapon, whose own effect belongs to a later weapon spec. Only the character's clocks are described here. That effect can also move another character near it in the same frame (recorded once). It is not
a contact and no rule here gives it; a run in which this weapon's use moves another character
cannot be predicted from these specs. `jump_after_fire` and `land_after_fire` belong to this weapon (`jump_weapon`) alone. Another
weapon used in a jump (`o<j>_in_air` 1, 05; w030) sets the power (3276 there) and changes nothing
else: the clock kind stays as it was and the landing is chosen by speed as usual (land_short in
w030). This rests on that one run.

**`jump_after_fire`:**
- The state stays jumping and the speeds are not changed.
- The clock kind becomes `jump_after_fire`, its clock is set to 0, and in the same frame's
  behaviour step it grows by 2977. The row after the fire press shows 2977.
- It goes on growing by 2977 every frame while the character is jumping. There is no limit and the
  pose never ends by itself; values above 65536 are normal (recorded up to 119080).
- The weapon is used up (`weapon` becomes none).
- Which `weapon` word: on the rows before the press the character has that weapon selected (20 of
  20 recorded entries, always the same one). It has no word in 05 yet; proposed word
  `jump_weapon` until its own spec names it. The pose starts when fire is pressed while jumping
  with it selected; the press row already shows `weapon` none. With no weapon selected a fire
  press does nothing here (not recorded).
- `weapons_on` must be 1, as for any fire press: it was 1 on the row before the press in 20 of 20.
  On the press row `weapons_on` becomes 0 (20 of 20) and stays 0.
- `weapon_in_use` is 0 on every row, the press row included (20 of 20): jumping is not a shot
  state, so the flag is cleared at the end of the behaviour step (06).
- A run that should cover this must begin before the press row, since only the rows before it
  name the weapon.

**`land_after_fire`:**
- A landing (02, 03) entered while the clock kind is `jump_after_fire` uses this clock, whatever
  the speed of the landing.
- This replaces 03's choice of the short or long landing by speed.
- It is the long landing's clock: it grows by 3638 a frame, starting in the frame of the landing
  contact. Landing becomes standing in the 19th step, like `land_long` (03).

**Measured:**
- 20 entries, all from jumping with the fire press, all with the first value 2977;
- 494 further steps, all +2977;
- 19 landings out of this pose, all `land_after_fire`, first value 3638;
- 315 steps, all +3638; 18 ended standing, and 1 became sliding because it started to move
  (03, step 9);
- 1 jump in this pose ended in tumbling (a blast); the clock kind then changed as for any state
  change.

## The end of the shot states

After the projectile is made (06, step 4) the shooter is in after_shot.
- After_shot has a wait that depends on the weapon. The launcher's wait is 0: after_shot lasts 1
  row, and in the next frame's behaviour step the state becomes `shot_done`. (Weapons with a wait n
  stay n + 1 rows, for example 6 rows for a wait of 5. Every weapon's wait: 10, "The wait in
  after_shot, for every weapon".)
- `shot_done` lasts 1 row. In its first behaviour step it becomes aiming if weapons are enabled
  (`weapons_on`) and the weapon still has uses this turn; otherwise standing. The launcher has one
  use a turn, so after a launcher shot it becomes standing.
- While the shooter is in charging, firing, after_shot or `shot_done`, it is in the flying group
  (no one runs into it) and it keeps the activity count up.
- Moving in any of these states ends the sequence: the character becomes falling (06, "More rules
  for the shot states"). This answers the case of `shot_done` as well.

Recorded, 521 fire presses that started a launcher charge on the ground:
- 513 went charging, firing (1 or 2 rows, 06), after_shot 1 row, `shot_done` 1 row, then standing.
- `weapons_on` became 0 in the frame `shot_done` became standing, in all 513.
- The other 8 were hit by a blast while firing, in after_shot or in `shot_done`, and became blown or
  tumbling (07).

Other weapons: one weapon with a wait of 5 showed after_shot for 6 rows in 496 of 496 shots.
Other weapons had other lengths; they belong to their own specs.

## What the projectile can hit

The projectile tests every character, whatever its state and group: standing ones, moving ones,
dying ones and drowning ones (a drowning character is below the water line, so only a projectile
in the water can reach it). A grave is never hit (see "The grave"). Recorded: 151 projectiles
first touched a character. Contact with a dying or drowning character was not recorded.

A character with health 0 that has not started dying is an ordinary character for the projectile
and for blasts.

## Random draws

Draw counts and looks are described here for information only; they are not compared and need
not be matched (05, "What is compared").

No rule in this file uses a drawn number for movement, but the draws below still advance the
random sequence (00), so a program that tracks the sequence must make them. This section is the
one place for the character's own draws; other files point here. Every character on the map
makes them, also those outside a run (see "Characters outside the run").

### Contact sounds and the sound wait

Each character has a **sound wait** (`c<k>_sound_wait`, frames). At the end of each behaviour
step (below) it goes down by 1 if it is above 0.

At each contact of a character's flight (02), with land or with another character:
- **Tumbling group** (state before the contact sliding, tumbling, blown, skimmed, or rope_fall,
  which the contact turns into the tumbling group): if the contact does not put it into
  getting_up, and abs(vx) + abs(vy) before the contact is above 196608 (3 px), and the sound wait
  is 0: one draw, and the sound wait becomes 12. So the row after the draw shows 11, and the next
  such draw can come 12 frames later at the earliest.
- **Jumping group** (jumping, falling, glider): a top face (02) with land: one draw, no wait.
- **A knock** (Knock, above): one more draw for the struck character, always, with no wait. The
  mover's own contact with it follows the tumbling-group rule above, so a knock frame may show
  1 or 2 draws.

### The dying draw

The dying look runs 60 pictures at 35 a second, from phase 0 in the first dying frame (phase:
see "The look"; it grows by 764 a frame). In the first frame in which its phase passes 17245,
one draw. With rows: if row F is the first row showing dying, the draw is made in the frame from
row F + 22 to row F + 23. Recorded: z009, z010, z012, z013. The death blast draws like any blast
(07, "Random draws").

### The look

Each character shows a **look** (an animation). Only the looks of standing matter for the
draws; every other look is "other" in the cases. A look has a **phase**: a 16.16 number whose
low 16 bits are the place in the loop (65536 = one loop) and whose whole part counts loops. A
look of P pictures at R pictures a second grows by (1310 * R) / P a frame (rounded down; 1310 is
one frame of 65536 / 50 s). Looks can wait in a **queue** behind the current one.

Looks (pictures, pictures a second, weight in the idle choice):

| look | P | R | weight |
|---|---|---|---|
| standing | 39 | 25 | |
| standing_weak (health below 30) | 25 | 25 | |
| standing_sick (sick dose not 0) | 25 | 25 | |
| sick_start (played once before standing_sick, not looping) | 15 | 25 | |
| look_1 .. look_13 | 11, 31, 29, 29, 19, 33, 29, 29, 54, 98, 60, 33, 39 | 25 except look_10 and look_12: 40 | 50, 20, 50, 20, 20, 30, 50, 20, 30, 20, 5, 5, 5 |
| hurt_big | 33 | 25 | 10 |
| hurt_small | 36 | 25 | 10 |
| sick_look | 13 | 25 | 10 |
| weapon (held after a shot from the ground, not looping) | | 0 | |
| put_away (played once after weapon) | 10 | 25 | |

The character's **standing look** is standing_sick if its sick dose is not 0, else
standing_weak if its health is below 30, else standing.

**Moving on (every frame, in the behaviour step).** old = phase; phase = old + (1310 * R) / P.
If the queue is empty, nothing more. For weapon, the next look takes over at once. For the
others: if the whole part of the phase did not change (and, for sick_start and put_away, the
phase is below 65536), nothing more. Otherwise the next look of the queue takes
over: the time left t = ((phase - old) * P) / R of the old look (rounded down), the new look
starts at phase 0 and moves on by (t * R') / P' of its own; this repeats while t is not 0 and
another loop end is crossed. A look of speed 0 leaves t = 0. Example: standing at phase 196326 moves on by 839 and crosses a loop; t = 839 * 39 /
25 = 1308; look_4 starts at 1308 * 25 / 29 = 1127.

**The behaviour step of a character, look part**, in this order, before the rest of its
behaviour step (03), with the state it has after its flight:
1. If the state is not standing, stop_pause or waiting: the look is "other" (phase 0, queue
   empty).
2. **Idle look check**: only in standing or waiting, without the turn (`has_turn` 0), and only
   while the look is one of the three standing looks. If the **look wait** (`c<k>_look_wait`)
   is above 0, it goes down by 1. Else, if 65536 - (phase mod 65536) <= 6553 (the last tenth of
   the loop):
   - draw r1; look wait = (r1 mod 65536) mod 100 + 200;
   - the choice list: for standing, if the **hurt count** (`c<k>_look_hurt`) is not 0, only
     hurt_small (hurt count <= 25) or hurt_big (above), and the hurt count becomes 0; else
     look_1 .. look_13 with their weights. For standing_sick: only sick_look. For
     standing_weak: none;
   - draw r2 (always); with s = (r2 / 256) mod 65536 and W the sum of the weights, the first
     look of the list whose running weight sum c has s < (c * 65536) / W (rounded down) is
     chosen. It is put in the queue, followed by the standing look of that moment;
   - if the choice is sick_look: one more draw (3 in all).
   The hurt count adds up the damage of every blast hit (07) the character takes.
3. Moving on (above).
4. The sound wait goes down by 1 if above 0.
5. In standing or stop_pause: if the look is not the standing look, not one of the idle looks
   (look_1 .. 13, hurt_*, sick_look) and not sick_start before standing_sick, the standing look
   starts: phase 0, queue emptied (for standing_sick: sick_start at phase 0 with standing_sick
   queued). So a character that comes back to standing from landing or getting_up shows the
   standing look at phase 0 on the second row in standing.
   Except for weapon and put_away, which instead do this (and nothing of the above):
   - weapon, with an empty queue: if its phase is 32768, put_away is queued; else if the phase
     is less than 1820 away from 32768, it becomes 32768; else phase = (phase * 45875) / 65536
     (rounded down) + 9830. So the held weapon eases to the middle, one step a frame.
   - put_away: when its phase is 65536 or more and the queue is empty, the standing look is
     queued. It takes over in the next frame with the whole frame's time (t = 1310), so the
     standing look starts at phase 839 for standing.
After the rest of the behaviour step: a character whose walk ends in this step (walking to
standing or stop_pause) gets its standing look at once (phase 0, as in step 5), so the first row
in standing already shows it. A character whose state goes from shot_done to standing or
stop_pause gets the weapon look with phase = its aim (0 straight down, 32768 level, 65536
straight up; 06). Example (z004, aim 32768): first standing row F shows weapon at 32768; row F+1
has put_away queued; row F+2 shows put_away at 0, then +3275 a row; row F+23 has passed 65536 and
the standing look is queued; row F+24 shows standing at 839. In the cases weapon and put_away
show as "other" with phase 0.

Recorded: the idle draws of the 13 runs of 4f (2 draws each, 3 for the sick one in z005), exact
in their frames and values, also those of characters outside the runs.

Not covered here (open): the weapon look after aiming without a shot, and the looks of the
turn's winners and of team-wide looks, which have no idle draws. In the cases these show as
"other".

### Characters outside the run

Characters not in a run still make their idle draws. A case gives each of them as `u<i>_`
columns, in the behaviour order: `u<i>_before` (the number of the run's characters whose
behaviour steps come before its own), `u<i>_state`, `u<i>_health`, `u<i>_sick_dose` and the look
columns below. They stand the whole run; their behaviour step is the look part above.

### Columns (05)

Per character `c<k>_` and per outside character `u<i>_`: `look` (the word of the table, or
`other`), `look_phase` (0 for other), `look_next` (the first look of the queue, or `other`),
`look_wait`, `look_hurt`, `c<k>_sound_wait` and `c<k>_sick_dose`. The first row gives the start
values; the later rows are predicted.

## Rules with no recorded case

- The knock percentage for movers that have the turn after rope_fall (100 % in every recorded game: no effect).
- Characters in the jumping or roping groups being run into: an option, off in every recorded game.
- An exchange of speeds when the struck character is jumping, falling or in the tumbling group.
  This cannot happen with the recorded settings, because only solid characters are ever struck.
- The state outside milestone 2 that takes only pushes and ignores contacts.
- More than one character dying in the same settle: the next one waits for a new settle. Recorded
  only as single deaths separated by settles.
- A projectile touching a dying or drowning character.
- Several things reached by one blast: each body handles the blast on its own, in this order
  (projectiles in their movement order, then characters in team and number order), and sees what the
  ones before it left. In milestone 2 this matters only for the order of state changes (above);
  a blast never sets off another blast in the same frame here (one projectile, one death at a
  time).
