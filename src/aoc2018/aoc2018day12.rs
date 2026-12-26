//! [aoc](https://adventofcode.com/2018/day/12)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 12,
        title: "Subterranean Sustainability",
        solution: ("3915", "4900000001793"),
        example_solutions: vec![("325", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_TURNS_PART1: u64 = 20;
const MAX_TURNS_PART2: u64 = 50_000_000_000;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() < 3 {
        Err("input must have at least 3 lines")?;
    }
    let init_state = input[0]
        .strip_prefix("initial state: ")
        .ok_or("first line must start with `initial state: `")?;
    if init_state.is_empty() {
        Err("initial state must not be empty")?;
    }
    if !init_state.bytes().all(|b| b == b'#' || b == b'.') {
        Err("initial state must contain only `#` and `.`")?;
    }
    if !input[1].is_empty() {
        Err("second line must be empty")?;
    }
    let mut rules: HashMap<String, u8> = HashMap::new();
    for &line in &input[2..] {
        let (pattern, result) = line
            .split_once(" => ")
            .ok_or_else(|| format!("invalid rule line `{line}`, expected `..... => .`"))?;
        if pattern.len() != 5
            || !pattern.bytes().all(|b| b == b'#' || b == b'.')
            || result.len() != 1
            || !(result == "." || result == "#")
        {
            Err(format!("invalid rule line `{line}`, expected `..... => .`"))?;
        }
        rules.insert(pattern.to_string(), result.as_bytes()[0]);
    }
    // ---------- Part 1 + 2
    let mut ans1 = 0i64;
    let mut state = init_state.as_bytes().to_vec();
    let mut start_pos = 0i64;
    let mut memo: HashMap<Vec<u8>, (u64, i64)> = HashMap::new();
    memo.insert(state.clone(), (0, start_pos));
    let mut found_cycle = false;
    let mut turn: u64 = 0;
    while turn < MAX_TURNS_PART2 {
        let mut extended = Vec::with_capacity(state.len() + 8);
        extended.extend_from_slice(b"....");
        extended.extend_from_slice(&state);
        extended.extend_from_slice(b"....");
        let mut new_state = Vec::with_capacity(state.len() + 4);
        for i in 0..extended.len() - 4 {
            let pattern = std::str::from_utf8(&extended[i..i + 5]).expect("state is ASCII");
            new_state.push(*rules.get(pattern).unwrap_or(&b'.'));
        }
        start_pos -= 2;
        if let Some(from) = new_state.iter().position(|&b| b == b'#') {
            let to = new_state
                .iter()
                .rposition(|&b| b == b'#')
                .expect("state contains a plant");
            start_pos += from as i64;
            state = new_state[from..=to].to_vec();
        } else {
            state.clear();
        }
        if turn == MAX_TURNS_PART1 - 1 {
            for (i, &b) in state.iter().enumerate() {
                if b == b'#' {
                    ans1 += i as i64 + start_pos;
                }
            }
        }
        if turn >= MAX_TURNS_PART1 - 1 && !found_cycle {
            if let Some(&(prev_turn, prev_start_pos)) = memo.get(&state) {
                found_cycle = true;
                let cycle_len = turn - prev_turn;
                let cycle_count = (MAX_TURNS_PART2 - turn - 1) / cycle_len;
                turn += cycle_count * cycle_len;
                start_pos += cycle_count as i64 * (start_pos - prev_start_pos);
            } else {
                memo.insert(state.clone(), (turn, start_pos));
            }
        }
        turn += 1;
    }
    let mut ans2 = 0i64;
    for (i, &b) in state.iter().enumerate() {
        if b == b'#' {
            ans2 += i as i64 + start_pos;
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
    fn invalid_short_input() {
        test_invalid_msg(
            &["initial state: #"],
            solve,
            "input must have at least 3 lines",
        );
    }

    #[test]
    fn invalid_initial_state_prefix() {
        test_invalid_msg(
            &["state: #", "", "..... => ."],
            solve,
            "first line must start with",
        );
    }

    #[test]
    fn invalid_missing_blank_line() {
        test_invalid_msg(
            &["initial state: #", "x", "..... => ."],
            solve,
            "second line must be empty",
        );
    }

    #[test]
    fn invalid_rule() {
        test_invalid_msg(
            &["initial state: #", "", ".... => ."],
            solve,
            "invalid rule line",
        );
    }
}
