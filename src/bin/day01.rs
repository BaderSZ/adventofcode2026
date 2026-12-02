//! Day 1

use std::cmp::Reverse;
use std::collections::HashMap;

use itertools::Itertools;

use advent_2026::{Error, print};

fn main() -> std::io::Result<()> {
    let input = advent_2026::input(1)?;
    print(1, part1(&input));
    print(2, part2(&input));
    println!("Solution with itertools:");
    print(1, part1_itertools(&input));
    print(1, part2_itertools(&input));

    Ok(())
}

/// Product of 3 most common numbers in the input.
fn part1(input: &str) -> Result<usize, Error> {
    let counts: HashMap<usize, usize> = generate_hashmap(input)?;

    let mut ranked: Vec<(usize, usize)> = counts.into_iter().collect();

    // Most frequent first, equal counts go to the larger number.
    ranked.sort_by_key(|&(number, count)| Reverse((count, number)));

    Ok(ranked.iter().take(3).map(|&(number, _)| number).product())
}

/// Product of 3 least common numbers in the input list.
fn part2(input: &str) -> Result<usize, Error> {
    let counts: HashMap<usize, usize> = generate_hashmap(input)?;

    // Least frequent first, equal counts go to the lower number.
    let mut ranked: Vec<(usize, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|&(number, count)| (count, number));

    Ok(ranked.iter().take(3).map(|&(number, _)| number).product())
}

/// Generate a hashmap of number:freq
fn generate_hashmap(input: &str) -> Result<HashMap<usize, usize>, Error> {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for word in input.split_whitespace() {
        let number: usize = word
            .parse()
            .map_err(|_| Error::Parse(format!("'{word}' is not a number")))?;
        *counts.entry(number).or_default() += 1;
    }

    Ok(counts)
}

/// Use itertools for counting+sorting/ranking
fn itertools_ranked(input: &str) -> Result<Vec<usize>, Error> {
    let counts = input
        .split_whitespace()
        .map(|word| {
            word.parse::<usize>()
                .map_err(|_| Error::Parse(format!("'{word}' is not a number")))
        })
        .process_results(|numbers| numbers.counts())?;

    Ok(counts
        .into_iter()
        .sorted_by_key(|&(number, count)| (count, number))
        .map(|(number, _)| number)
        .collect())
}

/// Alternative solution for part 1 using crate
fn part1_itertools(input: &str) -> Result<usize, Error> {
    Ok(itertools_ranked(input)?.iter().rev().take(3).product())
}

/// Alternative solution for part 2 using crate
fn part2_itertools(input: &str) -> Result<usize, Error> {
    Ok(itertools_ranked(input)?.iter().take(3).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "5 3 9 5 2 3 5";

    #[test]
    fn part1_example() -> Result<(), Error> {
        assert_eq!(part1(EXAMPLE)?, 135); // 5 * 3 * 9
        assert_eq!(part1_itertools(EXAMPLE)?, 135); // 5 * 3 * 9
        Ok(())
    }

    #[test]
    fn part2_example() -> Result<(), Error> {
        assert_eq!(part2(EXAMPLE)?, 54); // 2 * 3 * 9
        assert_eq!(part2_itertools(EXAMPLE)?, 54); // 2 * 3 * 9
        Ok(())
    }

    #[test]
    fn day01_generate_hashmap() -> Result<(), Error> {
        assert_eq!(
            generate_hashmap("1\n9\n2\n2")?,
            HashMap::<usize, usize>::from([(1, 1), (9, 1), (2, 2)]),
        );
        assert_eq!(
            generate_hashmap("1\n93\n2")?,
            HashMap::<usize, usize>::from([(1, 1), (93, 1), (2, 1)]),
        );

        Ok(())
    }

    #[test]
    fn day01_generate_ranked() -> Result<(), Error> {
        assert_eq!(itertools_ranked("1\n9\n2\n2")?, [1, 9, 2]);
        assert_eq!(itertools_ranked("1\n93\n2")?, [1, 2, 93]);
        assert_eq!(itertools_ranked("2\n1\n93\n2")?, [1, 93, 2]);

        Ok(())
    }

    #[test]
    fn part1_rejects_non_numbers() {
        assert!(matches!(part1("1 two 3"), Err(Error::Parse(_))));
    }
}
