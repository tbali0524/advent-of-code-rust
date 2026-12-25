//! [aoc](https://adventofcode.com/2026/day/5)

use std::collections::HashSet;

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 5,
        title: "Rhythmic Factory",
        solution: ("17893", "45651060"),
        example_solutions: vec![("4268", "35332647")],
        solve_method: SolveMethod::AISolved,
    }
}

#[derive(Clone)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

fn parse_number(s: &str) -> Result<u64, PuzzleError> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        Err(format!("expected a non-negative integer, found `{s}`"))?;
    }
    s.parse::<u64>()
        .map_err(|_| format!("invalid number `{s}`").into())
}

fn parse_button(token: &str) -> Result<Button, PuzzleError> {
    let label = token
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or("each button must be enclosed in `[` and `]`")?;
    if label == "oct" {
        return Ok(Button::Octal);
    }
    if label == "bksp" {
        return Ok(Button::Backspace);
    }
    if let Some(rest) = label.strip_prefix('*') {
        return Ok(Button::Multiply(parse_number(rest)?));
    }
    if let Some(rest) = label.strip_prefix('/') {
        let divisor = parse_number(rest)?;
        if divisor == 0 {
            Err("divisor must be positive")?;
        }
        return Ok(Button::Divide(divisor));
    }
    if let Some((from, to)) = label.split_once("->") {
        parse_number(from)?;
        parse_number(to)?;
        return Ok(Button::Replace(from.to_owned(), to.to_owned()));
    }
    Ok(Button::Append(parse_number(label)?))
}

fn apply_button(button: &Button, value: u64, max_value: u64) -> u64 {
    let result = match button {
        Button::Append(append) => {
            if value == 0 {
                Some(*append)
            } else {
                let digits = if *append == 0 { 1 } else { append.ilog10() + 1 };
                10u64
                    .checked_pow(digits)
                    .and_then(|factor| value.checked_mul(factor))
                    .and_then(|v| v.checked_add(*append))
            }
        }
        Button::Multiply(multiplier) => value.checked_mul(*multiplier),
        Button::Divide(divisor) => Some(value / divisor),
        Button::Replace(from, to) => value.to_string().replace(from, to).parse::<u64>().ok(),
        Button::Octal => format!("{value:o}").parse::<u64>().ok(),
        Button::Backspace => Some(value / 10),
    };
    match result {
        Some(next) if next <= max_value => next,
        _ => value,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must contain only a single line")?;
    }
    let mut buttons = Vec::new();
    for token in input[0].split_whitespace() {
        buttons.push(parse_button(token)?);
    }
    if buttons.is_empty() {
        Err("input must contain at least one button")?;
    }
    // ---------- Part 1
    let mut reachable = HashSet::new();
    reachable.insert(0u64);
    let mut frontier = vec![0u64];
    for _ in 0..3 {
        let mut next_frontier = Vec::new();
        for &value in &frontier {
            for button in &buttons {
                let next = apply_button(button, value, u64::MAX);
                if reachable.insert(next) {
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
    }
    let ans1: u64 = reachable.iter().sum();
    // ---------- Part 2
    const MAX_SCREEN: u64 = 9999;
    let mut visited = vec![false; MAX_SCREEN as usize + 1];
    let mut queue = vec![0u64];
    let mut head = 0;
    visited[0] = true;
    let mut ans2 = 0u64;
    while head < queue.len() {
        let value = queue[head];
        head += 1;
        ans2 += value;
        for button in &buttons {
            let next = apply_button(button, value, MAX_SCREEN);
            let idx = next as usize;
            if !visited[idx] {
                visited[idx] = true;
                queue.push(next);
            }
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
    fn invalid_multiple_lines() {
        test_invalid_msg(
            &["[1]", "[2]"],
            solve,
            "input must contain only a single line",
        );
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[""], solve, "input must contain at least one button");
    }

    #[test]
    fn invalid_button() {
        test_invalid_msg(
            &["[abc]"],
            solve,
            "expected a non-negative integer, found `abc`",
        );
    }
}
