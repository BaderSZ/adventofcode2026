//! Day 1: multiply the three most common numbers in the input.

use advent_2026::{Error, print};

fn main() -> std::io::Result<()> {
    let input = advent_2026::input(2)?;
    print(1, part1(&input));
    print(2, part2(&input));

    Ok(())
}

const COLORS: &str = "roygbv";

/// Get the distance/sum of steps
fn part1(input: &str) -> Result<usize, Error> {
    let colors = parse(input)?;

    let starts = std::iter::once(0).chain(colors.iter().copied());
    Ok(starts
        .zip(colors.iter().copied())
        .map(|(from, to)| distance(from, to))
        .sum())
}

/// Maximize steps: resort by max step colors (max-min), then get distance
fn part2(input: &str) -> Result<usize, Error> {
    let program = input.trim();
    for letter in program.chars() {
        color_number(letter)?;
    }

    let mut rearranged = String::with_capacity(program.len());
    // Reordered by distance
    for color in "rvbgyo".chars() {
        let count = program.chars().filter(|&letter| letter == color).count();
        rearranged.extend(std::iter::repeat_n(color, count));
    }

    part1(&rearranged)
}

/// Parse input file of color chars to their number
fn parse(input: &str) -> Result<Vec<usize>, Error> {
    input.trim().chars().map(color_number).collect()
}

/// Get color/step size
fn color_number(letter: char) -> Result<usize, Error> {
    COLORS
        .find(letter)
        .ok_or(Error::Parse(format!("unknown color '{letter}'")))
}

/// Get the distance to the next color
fn distance(from: usize, to: usize) -> usize {
    match (to + COLORS.len() - from) % COLORS.len() {
        0 => COLORS.len(),
        steps => steps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_02_distance() -> Result<(), Error> {
        assert_eq!(distance(1, 1), COLORS.len());
        assert_eq!(distance(1, 2), 1);
        assert_eq!(distance(1, 5), 4);
        assert_eq!(distance(6, 6), 6);
        Ok(())
    }

    #[test]
    fn day_02_color_number() -> Result<(), Error> {
        assert_eq!(color_number('r')?, 0);
        assert_eq!(color_number('o')?, 1);
        assert!(matches!(color_number('x'), Err(Error::Parse(_))));

        Ok(())
    }

    #[test]
    fn day_02_parse() -> Result<(), Error> {
        assert_eq!(parse("r")?, [0]);
        assert_eq!(parse("roy")?, [0, 1, 2]);
        assert_eq!(parse("ry")?, [0, 2]);
        Ok(())
    }

    #[test]
    fn day02_part1_example() -> Result<(), Error> {
        assert_eq!(part1("roygbv")?, 11);
        assert_eq!(part1("vbgyor")?, 30);
        assert_eq!(part1("vvvvvv")?, 35);
        Ok(())
    }

    #[test]
    fn day02_part2_example() -> Result<(), Error> {
        assert_eq!(part2("vrvbvg")?, 33); // rvvvbg
        assert_eq!(part2("groovyyoyo")?, 55);
        assert_eq!(part2("roygbvroygbvroygbv")?, 103);
        Ok(())
    }
}
