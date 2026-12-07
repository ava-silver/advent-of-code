use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    iter::successors,
};
type Graph = HashMap<u16, HashSet<u16>>;

fn parse(input: &str) -> Graph {
    let mut lights: Graph = HashMap::new();
    for line in input.lines() {
        let mut parts = line.split(['-', ',']).filter_map(|n| n.parse::<u16>().ok());
        let from = parts.next().expect("from");
        for to in parts {
            lights.entry(from).or_default().insert(to);
            lights.entry(to).or_default().insert(from);
        }
    }
    lights
}

fn unique_shortest_path(g: &Graph, from: u16, to: u16) -> Vec<u16> {
    let mut parents = HashMap::from([(from, from)]);
    let mut dist = HashMap::from([(from, 0u32)]);
    let mut ways = HashMap::from([(from, 1u32)]);
    let mut queue = VecDeque::from([from]);
    while let Some(node) = queue.pop_front() {
        if node == to {
            break;
        }
        for &neighbor in &g[&node] {
            match dist.get(&neighbor) {
                None => {
                    dist.insert(neighbor, dist[&node] + 1);
                    parents.insert(neighbor, node);
                    ways.insert(neighbor, ways[&node]);
                    queue.push_back(neighbor);
                }
                Some(&d) if d == dist[&node] + 1 => {
                    let w = ways[&node];
                    ways.entry(neighbor)
                        .and_modify(|n| *n = n.saturating_add(w));
                }
                Some(_) => {}
            }
        }
    }
    if ways.get(&to) != Some(&1) {
        return vec![];
    }
    let mut path: Vec<_> = successors(Some(to), |n| Some(parents[n]).filter(|p| p != n)).collect();
    path.reverse();
    path
}

fn straight_midpoints(g: &Graph, points: &Vec<u16>) -> Vec<u16> {
    let length = g.len().isqrt();
    points
        .iter()
        .array_combinations::<2>()
        .filter_map(|[&from, &to]| {
            let path = unique_shortest_path(g, from, to);
            if path.len() == length {
                Some(path[path.len() / 2])
            } else {
                None
            }
        })
        .collect()
}

fn part1(input: &str) -> u16 {
    let lights = parse(input);
    let corners: Vec<_> = lights
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(4, corners.len());
    let midpoints = straight_midpoints(&lights, &corners);
    let centers = straight_midpoints(&lights, &midpoints);

    centers[0]
}

fn main() {
    let input = include_str!("./input.txt");
    println!("{}", part1(input));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(6, part1(input))
    }
}
