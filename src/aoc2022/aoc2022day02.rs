//! [aoc](https://adventofcode.com/2022/day/2)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 2,
        title: "Rock Paper Scissors",
        solution: ("12156", "10835"),
        example_solutions: vec![("15", "12")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn shape_point(shape: char) -> Option<i32> {
    match shape {
        'X' => Some(1),
        'Y' => Some(2),
        'Z' => Some(3),
        _ => None,
    }
}

fn outcome(opponent: char, mine: char) -> Option<i32> {
    match (opponent, mine) {
        ('A', 'X') => Some(3),
        ('A', 'Y') => Some(6),
        ('A', 'Z') => Some(0),
        ('B', 'X') => Some(0),
        ('B', 'Y') => Some(3),
        ('B', 'Z') => Some(6),
        ('C', 'X') => Some(6),
        ('C', 'Y') => Some(0),
        ('C', 'Z') => Some(3),
        _ => None,
    }
}

fn move_needed(opponent: char, result: char) -> Option<char> {
    match (opponent, result) {
        ('A', 'X') => Some('Z'),
        ('A', 'Y') => Some('X'),
        ('A', 'Z') => Some('Y'),
        ('B', 'X') => Some('X'),
        ('B', 'Y') => Some('Y'),
        ('B', 'Z') => Some('Z'),
        ('C', 'X') => Some('Y'),
        ('C', 'Y') => Some('Z'),
        ('C', 'Z') => Some('X'),
        _ => None,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut rounds = Vec::with_capacity(input.len());
    for &line in input {
        let chars = line.chars().collect::<Vec<_>>();
        if chars.len() != 3 || chars[1] != ' ' {
            return Err(format!("input line must be in `A X` format, found `{line}`").into());
        }
        let opponent = chars[0];
        let code = chars[2];
        if !matches!(opponent, 'A'..='C') {
            return Err(format!("opponent move must be A, B or C, found `{opponent}`").into());
        }
        if !matches!(code, 'X'..='Z') {
            return Err(format!("second column must be X, Y or Z, found `{code}`").into());
        }
        rounds.push((opponent, code));
    }
    // ---------- Part 1
    let mut ans1 = 0;
    for &(opponent, mine) in &rounds {
        ans1 += outcome(opponent, mine).unwrap_or(0) + shape_point(mine).unwrap_or(0);
    }
    // ---------- Part 2
    let mut ans2 = 0;
    for &(opponent, result) in &rounds {
        let mine = move_needed(opponent, result).unwrap_or('-');
        ans2 += outcome(opponent, mine).unwrap_or(0) + shape_point(mine).unwrap_or(0);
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
    fn invalid_format() {
        test_invalid_msg(&["AX"], solve, "input line must be in `A X` format");
    }

    #[test]
    fn invalid_opponent() {
        test_invalid_msg(&["D X"], solve, "opponent move must be A, B or C");
    }

    #[test]
    fn invalid_second_column() {
        test_invalid_msg(&["A W"], solve, "second column must be X, Y or Z");
    }
}
