//! [aoc](https://adventofcode.com/2026/day/4)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 4,
        title: "Perilous Pier",
        solution: ("8148", "1705"),
        example_solutions: vec![("16", "29"), ("31", "16")],
        solve_method: SolveMethod::AISolved,
    }
}

fn color_index(b: u8) -> Option<usize> {
    match b {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}

fn minimal_instructions(barcode: &str) -> Result<usize, crate::aoc::PuzzleError> {
    if barcode.is_empty() {
        Err("barcode must not be empty")?;
    }
    let n = barcode.len();
    let words = n.div_ceil(64);
    let mut positions: [Vec<u64>; 6] = std::array::from_fn(|_| vec![0u64; words]);
    let mut known = vec![0u64; words];
    for (i, b) in barcode.bytes().enumerate() {
        if b == b'?' {
            continue;
        }
        let color = color_index(b).ok_or_else(|| {
            format!(
                "barcode must contain only colors and `?`, found `{}`",
                b as char
            )
        })?;
        let word = i / 64;
        let bit = 1u64 << (i % 64);
        positions[color][word] |= bit;
        known[word] |= bit;
    }

    let mut has_conflict = vec![false; n];
    for (distance, conflict) in has_conflict.iter_mut().enumerate().skip(1) {
        let word_shift = distance / 64;
        let bit_shift = distance % 64;
        'color: for color_bits in &positions {
            for w in word_shift..words {
                let shifted = if bit_shift == 0 {
                    color_bits[w - word_shift]
                } else {
                    let mut value = color_bits[w - word_shift] << bit_shift;
                    if w > word_shift {
                        value |= color_bits[w - word_shift - 1] >> (64 - bit_shift);
                    }
                    value
                };
                if shifted & known[w] & !color_bits[w] != 0 {
                    *conflict = true;
                    break 'color;
                }
            }
        }
    }

    for period in 1..=n {
        if !(period..n).step_by(period).any(|d| has_conflict[d]) {
            return Ok(period);
        }
    }
    Ok(n)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must contain at least one line")?;
    }
    // ---------- Part 1
    let mut ans1 = 0;
    for &line in input {
        ans1 += minimal_instructions(line)?;
    }
    // ---------- Part 2
    let barcode = input.concat();
    let ans2 = minimal_instructions(&barcode)?;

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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must contain at least one line");
    }

    #[test]
    fn invalid_char() {
        test_invalid_msg(
            &["ro?x"],
            solve,
            "barcode must contain only colors and `?`, found `x`",
        );
    }
}
