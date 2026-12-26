//! [aoc](https://adventofcode.com/2021/day/10)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 10,
        title: "Syntax Scoring",
        solution: ("265527", "3969823589"),
        example_solutions: vec![("26397", "288957")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn matching_close(opening: char) -> Option<char> {
    match opening {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '<' => Some('>'),
        _ => None,
    }
}

fn score_part1(closing: char) -> Option<u64> {
    match closing {
        ')' => Some(3),
        ']' => Some(57),
        '}' => Some(1197),
        '>' => Some(25137),
        _ => None,
    }
}

fn score_part2(closing: char) -> Option<u64> {
    match closing {
        ')' => Some(1),
        ']' => Some(2),
        '}' => Some(3),
        '>' => Some(4),
        _ => None,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input + Part 1 + Part 2
    let mut ans1 = 0u64;
    let mut scores = Vec::new();
    for (idx, line) in input.iter().enumerate() {
        let mut stack = Vec::new();
        let mut is_corrupted = false;
        for c in line.chars() {
            if matching_close(c).is_some() {
                stack.push(c);
                continue;
            }
            let Some(corrupted_score) = score_part1(c) else {
                return Err(format!("invalid input character in line {}", idx + 1).into());
            };
            let Some(opening) = stack.pop() else {
                return Err(format!(
                    "invalid input: unmatched closing bracket in line {}",
                    idx + 1
                )
                .into());
            };
            if matching_close(opening) != Some(c) {
                ans1 += corrupted_score;
                is_corrupted = true;
                break;
            }
        }
        if is_corrupted {
            continue;
        }
        let mut score = 0u64;
        while let Some(opening) = stack.pop() {
            let closing = matching_close(opening).ok_or("invalid input")?;
            score = score * 5 + score_part2(closing).ok_or("invalid input")?;
        }
        scores.push(score);
    }
    if scores.is_empty() {
        Err("input must contain at least one incomplete line")?;
    }
    scores.sort_unstable();
    let ans2 = scores[scores.len() / 2];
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
    fn invalid_character() {
        test_invalid_msg(&["(ab)"], solve, "invalid input character");
    }

    #[test]
    fn invalid_unmatched_closing() {
        test_invalid_msg(&[")"], solve, "unmatched closing bracket");
    }
}
