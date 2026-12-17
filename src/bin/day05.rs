use std::collections::HashSet;

use aoc2026::utils::{DaySolution, run_wrapper};
use itertools::iproduct;

struct Day05;

#[derive(Debug, Clone, Copy)]
enum OpId {
    Append { n: u64 },
    Mul { n: u64 },
    Div { n: u64 },
    Map { from: u64, to: u64 },
    Oct,
    Bksp,
}

impl Day05 {
    fn parse_input(&self, input: &str) -> Vec<OpId> {
        input
            .trim()
            .split(" ")
            .map(|x| &x[1..x.len() - 1])
            .map(|x| {
                if x.contains("*") {
                    OpId::Mul {
                        n: x[1..].parse().unwrap(),
                    }
                } else if x.contains("/") {
                    OpId::Div {
                        n: x[1..].parse().unwrap(),
                    }
                } else if x.contains("->") {
                    let parts: Vec<_> = x.split("->").map(|x| x.parse().unwrap()).collect();
                    OpId::Map {
                        from: parts[0],
                        to: parts[1],
                    }
                } else if x.eq("oct") {
                    OpId::Oct
                } else if x.eq("bksp") {
                    OpId::Bksp
                } else {
                    let v = x.parse();
                    match v {
                        Ok(v) => return OpId::Append { n: v },
                        Err(_) => panic!("UNKNOWN COMMAND"),
                    };
                }
            })
            .collect()
    }

    fn apply_action(&self, num: u64, op: &OpId) -> u64 {
        match op {
            OpId::Append { n } => (num.to_string() + &n.to_string()).parse().unwrap(),
            OpId::Mul { n } => num * n,
            OpId::Div { n } => num / n,
            OpId::Map { from, to } => num
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            OpId::Oct => format!("{:o}", num).parse().unwrap(),
            OpId::Bksp => num / 10,
        }
    }

    fn unwrapped_solve_1(&self, input: &str) -> Result<u64, Box<dyn std::error::Error>> {
        let actions = self.parse_input(input);
        let base = 0;
        let mut known: HashSet<u64> = HashSet::new();

        for (o1, o2, o3) in iproduct!(&actions, &actions, &actions) {
            known.insert(self.apply_action(self.apply_action(self.apply_action(base, o1), o2), o3));
        }

        Ok(known.iter().sum())
    }

    fn rec_solve_2(&self, actions: &Vec<OpId>, seen: &mut Vec<bool>, cur: u64, tot: &mut u64) {
        for op in actions {
            let n = self.apply_action(cur, op);
            if n < 10000 && !seen[n as usize] {
                *tot += n;
                seen[n as usize] = true;
                self.rec_solve_2(actions, seen, n, tot);
            }
        }
    }

    fn unwrapped_solve_2(&self, input: &str) -> Result<u64, Box<dyn std::error::Error>> {
        let actions = self.parse_input(input);
        let mut seen = vec![false; 10000];
        let mut tot = 0;
        seen[0] = true;
        self.rec_solve_2(&actions, &mut seen, 0, &mut tot);
        Ok(tot)
    }
}

impl DaySolution for Day05 {
    fn solve1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_1(input).map(|x| x.to_string())
    }

    fn solve2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_2(input).map(|x| x.to_string())
    }
}

fn main() {
    let sol = Day05 {};
    match run_wrapper(05, &sol) {
        Ok(()) => (),
        Err(e) => println!("Encountered the following error {}", e.to_string()),
    };
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    static SOLVER: Day05 = Day05;

    #[test]
    fn parse_test() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let res = SOLVER.parse_input(input);
        assert_eq!(6, res.len());
        println!("{:?}", res);
    }

    #[test]
    fn operation_examples() {
        assert_eq!(SOLVER.apply_action(3, &OpId::Append { n: 3 }), 33);
        assert_eq!(SOLVER.apply_action(123, &OpId::Oct), 173);
        assert_eq!(SOLVER.apply_action(123, &OpId::Bksp), 12);
        assert_eq!(SOLVER.apply_action(123, &OpId::Mul { n: 11 }), 1353);
        assert_eq!(SOLVER.apply_action(118, &OpId::Div { n: 7 }), 16);
        assert_eq!(SOLVER.apply_action(101, &OpId::Map { from: 1, to: 8 }), 808);
    }

    #[test]
    fn official_example_1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_matches!(SOLVER.solve1(input), Ok(x) if x.eq("4268"))
    }

    #[test]
    fn official_example_2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_matches!(SOLVER.solve2(input), Ok(x) if x.eq("35332647"))
    }
}
