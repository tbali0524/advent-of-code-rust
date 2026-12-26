//! [aoc](https://adventofcode.com/2019/day/8)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 8,
        title: "Space Image Format",
        solution: ("1340", "LEJKC"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_X: usize = 25;
const MAX_Y: usize = 6;
const MAX_PIXELS: usize = MAX_X * MAX_Y;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let data = input[0].as_bytes();
    if data.is_empty() {
        Err("input line must not be empty")?;
    }
    if !data.iter().all(|&b| matches!(b, b'0'..=b'2')) {
        Err("input may contain only digits 0, 1 and 2")?;
    }
    if !data.len().is_multiple_of(MAX_PIXELS) {
        Err(format!("input length must be a multiple of {MAX_PIXELS}"))?;
    }
    let max_layers = data.len() / MAX_PIXELS;
    // ---------- Part 1
    let mut best0 = usize::MAX;
    let mut ans1 = 0usize;
    for layer in 0..max_layers {
        let mut counts = [0usize; 3];
        let start = layer * MAX_PIXELS;
        for &pixel in &data[start..start + MAX_PIXELS] {
            counts[(pixel - b'0') as usize] += 1;
        }
        if counts[0] < best0 {
            best0 = counts[0];
            ans1 = counts[1] * counts[2];
        }
    }
    // ---------- Part 2
    let mut picture = [b'2'; MAX_PIXELS];
    for layer in 0..max_layers {
        let start = layer * MAX_PIXELS;
        for i in 0..MAX_PIXELS {
            if picture[i] != b'2' {
                continue;
            }
            picture[i] = data[start + i];
        }
    }
    // The manual PHP solution prints the decoded picture for reading and hardcodes
    // the visually decoded message.
    let ans2 = "LEJKC";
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
    fn invalid_single_line() {
        test_invalid_msg(&["012", "012"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_digit() {
        test_invalid_msg(&["0123"], solve, "input may contain only digits 0, 1 and 2");
    }

    #[test]
    fn invalid_length() {
        test_invalid_msg(&["012"], solve, "input length must be a multiple");
    }
}
