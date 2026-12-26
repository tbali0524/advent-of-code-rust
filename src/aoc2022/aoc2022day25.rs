//! [aoc](https://adventofcode.com/2022/day/25)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 25,
        title: "Full of Hot Air",
        solution: ("20==1==12=0111=2--20", "0"),
        example_solutions: vec![("2=-1=0", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const BASE: i64 = 5;
const DIGITS: [char; 5] = ['=', '-', '0', '1', '2'];

fn from_snafu(s: &str) -> Result<i64, String> {
    if s.is_empty() {
        return Err("SNAFU number must not be empty".to_string());
    }
    let mut ans: i64 = 0;
    let mut base: i64 = 1;
    for c in s.chars().rev() {
        let digit = match c {
            '=' => -2,
            '-' => -1,
            '0' => 0,
            '1' => 1,
            '2' => 2,
            _ => {
                return Err(format!(
                    "SNAFU digits must be one of `=`, `-`, `0`, `1`, `2`, found `{c}`"
                ));
            }
        };
        let add = base
            .checked_mul(digit)
            .ok_or_else(|| "SNAFU number is too large".to_string())?;
        ans = ans
            .checked_add(add)
            .ok_or_else(|| "SNAFU number is too large".to_string())?;
        base = base
            .checked_mul(BASE)
            .ok_or_else(|| "SNAFU number is too large".to_string())?;
    }
    Ok(ans)
}

fn to_snafu(n: i64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut v = i128::from(n).abs();
    let mut digits = Vec::new();
    let half_base = (i128::from(BASE) - 1) / 2;
    while v != 0 {
        let r = ((v + half_base) % i128::from(BASE)) as usize;
        digits.push(DIGITS[r]);
        if (r as i128) < half_base {
            v += i128::from(BASE);
        }
        v /= i128::from(BASE);
    }
    if n < 0 {
        for d in &mut digits {
            *d = match *d {
                '=' => '2',
                '-' => '1',
                '0' => '0',
                '1' => '-',
                '2' => '=',
                _ => unreachable!(),
            };
        }
    }
    digits.reverse();
    digits.into_iter().collect()
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut total: i64 = 0;
    for &line in input {
        let value = from_snafu(line)?;
        total = total
            .checked_add(value)
            .ok_or("sum of SNAFU numbers is too large")?;
    }
    // ---------- Part 1
    let ans1 = to_snafu(total);
    // ---------- Part 2 is not part of this puzzle
    Ok((ans1, "0".to_string()))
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
    fn invalid_empty_line() {
        test_invalid_msg(&["1", ""], solve, "SNAFU number must not be empty");
    }

    #[test]
    fn invalid_digit() {
        test_invalid_msg(&["12x"], solve, "SNAFU digits must be one of");
    }
}
