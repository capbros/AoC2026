use std::{
    collections::{HashMap, VecDeque},
    error::Error,
};

use aoc2026::utils::{DaySolution, run_wrapper};

struct Day07;

#[derive(Debug)]
enum InstructionEnum {
    At { c: Coord },
    From { dc: Coord, id: String },
    Between { id1: String, id2: String },
}

#[derive(Clone, Debug)]
struct LinearCoord {
    x: Linear,
    y: Linear,
}

impl LinearCoord {
    fn add(&self, other: &LinearCoord) -> LinearCoord {
        LinearCoord {
            x: self.x.add(&other.x),
            y: self.y.add(&other.y),
        }
    }

    fn sub(&self, other: &LinearCoord) -> LinearCoord {
        LinearCoord {
            x: self.x.sub(&other.x),
            y: self.y.sub(&other.y),
        }
    }

    fn between(&self, other: &LinearCoord) -> LinearCoord {
        LinearCoord {
            x: self.x.between(&other.x),
            y: self.y.between(&other.y),
        }
    }

    fn from(other: &Coord) -> LinearCoord {
        LinearCoord {
            x: Linear::from(other.x),
            y: Linear::from(other.y),
        }
    }

    fn from_var(var: usize) -> LinearCoord {
        LinearCoord {
            x: Linear::from_var(var),
            y: Linear::from_var(var),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Coord {
    x: i64,
    y: i64,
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

#[derive(Debug)]
struct Instruction {
    id: String,
    instr: InstructionEnum,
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

fn resolve_instruction_linear<'a>(
    instr: &Instruction,
    get_pos: impl Fn(&str) -> &'a Option<LinearCoord>,
) -> (Option<(&String, LinearCoord)>, Option<Term>, Option<Term>) {
    match &instr.instr {
        InstructionEnum::From { dc, id } => {
            let dc = LinearCoord::from(dc);
            match (get_pos(&instr.id), get_pos(id)) {
                (Some(c), None) => (Some((id, c.sub(&dc))), None, None),
                (None, Some(c)) => (Some((&instr.id, c.add(&dc))), None, None),
                (Some(c1), Some(c2)) => {
                    let c2 = c2.add(&dc);
                    (None, c1.x.solve(&c2.x), c1.y.solve(&c2.y))
                }
                _ => (None, None, None),
            }
        }
        InstructionEnum::Between { id1, id2 } => {
            match (get_pos(&instr.id), get_pos(id1), get_pos(id2)) {
                (None, Some(c1), Some(c2)) => (Some((&instr.id, c1.between(&c2))), None, None),
                (Some(c), None, Some(rc)) => (Some((id1, c.add(&c.sub(&rc)))), None, None),
                (Some(c), Some(rc), None) => (Some((id2, c.add(&c.sub(&rc)))), None, None),
                (Some(c1), Some(rc1), Some(rc2)) => {
                    let c1 = c1.add(&c1);
                    let c2 = rc1.add(&rc2);
                    (None, c1.x.solve(&c2.x), c1.y.solve(&c2.y))
                }
                _ => (None, None, None),
            }
        }
        _ => (None, None, None),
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
    c: i64,
}

#[derive(Debug, Clone)]
struct Linear {
    terms: Vec<Term>,
    b: i64,
    d: u32,
}

impl Linear {
    fn from(n: i64) -> Self {
        Self {
            terms: Vec::new(),
            b: n,
            d: 0,
        }
    }

    fn from_var(var: usize) -> Self {
        Self {
            terms: vec![Term { x: var, c: 1 }],
            b: 0,
            d: 0,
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
        let diff = self
            .terms
            .iter()
            .map(|x| x.c.trailing_zeros())
            .min()
            .map(|m| m.min(self.b.trailing_zeros()).min(self.d));
        if let Some(diff) = diff
            && diff > 0
        {
            self.d -= diff;
            self.b >>= diff;
            for x in &mut self.terms {
                x.c >>= diff
            }
        }
        self
    }

    fn add(&self, other: &Self) -> Self {
        let mut res;
        let diff;
        let source;
        if self.d > other.d {
            diff = self.d - other.d;
            res = self.clone();
            source = other;
        } else {
            diff = other.d - self.d;
            res = other.clone();
            source = self;
        };
        for t in &source.terms {
            let x = t.x;
            let c = t.c;
            let target = &mut res.terms;
            if let Some(old_pos) = target.iter().position(|t| t.x == x) {
                target[old_pos].c += c << diff;
            } else {
                target.push(Term {
                    x: t.x,
                    c: t.c << diff,
                });
            }
        }
        res.b += source.b << diff;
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

    fn between(&self, other: &Self) -> Self {
        let mut res = self.add(other);
        res.d += 1;
        res.normalize();
        res
    }

    fn solve(&self, other: &Linear) -> Option<Term> {
        let diff = self.sub(other);
        if diff.terms.len() == 1 {
            let t = diff.terms.last().unwrap();
            if t.c != 0 && diff.b % t.c == 0 {
                return Some(Term {
                    x: t.x,
                    c: -diff.b / t.c,
                });
            }
        }
        None
    }

    fn eval(&self) -> Option<i64> {
        if self.terms.is_empty() {
            Some(self.b >> self.d)
        } else {
            None
        }
    }

    fn subst(&mut self, var: usize, value: i64) -> bool {
        let mut res = false;
        for i in 0..self.terms.len() {
            let cur = &mut self.terms[i];
            if cur.x == var {
                res = true;
                self.b += value * cur.c;
                self.terms.swap_remove(i);
                break;
            }
        }
        self.normalize();
        res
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
        let mut positions: Vec<_> = dxs
            .iter()
            .map(|d| d.c.map(|c| LinearCoord::from(&c)))
            .collect();
        for i in 0..dxs.len() {
            if positions[i].is_some() {
                continue;
            }
            positions[i] = Some(LinearCoord::from_var(i));
            to_visit.push_back(i);
            let mut to_update: VecDeque<usize> = VecDeque::new();
            while !to_visit.is_empty() || !to_update.is_empty() {
                if !to_update.is_empty() {
                    let head = to_update.pop_front().unwrap();
                    let sub = positions[head].as_ref().unwrap();
                    let sub_x = sub.x.eval();
                    let sub_y = sub.y.eval();
                    for (index, pos) in &mut positions.iter_mut().enumerate() {
                        if let Some(pos) = pos {
                            let mut updated = false;
                            if let Some(sub_x) = sub_x {
                                updated |= pos.x.subst(head, sub_x);
                            }
                            if let Some(sub_y) = sub_y {
                                updated |= pos.y.subst(head, sub_y);
                            }
                            if updated {
                                to_update.push_back(index);
                            }
                        }
                    }
                } else if !to_visit.is_empty() {
                    let head = to_visit.pop_front().unwrap();
                    for i in 0..dxs[head].instructions.len() {
                        let instr = dxs[head].instructions[i];
                        let (solved, tx, ty) =
                            resolve_instruction_linear(&instructions[instr], |id| {
                                &positions[id_map[id]]
                            });
                        if let Some((id, c)) = solved {
                            let index = id_map[id];
                            to_visit.push_back(index);
                            positions[index] = Some(c);
                        }
                        if let Some(tx) = tx {
                            to_update.push_back(tx.x);
                            positions[tx.x].as_mut().unwrap().x = Linear::from(tx.c);
                        }
                        if let Some(ty) = ty {
                            to_update.push_back(ty.x);
                            positions[ty.x].as_mut().unwrap().y = Linear::from(ty.c);
                        }
                    }
                }
            }
        }
        let count = positions.iter().filter(|c| c.is_none()).count();
        println!("{count} unsolved nodes");
        
        if let Some(c) = &positions[target_index]
            && let (Some(x), Some(y)) = (c.x.eval(), c.y.eval())
        {
            Ok(Coord { x, y })
        } else {
            Err("X not found".into())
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
}
