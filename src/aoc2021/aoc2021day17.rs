//! [aoc](https://adventofcode.com/2021/day/17)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 17,
        title: "Trick Shot",
        solution: ("15400", "5844"),
        example_solutions: vec![("45", "112")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_target(line: &str) -> Result<(i64, i64, i64, i64), PuzzleError> {
    let rest = line
        .strip_prefix("target area: x=")
        .ok_or("invalid target area format")?;
    let (x_part, y_part) = rest
        .split_once(", y=")
        .ok_or("invalid target area format")?;
    let (from_x, to_x) = x_part
        .split_once("..")
        .ok_or("invalid target area format")?;
    let (from_y, to_y) = y_part
        .split_once("..")
        .ok_or("invalid target area format")?;
    let from_x = from_x
        .parse::<i64>()
        .map_err(|_| "invalid target area format")?;
    let to_x = to_x
        .parse::<i64>()
        .map_err(|_| "invalid target area format")?;
    let from_y = from_y
        .parse::<i64>()
        .map_err(|_| "invalid target area format")?;
    let to_y = to_y
        .parse::<i64>()
        .map_err(|_| "invalid target area format")?;
    if from_x < 1 || to_x < from_x || from_y >= 0 || to_y < from_y {
        Err("invalid target area range")?;
    }
    Ok((from_x, to_x, from_y, to_y))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let (from_x, to_x, from_y, to_y) = parse_target(input[0])?;
    // ---------- Part 1 + 2
    let min_x = (((1.0 + 8.0 * (from_x - 1) as f64).sqrt() - 1.0) / 2.0).floor() as i64;
    let mut ans1 = 0i64;
    let mut ans2 = 0i64;
    for sx in min_x..=to_x {
        for sy in from_y..=from_y.abs() {
            let mut x = 0i64;
            let mut y = 0i64;
            let mut dx = sx;
            let mut dy = sy;
            let mut is_ok = false;
            loop {
                if x >= from_x && x <= to_x && y >= from_y && y <= to_y {
                    is_ok = true;
                    break;
                }
                if x > to_x || y < from_y {
                    break;
                }
                x += dx;
                y += dy;
                if dx > 0 {
                    dx -= 1;
                }
                dy -= 1;
            }
            if !is_ok {
                continue;
            }
            ans2 += 1;
            let max_y = sy * (sy + 1) / 2;
            if max_y > ans1 {
                ans1 = max_y;
            }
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
        test_invalid_msg(
            &["target area: x=20..30, y=-10..-5", "extra"],
            solve,
            "input must have a single line",
        );
    }

    #[test]
    fn invalid_format() {
        test_invalid_msg(
            &["target area: x=20..30"],
            solve,
            "invalid target area format",
        );
    }

    #[test]
    fn invalid_range() {
        test_invalid_msg(
            &["target area: x=0..30, y=-10..-5"],
            solve,
            "invalid target area range",
        );
    }

    #[test]
    fn invalid_y_range() {
        test_invalid_msg(
            &["target area: x=20..30, y=5..10"],
            solve,
            "invalid target area range",
        );
    }
}
