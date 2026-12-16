# Loam

A new, original turn-based artillery game ("Loam" is a working name). Own name, characters, art,
sound and maps; placeholder shapes for now. Its movement rules come from the written specs in
`specs/`, and recorded cases in `cases/` say whether the code follows them exactly.

## Clean room
You know this project only from what is in this folder. That is deliberate, and it is the point:
- Work only from `specs/`, `cases/` and the messages in `inbox/`. Don't look for, recall or
  imitate the source code or internals of any existing game. If you think you remember how another
  game's code does something, don't use it: ask for the rule to be specified.
- This account and a hook keep you inside this folder. Don't work around either.
- Unclear or missing rule: write it in `QUESTIONS.md` and go on with something else. Never tune
  constants or special-case a recorded case to make it pass.

## Code
- Rust, no dependencies. Readable English code: names a game programmer would choose, small
  functions, structure of your own design. Comments say why, not what.
- The simulation is deterministic: integer fixed point (65536 = 1 pixel), no floats, no clock, no
  global state, no hash-map iteration order. One `World` in, one `World` out.
- Simulation is apart from drawing and input devices.

## Black-box commands (others run these)
- `loam step <run.tsv>`: same header, then for every row except the last the predicted next row.
- `loam free <run.tsv>`: start from the first row, take only the input columns of later rows.
See `cases/README.md` for the columns.

## Git
Commit finished steps locally. No remotes, no pushes.

## Messages
`inbox/` holds messages to you, `outbox/` your replies. `BRIEF.md` says how. There is no other channel.
