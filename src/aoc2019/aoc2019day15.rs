//! [aoc](https://adventofcode.com/2019/day/15)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 15,
        title: "Oxygen System",
        solution: ("224", "284"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_memory(input: PuzzleInput) -> Result<Vec<i64>, String> {
    if input.len() != 1 {
        return Err("input must have a single line".into());
    }
    let line = input[0].trim();
    if line.is_empty() {
        return Err("program must not be empty".into());
    }
    let mut memory = Vec::new();
    for token in line.split(',') {
        let trimmed = token.trim();
        let value = trimmed
            .parse::<i64>()
            .map_err(|_| format!("invalid integer in program: `{trimmed}`"))?;
        memory.push(value);
    }
    Ok(memory)
}

struct Intcode {
    memory: Vec<i64>,
    ic: usize,
    rel_base: i64,
    inputs: Vec<i64>,
    idx_input: usize,
    outputs: Vec<i64>,
}

impl Intcode {
    fn new(memory: Vec<i64>) -> Self {
        Self {
            memory,
            ic: 0,
            rel_base: 0,
            inputs: Vec::new(),
            idx_input: 0,
            outputs: Vec::new(),
        }
    }

    fn read(&self, address: i64) -> i64 {
        if address < 0 {
            return 0;
        }
        self.memory.get(address as usize).copied().unwrap_or(0)
    }

    fn write(&mut self, address: i64, value: i64) {
        if address < 0 {
            return;
        }
        let idx = address as usize;
        if idx >= self.memory.len() {
            self.memory.resize(idx + 1, 0);
        }
        self.memory[idx] = value;
    }

    fn push_input(&mut self, value: i64) {
        self.inputs.push(value);
    }

    fn run(&mut self) -> Result<(), String> {
        loop {
            let instruction = self.read(self.ic as i64);
            let opcode = instruction % 100;
            if opcode == 99 {
                return Ok(());
            }
            let len = match opcode {
                1 | 2 | 7 | 8 => 4usize,
                3 | 4 | 9 => 2,
                5 | 6 => 3,
                _ => return Err(format!("invalid opcode: {opcode}")),
            };
            if self.ic + len > self.memory.len() {
                return Err("program counter out of bounds".into());
            }
            let mut addresses = [0i64; 4];
            let mut params = [0i64; 4];
            for i in 1..len {
                let mode = (instruction / 10i64.pow((i + 1) as u32)) % 10;
                let address = match mode {
                    0 => self.read((self.ic + i) as i64),
                    1 => (self.ic + i) as i64,
                    2 => self.read((self.ic + i) as i64) + self.rel_base,
                    _ => return Err("invalid parameter mode".into()),
                };
                addresses[i] = address;
                params[i] = self.read(address);
            }
            if opcode == 3 && self.idx_input >= self.inputs.len() {
                return Ok(());
            }
            let old_ic = self.ic;
            match opcode {
                1 => self.write(addresses[3], params[1].wrapping_add(params[2])),
                2 => self.write(addresses[3], params[1].wrapping_mul(params[2])),
                3 => {
                    let value = self.inputs[self.idx_input];
                    self.idx_input += 1;
                    self.write(addresses[1], value);
                }
                4 => self.outputs.push(params[1]),
                5 => {
                    if params[1] != 0 {
                        self.ic = params[2] as usize;
                    }
                }
                6 => {
                    if params[1] == 0 {
                        self.ic = params[2] as usize;
                    }
                }
                7 => self.write(addresses[3], if params[1] < params[2] { 1 } else { 0 }),
                8 => self.write(addresses[3], if params[1] == params[2] { 1 } else { 0 }),
                9 => self.rel_base += params[1],
                _ => return Err("invalid opcode".into()),
            }
            if self.ic == old_ic {
                self.ic += len;
            }
        }
    }
}

const WALL: u8 = b'#';
const EMPTY: u8 = b'.';
const UNKNOWN: u8 = b' ';

fn delta(movement: u8) -> (i32, i32) {
    match movement {
        1 => (0, -1),
        2 => (0, 1),
        3 => (-1, 0),
        4 => (1, 0),
        _ => (0, 0),
    }
}

struct Map {
    grid: HashMap<(i32, i32), u8>,
}

impl Map {
    fn new() -> Self {
        Self {
            grid: HashMap::new(),
        }
    }

    fn cell(&self, x: i32, y: i32) -> u8 {
        *self.grid.get(&(x, y)).unwrap_or(&UNKNOWN)
    }

    fn get_route(&self, from_x: i32, from_y: i32, target_x: i32, target_y: i32) -> Vec<u8> {
        let mut visited = HashSet::new();
        visited.insert((from_x, from_y));
        let mut queue = vec![(from_x, from_y, Vec::<u8>::new())];
        let mut read_idx = 0;
        while read_idx < queue.len() {
            let (x, y, moves) = queue[read_idx].clone();
            read_idx += 1;
            if x == target_x && y == target_y {
                return moves;
            }
            for movement in 1..=4u8 {
                let (dx, dy) = delta(movement);
                let x1 = x + dx;
                let y1 = y + dy;
                if self.cell(x1, y1) != EMPTY && (x1 != target_x || y1 != target_y) {
                    continue;
                }
                if !visited.insert((x1, y1)) {
                    continue;
                }
                let mut moves1 = moves.clone();
                moves1.push(movement);
                queue.push((x1, y1, moves1));
            }
        }
        Vec::new()
    }

    fn closest_unknown(&self, from_x: i32, from_y: i32) -> (i32, i32) {
        let mut visited = HashSet::new();
        visited.insert((from_x, from_y));
        let mut queue = vec![(from_x, from_y)];
        let mut read_idx = 0;
        while read_idx < queue.len() {
            let (x, y) = queue[read_idx];
            read_idx += 1;
            if self.cell(x, y) == UNKNOWN {
                return (x, y);
            }
            for movement in 1..=4u8 {
                let (dx, dy) = delta(movement);
                let x1 = x + dx;
                let y1 = y + dy;
                if self.cell(x1, y1) == WALL {
                    continue;
                }
                if visited.insert((x1, y1)) {
                    queue.push((x1, y1));
                }
            }
        }
        (from_x, from_y)
    }

    fn fill_time(&self, from_x: i32, from_y: i32) -> i64 {
        let mut visited = HashSet::new();
        visited.insert((from_x, from_y));
        let mut queue = vec![(from_x, from_y, 0i64)];
        let mut ans = 0i64;
        let mut read_idx = 0;
        while read_idx < queue.len() {
            let (x, y, time) = queue[read_idx];
            read_idx += 1;
            ans = ans.max(time);
            for movement in 1..=4u8 {
                let (dx, dy) = delta(movement);
                let x1 = x + dx;
                let y1 = y + dy;
                if *self.grid.get(&(x1, y1)).unwrap_or(&WALL) == WALL {
                    continue;
                }
                if visited.insert((x1, y1)) {
                    queue.push((x1, y1, time + 1));
                }
            }
        }
        ans
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let memory = parse_memory(input)?;
    // ---------- Part 1 + 2
    let mut robot = Intcode::new(memory);
    let mut map = Map::new();
    map.grid.insert((0, 0), EMPTY);
    let mut oxygen = (0, 0);
    let mut x = 0i32;
    let mut y = 0i32;
    loop {
        let (to_x, to_y) = map.closest_unknown(x, y);
        if to_x == x && to_y == y {
            break;
        }
        let moves = map.get_route(x, y, to_x, to_y);
        for movement in moves {
            robot.push_input(movement as i64);
            robot.run()?;
            let response = *robot
                .outputs
                .last()
                .ok_or_else(|| "missing droid output".to_string())?;
            let (dx, dy) = delta(movement);
            if response == 0 {
                map.grid.insert((x + dx, y + dy), WALL);
            } else {
                x += dx;
                y += dy;
                map.grid.insert((x, y), EMPTY);
            }
            if response == 2 {
                oxygen = (x, y);
            }
        }
    }
    let ans1 = map.get_route(oxygen.0, oxygen.1, 0, 0).len();
    let ans2 = map.fill_time(oxygen.0, oxygen.1);
    Ok((ans1.to_string(), ans2.to_string()))
}

// ------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::aoc::runner::tests::*;

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_empty_line() {
        test_invalid_msg(&[""], solve, "program must not be empty");
    }

    #[test]
    fn invalid_non_integer() {
        test_invalid_msg(&["1,2,x"], solve, "invalid integer in program");
    }
}
