//! [aoc](https://adventofcode.com/2021/day/24)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 24,
        title: "Arithmetic Logic Unit",
        solution: ("39999698799429", "18116121134117"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_DIGITS: usize = 14;
const LINES_PER_DIGIT: usize = 18;

fn parse_operand(line: &str, prefix: &str) -> Result<i64, crate::aoc::PuzzleError> {
    let rest = line
        .strip_prefix(prefix)
        .ok_or_else(|| format!("invalid input line `{line}`"))?;
    let value = rest
        .parse::<i64>()
        .map_err(|_| format!("invalid input line `{line}`"))?;
    Ok(value)
}

fn find_model(
    p: &[i64; MAX_DIGITS],
    q: &[i64; MAX_DIGITS],
    r: &[i64; MAX_DIGITS],
    maximize: bool,
) -> i64 {
    const TRY_LEN: usize = MAX_DIGITS / 2;
    let default_digit = if maximize { 9 } else { 1 };
    let mut try_digits = [default_digit; TRY_LEN];
    loop {
        let mut idx = 0;
        let mut w = [default_digit; MAX_DIGITS];
        let mut z = 0i64;
        let mut is_ok = true;
        for i in 0..MAX_DIGITS {
            let x1 = z % 26 + q[i];
            if x1 > 0 && x1 <= 9 {
                w[i] = x1;
            } else {
                if idx >= try_digits.len() {
                    is_ok = false;
                    break;
                }
                w[i] = try_digits[idx];
                idx += 1;
            }
            let x = if x1 != w[i] { 1 } else { 0 };
            let y = 25 * x + 1;
            let z1 = (z / p[i]) * y;
            let z2 = (w[i] + r[i]) * x;
            z = z1 + z2;
        }
        if is_ok && z == 0 {
            return w.iter().fold(0i64, |acc, &digit| acc * 10 + digit);
        }
        let mut idx = try_digits.len() - 1;
        if maximize {
            while idx > 0 && try_digits[idx] == 1 {
                idx -= 1;
            }
            try_digits[idx] -= 1;
            idx += 1;
            while idx < try_digits.len() {
                try_digits[idx] = 9;
                idx += 1;
            }
        } else {
            while idx > 0 && try_digits[idx] == 9 {
                idx -= 1;
            }
            try_digits[idx] += 1;
            idx += 1;
            while idx < try_digits.len() {
                try_digits[idx] = 1;
                idx += 1;
            }
        }
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse input
    if input.len() != LINES_PER_DIGIT * MAX_DIGITS {
        Err(format!(
            "input must have {} lines",
            LINES_PER_DIGIT * MAX_DIGITS
        ))?;
    }
    let mut p = [0i64; MAX_DIGITS];
    let mut q = [0i64; MAX_DIGITS];
    let mut r = [0i64; MAX_DIGITS];
    for i in 0..MAX_DIGITS {
        let base = i * LINES_PER_DIGIT;
        p[i] = parse_operand(input[base + 4], "div z ")?;
        q[i] = parse_operand(input[base + 5], "add x ")?;
        r[i] = parse_operand(input[base + 15], "add y ")?;
        if p[i] != 1 && p[i] != 26 {
            Err(format!("invalid input line `{}`", input[base + 4]))?;
        }
    }
    // ---------- Part 1
    let ans1 = find_model(&p, &q, &r, true);
    // ---------- Part 2
    let ans2 = find_model(&p, &q, &r, false);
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
    fn invalid_line_count() {
        test_invalid_msg(&["a"], solve, "input must have 252 lines");
    }

    #[test]
    fn invalid_line_format() {
        let mut lines = vec!["a"; LINES_PER_DIGIT * MAX_DIGITS];
        test_invalid_msg(&lines, solve, "invalid input line `a`");
        lines[4] = "div z 1";
        lines[5] = "add x x";
        test_invalid_msg(&lines, solve, "invalid input line `add x x`");
    }
}
