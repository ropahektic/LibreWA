# Loam: first brief

Loam is a new, original turn-based artillery game. Characters walk, jump and swing on a rope over
land that blasts can cut into. It has its own name, characters, art and maps; shapes are
placeholders for now.

Its movement is defined by written rules, and checked by recorded cases. The aim is a program
that follows the rules exactly, to the last fixed-point unit, written as clear code that a game
programmer enjoys reading.

## The folder

Everything you need is in this folder, and you work only here.
- `specs/`: the rules, 00 to 08. Start with 00 (conventions) and read them in order.
- `cases/`: recorded runs with the right answers, and `cases/README.md` for the format.
- `src/`, `play/`, `tests/`: the code so far.
  - A previous builder wrote it from the same specs.
  - Every case group is exact with it.
  - Read `README.md` first for the parts and how a frame runs.
- `QUESTIONS.md`: open and answered questions about the specs.
- `RENAME.md`: names to change in the existing code, before anything else.
- `inbox/` and `outbox/`: how you talk with the project (below).

## Commands

- `cargo build --release`, then:
  - `loam step <run.tsv>`: predicts each next row from the recorded one;
  - `loam free <run.tsv>`: runs from the first row on its own predictions;
  - `loam check <folder>`: runs both over a folder and reports exact frames and runs;
  - `loam page`: rebuilds `play/index.html`;
  - `loam replay <recording>`: replays a session recorded on the page.
- `cargo test`: the unit tests. Everything stays exact and warning-free at every commit.

## How to work

- Work only from `specs/`, `cases/` and the messages in `inbox/`. If a rule is unclear or
  missing, write it in `QUESTIONS.md`, put a short note in `outbox/`, and go on with something
  else. Never tune a constant or special-case a run to make a case pass: the rules must hold for
  runs you have not seen as well.
- Build the normal use of each weapon first. Once a weapon is exact in about ten runs of its
  group, it is done: list every other run of that group with its first difference, one line
  each, and go on to the next task without looking for the cause. Those differences usually
  come from things not built yet. The same holds for `3a-flow`: its remaining differences are
  listed, not chased. Every group that was exact before must stay exact.
- Don't look for, recall or imitate the code or internals of any existing game. If you think
  you know how some other program does something, don't use it: ask for the rule.
- Messages:
  - **Incoming:** messages arrive as files in `inbox/`, named by date and number
    (`2026-12-17-01.md`). Read new ones when you start and after each finished step.
  - **Outgoing:** reports and questions go to `outbox/` in the same naming. Keep them short:
    what you did, exact frames and runs per group and mode, open questions with the case id and
    frame.
  - **No other channel:** don't message any other session or program.
- Git: commit finished steps locally, in small steps, with plain messages. No remotes.

## First task

1. Read `specs/` 00 to 08, `cases/README.md`, `README.md` and `QUESTIONS.md`.
2. Build, run `loam check` on every folder in `cases/`, and run `cargo test`. Report the numbers
   in `outbox/`.
3. Make the changes in `RENAME.md`. Behaviour must not change: check after each commit.
4. Then wait for the next message in `inbox/`.
