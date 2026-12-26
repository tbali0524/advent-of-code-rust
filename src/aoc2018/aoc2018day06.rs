//! [aoc](https://adventofcode.com/2018/day/6)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 6,
        title: "Chronal Coordinates",
        solution: ("3006", "42998"),
        example_solutions: vec![("17", "16")],
        solve_method: SolveMethod::AITranslated,
    }
}

const DIST_THRESHOLD_EXAMPLE: i64 = 32;
const DIST_THRESHOLD_PART2: i64 = 10_000;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut points = Vec::with_capacity(input.len());
    for &line in input {
        let invalid = format!("invalid point: `{line}`");
        let Some((x_str, y_str)) = line.split_once(',') else {
            return Err(invalid.into());
        };
        let x = x_str.trim().parse::<i32>().map_err(|_| invalid.clone())?;
        let y = y_str.trim().parse::<i32>().map_err(|_| invalid.clone())?;
        points.push((x, y));
    }
    // ---------- Part 1 + 2
    let threshold = if input.len() == 6 {
        DIST_THRESHOLD_EXAMPLE
    } else {
        DIST_THRESHOLD_PART2
    };
    let min_x = points
        .iter()
        .map(|&(x, _)| x)
        .min()
        .ok_or("invalid input")?;
    let max_x = points
        .iter()
        .map(|&(x, _)| x)
        .max()
        .ok_or("invalid input")?;
    let min_y = points
        .iter()
        .map(|&(_, y)| y)
        .min()
        .ok_or("invalid input")?;
    let max_y = points
        .iter()
        .map(|&(_, y)| y)
        .max()
        .ok_or("invalid input")?;
    let mut ans2 = 0u64;
    let mut areas = vec![0u64; points.len()];
    let mut is_infinite = vec![false; points.len()];
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let mut total_dist = 0i64;
            let mut best_dist = i64::MAX;
            let mut best_idx = 0usize;
            let mut has_tie = false;
            for (idx, &(px, py)) in points.iter().enumerate() {
                let dist =
                    (i64::from(px) - i64::from(x)).abs() + (i64::from(py) - i64::from(y)).abs();
                total_dist += dist;
                if dist < best_dist {
                    best_dist = dist;
                    best_idx = idx;
                    has_tie = false;
                } else if dist == best_dist {
                    has_tie = true;
                }
            }
            if total_dist < threshold {
                ans2 += 1;
            }
            if !has_tie {
                areas[best_idx] += 1;
                if y == min_y || y == max_y || x == min_x || x == max_x {
                    is_infinite[best_idx] = true;
                }
            }
        }
    }
    let ans1 = areas
        .iter()
        .zip(&is_infinite)
        .filter(|&(_, &infinite)| !infinite)
        .map(|(&area, _)| area)
        .max()
        .unwrap_or(0);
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
    fn invalid_point() {
        test_invalid_msg(&["1, 2", "bad"], solve, "invalid point");
    }
}
