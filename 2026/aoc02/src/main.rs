use std::{collections::HashMap, fs::read_to_string};
fn idx_of(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid color"),
    }
}

fn part1(input: &str) -> u64 {
    let mut prev = 0;
    let mut dist: u64 = 0;
    for color in input.chars().map(idx_of) {
        if color == prev {
            dist += 6;
        } else {
            dist += (color - prev).rem_euclid(6) as u64;
        }
        prev = color;
    }
    dist
}

fn part2(input: &str) -> u32 {
    let counts: HashMap<u32, u32> =
        input
            .chars()
            .map(idx_of)
            .fold(HashMap::new(), |mut counter, color| {
                *counter.entry(color as u32).or_default() += 1;
                counter
            });
    // im too lazy to worry about the case where there are no reds lol
    let reds = counts.get(&0).expect("at least one red");
    let mut total = reds * 6;
    let mut next_dist = 5;
    for i in (1..=5).rev() {
        if let Some(colors) = counts.get(&i) {
            total += next_dist + ((colors - 1) * 6);
            next_dist = 5;
        } else {
            next_dist -= 1;
        };
    }
    total
}

fn main() {
    let input = read_to_string("input.txt").expect("the input to exist");
    println!("{}", part1(input.trim()));
    println!("{}", part2(input.trim()));
}
