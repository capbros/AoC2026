use aoc2026::utils::{DaySolution, run_wrapper};

struct Day06;

impl Day06 {
    fn parse_input(&self, input: &str) -> Vec<(u64, Vec<u64>)> {
        input
            .trim()
            .split("\n")
            .filter(|x| !x.is_empty())
            .map(|x| {
                let parts: Vec<&str> = x.trim().split("-").collect();
                let src = parts[0].trim().parse().unwrap();
                let dests = parts[1]
                    .split(",")
                    .map(|x| x.trim().parse().unwrap())
                    .collect();
                (src, dests)
            })
            .collect()
    }

    fn create_grid(&self, connections: Vec<(u64, Vec<u64>)>) -> Vec<Vec<u64>> {
        let max_id = connections.iter().fold(0, |max, (src, dests)| {
            max.max(*src).max(*dests.iter().max().unwrap())
        });
        let mut conn_map = vec![Vec::with_capacity(4); max_id as usize];
        for (src, mut dests) in connections {
            for dest in dests.iter() {
                conn_map[*dest as usize - 1].push(src);
            }
            conn_map[src as usize - 1].append(&mut dests);
        }
        // Check of input well-formedness
        /* let mut num_corners = 0;
        let mut start_id = 0;
        for (i, d) in degree_vec.iter().enumerate() {
            if *d == 2 {
                num_corners += 1;
                if num_corners > 4 {
                    return Err("Invalid number of corners".into());
                }
                start_id = i as u64 - 1;
            }
            else if *d > 4 || (*d < 2 && *d != 0) {
                return Err(format!("Invalid number of edges {}", *d).into());
            }
        } */
        let mut grid: Vec<Vec<u64>> = vec![Vec::new()];
        // Fill first line
        {
            // Find a corner
            let start_index = (0..conn_map.len())
                .find(|x| conn_map[*x].len() == 2)
                .unwrap();
            let line = &mut grid[0];
            // Get a neighbour
            let mut next = conn_map[start_index].pop().unwrap(); // Remove next from connections
            let start = start_index as u64 + 1;
            // Add corner to the grid
            line.push(start);
            let mut next_index = next as usize - 1;
            // Remove next->start connection
            {
                let index = conn_map[next_index]
                    .iter()
                    .position(|v| *v == start)
                    .unwrap();
                conn_map[next_index].swap_remove(index);
            }
            // Add the neighbour to the grid
            line.push(next);
            // While the neighbour is not a corner
            while conn_map[next_index].len() >= 2 {
                // Find the neighbour on the edge (not full degree)
                let (new_index, &new) = conn_map[next_index]
                    .iter()
                    .enumerate()
                    .find(|(_, x)| conn_map[**x as usize - 1].len() < 4)
                    .unwrap();
                // Remove the prev->new connection
                conn_map[next_index].swap_remove(new_index);
                next_index = new as usize - 1;
                // Remove new->prev connection
                let prev_index = conn_map[next_index]
                    .iter()
                    .position(|v| *v == next)
                    .unwrap();
                conn_map[next_index].swap_remove(prev_index);
                next = new;
                // Add the element to the grid
                line.push(new);
            }
        }
        let c = grid[0].len();
        loop {
            let prev_r = grid.len() - 1;
            if conn_map[grid[prev_r][0] as usize - 1].len() == 0 {
                break;
            }
            grid.push(Vec::with_capacity(c));
            for i in 0..c {
                let above = grid[prev_r][i];
                debug_assert!(conn_map[above as usize - 1].len() == 1);
                let to_add = conn_map[above as usize - 1].pop().unwrap();
                grid.last_mut().unwrap().push(to_add);
                let index = conn_map[to_add as usize - 1]
                    .iter()
                    .position(|x| *x == above)
                    .unwrap();
                conn_map[to_add as usize - 1].swap_remove(index);
                if i > 0 {
                    let prev = grid.last().unwrap()[i - 1];
                    let index = conn_map[prev as usize - 1]
                        .iter()
                        .position(|x| *x == to_add)
                        .unwrap();
                    conn_map[prev as usize - 1].swap_remove(index);
                    let index = conn_map[to_add as usize - 1]
                        .iter()
                        .position(|x| *x == prev)
                        .unwrap();
                    conn_map[to_add as usize - 1].swap_remove(index);
                }
            }
        }
        grid
    }

    fn unwrapped_solve_1(&self, input: &str) -> Result<u64, Box<dyn std::error::Error>> {
        let connections = self.parse_input(input);
        let grid = self.create_grid(connections);
        Ok(grid[grid.len() / 2][grid[0].len() / 2])
    }

    const C1: (usize, usize) = (47, 30);
    const C2: (usize, usize) = (29, 59);
    const C3: (usize, usize) = (56, 35);

    fn unwrapped_solve_2_custom(
        &self,
        input: &str,
        target: u64,
        c1: (usize, usize),
        c2: (usize, usize),
        c3: (usize, usize),
    ) -> Result<(usize, usize), Box<dyn std::error::Error>> {
        let connections = self.parse_input(input);
        let grid = self.create_grid(connections);
        let (p1, p2, p3, p26) = {
            let mut p1 = (0, 0);
            let mut p2 = (0, 0);
            let mut p3 = (0, 0);
            let mut p26 = (0, 0);
            for r in 0..grid.len() {
                for c in 0..grid[0].len() {
                    match grid[r][c] {
                        1 => p1 = (c, r),
                        2 => p2 = (c, r),
                        3 => p3 = (c, r),
                        x if x == target => p26 = (c, r),
                        _ => (),
                    }
                }
            }
            (p1, p2, p3, p26)
        };
        let c26 = if p1.0 + c2.0 == p2.0 + c1.0 && p3.0 + c1.0 == p1.0 + c3.0 {
            (c1.0 + p26.0 - p1.0, c1.1 + p26.1 - p1.1)
        } else if p1.1 + c2.0 == p2.1 + c1.0 && p3.1 + c1.0 == p1.1 + c3.0 {
            (c1.0 + p26.1 - p1.1, c1.1 + p1.0 - p26.0)
        } else if p2.0 + c2.0 == p1.0 + c1.0 && p1.0 + c1.0 == p3.0 + c3.0 {
            (c1.0 + p1.0 - p26.0, c1.1 + p1.1 - p26.1)
        } else {
            (c1.0 + p1.1 - p26.1, c1.1 + p26.0 - p1.0)
        };

        Ok(c26)
    }

    fn unwrapped_solve_2(&self, input: &str) -> Result<(usize, usize), Box<dyn std::error::Error>> {
        self.unwrapped_solve_2_custom(input, 2026, Self::C1, Self::C2, Self::C3)
    }
}

impl DaySolution for Day06 {
    fn solve1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_1(input).map(|x| x.to_string())
    }

    fn solve2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.unwrapped_solve_2(input)
            .map(|x| format!("{},{}", x.0, x.1))
    }
}

fn main() {
    let sol = Day06 {};
    match run_wrapper(06, &sol) {
        Ok(()) => (),
        Err(e) => println!("Encountered the following error {}", e.to_string()),
    };
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    static SOLVER: Day06 = Day06;

    #[test]
    fn example_1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
        assert_matches!(SOLVER.unwrapped_solve_1(input), Ok(6));
    }

    #[test]
    fn example_2() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
        assert_matches!(
            SOLVER.unwrapped_solve_2_custom(input, 7, (11, 20), (10, 22), (12, 20)),
            Ok((12, 22))
        );
    }
}
