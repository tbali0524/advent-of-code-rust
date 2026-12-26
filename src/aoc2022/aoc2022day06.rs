//! [aoc](https://adventofcode.com/2022/day/6)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 6,
        title: "Tuning Trouble",
        solution: ("1855", "3256"),
        example_solutions: vec![("7", "19"), ("11", "26")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MARKER_WIDTH_PART1: usize = 4;
const MARKER_WIDTH_PART2: usize = 14;

fn find_marker(data: &[char], width: usize) -> Result<usize, String> {
    if data.len() < width {
        return Err("datastream is too short for a marker".into());
    }
    'outer: for end in width..=data.len() {
        let window = &data[end - width..end];
        for (i, &c) in window.iter().enumerate() {
            if window[i + 1..].contains(&c) {
                continue 'outer;
            }
        }
        return Ok(end);
    }
    Err("no marker found in datastream".into())
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        return Err("input must have a single line".into());
    }
    let line = input[0];
    if line.is_empty() {
        return Err("input line must not be empty".into());
    }
    let data = line.chars().collect::<Vec<_>>();
    // ---------- Part 1
    let ans1 = find_marker(&data, MARKER_WIDTH_PART1)?;
    // ---------- Part 2
    let ans2 = find_marker(&data, MARKER_WIDTH_PART2)?;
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
        test_invalid_msg(&[], solve, "input must have a single line");
    }

    #[test]
    fn invalid_multiple_lines() {
        test_invalid_msg(&["abcd", "efgh"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_empty_line() {
        test_invalid_msg(&[""], solve, "input line must not be empty");
    }

    #[test]
    fn invalid_no_marker() {
        test_invalid_msg(&["aaaaaaaaaaaaaa"], solve, "no marker found in datastream");
    }
}
