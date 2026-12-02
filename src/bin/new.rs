//! Create `src/bin/dayNN.rs` from `day00.rs` template.
//!
//! Run with `cargo new-day <day>`.

use std::fs::OpenOptions;
use std::io::Write;
use std::process::ExitCode;

const TEMPLATE: &str = include_str!("day00.rs");

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let day = match args.as_slice() {
        [arg] => match parse_day(arg) {
            Ok(day) => day,
            Err(message) => {
                eprintln!("{message}");
                return ExitCode::from(2);
            }
        },
        _ => {
            eprintln!("usage: cargo new-day <day>");
            return ExitCode::from(2);
        }
    };

    let path = format!("{}/src/bin/day{day:02}.rs", env!("CARGO_MANIFEST_DIR"));

    // create_new fails if the file already exists.
    let file = OpenOptions::new().write(true).create_new(true).open(&path);
    let written = file.and_then(|mut file| file.write_all(render(day).as_bytes()));

    match written {
        Ok(()) => {
            println!("{path}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{path}: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Parse day from CLI input, 1-25.
fn parse_day(arg: &str) -> Result<u8, String> {
    match arg.parse::<u8>() {
        Ok(day @ 1..=25) => Ok(day),
        _ => Err(format!("'day' ('{arg}') must be between 1 and 25")),
    }
}

/// Swap inline day numbers.
fn render(day: u8) -> String {
    TEMPLATE
        .replace("//! Day 0: Template.", &format!("//! Day {day}."))
        .replace("input(0)?; // CHANGEME", &format!("input({day})?;"))
        .replace("day00_", &format!("day{day:02}_"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_day_accepts_1_to_25() {
        assert_eq!(parse_day("1"), Ok(1));
        assert_eq!(parse_day("07"), Ok(7));
        assert_eq!(parse_day("25"), Ok(25));
    }

    #[test]
    fn parse_day_rejects_others() {
        assert!(parse_day("0").is_err());
        assert!(parse_day("-10").is_err());
        assert!(parse_day("26").is_err());
        assert!(parse_day("abc").is_err());
    }

    #[test]
    fn render_replaces_day_zero() {
        let code = render(7);

        assert!(
            code.starts_with("//! Day 7.\n"),
            "Head comment 'Day...' is incorrect"
        );
        assert!(
            code.contains("advent_2026::input(7)?;\n"),
            "input() number wasn't modified"
        );
        assert!(
            code.contains("fn day07_part1_example()"),
            "Test function not renamed"
        );
        assert!(!code.contains("CHANGEME"), "CHANGEME string still in file");
        assert!(!code.contains("day00"), "File still contains 'day00'");
    }
}
