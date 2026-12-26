//! [aoc](https://adventofcode.com/2022/day/14)

use std::collections::HashSet;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 14,
        title: "Regolith Reservoir",
        solution: ("828", "25500"),
        example_solutions: vec![("24", "93")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_point(s: &str) -> Result<(i64, i64), String> {
    let parts = s.split(',').collect::<Vec<_>>();
    if parts.len() != 2 {
        return Err(format!("point must be `x,y`, found `{s}`"));
    }
    let x = parts[0]
        .parse::<i64>()
        .map_err(|_| format!("point coordinate must be an integer, found `{s}`"))?;
    let y = parts[1]
        .parse::<i64>()
        .map_err(|_| format!("point coordinate must be an integer, found `{s}`"))?;
    Ok((x, y))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut walls: HashSet<(i64, i64)> = HashSet::new();
    let mut max_y = 0i64;
    for &line in input {
        let points = line.split(" -> ").collect::<Vec<_>>();
        if points.len() < 2 {
            return Err(format!("path must have at least two points, found `{line}`").into());
        }
        let mut prev = parse_point(points[0])?;
        for &point in &points[1..] {
            let next = parse_point(point)?;
            if prev.0 == next.0 && prev.1 == next.1 {
                return Err(format!("path segment endpoints must differ in line `{line}`").into());
            }
            if prev.0 != next.0 && prev.1 != next.1 {
                return Err(format!(
                    "path segments must be horizontal or vertical in line `{line}`"
                )
                .into());
            }
            let dx = (next.0 - prev.0).signum();
            let dy = (next.1 - prev.1).signum();
            let (mut x, mut y) = prev;
            loop {
                walls.insert((x, y));
                max_y = max_y.max(y);
                if (x, y) == next {
                    break;
                }
                x += dx;
                y += dy;
            }
            prev = next;
        }
    }
    // ---------- Part 1
    let mut ans1 = 0;
    let mut sands: HashSet<(i64, i64)> = HashSet::new();
    'outer: loop {
        let (mut x, mut y) = (500i64, 0i64);
        loop {
            let mut next = None;
            for (dx, dy) in [(0, 1), (-1, 1), (1, 1)] {
                let candidate = (x + dx, y + dy);
                if !walls.contains(&candidate) && !sands.contains(&candidate) {
                    next = Some(candidate);
                    break;
                }
            }
            if let Some((nx, ny)) = next {
                x = nx;
                y = ny;
                if y > max_y {
                    break 'outer;
                }
            } else {
                sands.insert((x, y));
                ans1 += 1;
                break;
            }
        }
    }
    // ---------- Part 2
    let mut ans2 = 0;
    sands.clear();
    loop {
        let (mut x, mut y) = (500i64, 0i64);
        if sands.contains(&(x, y)) {
            break;
        }
        loop {
            let mut next = None;
            if y < max_y + 1 {
                for (dx, dy) in [(0, 1), (-1, 1), (1, 1)] {
                    let candidate = (x + dx, y + dy);
                    if !walls.contains(&candidate) && !sands.contains(&candidate) {
                        next = Some(candidate);
                        break;
                    }
                }
            }
            if let Some((nx, ny)) = next {
                x = nx;
                y = ny;
            } else {
                sands.insert((x, y));
                ans2 += 1;
                break;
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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_single_point() {
        test_invalid_msg(&["498,4"], solve, "path must have at least two points");
    }

    #[test]
    fn invalid_point() {
        test_invalid_msg(&["498,4 -> 498"], solve, "point must be `x,y`");
    }

    #[test]
    fn invalid_coordinate() {
        test_invalid_msg(&["498,a -> 498,6"], solve, "must be an integer");
    }

    #[test]
    fn invalid_diagonal() {
        test_invalid_msg(
            &["498,4 -> 496,6"],
            solve,
            "path segments must be horizontal or vertical",
        );
    }

    #[test]
    fn invalid_zero_length_segment() {
        test_invalid_msg(
            &["498,4 -> 498,4"],
            solve,
            "path segment endpoints must differ",
        );
    }
}
