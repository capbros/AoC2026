use aoc2026::utils::{DaySolution, run_wrapper};

struct Day01;

impl Day01 {
    fn parse_input(&self, s: &str) -> Vec<u32> {
        s.split("\n").flat_map(|s| s.parse()).collect()
    }

    fn get_occ_matrix(&self, nums: Vec<u32>) -> [u32; 1000] {
        let mut occ_mat = [0 as u32; 1000];
        nums.iter().for_each(|n| {
            occ_mat[*n as usize] += 1;
        });
        occ_mat
    }
}

impl DaySolution for Day01 {
    fn solve1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let occ_mat = self.get_occ_matrix(self.parse_input(input));
        let mut indexes: Vec<usize> = (0..1000).collect();
        indexes.select_nth_unstable_by(2, |a, b| occ_mat[*b].cmp(&occ_mat[*a]));
        Ok((indexes[0] * indexes[1] * indexes[2]).to_string())
    }

    fn solve2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let occ_mat = self.get_occ_matrix(self.parse_input(input));
        let mut indexes: Vec<usize> = (0..1000).filter(|i| occ_mat[*i] > 0).collect();
        indexes.select_nth_unstable_by(2, |a, b| occ_mat[*a].cmp(&occ_mat[*b]));
        Ok((indexes[0] * indexes[1] * indexes[2]).to_string())
    }
}

fn main() {
    let sol = Day01 {};
    match run_wrapper(01, &sol) {
        Ok(_) => (),
        Err(e) => println!("An error occurred: {}", e.to_string()),
    };
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

use super::*;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    static SOLVER: Day01 = Day01 {};

    #[test]
    fn official_example_1() {
        assert_matches!(SOLVER.solve1(INPUT), Ok(x) if x.eq("186276"));
        assert_matches!(SOLVER.solve2(INPUT), Ok(x) if x.eq("193050"));
    }
}
