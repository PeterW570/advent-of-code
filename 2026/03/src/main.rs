use std::{fmt, fs};

#[derive(Debug)]
struct Location {
    row: usize,
    col: usize,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.row, self.col)
    }
}

impl PartialEq for Location {
    fn eq(&self, other: &Self) -> bool {
        self.row == other.row && self.col == other.col
    }
}

fn get_trees_in_rows(input: &str) -> Vec<Vec<Location>> {
    input
        .lines()
        .enumerate()
        .map(|(i, line)| {
            line.trim()
                .chars()
                .enumerate()
                .filter(|(_, char)| *char == '#')
                .map(move |(j, _)| Location { row: i, col: j })
                .collect()
        })
        .collect()
}

fn part1(input: &str) -> u64 {
    let tree_rows = get_trees_in_rows(input);
    let mut squares = 0;

    for row in tree_rows.iter() {
        for (tree_idx, top_left_tree) in row.iter().enumerate() {
            for top_right_tree in row.iter().skip(tree_idx + 1) {
                let side_size = top_right_tree.col - top_left_tree.col;
                let target_row = top_left_tree.row + side_size;

                if let Some(bottom_row) = &tree_rows.get(target_row) {
                    if bottom_row.contains(&Location {
                        row: target_row,
                        col: top_left_tree.col,
                    }) && bottom_row.contains(&Location {
                        row: target_row,
                        col: top_right_tree.col,
                    }) {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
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

    #[test]
    fn part1_examples() {
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(part1(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);

        assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);

        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);

        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(EXAMPLE), 0);
    // }
}
