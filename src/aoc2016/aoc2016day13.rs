//! [aoc](https://adventofcode.com/2016/day/13)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashSet, VecDeque};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 13,
        title: "A Maze of Twisty Little Cubicles",
        solution: ("92", "124"),
        example_solutions: vec![("11", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_STEPS: usize = 50;

fn is_wall(x: i64, y: i64, salt: i64) -> bool {
    if x < 0 || y < 0 {
        return true;
    }
    let n = x * x + 3 * x + 2 * x * y + y + y * y + salt;
    (n as u64).count_ones() % 2 == 1
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let salt = input[0]
        .trim()
        .parse::<i64>()
        .map_err(|_| "salt must be an integer")?;
    if salt < 0 {
        Err("salt must be non-negative")?;
    }
    // ---------- Part 1 + 2
    let (target_x, target_y) = if salt == 10 { (7, 4) } else { (31, 39) };
    let mut visited = HashSet::new();
    visited.insert((1i64, 1i64));
    let mut queue = VecDeque::new();
    queue.push_back((1i64, 1i64, 0usize));
    let mut ans1 = None;
    let mut ans2 = 0usize;
    while let Some((x, y, step)) = queue.pop_front() {
        if step <= MAX_STEPS {
            ans2 += 1;
        }
        if (x, y) == (target_x, target_y) && ans1.is_none() {
            ans1 = Some(step);
        }
        if ans1.is_some() && step > MAX_STEPS {
            break;
        }
        for (dx, dy) in [(-1i64, 0i64), (0, -1), (1, 0), (0, 1)] {
            let (x1, y1) = (x + dx, y + dy);
            if visited.contains(&(x1, y1)) {
                continue;
            }
            if is_wall(x1, y1, salt) {
                continue;
            }
            visited.insert((x1, y1));
            queue.push_back((x1, y1, step + 1));
        }
    }
    let Some(ans1) = ans1 else {
        return Err("no solution found".into());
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
    fn invalid_single_line() {
        test_invalid_msg(&["1", "2"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_salt() {
        test_invalid_msg(&["abc"], solve, "salt must be an integer");
    }

    #[test]
    fn invalid_negative_salt() {
        test_invalid_msg(&["-1"], solve, "salt must be non-negative");
    }
}
