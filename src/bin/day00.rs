//! Day 0: Template.

use advent_2026::{Error, print};

fn main() -> std::io::Result<()> {
    let input = advent_2026::input(0)?; // CHANGEME

    print(1, part1(&input));
    print(2, part2(&input));

    Ok(())
}

/// Part 1.
fn part1(_: &str) -> Result<usize, Error> {
    Ok(0)
}

/// Part 2.
fn part2(_: &str) -> Result<usize, Error> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day00_part1_example() -> Result<(), Error> {
        // assert_eq!(part1("")?, 0);
        Ok(())
    }

    #[test]
    fn day00_part2_example() -> Result<(), Error> {
        // assert_eq!(part2("")?, 0);
        Ok(())
    }
}
