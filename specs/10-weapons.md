# 10 Weapons as building blocks (milestone 4)

This file builds the weapons from a few blocks instead of describing each weapon on its own. Each
block says how the weapon is used, how its body flies, what a contact does to it, what sets it off,
what comes out, and what it does to the turn. Every weapon then has one record (end of the file)
whose values pick and tune the blocks. Where a rule is the same as for the launcher (06), the blast
(07) or the characters (02, 08), this file names the place instead of repeating it.

Weapon names here are our own. Every record value is that of the standard settings. Rules
marked "not checked on recordings" are not yet confirmed by cases and may change.

## The weapons, most used first

The weapons the recorded rope games use, most used first. "Block" is where the rules are; "own
spec later" means the weapon has behaviour of its own that no block covers.

| rank | weapon (our name) | block |
|---|---|---|
| 1 | rope | 04 (done) |
| 2 | twin gun (two straight shots a turn) | own spec later |
| 3 | pick character (turn tool) | 09 (not a body) |
| 4 | jump-to (puts the character on a chosen spot) | own spec later |
| 5 | arrow | own spec later |
| 6 | bouncer | block B, this file |
| 7 | beam (a placed piece of land) | own spec later |
| 8 | thruster | own spec later |
| 9 | light gravity | 09 part 2b (done: the gravity rule) |
| 10 | dropped charge (dropped, fuse, no bounce setting) | block B with its record (part 2) |
| 11 | swing (close hit, angled) | own spec later |
| 12 | launcher | 06, 07 (done) |
| 13 | uppercut (close hit) | own spec later |
| 14 | trap (lies still, goes off when someone comes near) | own spec later |
| 15 | chop (close hit) | own spec later |
| 16 | big bouncer (bouncer with a rest time) | block B with its record (part 2) |
| 17 | walker (walks and jumps by itself, set off by a key) | own spec later |
| 18 | pass (ends the turn) | 09 |
| 19 | rapid gun | own spec later |
| 20 | small splitter (bouncer that breaks into pieces; the count is a setting) | block B plus pieces (part 2) |
| 21 | lobber (launcher that breaks into pieces) | 06 plus pieces (part 2) |
| 22 | seeker, flying | own spec later |
| 23 | cutter (digs sideways) | own spec later |
| 24 | beam pack | with the beam, later |
| 25 | fire bottle (launcher-like, leaves flames) | own spec later (flames) |
| 26 | fire strike | own spec later |
| 27 | splitter-5 (bouncer that breaks into 5 pieces) | block B plus pieces (part 2) |

Weapons used fewer times than these (other strikes, other walkers, the split-on-key bouncer and
the rest) are open: they come after the list above.

The games that matter first (rope to a pickup, then a weapon from the rope) use, from this
list: the launcher, the bouncer, small splitter, splitter-5, the dropped charge, the trap, the walker,
the big bouncer and the fire bottle, and one rarer walker.

## The wait in after_shot, for every weapon

After a weapon is used the character is in after_shot (08, "The end of the shot states"). Each
weapon has a fixed wait n: after_shot lasts n + 1 rows, then `shot_done` 1 row, then aiming or
standing as 08 says. The waits are part of each weapon's record:

| weapon | wait n | after_shot rows |
|---|---|---|
| launcher, lobber, seeking shot, flying seeker, arrow, rapid gun, launched walker | 0 | 1 |
| bouncer, small splitter, splitter-5, big bouncer, fire bottle, split-on-key bouncer | 5 | 6 |
| twin gun | 10 | 11 |
| small gun, quick gun | 2 | 3 |
| every dropped weapon: dropped charge, urn, trap, walker, flying walker, rarer walker, herd walker, splitting walker | 5 | 6 |
| bomb strike, fire strike, letter strike, bouncing strike, flock strike | 0 | 1 |
| swing | 25 | 26 |
| uppercut | see below | |
| chop, cutter, borer, and the tools (pick character, jump-to, beam, beam pack, thruster, glider, spring rope, light gravity, pass, doubled damage, hiding, box view) | 0 | 1 |

- The uppercut has no fixed count: its after_shot lasts until its picture sequence has run to its
  end, and then 1 row more. The pictures are not given as rules; the cases give the state on
  every row.
- After the herd walker's drop the character goes from after_shot straight to standing, with no
  `shot_done` row (not checked on recordings).
- Recorded: the bouncer's 6 rows in all 28 runs of 4a-bouncer; the swing's 26 (05, the values seen
  in the recordings); the launcher's 1 row in 513 shots (08). The other rows are not checked on
  recordings.

## Block B: the bouncer (thrown, bounces, goes off on its fuse)

The bouncer is thrown like the launcher's projectile, but it does not go off when it touches
something: it bounces, rolls and lies still, and goes off when its fuse runs out. Wind does not
move it. Its fuse and its floor bounce are set before the throw.

### The two settings

Each character carries two settings for this kind of weapon:
- the fuse setting: 1, 2, 3, 4 or 5 seconds, kept as s = 0 .. 4 (the seconds minus 1);
- the bounce setting: low or high.

The fuse keys 1 to 5 set the fuse setting to that many seconds; the bounce keys set low or high.
The settings are copied into the body when it is thrown and never change it afterwards. Which
states accept these keys, and the values at the start of a game, are not checked on recordings;
the cases give the settings on every row (see "Columns" below).

### Aiming, charging, firing

As the launcher (06, "Aiming" and "Charging and firing"): the same aim range and aim steps, the
same charge step, and full power fires by itself.

### The start of the flight

From the ground: as 06 "The start of the flight (from the ground)", with one change: there is no
muzzle distance. The body starts at the character's own position (x, y); its speed is the
launcher's: vx = mul(S, P) * 24, vy = mul(C, P) * 24.

From the rope (other states outside milestone 2 as for the launcher, not recorded): as 06 "The start of the
flight (from the rope)", with the same change: steps 1 to 3 as there, and then the start position
is the character's own (x, y), not 14 px along the direction; the start speed is mul(ux, P) * 24,
mul(uy, P) * 24 as there.

At the start: the fuse clock = (s + 1) * 1000 (ms); the floor bounce of the body = 19660 (0.3) for
low, 39321 (0.6) for high; the "in water" flag 0; the resting mark 0.

If the start position is blocked for its outline, what happens is open (not checked on
recordings).

### The body's values

| name | value | meaning |
|---|---|---|
| gravity | the world's gravity (15728) | the record's gravity share is 100 % |
| wind | none | the record's wind share is 0 %: no wind, no wind test |
| air keep | 65536 | the record's air share is 100 %: the speed is not damped in the air |
| wall bounce | 39321 | the speed kept, reversed, at a side contact |
| floor bounce | 19660 or 39321 | from the bounce setting (above) |
| friction | 62914 | the record's friction share (100 %) times the world friction (96 %): ((96 * 100 / 100) * 65536) / 100, divisions toward zero |
| stop threshold | the world's (26214) | 02 |
| speed cap | the world's (`speed_cap`) | 02 |
| outline | the launcher's, 7 by 5 pixels | 06, "The projectile's outline" |

### The physics pass

The bouncer's physics pass is the character pass of 02 ("The pass, step by step"), step for step,
with these values:
1. Resting skip: as 02 step 1, with the bouncer's own place in the movement order. A bouncer lying
   still looks at the world again only once every 13 frames.
2. Flags cleared: as 02.
3. Water or gravity: in the water, the projectile's water step of 06 (step 1, skim included).
   In the air, the gravity step of 02 (both speeds 0 and the outline blocked one pixel lower: no
   gravity; otherwise vy = vy + gravity). There is no wind step and no air damping (air keep
   65536).
4. The move: the sweep of 02, with the bouncer's outline tested against the land and the
   characters as in 06 ("The projectile's outline": a character that already overlaps the outline
   at the start of a sweep is ignored for that sweep). At most two contacts. Each contact gets the
   bouncer's response, below.
5. Kill line, 6. speed cap, 7. support check, 8. resting mark: as 02.

### The bouncer's contact response

Unlike the launcher's projectile, a contact never spends the bouncer, with land or with a
character. It gets the plain rebound of 02 with its own values and without the step over the
edge:
- Top or bottom face: vx = mul(vx, friction); vy = -(mul(vy, floor bounce)).
- Left or right face: vx = -(mul(vx, wall bounce)); vy = mul(vy, friction). (No 1 px step up or
  down is tried: that is a character's rule only.)
- Afterwards, always: if abs(vx) + abs(vy) < stop threshold, both speeds become 0.

The character it touches gets nothing from the contact (as 06): no speed, no state change.

The bouncer comes to rest as a character does (02, "Coming to rest"): the speeds are 0 and the
support check finds land one pixel below. Its fuse runs on while it rests.

### The behaviour step: the fuse

As 06 "The behaviour step of the projectile", steps 1 to 4, with the bouncer's fuse clock:
1. Fuse: if the clock is not 0 and the body is not in the water, it goes down by 20; at 0 or
   below it becomes 0. If the clock was already 0, the body is spent now.
2. Far off the side, 3. under the kill line (removed, no blast): as 06.
4. Spent: it goes off at its position and is removed.

So a fuse clock F = (s + 1) * 1000 gives F / 20 frames of countdown and the blast in the next behaviour step.
From the ground the body is made in the character's behaviour step, so its first behaviour step
is in the next frame: the blast is F / 20 + 1 frames after the throw frame. From the rope it is
made in the input part, and its first behaviour step is in the throw frame (06): the blast is
F / 20 frames after the throw frame. (The rope case is the launcher's rule carried over; not
checked on recordings for this body.)

Nothing goes off under water: as 06. A bouncer that reaches the water stops its fuse and sinks
to the kill line, where it is removed without a blast.

### What comes out: the blast

The blast of 07 with: damage D = 50, push strength S = 100, damage spread 0 %, height offset 10.
The blast point is the body's position moved down by the height offset: by 10 * 50 / 200 = 2
whole pixels (the division toward zero first, then times 65536), so (x, y + 131072). Everything
else (the hole, the damage and push on each character, the rope's reach) is 07 unchanged.

### In the turn

As the launcher: it is used once, it ends the attack and starts the retreat time (09), and it can
be thrown from the rope. The bouncer's flight does not stop the turn clock or the retreat; how
the end of the turn waits for a bouncer that is still flying or lying is 09's settling rule (open
for this body: not checked on recordings).

### Random draws

None changes a bouncer run, so the cases carry no generator. For later: the body draws twice in
each behaviour step while it is moving and not in the water (as 06), and once at each bottom-face
contact (a chance of a sideways turn that is 0 % for this weapon, so the draw never changes
anything), and once when its fuse first falls below 800 (Block P, "The fuse warning"). The blast
draws as 07 (order: Block P, "What goes off").

### Open (not chased)

- Which other kinds of bodies (outside milestone 2) stop or bounce the bouncer. Its collision set
  differs from the launcher's projectile in one kind of thing. Cases leave out throws that come
  near any object, as 06 does.
- A moving character running into a lying bouncer: assumed to pass through it (characters do not
  test bodies of this kind); not checked on recordings.
- A start position that is blocked.
- Which states accept the fuse and bounce keys, and the settings at the start of a game.

### Columns the cases need (group 4a-bouncer)

Header keys: as the shot runs (05, "Shot runs"), nothing new.

Character columns, new:

| column | spec term | type | kind |
|---|---|---|---|
| fuse_setting | the fuse setting s (0 .. 4: seconds minus 1) | integer | given |
| bounce_high | the bounce setting: 0 low, 1 high | 0/1 | given |

The `weapon` column gains the word `bouncer`.

Body columns: the projectile columns of 05 (`p_on`, `p_x`, `p_y`, `p_vx`, `p_vy`, `p_in_water`,
`p_fuse`, `p_mid_x`, `p_mid_y`, `blast`) plus:

| column | spec term | type | kind |
|---|---|---|---|
| p_kind | `launcher` or `bouncer` | word | carried |
| p_floor_bounce | the body's floor bounce (19660 or 39321) | fx | carried |
| p_resting | its resting mark (02 step 8) | 0/1 | carried |
| p_list_index | its place in the movement order at the start of the frame (as `list_index`) | integer | carried |
| p_contacts | contacts handled in this frame's physics pass (0, 1, 2) | integer | compared |

The runs: one bouncer thrown (from the ground or from the rope), every frame to its blast and
until every character has settled, as the shot runs. Cases with another kind of body near the
path are left out.

## Block G: shots without flight (the twin gun)

The twin gun fires a straight line that reaches its end at once: no body flies. A use has two
shots; between them the character may move, turn and aim again. Each shot that meets land or a
character cuts a small hole and pushes and hurts the characters near the meeting point.

### Using it

- Aiming: as the launcher (06, "Aiming"), the full aim range, steps of 512.
- The fire key does not charge. A press in a state that can fire (aiming, standing, walking, as
  for the launcher) puts the character in firing at once, with the power 0.
- Firing lasts 45 frames: a wait of 20 frames, then one of 25. The shot goes out in the
  character's behaviour step of the last firing frame (frame E + 45 when the press is in frame E).
  The character's `clock_kind` is `gun_wait` for the first part and `gun_fire` for the second.
  The press sets `clock` to 20; each firing behaviour step, from the press frame on, reads it and
  lowers it by one, so it ends frame E at 19 and frame E + 19 at 0. In frame E + 20 it reads 0:
  the second part starts with 25, lowered at once to 24. It ends frame E + 44 at 0, and in frame
  E + 45 it reads 0 and the shot goes out.
- In the shot's frame the state becomes after_shot with a clock of 10, read and lowered in each
  later behaviour step; in the step that reads 0 (11 frames on) it becomes shot_done, and one
  frame later the use ends: 12 frames after the shot.
- After the first shot the character goes to aiming (not standing) and keeps the weapon; after
  the second it stands, the weapon is put away and the retreat starts (09), as after a launcher
  shot.
- Recorded: press to shot 45 frames in 143 of 152 uses (the others had the turn interrupted),
  shot to the end of the use 12 frames in 140 of 145. The split 20 + 25 and 11 + 1 is not checked on
  recordings.

Between the two shots the turn behaves as after any hit on a bystander (09 part 4, "the damage
pause"): the turn clock stays stopped from the press until the world is still and the damage has
been dealt with, then it runs again and the character is free to walk, jump, turn and aim for the
second shot. A shot that hurts the shooter itself ends the turn (09 part 2).

### The line

At the shot, with the character at (x, y), facing f and aim A:
1. The direction angle a as for the launcher (06, "The start of the flight (from the ground)",
   step 1); the step (dx, dy) = (sin a, cos a): one pixel along the line per step.
2. The start is the character's own position (x, y): no muzzle distance.
3. **Bodies.** Let (px, py) = the start's pixel, made a 16.16 value again (px * 65536, py * 65536).
   For every character other than the shooter (and the other bodies, below), in the order of the
   movement order: rx = its x - px * 65536, ry = its y - py * 65536, along = mul(rx, dx) +
   mul(ry, dy), across = abs(mul(ry, dx) - mul(rx, dy)). It is a candidate when along > 655360
   (more than 10 px ahead) and across < 1048576 (16 px). Its distance is t = along / 65536
   (rounded down). The nearest candidate wins: one whose t is not smaller than the best so far
   (which starts at the range, 32767) is passed over, so of equal distances the first one wins.
4. **Land.** From the start (the full 16.16 position, not its pixel), step k = 0, 1, 2, .. up to
   the range: if the pixel of the point is solid land (01) the land is met at t = k; otherwise
   the point moves by (dx, dy).
5. The land wins when it is met at a smaller t than the body; with an equal t the body wins.
6. The meeting point is (x + dx * t, y + dy * t) (ordinary integer products). If nothing is met
   within the range, the shot does nothing.

### What the shot does at the meeting point

In this order, in the same behaviour step:
1. **The hole**: 07's hole with D = 25 at the meeting point (radius 24, the carvable rectangle
   kept), whether land or a character was met. Under doubled damage the hole is 09's (07's
   formula applied to m * D; not checked on recordings for this weapon).
