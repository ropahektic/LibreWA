# Loam

A turn-based artillery game: characters walk, jump, swing on ropes and shoot at each other over land
that bursts. "Loam" is a working name, and everything drawn is a placeholder.

To play, open `play/index.html` with a double click.

## The parts

- `src/`: the simulation, a library. It draws nothing, reads no files and has no clock.
- `src/bin/loam/`: the `loam` command. It runs the simulation over recorded cases, plays recorded
  sessions again and builds the page.
- `play/`: the playable page, with drawing and keys around the same library (`play/README.md`).
- `specs/`: the rules, in words. The first lines of each file in `src/` name the spec it follows.
- `cases/`: recorded runs which the simulation has to match to the last unit (`cases/README.md`).
- `tests/`: tests that use the built page or the cases. All others stand below the code they test.
- `QUESTIONS.md`: what the specs leave open, and what the code does in the meantime.

## How a frame runs

A `World` and one `Orders` per character go in, and the next `World` comes out. `World::advance` in
`src/world.rs` has two halves:

1. `after_flight`: everything moves, one body after the other, and hits land or each other.
2. `after_orders`: the characters obey the keys that act at once, such as jump and fire. Projectiles
   go off. Then every character does what its state calls for: walk, aim, charge, get up, die.

A `World` knows nothing of turns. A `Game` (`src/game/`) stands around it: it tells every character in
each frame what it may do, and decides from what came of it when a turn starts, pauses and ends, who is
next, and when the game is over. `Game::take_up` goes on with a game between two of its turns, which is how
`loam flow` plays the whole turns of `cases/3a-flow`. What the specs leave open about that is in `src/unrecorded.rs`, one small
answer each. The page does not use `Game` yet; its practice without turns is `src/session/`.

The order matters everywhere. Swapping two steps that look independent usually breaks some case.

All numbers are whole: a `Fixed` has 65536 units to the pixel, an `Angle` 65536 to the full turn. The
same input gives the same output on every machine, which replays and network games need. So there
are no floating-point numbers in the simulation.

## Where to start reading

`src/lib.rs` lists all modules by topic. A good way in:

1. `src/world.rs`: the frame as a whole.
2. `src/character/`: what a character is, and its states.
3. `src/behaviour.rs`: what it does in each state.
4. `src/launcher.rs`, `src/projectile.rs`, `src/blast.rs`: one weapon from the key to the hole.
5. `src/game/`: the turns around all that.

`src/rope/swing.rs` is the hardest part; leave it for last.

## Adding a weapon

Its rules need a spec first, and cases to check it by.

A weapon that sends off a body which flies, bounces and goes off needs only a record: a constant in
`src/weapon_record.rs`, listed in `THROWN_WEAPONS`. Its name there is also its name in cases. All such
weapons go through the same states (`src/launcher.rs`), and their bodies go by the values of the record
(`src/projectile.rs`). If a rule asks for a value that no weapon had before, the record gets a new field.

Any other weapon has to be followed through the code. `src/arrow.rs` (something that flies in its own way),
`src/tools.rs` (a use without a shot) and `src/glider.rs` (a state of movement) are examples:

1. `src/controls.rs`: the name in `Weapon`.
2. `src/launcher.rs`: whether the fire key begins a use (`can_begin`), and what leaves the character at the end
   of firing (`fire`). What it does from then on gets a file of its own.
3. `src/behaviour.rs`: how the weapon is raised (`raise_weapon`), how far it can be aimed (`move_aim`)
   and what charging and firing do (`take_time`).
4. `src/bin/loam/columns.rs` (`WEAPON_WORDS`): its name in cases.

To practise with a weapon, it needs a name in `src/session/recording.rs` (`WEAPONS`), and `play/src/lib.rs`
and `play/src/picture.rs` have to offer and show it. The page knows two weapons so far.

## Building and testing

    cargo build --release
    ./target/release/loam page              # after every change in src/ or play/
    cargo test --release
    ./target/release/loam check cases/1a-flight     # the same for every folder in cases/
    ./target/release/loam list cases/2b-settle      # every single value that differs, as a table
    ./target/release/loam flow cases/3a-flow/f001.tsv   # a whole turn, as a table like those of step and free

`step` and `free` name the columns they take over from the case, and refuse a case with a column that nobody
knows. `flow` names what the game had to know and the case does not tell. All of that goes to the error output,
apart from the table. For whole turns `check` judges the phase, the clocks and whose turn it is apart from the
motion and from the rest of the turn.

The page needs the Rust target `wasm32-unknown-unknown`. A test fails while the page is older than the
code. `cargo fmt` keeps the layout.
