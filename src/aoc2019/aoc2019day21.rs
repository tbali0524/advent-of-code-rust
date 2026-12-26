//! [aoc](https://adventofcode.com/2019/day/21)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 21,
        title: "Springdroid Adventure",
        solution: ("19354818", "1143787220"),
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

    fn push_string_input(&mut self, line: &str) {
        for byte in line.bytes() {
            self.inputs.push(byte as i64);
        }
        self.inputs.push(10);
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

fn last_output_or_debug(outputs: &[i64]) -> Result<i64, String> {
    let ans = *outputs
        .last()
        .ok_or_else(|| "program produced no output".to_string())?;
    if (0..=255).contains(&ans) {
        Ok(0)
    } else {
        Ok(ans)
    }
}

const CODE_PART1: [&str; 7] = [
    "NOT D J", "NOT J J", "NOT C T", "AND T J", "NOT A T", "OR T J", "WALK",
];

const CODE_PART2: [&str; 8] = [
    "NOT B J", "NOT C T", "OR T J", "AND D J", "AND H J", "NOT A T", "OR T J", "RUN",
];

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let memory = parse_memory(input)?;
    // ---------- Part 1
    let mut spring = Intcode::new(memory.clone());
    for line in CODE_PART1 {
        spring.push_string_input(line);
    }
    spring.run()?;
    let ans1 = last_output_or_debug(&spring.outputs)?;
    // ---------- Part 2
    let mut spring = Intcode::new(memory);
    for line in CODE_PART2 {
        spring.push_string_input(line);
    }
    spring.run()?;
    let ans2 = last_output_or_debug(&spring.outputs)?;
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
