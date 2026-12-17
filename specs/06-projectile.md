# 06 The launcher shot: aiming, firing, flight (milestone 2)

This file covers one weapon, the launcher: how its aim and power are set, where the projectile
starts and how fast, how it moves each frame (gravity, wind, water), what stops it, and when it
leaves the game. What its blast does is 07. Constants are those of the standard settings unless the
case header says otherwise; header names in `code font` are case keys (05).

The projectile is a body of its own. It has a position (x, y) and a speed (vx, vy) in the same
16.16 units as a character, an "in water" flag, and a fuse clock. It has no state words, no facing
and no resting behaviour that matters (it is always moving until it is spent).

## Values

| name | standard value | meaning |
|---|---|---|
| aim step | 512 | change of the aim per frame with up / down |
| charge step | 873 | power added per frame while charging |
| full power | 65536 (1.0) | power at which the shot goes by itself |
| muzzle distance | 14 px | the projectile starts this far from the character along the aim |
| speed factor | 24 | the start speed is 24 px per frame times power along the aim |
| water damping | 52428 (0.8) | speed kept each frame in the water |
| fuse | 9000 (ms) | the projectile goes off by itself when this runs out (20 per frame) |
| blast | damage 50, strength 100 | used by 07 |

The projectile takes the full `gravity` and the full wind, and keeps its speed in the air.

The wind is a fixed value for a whole turn (`wind`, a 16.16 speed change per frame, positive to
the right). Recorded turns have values from -18724 to 18724 (multiples of 1872 or 1873 seen).

## The movement order

The projectile is added at the back of the movement order when it is made. So in every physics pass it
moves after all characters, and the characters it can run into are where their own move of this
pass has left them. (All 535 launcher projectiles of the recordings were listed after every
character.)

Within a frame the parts of 00 "Frames" become, for several bodies:
1. the physics pass of every body, in the movement order;
2. the input events (they may make a projectile: from the rope);
3. the behaviour step of every projectile (its fuse, its blast: 07), in the movement order;
4. the behaviour step of every character, in a fixed order that does not follow the movement order:
   team by team, and within a team by the character's number in its team. This is the order of
   the `c<k>_` numbers of 05, and it does not change during a run (they may make a projectile:
   from the ground). Measured: in every recorded frame the characters took their behaviour steps in exactly
   this order, also in the many frames in which the movement order (02, 08) was different.
5. the frame counter goes up.
A projectile made in part 4 has its first behaviour step in the next frame; one made in part 2
has it in the same frame.

## Aiming

The aim A is the same value as the ground aim of 04 (`aim`): 0 points straight down, 32768
level, 65536 straight up, on the side the character faces.

