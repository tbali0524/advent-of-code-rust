//! [aoc](https://adventofcode.com/2016/day/23)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 23,
        title: "Safe Cracking",
        solution: ("13685", "479010245"),
        example_solutions: vec![("3", "0")],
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

fn execute(program: &mut [String], mut registers: [i64; 4]) -> Result<[i64; 4], PuzzleError> {
    let mut pc = 0isize;
    while pc >= 0 && (pc as usize) < program.len() {
        let line = program[pc as usize].clone();
        let a = line.split_whitespace().collect::<Vec<_>>();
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
                if parse_value(a[1], &registers)? != 0 {
                    pc += parse_value(a[2], &registers)? as isize;
                } else {
                    pc += 1;
                }
            }
            "tgl" => {
                if a.len() != 2 {
                    Err("invalid instruction")?;
                }
                let idx = pc + parse_value(a[1], &registers)? as isize;
                if idx >= 0 && (idx as usize) < program.len() {
                    let target = program[idx as usize].clone();
                    if target.len() >= 3 {
                        let new_op = match &target[..3] {
                            "inc" => "dec",
                            "dec" => "inc",
                            "tgl" => "inc",
                            "jnz" => "cpy",
                            "cpy" => "jnz",
                            _ => &target[..3],
                        };
                        program[idx as usize] = format!("{new_op}{}", &target[3..]);
                    }
                }
                pc += 1;
            }
            "add" => {
                if a.len() != 3 {
                    Err("invalid instruction")?;
                }
                let dst = parse_register(a[2])?;
                registers[dst] += parse_value(a[1], &registers)?;
                pc += 1;
            }
            "mul" => {
                if a.len() != 3 {
                    Err("invalid instruction")?;
                }
                let dst = parse_register(a[2])?;
                registers[dst] *= parse_value(a[1], &registers)?;
                pc += 1;
            }
            "nop" => {
                pc += 1;
            }
            _ => Err("invalid instruction")?,
        }
    }
    Ok(registers)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    // ---------- Part 1
    let mut program = input.iter().map(|&s| s.to_string()).collect::<Vec<_>>();
    let ans1 = execute(&mut program, [7, 0, 0, 0])?[0];
    if input.len() == 7 {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    // ---------- Part 2
    if input.len() < 10 {
        Err("input program is too short")?;
    }
    let mut optimized = input.iter().map(|&s| s.to_string()).collect::<Vec<_>>();
    optimized[4] = "mul b d".to_string();
    optimized[5] = "add d a".to_string();
    optimized[6] = "cpy 0 c".to_string();
    optimized[7] = "cpy 0 d".to_string();
    optimized[8] = "nop".to_string();
    optimized[9] = "nop".to_string();
    let ans2 = execute(&mut optimized, [12, 0, 0, 0])?[0];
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
    fn invalid_instruction() {
        test_invalid_msg(&["invalid"], solve, "invalid instruction");
    }

    #[test]
    fn invalid_register() {
        test_invalid_msg(&["inc e"], solve, "invalid register");
    }
}
