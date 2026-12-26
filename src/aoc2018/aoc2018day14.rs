//! [aoc](https://adventofcode.com/2018/day/14)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 14,
        title: "Chocolate Charts",
        solution: ("1191216109", "20268576"),
        example_solutions: vec![
            ("5158916779", "0"),
            ("0124515891", "0"),
            ("9251071085", "0"),
            ("5941429882", "0"),
            ("0", "9"),
            ("0", "5"),
            ("0", "18"),
            ("0", "2018"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let target_str = input[0];
    if target_str.is_empty() {
        Err("input must not be empty")?;
    }
    if !target_str.bytes().all(|b| b.is_ascii_digit()) {
        Err("input must contain only digits")?;
    }
    let max_recipes = target_str
        .parse::<usize>()
        .map_err(|_| "input number is too large")?;
    let needed = max_recipes
        .checked_add(10)
        .ok_or("input number is too large")?;
    let target_digits: Vec<u8> = target_str.bytes().map(|b| b - b'0').collect();
    let target_len = target_digits.len();
    // ---------- Part 1 + 2
    let mut recipes: Vec<u8> = vec![3, 7];
    let mut idx0 = 0usize;
    let mut idx1 = 1usize;
    let mut ans1 = String::new();
    let mut ans2: Option<usize> = None;
    loop {
        let score0 = recipes[idx0] as usize;
        let score1 = recipes[idx1] as usize;
        let score = score0 + score1;
        let added = if score >= 10 {
            recipes.push((score / 10) as u8);
            2
        } else {
            1
        };
        recipes.push((score % 10) as u8);
        let count = recipes.len();
        idx0 = (idx0 + score0 + 1) % count;
        idx1 = (idx1 + score1 + 1) % count;
        if ans1.is_empty() && count >= needed {
            ans1 = recipes[max_recipes..needed]
                .iter()
                .map(|&d| char::from(b'0' + d))
                .collect();
        }
        if ans2.is_none() && count >= target_len {
            let from = count.saturating_sub(added + target_len - 1);
            let last_start = count - target_len;
            if from <= last_start {
                for start in from..=last_start {
                    if &recipes[start..start + target_len] == target_digits.as_slice() {
                        ans2 = Some(start);
                        break;
                    }
                }
            }
        }
        if !ans1.is_empty() && ans2.is_some() {
            break;
        }
    }
    Ok((ans1, ans2.unwrap().to_string()))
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
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn example4() {
        test_case(metadata, solve, 4);
    }

    #[test]
    fn example5() {
        test_case(metadata, solve, 5);
    }

    #[test]
    fn example6() {
        test_case(metadata, solve, 6);
    }

    #[test]
    fn example7() {
        test_case(metadata, solve, 7);
    }

    #[test]
    fn example8() {
        test_case(metadata, solve, 8);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(&["9", "5"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_empty_line() {
        test_invalid_msg(&[""], solve, "input must not be empty");
    }

    #[test]
    fn invalid_characters() {
        test_invalid_msg(&["12x"], solve, "input must contain only digits");
    }

    #[test]
    fn invalid_overflow() {
        test_invalid_msg(&["999999999999999999999999999999"], solve, "too large");
    }
}
