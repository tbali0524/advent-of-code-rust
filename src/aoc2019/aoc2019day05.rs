//! [aoc](https://adventofcode.com/2019/day/5)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 5,
        title: "Sunny with a Chance of Asteroids",
        solution: ("4511442", "12648139"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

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
    // ---------- Part 1 + 2
    let ans1 = simulate(&data, &[1])?;
    let ans2 = simulate(&data, &[5])?;
    Ok((ans1.to_string(), ans2.to_string()))
}

fn read_memory(memory: &[i64], address: i64) -> Result<i64, String> {
    let addr = usize::try_from(address)
        .map_err(|_| format!("invalid input: negative address `{address}`"))?;
    memory
        .get(addr)
        .copied()
        .ok_or_else(|| format!("invalid input: address `{addr}` is out of bounds"))
}

fn write_memory(memory: &mut [i64], address: i64, value: i64) -> Result<(), String> {
    let addr = usize::try_from(address)
        .map_err(|_| format!("invalid input: negative address `{address}`"))?;
    if addr >= memory.len() {
        return Err(format!("invalid input: address `{addr}` is out of bounds"));
    }
    memory[addr] = value;
    Ok(())
}

fn simulate(program: &[i64], inputs: &[i64]) -> Result<i64, String> {
    let mut memory = program.to_vec();
    let mut idx_input = 0usize;
    let mut output = Vec::new();
    let mut ic = 0usize;
    loop {
        if ic >= memory.len() {
            return Err("invalid input: instruction pointer is out of bounds".into());
        }
        let opcode = memory[ic] % 100;
        if opcode == 99 {
            break;
        }
        let len = match opcode {
            1 | 2 | 7 | 8 => 4,
            3 | 4 => 2,
            5 | 6 => 3,
            _ => return Err(format!("invalid input: unknown opcode `{opcode}`")),
        };
        if ic + len > memory.len() {
            return Err("invalid input: instruction is truncated".into());
        }
        let mut params = [0i64; 4];
        for i in 1..len {
            let mode = (memory[ic] / 10i64.pow((i + 1) as u32)) % 10;
            params[i] = match mode {
                0 => read_memory(&memory, memory[ic + i])?,
                1 => memory[ic + i],
                _ => return Err(format!("invalid input: unknown parameter mode `{mode}`")),
            };
        }
        let old_ic = ic;
        match opcode {
            1 => {
                let value = params[1] + params[2];
                let address = memory[ic + 3];
                write_memory(&mut memory, address, value)?;
            }
            2 => {
                let value = params[1] * params[2];
                let address = memory[ic + 3];
                write_memory(&mut memory, address, value)?;
            }
            3 => {
                let value = *inputs
                    .get(idx_input)
                    .ok_or("invalid input: not enough inputs provided")?;
                idx_input += 1;
                let address = memory[ic + 1];
                write_memory(&mut memory, address, value)?;
            }
            4 => output.push(params[1]),
            5 => {
                if params[1] != 0 {
                    ic = usize::try_from(params[2])
                        .map_err(|_| "invalid input: negative jump target".to_string())?;
                }
            }
            6 => {
                if params[1] == 0 {
                    ic = usize::try_from(params[2])
                        .map_err(|_| "invalid input: negative jump target".to_string())?;
                }
            }
            7 => {
                let value = i64::from(params[1] < params[2]);
                let address = memory[ic + 3];
                write_memory(&mut memory, address, value)?;
            }
            8 => {
                let value = i64::from(params[1] == params[2]);
                let address = memory[ic + 3];
                write_memory(&mut memory, address, value)?;
            }
            _ => return Err(format!("invalid input: unknown opcode `{opcode}`")),
        }
        if ic == old_ic {
            ic += len;
        }
    }
    let result = output.into_iter().filter(|&x| x != 0).collect::<Vec<_>>();
    if result.len() != 1 {
        return Err("invalid input: expected exactly one non-zero diagnostic output".into());
    }
    Ok(result[0])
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
    fn invalid_single_line() {
        test_invalid_msg(&["1,0", "2,0"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_integer() {
        test_invalid_msg(&["1,2,x"], solve, "input must contain only integers");
    }

    #[test]
    fn invalid_truncated_program() {
        test_invalid_msg(&["1,0"], solve, "instruction is truncated");
    }
}
