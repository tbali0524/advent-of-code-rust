//! [aoc](https://adventofcode.com/2022/day/4)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 4,
        title: "Camp Cleanup",
        solution: ("530", "903"),
        example_solutions: vec![("2", "4")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_range(s: &str, line: &str) -> Result<(i64, i64), String> {
    let (start_s, end_s) = s
        .split_once('-')
        .ok_or_else(|| format!("range must be in `start-end` format, found `{s}` in `{line}`"))?;
    let start = start_s
        .parse::<i64>()
        .map_err(|_| format!("range start must be an integer, found `{start_s}` in `{line}`"))?;
    let end = end_s
        .parse::<i64>()
        .map_err(|_| format!("range end must be an integer, found `{end_s}` in `{line}`"))?;
    if start > end {
        return Err(format!(
            "range start must not exceed range end, found `{s}` in `{line}`"
        ));
    }
    Ok((start, end))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut pairs = Vec::with_capacity(input.len());
    for &line in input {
        let (left_s, right_s) = line
            .split_once(',')
            .ok_or_else(|| format!("line must be in `a-b,c-d` format, found `{line}`"))?;
        let (l_start, l_end) = parse_range(left_s, line)?;
        let (r_start, r_end) = parse_range(right_s, line)?;
        pairs.push((l_start, l_end, r_start, r_end));
    }
    // ---------- Part 1
    let mut ans1 = 0;
    for &(l_start, l_end, r_start, r_end) in &pairs {
        if (l_start <= r_start && r_end <= l_end) || (r_start <= l_start && l_end <= r_end) {
            ans1 += 1;
        }
    }
    // ---------- Part 2
    let mut ans2 = 0;
    for &(l_start, l_end, r_start, r_end) in &pairs {
        if l_end >= r_start && r_end >= l_start {
            ans2 += 1;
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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_format() {
        test_invalid_msg(&["2-4;6-8"], solve, "line must be in `a-b,c-d` format");
    }

    #[test]
    fn invalid_range_format() {
        test_invalid_msg(&["2-4,6"], solve, "range must be in `start-end` format");
    }

    #[test]
    fn invalid_range_number() {
        test_invalid_msg(&["2-x,6-8"], solve, "range end must be an integer");
    }

    #[test]
    fn invalid_range_order() {
        test_invalid_msg(&["4-2,6-8"], solve, "range start must not exceed range end");
    }
}
