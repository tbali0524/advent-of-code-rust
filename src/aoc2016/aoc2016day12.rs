//! [aoc](https://adventofcode.com/2016/day/12)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 12,
        title: "Leonardo's Monorail",
        solution: ("318007", "9227661"),
        example_solutions: vec![("42", "42")],
        solve_method: SolveMethod::AITranslated,
    }
}

#[derive(Clone, Copy)]
enum Value {
    Register(usize),
    Immediate(i64),
}

impl Value {
    fn get(&self, registers: &[i64; 4]) -> i64 {
        match *self {
            Value::Register(idx) => registers[idx],
            Value::Immediate(value) => value,
        }
    }
}

#[derive(Clone, Copy)]
enum Instruction {
    Cpy(Value, usize),
    Inc(usize),
    Dec(usize),
    Jnz(Value, Value),
}

fn parse_register(s: &str) -> Result<usize, PuzzleError> {
    match s {
        "a" => Ok(0),
        "b" => Ok(1),
        "c" => Ok(2),
        "d" => Ok(3),
        _ => Err("invalid register")?,
    }
}

fn parse_value(s: &str) -> Result<Value, PuzzleError> {
    if let Ok(idx) = parse_register(s) {
        return Ok(Value::Register(idx));
    }
    Ok(Value::Immediate(
        s.parse::<i64>().map_err(|_| "invalid value")?,
    ))
}

fn parse_input(input: &[&str]) -> Result<Vec<Instruction>, PuzzleError> {
    let mut program = Vec::with_capacity(input.len());
    for &line in input {
        let a = line.split_whitespace().collect::<Vec<_>>();
        if a.is_empty() {
            Err("invalid instruction")?;
        }
        let instruction = match a[0] {
            "cpy" => {
                if a.len() != 3 {
                    Err("invalid instruction")?;
                }
                Instruction::Cpy(parse_value(a[1])?, parse_register(a[2])?)
            }
            "inc" => {
                if a.len() != 2 {
                    Err("invalid instruction")?;
                }
                Instruction::Inc(parse_register(a[1])?)
            }
            "dec" => {
                if a.len() != 2 {
                    Err("invalid instruction")?;
                }
                Instruction::Dec(parse_register(a[1])?)
            }
            "jnz" => {
                if a.len() != 3 {
                    Err("invalid instruction")?;
                }
                Instruction::Jnz(parse_value(a[1])?, parse_value(a[2])?)
            }
            _ => Err("invalid instruction")?,
        };
        program.push(instruction);
    }
    Ok(program)
}

fn execute(program: &[Instruction], mut registers: [i64; 4]) -> [i64; 4] {
    let mut pc = 0isize;
    while pc >= 0 && (pc as usize) < program.len() {
        match program[pc as usize] {
            Instruction::Cpy(src, dst) => {
                registers[dst] = src.get(&registers);
                pc += 1;
            }
            Instruction::Inc(reg) => {
                registers[reg] += 1;
                pc += 1;
            }
            Instruction::Dec(reg) => {
                registers[reg] -= 1;
                pc += 1;
            }
            Instruction::Jnz(condition, offset) => {
                if condition.get(&registers) != 0 {
                    pc += offset.get(&registers) as isize;
                } else {
                    pc += 1;
                }
            }
        }
    }
    registers
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let program = parse_input(input)?;
    // ---------- Part 1 + 2
    let ans1 = execute(&program, [0, 0, 0, 0])[0];
    let ans2 = execute(&program, [0, 0, 1, 0])[0];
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
        test_invalid_msg(&["nop"], solve, "invalid instruction");
    }

    #[test]
    fn invalid_register() {
        test_invalid_msg(&["inc e"], solve, "invalid register");
    }

    #[test]
    fn invalid_value() {
        test_invalid_msg(&["cpy x a"], solve, "invalid value");
    }
}
