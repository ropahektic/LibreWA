# 00 Conventions

These conventions hold in every other spec. Where a later file says "mul", "div", "pixel of" or
"sin", it means exactly what is defined here.

## Numbers

- Every quantity of the simulation is a signed 32-bit integer. Additions, subtractions and
  multiplications by small integers wrap round on overflow (two's complement) unless a rule says
  the result is clamped. In practice nothing in a normal run comes near the limits, except where a
  rule says an addition saturates (the move target in 02, the ground probe in 03).
- Positions, speeds, gravity and similar amounts are fixed point with 16 fraction bits: the value
  65536 means 1 pixel (or 1 pixel per frame, or the factor 1.0). In the specs a "px" after a number
  is a reminder of that scale: "8 px" means 524288.
- Angles are fractions of a full turn: 65536 is one full turn, 16384 a quarter turn.

## The operations

- **mul(a, b)**: the exact 64-bit product a times b, then divided by 65536 rounding toward minus
  infinity (an arithmetic shift right by 16 bits). It is used for "a times the factor b".
  Examples: mul(15728, 65536) = 15728. mul(-1, 32768) = -1 (minus one half rounds down to -1,
  not to 0). mul(100000, 62914) = 95999 (6291400000 / 65536 = 95999.15, rounded down).
  Take care: the result for a negative a is not minus the result for the positive a:
  mul(-100000, 62914) = -96000.
  Because of this, "negate after multiplying" and "multiply the negated value" differ by one unit
  in many cases; every rule says which one happens.
- **div(a, b)**: the exact 64-bit value a times 65536, divided by b, rounding toward zero. It is
  "a divided by the factor b". Example: div(-65536, 196608) = -21845 (-1 divided by 3 is
  -21845.33 in units, rounded toward zero, not down to -21846).
- **Plain integer division** by a whole number (a / 20, a * 30 / 32, a * 19 / 20, a * 3 / 2,
  a * 4 / 3, a / 3, a / 8, a / 5) always rounds toward zero, and any multiplication written before
  the division is done first on the 32-bit value. Example: -7 / 2 = -3, and -55593 / 2 = -27796.
- **Pixel of a position**: the whole pixel a fixed-point coordinate lies in is the coordinate
  divided by 65536 rounding toward minus infinity (arithmetic shift). Example: -0.5 px (the value
  -32768) is in pixel -1; 170.99998 px (11206655) is in pixel 170.
- **Absolute value** is the plain one. There is no square root and no floating point anywhere in
  the movement of milestone 1.
- **Signs**: where a rule says "the sign of v", 0 counts as its own case unless said otherwise.

## Sine and cosine

Angles feed two 1025-entry tables. Entry i of the sine table is 65536 times the sine of
(i / 1024 of a full turn), truncated toward zero; the cosine table is the same for the cosine.
(Computing 65536 * sin(2 pi i / 1024) in IEEE double precision and truncating toward zero gives
the right entries; rounding to nearest instead would be wrong in 472 of them. Spot values: sine[1] = 402,
sine[85] = 32651, sine[128] = 46340, sine[255] = 65534, sine[256] = 65536, sine[512] = 0,
sine[1024] = 0; the sum of the absolute values of the 1025 sine entries is 42722232. The cosine
table equals the sine table shifted by 256 entries.) A program may hold the tables as constants
generated once; the simulation itself must not compute them with floating point.

To get sin(a) for an angle a (any 32-bit value):
1. i = (a shifted right arithmetically by 6) keeping only its low 10 bits (0..1023).
2. f = (a's low 6 bits) times 1024 (0..64512).
3. sin(a) = table[i] + ((table[i + 1] - table[i]) times f, divided by 65536 rounding toward minus
   infinity). cos(a) the same with the cosine table.

Worked examples: sin(16384) = 65536; cos(10922) = 32770 and sin(10922) = 56752; cos(14563) =
11383; sin(15728) = 65405; sin(-100) = sin(65436) = -629 (the low bits make negative angles
behave as the same angle plus a full turn).

## Coordinates

- x grows to the right, y grows downward. Land pixel (0, 0) is the top-left one.
- A character's position (x, y) is the point its collision outline is anchored to (see 01); the
  pixel of that point is (pixel of x, pixel of y).

## Frames

The world advances in frames, 50 per second. A frame counter (an integer) goes up by one at the
end of each frame; rules that use "the frame number" mean the counter's value during the frame,
which is the value recorded on the frame's row.

Within one frame, for the one character, the parts happen in this order. The order is observable
(swapping any two of them changes recorded results):

1. **Physics pass** (02 and 04): gravity or the rope's pull, the move through the frame in small
   steps, the responses to contacts, the speed limit, the resting test.
2. **Inputs**: this frame's input events are applied in the order they were given. Held
   direction keys only raise "held this frame" flags here; the jump keys and the fire key act at
   once (they can change the state, 03 and 04); the face-left / face-right events set the facing.
3. **Behaviour step** (03 and 04): falling-speed checks, the direction keys (walking, aiming, rope
   length and push), the clocks, the per-state rules (jump take-off, landing recovery,
   rope shot flight), and the final state checks ("stopped" / "started moving"). The held-key
   flags are cleared at the end of the direction-key part.
4. The frame counter goes up by one.

So the inputs of a frame never affect that frame's physics pass: a key pressed on frame N first
moves the character in frame N's behaviour step (walking) or in frame N + 1's physics pass (a
speed it caused).

## "Moving"

A character counts as **moving** when its horizontal speed, its vertical speed, its "in water"
flag or its "gravity applied" flag is non-zero. Several rules test "moving" at different moments;
each says when.
