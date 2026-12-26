//! [aoc](https://adventofcode.com/2016/day/24)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashSet, VecDeque};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 24,
        title: "Air Duct Spelunking",
        solution: ("502", "724"),
        example_solutions: vec![("14", "20")],
        solve_method: SolveMethod::AITranslated,
    }
}

const DELTAS: [(isize, isize); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut start = None;
    let mut target_seen = [false; 10];
    let mut target_count = 0usize;
    for (y, &line) in input.iter().enumerate() {
        for (x, ch) in line.bytes().enumerate() {
            match ch {
                b'#' | b'.' => {}
                b'0' => {
                    if start.is_some() {
                        Err("duplicate start")?;
                    }
                    start = Some((x, y));
                }
                b'1'..=b'9' => {
                    let digit = (ch - b'0') as usize;
                    if target_seen[digit] {
                        Err("duplicate target")?;
                    }
                    target_seen[digit] = true;
                    target_count += 1;
                }
                _ => Err("invalid map character")?,
            }
        }
    }
    let Some(start) = start else {
        return Err("start not found".into());
    };
    if target_count == 0 || target_count > 16 {
        Err("invalid number of targets")?;
    }
    if !target_seen[1..=target_count].iter().all(|&seen| seen) {
        Err("targets must be numbered consecutively from 1")?;
    }
    let full_mask = (1usize << target_count) - 1;
    // ---------- Part 1 + 2
    let mut ans1 = None;
    let mut ans2 = None;
    let mut visited = HashSet::new();
    visited.insert((start.0, start.1, 0usize));
    let mut queue = VecDeque::new();
    queue.push_back((start.0, start.1, 0usize, 0usize));
    while let Some((x, y, mask, step)) = queue.pop_front() {
        if mask == full_mask {
            if ans1.is_none() {
                ans1 = Some(step);
            }
            if (x, y) == start {
                ans2 = Some(step);
                break;
            }
        }
        for &(dx, dy) in &DELTAS {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx < 0 || ny < 0 {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if ny >= input.len() || nx >= input[ny].len() {
                continue;
            }
            let ch = input[ny].as_bytes()[nx];
            if ch == b'#' {
                continue;
            }
            let mut mask1 = mask;
            if ch != b'.' && ch != b'0' {
                let digit = (ch - b'0') as usize;
                mask1 |= 1 << (digit - 1);
            }
            if visited.insert((nx, ny, mask1)) {
                queue.push_back((nx, ny, mask1, step + 1));
            }
        }
    }
    let (Some(ans1), Some(ans2)) = (ans1, ans2) else {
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
    fn invalid_map_character() {
        test_invalid_msg(&["#0x#"], solve, "invalid map character");
    }

    #[test]
    fn invalid_no_start() {
        test_invalid_msg(&["#1#"], solve, "start not found");
    }
}
