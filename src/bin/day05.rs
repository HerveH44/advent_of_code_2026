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
    let mut numbers: HashSet<usize> = HashSet::new();

    let starting_buttons: Vec<_> = buttons
        .iter()
        .filter(|button| button.does_something_on(0))
        .collect();

    starting_buttons.iter().for_each(|button| {
        let new_number = button.apply_on(0);
        numbers.insert(new_number);
    });

    // Second round
    let mut round_two_numbers: HashSet<usize> = HashSet::new();
    let second_round_buttons: Vec<_> = buttons
        .iter()
        .filter(|button| {
            numbers
                .iter()
                .find(|num| button.does_something_on(**num))
                .is_some()
        })
        .collect();
    second_round_buttons.iter().for_each(|button| {
        numbers.iter().for_each(|num| {
            let new_number = button.apply_on(*num);
            if new_number > 0 {
                round_two_numbers.insert(new_number);
            }
        });
    });

    let gathered_round_two_numbers: HashSet<_> =
        numbers.union(&round_two_numbers).copied().collect();
    let mut round_three_numbers: HashSet<usize> = HashSet::new();

    let third_round_buttons: Vec<_> = buttons
        .iter()
        .filter(|button| {
            gathered_round_two_numbers
                .iter()
                .find(|num| button.does_something_on(**num))
                .is_some()
        })
        .collect();
    third_round_buttons.iter().for_each(|button| {
        gathered_round_two_numbers.iter().for_each(|num| {
            let new_number = button.apply_on(*num);
            if new_number > 0 {
                round_three_numbers.insert(new_number);
            }
        });
    });

    gathered_round_two_numbers.union(&round_three_numbers).sum()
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

    fn does_something_on(&self, number: usize) -> bool {
        match self {
            Button::Digit(_) => true,
            Button::Multiply(_) if number > 0 => true,
            Button::Divide(n) if number > *n => true,
            Button::Replace(n, _) if format!("{number}").contains(&format!("{n}")) => true,
            Button::Oct if number > 8 => true,
            Button::Remove if number > 9 => true,
            _ => false,
        }
    }

    fn parse(input: &str) -> Vec<Self> {
        let mut list = vec![];
        let splitted_input = input.split(' ');

        let reg = Regex::new(r#"\[([\d]*|\*[\d]|/[\d]|\d->\d|oct|bksp)\]"#).unwrap();

        splitted_input.for_each(|val| {
            let Some(matcher) = reg.find(val) else {
                println!("couldn't match {val} to a possible button");
                return;
            };

            let mut thing_found = matcher.as_str().chars();
            thing_found.next();
            thing_found.next_back();
            let thing_found_as_str = thing_found.as_str();

            match thing_found_as_str {
                "oct" => list.push(Button::Oct),
                "bksp" => list.push(Button::Remove),
                num if num.starts_with("*") => {
                    let mut chars_num = num.chars();
                    chars_num.next();
                    let button = Button::Multiply(chars_num.as_str().parse().unwrap_or_default());
                    list.push(button);
                }
                num if num.starts_with("/") => {
                    let mut chars_num = num.chars();
                    chars_num.next();
                    let button = Button::Divide(chars_num.as_str().parse().unwrap_or_default());
                    list.push(button);
                }
                num if num.parse::<usize>().is_ok() => {
                    let button = Button::Digit(num.parse().unwrap());
                    list.push(button);
                }
                num if num.contains("->") => {
                    let mut chars_num = num.chars();
                    let first_num = chars_num.next().unwrap();
                    let last_num = chars_num.next_back().unwrap();
                    let button = Button::Replace(
                        format!("{first_num}").parse().unwrap(),
                        format!("{last_num}").parse().unwrap(),
                    );
                    list.push(button);
                }
                num => {
                    panic!("Unexpected thing! {num}");
                }
            }
        });

        list
    }
}

fn part2(input: &str) -> usize {
    let buttons = Button::parse(input);
    let mut numbers: HashSet<usize> = HashSet::new();
    numbers.insert(0);

    let mut numbers_to_test: HashSet<usize> = numbers.iter().copied().collect();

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
    let mut set: HashSet<usize> = HashSet::new();
    buttons
        .iter()
        .filter(|button| {
            input_numbers
                .iter()
                .find(|num| button.does_something_on(**num))
                .is_some()
        })
        .for_each(|button| {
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
