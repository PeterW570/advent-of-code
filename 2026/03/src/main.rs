use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Location {
    row: usize,
    col: usize,
}

#[derive(Debug, Clone, Copy)]
struct Offset {
    row_delta: isize,
    col_delta: isize,
}

impl Offset {
    fn rotate_cw(self) -> Offset {
        Offset {
            row_delta: self.col_delta,
            col_delta: -self.row_delta,
        }
    }
}

impl Location {
    fn offset_to(self, other: Location) -> Offset {
        Offset {
            row_delta: other.row as isize - self.row as isize,
            col_delta: other.col as isize - self.col as isize,
        }
    }

    fn translate(self, by: Offset) -> Option<Location> {
        Some(Location {
            row: self.row.checked_add_signed(by.row_delta)?,
            col: self.col.checked_add_signed(by.col_delta)?,
        })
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

                if let Some(bottom_row) = &tree_rows.get(target_row)
                    && bottom_row.contains(&Location {
                        row: target_row,
                        col: top_left_tree.col,
                    })
                    && bottom_row.contains(&Location {
                        row: target_row,
                        col: top_right_tree.col,
                    })
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn target_corner_exists(tree_rows: &[Vec<Location>], target_corner: &Location) -> bool {
    tree_rows
        .get(target_corner.row)
        .is_some_and(|row| row.contains(target_corner))
}

fn part2(input: &str) -> u64 {
    let tree_rows = get_trees_in_rows(input);
    let mut squares = 0;

    for (row_idx, row) in tree_rows.iter().enumerate() {
        for top_left_tree in row.iter() {
            let top_right_trees = tree_rows
                .iter()
                .skip(row_idx)
                .flat_map(|rows| rows.iter().filter(move |tree| tree.col > top_left_tree.col));

            for top_right_tree in top_right_trees {
                let diff = top_left_tree.offset_to(*top_right_tree);
                let rotation = diff.rotate_cw();

                let target_corner_1 = top_right_tree.translate(rotation);
                let target_corner_2 = top_left_tree.translate(rotation);

                if target_corner_1.is_some_and(|corner| target_corner_exists(&tree_rows, &corner))
                    && target_corner_2
                        .is_some_and(|corner| target_corner_exists(&tree_rows, &corner))
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("couldn't read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(solve: fn(&str) -> u64, cases: &[(&str, u64)]) {
        for (i, &(input, expected)) in cases.iter().enumerate() {
            assert_eq!(solve(input), expected, "example {} failed:\n{input}", i + 1);
        }
    }

    #[test]
    fn part1_examples() {
        check(
            part1,
            &[
                ("#...#\n.....\n.....\n.....\n#...#", 1),
                (".#..#\n.....\n.....\n.#..#\n.....", 1),
                (".....\n.....\n.##..\n.##..\n.....", 1),
                ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
                ("#..#\n.##.\n.##.\n#..#", 2),
                ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
                (
                    "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                    2,
                ),
                (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
                ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
                ("#####\n#####\n#####\n#####\n#####", 30),
            ],
        );
    }

    #[test]
    fn part2_examples() {
        check(
            part2,
            &[
                ("#...#\n.....\n.....\n.....\n#...#", 1),
                (".#...\n....#\n.....\n#....\n...#.", 1),
                ("..#..\n.....\n#...#\n.....\n..#..", 1),
                (
                    "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
                    1,
                ),
                (
                    "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                    6,
                ),
                (
                    "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                    6,
                ),
                ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
                (
                    "#######\n#######\n#######\n#######\n#######\n#######\n#######",
                    196,
                ),
            ],
        );
    }
}
