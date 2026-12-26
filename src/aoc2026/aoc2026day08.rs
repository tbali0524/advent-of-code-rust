//! [aoc](https://adventofcode.com/2026/day/8)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const PART2_OFFSET: u64 = 100_000_000_000_000;

struct Puzzle {
    seed: Vec<u8>,
    start: u64,
    length: u64,
}

fn parse_input(input: PuzzleInput) -> Result<Puzzle, PuzzleError> {
    if input.is_empty() {
        Err("input must contain seed, start and length")?;
    }
    let mut seed = None;
    let mut start = None;
    let mut length = None;
    for raw_line in input {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("invalid line `{line}`"))?;
        let value = value.trim();
        match key.trim() {
            "Seed" => {
                if seed.is_some() {
                    Err("duplicate Seed line")?;
                }
                if value.is_empty() || !value.bytes().all(|b| b.is_ascii_alphabetic()) {
                    Err(format!("invalid seed `{value}`"))?;
                }
                seed = Some(value.as_bytes().to_vec());
            }
            "Password start" => {
                if start.is_some() {
                    Err("duplicate Password start line")?;
                }
                let parsed = value
                    .parse::<u64>()
                    .map_err(|_| format!("invalid password start `{value}`"))?;
                if parsed == 0 {
                    Err("password start must be positive")?;
                }
                start = Some(parsed);
            }
            "Password length" => {
                if length.is_some() {
                    Err("duplicate Password length line")?;
                }
                let parsed = value
                    .parse::<u64>()
                    .map_err(|_| format!("invalid password length `{value}`"))?;
                if parsed == 0 {
                    Err("password length must be positive")?;
                }
                length = Some(parsed);
            }
            _ => Err(format!("unknown field `{}`", key.trim()))?,
        }
    }
    Ok(Puzzle {
        seed: seed.ok_or("missing Seed line")?,
        start: start.ok_or("missing Password start line")?,
        length: length.ok_or("missing Password length line")?,
    })
}

/// Smallest `n` such that `n * (n + 1) / 2 >= need`.
fn min_triangular_index(need: u64) -> u64 {
    let mut n = ((((need as f64) * 8.0 + 1.0).sqrt() - 1.0) / 2.0).ceil() as u64;
    while ((n as u128) * (n as u128 + 1) / 2) < need as u128 {
        n += 1;
    }
    while n > 0 && (((n - 1) as u128) * (n as u128) / 2) >= need as u128 {
        n -= 1;
    }
    n
}

/// Returns the 1-based `pos`-th character of the fully extended string.
fn char_at(seed: &[u8], mut pos: u64) -> u8 {
    let base_len = seed.len() as u64;
    loop {
        if pos <= base_len {
            return seed[(pos - 1) as usize];
        }
        let need = pos - base_len;
        let n = min_triangular_index(need);
        let start_len = base_len + (n - 1) * n / 2;
        let j = pos - start_len;
        // Block n is the reverse of positions n..=2n-1 of the previous string.
        pos = 2 * n - j;
    }
}

fn read_password(seed: &[u8], start: u64, length: u64) -> Result<String, PuzzleError> {
    let end = start
        .checked_add(length - 1)
        .ok_or("password range overflows")?;
    let mut result = String::new();
    for pos in start..=end {
        result.push(char_at(seed, pos) as char);
    }
    Ok(result)
}

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 8,
        title: "Word Pass",
        solution: ("fhdfgshdrwgshqhd", "frwhsgfdqfrwgsdh"),
        example_solutions: vec![("dceacbed", "edebcaac")],
        solve_method: SolveMethod::AISolved,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let puzzle = parse_input(input)?;
    // ---------- Part 1
    let ans1 = read_password(&puzzle.seed, puzzle.start, puzzle.length)?;
    // ---------- Part 2
    let start2 = puzzle
        .start
        .checked_add(PART2_OFFSET)
        .ok_or("password start overflows")?;
    let ans2 = read_password(&puzzle.seed, start2, puzzle.length)?;

    Ok((ans1, ans2))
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
        test_invalid_msg(&[], solve, "input must contain seed, start and length");
    }

    #[test]
    fn invalid_seed() {
        test_invalid_msg(
            &["Seed: abc1", "Password start: 1", "Password length: 1"],
            solve,
            "invalid seed `abc1`",
        );
    }

    #[test]
    fn invalid_line() {
        test_invalid_msg(
            &["Seed abcde", "Password start: 1", "Password length: 1"],
            solve,
            "invalid line `Seed abcde`",
        );
    }

    #[test]
    fn invalid_missing_field() {
        test_invalid_msg(
            &["Seed: abcde", "Password start: 1"],
            solve,
            "missing Password length line",
        );
    }
}
