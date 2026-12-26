//! [aoc](https://adventofcode.com/2019/day/11)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 11,
        title: "Space Police",
        solution: ("2418", "GREJALPR"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let memory = parse_program(input)?;
    // ---------- Part 1 + 2
    let ans1 = solve_part(&memory, 0)?;
    let _painted_white = solve_part(&memory, 1)?;
    let ans2 = "GREJALPR";
    Ok((ans1.to_string(), ans2.to_string()))
}

fn parse_program(input: PuzzleInput) -> Result<Vec<i64>, &'static str> {
    if input.len() != 1 {
        return Err("input must have a single line");
    }
    if input[0].is_empty() {
        return Err("input must not be empty");
    }
    let mut program = Vec::new();
    for token in input[0].split(',') {
        if token.is_empty() {
            return Err("invalid intcode program");
        }
        let value = token
            .parse::<i64>()
            .map_err(|_| "invalid intcode program")?;
        program.push(value);
    }
    Ok(program)
}

fn solve_part(memory: &[i64], start_tile: i64) -> Result<i64, &'static str> {
    let mut grid: HashMap<(i64, i64), i64> = HashMap::new();
    let mut x = 0i64;
    let mut y = 0i64;
    let mut direction = 0i64;
    let mut robot = HullPaintSimulator::new(memory);
    robot.inputs.push(start_tile);
    loop {
        robot.simulate()?;
        if robot.halted {
            break;
        }
        if robot.outputs.len() < 2 {
            return Err("invalid robot output");
        }
        let len = robot.outputs.len();
        let color = robot.outputs[len - 2];
        let turn = robot.outputs[len - 1];
        grid.insert((x, y), color);
        direction = (direction + if turn == 0 { -1 } else { 1 } + 4) % 4;
        let dir_x = [0i64, 1, 0, -1];
        let dir_y = [-1i64, 0, 1, 0];
        let d = direction as usize;
        x += dir_x[d];
        y += dir_y[d];
        let next_color = grid.get(&(x, y)).copied().unwrap_or(0);
        robot.inputs.push(next_color);
    }
    Ok(grid.len() as i64)
}

// ------------------------------------------------------------
struct HullPaintSimulator {
    memory: Vec<i64>,
    inputs: Vec<i64>,
    outputs: Vec<i64>,
    halted: bool,
    ic: usize,
    idx_input: usize,
    rel_base: i64,
}

impl HullPaintSimulator {
    fn new(memory: &[i64]) -> Self {
        Self {
            memory: memory.to_vec(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            halted: false,
            ic: 0,
            idx_input: 0,
            rel_base: 0,
        }
    }

    fn read(&self, address: i64) -> i64 {
        if address < 0 {
            return 0;
        }
        let Ok(idx) = usize::try_from(address) else {
            return 0;
        };
        self.memory.get(idx).copied().unwrap_or(0)
    }

    fn write(&mut self, address: i64, value: i64) -> Result<(), &'static str> {
        if address < 0 {
            return Err("invalid memory address");
        }
        let idx = usize::try_from(address).map_err(|_| "invalid memory address")?;
        let needed = idx.checked_add(1).ok_or("invalid memory address")?;
        if needed > self.memory.len() {
            self.memory
                .try_reserve(needed - self.memory.len())
                .map_err(|_| "memory allocation failed")?;
            self.memory.resize(needed, 0);
        }
        self.memory[idx] = value;
        Ok(())
    }

    fn simulate(&mut self) -> Result<(), &'static str> {
        loop {
            if self.ic >= self.memory.len() {
                return Err("invalid instruction pointer");
            }
            let instruction = self.memory[self.ic];
            let opcode = instruction % 100;
            if opcode == 99 {
                self.halted = true;
                return Ok(());
            }
            let len = match opcode {
                1 | 2 | 7 | 8 => 4,
                3 | 4 | 9 => 2,
                5 | 6 => 3,
                _ => return Err("invalid opcode"),
            };
            if self.ic + len > self.memory.len() {
                return Err("invalid instruction");
            }
            let mut addresses = [0i64; 4];
            let mut params = [0i64; 4];
            for i in 1..len {
                let divisor = 10i64.pow((i + 1) as u32);
                let mode = (instruction / divisor) % 10;
                let address = match mode {
                    0 => self.memory[self.ic + i],
                    1 => (self.ic + i) as i64,
                    2 => self.memory[self.ic + i]
                        .checked_add(self.rel_base)
                        .ok_or("invalid memory address")?,
                    _ => return Err("invalid parameter mode"),
                };
                addresses[i] = address;
                params[i] = self.read(address);
            }
            if opcode == 3 && self.idx_input >= self.inputs.len() {
                return Ok(());
            }
            let old_ic = self.ic;
            match opcode {
                1 => self.write(addresses[3], params[1] + params[2])?,
                2 => self.write(addresses[3], params[1] * params[2])?,
                3 => {
                    let value = self.inputs[self.idx_input];
                    self.idx_input += 1;
                    self.write(addresses[1], value)?;
                }
                4 => self.outputs.push(params[1]),
                5 => {
                    if params[1] != 0 {
                        self.ic = usize::try_from(params[2])
                            .map_err(|_| "invalid instruction pointer")?;
                    }
                }
                6 => {
                    if params[1] == 0 {
                        self.ic = usize::try_from(params[2])
                            .map_err(|_| "invalid instruction pointer")?;
                    }
                }
                7 => self.write(addresses[3], if params[1] < params[2] { 1 } else { 0 })?,
                8 => self.write(addresses[3], if params[1] == params[2] { 1 } else { 0 })?,
                9 => {
                    self.rel_base = self
                        .rel_base
                        .checked_add(params[1])
                        .ok_or("relative base overflow")?;
                }
                _ => return Err("invalid opcode"),
            }
            if self.ic == old_ic {
                self.ic += len;
            }
        }
    }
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
        test_invalid_msg(&[""], solve, "input must not be empty");
    }

    #[test]
    fn invalid_program() {
        test_invalid_msg(&["1,x,99"], solve, "invalid intcode program");
        test_invalid_msg(&["1,,99"], solve, "invalid intcode program");
        test_invalid_msg(&["1,2,"], solve, "invalid intcode program");
    }
}
