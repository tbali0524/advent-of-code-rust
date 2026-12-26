//! [aoc](https://adventofcode.com/2016/day/25)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashSet;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 25,
        title: "Clock Signal",
        solution: ("192", "0"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_register(s: &str) -> Result<usize, PuzzleError> {
    match s {
        "a" => Ok(0),
        "b" => Ok(1),
        "c" => Ok(2),
        "d" => Ok(3),
        _ => Err("invalid register".into()),
    }
}

fn parse_value(s: &str, registers: &[i64; 4]) -> Result<i64, PuzzleError> {
    match s {
        "a" => Ok(registers[0]),
        "b" => Ok(registers[1]),
        "c" => Ok(registers[2]),
        "d" => Ok(registers[3]),
        _ => s.parse::<i64>().map_err(|_| "invalid value".into()),
    }
}

fn execute(instructions: &[&str], a_register: i64) -> Result<bool, PuzzleError> {
    let mut registers = [a_register, 0, 0, 0];
    let mut output_len = 0usize;
    let mut visited: HashSet<(isize, [i64; 4], usize)> = HashSet::new();
    let mut pc = 0isize;
    while pc >= 0 && (pc as usize) < instructions.len() {
        let a = instructions[pc as usize]
            .split_whitespace()
            .collect::<Vec<_>>();
        if a.is_empty() {
            Err("invalid instruction")?;
        }
        match a[0] {
            "cpy" => {
                if a.len() != 3 {
                    Err("invalid instruction")?;
                }
                let dst = parse_register(a[2])?;
                registers[dst] = parse_value(a[1], &registers)?;
                pc += 1;
            }
            "inc" => {
                if a.len() != 2 {
                    Err("invalid instruction")?;
                }
                registers[parse_register(a[1])?] += 1;
                pc += 1;
            }
            "dec" => {
                if a.len() != 2 {
                    Err("invalid instruction")?;
                }
                registers[parse_register(a[1])?] -= 1;
                pc += 1;
            }
            "jnz" => {
                if a.len() != 3 {
                    Err("invalid instruction")?;
                }
                let condition = parse_value(a[1], &registers)?;
                let offset = parse_value(a[2], &registers)?;
                if condition != 0 {
                    pc += offset as isize;
                } else {
                    pc += 1;
                }
            }
            "out" => {
                if a.len() != 2 {
                    Err("invalid instruction")?;
                }
                let value = parse_value(a[1], &registers)?;
                if value != (output_len % 2) as i64 {
                    return Ok(false);
                }
                output_len += 1;
                if !visited.insert((pc, registers, output_len % 2)) {
                    return Ok(true);
                }
                pc += 1;
            }
            _ => Err("invalid instruction")?,
        }
    }
    Ok(false)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    // ---------- Part 1
    let mut ans1 = 1i64;
    while !execute(input, ans1)? {
        ans1 += 1;
    }
    // ---------- Part 2 (no part 2 in this puzzle)
    let ans2 = 0;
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
    fn invalid_instruction() {
        test_invalid_msg(&["invalid"], solve, "invalid instruction");
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }
}
