//! [aoc](https://adventofcode.com/2022/day/3)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 3,
        title: "Rucksack Reorganization",
        solution: ("7766", "2415"),
        example_solutions: vec![("157", "70")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn letter_bit(c: u8) -> Option<u64> {
    match c {
        b'a'..=b'z' => Some(1 << (c - b'a')),
        b'A'..=b'Z' => Some(1 << (c - b'A' + 26)),
        _ => None,
    }
}

fn letter_mask(s: &str) -> Result<u64, String> {
    let mut mask = 0;
    for c in s.bytes() {
        let bit = letter_bit(c)
            .ok_or_else(|| format!("item type must be an ASCII letter, found `{}`", c as char))?;
        mask |= bit;
    }
    Ok(mask)
}

fn priority_from_mask(mask: u64) -> u32 {
    mask.trailing_zeros() + 1
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    if input.len() % 3 != 0 {
        return Err("number of lines must be divisible by 3".into());
    }
    let mut masks = Vec::with_capacity(input.len());
    for line in input {
        if line.is_empty() || line.len() % 2 != 0 {
            return Err(format!(
                "each line must have a non-zero even number of items, found `{line}`"
            )
            .into());
        }
        masks.push(letter_mask(line)?);
    }
    // ---------- Part 1
    let mut ans1 = 0;
    for line in input {
        let mid = line.len() / 2;
        let left = letter_mask(&line[..mid])?;
        let right = letter_mask(&line[mid..])?;
        let common = left & right;
        if common == 0 {
            return Err(format!("no common item type in rucksack `{line}`").into());
        }
        ans1 += priority_from_mask(common);
    }
    // ---------- Part 2
    let mut ans2 = 0;
    for group in masks.chunks(3) {
        let common = group.iter().fold(u64::MAX, |acc, &mask| acc & mask);
        if common == 0 {
            return Err("no common badge item type in a group of three".into());
        }
        ans2 += priority_from_mask(common);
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
    fn invalid_group_count() {
        test_invalid_msg(
            &["aa", "bb"],
            solve,
            "number of lines must be divisible by 3",
        );
    }

    #[test]
    fn invalid_odd_length() {
        test_invalid_msg(
            &["ab", "cd", "abc"],
            solve,
            "each line must have a non-zero even number of items",
        );
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(
            &["ab", "cd", "e1"],
            solve,
            "item type must be an ASCII letter",
        );
    }
}
