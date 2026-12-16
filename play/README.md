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

## Recordings

"Copy recording" gives the session as text: the map and its seed, the start, the rope, the keys of every
frame and the state at the end. Saved as a file, it can be played again:

    cargo run --release -- replay <file>

This prints the state at the end, and fails if it is not the one the page had. The format is
described in `src/session/recording.rs` of the library.

With `--land <file.pbm>` it also writes the land at the start and prints the settings; with
`--rows <file.tsv>` it writes every frame as a row of a shot run (`specs/05-columns.md`), which `loam
free` can read. Give both, so that the rows name the land's file. The last row is the state at the
end. If the wind changes during the session, a column `wind` after `blast` gives it for each frame.