2. **The hit box**: every character (the shooter too) whose position is inside the square of
   half side 25 px around the meeting point: abs(its x - mx) < 1638400 and abs(its y - my) <
   1638400 (strict). For each, in the movement order:
   - d = (abs(dx') + abs(dy')) / 65536 - 4, where (dx', dy') is the distance from the meeting
     point to the character (rounded down); if d < 4 then d = 0;
   - the damage is (50 - d) * 25 / 50 (rounded toward zero);
   - the push is pushx = (100 * dx) / 30, pushy = (100 * dy) / 30 (integer divisions toward
     zero, with the line's step (dx, dy)); for the shooter itself the push is reversed;
   - the push is added to the character's speed (as 07's push), the state becomes tumbling (03),
     and the damage is taken as a blast's damage is (07, 08 "When health is subtracted").
   A character hit once in a frame ignores a second hit in the same frame. A character that is
   dying, drowning or already gone is not touched.
3. The character moves with its new speed from the next frame's physics pass on, exactly as after
   a blast (08).

The box size is the larger of 16 px and the damage (25) times the world's damage factor (1;
2 with doubled damage, 09 part 2b). With doubled damage the box grows to 50 px, and the
character loses m times the damage above, as for every hit (09, "Doubled damage"). Not checked
on recordings.

### Random draws

None changes a twin-gun run (the aim jitter, the damage spread and the line's spread are 0 for
this weapon), so the cases carry no generator. For later, per shot: one draw for the aim jitter,
one for the line's spread, one for the damage spread, two more when nothing is met, and the
hurt characters' sounds and visual effects (as 07).

### Open (not chased)

- Other kinds of bodies on the line or in the box (outside milestone 2; a trap counts within 8 px
  across, not 16). Cases leave out shots near any object.
- Hits on a character on the rope or another tool: its damage and state differ (not checked on
  recordings); left out.
- Friendly-fire settings other than the standard ones; the turn running out between the shots.

### Columns the cases need (group 4b-twin-gun)

- `weapon` gains `twin_gun`; `clock_kind` gains `gun_wait` and `gun_fire`.
- Character column `gun_shots_left`: shots left in this use (2 at the select, then 1, then 0);
  carried.
- Row columns, compared on the shot's row (0 elsewhere): `shot` (1 on the row after the frame in
  which a shot went out, as `blast`), `shot_met` (0 nothing, 1 land, 2 a character), `shot_x`, `shot_y` (the meeting
  point, fx).
- The turn-flow columns of 3a (`paused`, the clocks) for the wait between the shots.
- Runs: one use, both shots, every frame until the second use ends and every character has
  settled; the land compared after each shot frame, as after a blast.

## Block A: the arrow

The arrow flies in a straight line at a fixed speed, stops at the first thing it meets, hurts and
pushes a character it meets, and sticks in the land as a new piece of land. A use has two shots,
with the same freedom between them as the twin gun.

### Using it

- Aiming: steps of 512, the aim kept within 16384 .. 49152 (05 `o<j>_aim_low/high`); not
  charged.
- The press puts the character in firing; the arrow is made in the character's behaviour step of
  the next frame (E + 1 for a press in frame E). Then after_shot for one frame and shot_done, so the
  use ends 2 frames after the shot. Recorded: press to shot 1 frame in 14 of 15 uses, shot to the
  end of the use 2 frames in 14 of 15.
- Two shots a use; between them as the twin gun (Block G): the
  character may move and aim again, after the second the retreat starts. The wait between them is
  not checked on recordings for this weapon.

### The start

With the character at (x, y), facing f and aim A: the angle a and (S, C) as for the launcher (06,
steps 1 and 2). The arrow starts at (x + 6 * S, y + 6 * C) with the speed (20 * S, 20 * C)
(ordinary integer products): 20 px a frame along the aim, whatever the power.

In the frame it is made, before it ever moves:
1. If its turned outline (below) at the start lies on land, the arrow hits its own shooter
   ("The hit", below) and is removed.
2. Else, if its turned outline there covers any other body, that body is hit and the arrow is
   removed.
3. Else, if its single pixel is blocked, it is removed without a hit; otherwise it flies.

### Its outlines

- For the move, the arrow is a single pixel: its anchor pixel (pixel of x, pixel of y).
- For the hit tests of its behaviour step it has a turned outline, one of 32, picked by the angle
  of its flight: the angle of (vx, -vy) as a fraction of a turn (65536 a turn), divided by 2048
  (rounded down). The 32 outlines and the angle's exact arithmetic are open (see "Open"); the
  cases give the outline index on every row (`p_turn`).

### The physics pass

02's pass with the single-pixel outline, with no gravity (the record's gravity share is 0) and no
wind, no damping, no friction and no bounce. A contact spends it as 06 "Contact" does the
launcher's projectile: its speed is kept, the rest of the frame share is swept, and it never moves
again. Water: the projectile's water step of 06.

Gravity starts once, for good: in the behaviour step, if the arrow is more than 64 px beyond either
side of the map (x < -64 px or x > land_width + 64 px), or if vx is 0 and it is above -2048 px
(y < -2048 px), its gravity becomes twice the world's from then on.

### The behaviour step

In this order:
1. The gravity start above.
2. Far off the side (as 06 step 2): spent, with no hit.
3. Under the kill line: removed, no hit.
4. In the water: the first behaviour step in the water makes it meet nothing from then on (it
   sinks to the kill line and is removed there).
5. Still flying (not spent, not sunk): its turned outline at its position is tested first
   against every body but the land, then against the land alone. Whatever it covers is hit (a
   body first) and the arrow is removed, with the land case below. If nothing is covered but its
   single pixel is blocked, it is removed with no hit.
6. Spent by a contact in the physics pass: if the contact was with land, a body under its turned
   outline is hit instead; if there is none, the arrow becomes land (below). Either way it is
   removed.

### The hit

