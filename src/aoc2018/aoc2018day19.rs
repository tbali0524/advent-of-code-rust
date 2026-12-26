//! [aoc](https://adventofcode.com/2018/day/19)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 19,
        title: "Go With The Flow",
        solution: ("2106", "23021280"),
        example_solutions: vec![("6", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

#[derive(Clone, Copy)]
enum Op {
    Addr,
    Addi,
    Mulr,
    Muli,
    Banr,
    Bani,
    Borr,
    Bori,
    Setr,
    Seti,
    Gtir,
    Gtri,
    Gtrr,
    Eqir,
    Eqri,
    Eqrr,
}

impl Op {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "addr" => Some(Self::Addr),
            "addi" => Some(Self::Addi),
            "mulr" => Some(Self::Mulr),
            "muli" => Some(Self::Muli),
            "banr" => Some(Self::Banr),
            "bani" => Some(Self::Bani),
            "borr" => Some(Self::Borr),
            "bori" => Some(Self::Bori),
            "setr" => Some(Self::Setr),
            "seti" => Some(Self::Seti),
            "gtir" => Some(Self::Gtir),
            "gtri" => Some(Self::Gtri),
            "gtrr" => Some(Self::Gtrr),
            "eqir" => Some(Self::Eqir),
            "eqri" => Some(Self::Eqri),
            "eqrr" => Some(Self::Eqrr),
            _ => None,
        }
    }

    fn a_is_register(self) -> bool {
        !matches!(self, Self::Seti | Self::Gtir | Self::Eqir)
    }

    fn b_is_register(self) -> bool {
        matches!(
            self,
            Self::Addr
                | Self::Mulr
                | Self::Banr
                | Self::Borr
                | Self::Gtir
                | Self::Gtrr
                | Self::Eqir
                | Self::Eqrr
        )
    }
}

struct Instruction {
    op: Op,
    a: i64,
    b: i64,
    c: usize,
}

fn execute(instr: &Instruction, regs: &mut [i64; 6]) {
    let a = instr.a;
    let b = instr.b;
    let value = match instr.op {
        Op::Addr => regs[a as usize] + regs[b as usize],
        Op::Addi => regs[a as usize] + b,
        Op::Mulr => regs[a as usize] * regs[b as usize],
        Op::Muli => regs[a as usize] * b,
        Op::Banr => regs[a as usize] & regs[b as usize],
        Op::Bani => regs[a as usize] & b,
        Op::Borr => regs[a as usize] | regs[b as usize],
        Op::Bori => regs[a as usize] | b,
        Op::Setr => regs[a as usize],
        Op::Seti => a,
        Op::Gtir => {
            if a > regs[b as usize] {
                1
            } else {
                0
            }
        }
        Op::Gtri => {
            if regs[a as usize] > b {
                1
            } else {
                0
            }
        }
        Op::Gtrr => {
            if regs[a as usize] > regs[b as usize] {
                1
            } else {
                0
            }
        }
        Op::Eqir => {
            if a == regs[b as usize] {
                1
            } else {
                0
            }
        }
        Op::Eqri => {
            if regs[a as usize] == b {
                1
            } else {
                0
            }
        }
        Op::Eqrr => {
            if regs[a as usize] == regs[b as usize] {
                1
            } else {
                0
            }
        }
    };
    regs[instr.c] = value;
}

fn sum_divisors(n: i128) -> i128 {
    if n <= 0 {
        return 0;
    }
    let mut sum = 0;
    let mut i = 1i128;
    while i * i <= n {
        if n % i == 0 {
            sum += i;
            let other = n / i;
            if other != i {
                sum += other;
            }
        }
        i += 1;
    }
    sum
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let ip_str = input[0]
        .strip_prefix("#ip ")
        .ok_or("first line must start with `#ip `")?;
    let ip_reg: usize = ip_str
        .trim()
        .parse()
        .map_err(|_| "instruction pointer must be an integer")?;
    if ip_reg >= 6 {
        Err("instruction pointer must be a register between 0 and 5")?;
    }
    if input.len() < 2 {
        Err("input must contain at least one instruction")?;
    }
    let mut instructions = Vec::with_capacity(input.len() - 1);
    for &line in &input[1..] {
        let parts = line.split_whitespace().collect::<Vec<_>>();
        if parts.len() != 4 {
            Err(format!("invalid instruction: `{line}`"))?;
        }
        let op = Op::parse(parts[0])
            .ok_or_else(|| format!("invalid opcode `{}` in instruction: `{line}`", parts[0]))?;
        let a: i64 = parts[1]
            .parse()
            .map_err(|_| format!("invalid instruction: `{line}`"))?;
        let b: i64 = parts[2]
            .parse()
            .map_err(|_| format!("invalid instruction: `{line}`"))?;
        let c: i64 = parts[3]
            .parse()
            .map_err(|_| format!("invalid instruction: `{line}`"))?;
        if !(0..6).contains(&c) {
            Err(format!("invalid register index in instruction: `{line}`"))?;
        }
        if op.a_is_register() && !(0..6).contains(&a) {
            Err(format!("invalid register index in instruction: `{line}`"))?;
        }
        if op.b_is_register() && !(0..6).contains(&b) {
            Err(format!("invalid register index in instruction: `{line}`"))?;
        }
        instructions.push(Instruction {
            op,
            a,
            b,
            c: c as usize,
        });
    }
    if instructions.len() != 7 && instructions.len() < 32 {
        Err("unsupported instruction count")?;
    }
    // ---------- Part 1
    if instructions.len() == 7 {
        // Example input: directly simulate the program.
        let mut regs = [0i64; 6];
        let mut ip = 0i64;
        loop {
            if ip < 0 || ip as usize >= instructions.len() {
                break;
            }
            regs[ip_reg] = ip;
            execute(&instructions[ip as usize], &mut regs);
            ip = regs[ip_reg] + 1;
        }
        return Ok((regs[0].to_string(), "0".to_string()));
    }
    // The assembly code in the puzzle input calculates the sum of divisors
    // of a target value derived from specific instruction arguments.
    let base = i128::from(instructions[17].b);
    let target1 = base * base * 19 * i128::from(instructions[20].b)
        + (i128::from(instructions[21].b) * 22 + i128::from(instructions[23].b));
    let ans1 = sum_divisors(target1);
    // ---------- Part 2
    let target2 = target1 + (27 * 28 + 29) * 30 * i128::from(instructions[31].b) * 32;
    let ans2 = sum_divisors(target2);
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
    fn invalid_ip_prefix() {
        test_invalid_msg(
            &["#foo 0", "seti 0 0 1"],
            solve,
            "first line must start with `#ip `",
        );
    }

    #[test]
    fn invalid_ip_register() {
        test_invalid_msg(
            &["#ip 9", "seti 0 0 1"],
            solve,
            "instruction pointer must be a register between 0 and 5",
        );
    }

    #[test]
    fn invalid_instruction() {
        test_invalid_msg(&["#ip 0", "addi 0 1"], solve, "invalid instruction");
    }

    #[test]
    fn invalid_opcode() {
        test_invalid_msg(&["#ip 0", "nope 0 1 2"], solve, "invalid opcode");
    }

    #[test]
    fn invalid_register_index() {
        test_invalid_msg(&["#ip 0", "addi 6 1 2"], solve, "invalid register index");
    }

    #[test]
    fn invalid_instruction_count() {
        test_invalid_msg(
            &["#ip 0", "seti 0 0 1"],
            solve,
            "unsupported instruction count",
        );
    }
}
