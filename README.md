# 🎄 Advent of Code 2026 — in Rust

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written in **Rust**.

## How I work

Advent of Code is a puzzle challenge, so the thinking has to come from me.
Every approach, algorithm and design decision in this repository is mine.

I use [Claude Code](https://claude.com/claude-code) as a support tool, with a strictly limited role:

- ✅ **Writing tests (TDD).** Claude turns the puzzle text into test cases: the official examples for
  part 1 and part 2, plus edge cases derived from the problem statement. The tests start red.
- ✅ **Analysis and explanations.** If a case fails, Claude explains *why* it fails, without
  handing me the fix.
- ✅ **Review.** Once a day is solved, Claude can comment on idiomatic Rust and performance.
- ❌ **No solution design.** Claude does not choose the algorithm and does not hint at one.

These rules are written down in [`CLAUDE.md`](CLAUDE.md) and in the skills under
[`.claude/skills/`](.claude/skills), so they apply to every session.

## Workflow

1. `scripts/new-day.sh N` scaffolds `day-NN`.
2. I paste the puzzle text into `day-NN/README.md`.
3. Claude writes the tests from the examples (`aoc-tests` skill). They fail.
4. I write the logic in `src/lib.rs` until the tests are green.
5. I run the solution on my personal input and submit the answer.
6. Part 2 repeats steps 2–5.

## Repository layout

```
day-NN/
├── README.md            puzzle statement notes
├── input/
│   ├── example*.txt     examples from the puzzle text (committed)
│   └── input.txt        my personal input (NOT committed)
├── src/
│   ├── lib.rs           part1 / part2 — my logic
│   └── main.rs          runner
└── tests/examples.rs    tests (written by Claude)
```

## Running

```bash
# run a day against your own input (put it in day-NN/input/input.txt)
cargo run -p day-01 --release

# run the tests of a day
cargo test -p day-01

# scaffold a new day
scripts/new-day.sh 2
```

## Progress

| Day | Title                | Part 1 | Part 2 |
| --- | -------------------- | :----: | :----: |
| 01  | Dusty Shed           |   ⭐   |   ⭐   |
| 02  | Fulminating Farmland |   ⭐   |   ⭐   |
| 03  | Foggy Forest         |   ⭐   |   ⭐   |
| 04  | Perilous Pier        |   ⭐   |   ⭐   |
| 05  | Rhythmic Factory     |   ⭐   |   ⭐   |
| 06  | Obscured Airfield    |   ⭐   |   ⭐   |
| 07  | Lava Flows           |   ⭐   |        |
| 08  | Word Pass            |   ⭐   |        |

## A note on puzzle inputs

The author of Advent of Code asks people not to publish their personal puzzle inputs.
They are excluded through `.gitignore`: only the small examples from the puzzle text are committed.
To run a solution, download your own input from the Advent of Code website.