On a character (the shooter too): a push of (vx / 4, vy / 4) (integer division toward zero; the
arrow's speed at that moment), reversed for the shooter; the push is added to its speed, the
state becomes blown (03), and it loses 15 health, times the damage factor m of 09 ("Doubled
damage"; not checked on recordings), taken as a blast's (07, 08). A character hit once in a frame
ignores a second hit in that frame. Other kinds of bodies: open.

### Becoming land

The arrow's picture for its turn is added to the land at its pixel: every pixel of that picture
that is not empty becomes solid land, centred on the arrow's pixel, clipped to the map. The 32
pictures are open (see "Open"); the cases give the land after each such frame (given, never
compared). Where no land change is given (play outside the cases), our own shape is used: a 3 by 3
box of land centred on the arrow's pixel.

### Random draws

None changes an arrow run. For later: one draw at the fire press (as 06); the dirt, sounds and
visual effects draw from the other generator.

### Open (not chased)

- The 32 turned outlines and the 32 pictures that become land are not given as rules here;
  until that is decided, the cases give the outline index (`p_turn`),
  which body was hit, and the land after each frame in which an arrow became land.
- The exact arctangent behind the turn index (the cases give the index).
- Hits on other kinds of bodies; the wait between the two shots; hits on a character on the rope.

### Columns the cases need (group 4c-arrow)

- `weapon` gains `arrow`; `p_kind` gains `arrow`.
- Projectile columns of 05 plus `p_turn` (the outline index 0 .. 31, given), `p_gravity` (the
  arrow's gravity: 0 or twice the world's, carried), `p_spent` (0/1, carried).
- `hit_body` on the row of a hit: 0 none, k + 1 for character k, -1 another kind of body (compared).
- `gun_shots_left` (Block G) reused for the two shots.
- The land after each frame in which an arrow became land, given (as the land after a blast is
  compared, but given here, because the pictures are not given as rules).

## Block T: simple tools without a blast (pick character, jump-to, beam)

These three use no body and make no blast. Each needs only the character, a key, and (for
jump-to and the beam) a target point that is put down before the fire key.

### The target point

Jump-to and the beam use a target point: the case gives it as an input on the row where it is
put down (`in_target_x`, `in_target_y`, whole pixels). A fire key with no target
point put down does nothing (a sound only; the weapon is not used).

### Pick character

- The fire key uses it at once: `weapon_in_use` is 1 for 3 frames, the turn clock stops for those
  frames and then runs again. The turn does not end and the attack is not used up. At the end of
  the use the character holds the weapon the game gives (09 part 2, "The weapon at the turn
  start"). Recorded: use length 3 frames in every pick in the traces seen.
- After it, each "next character" event (`in_next_character`) gives the turn to the next
  character of the same team that still has health, in the team's fixed order, wrapping from the
  last to the first: the character that had the turn loses it (as at a turn end: no turn, weapons
  off, `weapon` none), the new one gets it (as at a turn start: has the turn, weapons on, the
  weapon the game gives). As many times as the turn's time allows. Recorded: the switches came 2
  to 22 frames apart.
- It stops working once the character with the turn moves or any other key is used.
- The character the turn ends with becomes its team's current character: the team's next turn
  goes to the one after it (09 part 3).
- Not checked on recordings: whether an event before the use does anything.

### Jump-to

1. When the target point is put down, it is moved to a nearby place where the character's
   outline (01) is free; the search is open (see below), the case gives the corrected point
   (`target_x`, `target_y`, given). A point at or below the kill line, or with no free place
   near, is refused (a sound; no target).
2. The fire key (with a target) checks it again; refused: a sound, nothing used.
3. Firing: the character is in firing for 21 frames (recorded once; a record value, measured by
   the cases), then the target is checked a last time; refused: the use is given back and the
   character goes back to aiming.
4. Then the jump-to state, 101 frames: a progress value starts at 0 and grows by 655 a frame. In
   the frame it passes 32768 (the 51st) the character is put at the target point (its speed
   unchanged, 0), and the landing check of 03 runs there. In the frame it reaches 65536 (the
   101st) the character stands.
5. Then the use ends; the weapon is put away and the turn ends with no retreat (the retreat length
   is set to 0 when it fires). Recorded once: press to the end of the use 122 frames (21 + 101).

### The beam (short and long)

1. The target point is the centre of the beam's picture (one of 19: two lengths, turned); the
   picture is chosen before the fire key (`beam_shape`, given input, 0 .. 18).
2. The beam fits when every non-empty pixel of its picture (top left at the target minus half the
   picture's width and height) is inside the map, its bottom row is at or above the water line,
   the target is within the beam range (`beam_range`, px) of the character (abs(dx) + abs(dy),
   0 = any),
   and none of its pixels is on land or inside any body. A fire key with a beam that does not fit
   does nothing (a sound).
3. Fitting: 3 frames after the press the beam's pixels become land, the use ends, the weapon is
   put away and the retreat starts (09). Recorded: 3 frames and the retreat, every use seen.

### Open (not chased)

- The free-place search of jump-to (it tries a fixed list of offsets, nearest first); the cases
  give the corrected target.
- The 19 beam pictures are not given as rules; as for the arrow, the cases give the land
  after the beam frame (given, never compared), and whether it fitted. Where no land change is
  given, our own shape is used: a band 8 px thick and 64 px long (the short beam 32 px), centred
  on the target point along the beam's angle (every pixel whose centre lies within 4 px of the
  band's middle line and within half the length along it).
- These tools from the rope or in the air.

### Columns the cases need (group 4d-tools)

- `weapon` gains `pick`, `jump_to`, `beam`; `state` gains `jumping_to` (the 101 frames).
- Header key `beam_range` (px, abs(dx) + abs(dy) from the character; 0 = any).
- Input columns `in_target_x`, `in_target_y` (pixels; 0 with no new target), `in_next_character`
  (0/1), `beam_shape`.
- Given columns `target_x`, `target_y` (the corrected target, 0 with none).
- Carried column `jump_progress` (0 .. 65536+).
- The 3a turn columns (`turn_character` and the turn flags) for the pick.
- The land after a beam frame, given.

## Block M: the movement tools (thruster, glider, spring rope)

Three tools put the character in a movement state of its own. Each uses the character's physics
pass of 02 (or of 04 for the spring rope) with a few changes, and the keys act in the behaviour
step. They do not end the turn by themselves.

### The thruster

- **Start.** The fire key with the thruster selected (standing or aiming): firing for 21 frames
  with no control, then the state `thruster`. Fuel at the start: the settings' fuel value times
  65536 (`thrust_fuel_start`; 30 in the standard settings, 194 in the settings of the two hand-flown flights below; 0 = never runs out).
- **Each frame:**
  1. The physics pass of 02, "Any other state" (gravity, the move, the plain rebound with the 1 px
     step over an edge, facing). Fall hurt is tracked as there.
  2. In the behaviour step, the keys (left and right together cancel): left or right adds
     -T / 2 or +T / 2 to vx and makes it the facing; up adds -T to vy. T = gravity * 5 / 3
     (rounded down: 26213 for the standard gravity). Down does nothing.
  3. vx and vy are each clamped to plus or minus `thrust_speed_cap` (327680, 5 px; 0 = no clamp).
  4. Fuel: two counters (side and up) each go up by 19660 in a frame where their key acts (at most
     65536); the fuel goes down by (side + up) / 10 (rounded down); then each counter goes down by
     6553 (at least 0). Fuel below 1 ends the thruster: standing. ("1" is one unit of the 16.16
     value, not 1.0: the thruster runs until the fuel is 0 or less.)
- **Ends.** The jump key (not the fire key; corrected 2026-12-18): vx = 0, vy kept, and the
  state becomes standing. (This holds with the setting every recorded game has; with the other
  value it would be falling while the character moves, standing otherwise: not recorded.) The rest
  of that frame then runs from standing as 03 says: a character in the air finds no floor and
  falls; with left or right held it walks, and a walk that finds no floor is a walk-off (03), where
  the spring rope can attach in that same frame ("The spring rope", "Attaching"). The turn's or the
  retreat's end: state falling, speeds kept. A blast: as 07.
- **The fire key** while thrusting uses the selected weapon from the thruster (open, as below); it
  does not end the thruster.
- Recorded: the jump-key end in 5 runs (four in the air, then falling with vx 0; one at rest,
  standing), and one thruster end followed by a walk-off onto the spring rope in the same frame.
- **Kicking a resting character.** Moving into a resting character from more than 8 px below it
  and more steeply than 45 degrees (abs(dx) < dy): that character gets vy = the thruster's vy,
  vx = 0, state tumbling, and the thruster passes on without a contact. Other contacts with a
  character: the plain rebound.
- Recorded: every thruster frame of two hand-flown flights (about 3,000 frames) exact with these
  rules, apart from frames near land changed by blasts.

### The glider

- **Opening by the fire key.** The fire key with the glider selected and weapons on, in crouch,
  jumping, landing, falling or stop_pause (the states where the fire key uses a weapon in the
  air). Not in rope_fall: there the fire key shoots the rope again (04). Recorded: one opening
  from landing.
- **Opening by itself.** It happens at 03's fall check (the step that turns a fast jumper into
  tumbling), before that check's own change. The check applies to a character in uppercut,
  jumping, falling or sliding whose vy at the frame's start is at least 524288 (8 px). If that
  character has the turn and the glider selected, the glider opens there instead of the tumble.
  The angle is not reset (it goes on as it was), and the rest of the frame runs in the state
  `glider`: the glider keys of the behaviour step already act in the opening frame. Otherwise the
  tumble of 03 happens as before. Recorded: 9 runs show the angle going on and the keys acting in
  the opening frame (corrected 2026-12-18).
- Either opening selects the weapon held before the glider (it must be selected again to open it
  again).
- **Each frame (state `glider`):** 02's pass with these changes in step 3 (the gravity step):
  after vy = vy + gravity, the wind: if the outline is free one pixel downwind (to the right for
  a wind > 0, else to the left), vx = vx + wind (the full wind: the record's wind share 100 %);
  then vx = mul(vx, 52428), vy = mul(vy, 52428) (air keep 0.8). Contacts follow the landing group
  of 02 (as a jump: the floor lands it, the head stops it, a side lands it when it stands and is
  not rising faster than 1 px a frame), with the 1 px step over an edge kept.
- **Keys**, after the frame's move (in the behaviour step): vx += (right - left) * G, vy +=
  (down - up) * G, G = gravity / 2 (7864). Opposite keys cancel.
- **Ends.**
  - Not moving: standing (or the landing of 03).
  - A landing straight from the glider is always `land_gentle`, at any speed. The short or long
    choice of 03 by speed does not apply to it.
  - The turn's end: standing.
  - The jump key (not the fire key; corrected 2026-12-18): falling (closed) while the character
    moves, standing otherwise; speeds kept.
- Recorded: 16 flights, 948 frames exact (one wind value); every landing from the glider in the
  cases (10 runs) is `land_gentle`; 2 runs end it with the jump key.

### The spring rope

- **Attaching.** It is checked in the frame in which a walking character with it selected finds no
  floor (03, walking off an edge), at the character's position (x, y) in that frame (the walk-off
  point).
  1. The drop: from y, step down 6 px at a time (y' = y + 6 px, y + 12 px, ...) until either y'
     reaches the water line (then the bottom is the water line) or the character's outline (01) at
     (x, y') touches land; in that case step back up 1 px at a time, at most 5 times, stopping at
     the first place where the outline is free: the bottom is the last y' reached. drop = bottom - y.
  2. The fall-hurt height h: start with h = 0 and v = the character's vy at that moment (0 after
     a plain walk-off); repeat h = h + v, v = v + gravity, until v is at least 8 px (524288) minus
     the gravity. (For the standard gravity and a walk-off: the height a body falls from rest
     before its speed reaches 8 px a frame.)
  3. It attaches when drop >= h - 6 px; otherwise the character walks off as usual.
  4. On attaching: the fixed end (the anchor) is the walk-off point (x, y) itself; the character is
     put 12 px straight below it, at (x, y + 12 px), with its speeds left as they are (both 0 after
     a plain walk-off); the rope's length is 12 px, straight down. The rest length is floor(drop * 57344 / 65536) - 50 px (whole 16.16 values).
     The swing then comes from the keys and the spring alone; it starts straight below the anchor.
  The cases still give `spring_rest` on every row.
- **Each frame (state `spring_rope`):** the rope physics of 04 ("The physics pass on the rope"),
  with damping 65208 and ascent gate 30146. Before it, in the behaviour step:
  1. the push flag (04) is cleared; left or right (opposite keys cancel): vx += -3276 or +3276,
     and the push flag is set; up or down: the spring speed v -= 3276 or += 3276;
  2. v += (rest - length) / 300, clamped to plus or minus 4 px;
  3. the length becomes length + v when that is allowed (04, "Setting the length to L'"); if not,
     v = v * -3 / 5;
  4. v = mul(v, 65208).
  In the attach frame only the spring step runs, from the spring speed the last use left.
- The push flag acts in 04's physics pass as on the rope (the doubled speed after a hit; built,
  hardly tested: not seen on recordings). Recorded: `push` 1 with left or right held, 3 runs.
- **Ends.** The jump key (not the fire key; corrected 2026-12-18): vy += v, and the state becomes
  rope_fall (04), the character flying on from there.
- **The attach from the thruster.** When the thruster ends with the jump key while left or right
  is held and the spring rope is selected, the walk in that same frame can walk off and attach:
  the ordinary walk-off rule of "Attaching", nothing else. Recorded: one run.
- Recorded: one whole race on it, every frame exact; 37 attaches and 37 releases exact; the
  jump-key end and rope_fall in 4 runs.

### Open (not chased)

- The thruster's end on the ground by itself; thrusting into a moving character; the fire key on
  these tools (weapons used from them: 04's rule for the launcher, Block B for the bouncer).
- The glider with a wind to the left (only one wind recorded); the spring rope's contacts while
  stretched.

### Columns the cases need (group 4e-movement)

- `weapon` gains `thruster`, `glider`, `spring_rope`; `state` gains `thruster`, `glider`,
  `spring_rope`.
- Header keys `thrust_fuel_start`, `thrust_speed_cap`, `glider_wind_share` (100).
- Carried columns `thrust_fuel`, `thrust_side`, `thrust_up` (the two counters), `spring_v`; given
  `spring_rest` from the attach row.
- The rope columns of 04 while on the spring rope.
- These runs bring back the 1g turns left out for these three tools.

## Block P: pieces, and the other thrown and dropped bodies

These weapons are bodies of Block B (the bouncer) or of 06 (the launcher's projectile) with other
record values (table "Records"), plus pieces: small bodies that some of them throw out when they go
off. Listed bounciest first.

The draw counts of this block are described for information only; they are not compared and need
not be matched (05, "What is compared"). Where pieces start is given by the case.

### Starting a dropped body

A dropped body (the dropped charge, the urn) starts at the character's position with the speed of
a fixed throw: angle a = 26214 (facing right) or 39322 (facing left) in 06's sense (the record's
144 and 216 degrees, halved), power P = 3276: vx = mul(sin a, P) * 24, vy = mul(cos a, P) * 24; in
the jumping state the character's vy is added to vy. From the rope (and the other hanging
states) the same fixed throw is used, not the rope speed: the body starts at the character's
position after its physics pass with (46200, -63624) facing right or (-46224, -63624) facing left,
the values the rule above gives (recorded: 9 of 9 drops from the rope exact; changed
2026-12-17).

### Using a dropped weapon (from the ground)

- The fire key in standing, walking or aiming (the states that start a launcher charge, 06 step
  1). A dropped weapon is not charged: in the input part of the press frame P the state becomes
  firing at once, and the power is set to 3276.
- Firing: in the first behaviour step in firing (frame P) nothing happens; in the second (frame
  P + 1) the body is made (as in "Starting a dropped body" above) and the state becomes
  after_shot. So: firing on row P + 1, the body and after_shot on row P + 2.
- after_shot lasts 6 rows (wait 5, "The wait in after_shot" above), then `shot_done` 1 row, then
  aiming or standing as 08 says (standing when the weapon has no more uses this turn).
- Not checked on recordings: this frame-by-frame order. A drop from the rope or in a jump
  ("Starting a dropped body"; Block D) is open here, apart from the body's start.

### The fixed-power launch

The lobber is aimed and fired like the launcher (06) with the muzzle distance 14 px, but it is not
charged: the press fires at full power (65536). Its aim range ends at 64512.

### The rest time

The big bouncer has a rest time: when its fuse has run out (Block B), it does not go off at once.
A second clock (1800 ms) then goes down by 20 in each behaviour step in which the body is not
moving (00); when it reaches 0 the body is spent in the next behaviour step.

### The fuse warning (one draw)

Every body of Block B and of this block except the lobber, the split-on-key bouncer and pieces
makes one draw of the main generator, once, in the first behaviour step at whose end its fuse is
below 800 ms: the fuse goes down by 20 (not in the water, Block B), and if it was 800 or more
before and is below 800 now, one draw (it only picks a sound). It comes after the body's two
draws of that step (if it is moving) and before its blast, if the same step sets it off. The
big bouncer's rest time does not change it (the draw belongs to the fuse, not to the rest
clock). Bodies of 06 (the launcher, the lobber), the split-on-key bouncer and every piece never
make it. Recorded: one draw at the step from 800 to 780 in each of the 13 runs of 4f that reach
it (dropped charges, big bouncers, small splitters, the urn).

### What goes off

As Block B: 07's blast with the record's D, S, spread and height offset (the blast point moved down
by offset * D / 200 whole px). A push strength of 0 pushes nothing. Then the pieces.

The order in the step in which a body of this block goes off (after its physics pass):
1. If it moved (its speed after the physics pass is not 0) and is not in the water: its two
   draws (06, Block B).
2. The fuse goes down (and the fuse warning above); or, at fuse 0, the rest time (above).
3. The blast: one draw for the damage spread (07; the spread of every record here is 0, so D is
   the record's D, but the draw is made), the hole, then each character in the movement order:
   hurt and pushed (07), followed at once by that character's hit draws (07: 5 * (2n + 1), n =
   k * H / 500 rounded down, k the header key `hit_draw_share`, none when H <= 2).
4. The pieces, one after the other (below). Each piece's own draws, and the blast of a piece that
   cannot be placed, come before the next piece's draws.

So a body lying still that goes off draws 1 + the hit draws, then the pieces; a body moving when
it goes off draws 2 more first (the "three" of earlier texts were the two of step 1 and the one of
step 3).

### Pieces

Right after its blast (step 4 above), a body with pieces makes n of them at its own position
p = (x, y) (not the moved blast point) and with its speed v = (vx, vy) at that moment, one after
the other. For each piece:
1. Speed: sp = speed * 65536 / 100 (rounded down), rnd = spread% * sp / 100 (rounded down). One
   draw r from the main generator: s = sp + ((rnd * (r modulo 65536)) / 65536, rounded down) - rnd.
2. Angle: base = the record's base angle in degrees (0 = straight up, 90 = right, 180 = down,
   270 = left, as the formulas of step 3 give); if it is negative, from v: when abs(vx) < abs(vy),
   0 for vy >= 0 and 180 otherwise; else 270 for vx >= 0 and 90 otherwise. So with a negative base
   the pieces fly back against the body's motion (a body falling sends them up; one moving right
   sends them left). A second draw r':
   a = ((r' modulo 65536) - 32768) * angle_spread / 360 + base * 65536 / 360 (each division toward
   zero).
3. The piece starts at (x + 8 * sin a, y - 20 * cos a) with the speed (mul(sin a, s) * 24,
   -(mul(cos a, s) * 24)) (ordinary integer products; sin and cos of 00, 65536 = a whole turn).
4. **Placing it.** The piece's outline (the projectile's outline of 06) at its start is tested
   against the land and against every character (characters in every state, the rope states
   included: pieces are launcher-like, see "Which characters a body meets"):
   - if it overlaps nothing, the piece is made: a new body at the back of the movement order. It
     is a launcher-like body (06): it goes off at its first contact with land or a character,
     full gravity, no wind, no sway, fuse 9000, its own blast (D and S of the record, no pieces),
     no fuse warning. Its first behaviour step comes later in the same frame, when the movement
     order reaches it (it is at the back), with its two draws if it moves (so its first row shows
     the fuse 8980);
   - if it overlaps land or a character, it is not made: it goes off at once, right there, at its
     start point: its blast (07, step 3 above: one spread draw, the hole, the characters hurt with
     their hit draws) comes before the next piece's two draws. Such a piece never shows on a row,
     never takes a behaviour step and makes no draws of its own other than its blast's. It still
     takes a piece number (`q<i>_`), so later pieces keep the numbers of the order they were made
     in.
   Recorded: small splitters lying still beside a character (z011, z012, z013): every piece went
   off at once; the character took the body's blast and all piece blasts in that frame, and the
   draw count of the frame (46 with k = 25, 178 with k = 100) is exact only with this order.

The main generator: each draw r = (r + frame) * 1664525 + 1013904223, modulo 2^32, where frame is
the frame counter (00). Because the pieces depend on it, the cases of this group carry the
generator (`rng` at row 0, carried) and also give each piece that is made its start
(`q<i>_start_x`, `q<i>_start_y`, `q<i>_start_vx`, `q<i>_start_vy`, given on the row it is made),
so that a wrong draw count does not hide the flight rules. Recorded: every piece of z009 (5
pieces) and z010 (3) exact, and every blast frame of the group exact in its draws.

### The records (values; fields as in "Records")

| weapon | body | start | fuse | bounce (floor) | friction share | D | S | offset | pieces n / speed / spread % / base / angle spread | piece D / S |
|---|---|---|---|---|---|---|---|---|---|---|
| splitter-5 | Block B | thrown, charged | setting | 60 (fixed) | 100 | 75 | 100 | 50 (18 px) | 5 / 45 / 30 / 0 / 25 | 75 / 100 |
| small splitter | Block B | thrown, charged | setting | setting (30 / 60) | 100 | 20 (`strong_splitter` 1) or 18 (0) | 0 | 0 | `strong_splitter` 1: 5 / 30 / 30 / 0 / 45; 0: 4 / 27 / 30 / 0 / 40 | 20 / 100 (1) or 18 / 100 (0) |
| big bouncer | Block B, rest time 1800 | thrown, charged | 3000 (fixed) | 30 (fixed) | 100 | 100 | 125 | 75 (37 px) | none | none |
| dropped charge | Block B | dropped | 5000 (fixed) | 30 (fixed) | 0 | 75 | 100 | 50 (18 px) | none | none |
| urn | Block B | dropped | 5000 (fixed) | 30 (fixed) | 0 | 75 | 100 | 50 (18 px) | 3 / 40 / 30 / 0 / 25 | 75 / 100, offset 50 |
| lobber | 06, no wind | fixed power, muzzle 14 | 9000 | none (goes off on contact) | none | 15 | 0 | 0 | 5 / 20 / 30 / from its speed / 40 | 15 / 100 |
| split-on-key bouncer | Block B, the key rule | thrown, charged | 10000 (fixed) | 60 (fixed) | 100 | 75 | 100 | 0 | 5 / 45 / 30 / 0 / 25 | 75 / 100, the key rule |

