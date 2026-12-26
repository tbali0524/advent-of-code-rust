//! [aoc](https://adventofcode.com/2020/day/3)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 3,
        title: "Toboggan Trajectory",
        solution: ("211", "3584591857"),
        example_solutions: vec![("7", "336")],
        solve_method: SolveMethod::AITranslated,
    }
}

const SLOPES: [(usize, usize); 5] = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)];

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err(PuzzleError::from("input must not be empty"));
    }
    let max_x = input[0].len();
    if max_x == 0 {
        return Err(PuzzleError::from("map rows must not be empty"));
    }
    for &line in input {
        if line.len() != max_x {
            return Err(PuzzleError::from("all map rows must have the same length"));
        }
        if !line.bytes().all(|b| b == b'.' || b == b'#') {
            return Err(PuzzleError::from("map may contain only '.' and '#'"));
        }
    }
    // ---------- Part 1
    let mut ans1 = 0;
    let mut x = 0;
    for &line in input {
        if line.as_bytes()[x] == b'#' {
            ans1 += 1;
        }
        x = (x + 3) % max_x;
    }
    // ---------- Part 2
    let mut ans2: u64 = 1;
    for &(dx, dy) in &SLOPES {
        let mut count: u64 = 0;
        let mut x = 0;
        for &line in input.iter().step_by(dy) {
            if line.as_bytes()[x] == b'#' {
                count += 1;
            }
            x = (x + dx) % max_x;
        }
        ans2 *= count;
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_empty_row() {
        test_invalid_msg(&[""], solve, "map rows must not be empty");
    }

    #[test]
    fn invalid_row_length() {
        test_invalid_msg(
            &["..##", ".#"],
            solve,
            "all map rows must have the same length",
        );
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(&["..##", ".#x#"], solve, "map may contain only '.' and '#'");
    }
}
