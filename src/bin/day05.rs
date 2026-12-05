use std::collections::HashSet;

use advent_of_code_2026::read_input;
use regex::Regex;

fn main() {
    let input = read_input(5);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> usize {
    let buttons = Button::parse(input);
    let mut numbers: HashSet<_> = HashSet::new();
    numbers.insert(0);

    let mut numbers_to_test: HashSet<_> = numbers.iter().copied().collect();

    for _ in 0..=2 {
        if numbers_to_test.is_empty() {
            break;
        }
        let new_numbers = calculate_new_numbers(&buttons, &numbers_to_test);
        numbers_to_test = new_numbers.difference(&numbers).copied().collect();
        numbers = numbers.union(&new_numbers).copied().collect();
    }

    numbers.iter().sum()
}

#[derive(PartialEq, Debug)]
enum Button {
    Digit(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Remove,
}

impl Button {
    fn apply_on(&self, number: usize) -> usize {
        match self {
            Button::Digit(digit) => format!("{number}{digit}").parse().unwrap_or_default(),
            Button::Multiply(digit) => number * digit,
            Button::Divide(digit) => number.div_euclid(*digit),
            Button::Replace(a, b) => format!("{number}")
                .replace(&format!("{a}"), &format!("{b}"))
                .parse()
                .unwrap_or_default(),
            Button::Oct => format!("{number:o}").parse().unwrap_or_default(),
            Button::Remove => {
                let num_str = format!("{number}");
                let mut num_chars = num_str.chars();
                num_chars.next_back();
                num_chars.as_str().parse().unwrap_or_default()
            }
        }
    }

    fn parse(input: &str) -> Vec<Self> {
        let splitted_input = input.split(' ');

        let reg = Regex::new(r#"\[([\d]*|\*[\d]|/[\d]|\d->\d|oct|bksp)\]"#).unwrap();

        splitted_input
            .filter_map(|val| {
                let matcher = reg.find(val)?;
                let mut thing_found = matcher.as_str().chars();
                thing_found.next(); // remove [
                thing_found.next_back(); // remove ]
                let button = match thing_found.as_str() {
                    "oct" => Self::Oct,
                    "bksp" => Self::Remove,
                    num if num.starts_with("*") => {
                        let mut chars_num = num.chars();
                        chars_num.next();
                        Self::Multiply(chars_num.as_str().parse().unwrap_or_default())
                    }
                    num if num.starts_with("/") => {
                        let mut chars_num = num.chars();
                        chars_num.next();
                        Self::Divide(chars_num.as_str().parse().unwrap_or_default())
                    }
                    num if num.parse::<usize>().is_ok() => Self::Digit(num.parse().unwrap()),
                    num if num.contains("->") => {
                        let mut chars_num = num.chars();
                        let first_num = chars_num.next().unwrap();
                        let last_num = chars_num.next_back().unwrap();
                        Self::Replace(
                            format!("{first_num}").parse().unwrap(),
                            format!("{last_num}").parse().unwrap(),
                        )
                    }
                    num => {
                        panic!("Unexpected thing! {num}");
                    }
                };
                Some(button)
            })
            .collect()
    }
}

fn part2(input: &str) -> usize {
    let buttons = Button::parse(input);
    let mut numbers: HashSet<_> = HashSet::new();
    numbers.insert(0);

    let mut numbers_to_test: HashSet<_> = numbers.iter().copied().collect();

    loop {
        if numbers_to_test.is_empty() {
            break;
        }
        let new_numbers = calculate_new_numbers(&buttons, &numbers_to_test);
        numbers_to_test = new_numbers.difference(&numbers).copied().collect();
        numbers = numbers.union(&new_numbers).copied().collect();
    }

    numbers.iter().sum()
}

fn calculate_new_numbers(buttons: &[Button], input_numbers: &HashSet<usize>) -> HashSet<usize> {
    let mut set: HashSet<_> = HashSet::new();
    buttons.iter().for_each(|button| {
        input_numbers.iter().for_each(|num| {
            let new_number = button.apply_on(*num);
            if new_number > 0 && new_number <= 9999 {
                set.insert(new_number);
            }
        });
    });

    set
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn test_parse_input() {
        let buttons = Button::parse(EXAMPLE);
        assert_eq!(buttons.len(), 6);
        assert!(buttons.contains(&Button::Oct));
        assert!(buttons.contains(&Button::Remove));
        assert!(buttons.contains(&Button::Replace(1, 9)));
        assert!(buttons.contains(&Button::Divide(2)));
        assert!(buttons.contains(&Button::Digit(9)));
        assert!(buttons.contains(&Button::Multiply(9)));
    }

    #[test]
    fn test_button_digit() {
        let button = Button::Digit(9);
        assert_eq!(button.apply_on(0), 9);
        assert_eq!(button.apply_on(1), 19);
        assert_eq!(button.apply_on(10), 109);
    }

    #[test]
    fn test_button_multiply() {
        let button = Button::Multiply(9);
        assert_eq!(button.apply_on(0), 0);
        assert_eq!(button.apply_on(1), 9);
        assert_eq!(button.apply_on(100), 900);
    }

    #[test]
    fn test_button_divide() {
        let button = Button::Divide(9);
        assert_eq!(button.apply_on(0), 0);
        assert_eq!(button.apply_on(1), 0);
        assert_eq!(button.apply_on(9), 1);
        assert_eq!(button.apply_on(100), 11);
    }

    #[test]
    fn test_button_replace() {
        let button = Button::Replace(1, 9);
        assert_eq!(button.apply_on(0), 0);
        assert_eq!(button.apply_on(1), 9);
        assert_eq!(button.apply_on(9), 9);
        assert_eq!(button.apply_on(101), 909);
    }

    #[test]
    fn test_button_oct() {
        let button = Button::Oct;
        assert_eq!(button.apply_on(0), 0);
        assert_eq!(button.apply_on(1), 1);
        assert_eq!(button.apply_on(9), 11);
        assert_eq!(button.apply_on(123), 173);
    }

    #[test]
    fn test_button_remove() {
        let button = Button::Remove;
        assert_eq!(button.apply_on(0), 0);
        assert_eq!(button.apply_on(1), 0);
        assert_eq!(button.apply_on(9), 0);
        assert_eq!(button.apply_on(12), 1);
        assert_eq!(button.apply_on(123), 12);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
