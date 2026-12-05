use std::collections::HashSet;

const REAL_INPUT: &str = "[0->2] [bksp] [4] [oct] [1->9] [/2] [*8] [*5] [9]";
fn parse(input: &str) -> Vec<Box<dyn Fn(u64) -> u64>> {
    input
        .split(" ")
        .map(|b| -> Box<dyn Fn(u64) -> u64> {
            let button = b
                .strip_prefix("[")
                .and_then(|b| b.strip_suffix("]"))
                .expect("each button to have []");
            if let Ok(n) = button.parse::<u64>() {
                return Box::new(move |x| x * 10 + n);
            } else if button.starts_with("*")
                && let Some(n) = button.strip_prefix("*").and_then(|b| b.parse::<u64>().ok())
            {
                return Box::new(move |x| x * n);
            } else if button.starts_with("/")
                && let Some(n) = button.strip_prefix("/").and_then(|b| b.parse::<u64>().ok())
            {
                return Box::new(move |x| x / n);
            } else if button.contains("->") {
                let mut ns = button.split("->").map(String::from);
                let (from, to) = (ns.next().expect("from"), ns.next().expect("to"));
                return Box::new(move |x| {
                    x.to_string().replace(&from, &to).parse::<u64>().unwrap()
                });
            } else if button == "bksp" {
                return Box::new(|x| x / 10);
            } else if button == "oct" {
                return Box::new(|x| format!("{:o}", x).parse().unwrap());
            }

            Box::new(|x| x * 10)
        })
        .collect()
}

fn part1(input: &str) -> u64 {
    let buttons = parse(input);
    let mut seen = HashSet::new();
    seen.insert(0);
    for _ in 0..3 {
        let new_values: HashSet<_> = buttons
            .iter()
            .flat_map(|b| seen.iter().map(|&v| b(v)))
            .collect();
        seen.extend(&new_values);
    }
    seen.iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons = parse(input);
    let mut seen = HashSet::new();
    seen.insert(0);
    loop {
        let new_values: HashSet<_> = buttons
            .iter()
            .flat_map(|b| {
                seen.iter().map(|&v| {
                    let new = b(v);
                    if new > 9999 { v } else { new }
                })
            })
            .collect();

        if new_values.difference(&seen).next().is_none() {
            break;
        }
        seen.extend(&new_values);
    }
    seen.iter().sum()
}

fn main() {
    println!("{}", part1(REAL_INPUT));
    println!("{}", part2(REAL_INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        assert_eq!(4268, part1(EXAMPLE_INPUT));
    }
    #[test]
    fn test_part2() {
        assert_eq!(35332647, part2(EXAMPLE_INPUT));
    }
}
