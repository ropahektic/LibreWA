# 02 Flight and contact (milestone 1a)

This file is the physics pass of a character that is not hanging on a rope: what happens to its
position and speed in the first part of every frame (00, "Frames"), and how it responds when the
move runs into land. States are named as in 03 (standing, walking, crouch, jumping, falling,
sliding, tumbling, landing, getting_up, rope_fall). Constants are those of the standard settings
unless the case header says otherwise; the header names in `code font` are the case keys.

## Values the pass uses

| name | standard value | meaning |
|---|---|---|
| gravity | 15728 (0.24 px) | `gravity`: added to the downward speed each frame |
| friction | 62914 | keeps this much of the speed along a surface at a contact |
| wall bounce | 39321 | keeps this much of the speed reversed at a side contact |
| floor bounce | 0 | keeps this much of the vertical speed reversed at a floor or ceiling contact |
| step friction | 58981 | friction times 30, divided by 32 (rounded toward zero): speed kept after a 1 px step over a wall |
| stop threshold | 26214 (0.4 px) | `stop_threshold`: after a bounce, a speed whose abs(vx) + abs(vy) is below it becomes 0 |
| speed cap | 2097152 (32 px) | `speed_cap`: each speed component is clamped to plus or minus this at the end of the pass (0 = no cap) |

## The pass, step by step

All of the following happens in this order. Steps 1 to 3 decide whether anything moves at all.

1. **Resting skip.** A character that came to rest in an earlier frame (step 8 sets its resting
   mark) looks at the world again only once every 13 frames while it is not moving (00): it skips
   its whole pass (nothing below happens, the mark stays) unless the frame number plus its place
   in the movement order (08) is a multiple of 13. So a resting character whose land is cut away
   starts to fall up to 12 frames late, on a frame set by its place. When the pass does run, the
   mark is cleared first. The place is given on every case row (`list_index`); the frame number
   is never negative, so the remainder is the ordinary one.
2. **Flags cleared.** The "in water" flag is remembered and then cleared, and so is the "gravity
   applied" flag.
3. **Water or gravity.** If the character is in the water region (see "Water" below) the water
   step replaces gravity. Otherwise the gravity step runs:
   - If both speeds are 0 and the outline is blocked one pixel lower (01, at (x, y + 1 px)), the
     gravity step does nothing at all: no gravity, the flag stays 0. This is what keeps
     a standing character still.
   - Otherwise: vy = vy + gravity; the "gravity applied" flag becomes 1.
4. **The move.** The character moves through the frame as described in "Moving through a frame".
   At most two contacts are handled in one frame; see there.
5. **Water kill line.** If the "in water" flag is 0 and the pixel row of y is at or below the kill
   line (`kill_line`), y is set to exactly that row (kill line times 65536) and the "in water" flag
   becomes 1. (The character then drowns in the behaviour step; a run ends there.)
6. **Speed cap.** vx and vy are each clamped to the range from minus the cap to plus the cap.
7. **Support check.** If vx and vy are both 0 and the outline is blocked one pixel lower, the
   "gravity applied" flag is cleared. A character stopped in mid-air (for instance after hitting
   its head) keeps the flag, so it still counts as moving.
8. **Resting mark.** If the character is not moving (00), the resting mark becomes 1.

## Moving through a frame

The move uses a "frame share" t, which starts at 1.0 (65536). It repeats the following sweep
while t is not 0, counting contacts; after the second counted contact it stops even if t is not 0
(the rest of the frame is then lost). A sweep that ends without a contact sets t to 0.

### One sweep

Start point (sx, sy) = the current position. Target: tx = sx + mul(vx, t) and ty = sy +
mul(vy, t), where each addition saturates (a result beyond the 32-bit range is clamped to the
largest or smallest value instead of wrapping).

- **Short move.** If the target lies in the same pixel as the start on both axes, the character
  goes straight to the target, t becomes 0 and nothing is tested (even if it overlaps land).
