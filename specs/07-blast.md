# 07 The blast (milestone 2)

A spent projectile (06) goes off: it makes a blast at a point. The blast cuts a hole in the land,
and every character in reach loses health and is pushed. This file gives the blast of the launcher
(damage 50, push strength 100) and the rules that hold for any blast, so the other weapons can
reuse them later. What a character does after the blast frame (flying, landing, fall damage,
settling, dying) is 02, 03 and 08.

## When

The blast happens in the projectile's behaviour step (06, "The behaviour step of the projectile"),
so within a frame:
1. the physics pass of every body (the projectile ends on its contact here);
2. the input events;
3. the projectile's behaviour step: the blast (all of this file);
4. every character's behaviour step, in the state the blast left it in;
5. the frame counter goes up.

No blast happens under water: a projectile in the water never goes off (06, "Nothing goes off
under water"), and drowning characters are skipped by blasts (below) and removed at the kill line
without one (08).

The characters are met by the blast where their own physics pass of this frame left them (the
case columns `mid_x`, `mid_y`), with the speed they have then (`mid_vx`, `mid_vy`). In the blast
frame no character is moved by it; the push changes speeds only, and the next frame's physics
pass makes them fly.

Measured: in all 2,385 recorded character hits (every weapon) the blast came before the
character's behaviour step of the same frame; in all 564 launcher hits the character's position
at the end of the frame was its position after its physics pass, and its speed that speed plus
the push.

## The blast point and the blast's numbers

The blast point (bx, by) is the projectile's position at the end of its physics pass, in 16.16
units (06, "Contact"), not rounded. The launcher's blast has:
- damage D = 50 (a whole number of health points at the centre, and the size of the blast);
- push strength S = 100 (a percentage);
- a damage spread of 0 % (see "Random draws"; the launcher's damage is always exactly 50);
- a height offset of 0 (other weapons move the blast point down by offset * D / 200 pixels).

The reach of the blast is R = (D + 2) * 2 px, as a 16.16 value R = (D + 2) * 131072. For the
launcher R = 104 px = 6815744.

## The hole in the land

The hole is a filled disc of land pixels made empty (01: solid becomes empty; nothing is ever
made solid).
1. Its centre is the blast point's pixel: cx = pixel of bx, cy = pixel of by (00).
2. Its radius: i = D * 15 / 100, q = i * 94 / 15, r = q + 6 (whole numbers, each division
   rounded down). For D = 50: i = 7, q = 43, r = 49. (For D = 75: i = 11, q = 68, r = 74;
   D = 100 gives 100.) D is never above 100 here.
3. The disc: for every row offset j with 0 <= j < r, the rows cy - j and cy + j (the same row
   once when j = 0) lose the pixels from cx - w + 1 to cx + w - 1, where w = floor(sqrt(r * (r +
   1) - j * (j + 1))), the ordinary exact integer square root. Row cy has 2r - 1 pixels
   (cx - r + 1 to cx + r - 1); the top and bottom rows cy - (r - 1) and cy + (r - 1) have
   2 * floor(sqrt(r * (r + 1) - (r - 1) * r)) - 1 = 2 * floor(sqrt(2r)) - 1 pixels (for r = 49:
   2 * 9 - 1 = 17).
4. **What cannot be removed.** Only pixels inside the carvable rectangle are removed: columns
   from `carve_left` up to but not including `carve_right`, rows from `carve_top` up to but not
   including `carve_bottom` (new header keys, 05). Land outside it stays, even inside the disc.
   Recorded games: (0, 0, 1920, 696) in most, also (0, 8, 1920, 696) (the top 8 rows cannot be
   cut) and (8, 8, 1912, 688). A whole-map "indestructible land" option (off in every recorded
   game, new header key `land_indestructible`) makes the blast leave all land as it is.
5. The disc does not depend on the land around it: there is no rim, no extra pixels, and the
   blast pixel itself is in the disc.

Worked example: D = 50, blast point (34668544, 6537435), so the pixel (529, 99). Row 99 (j = 0):
w = floor(sqrt(2450)) = 49, columns 481 to 577; rows 98 and 100 (j = 1): w = floor(sqrt(2450 -
2)) = floor(49.48) = 49, columns 481 to 577 again; rows 51 and 147 (j = 48): w = floor(sqrt(2450 -
2352)) = floor(9.90) = 9, columns 521 to 537. Nothing outside rows 51 to 147 changes.

Measured: all 527 launcher blasts that went off (one blast in the frame): the land after the frame
equals the land before with this disc removed, 0 pixels different. Over every projectile kind,
2,045 of 2,076 such craters exact with this formula (radii 6, 18, 24, 31, 49, 74, 100); the other
31 were all made by other weapons and were not examined further.

The hole is made before step 4 above, so every character's behaviour step in the blast frame,
and every later physics pass, sees the new land.

## Lengths: the coarse square root

Lengths in a blast are not exact square roots. The length of an offset (dx, dy) (16.16 values)
is T(dx * dx + dy * dy), with the sum taken exactly (it fits in 64 bits), and T is this coarse
square root of a whole number v:
1. T(0) = 0.
2. Let h be the position of the highest 1 bit of v (v = 1 has h = 0) and c = h - 14.
3. Let t be the top 15 bits of v: t = v / 2^c rounded down when c >= 0, t = v * 2^(-c) when c < 0
   (so 16384 <= t <= 32767).
4. If c is even: m = floor(sqrt(t)) and e = c / 2. If c is odd: m = floor(sqrt(2 * t)) and e = (c
   - 1) / 2. (Exact integer square roots of t or 2t; e may be negative.)
5. T(v) = m * 2^e when e >= 0, else m / 2^(-e) rounded down.

So the result keeps only about 8 significant bits: it is never above the true root and can be
up to about 1 % below it.

Example: (dx, dy) = (-524288, 147237). v = 274877906944 + 21678734169 = 296556641113; h = 38,
c = 24 (even), t = floor(v / 2^24) = 17676, m = floor(sqrt(17676)) = 132, e = 12: T = 132 * 4096
= 540672 (the true length is 544570).

Example with c odd: v = 36546090388730: h = 45, c = 31, t = floor(v / 2^31) = 17018, m =
floor(sqrt(34036)) = 184, e = 15: T = 184 * 32768 = 6029312.

The unit vector of the offset is (div(dx, L), div(dy, L)) with L = T(...) (div of 00), or (0, 0)
when L = 0. (Lengths of 2^31 or more do not occur on a map and are not covered.)

## Damage and push on one character

For each character, with (x, y) its position after its physics pass and (vx, vy) its speed then:
1. **Skipped states.** A character that is drowning, or dying (08), is not affected at all.
2. dx = x - bx, dy = y - by; L = T(dx * dx + dy * dy); the unit (ux, uy) as above.
3. If L > R the character is out of reach: no damage, no push, no state change (only the rope
   rule 6 can still apply).
4. Damage H = (D * div(R - L, R)) / 65536 rounded down (D times the share of the reach that
   is left, in whole health points). If H = 0, nothing happens to it (no push, no state
   change) except the rope rule below.
5. **Push.** Per axis: p = H * u / 5, then p = p * S / 100 (both plain integer divisions,
   toward zero). Then vx = vx + px, vy = vy + py. Between the two divisions the body's push share
   is applied: p = (p * share) >> 16, rounding down. For a character the share is 65536 (no
   change); for a grave it is 32768, half (08, "The grave's movement").
6. **Rope.** If the character is on the rope (state rope, 04) and the rope is within the blast's
   rope reach (below), the rope is let go: the state becomes rope_fall (with the effects of
   entering rope_fall and of letting go, 03 and 04). This happens after the push and also when H
   is 0.
7. **Health.** If H > 0: the character's health becomes the larger of (health - H) and 0. If
   the health was already 0 or less, it stays.
8. **State.** If H > 0, the state becomes blown when abs(vx) + abs(vy) >= 458752 (7 px per frame),
   with the speeds after the push, otherwise tumbling (03, with the effects of entering that
   state). This holds from any state that is not skipped: standing, walking, aiming, crouch,
   jumping, falling, landing, sliding, tumbling, blown, the shooting states, rope_fall and rope.
9. **Facing.** If H > 0: if vx < -26214 the facing becomes left; if vx > 26214 it becomes right;
   otherwise it stays.

Then the character's behaviour step of this frame runs in the new state. So a walking character
that is hit does not take a walk step in that frame, and a character on the rope that is hit is
no longer on the rope in its behaviour step.

Everything else about the character stays as it was (position, angle unless the state entry
changes it, resting mark: a character with speed is moving, so the next physics pass runs, 02).

The shooter is not spared: a blast treats the character that fired it like any other.

### Worked example (recorded)

Blast at (34668544, 6537435), D = 50, S = 100 (the end of 06's worked example). A standing
character at (34144256, 6684672), speed (0, 0), health 100, facing right.
- dx = -524288, dy = 147237; L = 540672 (the first example above). R = 6815744, L <= R.
- ux = div(-524288, 540672) = -63550, uy = div(147237, 540672) = 17846.
- div(R - L, R) = div(6275072, 6815744) = 60337; H = 50 * 60337 / 65536 = 46.03, so 46.
- px = 46 * -63550 / 5 = -2923300 / 5 = -584660; py = 46 * 17846 / 5 = 820916 / 5 = 164183;
  times 1.0 and 100 / 100: unchanged.
- Speed (-584660, 164183); health 100 - 46 = 54; abs sum 748843 >= 458752: blown; vx < -26214:
  facing left.
Recorded: health 54, speed (-584660, 164183), state blown, facing left, position unchanged.

Second example (recorded, walking character): blast (55688501, 35782655), character
(49643520, 35848192) walking, speed (0, 0), health 100. dx = -6044981, dy = 65537; L = 6029312
(the second example above); u = (-65706, 712); div(786432, 6815744) = 7561; H = 50 * 7561 /
65536 = 5.77, so 5; push (-328530 / 5, 3560 / 5) = (-65706, 712); health 95; abs sum 66418 <
458752: tumbling; facing left (it was). Recorded: the same.

### Measured (launcher, one blast in the frame)

564 characters in reach, in 524 blasts (53 blasts reached nobody, 391 one character, 72 two,
7 three, 1 four):
- health: 562 of 564 exact; speed: 562 of 564 exact; state rule: 562 of 562 with H > 0; facing:
  562 of 562 with H > 0. The other 2 had H = 0 at the very edge of the reach and were left alone
  by the blast (their changes that frame came from elsewhere, 08).
- states before the hit: standing 541, walking 11, crouch 4, jumping 2, rope 2, `shot_done` (a
  state after the shot, 08) 2, falling 1, after_shot 1.
- 70 characters reached health 0 (what follows is 08).
- 40 of the hits were on the shooter itself, 25 on its team mates.

Over every projectile kind (2,318 characters, one blast in the frame, other push strengths 0,
75, 115, 125): health 2,317, speed 2,316, state 2,311 exact. Of the misses, one is a drowning
character, left alone (rule 1); the others come from
weapons outside this milestone (4 hits by a weapon with push strength 0 left the character
standing with damage; 1 had a separate health change in the same frame).

## The rope's reach

A rope is within the blast's rope reach when one of its points is at a "diamond distance"
abs(px - bx) + abs(py - by) smaller than (D + 2) * 131072 (the same R as above, but measured
along the axes): the anchor P(0), each further link point P(1) ... P(n - 1) (04, "The rope's
shape"), or the character itself. Note that the last link point P(n) is not tested by itself;
the character is.

Because a hit with H > 0 sets the state to blown or tumbling anyway (which lets go of the rope),
the rope rule is only seen when H = 0: a blast close to the rope but far from the character.
Recorded: 1 such case (rope to rope_fall with no damage), and 10 hits on characters on the rope,
all exact.

## Several characters in one blast

Each character is treated on its own with the same blast point, reach and damage, from its own
position after its physics pass. One character's push does not change what another gets, and the
order among them changes nothing that is kept (only the order of the random draws below, which
are for visual effects). The hole in the land does not shield anyone: there is no line-of-sight
test.

## Other bodies

The blast also reaches other kinds of bodies (outside milestone 2). Those are not
part of milestone 2: the cases leave out every frame where one is in reach. Another projectile in
the air is not pushed by a blast.

## Random draws

No draw changes a launcher blast, and the cases carry no generator (05). For a later milestone, the
main generator's draws in the blast frame, in order: the projectile's two (06); one for the damage
spread (D' = (r * c) / 255 - c + D, r = the draw modulo 256, c = D * spread / 100; spread 0
gives D); then, for each character in reach with H > 2, 5 * (2n + 1) with n = k * H / 500
(rounded down), where k is a game setting: header key `hit_draw_share`, 25 when the key is absent
(most games), 100 in some (10, Block P). These draws come right after that character is hurt,
before the next character is looked at.
Sound and visual effects draw from a separate generator. Measured: 508 of 524 launcher blast frames
exact (the other 16 had other bodies drawing).

## Rules with no recorded case

- A character under a mark outside milestone 2 (never set in a recorded hit) takes H / 2 + 1 and
  keeps its state and facing.
- Options off in every recorded game: blasts that spare the shooter's team or allies; the
  whole-map indestructible land.
- A character whose physics is held (outside milestone 2) gets the damage
  but no push.
- Some states outside milestone 2 ignore blasts completely or take only the push.
- The damage spread (other weapons) and the height offset (other weapons).
- An offset of length 0 (character exactly on the blast point): the unit is (0, 0), so the push is
  0, and the damage is the full D.
