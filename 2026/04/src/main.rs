use std::{fs, str::Chars};

fn valid_with_instructions(chars: Chars, count: usize) -> bool {
    let mut locked: Vec<char> = chars.clone().take(count).collect();

    chars.enumerate().all(|(idx, c)| {
        let slot = &mut locked[idx % count];
        match (*slot, c) {
            (a, b) if a == b => true,
            ('?', _) => {
                *slot = c;
                true
            }
            (_, '?') => true,
            _ => false,
        }
    })
}

fn min_instructions(chars: Chars) -> usize {
    (1..)
        .find(|&n| valid_with_instructions(chars.clone(), n))
        .unwrap()
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|line| min_instructions(line.chars()))
        .sum()
}

fn part2(input: &str) -> usize {
    min_instructions(input.replace("\n", "").chars())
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

    fn check(solve: fn(&str) -> usize, cases: &[(&str, usize)]) {
        for (i, &(input, expected)) in cases.iter().enumerate() {
            assert_eq!(solve(input), expected, "example {} failed:\n{input}", i + 1);
        }
    }

    #[test]
    fn part1_individual_examples() {
        check(
            part1,
            &[
                ("rgbrgbrgbr", 3),
                ("?rv", 2),
                ("o??v???y", 5),
                ("??bg?v??", 4),
                ("??b?????", 1),
                ("???", 1),
            ],
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 16);
    }
}
