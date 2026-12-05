use std::collections::HashSet;

use advent_of_code_2026::read_input;

fn main() {
    let input = read_input(4);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> usize {
    input.lines().map(calculate_min_instructions).sum()
}

fn calculate_min_instructions(input: &str) -> usize {
    let mut char_set: HashSet<char> = HashSet::new();

    for c in input.chars() {
        if c == '?' {
            continue;
        }
        char_set.insert(c);
    }

    // If less then 2 chars, only need 1 instruction
    if char_set.len() < 2 {
        return 1;
    }

    check_pattern(input, char_set.len())
}

fn check_pattern(pattern: &str, letters_count: usize) -> usize {
    for n in letters_count..pattern.len() {
        if calculate_min_value(pattern, n) {
            return n;
        }
    }

    pattern.len()
}

fn calculate_min_value(pattern: &str, n: usize) -> bool {
    // println!("Starting with n {n}");
    let mut mask: Vec<char> = vec!['?'; n];

    for (index, c) in pattern.chars().enumerate() {
        // println!("index {index}, c {c}, mask {mask:?}");
        if c == '?' {
            continue;
        }
        let mask_index = index % n;
        let letter_in_mask = mask.get(mask_index);
        match letter_in_mask {
            None => {
                // println!("didn't find letter in mask ...");
                mask[mask_index] = c;
            }
            Some('?') => {
                // println!("Found better letter for index {index} from ? to {c}");
                mask[mask_index] = c;
            }
            Some(letter) if letter != &c => {
                // println!("Found different letter from expected {letter}: {c}");
                return false;
            }
            Some(_letter) => (),
        }
    }

    true
}

fn part2(input: &str) -> usize {
    let lines: Vec<&str> = input.lines().collect();
    let big_line = lines.join("");
    calculate_min_instructions(&big_line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = "";

    #[rstest]
    #[case::test1("???", 1)]
    #[case::test2("??b?????", 1)]
    #[case::test3("rgbrgbrgbr", 3)]
    #[case::test4("?rv", 2)]
    #[case::test5("o??v???y", 5)]
    #[case::test6("??bg?v??", 4)]
    fn example_part1(#[case] input: &str, #[case] result: usize) {
        assert_eq!(calculate_min_instructions(input), result);
    }

    #[test]
    #[ignore]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
