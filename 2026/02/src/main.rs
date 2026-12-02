use std::{
    collections::{HashMap, HashSet},
    fs,
};

const WAYPOINTS: &str = "roygbv";

fn advance(curr: char, target: char) -> usize {
    if curr == target {
        return WAYPOINTS.len();
    }

    let curr_idx = WAYPOINTS.find(curr).unwrap();
    let target_idx = WAYPOINTS.find(target).unwrap();

    if curr_idx < target_idx {
        target_idx - curr_idx
    } else {
        WAYPOINTS.len() - curr_idx + target_idx
    }
}

fn part1(input: &str) -> u64 {
    let instructions = input.trim().chars();

    let mut curr: char = 'r';
    let mut dist: u64 = 0;
    for target in instructions {
        let advanced_dist = advance(curr, target) as u64;
        dist += advanced_dist;
        curr = target;
    }

    dist
}

fn part2(input: &str) -> u64 {
    let mut instructions_remaining: Vec<(char, usize)> = input
        .trim()
        .chars()
        .fold(HashMap::new(), |mut counts, n| {
            *counts.entry(n).or_insert(0) += 1;
            counts
        })
        .into_iter()
        .collect();

    let total_instructions: usize = instructions_remaining.iter().map(|(_, count)| count).sum();
    let mut curr: char = 'r';
    let mut dist: u64 = 0;
    for _ in 0..total_instructions {
        let available: HashSet<char> = instructions_remaining
            .iter()
            .filter(|&&(_, count)| count > 0)
            .map(|&(key, _)| key)
            .collect();

        let mut best_idx = WAYPOINTS.find(curr).unwrap();
        loop {
            let target = WAYPOINTS.chars().nth(best_idx).unwrap();
            if available.contains(&target) {
                let advanced_dist = advance(curr, target) as u64;
                dist += advanced_dist;
                curr = target;
                if let Some((_, count)) = instructions_remaining
                    .iter_mut()
                    .find(|(c, _)| *c == target)
                {
                    *count -= 1;
                }
                break;
            }

            if best_idx == 0 {
                best_idx = WAYPOINTS.len() - 1;
            } else {
                best_idx -= 1;
            }
        }
    }

    dist
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("couldn't read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