- With the launcher selected and weapons enabled, in an idle state (03), up adds 512 and down
  takes 512 per frame (one per frame, no repeat delay), and the state becomes aiming. Then A is
  rounded down to a multiple of 512 and kept within [0, 65536]. There is no aim floor (unlike the
  rope's).
- Entering aiming (by a key or by itself after the idle time, 03 step 3) sets the power to 0 and
  rounds A down to a multiple of 512. Nothing else is clamped on entry.
- In the charging and firing states, and in after_shot and shot_done (every row with
  `weapon_in_use` 1), the up and down keys still change A by 512 a frame in the
  same way (rounded down to a multiple of 512, kept within [0, 65536]), but the state stays
  what it is: no aiming entry, no power reset. This happens in the direction-key part of the
  behaviour step, before the charging step and before the projectile is made, so the shot uses
  the aim of its own frame. Recorded: 637 charging or firing rows with up or down held; 619
  changed A by exactly 512 the right way, and the other 18 (one shot) held up with A already
  at 65536. In after_shot and shot_done: b118 (after_shot and shot_done, up, +512 each) and b459
  (shot_done, down, -512), and in the whole-turn recordings 2 more launcher rows at 65536 (kept).
  A walk key (left or right) held in the same frame stops it (not recorded).

## Charging and firing

Three new states follow each other (new words for the `state` column, 05): `charging`, `firing`,
`after_shot`.

1. **Fire pressed** (input event `in_fire`) in standing, walking, aiming or waiting, with the
   launcher selected and weapons enabled: the character first turns to the walk key held this frame
   (if exactly one of left / right is held), the state becomes aiming if it is not already (the
   entry rule above, power 0), then the power is set to 0 and the state becomes charging.
2. **Charging**: in the behaviour step of every frame that starts or ends up in charging,
   including the frame of the press, the power goes up by 873. If it reaches 65536 or more, it
   becomes exactly 65536 and the state becomes firing (in that behaviour step).
3. **Fire released** (input event `in_fire_up`, new in 05) while charging: the state becomes
   firing at once (input part of the frame). The power keeps its value: the behaviour step of
   this frame no longer charges.
4. **Firing**: the projectile is made in the second behaviour step that starts in the firing
   state. In the same step the state becomes after_shot.
   - Released on frame R: firing on row R + 1, the projectile and after_shot on row R + 2.
   - Full power reached in the behaviour step of frame F: firing on rows F + 1 and F + 2, the
     projectile and after_shot on row F + 3.

5. **Fire pressed again** in charging, firing, after_shot or `shot_done` (the second state after the
   shot, 08): nothing happens. No new charge starts, and the state and power stay as they are.
   Only the states of step 1 (standing, walking, aiming, waiting) start a charge. Recorded:
   974 presses in firing and 1 in after_shot, every one without effect. None was recorded in
   charging or `shot_done`; for those two the rule is not recorded.

So a press on frame P gives power 873 on row P + 1, 873 * k on row P + k while charging, and at
most 75 charging rows (873 * 75 = 65475); the 76th step reaches full power.

Checked on the recordings: of the 519 launcher shots from the ground, 488 had the press inside
the recorded history (the other 31 were pressed before the history starts).
In all 488 the power was 873 times the number of charging steps, 0 mismatches; 447 were
released (firing one row, then the projectile), 41 reached full power (75 charging rows, firing
two rows, then the projectile).

### More rules for the shot states

- **The weapon use fact.** `weapon_in_use` (05) stays a given fact in shot runs, as in 03 and 04.
  It is not computed from the shot; it is set and cleared by turn logic outside the character. What
  it does here:
  - In the idle states it blocks the fire press. A fire press in standing, walking, aiming or
    waiting while it is 1 does nothing at all: no charge, and no turn to the walk key. The same
    holds with weapons disabled or no weapon selected.
  - In the idle states it blocks up and down (03).
  - In charging, firing, after_shot and shot_done, up and down change the aim (see "Aiming") only while it is 1.

  Recorded over the 521 fire presses that started a launcher charge on the ground:
  - it became 1 in the frame of the fire press;
  - it stayed 1 in every row of charging, firing, after_shot and `shot_done`;
  - it became 0 in the frame the character left those states: standing after `shot_done` in 513;
    blown or tumbling from a blast in 8.
  - The idle count stayed 0 in all those rows.
  - No fire press was recorded while it was 1, because no key events are given during a weapon
    use (04).
- **The no-turn event** works as in 04. In the frame of a fire press it stops the turn to the held
  walk key of step 1. The state and power change as usual. This is not recorded. One
  recorded fire press had a walk key held; it had no no-turn event, and the character already
  faced that way.
- **Walk keys in charging and firing.** While left or right is held in these states, the
  direction-key part of the behaviour step does nothing at all: no turn, no walk step, and no aim
  change by up or down held in the same frame. Face events (03) still turn the character.
  Recorded: 2 launcher rows with a walk key held while charging or firing. Weapons that take the
  same charging and firing path add 656 more rows, 347 of them with up or down held as well. In
  all 658, aim and facing were kept.
- **Moving in a shot state.** A character in charging, firing, after_shot or `shot_done` that is
  moving at the end of its behaviour step becomes falling. This is "every other state" of 03,
  step 9. The step of its own state (charging, firing with the projectile, after_shot) runs first
  in that frame. After that the shot sequence is over: falling and landing follow 02 and 03.
  Recorded: no launcher shot. Weapons with a longer after_shot (08) gave 72 cases of after_shot
  becoming falling, all as this rule says. The other shot-state rows that ended moving were blast
  hits (07).
- **Press and release in one frame.** The events take effect in the order they came.
  - Press first: charging with power 0, then the release makes it firing. The shot leaves two
    rows later with power 0: speed (0, 0), placed 14 px out along the aim.
  - Release first: the release does nothing (not charging yet), then the press starts a normal
    charge.

  Case rows give counts, not order. If a row has both events, take them as press first. No
  recorded frame had both (0 in the 521 recorded presses).
- **Firing from the rope** needs the launcher selected and weapons enabled (`weapons_on`). The
  weapon use fact is not checked there. Nothing in the character stops a second shot from the rope
  in a later frame while weapons stay enabled and the launcher stays selected. With the standard settings a
  second shot never comes: in all 16 recorded rope shots, `weapons_on` became 0 and `weapon`
  became none in the frame of the shot.
- **The character's own columns at a use from the rope.** The rule, for the frame of the fire
  event: `power` becomes P, the value of step 3 of "The start of the flight (from the rope)" below
  (P = L / 24 of the character's own speed); for an `other` weapon it becomes its `o<j>_power`
  (3276 in most recorded uses). `weapon_in_use` is 0 before and after. The state stays rope, the
  rope stays attached (`rope_on` 1) and swings on as in 04, with the speeds the shot did not
  change. Given by the case, not predicted: the next row shows `weapon` none, `weapon_raised` 0
  and `weapons_on` 0 (the weapon is put away and weapons are off for the rest of the turn), and
  they stay so. A fire event on the rope then uses nothing more. The roping itself is not ended
  by the use: after letting go, the fire event in rope_fall shoots the rope again exactly as in
  04, whatever `weapon` and `weapons_on` say (it needs only no shot flying and the shot count of
  04, unlimited in the recorded games), and the character can hang on, let go and shoot again
  for the rest of the turn. Recorded (whole-turn runs of the 1g export before cutting, 55 uses
  from the rope: 5 of the launcher, 50 of other weapons): all 55 show the values above on the next
  row and keep `weapon` none and `weapons_on` 0 to the end of their run (up to 252 rows); 92 fire
  events in rope_fall came after a use: 87 shot the rope (`shot_flying` 1 on the next row), 3
  shot it and it took hold in the same frame (rope on the next row), 1 came with a shot already
  flying, 1 in the frame the turn ended. No fire event came on the rope after a use. (The earlier
  "no re-shoot" here was a counting error: it looked for the state rope_shot, which a shot from
  the air does not enter.) Which other weapons may be used there: for later (a weapon spec).

What happens to the character after the shot (how long after_shot lasts, the end of the turn) is
part of 08.

## The start of the flight (from the ground)

At the moment the projectile is made (the character's behaviour step, after its physics pass and
this frame's inputs), with the character at (x, y), facing f, aim A and power P:

1. The direction angle a = A / 2 when facing right, (131072 - A) / 2 when facing left (as for
   the rope, 04).
2. S = sin a, C = cos a (00).
3. Start position: (x + 14 * S, y + 14 * C) (ordinary integer products of the 16.16 sine by 14).
4. Start speed: vx = mul(S, P) * 24, vy = mul(C, P) * 24 (mul first, then the whole number 24).
5. The fuse clock starts at 9000, the "in water" flag at 0.

The projectile does not move in the frame it is made. Its first physics pass is in the next frame.

Worked example (recorded). Character at (62488576, 33554432), facing left, A = 49152, P = 46269.
a = (131072 - 49152) / 2 = 40960; S = sin 40960 = -46340, C = cos 40960 = -46340. Start
(62488576 - 648760, 33554432 - 648760) = (61839816, 32905672). mul(-46340, 46269) = -32717 (the
product -2144105460 divided by 65536 is -32716.8, rounded down), times 24: -785208 on both axes.
Recorded: (61839816, 32905672, -785208, -785208).

Checked: 519 of 519 shots from the ground, start position and speed exact.

## The start of the flight (from the rope)

Fire with the launcher selected while on the rope (state rope) launches at once, in the input part
of the frame, with no charging. The aim plays no part: the character's own speed (vx, vy) after
this frame's physics pass gives the direction and the power.

1. L = the length of (vx, vy) by the coarse square root of 07 ("Lengths").
2. The unit direction (ux, uy) = (div(vx, L), div(vy, L)) (00), or (0, 0) when L is 0.
3. P = L / 24 (integer division toward zero). If P < 655 the direction becomes straight down:
   (ux, uy) = (0, 65536).
4. Start position (x + 14 * ux, y + 14 * uy); start speed vx = mul(ux, P) * 24, vy = mul(uy, P) * 24.

Because the projectile is made in the input part, its own behaviour step (fuse, 07) already
runs in this frame (its fuse reads 8980 at the end of the frame); its first physics pass is in
the next frame. The character's position and speed used are those after its physics pass of
this frame (the input part comes after the physics pass, 00 "Frames"). Checked: 16 of 16
launcher shots from the rope, start position and speed exact with these values (and wrong with
the values from before the physics pass or after the behaviour step in 12 and 16 of them).
Firing from states outside milestone 2 uses the same rule; not recorded. From crouch,
jumping, landing, falling or stop_pause the launcher cannot be fired: nothing happens.

## The physics pass of the projectile

In every frame after the one it was made in, in its place in the movement order:

1. **Water or gravity.** If the pixel row of y is below the water line (`water_line`, strictly
   greater), the water step of 02 applies, with this body's numbers: if its "in water" flag was 0
   before this frame and it skims (abs(vy) * 3 < abs(vx), abs(vy) < 8 px and
   abs(vx) > 6 px) and its outline is free at (x, water line * 65536), then vx = mul(vx, 52428),
   y = water line * 65536, vy = -vy, and the gravity step below runs as usual. Otherwise vx =
   mul(vx, 52428), vy = mul(vy, 52428) + 19660, the "in water" flag becomes 1, and there is no
   gravity step and no wind.
2. **Gravity step** (in the air): vy = vy + gravity (15728). Then the wind: let w = the turn's
   wind. If w > 0 the projectile's outline is tested one pixel to the right, (x + 1 px, y);
   otherwise (w <= 0) one pixel to the left. If that place is free, vx = vx + w.
3. **The move**: the sweep of 02 ("Moving through a frame"), with the projectile's outline
   (below) tested against the land and the characters. What a contact does is below. At most
   two contacts are handled, as in 02.
4. **Kill line**: if the "in water" flag is 0 and the pixel row of y is at or below the kill line
   (`kill_line`), y becomes the kill line * 65536 and the "in water" flag becomes 1.
5. **Speed cap**: vx and vy are each clamped to plus or minus `speed_cap` (32 px), after the
   move. (Wind can push vx past it within one frame; the move uses the unclamped speed.)

Order inside step 2 matters: gravity is added before the wind test, and the wind test uses the
position before the move.

Checked: 24,151 of 24,151 recorded flight frames of launcher projectiles exact (position and
speed), 22,615 of them with wind, 10 where the wind test found land beside the projectile (no
wind added), 731 in the water (including skims).

### The projectile's outline

A solid block 7 pixels wide and 5 tall centred on its anchor pixel (pixel of x, pixel of y): the
columns from ax - 3 to ax + 3 and the rows from ay - 2 to ay + 2. "The outline is blocked" means
one of its 35 pixels is a solid land pixel (01) or lies inside a character's outline (01, the
character at the position it has at that moment).

A character that already overlaps the projectile's outline at the start of a sweep is ignored
for that whole sweep (it does not stop it). The wind test of step 2 uses the same rule at the
starting position. (No recorded frame had such an overlap.)

### Contact

The first contact in a frame, with land or with a character, spends the projectile. Its speed is
not changed, and the move goes on with the rest of the frame share exactly as in 02: the next
sweep starts from the snapped position and usually ends at once with a second contact. The
position where the move ends is the blast point (07). A spent projectile goes off in its
behaviour step of the same frame (below); it never moves again.

The character it touched gets nothing from the contact itself: no speed, no state change. Only
the blast acts on it.

Worked example (recorded). Projectile at (35165103, 6545866), speed (-660566, -26848), wind 5617;
a standing character at (34144256, 6684672) (pixel (521, 102)), no land near.
- Gravity: vy = -26848 + 15728 = -11120. Wind 5617 > 0: the outline at (x + 1 px, y) is free, so
  vx = -660566 + 5617 = -654949.
- Sweep: target (34510154, 6534746), x is the major axis, step -1 px. The steps go to x = 535.0,
  534.0, ... 529.0 px with y following (6544111, 6542998, ..., 6537435 at 529.0). At x = 528.0 the
  block's left column 525 meets the character's outline (rows 97 to 101 of the block are rows -5
  to -1 of the character, half width 4, columns 517 to 525): contact, face left. The projectile
  is put at (529.0 px, 6537435) = (34668544, 6537435) and the frame share left is 15849.
- Second sweep: its first step left is blocked again: second contact, the move ends.
- Recorded blast point: (34668544, 6537435).

Checked: 502 recorded projectiles ended at a contact with land or a character; all 502 blast
points exact (351 first touched land, 151 a character; 488 frames had two contacts, 14 one,
with the second sweep reaching its target).

### Other bodies

Other kinds of bodies (outside milestone 2) can also stop the projectile. Their outlines are not
part of this file; milestone-2 cases leave out every shot that comes near one (25 of the 535
recorded shots ended on one).

## The behaviour step of the projectile

The projectile's behaviour step comes after the frame's input events and before every
character's behaviour step (07, "When"). In it, in this order:

1. **Fuse**: if the fuse clock is not 0 and the projectile is not in the water, it goes down by
   20; if that brings it to 0 or below it becomes 0 (and nothing more happens to the fuse this
   frame). If the clock was already 0, the projectile is spent now. (So the launcher goes off
   by itself in the air 451 frames after it was made. No recorded shot flew that long.)
2. **Far off the side**: if abs(pixel of x - land_width / 2) >= 12500, it is spent (never reached).
3. **Under the kill line**: if the pixel row of y is at or below the kill line, the projectile is
   removed: no blast. (8 recorded shots drowned this way.)
4. **Spent**: a spent projectile goes off now at its position (x, y) and is removed (07).

**Nothing goes off under water.** Once its "in water" flag is 1, a projectile never blasts: its
fuse stops (step 1), so it cannot run out there; from then on its outline meets nothing, so no
contact can spend it; and it sinks with the water step, drawn as it is, until it reaches the kill
line, where step 3 removes it without a blast. A skim (the flag stays 0) is not "in water".
(Recorded: 8 shots drowned, none blasted after reaching the water. A contact in the very pass in
which the flag is set was not recorded.)

Leaving the map at the sides or the top does nothing by itself: the land outside the grid is
empty (01), so the projectile flies on, falls, and ends in the water or on the fuse.

## Random draws

No draw changes a launcher run, and the cases carry no random generator (05). For a later
milestone that specifies it (00), the draws on the main generator are: one at the fire press, one
when the projectile is made from the ground (none from the rope), two in each projectile
behaviour step while it is moving and not in the water, and the blast's (07). Measured: 22,554 of
23,279 lone flight frames had exactly 2, the 725 in the water 0; 505 of 535 launch frames 1.

## Not covered

- The aim fold-over option (off in the standard settings; 04).
- The bounce-back charging option (off).
- Weapons other than the launcher.
