//! [aoc](https://adventofcode.com/2020/day/15)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 15,
        title: "Rambunctious Recitation",
        solution: ("662", "37312"),
        example_solutions: vec![("436", "175594"), ("1", "2578")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX1: usize = 2020;
const MAX2: usize = 30_000_000;
const UNSEEN: u32 = u32::MAX;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    if input[0].is_empty() {
        Err("input must contain at least one number")?;
    }
    let numbers = input[0]
        .split(',')
        .map(|part| {
            part.parse::<usize>().map_err(|_| {
                format!(
                    "input must contain only comma-separated non-negative integers, found `{part}`"
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if numbers.len() >= MAX2 {
        Err("too many starting numbers")?;
    }
    if numbers.iter().any(|&n| n >= MAX2) {
        Err("starting numbers must be below 30000000")?;
    }
    // ---------- Part 1 + 2
    let mut last_seen = vec![UNSEEN; MAX2];
    for (idx, &value) in numbers.iter().enumerate() {
        last_seen[value] = idx as u32;
    }
    let mut prev = numbers[numbers.len() - 1];
    let mut next = prev;
    let mut ans1 = 0usize;
    for i in numbers.len()..MAX2 {
        if i == MAX1 {
            ans1 = next;
        }
        let last = last_seen[prev];
        next = if last == UNSEEN {
            0
        } else {
            i - 1 - last as usize
        };
        last_seen[prev] = (i - 1) as u32;
        prev = next;
    }
    let ans2 = prev;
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(&["0,3,6", "1,3,2"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[""], solve, "input must contain at least one number");
    }

    #[test]
    fn invalid_integers() {
        test_invalid_msg(
            &["0,3,x"],
            solve,
            "input must contain only comma-separated non-negative integers",
        );
    }

    #[test]
    fn invalid_negative() {
        test_invalid_msg(
            &["0,-3,6"],
            solve,
            "input must contain only comma-separated non-negative integers",
        );
    }
}
