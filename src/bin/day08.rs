use std::error::Error;

use aoc2026::utils::{DaySolution, run_wrapper};

struct Day08;

impl DaySolution for Day08 {
    fn solve1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let (seed, pw_start, pw_len) = Self::parse_input(input)?;
        let pw_start = pw_start - 1;
        let mut res = seed.as_bytes().to_vec();
        let mut stage = 0;
        while res.len() < pw_start + pw_len {
            for i in (stage..=(2 * stage)).rev() {
                res.push(res[i]);
            }
            stage += 1;
        }
        let pw = String::from_utf8(
            res[pw_start..(pw_start + pw_len)]
                .iter()
                .map(|x| *x)
                .collect(),
        )?;
        Ok(pw)
    }

    fn solve2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.gen_solve(input, 100000000000000)
    }
}

impl Day08 {
    fn parse_input(input: &str) -> Result<(String, usize, usize), Box<dyn Error>> {
        let parts: Vec<_> = input.trim().split("\n").filter(|s| !s.is_empty()).collect();
        if parts.len() != 3 {
            return Err("Unexpected number of lines".into());
        }

        let seed;
        let pw_start;
        let pw_len;
        {
            // Find the seed
            let pattern = "Seed: ";
            let index = parts[0].find(pattern).unwrap();
            seed = parts[0][(index + pattern.len())..].to_string();
        }
        {
            let pattern = "Password start: ";
            let index = parts[1].find(pattern).unwrap();
            pw_start = parts[1][(index + pattern.len())..].parse()?;
        }
        {
            let pattern = "Password length: ";
            let index = parts[2].find(pattern).unwrap();
            pw_len = parts[2][(index + pattern.len())..].parse()?;
        }
        Ok((seed, pw_start, pw_len))
    }

    fn gen_solve(&self, input: &str, offset: usize) -> Result<String, Box<dyn std::error::Error>> {
        let (seed, pw_start, pw_len) = Self::parse_input(input)?;
        let pw_start = pw_start - 1 + offset;
        let seed_bytes = seed.as_bytes();
        let get_stage = |pos: usize| {
            let mut stage = 0;
            let mut total = seed_bytes.len();
            while pos >= total {
                stage += 1;
                total += stage;
            };
            (stage, total)
        };
        let get_char = |mut pos : usize| {
            while pos >= seed_bytes.len() {
                let (stage,  total) = get_stage(pos);
                pos = stage + total - pos - 2;
                // total - pos - 1: reversed index inside the stage
                // stage - 1: actual first stage index
            };
            seed_bytes[pos]
        };
        let pw = String::from_utf8(
            (pw_start..pw_start + pw_len).into_iter()
                    .map(|i| {
                        get_char(i)
                    })
                    .collect()
        )?;
        Ok(pw)
    }
}

fn main() {
    let sol = Day08;
    match run_wrapper(08, &sol) {
        Ok(_) => (),
        Err(e) => println!("Unexpected error occurred: {}", e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    static SOLVER: Day08 = Day08;

    static EXAMPLE1: &str = "Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn example1() {
        assert_matches!(SOLVER.solve1(EXAMPLE1), Ok(s) if s.eq("dceacbed"))
    }

    #[test]
    fn example1_generalized() {
        assert_matches!(SOLVER.gen_solve(EXAMPLE1, 0), Ok(s) if s.eq("dceacbed"))
    }

    #[test]
    fn example2() {
        assert_matches!(SOLVER.solve2(EXAMPLE1), Ok(s) if s.eq("edebcaac"))
    }
}
