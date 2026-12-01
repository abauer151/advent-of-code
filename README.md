# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), in Rust.

## Usage

```bash
./scripts/new-day.sh 1          # scaffold src/bin/day01.rs and fetch the input
cargo test --bin day01          # run the example tests
cargo run --release --bin day01 # solve with the real input
```

To fetch inputs automatically, put your adventofcode.com session cookie in `.env`:

```bash
AOC_SESSION=your-session-cookie
```

Puzzle inputs and `.env` are gitignored: Advent of Code asks that inputs not be shared.
