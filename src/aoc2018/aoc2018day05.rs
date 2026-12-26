//! [aoc](https://adventofcode.com/2018/day/5)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 5,
        title: "Alchemical Reduction",
        solution: ("10638", "4944"),
        example_solutions: vec![("10", "4")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn reduced_length(poly: &[u8], skip: Option<u8>) -> usize {
    let mut stack: Vec<u8> = Vec::with_capacity(poly.len());
    for &unit in poly {
        if let Some(letter) = skip
            && unit.to_ascii_lowercase() == letter
        {
            continue;
        }
        if let Some(&top) = stack.last()
            && top != unit
            && top.eq_ignore_ascii_case(&unit)
        {
            stack.pop();
            continue;
        }
        stack.push(unit);
    }
    stack.len()
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let poly = input[0];
    if poly.is_empty() {
        Err("input line must not be empty")?;
    }
    if !poly.bytes().all(|b| b.is_ascii_alphabetic()) {
        Err(format!(
            "input line must contain only ASCII letters, found `{poly}`"
        ))?;
    }
    let poly_bytes = poly.as_bytes();
    // ---------- Part 1
    let ans1 = reduced_length(poly_bytes, None);
    // ---------- Part 2
    let mut ans2 = usize::MAX;
    for letter in b'a'..=b'z' {
        ans2 = ans2.min(reduced_length(poly_bytes, Some(letter)));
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
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_empty_line() {
        test_invalid_msg(&[""], solve, "input line must not be empty");
    }

    #[test]
    fn invalid_characters() {
        test_invalid_msg(&["a1"], solve, "input line must contain only ASCII letters");
    }
}
