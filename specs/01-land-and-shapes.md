# 01 Land and shapes

## The land

- The land is a grid of W by H pixels, each solid or empty (W, H = the header values
  `land_width`, `land_height`). It does not change during milestone 1 runs.
- In a case only a window of it is given: the PBM image named in the header (1 = solid), whose
  top-left pixel is land pixel (`land_left`, `land_top`). The window reaches at least 64 pixels
  beyond every position the run's character has, so no test of a milestone-1 run (outline, walk
  probe) looks outside it; a program may treat land outside the window as empty.
- Everything outside the grid is empty: above the top row, below the bottom row, left of column 0
  and right of column W - 1. There is no floor under the map; a character that falls past the
  bottom reaches the water (02, "Water").
- **Land pixel test**: "the land is solid at pixel (px, py)" is true only for a solid pixel inside
  the grid. The rope (04) uses this single-pixel test.

## The character's outline

The character collides through a fixed outline of 16 rows. Rows are given relative to the
character's anchor pixel (ax, ay) = (pixel of x, pixel of y). Each row covers the columns from
ax - h to ax + h inclusive, where h is the row's half width:

| row (y offset) | -9 | -8 | -7 | -6 | -5 | -4 | -3 | -2 | -1 | 0 | +1 | +2 | +3 | +4 | +5 | +6 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| half width h   | 3  | 3  | 3  | 3  | 4  | 4  | 4  | 4  | 4  | 4 | 3  | 3  | 3  | 2  | 2  | 2  |
| pixels in row  | 7  | 7  | 7  | 7  | 9  | 9  | 9  | 9  | 9  | 9 | 7  | 7  | 7  | 5  | 5  | 5  |

So the outline is 9 pixels wide at most, 16 tall, its top row 9 rows above the anchor row and its
bottom row 6 rows below it. Drawn (anchor marked A, # outline, . not part of it), rows -9 to +6:

    .#######.
    .#######.
    .#######.
    .#######.
    #########
    #########
    #########
    #########
    #########
    ####A####
    .#######.
    .#######.
    .#######.
    ..#####..
    ..#####..
    ..#####..

The same outline is used in every state of milestone 1 (standing, walking, flying, on the rope).

## The overlap test

"The outline is blocked at position (x, y)" means: with the anchor pixel (pixel of x, pixel of
y), at least one pixel of the outline is a solid land pixel. Only the anchor pixel matters; the
fraction bits of x and y play no part in the test.

Worked example: land rows 177 and below are solid across the map, everything above is empty.
A character at y = 170.99998 px (11206655) has anchor row 170 and bottom outline row 176: free.
At y = 171.0 px (11206656) the bottom row is 177: blocked. So a character resting on that floor
has a y in pixel 170; 01's test never distinguishes 170.0 from 170.99998.

## The top border (an option)

Some games add an invisible roof for characters. Let b be the low 8 bits of the header value
`top_border`. The roof is on when b is not 0 and at least one of the header values `roof_a`,
`roof_b` is not 0. Then the overlap test also reports "blocked" for any position whose y is
less than 17 * 65536 (negative y included) provided the anchor column ax satisfies
-4 <= ax < W + 4 (or for every ax when b is above 1). This check happens before and regardless
of the outline. Standard settings: off (b = 0).

## Other bodies

Milestone 1 runs have nothing else near the character, so the overlap test only looks at the land
(and the top border). Rules for other characters and other bodies are not part of these
specs.
