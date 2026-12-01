use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

fn numbers_by_occurrence(input: &str) -> Vec<(u64, usize)> {
    input
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .fold(HashMap::new(), |mut counts, n| {
            *counts.entry(n).or_insert(0) += 1;
            counts
        })
        .into_iter()
        .collect()
}

fn part1(input: &str) -> u64 {
    let mut pairs = numbers_by_occurrence(input);

    pairs.sort_by_key(|&(_, count)| Reverse(count));
    pairs.iter().take(3).map(|&(n, _)| n).product()
}

fn part2(input: &str) -> u64 {
    let mut pairs = numbers_by_occurrence(input);

    pairs.sort_by_key(|&(_, count)| count);
    pairs.iter().take(3).map(|&(n, _)| n).product()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("couldn't read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input.example.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
