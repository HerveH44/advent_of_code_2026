use std::collections::{HashMap, HashSet, VecDeque};

use advent_of_code_2026::read_input;

fn main() {
    let input = read_input(6);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> usize {
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();

    input.lines().for_each(|line| {
        let (id, rest) = line.split_once('-').unwrap();
        let id = id.parse().unwrap();
        for n in rest.split(',').map(|n| n.parse::<usize>().unwrap()) {
            graph.entry(id).or_default().insert(n);
            graph.entry(n).or_default().insert(id);
        }
    });

    println!("Graph: {graph:?}");

    let edges_bfs: Vec<_> = graph
        .iter()
        .filter(|val| val.1.len() == 2)
        .map(|(n, _)| bfs(&graph, *n))
        .collect();

    let center = graph
        .keys()
        .find(|key| {
            let distance = edges_bfs[0].get(key).unwrap();
            edges_bfs.iter().all(|bfs| bfs[key] == *distance)
        })
        .expect("No center found");

    *center
}

fn bfs(graph: &HashMap<usize, HashSet<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        for &next in &graph[&node] {
            if !dist.contains_key(&next) {
                dist.insert(next, dist[&node] + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

fn part2(_input: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    #[ignore]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
