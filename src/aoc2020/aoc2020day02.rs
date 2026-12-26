//! [aoc](https://adventofcode.com/2020/day/2)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 2,
        title: "Password Philosophy",
        solution: ("434", "509"),
        example_solutions: vec![("2", "1")],
        solve_method: SolveMethod::AITranslated,
    }
}

struct Policy<'a> {
    min: usize,
    max: usize,
    letter: u8,
    password: &'a str,
}

fn parse_input<'a>(input: PuzzleInput<'a>) -> Result<Vec<Policy<'a>>, PuzzleError> {
    input
        .iter()
        .map(|&line| {
            let parts = line.split(' ').collect::<Vec<_>>();
            if parts.len() != 3 {
                return Err(PuzzleError::from("invalid password policy line"));
            }
            let range = parts[0].split('-').collect::<Vec<_>>();
            if range.len() != 2 {
                return Err(PuzzleError::from("invalid password policy range"));
            }
            let min = range[0]
                .parse::<usize>()
                .map_err(|_| PuzzleError::from("invalid password policy range"))?;
            let max = range[1]
                .parse::<usize>()
                .map_err(|_| PuzzleError::from("invalid password policy range"))?;
            let letter_part = parts[1].as_bytes();
            if letter_part.len() != 2
                || letter_part[1] != b':'
                || !letter_part[0].is_ascii_alphabetic()
            {
                return Err(PuzzleError::from("invalid password policy letter"));
            }
            Ok(Policy {
                min,
                max,
                letter: letter_part[0],
                password: parts[2],
            })
        })
        .collect()
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let policies = parse_input(input)?;
    // ---------- Part 1
    let mut ans1 = 0;
    for policy in &policies {
        let count = policy
            .password
            .bytes()
            .filter(|&b| b == policy.letter)
            .count();
        if count >= policy.min && count <= policy.max {
            ans1 += 1;
        }
    }
    // ---------- Part 2
    let mut ans2 = 0;
    for policy in &policies {
        let password = policy.password.as_bytes();
        let mut matches = 0;
        if policy.min > 0
            && policy.min <= password.len()
            && password[policy.min - 1] == policy.letter
        {
            matches += 1;
        }
        if policy.max > 0
            && policy.max <= password.len()
            && password[policy.max - 1] == policy.letter
        {
            matches += 1;
        }
        if matches == 1 {
            ans2 += 1;
        }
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
    fn invalid_line() {
        test_invalid_msg(&["1-3 a"], solve, "invalid password policy line");
    }

    #[test]
    fn invalid_range() {
        test_invalid_msg(&["1 a: abcde"], solve, "invalid password policy range");
    }

    #[test]
    fn invalid_range_number() {
        test_invalid_msg(&["1-x a: abcde"], solve, "invalid password policy range");
    }

    #[test]
    fn invalid_letter() {
        test_invalid_msg(&["1-3 ab abcde"], solve, "invalid password policy letter");
    }
}
