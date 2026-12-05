use std::{collections::HashSet, fs, str::FromStr};

enum Button {
    Number(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: String, to: String },
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Button::Number(n) => value * 10 + n,
            Button::Multiply(n) => value * n,
            Button::Divide(n) => value / n,
            Button::Replace { from, to } => value.to_string().replace(from, to).parse().unwrap(),
            Button::Octal => format!("{value:o}").parse().unwrap(),
            Button::Backspace => value / 10,
        }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("not a button: {s}"))?;
        let num = |n: &str| n.parse().map_err(|_| format!("bad number in {s}"));

        Ok(match inner {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ if inner.starts_with('*') => Button::Multiply(num(&inner[1..])?),
            _ if inner.starts_with('/') => Button::Divide(num(&inner[1..])?),
            _ => match inner.split_once("->") {
                Some((from, to)) => Button::Replace { from: from.into(), to: to.into() },
                None => Button::Number(num(inner)?),
            },
        })
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    input.split_whitespace().map(|b| b.parse().unwrap()).collect()
}

fn part1(input: &str) -> u64 {
    let buttons = parse_input(input);
    let mut seen = HashSet::new();
    let mut frontier = HashSet::from([0]);

    for _ in 0..3 {
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().map(move |b| b.apply(v)))
            .collect();
        seen.extend(&frontier);
    }

    seen.iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons = parse_input(input);
    let limit = 10_000;
    let mut seen = HashSet::new();
    let mut stack = vec![0];

    while let Some(value) = stack.pop() {
        for button in &buttons {
            let next = button.apply(value);
            if next < limit && seen.insert(next) {
                stack.push(next);
            }
        }
    }

    seen.iter().sum()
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
