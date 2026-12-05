use std::collections::{BTreeSet, HashSet};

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
            .filter(|(x2, _)| x2 > x)
            .map(|(x2, _)| x2)
            .collect::<Vec<_>>();

        for next_tree_index_in_line in next_trees_index_in_line {
            let distance_between_trees = next_tree_index_in_line - x;
            // Find if there's 2 other trees matching that distance
            if tree_map.contains(&(*x, y + distance_between_trees))
                && tree_map.contains(&(*x + distance_between_trees, y + distance_between_trees))
            {
                count += 1;
            }
        }
    });

    count
}

fn part2(input: &str) -> usize {
    let mut count = 0;
    let mut found_squares: Vec<Square> = vec![];

    let tree_map =
        BTreeSet::<(usize, usize)>::from_iter(input.lines().enumerate().flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| c == &'#')
                .map(move |(x, _)| (x, y))
        }));

    for (index, (x, y)) in tree_map.iter().enumerate() {
        let next_trees = tree_map.iter().skip(index + 1).collect::<Vec<_>>();

        for next_tree in next_trees {
            let Some(distance_x) = next_tree.0.checked_sub(*x) else {
                continue;
            };
            let Some(distance_y) = next_tree.1.checked_sub(*y) else {
                continue;
            };

            // le y du point a gauche bouge en fonction du x du 2e point ->
            let Some(x_troisieme_point) = x.checked_sub(distance_y) else {
                continue;
            };
            let Some(y_troisieme_point) = y.checked_add(distance_x) else {
                continue;
            };

            // le y du 4e point bouge en fonction du x du 2e point ->
            let x_quatrieme_point = x_troisieme_point + distance_x;
            let y_quatrieme_point = y_troisieme_point + distance_y;

            let mut square: Vec<(usize, usize)> = vec![
                (*x, *y),
                *next_tree,
                (x_troisieme_point, y_troisieme_point),
                (x_quatrieme_point, y_quatrieme_point),
            ];

            square.sort();
            // Find if there's 2 other trees matching that distance
            if tree_map.contains(&(x_troisieme_point, y_troisieme_point))
                && tree_map.contains(&(x_quatrieme_point, y_quatrieme_point))
            {
                let square = Square::new(&square);
                if found_squares.contains(&square) {
                    continue;
                }

                count += 1;
                found_squares.push(square);
            }
        }
    }

    count
}

#[derive(PartialEq, Debug)]
struct Square {
    point_1: (usize, usize),
    point_2: (usize, usize),
    point_3: (usize, usize),
    point_4: (usize, usize),
}

impl Square {
    fn new(points: &[(usize, usize)]) -> Self {
        Self {
            point_1: points.first().map(|(x, y)| (*x, *y)).unwrap(),
            point_2: points.get(1).map(|(x, y)| (*x, *y)).unwrap(),
            point_3: points.get(2).map(|(x, y)| (*x, *y)).unwrap(),
            point_4: points.get(3).map(|(x, y)| (*x, *y)).unwrap(),
        }
    }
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

    #[rstest]
    #[case::test1("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case::test2(".#...\n....#\n.....\n#....\n...#.", 1)]
    #[case::test3("..#..\n.....\n#...#\n.....\n..#..", 1)]
    #[case::test4("....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n", 1)]
    #[case::test5(
        r#"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
        "#,
        6
    )]
    #[case::test6("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n", 6)]
    #[case::test7("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 5)]
    #[case::test7("#######\n#######\n#######\n#######\n#######\n#######\n#######\n", 196)]
    fn part2_examples(#[case] map: &str, #[case] expected: usize) {
        assert_eq!(part2(map), expected);
    }
}
