//! [aoc](https://adventofcode.com/2020/day/8)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 8,
        title: "Handheld Halting",
        solution: ("1749", "515"),
        example_solutions: vec![("5", "8")],
        solve_method: SolveMethod::AITranslated,
    }
}

#[derive(Clone, Copy)]
enum Op {
    Acc,
    Jmp,
    Nop,
}

fn parse_line(line: &str) -> Result<(Op, i64), String> {
    let mut parts = line.split_whitespace();
    let op_str = parts
        .next()
        .ok_or_else(|| format!("invalid instruction `{line}`"))?;
    let arg_str = parts
        .next()
        .ok_or_else(|| format!("invalid instruction `{line}`"))?;
    if parts.next().is_some() {
        return Err(format!("invalid instruction `{line}`"));
    }
    let op = match op_str {
        "acc" => Op::Acc,
        "jmp" => Op::Jmp,
        "nop" => Op::Nop,
        _ => return Err(format!("invalid instruction `{line}`")),
    };
    let arg = arg_str
        .parse::<i64>()
        .map_err(|_| format!("invalid offset in instruction `{line}`"))?;
    Ok((op, arg))
}

fn execute(program: &[(Op, i64)]) -> (bool, i64) {
    let mut visited = vec![false; program.len()];
    let mut acc = 0i64;
    let mut pc = -1i64;
    loop {
        pc += 1;
        if pc < 0 || pc >= program.len() as i64 {
            return (false, acc);
        }
        let idx = pc as usize;
        if visited[idx] {
            return (true, acc);
        }
        visited[idx] = true;
        let (op, arg) = program[idx];
        match op {
            Op::Acc => acc += arg,
            Op::Jmp => pc += arg - 1,
            Op::Nop => {}
        }
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let program = input
        .iter()
        .map(|&line| parse_line(line))
        .collect::<Result<Vec<_>, _>>()?;
    // ---------- Part 1
    let (was_inf_loop, ans1) = execute(&program);
    if !was_inf_loop {
        return Err("Part 1 supposed to contain an infinite loop".into());
    }
    // ---------- Part 2
    let mut ans2 = 0i64;
    for i in 0..program.len() {
        let new_op = match program[i].0 {
            Op::Jmp => Op::Nop,
            Op::Nop => Op::Jmp,
            Op::Acc => continue,
        };
        let mut mod_program = program.clone();
        mod_program[i].0 = new_op;
        let (was_inf_loop, acc) = execute(&mod_program);
        if !was_inf_loop {
            ans2 = acc;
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
    fn example1() {
        test_case(metadata, solve, 1);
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
        test_invalid_msg(&["foo +1"], solve, "invalid instruction");
    }

    #[test]
    fn invalid_offset() {
        test_invalid_msg(&["acc x"], solve, "invalid offset");
    }
}
