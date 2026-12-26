//! [aoc](https://adventofcode.com/2021/day/3)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 3,
        title: "Binary Diagnostic",
        solution: ("3813416", "2990784"),
        example_solutions: vec![("198", "230")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn most_common_bit(numbers: &[u64], pos: usize) -> u64 {
    let count_ones = numbers.iter().filter(|&&n| ((n >> pos) & 1) == 1).count();
    if 2 * count_ones >= numbers.len() {
        1
    } else {
        0
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let count_bits = input[0].len();
    if count_bits == 0 {
        return Err("input lines must not be empty".into());
    }
    if count_bits > 63 {
        return Err("binary numbers must have at most 63 bits".into());
    }
    let mut start_numbers = Vec::with_capacity(input.len());
    for &line in input {
        if line.len() != count_bits {
            return Err("all input lines must have the same length".into());
        }
        if !line.chars().all(|c| c == '0' || c == '1') {
            return Err(format!("input must contain only binary digits, found `{line}`").into());
        }
        let value =
            u64::from_str_radix(line, 2).map_err(|_| format!("invalid binary number `{line}`"))?;
        start_numbers.push(value);
    }
    // ---------- Part 1
    let mut gamma = 0u64;
    for pos in 0..count_bits {
        gamma |= most_common_bit(&start_numbers, pos) << pos;
    }
    let all_ones = (1u64 << count_bits) - 1;
    let ans1 = gamma * (all_ones - gamma);
    // ---------- Part 2
    let mut numbers = start_numbers.clone();
    let mut pos = count_bits;
    while pos > 0 && numbers.len() > 1 {
        pos -= 1;
        let target = most_common_bit(&numbers, pos);
        numbers.retain(|&x| ((x >> pos) & 1) == target);
    }
    if numbers.len() != 1 {
        return Err("oxygen generator rating could not be determined".into());
    }
    let oxygen = numbers[0];
    let mut numbers = start_numbers;
    let mut pos = count_bits;
    while pos > 0 && numbers.len() > 1 {
        pos -= 1;
        let target = 1 - most_common_bit(&numbers, pos);
        numbers.retain(|&x| ((x >> pos) & 1) == target);
    }
    if numbers.len() != 1 {
        return Err("CO2 scrubber rating could not be determined".into());
    }
    let co2 = numbers[0];
    let ans2 = oxygen * co2;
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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_lengths() {
        test_invalid_msg(&["010", "10"], solve, "same length");
    }

    #[test]
    fn invalid_binary_digit() {
        test_invalid_msg(&["012"], solve, "only binary digits");
    }
}
