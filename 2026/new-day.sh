#!/usr/bin/env bash
# Scaffold a new Advent of Code day.
# Usage: ./new-day.sh [day]   (defaults to the next day after the highest existing one)
set -euo pipefail

cd "$(dirname "$0")"

if [[ $# -ge 1 ]]; then
    day=$((10#$1))
else
    last=$(ls -d [0-9][0-9] 2>/dev/null | sort | tail -n 1 || true)
    day=$(( ${last:+10#$last} + 1 ))
fi

dir=$(printf "%02d" "$day")

if [[ -e "$dir" ]]; then
    echo "error: $dir already exists" >&2
    exit 1
fi

mkdir "$dir"
cargo init --vcs none --name "day$dir" "$dir"

touch "$dir/input.txt" "$dir/input.example.txt"

cat > "$dir/src/main.rs" <<'EOF'
use std::fs;

fn part1(input: &str) -> u64 {
    println!("input: {}", input);

    0
}

// fn part2(input: &str) -> u64 {
//     println!("input: {}", input);
//
//     0
// }

fn main() {
    let input = fs::read_to_string("input.txt").expect("couldn't read input.txt");
    println!("Part 1: {}", part1(&input));
    // println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input.example.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(EXAMPLE), 0);
    // }
}
EOF

echo "Created $dir"