- **Long move.** Otherwise the move walks pixel by pixel along its major axis and tests the
  outline at every pixel it enters:
  - The whole move is mx = tx - sx, my = ty - sy. The major axis is y if abs(mx) < abs(my);
    otherwise (also on a tie) it is x. Call the major-axis length L (abs of my or mx).
  - A tracking point (cx, cy) starts at the start point. The step is +1 px if the major
    coordinate goes up (start smaller than target) and -1 px otherwise. "Progress" starts at 0.
  - Each step (described for a y-major move; an x-major move is the same with the axes swapped):
    1. Next major coordinate: if the target is still 1 px or more away from cy, the next value is
       cy plus the step, then rounded down to a whole pixel (fraction bits cleared). Otherwise the
       next value is the target ty itself.
    2. Test the outline at (cx, next y). If blocked, this is a **major contact**: the face is
       "top" when the step is upward and "bottom" when downward. The position becomes (cx,
       cy') where cy' is the first value of cy's pixel (fraction 0) for an upward step and the last
       value of cy's pixel (fraction 65535) for a downward step. t becomes t - mul(t, progress)
       with the progress of the previous step. The sweep ends with this contact.
    3. Otherwise progress = div(L - abs(ty - next y), L): the share of the major length covered.
       The minor coordinate follows: next x = sx + mul(mx, progress).
    4. If next x is in a different pixel from cx, test the outline at (next x, next y). If
       blocked, this is a **minor contact**: the face is "left" when the whole move goes left (tx
       < sx) and "right" otherwise. The position becomes (cx', next y) where cx' is the first
       value of cx's pixel for "left" and the last value of cx's pixel for "right". t becomes t -
       mul(t, progress) with the progress just computed. The sweep ends with this contact.
    5. The tracking point moves to (next x, next y). If next y equals ty the walk is over.
  - A walk that reaches the target without a contact puts the character exactly at (tx, ty) and
    sets t to 0.

Faces in short: top = moving up into land above, bottom = moving down onto land, left = moving
left into land, right = moving right into land.

Worked example (x-major, no contact). Start (100.5 px, 50.25 px) = (6586368, 3293184), speed
(2.5 px, 0.5 px) = (163840, 32768), t = 1.0. Target (103.0, 50.75) = (6750208, 3325952). mx =
163840, my = 32768, x is major, L = 163840, step +1 px. Step 1: next x = 100.5 + 1 = 101.5 px,
rounded down to 101.0 px (6619136); test at (101.0, 50.25). progress = div(163840 - 131072, 163840) =
13107; next y = 3293184 + mul(32768, 13107) = 3293184 + 6553 = 3299737, same pixel 50: no second
test. Step 2: next x = 102.0 px, test; progress = div(163840 - 65536, 163840) = 39321, next y =
3293184 + 19660 = 3312844 (pixel 50, no second test). Step 3: the target is exactly 1.0 px away
(not less), so next x = 102.0 + 1 px rounded down = 103.0 px, test; progress = 65536; next y =
3325952 (pixel 50 again). Next x equals tx: the walk is over and the character is at the target.

### What a contact does

A contact first gets the character's contact response ("Responses" below), which changes the
speed (and maybe the state). Each contact counts towards the limit of two. Then the next sweep
starts from the snapped position with the new speed and the remaining t.

## Responses

Every contact with land, in any state, starts the same way:
- A rope shot that is still flying is cancelled; the turn's "rope attached" mark is cleared and
  the shots left become 0 (04).
- A character in the rope_fall state switches to tumbling first (its angle becomes 0), and then
  is treated as tumbling below.
- The values used below are taken now: the contact position (x, y) (already snapped), vy, and the
  absolute speeds ax = abs(vx), ay = abs(vy) (here ax is a speed, not 01's anchor column).

Then the response depends on the state:

### Jump and falling ("landing group")

- **Top face**: both speeds become 0. Nothing else: no bounce. The character keeps
  its state; with nothing below it falls again from the next frame.
- **Bottom face**: the state becomes landing (03 picks the short or long recovery by abs(vy) at
  this moment, before the speeds are cleared), then both speeds become 0. Done.
  Exception, with the option "land needs support" (`land_needs_support`; standard settings: on): if
  the outline is free one pixel below the contact position, it does not land; it goes on to the
  plain rebound instead (and keeps its state). This happens at corners, where a minor contact
  reports a bottom face although there is no floor directly below.
- **Left or right face**: if vy > -65536 (it is not rising by a whole pixel per frame or more) and
  the outline is blocked one pixel lower, it lands exactly as on a bottom face (state landing,
  speeds 0). Otherwise the plain rebound.
- After a plain rebound, a falling character (not a jumping one) may turn round (see "Facing").

A jumping character never steps over an edge in the plain rebound below; a falling character
does.

### Sliding, tumbling and blown ("tumbling group")

(Blown is the state of a character thrown by a blast; milestone-1 runs may start in it. Its first
contact handled here turns it into sliding or tumbling by step 5. Everything said here for blown
holds for skimmed too, the state a water skim sets ("Water").)

In this order:
1. The largest contact speeds since the character last stood are updated: the side peak becomes
   the larger of itself and ax, the vertical peak the larger of itself and ay (columns
   `max_contact_vx`, `max_contact_vy`).
2. **Hurt (fact only).** If the face is top or bottom and the fall-hurt value (03) is not 0, the
   contact hurts when ay >= 8 px + gravity - 1 unit (that is ay >= 540015 with standard gravity).
   Hurting does not change the motion.
3. **Steep hard landing.** Let lim = abs(vy / 20) (division rounded toward zero first). If the side
   peak < lim and vy >= gravity + 8 px (vy >= 540016 with standard gravity; a downward speed, any face), the speeds
   become 0, the "hard landing" mark is set and the state becomes getting_up (the hard
   variant). Done; no rebound.
4. Otherwise the plain rebound.
5. Then, on every face but top (on top faces too when the header value `head_contact_rule` is
   not 0; standard settings: 0), the state becomes tumbling if abs(vx) >= 5 px (327680) after the
   rebound and the header value `fast_flight_rule` is 0 or more (standard settings: 0), else sliding
   (only changed when different; entering tumbling sets the angle to 0).
6. Facing (below).

### Any other state

The plain rebound, then facing.

## The plain rebound

- **Top or bottom face**: vx = mul(vx, friction); vy = -(mul(vy, floor bounce)) (always 0 here,
  since the floor bounce is 0).
- **Left or right face, in the jumping state**: vx = -(mul(vx, wall bounce)); vy = mul(vy,
  friction). The negation comes after the multiplication and its rounding.
- **Left or right face, in any other state**: first try to step over the edge. Let
  dx = +1 px if vx >= 0, else -1 px.
  1. If the outline is free at (x + dx, y - 1 px): move there, set vx = mul(vx, step friction),
     leave vy as it is. Done (and the resting mark is cleared if it was set).
  2. Else, if the outline is free at (x + dx, y + 1 px): move there the same way (vx times step
     friction). Done.
  3. Else the jumping-state bounce above.
- **Afterwards, always**: if abs(vx) + abs(vy) < stop threshold, both speeds become 0.

For an x-major walk the roles swap: step 2's major contact is on the x axis, face "left" for a
leftward step and "right" for a rightward one, snapping cx (position (cx', cy)); step 4's minor
contact is on the y axis, face "top" if the whole move goes up (ty < sy) and "bottom" otherwise,
snapping cy (position (next x, cy')).

Worked example (a recorded frame). A sliding character on a flat floor (land rows 177 and below
solid) at x = 622.0 px (40763392), y = 170.99998 px (11206655), vx = 199580, vy = 0.
- Gravity: the speeds are not both 0, so vy = 15728.
- Sweep 1: target (40962972, 11222383); y moves from pixel 170 to 171, so a long move; x is major
  (199580 > 15728), L = 199580, step +1 px. Step: next x = 623.0 px (40828928); the outline at
  (623.0, 170.99998) is free; progress = div(199580 - 134044, 199580) = 21520; next y = 11206655 +
  mul(15728, 21520) = 11211819, pixel 171, which differs from 170, so test (623.0, 171.08):
  blocked. Minor contact, face bottom; position (40828928, 11206655); t = 65536 - mul(65536,
  21520) = 44016.
- Response (sliding, bottom): vx = mul(199580, 62914) = 191595, vy = -(mul(15728, 0)) = 0; the sum
  is above the stop threshold; 191595 < 5 px so the state stays sliding.
- Sweep 2: target x = 40828928 + mul(191595, 44016) = 40957609, y unchanged; x enters pixels 624 and
  625 and the outline is free at both: no contact; t = 0.
- End: x = 40957609, y = 11206655, vx = 191595, vy = 0, exactly as recorded.

## The rolling angle

The angle turns as if the character were a ball of radius 16 px rolling at its own speed. It is for
show: no movement rule of milestone 1 reads it. It changes right after the move (step 4) and before
the water kill line and the speed cap, in every pass that runs, in every state, with the speeds as
the responses left them:
- Let V = vx, except when abs(vx) is less than abs(vy) / 3: then V is abs(vy) / 3, negative if vx
  is negative (positive when vx is 0).
- angle = angle + div(V, 6588384). (6588384 is the length of a full turn of that ball,
  mul(16 px, 411774); 411774 is 2 pi as a 16.16 number, rounded down.)
The angle is not reduced to one turn; it may grow beyond 65536 or below 0.

Entering tumbling sets the angle to 0 at that moment (03). When a contact response does so, this
frame's turn is added afterwards; when the fall check of the behaviour step does so, the row shows 0.
Two contacts in one frame can pass through tumbling into sliding: the angle was still reset.

Examples: vx 199860, vy 30826: +1988. vx 0, vy 31456: V = 10485, +104. vx -27796, vy -376701:
V = -125567, -1249. Checked on 127,075 recorded rows with no exception.

## Facing after a contact

After the response (except in the jumping state), if the frame number minus the frame the facing was
last changed this way is more than 10: vx < -26214 makes the facing left and vx > 26214 makes it
right, and either change records the frame number. The vx used is the one after the response.

## Water

**Which step.** A character whose "in water" flag was 0 before this frame takes the water step,
instead of gravity, when the pixel row of y is below the water line (`water_line`, strictly
greater) at the start of its pass. Once the flag has been 1, the character never leaves the water:
it takes the plain water step (below) in every later frame, wherever it is, and it is drowning
(08, "Drowning").

**The test is at the start of the pass.** A move (or a rope swing, 04) can end below the water line
with the flag still 0; nothing happens until the start of the next pass, where the test above runs.
On the rope too: the water test comes first in the rope's pass (04), before its gravity and the
swing, so a character on the rope below the line skims or takes the water step like any other.
(Measured: one character was below the line on the rope, for one frame: the
swing ended 2 px below the line with the flag 0; the next pass skimmed it.)

**The skim.** If the flag was 0 before this frame, the character first tries to skim. All of these
must hold, with vx and vy as they are at the start of the pass (before any gravity):
- abs(mul(vx, 131072)) > 3 * abs(vy) (131072 is the skim factor, 2.0: in effect 2 * abs(vx) >
  3 * abs(vy));
- abs(vy) < 524288 (8 px);
- abs(vx) > 393216 (6 px);
- the outline (01) is free at (x, water line * 65536).
Then:
- vx = mul(vx, 52428) (0.8 of it is kept);
- y = water line * 65536 (x is unchanged);
- vy = -vy;
- the "in water" flag stays 0;
- the state becomes skimmed (a state change, with its effects: a rope is let go, 03);
- health does not change, and the skim itself changes neither the fall-hurt value (only the rope
  effect of 03 can) nor the facing (the behaviour step's skimmed rule can, 03).
Then gravity acts in the same frame as usual (vy = -vy + gravity), and the rest of the pass runs
normally: the move from the water line with the new speeds, with contacts as for any skimmed
character (tumbling group), the speed cap and the support check.

Because each skim keeps 0.8 of vx and turns vy upward, the character flies on and may come down
on the water again. Each new arrival is tested the same way; so the speed and the angle to the
surface decide whether, and how many times in a row, it skims.

**The plain water step** (no skim): vx = mul(vx, d), vy = mul(vy, d) + 19660, and the "in water"
flag becomes 1. d is the character's water damping, the header value `c<k>_water_damping` (05, 08),
between 49152 and 52416 in the recorded games. There is no gravity in that frame. The move then
runs; from the behaviour step of the same frame on the character is drowning (08), and every later
pass is this water step followed by a move that meets nothing.

A character never touches the water without either skimming or drowning, on the rope or off it: there is no third case.
Milestone-1 runs stop at the water.

**Measured** (every frame in which a character with the flag 0 started below the
water line: 1,107):
- the skim factor read 131072 for all 2,966 characters and never changed during a game; it is a
  constant, not a per-character value;
- the four conditions predicted 10 skims and 1,097 plain water steps, and every one happened as
  predicted;
- 10 skims, 10 exact: 9 with a free move (vx, vy, x and y after the pass exactly as above), 1 on
  the rope whose move had a side contact afterwards, exact with the tumbling group's rebound
  (vx = -(mul(668798, 39321)) = -401272, vy = mul(-207470, 62914) = -199170; the speed then made it
  tumbling, 02);
- from tumbling 6, blown 1, skimmed 2, rope 1; all ended skimmed (the rope one tumbling after its
  contact); health and the fall-hurt value unchanged in all 10; one character with facing +1 and
  vx = -414823 had facing -1 after the frame (03, the skimmed rule), the other 8 kept it; the turn
  ended in the rope case only. That turn end is not a rule of the skim: it is turn logic, given by
  the case (`in_turn_end`, 05), like every turn end;
- three characters skimmed twice in a row, each time keeping 0.8 of vx (530868, 424687, 339744;
  819200, 655350, 524272; 836011, then -401272 after the contact, then -321013); none three times;
- all 1,097 plain water steps became drowning in the same frame; no character got out.

Worked example (recorded). A tumbling character starts the frame at y = 45850657 (pixel row 699,
the water line is 696) with vx = 424823, vy = 247230 and the flag 0.
- 2 * 424823 = 849646 > 3 * 247230 = 741690; 247230 < 8 px; 424823 > 6 px; the outline is free at
  the water line: it skims.
- vx = mul(424823, 52428) = 339853; y = 696 * 65536 = 45613056; vy = -247230.
- Gravity: vy = -247230 + 15728 = -231502.
- The move is free: x = 38084068 + 339853 = 38423921, y = 45613056 - 231502 = 45381554.
- Recorded after the pass: (38423921, 45381554), speed (339853, -231502), state skimmed.

## Coming to rest

A character stops moving when a response sets both speeds to 0 (landing, a top-face stop, a hard
landing, or the stop threshold after a bounce) and the support check (step 7) finds land one pixel
below. The behaviour step (03) then turns a stopped jumping, falling, tumbling or rope_fall into
standing, and a stopped slide into getting_up.

## When a fall hurts (fact only)

Only in the sliding, tumbling and blown states (and a rope_fall, which becomes tumbling at its
first contact), only on a top or bottom face, only when the fall-hurt value is not 0, and only
when ay >= 8 px + gravity - 1 unit. The amount of damage is not part of movement. A side contact
never hurts. Jumping and falling characters never get hurt on landing because their contacts are
handled by the landing group; but a falling character that reaches 8 px per frame becomes fast
flight first (03), and from then on the tumbling rules apply.
