//! [aoc](https://adventofcode.com/2019/day/4)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 4,
        title: "Secure Container",
        solution: ("1864", "1258"),
        example_solutions: vec![("1", "1")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let line = input[0];
    let parts = line.split('-').collect::<Vec<_>>();
    if parts.len() != 2 {
        Err("input must be a range `low-high`")?;
    }
    let low = parts[0]
        .parse::<u32>()
        .map_err(|_| format!("invalid range start `{}`", parts[0]))?;
    let high = parts[1]
        .parse::<u32>()
        .map_err(|_| format!("invalid range end `{}`", parts[1]))?;
    if low > high {
        Err("range start must not exceed range end")?;
    }
    // ---------- Part 1 + 2
    let mut ans1 = 0u64;
    let mut ans2 = 0u64;
    for candidate in low..=high {
        let digits = candidate.to_string().into_bytes();
        let mut has_decrease = false;
        let mut has_double = false;
        let mut has_true_double = false;
        for j in 1..digits.len() {
            if digits[j] < digits[j - 1] {
                has_decrease = true;
                break;
            }
            if digits[j] == digits[j - 1] {
                has_double = true;
                if (j == 1 || digits[j] != digits[j - 2])
                    && (j == digits.len() - 1 || digits[j] != digits[j + 1])
                {
                    has_true_double = true;
                }
            }
        }
        if has_double && !has_decrease {
            ans1 += 1;
            if has_true_double {
                ans2 += 1;
            }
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
    fn invalid_single_line() {
        test_invalid_msg(&["1-2", "3-4"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_range_format() {
        test_invalid_msg(&["111122"], solve, "input must be a range");
    }

    #[test]
    fn invalid_range_value() {
        test_invalid_msg(&["a-b"], solve, "invalid range start");
    }

    #[test]
    fn invalid_range_order() {
        test_invalid_msg(&["20-10"], solve, "range start must not exceed range end");
    }
}
