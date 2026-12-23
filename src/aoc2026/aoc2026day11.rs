//! [aoc](https://adventofcode.com/2026/day/11)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 11,
        title: "...",
        solution: ("0", "0"),
        example_solutions: vec![("0", "0")],
        solve_method: SolveMethod::NotSolved,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must contain only a single line")?;
    }
    // ---------- Part 1
    let ans1 = 0;
    // ---------- Part 2
    let ans2 = 0;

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
}
