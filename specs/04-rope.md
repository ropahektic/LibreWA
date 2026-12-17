# 04 Rope (milestone 1c)

The rope is shot from the character along a fixed direction, sticks where it first meets land,
and from then on the character swings around a pivot on a chain of 8-pixel links. This file
covers aiming, the shot, hanging and swinging, wrapping round land, the rope keys, and letting
go. Free flight after letting go is 02.

## Angles and directions

A direction angle a (a 16.16 number, one full turn = 65536) points along (sin a, cos a) with the
table functions of 00: a = 0 points down, 16384 right, 32768 up, 49152 left. Angles are used
without reducing them first; the table lookup only uses the bits it needs.

## Values

| name | standard value | meaning |
|---|---|---|
| reach | 462 px | `rope_reach`: longest shot and longest rope (other settings: 420 px seen) |
| shots | no limit (negative) | `rope_shots`: the rope count v of the settings; the rope may attach v + 1 times in one turn (rules under "Firing"); a negative value: no limit |
| aim floor | 32768 | `rope_aim_floor`: lowest ground aim |
| rope damping | 64552 | `rope_damping`: speed kept each frame while hanging |
| rope bounce | 39321 | speed kept (reversed) when the swinging character hits land |
| push | 6553 | added by left / right |
| reel step | 4 px | change of length per frame with up / down |
| shortest rope | 10 px | |
| link length | 8 px; at most 64 links | |
| swing cap | 1048576 (16 px) | `rope_speed_cap`: limit of the swing speed (0 = none) |
| ascent gate | 15073 | within this angle of straight up (the character above its pivot), moving on toward the top is damped |
| turn constant | 411774 | the length of a full turn of radius 1, for turning speed into angle |
| turn-end hold | 0 | `turn_end_hold`: a game setting read at the turn's end (below, "Contacts end the turn's rope"); 0 = off; other games: 10 seen |

Aim floor and rope damping come from one rope setting (`rope_mode`): 0 gives floor 13107 and
damping 65208; 1 gives floor 32768 and damping 64552; 2 or more gives floor 49152 and damping
64552. The standard settings use setting 1. The case header gives the results: `rope_reach` (whole pixels,
not fixed point), `rope_shots`, `rope_aim_floor`, `rope_damping` (05).

## Aiming on the ground

The ground aim A runs from 0 (straight down) through 32768 (level) to 65536 (straight up),
measured on the side the character faces. With the rope selected, in an idle state (03), up adds
512 and down takes 512 per frame (one per frame, no repeat delay), the state becomes aiming, and
then A is kept within [aim floor, 65536] and rounded down to a multiple of 512 (A minus its
remainder by 512). (Changing the aim at all needs weapons to be enabled and no weapon use in
progress.)

Entering aiming from standing, standing_b or stop_pause with the rope selected first
keeps A within [aim floor, 65536] and rounds it down to a multiple of 512, in the same way. This
happens before the key's step: an up key that starts the aiming (a walking character first
becomes standing, then aiming) clamps and rounds, then adds 512, then clamps and rounds again.
The same entry clamp applies when aiming starts by itself after the idle time (03, step 3).
Entering aiming from any other state leaves A as it is.

Shot direction from the ground: a = A / 2 when facing right, a = (131072 - A) / 2 when facing
left (integer halves, rounded down; A is a multiple of 512 so the halves are exact). Examples:
A = 32768 facing right gives a = 16384 (level, to the right); A = 49152 facing left gives a =
40960 (up and to the left at 45 degrees); A = 65536 gives a = 32768 either way (straight up).

## Firing

- **On the ground** (standing, standing_b, aiming, walking), with the rope selected,
  weapons enabled and no weapon use in progress: the fire event first turns the character to the
  walk key held this frame (if exactly one of left / right is held and the "no turn" event did
  not come), then the state becomes rope_shot, A is kept within [aim floor, 65536] (no
  rounding here), and the shot starts with the direction above. (Shot
  count and "rope attached" mark are not checked here.)
