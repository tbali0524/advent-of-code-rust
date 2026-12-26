//! [aoc](https://adventofcode.com/2020/day/6)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 6,
        title: "Custom Customs",
        solution: ("6291", "3052"),
        example_solutions: vec![("11", "6")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err(PuzzleError::from("input must not be empty"));
    }
    let mut groups: Vec<Vec<&str>> = vec![Vec::new()];
    for &raw_line in input {
        let line = raw_line.trim();
        if line.is_empty() {
            groups.push(Vec::new());
            continue;
        }
        if !line.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(PuzzleError::from(
                "group answers may contain only lowercase letters",
            ));
        }
        groups.last_mut().unwrap().push(line);
    }
    // ---------- Part 1
    let mut ans1 = 0;
    for group in &groups {
        let mut seen = [false; 26];
        for &line in group {
            for b in line.bytes() {
                seen[usize::from(b - b'a')] = true;
            }
        }
        ans1 += seen.iter().filter(|&&present| present).count();
    }
    // ---------- Part 2
    let mut ans2 = 0;
    for group in &groups {
        if group.is_empty() {
            continue;
        }
        let mut counts = [0usize; 26];
        for &line in group {
            for b in line.bytes() {
                counts[usize::from(b - b'a')] += 1;
            }
        }
        ans2 += counts.iter().filter(|&&count| count == group.len()).count();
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(
            &["abC"],
            solve,
            "group answers may contain only lowercase letters",
        );
    }
}
