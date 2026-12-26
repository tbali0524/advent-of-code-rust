//! [aoc](https://adventofcode.com/2019/day/2)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 2,
        title: "1202 Program Alarm",
        solution: ("3085697", "9425"),
        example_solutions: vec![("3500", "0"), ("30", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const TARGET_PART2: i64 = 19690720;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let line = input[0];
    let data = line
        .split(',')
        .map(|token| {
            token
                .parse::<i64>()
                .map_err(|_| format!("input must contain only integers, found `{token}`"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if data.is_empty() {
        Err("input must not be empty")?;
    }
    // ---------- Part 1
    let mut memory = data.clone();
    if data.len() > 12 {
        memory[1] = 12;
        memory[2] = 2;
    }
    let ans1 = simulate(&mut memory)?;
    // ---------- Part 2
    let mut ans2 = 0i64;
    if data.len() <= 12 {
        return Ok((ans1.to_string(), ans2.to_string()));
    }
    'outer: for noun in 0..100 {
        for verb in 0..100 {
            let mut memory = data.clone();
            memory[1] = noun;
            memory[2] = verb;
            if simulate(&mut memory)? == TARGET_PART2 {
                ans2 = 100 * noun + verb;
                break 'outer;
            }
        }
    }
    Ok((ans1.to_string(), ans2.to_string()))
}

fn read_address(memory: &[i64], value: i64) -> Result<usize, String> {
    let address =
        usize::try_from(value).map_err(|_| format!("invalid input: negative address `{value}`"))?;
    if address >= memory.len() {
        return Err(format!(
            "invalid input: address `{address}` is out of bounds"
        ));
    }
    Ok(address)
}

fn simulate(memory: &mut [i64]) -> Result<i64, String> {
    let mut ic = 0usize;
    loop {
        if ic >= memory.len() {
            return Err("invalid input: instruction pointer is out of bounds".into());
        }
        let opcode = memory[ic];
        if opcode == 99 {
            break;
        }
        if ic + 3 >= memory.len() {
            return Err("invalid input: instruction is truncated".into());
        }
        let param1 = read_address(memory, memory[ic + 1])?;
        let param2 = read_address(memory, memory[ic + 2])?;
        let param3 = read_address(memory, memory[ic + 3])?;
        let value = match opcode {
            1 => memory[param1] + memory[param2],
            2 => memory[param1] * memory[param2],
            _ => return Err(format!("invalid input: unknown opcode `{opcode}`")),
        };
        memory[param3] = value;
        ic += 4;
    }
    Ok(memory[0])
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
    fn invalid_single_line() {
        test_invalid_msg(&["1,2", "3,4"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_integer() {
        test_invalid_msg(&["1,2,x"], solve, "input must contain only integers");
    }

    #[test]
    fn invalid_opcode() {
        test_invalid_msg(&["3,0,0,0,99"], solve, "unknown opcode");
    }
}
