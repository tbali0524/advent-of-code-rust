//! [aoc](https://adventofcode.com/2018/day/18)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 18,
        title: "Settlers of The North Pole",
        solution: ("536370", "190512"),
        example_solutions: vec![("1147", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_TURNS_PART1: usize = 10;
const MAX_TURNS_PART2: usize = 1_000_000_000;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let max_x = input[0].len();
    if max_x == 0 {
        Err("input lines must not be empty")?;
    }
    for &line in input {
        if line.is_empty() {
            Err("input lines must not be empty")?;
        }
        if line.len() != max_x {
            Err("all input lines must have the same length")?;
        }
        if !line.bytes().all(|b| matches!(b, b'.' | b'|' | b'#')) {
            Err("input may contain only `.`, `|`, and `#`")?;
        }
    }
    let max_y = input.len();
    let mut prev = input
        .iter()
        .flat_map(|line| line.bytes())
        .collect::<Vec<u8>>();
    // ---------- Part 1 + 2
    let mut ans1 = 0usize;
    let mut memo = HashMap::new();
    memo.insert(prev.clone(), 0usize);
    let mut found_cycle = false;
    let mut turn = 0usize;
    while turn < MAX_TURNS_PART2 {
        let mut next = prev.clone();
        for y in 0..max_y {
            for x in 0..max_x {
                let mut count_tree = 0u8;
                let mut count_lumber = 0u8;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let x1 = x as i32 + dx;
                        let y1 = y as i32 + dy;
                        if x1 < 0 || x1 >= max_x as i32 || y1 < 0 || y1 >= max_y as i32 {
                            continue;
                        }
                        let pos1 = y1 as usize * max_x + x1 as usize;
                        if prev[pos1] == b'|' {
                            count_tree += 1;
                        } else if prev[pos1] == b'#' {
                            count_lumber += 1;
                        }
                    }
                }
                let pos = y * max_x + x;
                next[pos] = match prev[pos] {
                    b'.' if count_tree >= 3 => b'|',
                    b'.' => b'.',
                    b'|' if count_lumber >= 3 => b'#',
                    b'|' => b'|',
                    b'#' if count_tree >= 1 && count_lumber >= 1 => b'#',
                    b'#' => b'.',
                    _ => return Err("invalid input".into()),
                };
            }
        }
        prev = next;
        if turn == MAX_TURNS_PART1 - 1 {
            let trees = prev.iter().filter(|&&b| b == b'|').count();
            let lumber = prev.iter().filter(|&&b| b == b'#').count();
            ans1 = trees * lumber;
        }
        if turn >= MAX_TURNS_PART1 - 1 && !found_cycle {
            if let Some(&memo_turn) = memo.get(&prev) {
                found_cycle = true;
                let cycle_len = turn - memo_turn;
                let cycle_count = (MAX_TURNS_PART2 - turn - 1) / cycle_len;
                turn += cycle_count * cycle_len;
            } else {
                memo.insert(prev.clone(), turn);
            }
        }
        turn += 1;
    }
    let trees = prev.iter().filter(|&&b| b == b'|').count();
    let lumber = prev.iter().filter(|&&b| b == b'#').count();
    let ans2 = trees * lumber;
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
    fn invalid_empty_line() {
        test_invalid_msg(&[".#", ""], solve, "input lines must not be empty");
    }

    #[test]
    fn invalid_ragged_input() {
        test_invalid_msg(
            &[".#", "."],
            solve,
            "all input lines must have the same length",
        );
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(&[".#", ".x"], solve, "input may contain only");
    }
}
