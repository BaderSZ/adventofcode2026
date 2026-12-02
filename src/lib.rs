//! Advent of Code 2026.
//!
//! Files saved as `src/bin/dayNN.rs`.
//! Run one day with `cargo run --bin dayNN`.

use std::fmt::Display;
// use std::process;

pub mod error;

pub use error::Error;

/// Location of today day's puzzle input (crate root .. `/inputs/day01.txt`).
pub fn input_path(day: u8) -> String {
    format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"))
}

/// Read puzzle input, error if read failed.
pub fn input(day: u8) -> std::io::Result<String> {
    let path = input_path(day);
    std::fs::read_to_string(&path)
}

/// Print one part's answer, or the error it returned.
pub fn print<T: Display>(part: u8, answer: Result<T, Error>) {
    match answer {
        Ok(value) => println!("part {part}: {value}"),
        Err(error) => eprintln!("part {part}: error: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_path_is_zero_padded() {
        assert!(input_path(3).ends_with("/inputs/day03.txt"));
    }
}