All of them: gravity share 100, wind share 0, air keep 100, no sway, wall bounce 60, the bouncer's
outline.

**The small splitter's two records.** Which one a game uses is a game setting, header key
`strong_splitter` (1 when the key is absent): with 1 the body has D 20 and makes 5 pieces (speed
30, spread 30 %, base 0, angle spread 45) of D 20; with 0 it has D 18 and makes 4 pieces (speed
27, spread 30 %, base 0, angle spread 40) of D 18. S is 0 for the body and 100 for the pieces in
both. The D is the blast's whole D: its reach (D + 2) * 2 px, its hole and its damage all follow
from it (07). Recorded: z009, z012, z013 (1) and z011 (0), every blast exact.

**The key rule (split-on-key bouncer; built, hardly tested).** The body and its pieces carry a key
mark. While they exist, a fire press of the character that used it sets off, in that frame, every
body of the use that carries the mark (as if its fuse had ended). The first press sets off the
bouncer (it makes its 5 pieces as above); a later press sets off the pieces. Its pieces start as in
"Pieces" above, but each is a Block B body (floor bounce 60, friction share 100, fuse 9000, D 75,
S 100, offset 0): a contact never sets it off; its fuse or a press does. Pieces never make pieces of their own. Not checked on
recordings. A friction share of 0 makes the friction 0: a top or bottom contact stops vx at once.

### The draws of starting a body (all bodies of 06, Block B and this block; corrected 2026-12-18)

Each way of starting a body makes these draws of the main generator, before the body's own draws
(two in each behaviour step while it moves and is not in the water, one more at each bottom-face
contact of a Block B body; the blast's as 07):

| start | at the fire press | in the frame the body is made |
|---|---|---|
| charged throw or launch, from the ground (launcher, bouncer, splitters, big bouncer) | 1, in the press frame | 1; the body takes no behaviour step in that frame (its own draws start in the next frame) |
| throw or launch from the rope or another hanging state (06; the press throws at once) | none | none; the body takes its first behaviour step in that same frame (its 2 draws while moving) |
| drop from the ground (dropped charge, urn: "Using a dropped weapon") | none | none; no behaviour step in that frame |
| drop from the rope | none | none; the body takes its first behaviour step in that same frame (its 2 draws while moving) |
| fixed-power launch (lobber) | as a charged throw: 1 at the press, 1 at the making (built, hardly tested: not checked on recordings) | |
| piece | (none: no press) | 2 per piece at its making ("Pieces", steps 1 and 2); a piece that is placed takes its first behaviour step later in that same frame, at the back of the movement order, with its own draws; one that cannot be placed goes off at once ("Pieces", step 4) |

The press draw of a charged throw comes in the frame in which the fire key puts the character into
`charging`; the making draw in the frame in which the firing step makes the body (the state then
becomes `after_shot`). A throw from the rope makes the body in the press frame itself and has
neither. A drop in a jump (Block D) is made at the press like a drop from the rope; whether it
takes a behaviour step in that frame is not recorded.

Recorded: drops from the ground (z003, z004: 0 draws in the press frame and in the making frame,
then 2 a frame), drops from the rope (z001, z002: 2 draws in the drop frame, the body's first
step), throws of the big bouncer from the rope (z005, z006: 2 draws in the throw frame, the
body's first step, and its fuse 20 lower on its first row), charged throws of the small splitter
from the ground (1 at the press, 1 at the making).

### Which characters a body meets (corrected 2026-12-18)

There is no rule about the character that used the weapon: a body meets or ignores characters by
the state they are in, the same for every character.
- A character in `rope`, `rope_fall` or `spring_rope` is never met by the bouncer, the splitters,
  the big bouncer or the dropped charge: their sweeps pass through it and their outline tests
  ignore it, for as long as it is in one of these states.
- The launcher's projectile does meet such a character (as 06), and so do the lobber and every
  piece (launcher-like bodies), also in the placing test of "Pieces", step 4.
- Characters in every other state are met by all of them.
- The rule of 06 still holds on top: a character that already overlaps the body's outline at the
  start of a sweep is ignored for that sweep.
- Recorded: a dropped charge starting 3.5 px from the character on the rope that dropped it flew on
  through it untouched (1 run). The other weapons of this block (urn, lobber, split-on-key bouncer)
  are not checked: open, and the cases will say when they come.

### The resting mark at the start: -1 (corrected 2026-12-18)

A setting (header key `body_rest_start`, -1 or 0; 0 when the key is absent) gives the resting mark
a new body starts with. With -1, every body of 06, Block B and this block (pieces too) starts with
resting -1 instead of 0:
- -1 is not resting: the resting skip of 02 needs a mark above 0.
- While the mark is -1 the rule "both speeds 0 and the outline blocked one pixel lower: no gravity"
  of the gravity step does not apply: the gravity is added even then, and the move's contact deals
  with it.
- The mark stays -1 until a physics pass ends with the body not moving, which sets it to 1 as
  usual. From then on the body follows 02 as before (a cleared mark is 0, not -1).
- Recorded: the big bouncers z006, z007, z008 and the small splitter z011 show -1 from the making
  on, and are exact with these rules; the games with 0 show 0.

### Open (not chased)

- A piece whose start overlaps only land: the same placing rule (it goes off at once); not
  recorded (every recorded piece that went off at once overlapped a character). Pieces in the
  water at once; a body that goes off in a frame with the damage pause.
- When pieces are not made: a piece never makes pieces of its own, and pieces are made only while
  the number of bodies in the world plus 7 is at most 700 (each piece checks it).
- The big bouncer's 37 px offset is from the record; not checked on recordings.
- The split-on-key bouncer, the fire bottle (flames), the launched walker: own specs later.

### Columns the cases need (group 4f-pieces)

- `weapon` and `p_kind` gain `splitter_5`, `small_splitter`, `big_bouncer`, `dropped_charge`, `urn`,
  `lobber`, `piece`.
- Per piece, numbered in the order made: `q<i>_on`, `q<i>_x`, `q<i>_y`, `q<i>_vx`, `q<i>_vy`,
  `q<i>_fuse`, `q<i>_mid_x`, `q<i>_mid_y` (as the `p_` columns), and the given start columns above.
- `rng` (the main generator, carried) and `p_rest` (the rest clock, carried).
- Per character `c<k>_fuse_setting` and `c<k>_bounce_high` as in 4a-bouncer (the small splitter
  and the splitter-5 take their fuse, the small splitter also its floor bounce, from the thrower's).
- Header keys `body_rest_start` (above), `hit_draw_share` (07) and `strong_splitter` (above).
- Per grave `g<k>_list_index` (08) when a blast can uncover the land under a grave lying still.
- The character draw columns of 08, "Random draws" (`c<k>_look...`, `c<k>_sound_wait`,
  `c<k>_sick_dose`, and the `u<i>_` columns of the characters outside the run): every run, since
  idle looks and contact sounds draw from the same generator.
- Runs: one throw or drop to the last blast and settling, as 4a-bouncer; leave out throws near
  objects.

## Block D: placed things (the trap, the traps and kegs on the map, dropping from the rope)

The dropped charge and the urn are Block P records. This block adds the trap, the traps and
kegs that lie on the map from the start, and the drop from the rope.

### Dropping from the rope

Every dropped weapon (the dropped charge, the urn, the trap, the walkers) used while hanging starts
with Block P's fixed throw from the character's position after its physics pass; the rope's speed
plays no part. Thrown weapons (the bouncer and its kin) use Block B's rope rule instead.

### The trap

**Its body.** A trap is a body with the bouncer's outline (7 by 5), full gravity, no wind, air keep
65536, wall bounce 39321 and floor bounce 39321, and these changes:
- friction 0 until it is armed, then the world friction (62914);
- no 1 px step over an edge until it is armed, then the step as a character's (02, the plain
  rebound);
- its water damping is its own: 52428 + ((x + y) / 256, taken modulo 65536) / 20, from its start
  position (whole divisions, the first rounded toward minus infinity);
- it meets land and characters (and kegs); thrown bodies pass through it.

**Placing.** A trap dropped by a character starts with Block P's fixed throw (from the ground or
the rope) and is "placed" (it never fails, below).

**Arming.** The arm delay (4000 ms for the dropped trap) goes down by 20 in each behaviour step;
at 0 or below the trap is armed (friction and step as above). A negative delay means: armed as
soon as it is at rest (both speeds 0, not moving).

**The scan phase.** Each trap has a phase p (0 .. 65535), set at its start to (frame mod 10) *
6554 (taken modulo 65536). In each behaviour step: c = (163840 - abs(vy) - abs(vx)) * 4; the step
s = 65536 if c < 65536, else div(65536, c) + 1 (00); p = p + s, and when that reaches 65536 the
trap "ticks" and p goes down by 65536. When s is 6554 (the trap at rest), p is then pulled toward
t = ((frame mod 10) * 6554) mod 65536: if the shortest way from p to t (a turn being 65536) is at
most 1311, p = t; otherwise p moves 1311 toward t. So a resting trap ticks once every 10 frames.

**The trigger.** An armed trap, not yet triggered, not in the water, scans in a step in which it
ticks: the first character (in the movement order) with abs(dx) + abs(dy) <= 48, where dx and dy
are the differences of the whole-pixel positions, triggers it. Characters on the rope, thrusting,
flying and resting all count; bodies do not.

**The fuse.** Once triggered, the fuse (3000 ms for the dropped trap; the map's setting for map
traps, see below) goes down by 20 in each behaviour step out of the water; at 0 or below the trap
goes off: 07's blast with D = 50 and S = 100 at (x, y + 16 px), and the trap is removed.
Recorded: the push of a blast on a resting or rolling trap and its roll afterwards exact in 258 of
258 frames; 22 triggers with the range 48 and the scan every 10 frames.

**The order inside one behaviour step** (after the trap's physics pass): first the scan phase
(above); then exactly one of these, the first that applies:
1. arm delay negative: armed now if at rest (nothing else this step);
2. arm delay positive: it goes down by 20; armed now if it reached 0 or below (nothing else);
3. triggered: the fuse goes down by 20 (not in the water); at 0 or below the end of the fuse
   (below);
4. otherwise (armed, not triggered, not in the water, and the phase ticked this step): the scan;
   a character found triggers it.
So the step that arms does not scan, and the fuse first goes down in the step after the trigger.
At the end of the fuse one number is drawn from the main generator (and one value taken from a
second fixed list of the game); for a trap dropped by a character, and in the standard settings
for every trap, it goes off whatever they are (the draw only moves the generator on). These are
a trap's only draws: none in its other steps or contacts.

**Blasts.** A blast pushes a trap as it pushes a character (07, with the trap's own push factor
1.0) and an unarmed trap with a positive delay becomes armed-friction at once. A trap in the water
sinks to the kill line and is removed without a blast.

### Traps on the map

The map's traps are placed before the first frame: each is dropped straight down one pixel at a
time from its place until the next pixel would be blocked, and starts at rest. Their values come
from the settings: arm delay (`trap_arm`, ms; 0 = armed at once), fuse (`trap_fuse`, ms; -1 =
random), range 48, D 50. A random fuse becomes (draw modulo 3000) ms at the trigger. The cases
give each trap's start (`m<i>_x`, `m<i>_y`) and, for a random fuse, the fuse it gets (given on the
trigger row).

### Kegs

A keg is a body that blocks characters, the launcher's projectile and the bouncer, lying still
on the land. Its outline is 21 rows of half width 10, then rows of half width 9, 8, 7, 6, 5 and 4
(27 rows; its anchor row is the 16th from the top). Any blast that reaches it (07's reach) sets it
off: in its next behaviour step, 07's blast with D = 50 and S = 100 at its position, four flames
start at it with the speeds (-8, -8), (8, -8), (-8, 8) and (8, 8) px a frame (the flames: a later
block), and it is removed. A keg in the water sinks and is removed without a blast.

### Open (not chased)

- Kegs pushed by blasts (they move; their body values), and the flames they leave.
- A trap lying on a character; a trap set off by its own contact after a push; the setting that
  makes some map traps fail; the limit on how many traps a map can hold.
- Characters' friendly-trap settings other than the standard ones.

### Columns the cases need (group 4g-placed)

- `weapon` and `p_kind` gain `trap`; per trap `m<i>_on`, `m<i>_x`, `m<i>_y`, `m<i>_vx`, `m<i>_vy`
  (carried), `m<i>_arm`, `m<i>_fuse`, `m<i>_phase`, `m<i>_triggered`, `m<i>_armed` (carried),
  `m<i>_water_damping` (given at the start).
- Per keg `b<i>_on`, `b<i>_x`, `b<i>_y` (carried), `b<i>_set_off` (compared).
- Header keys `trap_arm`, `trap_fuse` (map traps), and the keg and trap lists at row 0.
- These runs bring back the whole turns left out for traps and kegs on the map, as long as no
  keg is pushed and no flame starts.

## Block H: hand-to-hand (the uppercut, the swing, the chop)

Three weapons hit only what is next to the character, through a box in front of it. None of them
charges, none makes a blast and none takes the power.

### The close hit (common to all three)

A close hit has a centre (cx, cy), half widths (hw, hh), a damage, and a push (px, py). It is
tested against every character in the movement order:
- the character using it is never hit;
- a character that is moving (any speed not 0, or not at rest in the sense of 02) is not hit;
  so a character hit by the first frames of an uppercut is not hit again by its later frames;
- it is hit when abs(cx - its x) < hw and abs(cy - its y) < hh (16.16 values, both strictly);
- on the standard settings teammates are hit like anyone else.
A hit adds (px, py) to the character's speed, makes it tumbling (02, "tumbling group"), sets the
fall-hurt value k to the settings' value for the swing and the uppercut, not for the chop (08,
"Every kind of hit, and k"), and takes the damage as a blast's (07, 08), times the damage factor m of 09 ("Doubled damage"; not
checked on recordings). A hit on a character on the rope: open (as in Blocks G and A).
Thrusting characters are not hit by these three; traps are hit by the uppercut and the swing:
open (see below). Every character inside the box is hit in the same frame.

### The swing

- Aiming: as the launcher (06, "Aiming"), steps of 512, but A is kept within 32768 .. 55705 and
  then rounded down to a multiple of 512, so 32768 .. 55296 (level forward to about 39 degrees
  above level).
- A fire press in a state that can fire (as the launcher) hits in the character's behaviour step
  of that same frame's next frame: press in frame E, hit in frame E + 1 (recorded 11 of 11).
- Up or down in the press frame do not move the aim. The press takes the character out of
  aiming at once (firing, in the input part of frame E), and outside standing, walking and
  aiming the aim keys act only for a weapon that is charging (06). The same holds for every
  weapon that fires at once from the press. Recorded: 1 run (up held in the press frame).
