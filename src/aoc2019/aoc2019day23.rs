//! [aoc](https://adventofcode.com/2019/day/23)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashSet;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 23,
        title: "Category Six",
        solution: ("24922", "19478"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_NICS: usize = 50;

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

    fn read_sent_packets(&mut self) -> Vec<(i64, i64, i64)> {
        let mut ans = Vec::new();
        while self.idx_output + 2 < self.outputs.len() {
            ans.push((
                self.outputs[self.idx_output],
                self.outputs[self.idx_output + 1],
                self.outputs[self.idx_output + 2],
            ));
            self.idx_output += 3;
        }
        ans
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let memory = parse_program(input)?;
    // ---------- Part 1 + 2
    let mut ans1 = 0i64;
    let mut ans2 = 0i64;
    let mut part1_completed = false;
    let mut part2_completed = false;
    let mut nics: Vec<Intcode> = (0..MAX_NICS)
        .map(|i| {
            let mut nic = Intcode::new(&memory);
            nic.inputs.push(i as i64);
            nic
        })
        .collect();
    let mut incoming_queues: Vec<Vec<(i64, i64)>> = vec![Vec::new(); MAX_NICS];
    let mut was_sent_by_nat: HashSet<i64> = HashSet::new();
    let mut nat = (0i64, 0i64);
    loop {
        let mut is_idle = true;
        for i in 0..MAX_NICS {
            if !incoming_queues[i].is_empty() {
                is_idle = false;
            }
            let packets = std::mem::take(&mut incoming_queues[i]);
            if packets.is_empty() {
                nics[i].inputs.push(-1);
            } else {
                for (x, y) in packets {
                    nics[i].inputs.push(x);
                    nics[i].inputs.push(y);
                }
            }
            nics[i].simulate()?;
            let sent = nics[i].read_sent_packets();
            if !sent.is_empty() {
                is_idle = false;
            }
            for (destination, x, y) in sent {
                if destination == 255 {
                    if !part1_completed {
                        ans1 = y;
                        part1_completed = true;
                    }
                    nat = (x, y);
                } else if destination >= 0 && (destination as usize) < MAX_NICS {
                    incoming_queues[destination as usize].push((x, y));
                } else {
                    return Err(format!("invalid packet destination {destination}").into());
                }
            }
        }
        if is_idle {
            incoming_queues[0].push(nat);
            let y = nat.1;
            if !was_sent_by_nat.insert(y) {
                ans2 = y;
                part2_completed = true;
            }
        }
        if part1_completed && part2_completed {
            break;
        }
    }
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
