//! Error type for puzzles.

use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// Puzzle input didn't match the expected format.
    Parse(String),
    /// Not solved yet.
    Unsolved,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(reason) => write!(f, "Bad puzzle input: {reason}"),
            Self::Unsolved => write!(f, "Not solved yet."),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_explains_the_error() {
        assert_eq!(Error::Parse("x".into()).to_string(), "Bad puzzle input: x");
        assert_eq!(Error::Unsolved.to_string(), "Not solved yet.");
    }
}
