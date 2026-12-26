//! [aoc](https://adventofcode.com/2022/day/5)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 5,
        title: "Supply Stacks",
        solution: ("NTWZZWHFV", "BRZGFVBTJ"),
        example_solutions: vec![("CMZ", "MCD")],
        solve_method: SolveMethod::AITranslated,
    }
}

struct Instruction {
    qty: usize,
    from: usize,
    to: usize,
}

fn parse_stacks_and_instructions(
    input: PuzzleInput,
) -> Result<(Vec<Vec<u8>>, Vec<Instruction>), String> {
    let empty_idx = input
        .iter()
        .position(|&line| line.is_empty())
        .ok_or("input must contain a blank line between stacks and moves")?;
    if empty_idx < 2 {
        return Err(
            "input must contain at least a stack row and a stack label line before the blank line"
                .into(),
        );
    }
    let count_stacks = (input[empty_idx - 1].len() + 2) / 4;
    if count_stacks == 0 {
        return Err("input must describe at least one stack".into());
    }
    let mut stacks = vec![Vec::new(); count_stacks];
    for row_idx in (0..empty_idx - 1).rev() {
        let line = input[row_idx];
        let bytes = line.as_bytes();
        for (idx_stack, stack) in stacks.iter_mut().enumerate() {
            let pos = idx_stack * 4 + 1;
            if let Some(&c) = bytes.get(pos) {
                if c == b' ' {
                    continue;
                }
                if !c.is_ascii_uppercase() {
                    return Err(format!(
                        "crate label must be an uppercase ASCII letter, found `{}` on line {}",
                        c as char,
                        row_idx + 1
                    ));
                }
                stack.push(c);
            }
        }
    }
    let mut instructions = Vec::new();
    for (idx, &line) in input.iter().enumerate().skip(empty_idx + 1) {
        let rest = line
            .strip_prefix("move ")
            .ok_or_else(|| format!("move instruction must start with `move `, found `{line}`"))?;
        let (qty_s, rest) = rest
            .split_once(" from ")
            .ok_or_else(|| format!("move instruction must contain ` from `, found `{line}`"))?;
        let (from_s, to_s) = rest
            .split_once(" to ")
            .ok_or_else(|| format!("move instruction must contain ` to `, found `{line}`"))?;
        let qty = qty_s.parse::<usize>().map_err(|_| {
            format!(
                "move quantity must be a positive integer, found `{qty_s}` on line {}",
                idx + 1
            )
        })?;
        let from = from_s.parse::<usize>().map_err(|_| {
            format!(
                "source stack must be an integer, found `{from_s}` on line {}",
                idx + 1
            )
        })?;
        let to = to_s.parse::<usize>().map_err(|_| {
            format!(
                "target stack must be an integer, found `{to_s}` on line {}",
                idx + 1
            )
        })?;
        if qty == 0 {
            return Err(format!(
                "move quantity must be positive on line {}",
                idx + 1
            ));
        }
        if from == 0 || from > count_stacks || to == 0 || to > count_stacks || from == to {
            return Err(format!(
                "move instruction has invalid stack indices on line {}",
                idx + 1
            ));
        }
        instructions.push(Instruction {
            qty,
            from: from - 1,
            to: to - 1,
        });
    }
    Ok((stacks, instructions))
}

fn run(
    start_stacks: &[Vec<u8>],
    instructions: &[Instruction],
    reverse_moved: bool,
) -> Result<Vec<u8>, String> {
    let mut stacks = start_stacks.to_vec();
    for instr in instructions {
        if instr.qty > stacks[instr.from].len() {
            return Err(format!(
                "cannot move {} crates from a stack containing only {} crates",
                instr.qty,
                stacks[instr.from].len()
            ));
        }
        let split_idx = stacks[instr.from].len() - instr.qty;
        let moved = stacks[instr.from].split_off(split_idx);
        if reverse_moved {
            stacks[instr.to].extend(moved.iter().rev());
        } else {
            stacks[instr.to].extend(moved);
        }
    }
    let mut tops = Vec::with_capacity(stacks.len());
    for stack in &stacks {
        if let Some(&c) = stack.last() {
            tops.push(c);
        }
    }
    Ok(tops)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let (start_stacks, instructions) = parse_stacks_and_instructions(input)?;
    // ---------- Part 1
    let tops1 = run(&start_stacks, &instructions, true)?;
    let ans1 =
        String::from_utf8(tops1).map_err(|_| "crate labels must be ASCII letters".to_string())?;
    // ---------- Part 2
    let tops2 = run(&start_stacks, &instructions, false)?;
    let ans2 =
        String::from_utf8(tops2).map_err(|_| "crate labels must be ASCII letters".to_string())?;
    Ok((ans1, ans2))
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
    fn invalid_missing_blank_line() {
        test_invalid_msg(
            &["    [D]", " 1", "move 1 from 1 to 1"],
            solve,
            "input must contain a blank line",
        );
    }

    #[test]
    fn invalid_instruction_prefix() {
        test_invalid_msg(
            &["    [D]", " 1", "", "take 1 from 1 to 1"],
            solve,
            "move instruction must start with `move `",
        );
    }

    #[test]
    fn invalid_stack_indices() {
        test_invalid_msg(
            &["    [D]", " 1", "", "move 1 from 1 to 2"],
            solve,
            "invalid stack indices",
        );
    }

    #[test]
    fn invalid_quantity_zero() {
        test_invalid_msg(
            &["[D]", " 1   2", "", "move 0 from 1 to 2"],
            solve,
            "move quantity must be positive",
        );
    }

    #[test]
    fn invalid_move_too_many() {
        test_invalid_msg(
            &["[D]    ", " 1   2", "", "move 2 from 1 to 2"],
            solve,
            "cannot move 2 crates from a stack containing only 1 crates",
        );
    }
}
