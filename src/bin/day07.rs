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

#[derive(Clone, Copy, Debug)]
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

    fn unknown() -> LinearCoord {
        LinearCoord {
            x: Linear::unknown(),
            y: Linear::unknown(),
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

#[derive(Clone)]
struct LinearDescriptor {
    c: Option<LinearCoord>,
    instructions: Vec<usize>,
}

impl LinearDescriptor {
    fn from(dx: &Descriptor) -> LinearDescriptor {
        LinearDescriptor {
            c: dx.c.map(|x| LinearCoord::from(&x)),
            instructions: dx.instructions.clone(),
        }
    }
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

fn resolve_instruction_linear(
    instr: &Instruction,
    get_pos: impl Fn(&str) -> Option<LinearCoord>,
) -> (Option<(&String, LinearCoord)>, Option<i64>, Option<i64>) {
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
struct Linear {
    a: i64,
    b: i64,
    d: i64,
}

impl Linear {
    fn from(n: i64) -> Self {
        Self { a: 0, b: n, d: 0 }
    }

    fn unknown() -> Self {
        Self { a: 1, b: 0, d: 0 }
    }

    fn normalize(&mut self) -> &Self {
        let mut diff = 0;
        for i in (1..=self.d).rev() {
            let mask = ((1 as i64) << i) - 1;
            if self.a & mask == 0 && self.b & mask == 0 {
                diff = i;
                break;
            }
        }
        if diff > 0 {
            self.d -= diff;
            self.a >>= diff;
            self.b >>= diff;
        }
        self
    }

    fn add(&self, other: &Self) -> Self {
        let mut res = if self.d > other.d {
            let diff = self.d - other.d;
            Self {
                a: self.a + (other.a << diff),
                b: self.b + (other.b << diff),
                d: self.d,
            }
        } else {
            let diff = other.d - self.d;
            Self {
                a: other.a + (self.a << diff),
                b: other.b + (self.b << diff),
                d: other.d,
            }
        };
        res.normalize();
        res
    }

    fn sub(&self, other: &Self) -> Self {
        let flipped_other = Self {
            a: -other.a,
            b: -other.b,
            d: other.d,
        };
        self.add(&flipped_other)
    }

    fn between(&self, other: &Self) -> Self {
        let mut res = self.add(other);
        res.d += 1;
        res.normalize();
        res
    }

    fn solve(&self, other: &Linear) -> Option<i64> {
        let diff = self.sub(other);
        if diff.a * diff.b != 0 {
            println!("Called solve for different equations sides");
        }
        if diff.a != 0 && diff.b % diff.a == 0 {
            Some(-diff.b / diff.a)
        } else {
            None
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

    fn init(instructions: &Vec<Instruction>) -> (HashMap<String, usize>, Vec<Descriptor>) {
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
                let instr_i = dxs[head].instructions[i];
                let solved = resolve_instruction(&instructions[instr_i], |id| dxs[id_map[id]].c);
                if let Some((id, c)) = solved {
                    let index = id_map[id];
                    to_visit.push_back(index);
                    dxs[index].c = Some(c);
                }
            }
        }
        /* for instr in instructions.iter() {
            if resolve_instruction(&instr, |x| dxs[id_map[x]].c).is_some() {
                return Err("After the loop there are solvable rules".into());
            }
            let ids = collect_involved_ids(instr)
                .iter()
                .filter(|id| dxs[id_map[**id]].c.is_none())
                .count();
            if ids == 2 {
                println!("{:?}", instr);
                println!("Unknowns {ids}");
            }
        } */
        let target_index = id_map[&target];
        if let Some(c) = dxs[target_index].c {
            return Ok(c);
        }
        let dxs: Vec<_> = dxs
            .into_iter()
            .map(|x| LinearDescriptor::from(&x))
            .collect();
        for unknown in 0..dxs.len() {
            if dxs[unknown].c.is_some() {
                continue;
            }
            let mut cur_dxs = dxs.clone();
            cur_dxs[unknown].c = Some(LinearCoord::unknown());
            to_visit.push_back(unknown);
            let (mut resx, mut resy) = (None, None);
            while !to_visit.is_empty() {
                let head = to_visit.pop_front().unwrap();
                for i in 0..cur_dxs[head].instructions.len() {
                    let instr_i = cur_dxs[head].instructions[i];
                    let res = resolve_instruction_linear(&instructions[instr_i], |id| {
                        cur_dxs[id_map[id]].c
                    });
                    let (solved, target_x, target_y) = res;
                    if let Some((id, c)) = solved {
                        let index = id_map[id];
                        to_visit.push_back(index);
                        cur_dxs[index].c = Some(c);
                    } else {
                        if resx.is_none() {
                            resx = target_x
                        };
                        if resy.is_none() {
                            resy = target_y
                        };
                    }
                }
            }
            for instr in &instructions {
                let (_, x, y) = resolve_instruction_linear(instr, |id| cur_dxs[id_map[id]].c);
                if resx.is_none() {
                    resx = x
                };
                if resy.is_none() {
                    resy = y
                };
            }
            let zero_entries = cur_dxs.iter().filter(|d| d.c.is_none()).count();
            if let (Some(x), Some(y), Some(target_c)) = (resx, resy, cur_dxs[target_index].c) {
                return Ok(Coord {
                    x: (x * target_c.x.a + target_c.x.b) >> target_c.x.d,
                    y: (y * target_c.y.a + target_c.y.b) >> target_c.y.d,
                });
            } else if cur_dxs[target_index].c.is_some() {
                println!("X was reached, but unknown not solved");
                println!("Unsolved nodes: {zero_entries}");
            } else if resx.is_some() || resy.is_some() {
                println!("Found unknown {:?}, {:?}, but X not reached", resx, resy);
                println!("Unsolved nodes: {zero_entries}");
            }
        }
        Err("X not found".into())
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
}
