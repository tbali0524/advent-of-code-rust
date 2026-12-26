//! [aoc](https://adventofcode.com/2016/day/14)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use rayon::prelude::*;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 14,
        title: "One-Time Pad",
        solution: ("25427", "22045"),
        example_solutions: vec![("22728", "22551")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_DISTANCE: usize = 1000;
const MAX_KEY: usize = 64;
const REPEAT_PART2: usize = 2016;
const BATCH_SIZE: usize = 2048;
const HEX_DIGITS: [u8; 16] = *b"0123456789abcdef";

fn digest_to_hex(digest: &[u8; 16]) -> [u8; 32] {
    let mut hex = [0u8; 32];
    for (i, &byte) in digest.iter().enumerate() {
        hex[2 * i] = HEX_DIGITS[(byte >> 4) as usize];
        hex[2 * i + 1] = HEX_DIGITS[(byte & 0xf) as usize];
    }
    hex
}

fn stretched_hash(salt: &str, idx: usize, repeat: usize) -> [u8; 32] {
    let mut hash = digest_to_hex(&md5::compute(format!("{salt}{idx}")).0);
    for _ in 0..repeat {
        hash = digest_to_hex(&md5::compute(hash).0);
    }
    hash
}

fn digit_index(digit: u8) -> usize {
    if digit.is_ascii_digit() {
        (digit - b'0') as usize
    } else {
        (digit - b'a') as usize + 10
    }
}

fn update_last_seen_five(hash: &[u8; 32], idx: i64, last_seen_five: &mut [i64; 16]) {
    for i in 0..=hash.len() - 5 {
        let window = &hash[i..i + 5];
        if window.iter().all(|&c| c == window[0]) {
            last_seen_five[digit_index(window[0])] = idx;
        }
    }
}

fn ensure_hashes(hashes: &mut Vec<[u8; 32]>, salt: &str, repeat: usize, needed: usize) {
    if hashes.len() >= needed {
        return;
    }
    let start = hashes.len();
    let end = needed.max(start + BATCH_SIZE);
    let batch = (start..end)
        .into_par_iter()
        .map(|idx| stretched_hash(salt, idx, repeat))
        .collect::<Vec<_>>();
    hashes.extend(batch);
}

fn solve_part(salt: &str, repeat: usize) -> Result<usize, PuzzleError> {
    let mut hashes = Vec::new();
    let mut last_seen_five = [-1i64; 16];
    ensure_hashes(&mut hashes, salt, repeat, MAX_DISTANCE);
    for (idx, hash) in hashes.iter().take(MAX_DISTANCE).enumerate() {
        update_last_seen_five(hash, idx as i64, &mut last_seen_five);
    }
    let mut count = 0usize;
    let mut idx = 0usize;
    loop {
        let idx_next = idx + MAX_DISTANCE;
        ensure_hashes(&mut hashes, salt, repeat, idx_next + 1);
        update_last_seen_five(&hashes[idx_next], idx_next as i64, &mut last_seen_five);
        let hash = &hashes[idx];
        if let Some(i) = (2..hash.len()).find(|&i| hash[i] == hash[i - 1] && hash[i] == hash[i - 2])
        {
            let digit = hash[i];
            if last_seen_five[digit_index(digit)] > idx as i64 {
                count += 1;
                if count == MAX_KEY {
                    return Ok(idx);
                }
            }
        }
        idx += 1;
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let salt = input[0].trim();
    // ---------- Part 1 + 2
    let ans1 = solve_part(salt, 0)?;
    let ans2 = solve_part(salt, REPEAT_PART2)?;
    Ok((ans1.to_string(), ans2.to_string()))
}

// ------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::aoc::runner::tests::*;

    // Hashing with 2016 extra MD5 rounds is too slow in debug builds.
    #[test]
    #[ignore]
    fn example1() {
        test_case(metadata, solve, 1);
    }

    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
    }
}
