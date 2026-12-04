use std::{fs, str::Chars};

fn valid_with_instructions(chars: Chars, count: usize) -> bool {
    let mut locked: Vec<char> = chars.clone().take(count).collect();

    for (idx, char) in chars.enumerate() {
        let locked_idx = idx % count;
        let locked_char = locked[locked_idx];
        // println!("{}: {} | ({}: {})", idx, char, locked_idx, locked_char);

        if locked_char == char {
            continue;
        } else if locked_char == '?' {
            locked[locked_idx] = char;
        } else if char == '?' {
            continue;
        } else {
            return false;
        }
    }

    true
}

fn part1(input: &str) -> usize {
    let mut total = 0;

    for line in input.lines() {
        let mut instructions_required = 1;
        while !valid_with_instructions(line.chars(), instructions_required) {
            instructions_required += 1;
        }

        total += instructions_required;
    }

    total
}

fn part2(input: &str) -> usize {
    let mut total = 0;

    let mut instructions_required = 1;
    while !valid_with_instructions(input.replace("\n", "").chars(), instructions_required) {
        instructions_required += 1;
    }

    total += instructions_required;

    total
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
