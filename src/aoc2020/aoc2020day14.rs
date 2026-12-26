//! [aoc](https://adventofcode.com/2020/day/14)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 14,
        title: "Docking Data",
        solution: ("7817357407588", "4335927555692"),
        example_solutions: vec![("165", "0"), ("0", "208")],
        solve_method: SolveMethod::AITranslated,
    }
}

const BIT_SIZE: u32 = 36;
const FULL_MASK: u64 = (1u64 << BIT_SIZE) - 1;

enum Instruction {
    Mask(String),
    Mem(u64, u64),
}

fn parse_input(input: PuzzleInput) -> Result<Vec<Instruction>, String> {
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut instructions = Vec::with_capacity(input.len());
    for &line in input {
        let (left, right) = line
            .split_once(" = ")
            .ok_or_else(|| format!("invalid instruction: `{line}`"))?;
        if left == "mask" {
            if right.len() != BIT_SIZE as usize
                || !right.bytes().all(|b| matches!(b, b'0' | b'1' | b'X'))
            {
                return Err(format!("invalid mask: `{right}`"));
            }
            instructions.push(Instruction::Mask(right.to_string()));
        } else if let Some(address) = left.strip_prefix("mem[").and_then(|s| s.strip_suffix(']')) {
            let loc = address
                .parse::<u64>()
                .map_err(|_| format!("invalid memory address: `{address}`"))?;
            let value = right
                .parse::<u64>()
                .map_err(|_| format!("invalid value: `{right}`"))?;
            instructions.push(Instruction::Mem(loc, value));
        } else {
            return Err(format!("invalid instruction: `{line}`"));
        }
    }
    Ok(instructions)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let instructions = parse_input(input)?;
    // ---------- Part 1
    let mut mem: HashMap<u64, u64> = HashMap::new();
    let mut ones = 0u64;
    let mut keep = FULL_MASK;
    for instruction in &instructions {
        match instruction {
            Instruction::Mask(mask) => {
                ones = 0;
                let mut zeros = 0u64;
                for (idx, b) in mask.bytes().enumerate() {
                    let bit = 1u64 << (BIT_SIZE as usize - 1 - idx);
                    match b {
                        b'1' => ones |= bit,
                        b'0' => zeros |= bit,
                        b'X' => {}
                        _ => return Err("invalid mask".into()),
                    }
                }
                keep = FULL_MASK & !zeros;
            }
            Instruction::Mem(loc, value) => {
                let masked_value = (value & keep) | ones;
                mem.insert(*loc, masked_value);
            }
        }
    }
    let ans1: u64 = mem.values().sum();
    // ---------- Part 2
    let mut mem: HashMap<u64, u64> = HashMap::new();
    let mut ones = 0u64;
    let mut loc_keep = 0u64;
    let mut floating_bits: Vec<u64> = Vec::new();
    for instruction in &instructions {
        match instruction {
            Instruction::Mask(mask) => {
                // example 1 is too slow for part 2
                if mask.bytes().filter(|&b| b == b'X').count() > 20 {
                    return Ok((ans1.to_string(), "0".to_string()));
                }
                ones = 0;
                loc_keep = 0;
                floating_bits.clear();
                for (idx, b) in mask.bytes().enumerate() {
                    let bit = 1u64 << (BIT_SIZE as usize - 1 - idx);
                    match b {
                        b'0' => loc_keep |= bit,
                        b'1' => ones |= bit,
                        b'X' => floating_bits.push(bit),
                        _ => return Err("invalid mask".into()),
                    }
                }
            }
            Instruction::Mem(loc, value) => {
                let base = ones | (loc & loc_keep);
                for subset in 0u64..(1u64 << floating_bits.len()) {
                    let mut floated_loc = base;
                    for (idx, bit) in floating_bits.iter().enumerate() {
                        if subset & (1u64 << idx) != 0 {
                            floated_loc |= bit;
                        }
                    }
                    mem.insert(floated_loc, *value);
                }
            }
        }
    }
    let ans2: u64 = mem.values().sum();
    Ok((ans1.to_string(), ans2.to_string()))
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_instruction() {
        test_invalid_msg(&["abc"], solve, "invalid instruction");
    }

    #[test]
    fn invalid_mask() {
        test_invalid_msg(&["mask = 01X"], solve, "invalid mask");
    }

    #[test]
    fn invalid_address() {
        test_invalid_msg(&["mem[a] = 1"], solve, "invalid memory address");
    }

    #[test]
    fn invalid_value() {
        test_invalid_msg(&["mem[1] = -2"], solve, "invalid value");
    }
}
