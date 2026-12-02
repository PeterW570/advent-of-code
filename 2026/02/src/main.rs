use std::fs;

const WAYPOINTS: &str = "roygbv";

fn advance(curr: char, target: char) -> usize {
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

fn main() {
    let input = fs::read_to_string("input.txt").expect("couldn't read input.txt");
    println!("Part 1: {}", part1(&input));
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
}
