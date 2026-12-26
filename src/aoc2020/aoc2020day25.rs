//! [aoc](https://adventofcode.com/2020/day/25)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const SUBJECT_NUMBER: u64 = 7;
const MODULUS: u64 = 20201227;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 25,
        title: "Combo Breaker",
        solution: ("11707042", "0"),
        example_solutions: vec![("14897079", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 2 {
        return Err("Invalid input".into());
    }
    let card_public_key = input[0]
        .trim()
        .parse::<u64>()
        .map_err(|_| "Invalid input")?;
    let door_public_key = input[1]
        .trim()
        .parse::<u64>()
        .map_err(|_| "Invalid input")?;
    // ---------- Part 1
    let mut value = 1u64;
    let mut card_loop_size = 0u64;
    while value != card_public_key {
        card_loop_size += 1;
        value = (value * SUBJECT_NUMBER) % MODULUS;
    }
    value = 1;
    for _ in 0..card_loop_size {
        value = (value * door_public_key) % MODULUS;
    }
    let ans1 = value;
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

    #[test]
    fn invalid_line_count() {
        test_invalid_msg(&["12345"], solve, "Invalid input");
    }

    #[test]
    fn invalid_non_integer() {
        test_invalid_msg(&["abc", "12345"], solve, "Invalid input");
    }
}
