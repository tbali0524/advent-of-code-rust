//! [aoc](https://adventofcode.com/2026/day/2)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 2,
        title: "Fulminating Farmland",
        solution: ("3963", "6427"),
        example_solutions: vec![
            ("16", "0"),
            ("11", "0"),
            ("30", "0"),
            ("35", "0"),
            ("0", "32"),
            ("0", "33"),
            ("0", "55"),
            ("0", "103"),
        ],
        solve_method: SolveMethod::ManualTranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must contain only a single line")?;
    }
    // ---------- Part 1
    let chars = input[0].chars().collect::<Vec<_>>();
    let ans1 = sim_robot(&chars)?;
    // ---------- Part 2
    let mut sorted = chars.clone();
    sorted.sort_by(|a, b| {
        let idx_a = "rvbgyo".find(*a).unwrap();
        let idx_b = "rvbgyo".find(*b).unwrap();
        idx_a.partial_cmp(&idx_b).unwrap()
    });
    // usort($sorted, static fn ($a, $b) => (strpos('rvbgyo', $a) ?: 0) <=> (strpos('rvbgyo', $b) ?: 0));
    let ans2 = sim_robot(&sorted)?;

    Ok((ans1.to_string(), ans2.to_string()))
}

fn sim_robot(chars: &[char]) -> Result<usize, PuzzleError> {
    let mut ans = 0;
    let mut idx = 0;
    for c in chars.iter() {
        let next = "roygbv"
            .find(*c)
            .ok_or("input must contain only chars `roygbv`")?;
        let mut delta = (next + 6 - idx) % 6;
        if delta == 0 {
            delta = 6;
        }
        ans += delta;
        idx = next;
    }
    Ok(ans)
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
    fn invalid_must_contain_1_line() {
        test_invalid_msg(
            &[&"obbvb", &"obbvb"],
            solve,
            "input must contain only a single line",
        );
    }

    #[test]
    fn invalid_must_contain_only_allowed_chars() {
        test_invalid_msg(&[&"z"], solve, "input must contain only chars `roygbv`");
    }
}
