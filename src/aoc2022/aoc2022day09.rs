//! [aoc](https://adventofcode.com/2022/day/9)

use std::collections::HashSet;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 9,
        title: "Rope Bridge",
        solution: ("6090", "2566"),
        example_solutions: vec![("13", "1"), ("0", "36")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_move(line: &str) -> Result<(i32, i32, usize), String> {
    let Some((direction, count_str)) = line.split_once(' ') else {
        return Err(format!("move must be in `R 4` format, found `{line}`"));
    };
    let (dx, dy) = match direction {
        "R" => (1, 0),
        "D" => (0, 1),
        "L" => (-1, 0),
        "U" => (0, -1),
        _ => {
            return Err(format!(
                "direction must be R, D, L or U, found `{direction}`"
            ));
        }
    };
    let count = count_str
        .parse::<usize>()
        .map_err(|_| format!("move count must be a non-negative integer, found `{line}`"))?;
    Ok((dx, dy, count))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let moves = input
        .iter()
        .map(|&line| parse_move(line))
        .collect::<Result<Vec<_>, _>>()?;
    // ---------- Part 1
    let (mut hx, mut hy) = (0i32, 0i32);
    let (mut tx, mut ty) = (0i32, 0i32);
    let mut visited = HashSet::new();
    visited.insert((tx, ty));
    for &(dx, dy, count) in &moves {
        for _ in 0..count {
            hx += dx;
            hy += dy;
            if (hx - tx).abs() <= 1 && (hy - ty).abs() <= 1 {
                continue;
            }
            tx += (hx - tx).clamp(-1, 1);
            ty += (hy - ty).clamp(-1, 1);
            visited.insert((tx, ty));
        }
    }
    let ans1 = visited.len();
    // ---------- Part 2
    const LEN: usize = 10;
    let mut x = [0i32; LEN];
    let mut y = [0i32; LEN];
    let mut visited = HashSet::new();
    visited.insert((x[LEN - 1], y[LEN - 1]));
    for &(dx, dy, count) in &moves {
        for _ in 0..count {
            x[0] += dx;
            y[0] += dy;
            for j in 0..LEN - 1 {
                if (x[j] - x[j + 1]).abs() <= 1 && (y[j] - y[j + 1]).abs() <= 1 {
                    continue;
                }
                x[j + 1] += (x[j] - x[j + 1]).clamp(-1, 1);
                y[j + 1] += (y[j] - y[j + 1]).clamp(-1, 1);
            }
            visited.insert((x[LEN - 1], y[LEN - 1]));
        }
    }
    let ans2 = visited.len();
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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_format() {
        test_invalid_msg(&["R4"], solve, "move must be in `R 4` format");
    }

    #[test]
    fn invalid_direction() {
        test_invalid_msg(&["R 4", "Z 1"], solve, "direction must be R, D, L or U");
    }

    #[test]
    fn invalid_count() {
        test_invalid_msg(
            &["R abc"],
            solve,
            "move count must be a non-negative integer",
        );
    }
}
