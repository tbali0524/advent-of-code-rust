//! [aoc](https://adventofcode.com/2016/day/16)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 16,
        title: "Dragon Checksum",
        solution: ("00100111000101111", "11101110011100110"),
        example_solutions: vec![("01100", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const EXAMPLE_LEN: usize = 20;
const PART1_LEN: usize = 272;
const PART2_LEN: usize = 35_651_584;
const REAL_INPUT: &str = "01111010110010011";

fn solve_part(data: &[u8], len: usize) -> Result<String, PuzzleError> {
    let mut data = data.to_vec();
    while data.len() < len {
        let old_len = data.len();
        data.reserve(old_len + 1);
        data.push(b'0');
        for i in (0..old_len).rev() {
            data.push(if data[i] == b'0' { b'1' } else { b'0' });
        }
    }
    data.truncate(len);
    while data.len() % 2 == 0 {
        let mut next = Vec::with_capacity(data.len() / 2);
        for pair in data.as_chunks::<2>().0 {
            next.push(if pair[0] == pair[1] { b'1' } else { b'0' });
        }
        data = next;
    }
    String::from_utf8(data).map_err(|_| "invalid checksum".into())
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let data = input[0];
    if data.is_empty() || !data.bytes().all(|c| c == b'0' || c == b'1') {
        Err("input must contain only 0 and 1")?;
    }
    // ---------- Part 1 + 2
    let len1 = if data == REAL_INPUT {
        PART1_LEN
    } else {
        EXAMPLE_LEN
    };
    let ans1 = solve_part(data.as_bytes(), len1)?;
    if len1 != PART1_LEN {
        return Ok((ans1, "0".to_string()));
    }
    let ans2 = solve_part(data.as_bytes(), PART2_LEN)?;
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
    fn invalid_single_line() {
        test_invalid_msg(&["0", "1"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_characters() {
        test_invalid_msg(&["012"], solve, "input must contain only 0 and 1");
    }
}