- The hit: the direction angle a from A and the facing f as for the launcher (06, step 1), S = sin
  a, C = cos a. Centre (x + f * 26 px, y); half widths 26 px and 30 px; damage 30; push
  ((S * 125) / 10, (C * 125) / 10), integer products divided toward zero.
- The use ends 27 frames after the hit (recorded 8 of 11; the other 3 ended earlier when the turn
  was cut short); then the retreat starts (09).

### The uppercut

- A fire press in a state that can fire starts a wind-up. In frame E + 19 (the press in frame E)
  the character leaves the ground: vx = 0, vy = -393216 (6 px a frame up), state uppercut.
- In the uppercut state the character moves by 02's physics pass as a jumping character does
  (gravity, no wind), and in its behaviour step, while vy < 0 (rising):
  - the close hit with centre (x + f * 8 px, y) (x and y after this frame's pass), half widths
    16 px and 30 px, damage 30, push (f * ((sin a) * 75 / 10), -((cos a) * 75 / 10)) with a =
    5461 (30 degrees as a fraction of the 65536 turn), integer products divided toward zero;
  - a hole is cut in the land at the character's pixel column, at the pixel row of y + vy. The
    hole's shape is not given as rules: the cases give the land after each such frame (given,
    never compared). Where no land change is given, our own shape: a disc of radius 8 around
    that pixel (see "Our own shapes" in Block X).
- Once vy >= 0 it falls (still the uppercut state, no hits, no holes); when it comes to rest it
  stands (03) and the use ends.
- Recorded: the first hit in frame E + 20 in 9 of 9 uses; the end of the use 70 frames after the
  take-off in 8 of 9 (flat ground).

### The chop

- A fire press in a state that can fire starts a raise and a swing. The character is in the
  state `chopping` from the press to the end of the use (it does not change at the hit), then
  stands (03). The hit comes in frame E + 51 (recorded 9 of 9 uses with a hit).
- The hit: centre (x + f * 20 px, y); half widths 28 px and 30 px; push (0, 655360) (10 px a
  frame down). Damage: half the character's health, rounded down (h - floor(h / 2) remains, so an
  odd health keeps the larger half); a character with 1 health loses it. Recorded: losses of 50,
  42, 37 and 100 (two characters) as these give. Several characters in the box are all hit.
- The use ends in frame E + 94 (recorded 6 of 9; the others when the turn was cut short); then
  the retreat starts (09).

### Open (not chased)

- Traps, kegs and other kinds of bodies inside a close-hit box (their pushes and whether they
  are hit at all); thrusting characters near a close hit.
- The uppercut's hole shape; an uppercut that meets a roof; an uppercut started in the air.
- The wind-up and swing times of the uppercut and the chop are given as recorded frame counts,
  not as parts; a use cut short by the turn's end.
- The chop's damage under the doubled-damage factor.
- Settings in which teammates are not hit.
- A close hit on a character on the rope.

### Columns the cases need (group 4h-close)

- `weapon` gains `swing`, `uppercut`, `chop`; `state` gains `uppercut` and `chopping`;
  `in_fire`, `in_aim` as before.
- Per character: the usual position, speed, state and health columns; `hit_close` (0/1, compared:
  hit by a close hit in this row's frame; each character is marked once per hit, in the frame of
  the hit itself, never for a later knock or fall).
- Header keys `c<k>_water_damping` per character (05, 08 "Drowning"), as in 2b; every weapon group
  carries them from 2026-12-18. Without the key the value is open (the 52428 default of 08 does
  not fit these characters).
- The uppercut's land change: as the arrow's, the land after each frame that cut a hole is given
  (never compared).

## Block F: strikes from above, and flames

### The strikes (the bomb strike and the fire strike)

**Using it.** The character puts down a target point (as Block T, "The target point"; the target
(tx, ty) in 16.16 is the pixel times 65536) and a strike direction dir (+1 = the plane flies to
the right, -1 to the left). The direction is not the facing: the case gives it with the target
(`in_strike_dir`). The use then ends as after any shot and the retreat starts (09).

**The plane.** Let the record give count n, spacing sp (px), speed v (a drop's sideways speed is
v / 25 px a frame; step = (v * 65536) / 25, rounded toward zero) and the world gravity g (02;
halved under light gravity, 09).
- The fall lead: starting at y = -13631488 (-208 px) with a fall speed 0 and lead 0, repeat: fall
  speed += g, lead += step, y += fall speed, until y >= ty. (If ty <= -208 px the lead is 0.)
- The reach: o = max(n * sp * 65536 / 2 + lead, floor(sp * 4 / 3) * 65536).
- The plane's x starts at tx - dir * 67108864 (1024 px behind the target). In the frame after the
  target is put down, and in each later frame: if the plane is not yet dropping and abs(x - tx) <=
  o, it starts dropping; while dropping, one drop is made at (x, -13631488) with speed (dir *
  step, 0), until n drops are made; then x += dir * sp * 65536.
- A drop is a body made in that frame; its first physics pass is in the next frame. The drops
  ignore one another.
- Recorded: every drop's x and frame exact in 8 of 8 strikes.

**The drops** fly as the launcher's projectile (06: contact, blast, no wind) with these values:

| strike | n | sp | v | drop D | drop S | offset | fuse | on its blast |
|---|---|---|---|---|---|---|---|---|
| bomb strike | 5 | 32 | 100 | 30 | 115 | 50 | 9000 | nothing more |
| fire strike | 5 | 48 | 100 | 15 | 40 | 0 | 500 | one flame start (below) |
| letter strike | 5 | 32 | 100 | 50 | 100 | 0 | 20000 | nothing more; the sway rule (below) |
| bouncing strike | 5 | 32 | 100 | 30 | 100 | 0 | 9000 | nothing more; bouncing drops (below) |
| flock strike | 5 | 32 | 100 | 50 | 100 | 0 | 9000 | nothing more; bouncing drops (below) |

**The letter strike's drops (built, hardly tested).** The launcher's projectile (goes off at its
first contact) with air keep 90, wind share 70, gravity share 100 and sway 100. The sway: in its
behaviour step, every frame it moves and is not in the water, two draws r1, r2 of the main
generator; each gives p = (r / 256, rounded down, modulo 65536) - 32768, and its speed gets
(sway * p1 / 100, sway * p2 / 100) (divisions toward zero), in that order. Not checked on
recordings.

**The bouncing strike and the flock strike: bouncing drops (built, hardly tested).** Each drop
is a Block B body (no blast at a contact): floor bounce 70 (bouncing strike) or 50 (flock
strike), friction share 30, sideways-turn chance 50, and a contact count c, 5 (bouncing strike)
or 2 (flock strike). At each contact on its bottom face, before the rebound:
- c goes down by 1; when it reaches 0 the drop goes off at once (no rebound, no draw);
- otherwise one draw r of the main generator: if (r modulo 1024) modulo 100 < 50, vx becomes -vx,
  then moves further from 0 by abs(vy) (added when the new vx >= 0, taken away otherwise); vy is
  kept. Then the rebound of Block B.
A drop with c not 0 goes off in the first behaviour step in which it is at rest. Its fuse 9000 runs
as any. Not checked on recordings.

**The trap strike (built, hardly tested).** The plane above with n = 5, sp = 50, v = 100. Each
drop is a trap (Block D, "The trap"), not a projectile: the trap's body, made at (x, -208 px)
with speed (dir * step, 0), its scan phase set from the frame as for any trap. Its values are
the dropped trap's (range 48, fuse 3000 ms, blast D 50 and S 100 at (x, y + 16 px)) except one:
the arm delay is 5 ms, so it is armed in its first behaviour step (5 - 20 is below 0), still in
the air, and it gets the world friction and the edge step from then on. It counts as a trap
dropped by a character: at the end of its fuse it goes off whatever the draw. Not checked on recordings.

**The heavy drop strike (built, hardly tested).** No plane: in the frame the target is put
down, one drop is made at (tx, -208 px) with speed (0, 0) (its first physics pass in the next
frame). The strike direction plays no part. The drop flies and goes off as the letter strike's
drop (the launcher's projectile, goes off at its first contact; air keep 90, wind share 70,
gravity share 100, sway 100, with the same two draws a frame) with drop D 100, S 100, offset
0 and fuse 9000. Whether anything else of its flight differs from the letter strike's drop:
open. Not checked on recordings.

### The fire bottle

