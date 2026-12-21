use std::{
    collections::{HashMap, VecDeque},
    error::Error,
};

use aoc2026::utils::{DaySolution, gcd_std, run_wrapper};

struct Day07;

#[derive(Debug)]
enum InstructionEnum {
    At { c: Coord },
    From { dc: Coord, id: String },
    Between { id1: String, id2: String },
}

#[derive(Debug)]
struct Instruction {
    id: String,
    instr: InstructionEnum,
}

#[derive(Clone, Copy, Debug)]
struct Coord {
    x: i128,
    y: i128,
}

impl Coord {
    fn add(&self, other: &Coord) -> Coord {
        Coord {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn sub(&self, other: &Coord) -> Coord {
        Coord {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    fn between(&self, other: &Coord) -> Coord {
        Coord {
            x: (self.x + other.x) / 2,
            y: (self.y + other.y) / 2,
        }
    }
}
struct Descriptor {
    c: Option<Coord>,
    instructions: Vec<usize>,
}

fn resolve_instruction(
    instr: &Instruction,
    get_pos: impl Fn(&str) -> Option<Coord>,
) -> Option<(&String, Coord)> {
    match &instr.instr {
        InstructionEnum::From { dc, id } => match (get_pos(&instr.id), get_pos(id)) {
            (Some(c), None) => Some((id, c.sub(dc))),
            (None, Some(c)) => Some((&instr.id, c.add(dc))),
            _ => None,
        },
        InstructionEnum::Between { id1, id2 } => {
            match (get_pos(&instr.id), get_pos(id1), get_pos(id2)) {
                (None, Some(c1), Some(c2)) => Some((&instr.id, c1.between(&c2))),
                (Some(c), None, Some(rc)) => Some((id1, c.add(&c.sub(&rc)))),
                (Some(c), Some(rc), None) => Some((id2, c.add(&c.sub(&rc)))),
                _ => None,
            }
        }
        _ => None,
    }
}

fn collect_involved_ids(instr: &Instruction) -> Vec<&String> {
    let mut res = vec![&instr.id];
    match &instr.instr {
        InstructionEnum::From { dc: _, id } => {
            res.push(id);
        }
        InstructionEnum::Between { id1, id2 } => {
            res.push(id1);
            res.push(id2);
        }
        _ => (),
    }
    res
}

#[derive(Debug, Clone, Copy)]
struct Term {
    x: usize,
    c: i128,
}

#[derive(Debug, Clone)]
struct Linear {
    terms: Vec<Term>,
    b: i128,
    d: i128,
}

impl Linear {
    fn from(n: i128) -> Self {
        Self {
            terms: Vec::new(),
            b: n,
            d: 1,
        }
    }

    fn from_var(var: usize) -> Self {
        Self {
            terms: vec![Term { x: var, c: 1 }],
            b: 0,
            d: 1,
        }
    }

    fn normalize(&mut self) -> &Self {
        let mut i = 0;
        // Remove redundant terms
        while i < self.terms.len() {
            if self.terms[i].c == 0 {
                self.terms.swap_remove(i);
            } else {
                i += 1;
            }
        }
        let div = self
            .terms
            .iter()
            .fold(None, |acc, t| acc.map(|x| gcd_std(t.c, x)).or(Some(t.c)));
        let div = div.map(|x| gcd_std(x, self.b)).map(|x| gcd_std(x, self.d));
        if let Some(div) = div
            && div > 0
        {
            self.d /= div;
            debug_assert!(self.d != 0);
            self.b /= div;
            for x in &mut self.terms {
                x.c /= div;
            }
        }
        debug_assert!(!self.terms.iter().any(|t| t.c == 0));
        self
    }

    fn add(&self, other: &Self) -> Self {
        let d = (self.d * other.d) / gcd_std(self.d, other.d);
        let scale_self = d / self.d;
        let scale_other = d / other.d;
        let mut terms: Vec<Term> = self
            .terms
            .iter()
            .map(|x| {
                let mut res = x.clone();
                res.c *= scale_self;
                res
            })
            .collect();
        let b = self.b * scale_self + other.b * scale_other;
        for t in &other.terms {
            let scaled = t.c * scale_other;
            let target = &mut terms;
            if let Some(old_pos) = target.iter().position(|s| s.x == t.x) {
                target[old_pos].c += scaled;
            } else {
                target.push(Term { x: t.x, c: scaled });
            }
        }
        let mut res = Linear { terms, b, d };
        res.normalize();
        res
    }

    fn rev(&self) -> Self {
        Self {
            terms: self
                .terms
                .iter()
                .map(|x| {
                    let mut n = x.clone();
                    n.c *= -1;
                    n
                })
                .collect(),
            b: -self.b,
            d: self.d,
        }
    }

    fn sub(&self, other: &Self) -> Self {
        self.add(&other.rev())
    }

    fn scale(&self, mut scale: i128) -> Self {
        // debug_assert!(scale != 0);
        let mut res = self.clone();
        if scale < 0 {
            scale *= -1;
            res = res.rev();
        }
        res.terms.iter_mut().for_each(|x| {
            x.c *= scale;
        });
        res.b *= scale;
        res.normalize();
        res
    }

    fn div(&self, mut scale: i128) -> Self {
        let mut res = self.clone();
        if scale < 0 {
            scale *= -1;
            res = res.rev();
        }
        debug_assert!(scale != 0);
        res.d *= scale;
        res.normalize();
        res
    }

    fn solve(&self) -> Option<(usize, i128)> {
        if self.terms.len() == 1 {
            let t = self.terms.last().unwrap();
            if t.c != 0 && self.b % t.c == 0 {
                return Some((t.x, -self.b / t.c));
            }
        }
        None
    }

    fn from_instruction(instr: &Instruction, id_map: impl Fn(&str) -> usize) -> (Linear, Linear) {
        match &instr.instr {
            InstructionEnum::At { c } => {
                let template = |x| Linear::from_var(id_map(&instr.id)).sub(&Linear::from(x));
                (template(c.x), template(c.y))
            }
            InstructionEnum::From { dc, id } => {
                let template = |v| {
                    Linear::from_var(id_map(&instr.id))
                        .sub(&Linear::from_var(id_map(id)))
                        .sub(&Linear::from(v))
                };
                (template(dc.x), template(dc.y))
            }
            InstructionEnum::Between { id1, id2 } => {
                let template = |v| {
                    Linear::from_var(id_map(&instr.id))
                        .scale(2)
                        .sub(&Linear::from_var(id_map(id1)))
                        .sub(&Linear::from_var(id_map(id2)))
                        .sub(&Linear::from(v))
                };
                (template(0), template(0))
            }
        }
    }

    fn get_var_sub(&self) -> Option<(usize, Linear)> {
        let mut res = self.clone();
        if !res.terms.is_empty() {
            let t = res.terms.pop().unwrap();
            res.d = 1;
            if t.c > 0 {
                res = res.rev();
            }
            res = res.div(t.c.abs());
            return Some((t.x, res));
        }
        None
    }

    fn sub_var(&self, var: usize, expr: &Linear) -> Linear {
        let mut res = self.clone();
        if let Some(p) = res.terms.iter().position(|t| t.x == var) {
            let removed = res.terms.swap_remove(p);
            res.add(&expr.scale(removed.c).div(res.d))
        } else {
            res
        }
    }

    fn solve_system(eqs: &mut Vec<Linear>) {
        for i in 0..eqs.len() {
            if let Some((var, expr)) = eqs[i].get_var_sub() {
                for j in 0..eqs.len() {
                    if j != i {
                        eqs[j] = eqs[j].sub_var(var, &expr);
                    }
                }
            }
        }
    }
}

impl DaySolution for Day07 {
    fn solve1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_1(input)
            .map(|x| format!("{},{}", x.x, x.y))
    }

    fn solve2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_2(input)
            .map(|x| format!("{},{}", x.x, x.y))
    }
}

impl Day07 {
    fn parse_input(&self, input: &str) -> Result<Vec<Instruction>, Box<dyn Error>> {
        let parse_coordinates = |s: &str| {
            let nums: Vec<_> = s.split(",").map(|x| x.parse().unwrap()).collect();
            Coord {
                x: nums[0],
                y: nums[1],
            }
        };
        Ok(input
            .trim()
            .split("\n")
            .map(|x| x.trim())
            .map(|x| {
                let id: String;
                let instr: InstructionEnum;
                let parts: Vec<&str> = x.split(" ").collect();
                id = parts[0].to_string();
                if x.contains(" at ") {
                    instr = InstructionEnum::At {
                        c: parse_coordinates(parts.last().unwrap()),
                    }
                } else if x.contains("from") {
                    instr = InstructionEnum::From {
                        dc: parse_coordinates(parts[2]),
                        id: parts[4].to_string(),
                    }
                } else {
                    instr = InstructionEnum::Between {
                        id1: parts[3].to_string(),
                        id2: parts[5].to_string(),
                    }
                }
                Instruction { id, instr }
            })
            .collect())
    }

    fn init<'a>(instructions: &'a Vec<Instruction>) -> (HashMap<String, usize>, Vec<Descriptor>) {
        let mut dxs = Vec::new();
        let mut id_map = HashMap::new();
        let get_or_add =
            |id: &String, id_map: &mut HashMap<String, usize>, dxs: &mut Vec<Descriptor>| {
                if let Some(i) = id_map.get(id) {
                    *i
                } else {
                    let i = dxs.len();
                    id_map.insert(id.clone(), i);
                    dxs.push(Descriptor {
                        c: None,
                        instructions: Vec::new(),
                    });
                    i
                }
            };
        for (instr_i, instr) in instructions.iter().enumerate() {
            let involved_ids = collect_involved_ids(instr);
            for id in involved_ids {
                let entry = get_or_add(id, &mut id_map, &mut dxs);
                dxs[entry].instructions.push(instr_i);
            }
        }
        (id_map, dxs)
    }

    fn unwrapped_solve(&self, input: &str, target: String) -> Result<Coord, Box<dyn Error>> {
        let instructions = self.parse_input(input)?;
        let (id_map, mut dxs) = Self::init(&instructions);
        let mut to_visit = VecDeque::new();
        for instr in instructions.iter() {
            match instr.instr {
                InstructionEnum::At { c } => {
                    let index = id_map[&instr.id];
                    dxs[index].c = Some(c);
                    to_visit.push_back(index);
                }
                _ => (),
            }
        }
        while !to_visit.is_empty() {
            let head = to_visit.pop_front().unwrap();
            for i in 0..dxs[head].instructions.len() {
                let instr = dxs[head].instructions[i];
                let solved = resolve_instruction(&instructions[instr], |id| dxs[id_map[id]].c);
                if let Some((id, c)) = solved {
                    let index = id_map[id];
                    to_visit.push_back(index);
                    dxs[index].c = Some(c);
                }
            }
        }
        let target_index = id_map[&target];
        if let Some(c) = dxs[target_index].c {
            return Ok(c);
        }
        let Coord { x: basex, y: basey } = instructions
            .iter()
            .filter_map(|i| match &i.instr {
                InstructionEnum::At { c } => Some(c),
                _ => None,
            })
            .fold(None, |acc, n| {
                if let Some(Coord { x, y }) = acc {
                    let x = x.min(n.x);
                    let y = y.min(n.y);
                    Some(Coord { x, y })
                } else {
                    Some(n.clone())
                }
            })
            .unwrap();
        let instructions: Vec<Instruction> = instructions
            .into_iter()
            .map(|i| match i.instr {
                InstructionEnum::At { c } => {
                    let ni = Instruction {
                        id: i.id,
                        instr: InstructionEnum::At {
                            c: Coord {
                                x: c.x - basex,
                                y: c.y - basey,
                            },
                        },
                    };
                    ni
                }
                _ => i,
            })
            .collect();
        let (mut eq_x, mut eq_y): (Vec<_>, Vec<_>) = instructions
            .iter()
            .map(|x| Linear::from_instruction(x, |id| id_map[id]))
            .unzip();
        Linear::solve_system(&mut eq_x);
        Linear::solve_system(&mut eq_y);
        let map_f = |e: Linear| {
            e.solve().and_then(|(var, expr)| {
                if var == target_index {
                    Some(expr)
                } else {
                    None
                }
            })
        };
        let target_x = eq_x.into_iter().filter_map(map_f).next();
        let target_y = eq_y.into_iter().filter_map(map_f).next();
        if let (Some(x), Some(y)) = (target_x, target_y) {
            Ok(Coord {
                x: x + basex,
                y: y + basey,
            })
        } else {
            Err(format!("{} not found", target).into())
        }
    }

    fn unwrapped_solve_1(&self, input: &str) -> Result<Coord, Box<dyn Error>> {
        self.unwrapped_solve(input, "SHOVEL".to_string())
    }

    fn unwrapped_solve_2(&self, input: &str) -> Result<Coord, Box<dyn Error>> {
        self.unwrapped_solve(input, "X".to_string())
    }
}

fn main() {
    let sol = Day07 {};
    match run_wrapper(07, &sol) {
        Ok(_) => (),
        Err(e) => println!("Unexpected error occurred: {}", e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    static SOLVER: Day07 = Day07;

    static EXAMPLE_1: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    static EXAMPLE_2: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is at +0,-0
G is +0,-0 from X
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    static EXAMPLE_3: &str = "M is at 11,10
M is between A and X
A is +0,+0 from B
B is at 10,10
";

    #[test]
    fn example_1() {
        assert_matches!(
            SOLVER.unwrapped_solve_1(EXAMPLE_1),
            Ok(Coord { x: 10185, y: 13797 })
        );
    }

    #[test]
    fn example_2() {
        assert_matches!(
            SOLVER.unwrapped_solve_2(EXAMPLE_2),
            Ok(Coord { x: 0, y: 0 })
        )
    }

    #[test]
    fn example_3() {
        assert_matches!(
            SOLVER.unwrapped_solve(EXAMPLE_3, "X".into()),
            Ok(Coord { x: 12, y: 10 })
        )
    }

    static EXAMPLE_4: &str = "X is +2,+2 from B
C is at +5,+5
C is between X and B
";

    #[test]
    fn example_4() {
        assert_matches!(
            SOLVER.unwrapped_solve(EXAMPLE_4, "X".into()),
            Ok(Coord { x: 6, y: 6 })
        )
    }

    #[test]
    fn instruction_test() {
        let mut tmp = Linear::from_var(0);
        tmp = tmp.scale(2);
        tmp = tmp.sub(&Linear::from_var(1));
        tmp = tmp.sub(&Linear::from_var(2));
        _ = tmp.sub(&Linear::from(0));
    }
}
