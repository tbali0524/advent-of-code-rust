//! [aoc](https://adventofcode.com/2020/day/5)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 5,
        title: "Binary Boarding",
        solution: ("894", "579"),
        example_solutions: vec![("357", "0"), ("567", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn seat_id(line: &str) -> Result<usize, PuzzleError> {
    if line.is_empty() {
        return Err(PuzzleError::from("boarding pass must not be empty"));
    }
    let mut id = 0;
    for ch in line.chars() {
        id = match ch {
            'F' | 'L' => id << 1,
            'B' | 'R' => (id << 1) | 1,
            _ => {
                return Err(PuzzleError::from(format!(
                    "invalid boarding pass character `{ch}`"
                )));
            }
        };
    }
    Ok(id)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err(PuzzleError::from("input must not be empty"));
    }
    let pass_len = input[0].len();
    if pass_len > 20 {
        return Err(PuzzleError::from("boarding pass is too long"));
    }
    let mut seat_ids = Vec::with_capacity(input.len());
    for &line in input {
        if line.len() != pass_len {
            return Err(PuzzleError::from(
                "all boarding passes must have the same length",
            ));
        }
        seat_ids.push(seat_id(line)?);
    }
    // ---------- Part 1
    let ans1 = seat_ids.iter().copied().max().unwrap_or(0);
    // ---------- Part 2
    let max = 1usize << pass_len;
    let mut seats = vec![false; max];
    for &id in &seat_ids {
        seats[id] = true;
    }
    let mut ans2 = 0;
    while ans2 < max && !seats[ans2] {
        ans2 += 1;
    }
    while ans2 < max && seats[ans2] {
        ans2 += 1;
    }
    if input.len() == 1 {
        ans2 = 0;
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
    fn example2() {
        test_case(metadata, solve, 2);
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
    fn invalid_empty_line() {
        test_invalid_msg(&[""], solve, "boarding pass must not be empty");
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(&["FBFBBFFRLX"], solve, "invalid boarding pass character");
    }

    #[test]
    fn invalid_lengths_differ() {
        test_invalid_msg(
            &["FBFBBFFRLR", "BFFFBBFRRRX"],
            solve,
            "all boarding passes must have the same length",
        );
    }
}