- **In the air or about to leave the ground** (crouch, jumping, landing, falling, stop_pause),
  with the rope selected and weapons enabled: if no shot is flying and the rope has not attached
  yet this turn, a shot starts along the ground-aim direction above (A and the current facing).
  The state does not change. Otherwise nothing happens. (An option, off in the standard
  settings, would ignore the "attached this turn" mark here.) The mark is cleared again by a land
  contact ("Contacts end the turn's rope"), so after a contact the character may fire from the
  air again.
- **In rope_fall**: if the rope has attached at least once this turn, no shot is flying and the
  shots left are not 0, a new shot starts along the stored next direction ("Letting go"). The
  state stays rope_fall. (No weapon needs to be selected, and `weapons_on` plays no part: it
  works the same after a weapon was used from the rope, 06.)
- Fire in any other state (rope, rope_shot, sliding, tumbling, getting_up) does nothing to the
  rope.

A shot start: if this is the turn's first shot (the rope has not attached yet this turn), the
shots left are set from the settings (the settings value plus one when it is 0 or more; a negative
value is kept as is); the tip length becomes 0, the direction is stored, "shot flying" is set.

### A shot is a weapon use in progress

The given fact `weapon_in_use` (05) changes within a frame as follows, and the idle count (03, step 3)
and the conditions above use the value it has at that moment:
- It becomes 1 when the character enters rope_shot, or enters any other state while a shot is flying
  (example: a crouch that takes off with a shot in the air).
- It becomes 0 when the shot attaches, or when a shot ends while the character is not in rope_shot.
- A shot that misses in rope_shot leaves it at 1 until the character leaves that state (03, step 8).

So in the frame a shot is fired from the ground, the fire event sets the idle count to 0 and it stays 0.
In the frame it attaches (step 2, before the idle count), a character that is not moving and has the
turn, not paused, already counts up by one. In the frame it misses in rope_shot, the count does not
rise. Examples: aiming, idle count 1, fire: next row rope_shot, idle count 0. Rope_shot, idle count 0,
the shot attaches: next row rope, idle count 1. Aiming, fire, attaching in the same frame: idle count 1.

## Which key does what

The rules here speak of events (fire, jump). Which event a key press gives depends on the state. The
cases carry events, so only a program that reads keys needs this:

| key | on the ground or in the air | while hanging on the rope (state rope) |
|---|---|---|
| Space | fire event | jump event: lets go of the rope |
| Enter | jump event | fire event: uses the selected weapon, if it is one that can be used from the rope |

