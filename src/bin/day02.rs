use std::collections::HashMap;

use advent_of_code_2026::read_input;

const WAYPOINTS_CYCLE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn part1(input: &str) -> usize {
    let mut infinite_loop_of_waypoints = WAYPOINTS_CYCLE.iter().cycle();

    infinite_loop_of_waypoints.next(); // skip r
    let mut distance = 0;
    let program_chars = input.chars();

    program_chars.for_each(|program_char| {
        if !WAYPOINTS_CYCLE.contains(&program_char) {
            return;
        }
        let mut step = 0;
        let mut next_waypoint = 'z';
        while next_waypoint != program_char {
            step += 1;
            next_waypoint = *infinite_loop_of_waypoints.next().unwrap();

            if next_waypoint == program_char {
                distance += step;
                return;
            }
        }
    });

    distance
}

fn part2(input: &str) -> usize {
    let mut waypoints_map = WaypointsMap::init(input);

    let mut distance = 0;
    let mut current_waypoint = 'r';

    // for each key available, calculate their distance
    let mut key_values = waypoints_map.get_key_values();

    while !key_values.is_empty() {
        let best_char_distance = key_values
            .iter()
            .fold(None, |best, candidate| {
                let char_distance = calculate_char_distance(candidate.0, current_waypoint);

                match best {
                    None => Some((candidate.0, char_distance)),
                    Some((_, best_char_distance)) if char_distance > best_char_distance => {
                        Some((candidate.0, char_distance))
                    }
                    Some(best) => Some(best),
                }
            })
            .unwrap();

        // find the longest distance, decrement the counter in the map, continue as long as there are
        // key_values in the map
        distance += best_char_distance.1;
        waypoints_map.decrement(best_char_distance.0);
        key_values = waypoints_map.get_key_values();
        current_waypoint = best_char_distance.0;
    }

    distance
}

fn calculate_char_distance(c: char, current_waypoint: char) -> usize {
    if !WAYPOINTS_CYCLE.contains(&current_waypoint) || !WAYPOINTS_CYCLE.contains(&c) {
        return 0;
    }

    let mut infinite_loop_of_waypoints = WAYPOINTS_CYCLE.iter().cycle();
    // init on correct char
    loop {
        let waypoint = infinite_loop_of_waypoints.next().unwrap();
        if waypoint == &current_waypoint {
            break;
        }
    }

    let mut step = 0;

    loop {
        step += 1;
        let next_waypoint = *infinite_loop_of_waypoints.next().unwrap();
        if next_waypoint == c {
            return step;
        }
    }
}

#[derive(Debug)]
struct WaypointsMap {
    zemap: HashMap<char, usize>,
}

impl WaypointsMap {
    fn init(program: &str) -> Self {
        let mut zemap: HashMap<char, usize> = HashMap::new();
        program.chars().for_each(|c| {
            if let Some(val) = zemap.get(&c) {
                zemap.insert(c, val + 1);
            } else {
                zemap.insert(c, 1);
            }
        });

        Self { zemap }
    }

    fn get_key_values(&self) -> Vec<(char, usize)> {
        self.zemap.clone().into_iter().collect()
    }

    fn decrement(&mut self, c: char) {
        let Some(val) = self.zemap.get(&c) else {
            return;
        };

        match val - 1 {
            v if v > 0 => self.zemap.insert(c, v),
            _ => self.zemap.remove(&c),
        };
    }
}
fn main() {
    let input = read_input(2);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("vvvvvv", 35)]
    #[case("vbgyor", 30)]
    #[case("roygbv", 11)]
    fn part_1_tests(#[case] program: &str, #[case] length: usize) {
        let distance = part1(program);
        assert_eq!(distance, length);
    }

    #[rstest]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn part_2_tests(#[case] inputs: &str, #[case] length: usize) {
        let distance = part2(inputs);
        assert_eq!(distance, length);
    }
}
