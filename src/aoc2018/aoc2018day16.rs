//! [aoc](https://adventofcode.com/2018/day/16)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 16,
        title: "Chronal Classification",
        solution: ("605", "653"),
        example_solutions: vec![("1", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_OPCODE: usize = 16;

fn parse_registers(line: &str, prefix: &str, line_no: usize) -> Result<[i64; 4], PuzzleError> {
    let inner = line
        .strip_prefix(prefix)
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| format!("invalid register line at line {}", line_no + 1))?;
    let values = inner
        .split(", ")
        .map(|token| {
            token
                .parse::<i64>()
                .map_err(|_| format!("invalid integer `{token}` at line {}", line_no + 1))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if values.len() != 4 {
        Err(format!(
            "register line must contain exactly 4 integers at line {}",
            line_no + 1
        ))?;
    }
    Ok([values[0], values[1], values[2], values[3]])
}

fn parse_instruction(line: &str, line_no: usize) -> Result<[i64; 4], PuzzleError> {
    let tokens = line.split(' ').collect::<Vec<_>>();
    if tokens.len() != 4 {
        Err(format!(
            "instruction must contain exactly 4 integers at line {}",
            line_no + 1
        ))?;
    }
    let mut instruction = [0i64; 4];
    for (idx, token) in tokens.iter().enumerate() {
        instruction[idx] = token
            .parse::<i64>()
            .map_err(|_| format!("invalid integer `{token}` at line {}", line_no + 1))?;
    }
    if !(0..MAX_OPCODE as i64).contains(&instruction[0]) {
        Err(format!(
            "opcode must be between 0 and 15 at line {}",
            line_no + 1
        ))?;
    }
    if !(0..4).contains(&instruction[3]) {
        Err(format!(
            "destination register must be between 0 and 3 at line {}",
            line_no + 1
        ))?;
    }
    Ok(instruction)
}

fn register_value(regs: &[i64; 4], index: i64) -> i64 {
    if (0..4).contains(&index) {
        regs[index as usize]
    } else {
        0
    }
}

fn execute(opcode: usize, instruction: [i64; 4], regs: [i64; 4]) -> [i64; 4] {
    let mut next = regs;
    let a = instruction[1];
    let b = instruction[2];
    let value = match opcode {
        // addr
        0 => register_value(&regs, a) + register_value(&regs, b),
        // addi
        1 => register_value(&regs, a) + b,
        // mulr
        2 => register_value(&regs, a) * register_value(&regs, b),
        // muli
        3 => register_value(&regs, a) * b,
        // banr
        4 => register_value(&regs, a) & register_value(&regs, b),
        // bani
        5 => register_value(&regs, a) & b,
        // borr
        6 => register_value(&regs, a) | register_value(&regs, b),
        // bori
        7 => register_value(&regs, a) | b,
        // setr
        8 => register_value(&regs, a),
        // seti
        9 => a,
        // gtir
        10 => (a > register_value(&regs, b)) as i64,
        // gtri
        11 => (register_value(&regs, a) > b) as i64,
        // gtrr
        12 => (register_value(&regs, a) > register_value(&regs, b)) as i64,
        // eqir
        13 => (a == register_value(&regs, b)) as i64,
        // eqri
        14 => (register_value(&regs, a) == b) as i64,
        // eqrr
        15 => (register_value(&regs, a) == register_value(&regs, b)) as i64,
        _ => unreachable!(),
    };
    next[instruction[3] as usize] = value;
    next
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut sample_befores = Vec::new();
    let mut sample_instructions = Vec::new();
    let mut sample_afters = Vec::new();
    let mut instructions = Vec::new();
    let mut i = 0;
    while i < input.len() && !input[i].is_empty() {
        if i + 2 >= input.len() {
            Err(format!("incomplete sample at line {}", i + 1))?;
        }
        let before = parse_registers(input[i], "Before: [", i)?;
        let instruction = parse_instruction(input[i + 1], i + 1)?;
        let after = parse_registers(input[i + 2], "After:  [", i + 2)?;
        if i + 3 >= input.len() || !input[i + 3].is_empty() {
            Err(format!(
                "sample at line {} must be followed by an empty line",
                i + 1
            ))?;
        }
        sample_befores.push(before);
        sample_instructions.push(instruction);
        sample_afters.push(after);
        i += 4;
    }
    while i < input.len() && input[i].is_empty() {
        i += 1;
    }
    while i < input.len() {
        if input[i].is_empty() {
            Err(format!("program line {} must not be empty", i + 1))?;
        }
        instructions.push(parse_instruction(input[i], i)?);
        i += 1;
    }
    if instructions.is_empty() {
        Err("input must contain program instructions")?;
    }
    // ---------- Part 1
    let mut ans1 = 0usize;
    // bitmask for each opcode in sample input: bit x == 1 iff opcode #x is possible
    let mut possible_masks = [(1u32 << MAX_OPCODE) - 1; MAX_OPCODE];
    for idx in 0..sample_instructions.len() {
        let instruction = sample_instructions[idx];
        let before = sample_befores[idx];
        let after = sample_afters[idx];
        let mut count_ok = 0;
        let mut possible_mask = 0u32;
        for opcode in 0..MAX_OPCODE {
            if execute(opcode, instruction, before) == after {
                count_ok += 1;
                possible_mask |= 1 << opcode;
            }
        }
        possible_masks[instruction[0] as usize] &= possible_mask;
        if count_ok >= 3 {
            ans1 += 1;
        }
    }
    // early exit for example input
    if sample_instructions.len() <= 1 {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    // ---------- Part 2
    let mut matchings = [None::<usize>; MAX_OPCODE];
    let mut matched_count = 0;
    while matched_count < MAX_OPCODE {
        let mut changed = false;
        for opcode in 0..MAX_OPCODE {
            if matchings[opcode].is_some() {
                continue;
            }
            if possible_masks[opcode].count_ones() != 1 {
                continue;
            }
            let real_opcode = possible_masks[opcode].trailing_zeros() as usize;
            matchings[opcode] = Some(real_opcode);
            matched_count += 1;
            for mask in &mut possible_masks {
                *mask &= !(1u32 << real_opcode);
            }
            changed = true;
        }
        if !changed {
            Err("could not determine unique opcode mapping")?;
        }
    }
    let mut regs = [0i64; 4];
    for &instruction in &instructions {
        let real_opcode = matchings[instruction[0] as usize]
            .ok_or("could not determine unique opcode mapping")?;
        regs = execute(real_opcode, instruction, regs);
    }
    let ans2 = regs[0];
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_register_line() {
        test_invalid_msg(
            &["Before: [1, 2, 3]", "0 0 0 0", "After:  [1, 2, 3, 4]", ""],
            solve,
            "register line must contain exactly 4 integers",
        );
    }

    #[test]
    fn invalid_instruction_line() {
        test_invalid_msg(
            &["", "0 0 0"],
            solve,
            "instruction must contain exactly 4 integers",
        );
    }

    #[test]
    fn invalid_opcode() {
        test_invalid_msg(&["", "16 0 0 0"], solve, "opcode must be between 0 and 15");
    }
}
