use aoc2026::utils::{DaySolution, run_wrapper};

struct Day03;

impl Day03 {
    fn parse_input(&self, input: &str) -> Vec<Vec<char>> {
        input
            .trim()
            .split("\n")
            .map(|x| x.trim())
            .map(|x| x.chars().collect())
            .collect()
    }

    fn unwrapped_solve_1(&self, input: &str) -> Result<u32, Box<dyn std::error::Error>> {
        let char_mat = self.parse_input(input);
        let n = char_mat.len();
        let m = char_mat[0].len();
        let mut tot = 0;
        for r in 0..n {
            for c in 0..m {
                if char_mat[r][c] == '#' {
                    let max = (n - r).min(m - c);
                    for d in 1..max {
                        tot += match (
                            char_mat[r + d][c],
                            char_mat[r][c + d],
                            char_mat[r + d][c + d],
                        ) {
                            ('#', '#', '#') => 1,
                            _ => 0,
                        }
                    }
                }
            }
        }
        Ok(tot)
    }

    fn unwrapped_solve_2(&self, input: &str) -> Result<u32, Box<dyn std::error::Error>> {
        let char_mat = self.parse_input(input);
        let n = char_mat.len();
        let m = char_mat[0].len();
        let mut tot = 0;
        for r in 0..n {
            for c in 0..m {
                if char_mat[r][c] == '#' {
                    for q in 0..=c {
                        let base_c = c - q;
                        let max_d = (n - r).min(m - base_c);
                        let min_d = q + 1;
                        for d in min_d..max_d {
                            tot += match (
                                char_mat[r + d - q][base_c],
                                char_mat[r + q][base_c + d],
                                char_mat[r + d][base_c + d - q],
                            ) {
                                ('#', '#', '#') => 1,
                                _ => 0,
                            }
                        }
                    }
                }
            }
        }
        Ok(tot)
    }
}

impl DaySolution for Day03 {
    fn solve1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_1(input).map(|x| x.to_string())
    }

    fn solve2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_2(input).map(|x| x.to_string())
    }
}

fn main() {
    let sol = Day03 {};
    match run_wrapper(03, &sol) {
        Ok(()) => (),
        Err(e) => println!("Encountered the following error {}", e.to_string()),
    };
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    static SOLVER: Day03 = Day03;

    #[test]
    fn one_square_examples_1() {
        let inputs = [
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
        ];
        for input in inputs {
            assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(1));
        }
    }

    #[test]
    fn two_square_examples_1() {
        let inputs = [
            "#..#
.##.
.##.
#..#
",
            "#...#
.....
..#.#
.....
#.#.#
",
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
            ".##..
.##.#
.....
#.##.
..##.
",
        ];
        for input in inputs {
            assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(2));
        }
    }

    #[test]
    fn five_squares_example_1() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#
";
        assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(5));
    }

    #[test]
    fn thirty_squares_example_1() {
        let input = "#####
#####
#####
#####
#####
";

        assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(30));
    }

    #[test]
    fn one_square_example_2() {
        let inputs = [
            "#...#
.....
.....
.....
#...#
",
            ".#...
....#
.....
#....
...#.
",
            "..#..
.....
#...#
.....
..#..
",
            "....#..
.......
#......
.......
......#
.......
..#....
",
        ];
        for input in inputs {
            assert_matches!(SOLVER.unwrapped_solve_2(input), Ok(1));
        }
    }

    #[test]
    fn six_square_example_2() {
        let inputs = [
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
        ];
        for input in inputs {
            assert_matches!(SOLVER.unwrapped_solve_2(input), Ok(6));
        }
    }

    #[test]
    fn five_square_example_2() {
        let inputs = ["#.###
.##.#
##.##
.#.#.
.##.#
"];
        for input in inputs {
            assert_matches!(SOLVER.unwrapped_solve_2(input), Ok(5));
        }
    }

    #[test]
    fn many_square_example_2() {
        let inputs = ["#######
#######
#######
#######
#######
#######
#######
"];
        for input in inputs {
            assert_matches!(SOLVER.unwrapped_solve_2(input), Ok(196));
        }
    }
}