So one key does all the roping: Space shoots the rope; Space again lets go; Space again, in the air,
shoots the next rope, and so on for as long as the character touches no land ("Contacts end the turn's
rope"). It does not matter for this which weapon is selected by then. Letting go and the next
shot are two presses; a held key does not repeat.

While a weapon use is in progress (`weapon_in_use` 1), pressing Space, Enter or Backspace
(the key for jumping straight up) gives no event at all.
Releasing Space still gives the fire released event (06).

There are two modes on the rope:
- **Attached** (state rope): the character swings, bounces off land it hits and stays on the rope
  ("A hit while swinging"). Enter uses the selected weapon, Space lets go.
- **Let go** (state rope_fall): the character flies with no rope. Hitting land makes it fall
  (sliding or tumbling, 02) and ends the roping. Enter does nothing, until Space has shot the rope and it
  is attached again.

Enter uses a weapon only while the rope is attached. Not every weapon can be used from the rope; the
bazooka can (06). After letting go (state rope_fall), no weapon but the rope can be used.

## The shot in flight

Part 2 of the behaviour step (03), after the physics pass, with (x, y) the character's position
now:
1. The shot keeps flying only in these states: standing, standing_b, rope_shot, rope_fall,
   crouch, jumping, landing, falling, stop_pause. In any other state "shot flying" is cleared
   and nothing else happens.
2. The tip length grows by 20 px. Let L be the tip length in whole pixels. If L >= reach, the
   shot is over (missed): "shot flying" cleared.
3. Otherwise the line is probed: for k = 0, 1, ..., L the probe point is (x + k * S, y + k * C)
   where S = sin a and C = cos a are the 16.16 table values (not rounded) and k * S is an
   ordinary integer product. The first k whose probe point lies on a land pixel (01, single pixel
   test of the point's pixel) is the hit. No hit: the shot flies on next frame, probing again
   from the character's new position with the longer tip.
4. A hit at k < 10 ends the shot with nothing attached.
5. A hit at k >= 10 attaches (below); "shot flying" is cleared.

Note that the whole line is probed every frame from where the character is then; the tip is not
a moving object.

Rope_shot state: when no shot is flying any more and nothing attached, rope_shot becomes aiming
if a weapon is still selected, else standing (state rule, 03 step 8). Like the other non-idle ground states, a rope_shot character that is moving at
the final check becomes falling.

### Attaching

With hit index k: the anchor is (x + k * S, y + k * C) (the hit probe point, exact); the rope
length is k px; the link count is n = (k / 8, rounded down) + 1; if n > 64 nothing attaches.
Link 0 gets the bend -a; all other links have bend 0 and wrap mark 0. The character's rope angle
becomes (-a - 32768) taken modulo 65536 (in 0 .. 65535). The shots left go down by one if they
are above 0; the turn's "rope attached" mark is set; the state becomes rope
(entering it clears the push flag; the speeds are not changed). The resting mark is cleared. Attaching happens in part 2 of the behaviour step, so the rope keys
of part 3 already act in the same frame.

A shot can start and attach in the same frame (the fire event comes before part 2 of the
behaviour step), so a character may go from aiming, standing or rope_fall straight to rope
without a row showing rope_shot or a flying shot.

The selected weapon (a given fact, case column `weapon`) can change at the turn's first attach;
read it from the case rows. No rule on the rope reads it.

## Contacts end the turn's rope

Whenever the physics pass (02) handles a land contact of a character that is not on the rope
(any response: landing, rebound, sliding, tumbling; in jumping, falling, rope_fall, sliding,
tumbling or blown), a flying shot is dropped ("shot flying" cleared), the shots left become 0
and the turn's "rope attached" mark is cleared. Example: a character lets go, falls into a slope
and slides; the mark is now clear, so once it is airborne again in the same turn (a jump) it may
fire the rope from the air as if no rope had been used. Example: a character fires from a jump,
and the jump lands before the shot finds land; the shot is gone, nothing attaches.

When the turn ends in frame N, a character in a shot state (charging, firing, after_shot,
`idle_d`, rope_shot) or in aiming becomes standing at the very end of frame N, and its weapon is
put away. Recorded twice, both from firing (t081 and t082: firing on the press row, standing on
the next); from the other shot states and from aiming not recorded.

When the turn ends in frame N (`in_turn_end` is 1 on row N; `has_turn` is 1 on row N and 0 on row N + 1),
"shot flying" is cleared at the very end of frame N, like the pause let-go below. The "rope
attached" mark is cleared at the same moment only when `turn_end_hold` is 0; with any other value
it is kept (row N + 1 shows it still set). The turn can end while the character hangs on the rope
(given by the case; no pause and no input event comes before it; this is every end other than
the retreat's, 09 part 2). Then, at the very end of frame N:
- `turn_end_hold` 0: a character that is moving (00) lets go and becomes tumbling, its speeds kept,
  its angle 0 (the rolling starts in the next pass); one that is not moving becomes standing.
- `turn_end_hold` 1 to 3: one that is not moving becomes standing; one that is moving keeps the
  rope and its state.
- 4 or more: it stays in the rope state with its rope; the turn's end does not change its state.
Recorded with 0: t089 frame 15899 (rope, moving: next row tumbling, angle 0, vx -404581 and vy
166674 being the frame's own pass, rope gone) and the skim from the rope of 02, "Water". Followed in whole
recorded games: with 0, 6 of 6 clock ends and 14 of 14 ends by lost health on the rope made the
character tumbling (or blown, after a hit) at once; with 10 it stayed on the rope. Not
recorded: a character not moving with 0, and every line for the values 1 to 3. (A blast also removes a character
from the rope; outside milestone 1.)

Changing the selected weapon never changes the mark or a flying shot.

## The rope's shape

The rope is a chain of n links from the anchor to the character. Link i has a bend b(i) (an
angle) and a wrap mark m(i) (0, or a nonzero angle when the rope bends round land at the end of
that link). The running angle of link i is c(i) = b(0) + b(1) + ... + b(i). Link points: P(0) is
the anchor and P(i + 1) = P(i) + (8 * sin c(i), -8 * cos c(i)) (sin and cos are table values
times 8, exact integers).

From these:
- **Pivot index** p: the largest i + 1 such that i < n - 1 and m(i) is not 0; p = 0 when no link
  but the last has a mark. The pivot point is P(p).
- **Radius** r = rope length - 8 px * p. (The links before the pivot are wound round land; the
  character hangs at distance r from the pivot.)
- **Pivot angle** q = c(p - 1) (the running angle up to the pivot), or 0 when p = 0.
- **Total angle** T = c(n - 1), the sum of all bends.

Without any wrap the rope is straight: p = 0, the pivot is the anchor, r is the whole length and
T = b(0) = the angle from the anchor to the character (so the character sits at anchor + (r sin
T, -r cos T) after its first swing step).

## The physics pass on the rope

Replaces 02's steps 3 to 4 while the rope is attached (the rest of 02's pass is unchanged:
resting skip, flags, kill line, speed cap, support check, resting mark), with one exception: the
water test of 02's step 3 comes first, as off the rope. A character whose pixel row of y is below
the water line at the start of the pass, with the "in water" flag 0, skims or takes the water step
(02, "Water") in place of step 1 below. After a skim the rope is let go at once and the rest of the
pass is 02's: gravity, then the plain move with 02's contacts, not the swing. Measured: one such
pass in all recordings: skim vx 836011 -> 668798, vy -223198, gravity -> -207470,
then the plain move hit land on a side face and 02's response gave exactly (-401272, -199170)
(wall bounce and friction); a swing would have damped vx first. The turn ended in that same frame
(turn logic, given by the case); the character shows tumbling (the side contact turned it, 02,
"Sliding, tumbling and blown", step 5), alive, above the line. After a water
step on the rope the character is drowning in the same frame's behaviour step (08), which lets the
rope go; whether that pass swings or makes the plain move is not recorded (no recorded pass has a water
step on the rope). rope_fall below the line: 3 passes, each the plain water step and
drowning, as in 02. rope_shot below the line: none recorded.

1. **Gravity**: vy = vy + gravity; the gravity flag becomes 1. No support test.
2. **Damping**: vx = mul(vx, rope damping), vy = mul(vy, rope damping).
3. **Swing**: swing passes are run, at most 10 in a frame. A pass either **finishes** (no further
   pass this frame) or is **interrupted** by an unwrap, a wrap or a hit; then the next pass
   starts, if fewer than 10 have run. Each pass works on the rope's shape and the speeds as they
   are at its start.
4. **Rope angle**: with T the total angle now, the character's rope angle becomes (T - 32768)
   modulo 65536.
5. **Ascent damping**: let h = T modulo 65536 and w = mul(vy, sin h) + mul(vx, cos h). If h >
   32768: h = 65536 - h and w = -w. If h < 15073 and w < 0, then vx = (vx * 19) / 20 and vy =
   (vy * 19) / 20, each divided rounding toward zero. (T = 0 puts the character straight above
   its pivot and T = 32768 straight below it, so this is the top of the circle: the character is
   above its pivot, within 15073 of straight up, and still moving toward the top.)

### One swing pass

1. If r <= 1 px (65536), the pass finishes; nothing changes.
2. Tangent speed u = mul(vy, sin T) + mul(vx, cos T). If u = 0: vx = vy = 0 and the pass
   finishes.
3. u is clamped to plus or minus the swing cap.
4. Swing direction: + if u >= 0, - otherwise.
5. Angle change D = div(u, mul(411774, r)), clamped to the range -6553 .. 6553.
6. Sub-step count N = (abs(u) shifted right by 16) + 1, i.e. the number of whole pixels of
   speed plus one.
7. For j = 1 .. N:
   1. f = (j * 65536) / N (rounded down); the trial angle is t = T + mul(D, f).
   2. **Unwrap test** (only when p > 0 and the sign of m(p - 1) (negative or not) differs from the
      swing direction): if the trial angle has crossed the pivot angle, that is (T <= q and t > q)
      or (T >= q and t < q), test the outline at (P(p).x + mul(sin q, r), P(p).y - mul(cos q, r)).
      If it is free, the rope unwinds from this pivot: b(p) = 0 and m(p - 1) = 0, and the pass
      is interrupted. If it is blocked, go on.
   3. **Wrap test**: walk from the pivot along the trial direction in link steps: for i = p, p +
      1, ..., n - 2, the point P(p) + (i - p + 1) * (8 sin t, -8 cos t); if one of these points is
      on a land pixel (the first such i), the rope wraps at link i: m(i) = t - b(p) - q (with the
      current b(p)); if that is 0, m(i) = 65536 when swinging + and -65536 when swinging -. The
      pass is interrupted (the character does not move in it).
   4. **Move test**: the target is (P(p).x + mul(sin t, r), P(p).y - mul(cos t, r)). If the
      outline is blocked there, this is a **hit** (below) and the pass is interrupted.
   5. **Accept**: b(p) = t - q; vx = mul(u, cos t); vy = mul(u, sin t); the character moves to
      the target.
8. After all N sub-steps the pass finishes.

### A hit while swinging

vx = -(mul(vx, rope bounce)), vy = -(mul(vy, rope bounce)) (multiply, round down, then negate),
using the speeds of the last accepted sub-step (or the speeds the pass started with). Then, if
the push flag is set (left or right was held at the last rope-key step), the speed is doubled
(vx = vx + vx, vy = vy + vy) and, since the swing cap is not 0, the push flag is cleared.

## Rope keys

In part 3 of the frame (03, direction keys), a character in the rope state uses these instead of
walking (after the usual cancelling of opposite keys):
1. The push flag is cleared. If exactly one of left / right is held (d = +1 right, -1 left): vx
   = vx + d * 6553, vy = vy + 6553, and the push flag is set.
2. If up is held: the length is set to length - 4 px (below). Down is then ignored.
3. Else if down is held and the length is less than reach: the length is set to length + 4 px.

The up / down / left / right flags are then cleared as usual. The facing does not change.

### Setting the length to L'

- Refused (nothing changes) if L' < 10 px. Let n' = (L' / 8 px, rounded down) + 1.
- Longer (L' >= current length L): refused if n' > 64; the rebuild uses the current n links.
  Shorter: the rebuild uses n' links.
- Rebuild with m links: from the anchor, running angle 0, step over links 0 .. m - 2 as in "The
  rope's shape"; the rest e = L' - 8 px * (m - 1); add b(m - 1) to the running angle g; the new
  position is (that point's x + mul(sin g, e), that point's y + mul(-cos g, e)). Note the
  negation is applied to cos g before multiplying (mul(-cos g, e), which can differ by one unit
  from -mul(cos g, e)).
- If the outline is blocked at the new position: refused.
- Otherwise: the character moves there (the resting mark is cleared); when longer, links n .. n' - 1 get bend 0 and mark 0;
  the link count becomes n'; with ratio = div(L, L'): vx = mul(vx, ratio), vy = mul(vy, ratio);
  the length becomes L'.
- Shortening never erases marks. If it leaves a wrap mark on the new last link, that mark is
  ignored while the link is last (pivot rule) and counts again once lengthening makes the link
  not the last; only links n .. n' - 1 are cleared when lengthening. This is not covered: the
  recorded games never shorten a rope down to a wrapped link (before that, the reel is refused
  by land or the swing unwinds the wrap).

## Letting go

The jump event on the rope (allowed even with the input lock): the fall-hurt value takes the
settings' value; the next shot direction becomes ((rope angle + 32768) modulo 65536) clamped to
26214 .. 39321 (using the rope angle before letting go); the rope is released and the state
becomes rope_fall (its angle 0). The speeds are kept. The character then flies
under 02; its first contact turns it into tumbling. A rope_fall character that stops is
standing (03 final check).

Example: rope angle 60000 -> (60000 + 32768) modulo 65536 = 27232, inside the range: the next
shot goes at 27232 (up and to the right, about 30 degrees from straight up). Rope angle 20000 ->
52768 -> clamped to 39321.

## Losing the turn on the rope

This is the retreat's end (09 part 2): a pause, then the turn end in a later frame; the character
falls and lands. The other ends of the turn on the rope are a separate way ("Contacts end the
turn's rope").

When the turn becomes paused in frame N (`in_pause` is 1 on row N; `paused` is 0 on row N and 1 on
row N + 1), what happens to a character still in the rope state depends on `turn_end_hold`:
- 0: it lets go at the very end of frame N, after the rope keys and the off-map check: the rope
  is released and the state becomes falling (not rope_fall) if it is moving (00), standing if it
  is not (the rest of this section).
- any other value (1 to 3 and 4 or more alike): a character with health left stays on the rope in
  its rope state; only one with no health left is taken off as with 0. Not recorded.
The same holds for every pause; but the pause after damage in a running turn (09 part 4) never
comes while the character with the turn is on the rope or another tool, so on the rope only the
retreat's end pauses.

With 0, the details: the rope is released and the state becomes falling (not rope_fall).
The speeds are those after the rope keys; the rope angle is kept; the fall-hurt value takes the
settings' fall-damage value (03, leaving the rope's state). From frame N + 1 the character flies
under 02 as a falling character, so its first contact is a landing-group contact. If the jump
event let go in the same frame, the character is already in rope_fall and stays in it.

Example: row N: rope, paused 0, left held; after the swing vx = 69087, vy = 14834; the push makes
vx = 62534, vy = 21387. Row N + 1: falling, paused 1, vx = 62534, vy = 21387, the rope gone.

## Smaller rules

- The rolling angle of 02 is not added on the rope: at the end of every rope frame the angle
  column is exactly (T - 32768) modulo 65536 (step 4).
- While a shot is flying, a character on the ground ignores up and down as it ignores left and
  right: the state stays, the aim does not move, and it does not become aiming. Example: standing,
  shot flying, right and up held for 6 frames: still standing until the shot attaches.
- The fire event under the input lock: no recorded case; it acts (only the walking and
  jumping rules of 03 look at the lock).

## Frame order summary on the rope

Physics pass (gravity, damping, swing, ascent damping) -> input events (held keys, jump) ->
behaviour step (rope keys: push, reel; off-map check) -> let-go when the turn pauses -> next
frame. A key held in frame N therefore changes
the speed after frame N's swing and acts on frame N + 1's swing.

## Off the map's sides

At the end of the behaviour step (after the final check, 03 step 9), if the x the character had
after the direction keys (03 step 7) is less than `map_left` - 8 px or more than `map_right` +
8 px, a character in the rope state becomes standing (which lets go of the rope, 03 "What a state
change does"). The fall-hurt value ends at 0: letting go gives it the settings' value and entering
standing then resets it. The speeds are those after the rope keys. The next frame, standing and
moving, the character becomes falling (03) and gets the settings' fall-hurt value then. `map_left` and `map_right` are case header values in fixed point.

## Not covered (no run with the standard settings contains it)

- Aim fold-over: an option lets the ground aim pass straight up and turn the character
  round, reversing the aim keys afterwards. The standard settings have it off: A always stays within
  [aim floor, 65536].
- The jump event in the rope_fall state: with the standard settings it does
  nothing. (No recorded game has one.)
- A limited number of shots (standard: no limit, so "shots left" is never 0 while the rope is in
  use) and the 64-link limit (the standard reach gives at most 58 links).
- Leaving the map's sides while on the rope (no recorded game comes near it; the rule above has
  not been seen in a recording).
- Fire on the rope with another weapon selected uses that weapon (outside milestone 1; a rope
  run ends there). Fire with the rope or no weapon selected was never recorded on the rope.
- The rope is lost when land changes under the anchor or a wrap point (explosions; outside
  milestone 1, rope runs end at an explosion). With land that does not change, the rope is never
  lost.
