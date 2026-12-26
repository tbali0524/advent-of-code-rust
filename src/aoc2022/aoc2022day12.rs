//! [aoc](https://adventofcode.com/2022/day/12)

use std::collections::VecDeque;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 12,
        title: "Hill Climbing Algorithm",
        solution: ("412", "402"),
        example_solutions: vec![("31", "29")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let max_y = input.len();
    let max_x = input[0].len();
    if max_x == 0 {
        return Err("grid rows must not be empty".into());
    }
    let mut grid = Vec::with_capacity(max_y);
    let mut start = None;
    let mut target = None;
    for (y, &line) in input.iter().enumerate() {
        if line.len() != max_x {
            return Err(
                format!("all grid rows must have the same length {max_x}, found `{line}`").into(),
            );
        }
        let mut row = Vec::with_capacity(max_x);
        for (x, byte) in line.bytes().enumerate() {
            match byte {
                b'a'..=b'z' => row.push(byte),
                b'S' => {
                    if start.is_some() {
                        return Err("input must contain exactly one start 'S'".into());
                    }
                    start = Some((x, y));
                    row.push(b'a');
                }
                b'E' => {
                    if target.is_some() {
                        return Err("input must contain exactly one target 'E'".into());
                    }
                    target = Some((x, y));
                    row.push(b'z');
                }
                _ => {
                    return Err(format!(
                        "grid must contain only lowercase letters, 'S' and 'E', found `{}`",
                        byte as char
                    )
                    .into());
                }
            }
        }
        grid.push(row);
    }
    let Some((start_x, start_y)) = start else {
        return Err("input must contain a start 'S'".into());
    };
    let Some((target_x, target_y)) = target else {
        return Err("input must contain a target 'E'".into());
    };
    // ---------- Part 1 + 2 (BFS backwards from target)
    let mut visited = vec![vec![false; max_x]; max_y];
    let mut queue = VecDeque::new();
    visited[target_y][target_x] = true;
    queue.push_back((target_x, target_y, 0usize));
    let mut ans1 = None;
    let mut ans2 = None;
    while let Some((x, y, step)) = queue.pop_front() {
        if ans1.is_none() && x == start_x && y == start_y {
            ans1 = Some(step);
        }
        if ans2.is_none() && grid[y][x] == b'a' {
            ans2 = Some(step);
        }
        if ans1.is_some() && ans2.is_some() {
            break;
        }
        let z = grid[y][x];
        for (dx, dy) in [(-1isize, 0isize), (0, -1), (1, 0), (0, 1)] {
            let x1 = x as isize + dx;
            let y1 = y as isize + dy;
            if x1 < 0 || x1 >= max_x as isize || y1 < 0 || y1 >= max_y as isize {
                continue;
            }
            let (x1, y1) = (x1 as usize, y1 as usize);
            let z1 = grid[y1][x1];
            if z > z1 + 1 {
                continue;
            }
            if visited[y1][x1] {
                continue;
            }
            visited[y1][x1] = true;
            queue.push_back((x1, y1, step + 1));
        }
    }
    let Some(ans1) = ans1 else {
        return Err("no path from start to target".into());
    };
    let Some(ans2) = ans2 else {
        return Err("no path from any 'a' square to target".into());
    };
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
    fn invalid_ragged_rows() {
        test_invalid_msg(
            &["Sab", "cE"],
            solve,
            "all grid rows must have the same length 3",
        );
    }

    #[test]
    fn invalid_missing_start() {
        test_invalid_msg(&["ab", "cE"], solve, "input must contain a start 'S'");
    }

    #[test]
    fn invalid_missing_target() {
        test_invalid_msg(&["Sa", "bc"], solve, "input must contain a target 'E'");
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(
            &["Sa1", "bcE"],
            solve,
            "grid must contain only lowercase letters, 'S' and 'E'",
        );
    }

    #[test]
    fn unreachable_target() {
        test_invalid_msg(&["SE", "zz"], solve, "no path from start to target");
    }
}
