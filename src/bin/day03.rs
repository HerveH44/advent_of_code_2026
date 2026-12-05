use std::collections::HashSet;

use advent_of_code_2026::read_input;

fn part1(input: &str) -> usize {
    let mut count = 0;

    let tree_map =
        HashSet::<(usize, usize)>::from_iter(input.lines().enumerate().flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| c == &'#')
                .map(move |(x, _)| (x, y))
        }));

    tree_map.iter().for_each(|(x, y)| {
        let next_trees_index_in_line = tree_map
            .iter()
            .filter(|(_, y2)| y2 == y)
            .filter(|(x2, _)| x2 > &x)
            .map(|(x2, _)| x2)
            .collect::<Vec<_>>();

        for next_tree_index_in_line in next_trees_index_in_line {
            let distance_between_trees = next_tree_index_in_line - x;
            // Find if there's 2 other trees matching that distance
            if tree_map.contains(&(*x, y + distance_between_trees))
            && tree_map.contains(&(*x + distance_between_trees, y + distance_between_trees))
            {
                println!(
                    "Found square: ({x}, {y}), ({next_tree_index_in_line}, {y}), ({x}, {}), ({}, {})",
                    y + distance_between_trees,
                    x + distance_between_trees,
                    y + distance_between_trees
                );
                count +=1;

            }
        }
    });

    count
}

fn part2(input: &str) -> usize {
    todo!("{}", input.len())
}

fn main() {
    let input = read_input(3);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::one_square_corners("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case::one_square_offset(".#..#\n.....\n.....\n.#..#\n.....", 1)]
    #[case::one_square_adjacent(".....\n.....\n.##..\n.##..\n.....", 1)]
    #[case::one_square_among_noise("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
    #[case::two_squares_adjacent("#..#\n.##.\n.##.\n#..#", 2)]
    #[case::two_squares_shared_corner("#...#\n.....\n..#.#\n.....\n#.#.#", 2)]
    #[case::two_squares_disjoint(
        "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
        2
    )]
    #[case::two_squares_overlapping(".##..\n.##.#\n.....\n#.##.\n..##.", 2)]
    #[case::five_squares("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
    #[case::thirty_squares("#####\n#####\n#####\n#####\n#####", 30)]
    #[case::no_trees(".....\n.....", 0)]
    #[case::three_corners_only("#.#\n...\n#..", 0)]
    #[case::tilted_square_not_counted(".#...\n#.#..\n.#...\n.....", 0)]
    fn part1_examples(#[case] map: &str, #[case] expected: usize) {
        assert_eq!(part1(map), expected);
    }

    #[test]
    fn part1_ignores_trailing_newline() {
        assert_eq!(part1("##\n##\n"), 1);
    }
}
