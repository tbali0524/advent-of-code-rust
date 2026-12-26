//! [aoc](https://adventofcode.com/2018/day/2)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 2,
        title: "Inventory Management System",
        solution: ("7470", "kqzxdenujwcstybmgvyiofrrd"),
        example_solutions: vec![("12", "0"), ("0", "fgij")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    for &line in input {
        if line.is_empty() {
            Err("input lines must not be empty")?;
        }
        if !line.bytes().all(|b| b.is_ascii_lowercase()) {
            Err(format!(
                "input lines must contain only lowercase ASCII letters, found `{line}`"
            ))?;
        }
    }
    // ---------- Part 1
    let mut twos = 0u32;
    let mut threes = 0u32;
    for &line in input {
        let mut counts = [0u8; 26];
        for b in line.bytes() {
            counts[usize::from(b - b'a')] += 1;
        }
        if counts.contains(&2) {
            twos += 1;
        }
        if counts.contains(&3) {
            threes += 1;
        }
    }
    let ans1 = twos * threes;
    // ---------- Part 2
    let mut ans2 = String::new();
    'outer: for &id1 in input {
        for &id2 in input {
            let common = id1
                .bytes()
                .zip(id2.bytes())
                .filter_map(|(a, b)| (a == b).then_some(char::from(a)))
                .collect::<String>();
            if common.len() == id1.len() - 1 {
                ans2 = common;
                break 'outer;
            }
        }
    }
    Ok((ans1.to_string(), ans2))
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_empty_line() {
        test_invalid_msg(&["abc", ""], solve, "input lines must not be empty");
    }

    #[test]
    fn invalid_characters() {
        test_invalid_msg(&["abc1"], solve, "lowercase ASCII letters");
    }
}
