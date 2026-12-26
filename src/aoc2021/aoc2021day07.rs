//! [aoc](https://adventofcode.com/2021/day/7)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 7,
        title: "The Treachery of Whales",
        solution: ("335330", "92439766"),
        example_solutions: vec![("37", "168")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        return Err("input must have a single line".into());
    }
    let mut data = input[0]
        .split(',')
        .map(|s| {
            let position = s
                .trim()
                .parse::<i64>()
                .map_err(|_| format!("positions must be integers, found `{s}`"))?;
            if position < 0 {
                return Err(format!(
                    "positions must be non-negative, found `{position}`"
                ));
            }
            Ok(position)
        })
        .collect::<Result<Vec<_>, _>>()?;
    // ---------- Part 1
    data.sort_unstable();
    let median = data[(data.len() - 1) / 2];
    let ans1 = data.iter().map(|&x| (x - median).abs()).sum::<i64>();
    // ---------- Part 2
    let mut ans2 = i64::MAX;
    let min = data[0];
    let max = data[data.len() - 1];
    for pos in min..=max {
        let fuel = data
            .iter()
            .map(|&x| {
                let d = (x - pos).abs();
                d * (d + 1) / 2
            })
            .sum::<i64>();
        if fuel < ans2 {
            ans2 = fuel;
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
        test_invalid_msg(&["1,2", "3"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_position() {
        test_invalid_msg(&["1,x"], solve, "positions must be integers");
    }

    #[test]
    fn invalid_negative_position() {
        test_invalid_msg(&["-1"], solve, "positions must be non-negative");
    }
}
