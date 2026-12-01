//! Shared helpers for Advent of Code solutions.

use std::fmt::Display;
use std::time::Instant;

/// Reads `inputs/dayNN.txt`, with the trailing newline removed.
pub fn input(day: u8) -> String {
    let path = format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {path}: {e}\nrun: ./scripts/new-day.sh {day}"))
        .trim_end_matches(['\r', '\n'])
        .to_string()
}

/// Runs a part, printing its answer and how long it took.
pub fn run<T: Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{label}: {answer}  ({:.2?})", start.elapsed());
}
