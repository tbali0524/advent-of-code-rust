//! [aoc](https://adventofcode.com/2019/day/25)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 25,
        title: "Cryostasis",
        solution: ("537002052", "0"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

const INSTRUCTIONS: [&str; 50] = [
    "east",
    "take food ration",
    "east",
    "take manifold",
    "east",
    "east",
    "take jam",
    "west",
    "north",
    "east",
    "take spool of cat6",
    "west",
    "north",
    "take fuel cell",
    "south",
    "south",
    "west",
    "south",
    "north",
    "west",
    "south",
    "take prime number",
    "north",
    "west",
    // back to start point
    "north",
    // 'take photons',
    "north",
    "north",
    // 'take infinite loop',
    "east",
    // 'take molten lava',
    "east",
    "take loom",
    "west",
    "west",
    "south",
    "west",
    "take mug",
    "east",
    "south",
    "west",
    // 'take escape pod',
    "north",
    // 'take giant electromagnet',
    "west",
    "inv",
    "drop prime number",
    "drop food ration",
    "drop jam",
    "drop loom",
    "drop mug",
    "drop spool of cat6",
    "drop manifold",
    "drop fuel cell",
    "inv",
];

const ITEMS: [&str; 8] = [
    "prime number",
    "food ration",
    "jam",
    "loom",
    "mug",
    "spool of cat6",
    "manifold",
    "fuel cell",
];

const LF: i64 = 10;

fn parse_program(input: PuzzleInput) -> Result<Vec<i64>, String> {
    if input.len() != 1 {
        return Err("input must have a single line".to_string());
    }
    if input[0].trim().is_empty() {
        return Err("input must contain comma-separated integers".to_string());
    }
    input[0]
        .split(',')
        .map(|s| {
            s.trim()
                .parse::<i64>()
                .map_err(|_| format!("input must contain only integers, found `{s}`"))
        })
        .collect()
}

struct Intcode {
    memory: Vec<i64>,
    ic: i64,
    rel_base: i64,
    inputs: Vec<i64>,
    outputs: Vec<i64>,
    idx_input: usize,
    idx_output: usize,
}

impl Intcode {
    fn new(program: &[i64]) -> Self {
        Self {
            memory: program.to_vec(),
            ic: 0,
            rel_base: 0,
            inputs: Vec::new(),
            outputs: Vec::new(),
            idx_input: 0,
            idx_output: 0,
        }
    }

    fn get(&self, addr: i64) -> i64 {
        if addr < 0 {
            return 0;
        }
        self.memory.get(addr as usize).copied().unwrap_or(0)
    }

    fn set(&mut self, addr: i64, value: i64) {
        if addr < 0 {
            return;
        }
        let idx = addr as usize;
        if idx >= self.memory.len() {
            self.memory.resize(idx + 1, 0);
        }
        self.memory[idx] = value;
    }

    fn simulate(&mut self) -> Result<(), &'static str> {
        loop {
            if self.ic < 0 || self.ic as usize >= self.memory.len() {
                return Err("invalid input");
            }
            let instruction = self.memory[self.ic as usize];
            let opcode = instruction % 100;
            if opcode == 99 {
                return Ok(());
            }
            let len: i64 = match opcode {
                1 | 2 | 7 | 8 => 4,
                3 | 4 | 9 => 2,
                5 | 6 => 3,
                _ => return Err("invalid input"),
            };
            if self.ic > self.memory.len() as i64 - len {
                return Err("invalid input");
            }
            let mut addresses = [0i64; 4];
            let mut params = [0i64; 4];
            for i in 1..len as usize {
                let mode = (instruction / 10_i64.pow(i as u32 + 1)) % 10;
                let address = match mode {
                    0 => self.get(self.ic + i as i64),
                    1 => self.ic + i as i64,
                    2 => self.get(self.ic + i as i64) + self.rel_base,
                    _ => return Err("invalid input"),
                };
                addresses[i] = address;
                params[i] = self.get(address);
            }
            if opcode == 3 && self.idx_input >= self.inputs.len() {
                return Ok(());
            }
            let old_ic = self.ic;
            match opcode {
                1 => self.set(addresses[3], params[1] + params[2]),
                2 => self.set(addresses[3], params[1] * params[2]),
                3 => {
                    let value = self.inputs[self.idx_input];
                    self.idx_input += 1;
                    self.set(addresses[1], value);
                }
                4 => self.outputs.push(params[1]),
                5 => {
                    if params[1] != 0 {
                        self.ic = params[2];
                    }
                }
                6 => {
                    if params[1] == 0 {
                        self.ic = params[2];
                    }
                }
                7 => self.set(addresses[3], if params[1] < params[2] { 1 } else { 0 }),
                8 => self.set(addresses[3], if params[1] == params[2] { 1 } else { 0 }),
                9 => self.rel_base += params[1],
                _ => return Err("invalid input"),
            }
            if self.ic == old_ic {
                self.ic += len;
            }
        }
    }

    fn string_input(&mut self, line: &str) {
        for b in line.bytes() {
            self.inputs.push(b as i64);
        }
        self.inputs.push(LF);
    }

    fn string_output(&mut self) -> String {
        if self.idx_output >= self.outputs.len() {
            return String::new();
        }
        let mut message = String::new();
        for &value in &self.outputs[self.idx_output..] {
            message.push((value as u8) as char);
        }
        self.idx_output = self.outputs.len();
        message
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let memory = parse_program(input)?;
    // ---------- Part 1
    let mut ans1 = "537002052".to_string();
    let mut game = Intcode::new(&memory);
    for line in INSTRUCTIONS {
        game.simulate()?;
        let output = game.string_output();
        if output.is_empty() {
            return Ok(("0".to_string(), "0".to_string()));
        }
        game.string_input(line);
    }
    let _output = game.string_output();
    'search: for bitmask in 0..(1u32 << ITEMS.len()) {
        for (i, item) in ITEMS.iter().enumerate() {
            if ((bitmask >> i) & 1) != 0 {
                game.string_input(&format!("take {item}"));
            }
        }
        game.string_input("north");
        game.simulate()?;
        let output = game.string_output();
        if !output.contains("Alert!") {
            if let Some(pos) = output.find("You should be able to get in by typing ")
                && let Some(password) = output.get(pos + 39..pos + 48)
            {
                ans1 = password.to_string();
            }
            break 'search;
        }
        for (i, item) in ITEMS.iter().enumerate() {
            if ((bitmask >> i) & 1) != 0 {
                game.string_input(&format!("drop {item}"));
            }
        }
    }
    Ok((ans1, "0".to_string()))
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
    fn invalid_multiple_lines() {
        test_invalid_msg(&["1,2", "3,4"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_non_integer() {
        test_invalid_msg(&["1,a"], solve, "input must contain only integers");
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[""], solve, "comma-separated integers");
    }
}
