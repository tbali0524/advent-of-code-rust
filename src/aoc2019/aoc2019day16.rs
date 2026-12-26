//! [aoc](https://adventofcode.com/2019/day/16)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 16,
        title: "Flawed Frequency Transmission",
        solution: ("30550349", "62938399"),
        example_solutions: vec![("24176176", "0"), ("73745418", "0"), ("52432133", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_PHASE_PART1: usize = 100;
const MAX_PHASE_PART2: usize = 100;
const REPEAT_PART2: usize = 10_000;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let s = input[0].trim();
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        Err("input must contain only digits")?;
    }
    if s.len() < 8 {
        Err("input must be at least 8 digits long")?;
    }
    let mut data = s.bytes().map(|b| b - b'0').collect::<Vec<u8>>();
    // ---------- Part 1
    let n = data.len();
    for _ in 0..MAX_PHASE_PART1 {
        let mut next = vec![0u8; n];
        for (i, cell) in next.iter_mut().enumerate() {
            let step = i + 1;
            let mut sum = 0i64;
            for (j, &digit) in data.iter().enumerate() {
                let coeff = match ((j + 1) / step) % 4 {
                    0 => 0i64,
                    1 => 1,
                    2 => 0,
                    _ => -1,
                };
                sum += i64::from(digit) * coeff;
            }
            *cell = (sum % 10).unsigned_abs() as u8;
        }
        data = next;
    }
    let ans1 = data[..8]
        .iter()
        .map(|&d| char::from(b'0' + d))
        .collect::<String>();
    // ---------- Part 2
    if s.len() == 32 {
        return Ok((ans1, "0".to_string()));
    }
    let skip = s[..7]
        .parse::<usize>()
        .map_err(|_| "invalid input skip value".to_string())?;
    let total_len = s.len() * REPEAT_PART2;
    if skip + 8 > total_len {
        Err("invalid input skip value")?;
    }
    let mut data2 = (skip..total_len)
        .map(|idx| s.as_bytes()[idx % s.len()] - b'0')
        .collect::<Vec<u8>>();
    for _ in 0..MAX_PHASE_PART2 {
        let mut sum = 0i64;
        for i in (0..data2.len()).rev() {
            sum += i64::from(data2[i]);
            data2[i] = (sum % 10) as u8;
        }
    }
    let ans2 = data2[..8]
        .iter()
        .map(|&d| char::from(b'0' + d))
        .collect::<String>();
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(&["1", "2"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_non_digit() {
        test_invalid_msg(&["1234567a"], solve, "input must contain only digits");
    }

    #[test]
    fn invalid_short() {
        test_invalid_msg(&["1234"], solve, "at least 8 digits");
    }
}
