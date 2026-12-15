use aoc2026::utils::{DaySolution, run_wrapper};

struct Day04;

impl Day04 {
    fn parse_input_1(&self, input: &str) -> Vec<Vec<char>> {
        input
            .trim()
            .split("\n")
            .map(|x| x.trim())
            .map(|x| x.chars().collect())
            .collect()
    }

    fn unwrapped_solve_1(&self, input: &str) -> Result<usize, Box<dyn std::error::Error>> {
        let bar_code_vec = self.parse_input_1(input);
        let mut tot = 0;
        for bar_code in bar_code_vec {
            let m = bar_code.len();
            for num_instr in 1..=m {
                let mut prefix = bar_code[..num_instr].to_vec();
                let mut valid = true;
                for i in num_instr..bar_code.len() {
                    let p = &mut prefix[i % num_instr];
                    let c = bar_code[i]; 
                    if *p == '?' {
                        *p = c;
                    } else if c != '?' && *p != c {
                        valid = false;
                        break;
                    }
                }
                if valid {
                    tot += num_instr;
                    break;
                }
            }
        }
        Ok(tot)
    }

    fn parse_input_2(&self, input: &str) -> Vec<char> {
        input
            .trim()
            .replace("\n", "")
            .chars()
            .collect()
    }

    fn unwrapped_solve_2(&self, input: &str) -> Result<usize, Box<dyn std::error::Error>> {
        let bar_code = self.parse_input_2(input);
        let mut tot = 0;
        let m = bar_code.len();
        for num_instr in 1..=m {
            let mut prefix = bar_code[..num_instr].to_vec();
            let mut valid = true;
            for i in num_instr..bar_code.len() {
                let p = &mut prefix[i % num_instr];
                let c = bar_code[i]; 
                if *p == '?' {
                    *p = c;
                } else if c != '?' && *p != c {
                    valid = false;
                    break;
                }
            }
            if valid {
                tot += num_instr;
                break;
            }
        }
        Ok(tot)
    }
}

impl DaySolution for Day04 {
    fn solve1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_1(input).map(|x| x.to_string())
    }

    fn solve2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_2(input).map(|x| x.to_string())
    }
}

fn main() {
    let sol = Day04 {};
    match run_wrapper(04, &sol) {
        Ok(()) => (),
        Err(e) => println!("Encountered the following error {}", e.to_string()),
    };
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    static SOLVER: Day04 = Day04;

    #[test]
    fn example_1() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(16))
    }

    #[test]
    fn no_constraints() {
        let input = "???????????????????????";
        assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(1));
        let input = "?";
        assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(1));
    }

    #[test]
    fn repeat_with_constraints() {
        let input = "r???gbrvv";
        assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(6));
    }

    #[test]
    fn repeat_with_good_constraints() {
        let input = "r???gbrgb";
        assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(3));
    }

    #[test]
    fn repeat_with_good_constraints_2() {
        let input = "rg?rg?r";
        assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(3));
    }

    #[test]
    fn example2() {
        let input = "rro??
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
?r??v?r
";

        assert_matches!(SOLVER.unwrapped_solve_2(input), Ok(16));
    }
} 
