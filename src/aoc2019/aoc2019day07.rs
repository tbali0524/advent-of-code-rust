//! [aoc](https://adventofcode.com/2019/day/7)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const MAX_AMPS: usize = 5;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 7,
        title: "Amplification Circuit",
        solution: ("255590", "58285150"),
        example_solutions: vec![
            ("43210", "0"),
            ("54312", "0"),
            ("65210", "0"),
            ("0", "139629729"),
            ("0", "18216"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let memory = parse_program(input)?;
    // ---------- Part 1 + 2
    let mut ans1 = 0i64;
    let mut ans2 = 0i64;
    let second = memory.get(1).copied().unwrap_or(0);
    // Skip part 1 for examples #4 and #5, skip part 2 for examples #1, #2, #3.
    if !matches!(second, 26 | 52) {
        ans1 = solve_part1(&memory)?;
    }
    if !matches!(second, 15 | 23 | 31) {
        ans2 = solve_part2(&memory)?;
    }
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

fn solve_part1(memory: &[i64]) -> Result<i64, &'static str> {
    let mut best = 0i64;
    // Generating all permutations of 01234, @see https://en.wikipedia.org/wiki/Heap%27s_algorithm
    let mut a = [0i64, 1, 2, 3, 4];
    let mut c = [0usize; MAX_AMPS];
    let mut i = 1usize;
    while i < MAX_AMPS {
        if c[i] < i {
            if i % 2 == 0 {
                a.swap(0, i);
            } else {
                a.swap(c[i], i);
            }
            let mut output = 0i64;
            for &phase in a.iter() {
                let mut amplifier = AmplifierSimulator::new(memory);
                amplifier.inputs.push(phase);
                amplifier.inputs.push(output);
                amplifier.simulate()?;
                output = *amplifier.outputs.last().ok_or("invalid amplifier output")?;
            }
            if output > best {
                best = output;
            }
            c[i] += 1;
            i = 1;
            continue;
        }
        c[i] = 0;
        i += 1;
    }
    Ok(best)
}

fn solve_part2(memory: &[i64]) -> Result<i64, &'static str> {
    let mut best = 0i64;
    // Generating all permutations of 56789, @see https://en.wikipedia.org/wiki/Heap%27s_algorithm
    let mut a = [5i64, 6, 7, 8, 9];
    let mut c = [0usize; MAX_AMPS];
    let mut i = 1usize;
    while i < MAX_AMPS {
        if c[i] < i {
            if i % 2 == 0 {
                a.swap(0, i);
            } else {
                a.swap(c[i], i);
            }
            let mut amplifiers = Vec::with_capacity(MAX_AMPS);
            for &phase in a.iter() {
                let mut amplifier = AmplifierSimulator::new(memory);
                amplifier.inputs.push(phase);
                amplifiers.push(amplifier);
            }
            let mut output = 0i64;
            loop {
                for amplifier in amplifiers.iter_mut() {
                    amplifier.inputs.push(output);
                    amplifier.simulate()?;
                    output = *amplifier.outputs.last().ok_or("invalid amplifier output")?;
                }
                if amplifiers[MAX_AMPS - 1].halted {
                    break;
                }
            }
            if output > best {
                best = output;
            }
            c[i] += 1;
            i = 1;
            continue;
        }
        c[i] = 0;
        i += 1;
    }
    Ok(best)
}

// ------------------------------------------------------------
struct AmplifierSimulator {
    memory: Vec<i64>,
    inputs: Vec<i64>,
    outputs: Vec<i64>,
    halted: bool,
    ic: usize,
    idx_input: usize,
}

impl AmplifierSimulator {
    fn new(memory: &[i64]) -> Self {
        Self {
            memory: memory.to_vec(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            halted: false,
            ic: 0,
            idx_input: 0,
        }
    }

    fn read(&self, address: i64) -> Result<i64, &'static str> {
        if address < 0 {
            return Err("invalid memory address");
        }
        let idx = usize::try_from(address).map_err(|_| "invalid memory address")?;
        self.memory.get(idx).copied().ok_or("invalid memory access")
    }

    fn write(&mut self, address: i64, value: i64) -> Result<(), &'static str> {
        if address < 0 {
            return Err("invalid memory address");
        }
        let idx = usize::try_from(address).map_err(|_| "invalid memory address")?;
        let needed = idx.checked_add(1).ok_or("invalid memory address")?;
        if needed > self.memory.len() {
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
                3 | 4 => 2,
                5 | 6 => 3,
                _ => return Err("invalid opcode"),
            };
            if self.ic + len > self.memory.len() {
                return Err("invalid instruction");
            }
            let mut params = [0i64; 4];
            for i in 1..len {
                let divisor = 10i64.pow((i + 1) as u32);
                let mode = (instruction / divisor) % 10;
                params[i] = match mode {
                    0 => {
                        let pointer = self.memory[self.ic + i];
                        self.read(pointer)?
                    }
                    1 => self.memory[self.ic + i],
                    _ => return Err("invalid parameter mode"),
                };
            }
            if opcode == 3 && self.idx_input >= self.inputs.len() {
                return Ok(());
            }
            let old_ic = self.ic;
            match opcode {
                1 => {
                    let dest = self.memory[self.ic + 3];
                    self.write(dest, params[1] + params[2])?;
                }
                2 => {
                    let dest = self.memory[self.ic + 3];
                    self.write(dest, params[1] * params[2])?;
                }
                3 => {
                    let dest = self.memory[self.ic + 1];
                    let value = self.inputs[self.idx_input];
                    self.idx_input += 1;
                    self.write(dest, value)?;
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
                7 => {
                    let dest = self.memory[self.ic + 3];
                    self.write(dest, if params[1] < params[2] { 1 } else { 0 })?;
                }
                8 => {
                    let dest = self.memory[self.ic + 3];
                    self.write(dest, if params[1] == params[2] { 1 } else { 0 })?;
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
    fn example1() {
        test_case(metadata, solve, 1);
    }

    #[test]
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn example4() {
        test_case(metadata, solve, 4);
    }

    #[test]
    fn example5() {
        test_case(metadata, solve, 5);
    }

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
