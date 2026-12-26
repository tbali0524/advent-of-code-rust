//! [aoc](https://adventofcode.com/2018/day/21)

use std::collections::HashSet;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 21,
        title: "Chronal Conversion",
        solution: ("3941014", "13775890"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

#[derive(Clone, Copy)]
struct Instruction {
    a: i64,
    b: i64,
}

fn parse_register(s: &str, line: &str) -> Result<usize, String> {
    let value = s
        .parse::<usize>()
        .map_err(|_| format!("register index must be an integer from 0 to 5, found `{line}`"))?;
    if value >= 6 {
        return Err(format!(
            "register index must be between 0 and 5, found `{line}`"
        ));
    }
    Ok(value)
}

fn parse_instruction(line: &str) -> Result<Instruction, String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 4 {
        return Err(format!(
            "instruction must have 4 fields (`opcode a b c`), found `{line}`"
        ));
    }
    let opcode = parts[0];
    let a = parts[1]
        .parse::<i64>()
        .map_err(|_| format!("instruction operands must be integers, found `{line}`"))?;
    let b = parts[2]
        .parse::<i64>()
        .map_err(|_| format!("instruction operands must be integers, found `{line}`"))?;
    parse_register(parts[3], line)?;
    let check_register = |value: i64| -> Result<(), String> {
        if (0..6).contains(&value) {
            Ok(())
        } else {
            Err(format!(
                "register index must be between 0 and 5, found `{line}`"
            ))
        }
    };
    match opcode {
        "addr" | "mulr" | "banr" | "borr" | "gtrr" | "eqrr" => {
            check_register(a)?;
            check_register(b)?;
        }
        "addi" | "muli" | "bani" | "bori" | "gtri" | "eqri" | "setr" => {
            check_register(a)?;
        }
        "gtir" | "eqir" => {
            check_register(b)?;
        }
        "seti" => {}
        _ => return Err(format!("unknown opcode `{opcode}`, found `{line}`")),
    }
    Ok(Instruction { a, b })
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let first_line = input[0];
    let ip_str = first_line
        .strip_prefix("#ip ")
        .ok_or("first line must be `#ip N`")?;
    let ip_reg = ip_str
        .parse::<usize>()
        .map_err(|_| "first line must be `#ip N`")?;
    if ip_reg >= 6 {
        Err("instruction pointer register must be between 0 and 5")?;
    }
    let mut instructions = Vec::with_capacity(input.len().saturating_sub(1));
    for &line in &input[1..] {
        instructions.push(parse_instruction(line)?);
    }
    if instructions.len() < 12 {
        Err("input must contain at least 12 instructions")?;
    }
    // ---------- Part 1 + 2
    let c1 = instructions[7].a;
    let c2 = instructions[11].b;
    if c1 < 0 || c2 < 0 {
        Err("program constants must be non-negative")?;
    }
    let c1 = c1 as u64;
    let c2 = c2 as u64;
    const MASK: u64 = 0xFF_FFFF;
    let mut memo = HashSet::new();
    let mut prev = 0u64;
    let mut ans1 = None;
    let ans2;
    loop {
        let mut r5 = c1;
        let mut r4 = prev | 0x10000;
        for _ in 0..3 {
            let sum = (u128::from(r5) + u128::from(r4 & 0xFF)) & u128::from(MASK);
            r5 = ((sum * u128::from(c2)) & u128::from(MASK)) as u64;
            r4 >>= 8;
        }
        if ans1.is_none() {
            ans1 = Some(r5);
        }
        if memo.contains(&r5) {
            ans2 = prev;
            break;
        }
        memo.insert(r5);
        prev = r5;
    }
    let ans1 = ans1.unwrap_or_default();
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_ip_line() {
        test_invalid_msg(&["#ip x"], solve, "first line must be `#ip N`");
    }

    #[test]
    fn invalid_ip_register() {
        test_invalid_msg(
            &["#ip 6"],
            solve,
            "instruction pointer register must be between 0 and 5",
        );
    }

    #[test]
    fn invalid_instruction() {
        test_invalid_msg(&["#ip 0", "addx 1 2 3"], solve, "unknown opcode `addx`");
    }

    #[test]
    fn invalid_register() {
        test_invalid_msg(
            &["#ip 0", "seti 1 2 6"],
            solve,
            "register index must be between 0 and 5",
        );
    }

    #[test]
    fn invalid_too_few_instructions() {
        test_invalid_msg(
            &["#ip 0", "seti 0 0 0"],
            solve,
            "input must contain at least 12 instructions",
        );
    }
}
