use std::{collections::HashSet, fs};

trait Button {
    fn apply(&self, current_value: u64) -> u64;
}

struct NumberButton {
    value: u64,
}

impl Button for NumberButton {
    fn apply(&self, current_value: u64) -> u64 {
        match current_value {
            0 => self.value,
            _ => current_value * 10 + self.value,
        }
    }
}

struct MultiplyButton {
    value: u64,
}

impl Button for MultiplyButton {
    fn apply(&self, current_value: u64) -> u64 {
        current_value * self.value
    }
}

struct DivideButton {
    value: u64,
}

impl Button for DivideButton {
    fn apply(&self, current_value: u64) -> u64 {
        current_value / self.value
    }
}

struct ReplaceButton {
    to_replace: u64,
    replace_with: u64,
}

impl Button for ReplaceButton {
    fn apply(&self, current_value: u64) -> u64 {
        current_value
            .to_string()
            .replace(&self.to_replace.to_string(), &self.replace_with.to_string())
            .parse()
            .unwrap()
    }
}

struct OctalButton {}

impl Button for OctalButton {
    fn apply(&self, current_value: u64) -> u64 {
        format!("{:o}", current_value).parse().unwrap()
    }
}

struct BackspaceButton {}

impl Button for BackspaceButton {
    fn apply(&self, current_value: u64) -> u64 {
        current_value / 10
    }
}

fn parse_input(input: &str) -> Vec<Box<dyn Button>> {
    input
        .split_whitespace()
        .map(|btn| -> Box<dyn Button> {
            let to_parse = &btn[1..btn.len() - 1];
            if let Some(n) = to_parse.strip_prefix('*') {
                Box::new(MultiplyButton {
                    value: n.parse().unwrap(),
                })
            } else if let Some(n) = to_parse.strip_prefix('/') {
                Box::new(DivideButton {
                    value: n.parse().unwrap(),
                })
            } else if let Some((from, to)) = to_parse.split_once("->") {
                Box::new(ReplaceButton {
                    to_replace: from.parse().unwrap(),
                    replace_with: to.parse().unwrap(),
                })
            } else if to_parse == "oct" {
                Box::new(OctalButton {})
            } else if to_parse == "bksp" {
                Box::new(BackspaceButton {})
            } else {
                Box::new(NumberButton {
                    value: to_parse.parse().unwrap(),
                })
            }
        })
        .collect()
}

fn find_possible_results_with_depth(
    buttons: &Vec<Box<dyn Button>>,
    current_value: u64,
    depth: usize,
    max_depth: usize,
    results: &mut HashSet<u64>,
) {
    for button in buttons {
        let new_result = button.apply(current_value);

        results.insert(new_result);
        if depth < max_depth {
            find_possible_results_with_depth(buttons, new_result, depth + 1, max_depth, results);
        }
    }
}

fn part1(input: &str) -> u64 {
    let buttons = parse_input(input);

    let mut possible_results: HashSet<u64> = HashSet::new();

    find_possible_results_with_depth(&buttons, 0, 1, 3, &mut possible_results);

    possible_results.iter().sum()
}

fn find_possible_results_with_max_magnitude(
    buttons: &Vec<Box<dyn Button>>,
    current_value: u64,
    max_mag: u32,
    results: &mut HashSet<u64>,
) {
    for button in buttons {
        let new_result = button.apply(current_value);

        if results.contains(&new_result) || new_result >= 10u64.pow(max_mag) {
            continue;
        }

        results.insert(new_result);
        find_possible_results_with_max_magnitude(buttons, new_result, max_mag, results);
    }
}

fn part2(input: &str) -> u64 {
    let buttons = parse_input(input);

    let mut possible_results: HashSet<u64> = HashSet::new();

    find_possible_results_with_max_magnitude(&buttons, 0, 4, &mut possible_results);

    possible_results.iter().sum()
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
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
