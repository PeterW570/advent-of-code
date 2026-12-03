use std::{fmt, fs};

#[derive(Debug)]
struct Location {
    row: usize,
    col: usize,
}

impl Location {
    fn translate(&self, row_offset: isize, col_offset: isize) -> Option<Location> {
        let row = self.row.checked_add_signed(row_offset);
        let col = self.col.checked_add_signed(col_offset);

        if let (Some(row), Some(col)) = (row, col) {
            return Some(Location { row, col });
        }

        None
    }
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

fn target_corner_exists(tree_rows: &Vec<Vec<Location>>, target_corner: &Location) -> bool {
    if let Some(target_row) = tree_rows.get(target_corner.row) {
        target_row.contains(target_corner)
    } else {
        false
    }
}

fn part2(input: &str) -> u64 {
    let tree_rows = get_trees_in_rows(input);
    let mut squares = 0;

    for (row_idx, row) in tree_rows.iter().enumerate() {
        for top_left_tree in row.iter() {
            let top_right_trees: Vec<&Location> = tree_rows
                .iter()
                .enumerate()
                .skip(row_idx)
                .flat_map(|(_, rows)| {
                    rows.iter().filter(move |tree| {
                        tree.col > top_left_tree.col && tree.row >= top_left_tree.row
                    })
                })
                .collect();

            for top_right_tree in &top_right_trees {
                let col_diff = top_right_tree.col as isize - top_left_tree.col as isize;
                let row_diff = top_right_tree.row as isize - top_left_tree.row as isize;

                let target_corner_1 = top_right_tree.translate(col_diff, -row_diff);
                let target_corner_2 = top_left_tree.translate(col_diff, -row_diff);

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

    #[test]
    fn part1_example_01() {
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
    }

    #[test]
    fn part1_example_02() {
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
    }

    #[test]
    fn part1_example_03() {
        assert_eq!(part1(".....\n.....\n.##..\n.##..\n....."), 1);
    }

    #[test]
    fn part1_example_04() {
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
    }

    #[test]
    fn part1_example_05() {
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
    }

    #[test]
    fn part1_example_06() {
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
    }

    #[test]
    fn part1_example_07() {
        assert_eq!(
            part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
    }

    #[test]
    fn part1_example_08() {
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
    }

    #[test]
    fn part1_example_09() {
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
    }

    #[test]
    fn part1_example_10() {
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn part2_example_01() {
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#"), 1);
    }

    #[test]
    fn part2_example_02() {
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
    }

    #[test]
    fn part2_example_03() {
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
    }

    #[test]
    fn part2_example_04() {
        assert_eq!(
            part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
            1
        );
    }

    #[test]
    fn part2_example_05() {
        assert_eq!(
            part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
            6
        );
    }

    #[test]
    fn part2_example_06() {
        assert_eq!(
            part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            6
        );
    }

    #[test]
    fn part2_example_07() {
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
    }

    #[test]
    fn part2_example_08() {
        assert_eq!(
            part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
    }
}
