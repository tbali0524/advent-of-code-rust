//! [aoc](https://adventofcode.com/2016/day/18)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 18,
        title: "Like a Rogue",
        solution: ("1913", "19993564"),
        example_solutions: vec![("6", "0"), ("38", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const EXAMPLE1_MAX_ROW: usize = 3;
const EXAMPLE2_MAX_ROW: usize = 10;
const PART1_MAX_ROW: usize = 40;
const PART2_MAX_ROW: usize = 400_000;

fn solve_part(row: &str, max_row: usize) -> usize {
    let mut current = row.bytes().map(|c| c == b'^').collect::<Vec<_>>();
    let mut next = vec![false; current.len()];
    let mut ans = current.iter().filter(|&&is_trap| !is_trap).count();
    for _ in 1..max_row {
        for (j, next_tile) in next.iter_mut().enumerate() {
            let left = j > 0 && current[j - 1];
            let right = j + 1 < current.len() && current[j + 1];
            // The four trap patterns in the statement are exactly left != right.
            let is_trap = left != right;
            *next_tile = is_trap;
            if !is_trap {
                ans += 1;
            }
        }
        std::mem::swap(&mut current, &mut next);
    }
    ans
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let row = input[0];
    if row.is_empty() || !row.bytes().all(|c| c == b'.' || c == b'^') {
        Err("input must contain only . and ^")?;
    }
    // ---------- Part 1
    let max_row1 = if row.len() == 5 {
        EXAMPLE1_MAX_ROW
    } else if row.len() == 10 {
        EXAMPLE2_MAX_ROW
    } else {
        PART1_MAX_ROW
    };
    let ans1 = solve_part(row, max_row1);
    if max_row1 != PART1_MAX_ROW {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    // ---------- Part 2
    let ans2 = solve_part(row, PART2_MAX_ROW);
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
        test_invalid_msg(&[".", "^"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_characters() {
        test_invalid_msg(&["..x.."], solve, "input must contain only . and ^");
    }
}
