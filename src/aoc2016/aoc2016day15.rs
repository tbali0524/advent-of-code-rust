//! [aoc](https://adventofcode.com/2016/day/15)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 15,
        title: "Timing is Everything",
        solution: ("317371", "2080951"),
        example_solutions: vec![("5", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_disc_line(line: &str) -> Result<(i64, i64), PuzzleError> {
    let a = line.split_whitespace().collect::<Vec<_>>();
    if a.len() != 12
        || a[0] != "Disc"
        || a[2] != "has"
        || a[4] != "positions;"
        || a[5] != "at"
        || a[7] != "it"
        || a[8] != "is"
        || a[9] != "at"
        || a[10] != "position"
    {
        Err("invalid input")?;
    }
    let id = a[1]
        .strip_prefix('#')
        .ok_or("invalid disc id")?
        .parse::<i64>()
        .map_err(|_| "invalid disc id")?;
    let modulo = a[3]
        .parse::<i64>()
        .map_err(|_| "invalid number of positions")?;
    if modulo <= 0 {
        Err("number of positions must be positive")?;
    }
    let time = a[6]
        .strip_prefix("time=")
        .ok_or("invalid time")?
        .strip_suffix(',')
        .ok_or("invalid time")?
        .parse::<i64>()
        .map_err(|_| "invalid time")?;
    let position = a[11]
        .strip_suffix('.')
        .ok_or("invalid position")?
        .parse::<i64>()
        .map_err(|_| "invalid position")?;
    let mut remainder = (time - position - id) % modulo;
    if remainder < 0 {
        remainder += modulo;
    }
    Ok((modulo, remainder))
}

fn solve_part(discs: &[(i64, i64)]) -> i64 {
    if discs.is_empty() {
        return 0;
    }
    let mut sorted = discs.to_vec();
    sorted.sort_by_key(|&(modulo, _)| std::cmp::Reverse(modulo));
    let mut step = sorted[0].0;
    let mut from = sorted[0].1;
    for &(modulo, remainder) in sorted.iter().skip(1) {
        while from % modulo != remainder {
            from += step;
        }
        step *= modulo;
    }
    from
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut discs = Vec::with_capacity(input.len() + 1);
    for &line in input {
        discs.push(parse_disc_line(line)?);
    }
    // ---------- Part 1
    let ans1 = solve_part(&discs);
    // ---------- Part 2
    let id = input.len() as i64 + 1;
    let modulo = 11;
    let mut remainder = (-id) % modulo;
    if remainder < 0 {
        remainder += modulo;
    }
    discs.push((modulo, remainder));
    let ans2 = solve_part(&discs);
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
    fn invalid_line() {
        test_invalid_msg(&["Disc #1 has 5 positions"], solve, "invalid input");
    }

    #[test]
    fn invalid_positions_count() {
        test_invalid_msg(
            &["Disc #1 has 0 positions; at time=0, it is at position 0."],
            solve,
            "number of positions must be positive",
        );
    }
}
