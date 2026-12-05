use std::fs::read_to_string;

fn min_instructions(barcode: &str) -> usize {
    let barcode: Vec<_> = barcode.chars().collect();
    for cycle_length in 1..barcode.len() {
        if (0..cycle_length).all(|i| {
            let mut color = '?';
            for &c in barcode.iter().skip(i).step_by(cycle_length) {
                if color != '?' && c != '?' && c != color {
                    return false;
                }
                if c != '?' {
                    color = c;
                }
            }
            true
        }) {
            return cycle_length;
        }
    }
    return barcode.len();
}

fn part1(input: &str) -> usize {
    input.lines().map(min_instructions).sum()
}

fn part2(input: &str) -> usize {
    min_instructions(&input.replace("\n", ""))
}

fn main() {
    let input = read_to_string("input.txt").expect("input to exist");
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(3, part1("rgbrgbrgbr"));
        assert_eq!(2, part1("?rv"));
        assert_eq!(4, part1("??bg?v??"));
        assert_eq!(5, part1("o??v???y"));
        assert_eq!(1, part1("????"));
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            16,
            part2(
                "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
            )
        );
    }
}
