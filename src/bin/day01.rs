use std::collections::HashMap;

use advent_of_code_2026::read_input;

fn part1(input: &str) -> usize {
    let numbers: Vec<usize> = input.lines().filter_map(|s| s.parse().ok()).collect();
    get_max_three_occurrences_multiplied(&numbers)
}

fn part2(input: &str) -> usize {
    let numbers: Vec<usize> = input.lines().filter_map(|s| s.parse().ok()).collect();
    get_min_three_occurrences_multiplied(&numbers)
}

fn main() {
    let input = read_input(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn get_max_three_occurrences_multiplied(numbers: &[usize]) -> usize {
    let mut zemap: HashMap<usize, u32> = HashMap::new();

    numbers.iter().for_each(|num| {
        if let Some(val) = zemap.get(num) {
            zemap.insert(*num, val + 1);
        } else {
            zemap.insert(*num, 1);
        }
    });

    let mut key_values: Vec<(&usize, &u32)> = zemap.iter().collect();
    key_values.sort_by(|a, b| b.1.cmp(a.1));

    key_values.iter().take(3).map(|kv| kv.0).product::<usize>()
}

fn get_min_three_occurrences_multiplied(numbers: &[usize]) -> usize {
    let mut zemap: HashMap<usize, u32> = HashMap::new();

    numbers.iter().for_each(|num| {
        if let Some(val) = zemap.get(num) {
            zemap.insert(*num, val + 1);
        } else {
            zemap.insert(*num, 1);
        }
    });

    let mut key_values: Vec<(&usize, &u32)> = zemap.iter().collect();
    key_values.sort_by(|a, b| a.1.cmp(b.1));

    print!("key values in min {key_values:?}");
    key_values.iter().take(3).map(|kv| kv.0).product::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
