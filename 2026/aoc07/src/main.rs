use std::collections::HashMap;

type Point = (i64, i64);

fn parse_point(point: &str) -> Point {
    let location: Vec<i64> = point
        .split(",")
        .filter_map(|n| {
            n.strip_prefix("+")
                .or(Some(n))
                .and_then(|x| x.parse::<i64>().ok())
        })
        .collect();
    (location[0], location[1])
}

fn add(p1: Point, p2: Point) -> Point {
    (p1.0 + p2.0, p1.1 + p2.1)
}

fn midpoint(p1: Point, p2: Point) -> Point {
    let (x, y) = add(p1, p2);
    (x / 2, y / 2)
}

/// parses the input into known locations, delta locations, and in-betweens
fn parse(
    input: &str,
) -> (
    HashMap<&str, Point>,
    HashMap<&str, (&str, Point)>,
    HashMap<&str, (&str, &str)>,
) {
    let mut known_locations: HashMap<&str, Point> = HashMap::new();
    let mut delta_locations: HashMap<&str, (&str, Point)> = HashMap::new();
    let mut in_betweens: HashMap<&str, (&str, &str)> = HashMap::new();
    for line in input.lines() {
        if let Some((id, pos)) = line.split_once(" is at ") {
            known_locations.insert(id, parse_point(pos));
        } else if let Some((id, pos)) = line.split_once(" is between ")
            && let Some(p) = pos.split_once(" and ")
        {
            in_betweens.insert(id, p);
        } else if let Some((id, rest)) = line.split_once(" is ")
            && let Some((p, other)) = rest.split_once(" from ")
        {
            delta_locations.insert(id, (other, parse_point(p)));
        }
    }
    (known_locations, delta_locations, in_betweens)
}

fn solve(input: &str, dest: &str) -> Point {
    let (mut known_locations, mut delta_locations, mut in_betweens) = parse(input);
    while !known_locations.contains_key(dest) {
        let found_deltas: Vec<_> = delta_locations
            .iter()
            .filter_map(|(&id, &(from, delta))| {
                let loc = known_locations.get(from).cloned();
                loc.and_then(|from_pos| {
                    known_locations.insert(id, add(from_pos, delta));
                    Some(id)
                })
            })
            .collect();
        found_deltas.iter().for_each(|id| {
            delta_locations.remove(id);
        });
        let found_betweens: Vec<_> = in_betweens
            .iter()
            .filter_map(|(&id, &(from_id, to_id))| {
                let points = known_locations
                    .get(from_id)
                    .and_then(|&from| known_locations.get(to_id).and_then(|&to| Some((from, to))));
                points.and_then(|(p1, p2)| {
                    known_locations.insert(id, midpoint(p1, p2));
                    Some(id)
                })
            })
            .collect();
        found_betweens.iter().for_each(|id| {
            in_betweens.remove(id);
        });
    }
    known_locations.get(dest).unwrap().clone()
}

fn part1(input: &str) -> Point {
    solve(input, "SHOVEL")
}

fn part2(input: &str) -> Point {
    solve(input, "X")
}

fn main() {
    let input = include_str!("./input.txt");
    println!("{:?}", part1(input));
    println!("{:?}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!((10185, 13797), part1(input));
    }
}
