//! AoC 2020 Day 23: Crab Cups.
//!
//! [aoc](https://adventofcode.com/2020/day/23)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const MAX_PART1: usize = 100;
const MAX_PART2: usize = 10_000_000;
const LEN_PART2: usize = 1_000_000;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 23,
        title: "Crab Cups",
        solution: ("47382659", "42271866720"),
        example_solutions: vec![("67384529", "149245887792")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let initial_cups = parse_cups(input)?;

    // ---------- Part 1
    let mut cups = initial_cups.clone();
    for _ in 0..MAX_PART1 {
        let current = cups[0];
        let slice = [cups[1], cups[2], cups[3]];
        let mut dest = current;
        loop {
            dest -= 1;
            if dest == 0 {
                dest = 9;
            }
            if !slice.contains(&dest) {
                break;
            }
        }
        let cups_doubled: Vec<u8> = cups.iter().chain(cups.iter()).copied().collect();
        // Six cups following the three picked-up cups, wrapping around the circle.
        let remaining = &cups_doubled[4..10];
        let idx_dest = remaining
            .iter()
            .position(|&cup| cup == dest)
            .ok_or("invalid input")?;
        let mut next_cups = Vec::with_capacity(9);
        next_cups.extend_from_slice(&remaining[..=idx_dest]);
        next_cups.extend_from_slice(&slice);
        next_cups.extend_from_slice(&remaining[idx_dest + 1..]);
        cups = next_cups;
    }
    let idx_one = cups
        .iter()
        .position(|&cup| cup == 1)
        .ok_or("invalid input")?;
    let cups_doubled: Vec<u8> = cups.iter().chain(cups.iter()).copied().collect();
    let mut ans1: u64 = 0;
    for offset in 1..=8 {
        ans1 = ans1 * 10 + u64::from(cups_doubled[idx_one + offset]);
    }

    // ---------- Part 2
    let mut next_cup: Vec<usize> = (0..=LEN_PART2).map(|i| i + 1).collect();
    next_cup[0] = 0; // unused slot
    for i in 0..initial_cups.len() - 1 {
        next_cup[initial_cups[i] as usize] = initial_cups[i + 1] as usize;
    }
    next_cup[initial_cups[initial_cups.len() - 1] as usize] = initial_cups.len() + 1;
    next_cup[LEN_PART2] = initial_cups[0] as usize;
    let mut current = initial_cups[0] as usize;
    for _ in 0..MAX_PART2 {
        let slice_begin = next_cup[current];
        let slice_mid = next_cup[slice_begin];
        let slice_end = next_cup[slice_mid];
        let after_slice = next_cup[slice_end];
        next_cup[current] = after_slice;
        let mut dest = current;
        loop {
            dest -= 1;
            if dest == 0 {
                dest = LEN_PART2;
            }
            if dest != slice_begin && dest != slice_mid && dest != slice_end {
                break;
            }
        }
        let after_dest = next_cup[dest];
        next_cup[dest] = slice_begin;
        next_cup[slice_end] = after_dest;
        current = next_cup[current];
    }
    let after_one = next_cup[1];
    let second_after_one = next_cup[after_one];
    let ans2 = after_one as u64 * second_after_one as u64;

    Ok((ans1.to_string(), ans2.to_string()))
}

fn parse_cups(input: PuzzleInput) -> Result<Vec<u8>, crate::aoc::PuzzleError> {
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let line = input[0];
    if line.len() != 9 {
        Err("invalid input")?;
    }
    let mut seen = [false; 10];
    let mut cups = Vec::with_capacity(9);
    for byte in line.bytes() {
        if !byte.is_ascii_digit() || byte == b'0' {
            Err("invalid input")?;
        }
        let digit = byte - b'0';
        if seen[digit as usize] {
            Err("invalid input")?;
        }
        seen[digit as usize] = true;
        cups.push(digit);
    }
    Ok(cups)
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
        test_invalid_msg(&[], solve, "input must have a single line");
    }

    #[test]
    fn invalid_multiple_lines() {
        test_invalid_msg(&["389125467", "1"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_wrong_length() {
        test_invalid_msg(&["38912546"], solve, "invalid input");
    }

    #[test]
    fn invalid_non_digit() {
        test_invalid_msg(&["38912546a"], solve, "invalid input");
    }

    #[test]
    fn invalid_duplicate_digit() {
        test_invalid_msg(&["389125466"], solve, "invalid input");
    }
}
