use aoc2026::utils::{DaySolution, run_wrapper};

struct Day02;

impl Day02 {
    const SIZE: u32 = 6;

    fn waypoint_index(&self, c: char) -> Option<u32> {
        let n = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => return None,
        };
        Some(n)
    }

    fn unwrapped_solve_1(&self, input: &str) -> Result<u32, Box<dyn std::error::Error>> {
        let mut cur = self
            .waypoint_index('r')
            .ok_or("Char r has not matching index")?;
        let mut tot = 0;
        for c in input.trim().chars() {
            let i = self
                .waypoint_index(c)
                .ok_or(format!("Found char {c} with no matching index"))?;
            tot += if i <= cur {
                Self::SIZE + i - cur
            } else {
                i - cur
            };
            cur = i;
        }
        Ok(tot)
    }

    fn unwrapped_solve_2(&self, input: &str) -> Result<u32, Box<dyn std::error::Error>> {
        let mut cur = self
            .waypoint_index('r')
            .ok_or("Char r has not matching index")?;
        let mut occ_vec = [0 as u32; Self::SIZE as usize];
        for c in input.trim().chars() {
            let i = self
                .waypoint_index(c)
                .ok_or(format!("Found char {c} with no matching index"))?;
            occ_vec[i as usize] += 1;
        }
        let mut tot = occ_vec[cur as usize] * Self::SIZE;
        for i in (1..occ_vec.len()).rev() {
            if occ_vec[i] != 0 {
                tot += ((i as u32 + Self::SIZE) - cur) % Self::SIZE;
                tot += Self::SIZE * (occ_vec[i] - 1);
                cur = i as u32;
            }
        }

        Ok(tot)
    }
}

impl DaySolution for Day02 {
    fn solve1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_1(input).map(|x| x.to_string())
    }

    fn solve2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_2(input).map(|x| x.to_string())
    }
}

fn main() {
    let sol = Day02 {};
    match run_wrapper(02, &sol) {
        Ok(()) => (),
        Err(e) => println!("Encountered the following error {}", e.to_string()),
    };
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    const INPUT1: &str = "obbvb";
    const SOLVER: Day02 = Day02 {};

    #[test]
    fn official_example_1() {
        assert_matches!(SOLVER.unwrapped_solve_1(INPUT1), Ok(16));
    }

    #[test]
    fn example2_1() {
        let input = "rybryb";
        assert_matches!(SOLVER.unwrapped_solve_2(input), Ok(32));
    }

    #[test]
    fn example2_2() {
        let input = "vrvbvg";
        assert_matches!(SOLVER.unwrapped_solve_2(input), Ok(33));
    }

    #[test]
    fn example2_3() {
        let input = "groovyyoyo";
        assert_matches!(SOLVER.unwrapped_solve_2(input), Ok(55));
    }

    #[test]
    fn example2_4() {
        let input = "roygbvroygbvroygbv";
        assert_matches!(SOLVER.unwrapped_solve_2(input), Ok(103));
    }
}
