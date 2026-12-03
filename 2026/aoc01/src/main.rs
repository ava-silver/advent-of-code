use std::{collections::HashMap, fs::read_to_string};

fn solution(input: &str) -> u64 {
    let mut counts: HashMap<u64, u64> = input.lines().filter_map(|x| x.parse::<u64>().ok()).fold(
        HashMap::new(),
        |mut counter, id| {
            *counter.entry(id).or_default() += 1;
            counter
        },
    );
    let mut total = 1;
    for _ in 0..3 {
        let (&id, _) = counts
            .iter()
            // .max_by_key(|e| e.1)
            .min_by_key(|e| e.1)
            .expect("there to be a max value");
        total *= id;
        counts.remove(&id);
    }
    total
}

fn main() {
    let input = read_to_string("input.txt").expect("the input to exist");

    println!("{}", solution(&input));
}
