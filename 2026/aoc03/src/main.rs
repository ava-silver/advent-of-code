use std::fs::read_to_string;

fn part1(input: &str) -> usize {
    let board: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();
    let (max_y, max_x) = (board.len(), board[0].len());
    let mut total = 0;
    for y in 0..max_y {
        for x in 0..max_x {
            if board[y][x] != '#' {
                continue;
            }
            for side_length in 1..(max_x - x).min(max_y - y) {
                if board[y + side_length][x + side_length] == '#'
                    && board[y + side_length][x] == '#'
                    && board[y][x + side_length] == '#'
                {
                    total += 1;
                }
            }
        }
    }
    total
}

fn part2(input: &str) -> usize {
    let board: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();
    let (max_y, max_x) = (board.len(), board[0].len());
    let mut total = 0;
    for y in 0..max_y {
        for x in 0..max_x {
            for side_length in 1..(max_x - x).min(max_y - y) {
                for shift in 0..side_length {
                    if board[y][x + shift] == '#'
                        && board[y + shift][x + side_length] == '#'
                        && board[y + side_length][x + side_length - shift] == '#'
                        && board[y + side_length - shift][x] == '#'
                    {
                        total += 1;
                    }
                }
            }
        }
    }
    total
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
        assert_eq!(
            30,
            part1(
                "#####
                 #####
                 #####
                 #####
                 #####"
            )
        );
        assert_eq!(
            5,
            part1(
                "#.#.#
                 .....
                 #.#.#
                 .....
                 #.#.#"
            )
        );
        for b in [
            "#...#
             .....
             .....
             .....
             #...#",
            ".#..#
             .....
             .....
             .#..#
             .....",
            ".....
             .....
             .##..
             .##..
             .....",
            "#.###
             .##.#
             ##.##
             .#.#.
             .##.#",
        ] {
            assert_eq!(1, part1(b));
        }

        for b in [
            "#..#
             .##.
             .##.
             #..#",
            "#...#
             .....
             ..#.#
             .....
             #.#.#",
            "#...#..
             .......
             ..#...#
             .......
             #...#..
             .......
             ..#...#",
            ".##..
             .##.#
             .....
             #.##.
             ..##.",
        ] {
            assert_eq!(2, part1(b))
        }
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            196,
            part2(
                "#######
                 #######
                 #######
                 #######
                 #######
                 #######
                 #######"
            )
        );
        assert_eq!(
            5,
            part2(
                "#.###
                 .##.#
                 ##.##
                 .#.#.
                 .##.#"
            )
        );
        for b in [
            "#...#
             .....
             .....
             .....
             #...#",
            ".#...
             ....#
             .....
             #....
             ...#.",
            "..#..
             .....
             #...#
             .....
             ..#..",
            "....#..
             .......
             #......
             .......
             ......#
             .......
             ..#....",
        ] {
            assert_eq!(1, part2(b));
        }

        for b in [
            "#..#..#
             .......
             .......
             #..#..#
             .......
             .......
             #..#..#",
            "..#....
             ....#..
             .#....#
             ...#...
             #....#.
             ..#....
             ....#..",
        ] {
            assert_eq!(6, part2(b))
        }
    }
}
