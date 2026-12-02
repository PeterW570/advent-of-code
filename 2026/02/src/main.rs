use std::fs;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const N: usize = WAYPOINTS.len();

/// Parse input into waypoint indices (0..N).
fn parse(input: &str) -> Vec<usize> {
    input
        .trim()
        .chars()
        .map(|c| {
            WAYPOINTS
                .iter()
                .position(|&w| w == c)
                .unwrap_or_else(|| panic!("unknown waypoint {c:?}"))
        })
        .collect()
}

/// Steps to move forward from `curr` to `target`; a full lap if they're equal.
fn advance(curr: usize, target: usize) -> usize {
    (target + N - curr - 1) % N + 1
}

fn part1(input: &str) -> usize {
    parse(input)
        .into_iter()
        .scan(0, |curr, target| {
            let d = advance(*curr, target);
            *curr = target;
            Some(d)
        })
        .sum()
}

fn part2(input: &str) -> usize {
    let mut remaining = [0usize; N];
    for i in parse(input) {
        remaining[i] += 1;
    }

    let mut curr = 0;
    let mut dist = 0;
    while remaining.iter().any(|&c| c > 0) {
        // Greedily take the available waypoint that is furthest away.
        let target = (0..N)
            .filter(|&i| remaining[i] > 0)
            .max_by_key(|&i| advance(curr, i))
            .unwrap();
        dist += advance(curr, target);
        remaining[target] -= 1;
        curr = target;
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
