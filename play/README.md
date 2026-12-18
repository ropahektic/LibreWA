# The playable page

Open `index.html` by double click. It holds everything it needs: no server, no network.

## Rebuilding

From the project folder, after every change to the simulation or to the files here:

    cargo run --release -- page

This needs the Rust target `wasm32-unknown-unknown` and nothing else. `cargo test` fails while
`index.html` is older than the code.

## Files

- `index.html`: the built page. Do not edit it.
- `page.html`, `page.js`: layout, drawing, keys and the clock. No rules of the game.
- `src/`: the functions the script calls. They hand keys to the `loam` library and take pictures
  and text from it.

## Rules of the page

The page is for practice: the player always has the turn, and it never ends. So some things go on here
that a turn of the game would end. They are in `src/session/` of the library, which stands around the
simulation and decides what it is told in each frame. They are not rules of the simulation.

- Every weapon and tool that is built is on offer, from the list on the right or with Tab. Next to each
  stands "proven against cases" when its recorded cases are all exact, else "built, hardly tested".
- There is no end of ammunition: a weapon can be used as often as wanted, and a gun is full again once
  its use is over. The cases keep their own counts.
- After a shot from the rope, the game takes the weapon away for the rest of the turn. The page lets the
  player keep it. Roping is the same in both: after letting go, fire sends out the rope again.
- The next use of any weapon but the rope has to wait until everything has settled and whoever is out
  of health has died.
- The panel shows only the settings the weapon in hand goes by: fuse, bounce, strike direction, beam
  shape, herd size. A click on the map puts the target point down; with a strike in hand that is the
  use. Beams and cuts use placeholder shapes, not drawn ones.

## Recordings

"Copy recording" gives the session as text: the map and its seed, the start, the rope, the keys of every
frame, every weapon picked and every setting (`throw`, `target`, `strike`, `beam`, `herd`) in the frame
it was made, and the state at the end. Saved as a file, it can be played again:

    cargo run --release -- replay <file>

This prints the state at the end, and fails if it is not the one the page had. The format is
described in `src/session/recording.rs` of the library.

With `--land <file.pbm>` it also writes the land at the start and prints the settings; with
`--land-after <file.pbm>` it writes the land at the end, with all holes; with
`--rows <file.tsv>` it writes every frame as a row of a shot run (`specs/05-columns.md`), which `loam
free` can read. Give `--land` with the rows, so that the rows name the land's file. The last row is the state at the
end. If the wind changes during the session, a column `wind` after `blast` gives it for each frame.