Thrown as the bouncer (Block B: charged, the bouncer's start and its rope rule) and then it flies
as the launcher's projectile (06: it goes off at the first contact, gravity share 100, no wind),
D 15, S 75, offset 0, fuse 9000. At its blast it leaves one flame start (below).

### Flames

A flame is a small body with its own rules (not 02's). It has a position (x, y), a speed (vx, vy),
a strength s (0 .. 65535), a spawn clock t, a burn rate b, a burn store a, a cool-down c, two flags
moving and landed, the frame it was made, and a record: side d (-1, 0 or 1), damage h, burn time
T (ms), spawn gap I (ms), children left k, and lasting (1) or not (0).

**Flame starts** (records; every start is one flame made with the record):

| from | where | speed | d | h | T | I | k | lasting |
|---|---|---|---|---|---|---|---|---|
| keg (Block D) | the keg's position | four flames: (+-8, +-8) px a frame, in the order (-,-), (+,-), (-,+), (+,+) | 0 | 1 | 5000 | 100 | 15 | 0 |
| fire bottle | the blast point | (0, 4 px) | 0 | 1 | 4000 | 100 | 20 | 1 |
| fire strike drop | the blast point | (0, 4 px) | 0 | 1 | 6250 | 66 | 30 | 0 |

**Making a flame** (from a record): T of 0 counts as 1. Two draws of the world generator (Block P,
"Pieces"): the first is a look only; with the second r, b = 65536000 / (T * 50) (rounded
toward zero) + (r mod 65536) / 500 (rounded down). s = 65535, t = 0, a = 0, c = 0, moving = 1,
landed = 0. Flames are kept in a list of at most `fire_cap` (64 in the standard settings): when it
is full, the oldest flame (made earliest; of equal age the one that took its place in the list
first) goes out at once, and if that is the flame making this one, it goes out at the end of its
own step instead.

**Order.** In each frame, after the bodies' physics, every flame takes one step in the order they
were made; flames made during this frame's steps take their first step in the same frame.

**A flame's step**, in this order:
1. **Falling.** If vx and vy are both 0 and the land pixel under it (pixel of x, pixel of y + 1)
   is solid, it does not move. Otherwise: two draws r1, r2; rx = (r1 mod 65536) - 32768, ry =
   (r2 mod 65536) - 32768; vx = mul(vx + wind + rx, 58982), vy = mul(vy + 2 * g + ry, 58982) (02's
   wind and gravity, 00's mul). M = max(abs vx, abs vy); the time step e = 655 if M < 3, else
   min(655, floor(65500 * 65536 / M)). For u = 0, e, 2e, .. (the last one 65500 exactly): the
   point (x + mul(vx, u), y + mul(vy, u)); if its pixel is solid land, vx = vy = 0, landed = 1, and
   the sweep stops; otherwise it is the last free point. If the last free point is not the start,
   the flame moves there ("moved"), and if the pixel under its new pixel is solid land, vx = vy =
   0.
2. **Cool-down.** If c > 0: c = max(c - 20, 0).
3. **Touch.** If c = 0 and (frame + k) mod 16 is not 0: with reach R = s * 15 + 327680, the first
   character in the movement order with abs(flame x - its x) < R and abs(flame y - its y) < R is
   touched (on the standard settings every character, teammates too). The character takes it as a
   hit (below), then one draw r: c = (r mod 128) + 100; a lasting flame loses `fire_hit_cost` * b
   strength.
4. **Children.** If t >= 0, s >= 6553 and k >= 1: t += 20; when t >= I, a child record is the
   flame's own with its position, speed (vx * 3 / 4, vy * 3 / 4) (rounded toward zero) and k - 1.
   With d = 0 two children are made, first with side -1 and then with side +1 (the second starts
   from the record the first one left, below); otherwise one with side d. Then t = -1 and k = 0.
   A child is placed before it is made: one draw r; its pixel column is the record's pixel column
   + ((r mod 4) + 3) * side; from the record's pixel row upward, up to 7 rows are tried: the first
   free one is its place (the record's position becomes that pixel, times 65536). If all 7 are
   solid, the record's side flips and the child starts at the record's position as it was.
5. **Dying down.** A flame that is not lasting and did not move in step 1 loses b strength.
6. **Out.** If s <= 0 or its pixel row is at or below the water line (02), it is gone.
7. Two draws (looks only).
8. **Burning** (not lasting flames only). If landed and moving are both 1: it burns at once and
   moving becomes 0. Otherwise a += s / 40 (rounded toward zero); when a >= 65536, a = a mod 65536
   and it burns. A burn clears land around the flame's pixel. In the cases the land after each
   burn frame is given (never compared). Where none is given, our own shape: a disc (Block X,
   "Our own shapes") around the flame's pixel of radius 3 for s >= 49152, 2 for s >= 16384, else
   1, cleared to empty and clipped to the map.
9. If moving and abs(vx) + abs(vy) <= 327679, moving becomes 0.

**A flame's hit on a character.** The unit vector (ux, uy) of (character x - flame x, character y
- 524288 - flame y) as in 07; uy gets 19660 more in its own sign (uy >= 0: + 19660, else -
19660). The push (vx / 8 + ux, vy / 8 + uy) (the flame's speed, divided toward zero) is added to
the character's speed, it becomes sliding (02) and loses h (1) health, taken as a blast's (07,
08). A character takes at most one flame hit a frame; a second flame touching it in the same
frame still makes its own cool-down draw. Before the flame's draw, the character makes one draw
of its own if it had not made a hurt sound in the last 24 frames (the cases give the draws,
`rng`).

**Blasts on flames.** A blast of damage D at (bx, by) (07) reaches every flame with 0 < q <= Q,
where q = abs(x - bx) + abs(y - by) and Q = (D + 1) * 262144: p = (D * div(Q - q, Q)) / 65536
(rounded down); s = min(s + ((p mod 65536) * 65536) / 100, 65535); the unit vector (ux, uy) of
(x - bx, y - by) as in 07; vx += ux * p / 2, vy += uy * p / 2 (rounded toward zero); moving = 1,
landed = 0.

**Turn end.** At each turn's end every lasting flame's s = min(s - `fire_turn_cost`, 65535).

Recorded: the draw count of every frame exact over one
whole recorded game with keg and fire-bottle flames; the fire strike's flames with 0 misses.

### Open (not chased)

- The character-side hurt-sound draw's exact clock; flames and characters at the map's edge; flames on
  bodies other than characters (kegs, traps); flames under light gravity; a flame touching a
  character on the rope (as in Blocks G, A and H).
- Teammates under settings that spare them from flames; a flame list over `fire_cap` at a turn
  end.
- The fire strike's and bomb strike's drop record fields beyond those given (they are the
  launcher's), and a strike under a roof.

### Columns the cases need (group 4i-strikes-flames)

- `weapon` gains `bomb_strike`, `fire_strike`, `fire_bottle`; `in_strike_dir` with
  `in_target_x/y`.
- Drops as the launcher's projectile, `d<i>_*`; flames `f<i>_on`, `f<i>_x`, `f<i>_y`, `f<i>_vx`,
  `f<i>_vy`, `f<i>_s` (compared), `f<i>_t`, `f<i>_c`, `f<i>_k`, `f<i>_side`, `f<i>_moving`,
  `f<i>_landed` (carried), `f<i>_b` (given when made); `rng` (compared, every row).
- Header keys `fire_cap`, `fire_hit_cost`, `fire_turn_cost` (settings).
- The land after each frame with a burn is given (`# land_change` lines, never compared).

## Block K: the burst guns (the small gun, the quick gun, the rapid gun)

These fire several shots in one use, each a line like the twin gun's (Block G, "The line" and
"What the shot does at the meeting point"), with these differences.

### Values

| gun | shots a use | jitter J | damage | push | hole D |
|---|---|---|---|---|---|
| small gun | 6 | 10 | 5 | 50 | 5 |
| quick gun | 10 | 15 | 5 | 100 | 5 |
| rapid gun | 20 | 25 | 5 | 100 | 5 |

All three: one line a shot, the line's spread 0, the damage spread 0, range 32767.

### Using it

- Aiming as the launcher (06), the full aim range, steps of 512; up and down keep changing the aim
  between the shots.
- A fire press in a state that can fire (as the launcher) starts the burst: the first shot goes
  out in frame E + 1 (recorded 11 of 11 uses). The rapid gun then shoots every 4 frames; the gaps
  of the small and quick guns are not given as rules: the cases mark each shot's frame (`shot`).
- After the last shot the use ends as recorded (rapid gun 78 frames after the first shot in 5 of
  6, quick gun 58 in 4 of 4, small gun 154 in 1 of 1); then the retreat starts (09).

### Each shot

1. One draw of the world generator (Block P, "Pieces") r; j = ((r mod 65536) - 32768) * J / 360
   (rounded toward zero).
2. The direction angle as for the launcher (06, "The start of the flight (from the ground)", step
   1) but with A + j in place of A (A the aim at this shot's frame); the line's step (sin a, cos
   a).
3. One more draw (the line's spread; with spread 0 the line is not turned) and one more (the damage
   spread; with spread 0 the damage stays 5).
4. The line as Block G's. If nothing is met, two more draws and nothing else happens.
5. At the meeting point: the hole as Block G's with D = 5 (not checked on recordings); the hit box
   of half side 16 px (the larger of 16 and 5 times the damage factor); in it every character
   (the shooter too, the push reversed) loses (32 - d) * 5 / 32 (rounded toward zero, d as Block
   G's), gets the push ((push * dx) / 30, (push * dy) / 30) (rounded toward zero) added to its
   speed and becomes tumbling. A character hit once in a frame ignores a second hit in that frame.
   Recorded: losses of 5 and 3.

Characters hit by a shot fly between the shots with their own physics (02); a later shot meets
them where they are then.

### Open (not chased)

- The small and quick guns' gaps between shots as a rule; a burst cut short by the turn's end;
  the shooter moving during the burst.
- The hole size of these guns; the push factor while the shooter is in another state.
- Shots on a character on the rope; other kinds of bodies on the line.

### Columns the cases need (group 4j-burst-guns)

- `weapon` gains `small_gun`, `quick_gun`, `rapid_gun`; per character `burst_shots` (carried: the
  shots of this use counted so far; it goes up by one as each firing step of the burst starts);
  `shot` (1 on the row after a shot's frame: the frame in which the shooter went from firing to
  after_shot), `shot_met`, `shot_x`, `shot_y` on every shot row; `rng` (compared).

## Block S: the seekers (the seeking launcher shot and the flying seeker)

Both are the launcher's projectile (06: it goes off at its first contact) aimed at a target point,
with a steering step after each physics pass.

### Using it

- The target point is put down first (Block T, "The target point"; tx, ty as 16.16 values of the
  pixel). Then aiming as the launcher (06).
- The seeking shot is charged and fired exactly as the launcher (06), muzzle 14 px.
- The flying seeker is not charged: the press fires it at the fixed power 21626 (33 hundredths of
  65536, rounded down), muzzle 14 px, otherwise as 06.

| | steering | delay (ms) | steering time (ms) | D | S | offset | fuse |
|---|---|---|---|---|---|---|---|
| seeking shot | pull | 500 | 3500 | 50 | 100 | 5 | 10000 |
| flying seeker | pull and fly | 505 | 4540 | 75 | 100 | 25 | 10000 |

Both: gravity share 100, no wind, air keep 65536.

### The steering step (after the body's physics pass, every frame)

The body keeps a steering speed (sx, sy), unset at the start, and the scale K (header key
`seek_scale`, a whole number).
1. If the delay is not 0: delay -= 20 (0 if it falls below 1) and nothing else this frame.
2. If the steering time is 0: nothing.
3. **Pull** (both). If the steering speed is unset it becomes the body's speed now. (dx, dy)
   = (tx - x, ty - y); L = 07's T(dx * dx + dy * dy). If L < 65536 or K = 0 the pull does nothing
   (the body's speed is not touched). Else: the unit (ux, uy) = (div(dx, L), div(dy, L));
   Q = K * 65536; e = Q - L, kept within Q / 4 (rounded toward zero) and Q; k = e / K (rounded
   toward zero); sx += 2 * mul(ux, k); sy += 2 * mul(uy, k). Then the cap C = 1048576 (16 px):
   - if abs(sx) <= C and abs(sy) <= C: unchanged;
   - if abs(sx) <= C but not sy: sy' = sy kept within +-C, sx = div(mul(sy', sx), sy), sy = sy';
   - if abs(sx) > C: sx' = sx kept within +-C, sy = div(mul(sx', sy), sx), sx = sx'.
   The body's speed becomes (sx, sy).
4. **Flying** (the flying seeker only, after the pull):
   - G = T-length of (tx - x, ty - y); V = T-length of (sx, sy); the heading (nx, ny) = (div(sx, V),
     div(sy, V)), or (0, 0) if V is 0; h = angle(nx, -ny) (below).
   - The side: for i = 5, 10, 15, 20 px: if the land pixel (pixel of x, pixel of y - i) is solid,
     side = -1 and stop; else if (pixel of x, pixel of y + i) is solid, side = +1 and stop. If none,
     side = 0.
   - The look-ahead: left = min(floor(G / 65536), 300); the probe starts at (x, y) and moves by
     (sin h * 10, -(cos h * 10)) (ordinary integer products) each step. At each probe point: if its
     pixel is solid land, the seeker turns: with "away" = (side 0: tx - x > 0 and sx > 0; side +1:
     sx > 0; side -1: sx < 0), h += (-left * 65536 if away else left * 65536) / 700 (rounded
     toward zero), V = 786432 (12 px), and the look-ahead stops. Otherwise the probe moves, left
     -= 20, and the look-ahead stops when left <= 0.
   - The new speed: sx = mul(V, sin h), sy = -mul(V, cos h), each kept within +-C; the body's
     speed becomes (sx, sy).
5. steering time -= 20 (0 if it falls below 1).

**angle(x, y)** (a fraction of the 65536 turn, from +y toward +x, so sin = x and cos = y):
- If abs(x) + abs(y) < 6: 0.
- p(v): w = mul(v, v); q = mul(1365, w) - 5579; q = mul(q, w) + 11805; q = mul(q, w) - 21646;
  q = mul(q, w) + 65527; p = div(mul(q, v), 411774).
- f(v) = 16384 - p(div(65536, v)) if v > 65536; -16384 - p(div(65536, v)) if v < -65536; else
  p(v); taken modulo 65536.
- g(r) = ((0 if x >= 0 else -32768) + 16384 - r) modulo 65536.
- y >= 0: f(div(x, y)) if abs(y) >= abs(x), else g(f(div(y, x))).
- y < 0: (f(div(x, y)) + 32768) modulo 65536 if abs(y) >= abs(x), else g(f(div(y, x))).

Recorded: steering and flight exact for every frame of the seeking shots and flying seekers in
the recorded games.

### Open (not chased)

- A target point off the map or under the land; the fuse running out in flight; the seekers in
  the water; launched from the rope.

### Columns the cases need (group 4k-seekers)

- `weapon` gains `seeking_shot`, `flying_seeker`; `in_target_x/y`; the projectile's columns of 06
  plus `p_delay`, `p_steer_time`, `p_sx`, `p_sy` (carried); header key `seek_scale`.

## Block W: the walkers (the walker, the rarer walker, the herd, the flying walker)

A walker is dropped like the dropped charge (Block P, "Starting a dropped body", the rope rule of
Block D included), flies as a body until it rests on a floor, then walks a step every frame in the
direction it was dropped (dir = the character's facing at the drop) until its fuse runs out or
something sets it off.

### The body in flight

The bouncer's outline (7 by 5), full gravity, no wind, air keep 65536, wall bounce 39321, floor
bounce 0, friction 0, the plain rebound of Block B. It is at rest when both speeds are 0 and its
last contact in the pass was with its bottom face (a stop against a wall in the air is not rest:
it falls on). A contact with a character standing one pixel below it stops it (it stands on the
character). Each contact makes one draw of the world generator; a contact on a side face may turn
it by a sixteenth of a turn (the look only).

### The walking step (each frame it is at rest, after its physics pass)

The walk test "free(x, y)": its outline at (x, y) meets no land and no character (a character it
already overlaps does not count). "Free of land" tests the land only.

1. dx = floor(step * 131072 / 100) * dir (step from the record).
2. The step from (x, y) to x + dx, with the climb limit c (4 px):
   - if (x + dx, y) is not free: try y - 1 px, y - 2 px, .. up to c px up; the first free one is
     the new spot ("moved"); if none, "blocked";
   - if free: look for a floor: up to c times, if (x + dx, y + 1 px) is not free the spot (x + dx,
     y) is "moved"; else y += 1 px and look again; if no floor within c px: "edge" (x + dx kept, y
     unchanged).
3. If moved or edge: the body goes there if free(new spot).
4. The rules, with the record's edge (angle, strength) and wall (angle, strength):
   - edge: edge angle < 0: it goes off. Edge angle > 0 (and wall angle not 1): it jumps with the
     edge values; nothing more this frame. Edge angle 0: a "jump wish" if wall angle >= 0.
   - blocked: if wall angle >= 0 dir = -dir; a jump wish.
   - water: if the new spot's pixel row is at or below the water line, y = the water line - 1 px;
     a jump wish.
   - wall angle > 0: a jump wish also when the step changed y by 4 px or more, or when (x + dir *
     60 px, y - 8 px) or (x + dir * 30 px, y) is not free; any jump wish is cancelled when (x, y -
     48 px) is not free.
5. The body goes to the final spot if it is free of land.
6. A jump wish: wall angle < 0: it goes off; wall angle > 0: it jumps with the wall values; wall
   angle 0: nothing.
A walker that leaves the floor (edge) flies from the next frame.

**A jump** (angle q in degrees, strength k): one draw r; m = ((r mod 65536) + 163840) * k * 2 /
100 (rounded toward zero); a = (q * 65536) / 360 (rounded toward zero); the speed becomes
(mul(sin a, m) * dir, -mul(cos a, m)).

**The owner's jump.** While a walker is out, a jump by the character that dropped it makes the
walker jump with angle 40 and strength 25 (not checked on recordings as a rule).

### Going off

At the end of its fuse, or when a rule above sets it off: 07's blast with the record's D, S and
offset at its position, and it is removed. The walker and the flying walker also go off when the
fire key is pressed again while they are out.

### The records

| | step | edge angle / strength | wall angle / strength | fuse | D | S | offset | other |
|---|---|---|---|---|---|---|---|---|
| walker | 100 | 0 / 0 | 25 / 100 | 20000 | 75 | 100 | 50 | fire key sets it off |
| rarer walker | 33 | 45 / 25 | 0 / 100 | 5000 | 75 | 100 | 50 | |
| herd walker | 100 | 45 / 25 | -1 (off when blocked) / 100 | 10000 | 75 | 100 | 50 | a herd |
| flying walker | 100 | 0 / 0 | 25 / 100 | 20000 | 75 | 100 | 50 | flies (below) |
| splitting walker | 33 | 45 / 25 | 0 / 100 | 10000 | 75 | 100 | 0 | 5 pieces at its blast (below) |
| launched walker's walker | 100 | 0 / 0 | 25 / 100 | 20000 | 75 | 100 | 0 | made by the launched walker (below) |

**The splitting walker (built, hardly tested).** A walker that makes pieces at its blast, as Block
P's "Pieces": n 5, speed 35, spread 50 %, base 0, angle spread 60; each piece as Block P's pieces
(step 4: it goes off at its first contact) but with D 60, S 100 and the fuse 10000. The fire key
sets the walker off as the walker's. Not checked on recordings.

**The launched walker (built, hardly tested).** Fired as the launcher's projectile (06, no wind)
at the fixed power 32768 (50 hundredths), muzzle 14 px, fuse 20000. At its first contact (land or
a character), or at a second fire press while it flies, it ends without a blast (D 0) and one
walker (the row above) is made at its point with its speed; that walker then flies and walks as
the walker, and the fire key sets it off as the walker's. Not checked on recordings.

**The herd.** The number of herd walkers is chosen before the use (`in_herd`, given). The first is
dropped at the fire press; each next one 25 frames later (24 when the first was dropped in the
air: from the rope or a jump), from where the character is then and with its facing then.

**The flying walker.** It walks as the walker; the fire key makes it take off (speed 0, heading
0, straight up) and from then on it flies: its speed is (sin h, -cos h) * 8 px a frame (4 px in
the water), and left and right change h by 1456 a frame each. It goes off at its first contact
with anything. A further fire press lets it go: it falls as a body with a third of its speed.
Recorded: walk, take-off, flight, release and the contact blast exact in the recorded uses.
The speed of the flight is chosen each frame from where it is before the move: 8 px when its
pixel row is above the water line, 4 px when at or below it. When the flight takes the flying
walker to a pixel row at or below the water line, it is let go at once, as by the further fire
press (a third of its speed, a falling body; it then sinks as any body). The water part is not
checked on recordings.

**The water flyer (built, hardly tested).** It is the flying walker (same values, walk, take-off,
keys and contact blast), except in the water: it is not let go there but flies on, at 4 px a
frame while its pixel row is at or below the water line and at 8 px again once it is above.
Not checked on recordings.

Recorded: the walker, the rarer walker and the herd (walk, jumps with their draws, flights and
blasts) exact in every frame of the recorded uses.

### Open (not chased)

- The owner's jump rule; a walker pushed by a blast while it walks; walkers meeting moving
  characters (the exchange of speeds); the fire key on the herd walkers.
- The flying walker's take-off and release details beyond the above.
- The poison walker (it leaves a cloud): a later block.

### Columns the cases need (group 4l-walkers)

- `weapon` gains `walker`, `rarer_walker`, `herd_walker`, `flying_walker`; `in_herd`.
- Per walker `w<i>_on`, `w<i>_x`, `w<i>_y`, `w<i>_vx`, `w<i>_vy`, `w<i>_dir`, `w<i>_fuse`,
  `w<i>_resting`, `w<i>_flying`, `w<i>_heading` (carried); `rng` (compared).

## Block X: the digging tools (the cutter and the borer)

Both run for a fixed time (5000 ms) after the fire press, carve the land as the character moves,
and hurt characters next to the tool with a close hit (Block H, "The close hit"). The carved
shapes are not given as rules: the cases give the land after each frame that carves (given,
never compared; the fit tests of the cutter use the land as given).

### Our own shapes

Where a case gives no land change (play outside the cases), each carve that the cases give uses
a plain shape of our own instead. A disc of radius r around a pixel (cx, cy) is every pixel
(i, j) with (i - cx)^2 + (j - cy)^2 <= r^2, in whole pixels, clipped to the map. Carving clears
those pixels to empty.
- The cutter: a disc of radius 10 around the new spot's pixel (x', y'), for every facing and
  slope.
- The borer's bite: a disc of radius 8 around (pixel of bx, pixel of by).
- The uppercut's hole (Block H): a disc of radius 8. The dive's cut (the dive, below): a disc of
  radius 12. The dig disc of the digging walker and the digger strike: a disc of radius 9.
- The flames' burns (Block F) and the arrow and beam stamps (Blocks A and T) have their own rules
  in their blocks.

### The cutter

- Aim: up and down move A by 8192 a press, and A is kept to one of 24576 (down), 32768 (level)
  and 40960 (up).
- The fire press (in a state that can fire) starts it in frame E + 1 (recorded 5 of 5). At the
  start x is cut to its whole pixel (x rounded down to a multiple of 65536), the base b = x, the
  progress p = 0, the whole count n = 0, the time 5000.
- The slope: a = (((2 * A - 65536) / 3) + 16384) rounded down to a multiple of 256 (the divisions
  toward zero); ay = cos a; the y step e = (4 * mul(mul(ay, 589824), 3932)) / 5 (rounded toward zero).
- Each frame in the cutter state, in the character's behaviour step (x0, y0 its position):
  1. p += 3932; if floor(p / 65536) is not n: b = x0, n = floor(p / 65536).
  2. The new spot (x', y') = ((p mod 65536) * f * 9 + b, y0 + e).
  3. The close hit: centre (x' + f * 12 px, y'), half widths 12 px and 25 px, damage 15, push
     (f * ((sin 2730) * 30 / 10), -((cos 2730) * 30 / 10)) (2730 = 15 degrees; integer
     products divided toward zero).
  4. The land is carved at (x', y') (one of six shapes by facing and by ay < -6553, between, or
     > 6553: given by the cases; our own shape where none is given).
  5. The character moves to (x', y') if its outline there meets no land; if it does not fit, it
     stops (stands, 03). If it would also fit 6 px lower (y' + 6 px), it goes back to (x0, y0)
     and stops. Otherwise: if y' + 5 px fits it moves to y' + 3 px (or stays at y' + 5 px if +3
     does not fit); else if y' + 4 px fits, to y' + 2 px (or y' + 4 px); else if y' + 3 px fits,
     to y' + 1 px (or y' + 3 px).
  6. time -= 20; at 0 or below it stops.
- When it stops: if its outline fits 6 px lower, it moves down one pixel at a time while it fits.
  Then the use ends as recorded and the retreat starts (09).
- Recorded: 1637 of 1637 cutter frames exact.

### The borer

- The fire press (in a state that can fire) starts it in frame E + 1. At the start, a character
  at rest gets vy = 1 (so it falls as it bores). The time is 5000.
- The character moves by 02's physics pass as a standing or falling character (no walking).
- Each frame in its behaviour step: time -= 20; one draw r. It bites when floor(r / 65536) mod 16
  < 5, and always in its first frame. A bite: a draw r2: bx = x + ((r2 mod 65536) - 32768) * 3 -
  f * 131072; a draw r3: by = y + (r3 mod 65536); the land is carved at (pixel of bx, pixel of
  by) (shape given by the cases; our own shape where none is given); a draw r4: sign = -1 if (r4 / 256) is odd, else +1; the close
  hit: centre (bx, by), half widths 16 px and 16 px, damage 15, push (sign * ((sin 10922) * 30 /
  10), -((cos 10922) * 30 / 10)) (10922 = 60 degrees, rounded toward zero).
- When the time is out it stands (03), the use ends and the retreat starts (09).
- Recorded: 125 of 125 borer frames exact (bites and draws), 64 physics frames.

### Open (not chased)

- The cutter meeting a character in its way; the borer's push with the
  setting that adds the character's speed; the borer over water.
- The use's end after the tool stops (recorded gaps differ).

### Columns the cases need (group 4m-diggers)

- `weapon` gains `cutter`, `borer`; per character `tool_time`, `cut_progress`, `cut_base`,
  `cut_count` (carried); `hit_close`; `rng` (compared); the land after each carving frame
  (given, never compared: `# land_change` lines).

## Block C: boxes and sickness

### Boxes lying on the land

A box lies still on the land. Its outline is 29 rows (rows -19 to +9 from its pixel row): the
top and bottom rows cover columns -11 to +10 from its pixel column, every other row -12 to +11.
Every box in the cases is given at row 0 (`k<i>_x`, `k<i>_y`) with what it holds (`k<i>_holds`,
given).

**Picking it up.** Only the character whose turn it is, while it is under control (09), picks up
boxes:
- **Near:** in its behaviour step, after the frame's move, every box with abs(box x - x) <
  2097152 and abs(box y - y) < 2097152 (32 px, both strictly) is picked up. Its motion is not
  touched.
- **Touch in flight:** in the physics pass of a flying character (02) the box's outline is solid
  to the sweep. A contact with it picks the box up and counts as one of the frame's two contacts;
  there is no rebound: the character's speed is kept and the rest of the frame's move goes on
  from the contact point (02's contact position, so the path is off the straight line by up to a
  pixel).
- A character that is not under control (knocked, sliding, any state outside its turn's control)
  meets a box as land: the plain rebound of 02.
A picked-up box is removed at once. What it gives (a weapon to the team, health, a tool) is
given by the case on the row of the pickup (`k<i>_got`).

**What a box holds** (when the settings draw it): one draw r of the world generator at the moment
of the pickup; u = floor(r / 256) mod 65536; the list of (thing, weight) pairs from the settings
is walked in order and the first thing whose running total of weights times 65536 / the sum of
all weights is above u is taken. The list is a start value of the run (header key
`box_weights`).

Recorded: near pickups and touch pickups in flight exact (position, speed and the pickup frame).

### Sickness

What makes a character sick here is a cloud. A cloud has a position (x, y), a speed (vx, vy), an
age g (starts 0) and an age rate q.
- **Made:** one draw r: q = (r mod 65536) / 200 + 983 (rounded down).
- **Each frame**, in the order the clouds were made: x += vx; then vy += -9830 and y += vy
  (header `cloud_rise_first` = 1) or y += vy and then vy += -9830 (= 0); two draws r1, r2; vx +=
  ((r1 mod 65536) - 32768 + wind) / 2; vy += ((r2 mod 65536) - 32768) / 2 (both rounded toward
  zero; wind as 02); vx = mul(vx, 62259); g += q; vy = mul(vy, 62259). The cloud is gone when g
  >= 65536.
- **Making sick:** in frames with frame mod 11 = 0, every character with abs(dx) + abs(dy) <=
  floor(22 * g / 65536) + 13 (whole pixels) becomes sick with the cloud's dose (5 in the
  standard settings). A character that was not sick before makes one draw.
- A sick character loses its dose at each turn's end (09, "The sickness step").
Recorded: every cloud frame exact (position, draws, the sick characters).

### Open (not chased)

- Boxes falling in at a turn's start (their slowed fall); boxes hit by blasts (they
  go off); boxes pushed; a box picked up by a character on the rope.
- What each kind of box gives (health, weapons, tools) and the settings' lists; boxes whose
  contents are fixed at their drop.
- When the poison walker starts its clouds and how many it makes (a later block); a health box
  curing sickness.

### Columns the cases need (group 4n-boxes-sickness)

- Per box `k<i>_on`, `k<i>_x`, `k<i>_y`, `k<i>_holds` (given at row 0: `weapon/<word>` for a
  weapon box, the word as in 05 and 10 or `o<j>` for a weapon these do not describe, j its place
  in the case's own list; `<kind>/<value>` for other kinds; `drawn` when the box draws its
  contents at the pickup), `k<i>_got` (compared on the row after the pickup frame, in the same
  form; `-` on other rows). The header key `box_weights` lists `<word>:<weight>` pairs in order,
  separated by commas; per cloud `cl<i>_on`, `cl<i>_x`, `cl<i>_y`, `cl<i>_vx`, `cl<i>_vy`, `cl<i>_age`, `cl<i>_rate`
  (carried); per character `sick` (0/1) and `sick_dose`; `rng` (compared).
- Header keys `box_weights`, `cloud_rise_first`.

## The remaining weapons (not built yet)

Every other weapon of the table needs behaviour of its own. One line each on what is missing:

- shake: shakes every body on the map for a while (built, hardly tested). The use starts a
  phase t = 0 with strength n = 8, and the shake level a = 0. Each frame:
  - while t >= 0: the world is kept active (09); the goal G = 2 * (t if t <= 32767 else
    65536 - t) + 13107; then t += 65536 / (n * 50) (rounded down); when t > 65535 the phase
    ends (t = -1). Once it has ended, G = 0;
  - the level: if a < G, a += 3276; then if a > G, a -= 3276 (so a step up that would pass G
    is undone); then a is kept within 0 and 65536;
  - the shake push S = a * 8.
  In its physics pass each body gets, while S is not 0, two draws r1, r2 of the main generator
  (Block P) and the push (mul(((r1 / 256) mod 65536) - 32768, S), mul(((r2 / 256) mod 65536) -
  32768, S)) (the divisions rounded down), added to its speed when not (0, 0). Open: which
  bodies are passed over (resting ones, and a game setting that may spare the side of the character that used it),
  the exact frame order with the physics, and the end of the use. Recorded uses: 0.
- slow orb: see "The slow orb" below (its start is open).
- digging walker and digger strike: bodies that dig through land. Known so far (the dig, shared
  by both): at its first contact, while it has not dug yet, the body stops bouncing and moving
  as a body (no rebound) and keeps its point s and speed v of that moment. From then on, each
  frame t grows by 6553 (t starts at 0) and the body is at p(t) = s + mul(t, v) + (g times t
  times t) / 2, g the world gravity; its speed shown is p(t + 6553) - p(t). So it follows its
  flight curve at a tenth of the speed. The dig disc: our own shape, a disc of radius 9 around the
  body's pixel (Block X, "Our own shapes"); in the cases the land it carves is given. A count starts at 10; each frame it is set to 10
  when the disc at its pixel, or the disc 6 px lower, meets any land, else it goes down by 1;
  the land under the disc at its pixel is carved away; if its outline cannot be at p(t) it goes
  off there. When its pixel row reaches the water line or the count reaches 0 it comes out:
  its speed becomes p(t + 65536) - p(t), with the vertical part kept between -100 px and +2 px
  a frame (the sideways part scaled by the same factor), and it moves as a body again.
  The digging walker before the dig is a walker of Block W with step 50, climb limit 8 px,
  edge angle and strength 0 / 0, wall angle and strength 15 / 75 and fuse 10000, and no blast
  of its own (D 0). Open: what ends its walk and starts the digging body (the fire key, its
  fuse), the digging body's start, the blast after the dig (its values are D 30, S 100, fuse
  5000), and the rounding of g times t times t.
  The digger strike (built, hardly tested): the plane of the bomb strike (Block F, "The
  strikes") with n 5, sp 50, v 100; each drop is a digging body as above (the dig, then the
  blast D 30, S 100), not the walker. Open: the drop's own flight values before its first
  contact, and the time limits of its dig (they differ from the walker's). Recorded uses: 0.
- heavy block: falls, goes off at each landing several times; the repeat rule. Known so far
  (built, hardly tested): it is put down as the heavy drop strike (no plane: one drop at
  (tx, -208 px), speed (0, 0), in the frame the target is put down; no direction). The drop is
  a Block B body with floor bounce 70, friction share 0 and no sideways turns, fuse 16000, blast
  D 100 and S 100, and it does not go off by a contact count. Open: what makes it go off at
  each landing and still go on, its other flight values, and how it ends. Recorded uses: 1, not
  checked.
- even-out: see "Even-out" below.
- flame gun: sends flames along the aim while the key is held. Known so far: each flame it sends
  is one flame start (Block F, "Flames") at the shot's start point with the shot's speed, d 0,
  h 1, T 2000, I 400, k 0, not lasting; its hits may differ from those of other flames
  (open). The start point and speed: "flame gun's start" below. Open: how often a flame is
  sent while the key is held, and what ends it (fuel).
- poison walker: the walker that leaves a cloud; the cloud's start and the walker's steps.
  Known so far: once its cloud timer has run out (or on the fire key), each frame it is out of
  the water it makes one cloud (Block C) 4 px behind it (by its walking direction) and 4 px
  below; the timer counts down 20 a frame. Its walk (built, hardly tested) is a Block W walker
  with step 100, climb limit 4 px, edge angle and strength 0 / 0, wall angle and strength
  15 / 100, fuse 5000, D 0, S 100, offset 0. The key, the cloud timer's start and what happens
  at the end of its fuse: open. Recorded uses: 0.
- sea rise: raises the water and makes everyone sick. Known so far: it cannot be used while the
  character is in the thruster, glider or spring rope state; the water's target is 120 px above
  where it is (not above the top of the map); every character not shielded gets sick with dose 2
  (as from a cloud, Block C); the character waits until the world is still, then stands.
  The rise (built, hardly tested): with w0 = the water line at the use (16.16), T = the target
  (16.16) and a phase s = 0, each frame while s >= 0: L = w0 + mul(T - w0, s); while the pixel
  row of L is above the water line, the water line goes up by 1 px (each such step is one water
  line change); then s += 65536 / 400 (= 163, rounded down); when s > 65535 the rise ends
  (s = -1). While it rises the world is kept active (09). So the water reaches the target
  over about 400 frames, the last part of a pixel may be left. Open: how the kill line follows
  the water. Recorded uses: 0.
- sky fall: blasts falling from the sky for a while (built, hardly tested). The use starts a
  rain of 100 falling bodies, with a clock c = 0. Each frame of the rain: c -= 20; when c < 1,
  four draws r0..r3 of the main generator (Block P), in this order, and one body:
  - c += 166 + (r0 mod 65536) mod 100;
  - W = the map's width in px (map_right / 65536); k = (r2 mod 65536) mod 401 - 200;
  - the body starts at x = ((r1 mod 65536) mod W - 696 * k / 100) px, y = -696 px (the division
    toward zero), with the speed (k * 655360 / 100 (toward zero), 1310720) (20 px a frame down);
  - r3 is drawn but changes nothing in the world;
  - the rain has one body less; at 0 it ends.
  Each body flies as the launcher's projectile (06, goes off at its first contact) with D 75,
  S 100, offset 0. Open: whether the first body comes in the frame of the use or the next, the
  rest of its flight values (wind, gravity), and a limit when too many bodies are out. The use
  ends the turn at once ("Which weapons end the attack"). Recorded uses: 0.
- give up: see "Give up" below.
- shield: the team's characters take no damage until its next turn. Known so far (built,
  hardly tested): every character of the team of the character that used it goes into
  a shielded state at the use.
  A shielded character:
  - loses no health from blasts or hits, and does not get sick from clouds;
  - is still pushed by a blast or a hit, but only its vertical speed takes the push: its
    sideways speed after the push is the one it had before;
  - leaves the shielded state (back to standing) at the start of its team's next turn.
  The use ends the turn at once ("Which weapons end the attack"). Open: its body rules while
  shielded (bounce, sliding), water, fall damage. Recorded uses: 1, not checked.
- seeking dart: a third seeker of Block S (built, hardly tested). Not charged: fired at the
  fixed power 43253 (66 hundredths of 65536, rounded down), muzzle 14 px, otherwise as 06.
  Steering "pull and fly" (as the flying seeker), delay 100 ms, steering time 9900 ms; D 100,
  S 100, offset 0, fuse 10000; gravity share 100, no wind. Its target is the character's
  target point as it stands at the shot (Block T, "The target point"), the last one put down.
  Open: whether the use asks for a new point (the recorded uses: 2, not checked), and the
  point when none has been put down in the game.
- flame gun's start (built, hardly tested): b = the character's position moved 3 px in its
  facing direction; u = the unit aim vector (16.16 values, 1 px long). For i = 0 to 7 the point
  b + i * u is tested; the start is the first of them whose pixel is land, or b + 8 * u if none
  is. The speed is 24 * u (as the launcher at full charge).
- aim line: a line drawn along the aim for the rest of the turn; it changes no shot. The line
  shows only for the shots without a flight (the twin gun, the small gun, the quick gun, the
  rapid gun and the like). It is a side mark like light gravity, cleared at the start of the
  side's next turn. While the side has it, every character of the side makes one draw of the main
  generator in each frame, after its behaviour step (built, hardly tested).
- extra time: not used from the panel; it is a box content. When a character picks up a box
  holding it, the time left on the turn clock is doubled at once and play goes on.
- box rain: not used from the panel; it is a box content that acts at pickup. When a character
  picks up a box holding it, 3 to 4 new boxes drop at random places all over the map. Open:
  the exact count, the places and their draws.

### Quick step (built, hardly tested)

A side mark like light gravity (09): the use sets it, a second use clears it, and it is cleared
with the other marks at the end of the turn. Each character has a walk rate w (16.16, start 65536)
and a walk count c (start 0). In every behaviour step in which the character is not walking
(after the state rule), w = 65536 and c = 0. When a frame would make one walk step (03, step 7):
- c = c + w; while c >= 65536: one walk step (03, "Walking"); if the state is then still walking,
  c = c - 65536 and the loop goes on, else it stops;
- then, if the side has the mark, w = w + 1966, kept within 65536 .. 131072.
So without the mark it is exactly one step a frame; with it the walk speeds up over about 33
frames to two steps a frame. Not checked on recordings.

### The self-blast (built, hardly tested)

The character goes off where it stands. Values: 20 clouds of dose 5, D 30, S 100.
- The use puts the character in the state `self_blast`. It waits there while its picture
  sequence runs; the pictures are not given as rules, the cases give the row it ends.
- In the behaviour step in which the sequence has ended, with (x, y) the character's position:
  1. 20 clouds, one after the other: two draws r1, r2 of the main generator; the cloud is made
     at (x + ((r1 mod 65536) - 32768) * 16, y + ((r2 mod 65536) - 32768) * 16) (so within 8 px),
     at rest, dose 5, and then takes its own draw as any new cloud (Block C, "Made").
  2. If the character's health is not 0, it becomes 0.
  3. A blast at (x, y) with D 30 and S 100 (07).
  4. The character dies and is removed (08).
Wait 0 in after_shot (it is gone). Not checked on recordings.

### The nudge (built, hardly tested)

A close hit (Block H, the common rules) made when the use fires, with no damage: centre (x + f * 6
px, y) from the character's position, half widths 12 px and 12 px, damage 0, push (f * ((sin a)
* 30 / 10), -((cos a) * 30 / 10)), a = 45 degrees as a fraction of the 65536 turn (8192), integer
products divided toward zero. Which frame after the press the hit comes in is open (the cases
give it). Wait 0 in after_shot. Not checked on recordings.

### The slow orb (built, hardly tested)

The ball is not a body: it does not move in the movement order, nothing collides with it, and
it has no physics pass. It has a point (x, y), a direction dir (+1 or -1) and a life of 700.
Each frame, in its own step:
1. x += dir * 6 px; y does not change.
2. The life goes down by 20 (not below 0).
3. It ends (removed, no blast, no hole) if the life is 0, or if it hits something (below), or
   if the land is solid at its whole pixel. Otherwise it also ends when x is more than 32 px
   outside the map's left or right edge; while it flies on, the world counts as active.
So it lives at most 35 frames (210 px).
**The hit.** The first body in the movement order whose point is less than 4 px away in x and
less than 20 px away in y (16.16 values, strictly) is hit, if it is a character (standing,
walking, falling, tumbling and the like; whether jumping and roping characters count, and which
other bodies count: open). On the standard settings teammates are hit like anyone else. The hit takes 30 damage and pushes by (dir * ((sin a) * 75 / 10), -((cos a) * 75 / 10)), a = (60 * 65536) / 360 (sin a
and cos a in 16.16, plain integer products, the divisions toward zero), as the nudge's push with angle 60
and strength 75; its effect on the character is that of the close hits (tumbling, damage as a
blast's; not checked). Only one body is hit, and the ball ends with it.
Open: where and in which frame of the use the ball is made, and the character's state while
using it. Not checked on recordings.

### Give up (built, hardly tested)

The use ends the turn at once, with no retreat (09). From that frame on the team of the
character that used it (the team, not its whole side) counts as having no health left for
every rule of 09 that counts health: its bar counts 0 and drops to the end (part 4), and it
gets no more turns, as a team with no characters left; when no other side is left, the game
ends as in 09 part 6. Its characters stay on the map as they are: they are still bodies, can
still be hit and pushed, and lose health as before. Its characters that are waiting for the
turn go back to standing. Not checked on recordings.

### Even-out (built, hardly tested)

The use ends the turn at once, with no retreat (09), and puts up a line of text (09). In the
frame of the use the health is shared out, all in whole points:
1. The teams that count: every team that has not given up and has health left (the sum of its
   characters' `health` above 0). H = the sum of their health; S = the number of sides that have
   at least one such team. Each side gets P = H / S (rounded down).
2. For each side, in side order, with n counting teams on it: each gets P / n (rounded down);
   the rest is handed out in team order: a running count, 0 at the side's start, grows by P mod
   n at each of its teams, and when it reaches n or more, that team gets one point more and the
   count becomes the count mod n.
3. Within each counting team, with c its characters with health above 0 and Q the team's
   share: each of them, in character order, gets Q / c, and one more by the same running count
   (it grows by Q mod c at each, starts at 0 for the team). Its `health` becomes that number,
   up or down. Characters at 0 health and the teams that do not count keep theirs.
4. A character whose health went down counts as a loss of health in this turn by the
   difference, for the messages of 09 ("the team hurt most", the message after a turn with no
   damage). One that went up does not. Whether it also brings a damage display: open.
5. Each character's shown health takes its new value as its goal at once and moves there by
   the steps of 09 ("How the shown health moves").
So only H mod S points are lost; the other roundings are handed out by the running counts. Not checked on
recordings.

### The dive (built, hardly tested)

The character itself is the body. Values: time 500 ms, D 30 (its blast), S 100, hit damage 30,
hit push 100, hit angle 30 degrees.
- Start (the frame the use fires): the time t = 500. The character's x and y lose their fractions
  (whole pixels, toward minus infinity); with walls at the map's sides (01) they are kept 24 px
  inside the map on every side, else, with a roof, only 24 px below the top. Its speed is set to
  the unit direction of the aim (as the launcher's direction, 06 step 1), spin 0. State `dive`.
- Each behaviour step in the state `dive`, with (x, y) the position at the start of the step and
  (px, py) its whole pixels:
  1. The direction (dx, dy) from the aim and the facing now (so up and down steer it), each part
     made -65536, 0 or 65536 (below -32768, between, above 32768); if both are not 0, each is
     multiplied by 3 and divided by 5 (toward zero). Its shape is the straight or the diagonal one.
  2. If t is not 0, t = max(t - 20, 0). If t is still not 0: the shape is cut out of the land at
     (px, py), then hit = whether the shape at (px, py) touches land (so while t runs it digs and
     never hits land). If t is 0: hit = whether it touches land, then the shape is cut out there.
     The shapes are not given as rules: the cases give the land after each such frame (given,
     never compared). Where no land change is given, our own shape: a disc of radius 12 around
     (px, py), the same for both directions (see "Our own shapes" in Block X).
  3. It moves: x = x + 16 * dx, y = y + 16 * dy.
  4. A close hit (Block H, the common rules) with centre (x, y), half widths 24 px and 24 px,
     damage 30, push (f * ((sin a) * 100 / 10), -((cos a) * 100 / 10)), a = 5461 (30 degrees),
     f the facing.
  5. If not hit: hit when x < -512 px or y < -512 px or x - 512 px > the map width (off the map).
  6. Four draws of the second generator (the look only).
  7. If the pixel row of y is at the water line + 8 or below (and the shape did not touch land
     after the last cut): the speed becomes (16 * dx, 16 * dy) and the state drowning (08).
  8. Else, if hit: a blast at (x, y) with D 30 and S 100 (07), the character loses all its
     health and dies (08). One more condition ends it the same way: open.
  Not checked on recordings.

The three tools hiding, box view and doubled damage are used as light gravity (09): no body, wait
0. Doubled damage then works as 09's "Doubled damage". Hiding and box view change nothing that
the cases compare (not checked on recordings).

## Which weapons end the attack

Question 126. "Ends the turn: yes" means the use ends the attack: the retreat follows, or the
turn ends at once for a weapon without a retreat (09, part 6). "No" means the turn goes on
after the use, with the same character, and the character may use another weapon. Built from
the weapons' own entries; the recorded runs of 3a-flow only show "no" uses of tools.

Ends the turn: no.
- rope, spring rope, glider, thruster (tools: the turn goes on while and after they are used;
  04 and 10, block M).
- pick character (09).
- light gravity, quick step, aim line, hiding, doubled damage, box view, extra time, box rain
  (the marks and the at-once effects).

Ends the turn: yes, with a retreat.
- launcher, seeking launcher shot, lobber, flying seeker, launched walker, bouncer, small splitter,
  splitter-5, chop, twin gun, small gun, quick gun, rapid gun, arrow, uppercut, slow orb, dive,
  nudge, dropped charge, trap, walker, flying walker, water flyer, digging walker, bomb strike,
  fire strike, letter strike, trap strike, digger strike, cutter, borer, beam, swing,
  split-on-key bouncer, big bouncer, flame gun, splitting walker, heavy drop strike, fire
  bottle, poison walker, urn, flock strike, bouncing strike, herd, rarer walker, heavy block,
  seeking dart.
  (For a weapon with several shots, after the last shot, as the twin gun and the arrow.)

Ends the turn: yes, at once (no retreat).
- shake, even-out, sea rise, sky fall, pass, give up, shield, self-blast.
- jump-to (no retreat, block T).

Open: beam pack (several beams in one use; whether the turn ends after the last is not
known).

## Records

One record per weapon, our own field names. Only the blocks written so far are filled in.

| field | meaning | launcher | bouncer | twin gun | arrow |
|---|---|---|---|---|---|
| use | how the fire key acts | charged | charged | on the press, 45 frames firing | on the press, shot 1 frame later |
| muzzle | start distance from the character along the throw (px) | 14 | 0 | 0 | 6 |
| gravity share | % of the world's gravity | 100 | 100 | none | 0 (200 off the map) |
| wind share | % of the turn's wind | 100 | 0 | none | 0 |
| air keep | % of the speed kept each frame in the air | 100 | 100 | none | 100 |
| sway | random push in flight | 0 | 0 | none | 0 |
| goes off on contact | with land and characters | yes | no | none (no body) | stops, hits, no blast |
| floor bounce | % kept, reversed, at a top or bottom contact | none | the setting: 30 or 60 | none | none |
| wall bounce | % kept, reversed, at a side contact | none | 60 | none | none |
| friction share | % of the world friction | none | 100 | none | none |
| sideways-turn chance | % chance per bottom contact | none | 0 | none | none |
| fuse | ms; "setting" = the character's fuse setting | 9000 | setting | none | none |
| rest time | ms after the fuse, counted only while lying still | 0 | 0 | none | none |
| blast damage | D of 07 | 50 | 50 | none (hit box: 25) | none (hit: 15) |
| push strength | S of 07 | 100 | 100 | none (hit push: 100) | none (hit push: speed / 4) |
| damage spread | % (07) | 0 | 0 | 0 | 0 |
| height offset | the blast point moves down offset * D / 200 whole px | 0 | 10 (2 px) | none | none |
| pieces | how many come out of the blast | 0 | 0 | 0 | 0 |
| ends the attack | starts the retreat (09) | yes | yes | after the second shot | after the second shot |
| from the rope | can be used while hanging (04) | yes | yes | no | no |
| shots per use | | 1 | 1 | 2 | 2 |
| line range | steps of 1 px | none | none | 32767 | none |
| line reach across | px (a trap: 8) | none | none | 16 | none |
| line minimum distance | px ahead before a body counts | none | none | 10 | none |
| hit box | half side px: larger of 16 and damage times the damage factor | none | none | 25 | none (turned outline) |
| hit damage | at the centre of the box | none | none | 25 | 15 |
| hit push | % (push = push% * step / 30) | none | none | 100 | speed / 4 |
| hit state | the state a hit sets | none | none | tumbling | blown |
| hole | D of 07's hole at the meeting point | at the blast | at the blast | 25 | none (becomes land) |
| aim jitter | random turn of the aim per shot | 0 | 0 | 0 | 0 |
| start speed | px per frame along the aim | 24 x power | 24 x power | none | 20 |
