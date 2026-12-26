//! [aoc](https://adventofcode.com/2021/day/8)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 8,
        title: "Seven Segment Search",
        solution: ("383", "998900"),
        example_solutions: vec![("0", "5353"), ("26", "61229")],
        solve_method: SolveMethod::AITranslated,
    }
}

const DIGIT_SEGMENTS: [&[usize]; 10] = [
    &[0, 1, 2, 4, 5, 6],
    &[2, 5],
    &[0, 2, 3, 4, 6],
    &[0, 2, 3, 5, 6],
    &[1, 2, 3, 5],
    &[0, 1, 3, 5, 6],
    &[0, 1, 3, 4, 5, 6],
    &[0, 2, 5],
    &[0, 1, 2, 3, 4, 5, 6],
    &[0, 1, 2, 3, 5, 6],
];

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut digit_patterns = Vec::with_capacity(input.len());
    let mut outputs = Vec::with_capacity(input.len());
    for (idx, line) in input.iter().enumerate() {
        let parts = line.split(" | ").collect::<Vec<_>>();
        if parts.len() != 2 {
            Err(format!("invalid input at line {}", idx + 1))?;
        }
        let mut patterns = Vec::with_capacity(10);
        for pattern in parts[0].split(' ') {
            if pattern.is_empty()
                || pattern.len() > 7
                || !pattern.chars().all(|c| matches!(c, 'a'..='g'))
            {
                Err(format!("invalid input at line {}", idx + 1))?;
            }
            let mut letters = pattern.chars().collect::<Vec<_>>();
            letters.sort_unstable();
            patterns.push(letters);
        }
        if patterns.len() != 10 {
            Err(format!(
                "invalid input: expected 10 signal patterns at line {}",
                idx + 1
            ))?;
        }
        patterns.sort_by_key(Vec::len);
        digit_patterns.push(patterns);

        let mut line_outputs = Vec::with_capacity(4);
        for pattern in parts[1].split(' ') {
            if pattern.is_empty()
                || pattern.len() > 7
                || !pattern.chars().all(|c| matches!(c, 'a'..='g'))
            {
                Err(format!("invalid input at line {}", idx + 1))?;
            }
            let mut letters = pattern.chars().collect::<Vec<_>>();
            letters.sort_unstable();
            line_outputs.push(letters.into_iter().collect::<String>());
        }
        if line_outputs.len() != 4 {
            Err(format!(
                "invalid input: expected 4 output patterns at line {}",
                idx + 1
            ))?;
        }
        outputs.push(line_outputs);
    }
    // ---------- Part 1
    let mut ans1 = 0u64;
    for line_outputs in &outputs {
        for pattern in line_outputs {
            if [2, 3, 4, 7].contains(&pattern.len()) {
                ans1 += 1;
            }
        }
    }
    // ---------- Part 2
    let mut ans2 = 0u64;
    for (idx, patterns) in digit_patterns.iter().enumerate() {
        let segments0 = patterns[1]
            .iter()
            .copied()
            .find(|c| !patterns[0].contains(c))
            .ok_or("invalid input: cannot determine segment 0")?;
        let mut freq = HashMap::new();
        for pattern in patterns {
            for &c in pattern {
                *freq.entry(c).or_insert(0usize) += 1;
            }
        }
        let find_by_freq = |count: usize, exclude: &[char]| -> Option<char> {
            let mut result = None;
            for (&c, &n) in &freq {
                if n == count && !exclude.contains(&c) {
                    result = Some(c);
                    break;
                }
            }
            result
        };
        let segments2 =
            find_by_freq(8, &[segments0]).ok_or("invalid input: cannot determine segment 2")?;
        let segments1 = find_by_freq(6, &[]).ok_or("invalid input: cannot determine segment 1")?;
        let segments4 = find_by_freq(4, &[]).ok_or("invalid input: cannot determine segment 4")?;
        let segments5 = find_by_freq(9, &[]).ok_or("invalid input: cannot determine segment 5")?;
        let segments3 = patterns[2]
            .iter()
            .copied()
            .find(|c| !patterns[0].contains(c) && *c != segments1)
            .ok_or("invalid input: cannot determine segment 3")?;
        let segments6 =
            find_by_freq(7, &[segments3]).ok_or("invalid input: cannot determine segment 6")?;
        let segments = [
            segments0, segments1, segments2, segments3, segments4, segments5, segments6,
        ];

        let mut map = HashMap::new();
        for (digit, digit_segments) in DIGIT_SEGMENTS.iter().enumerate() {
            let mut digit_chars = digit_segments
                .iter()
                .map(|&segment_idx| segments[segment_idx])
                .collect::<Vec<_>>();
            digit_chars.sort_unstable();
            let key = digit_chars.into_iter().collect::<String>();
            let _ = map.insert(key, digit as u64);
        }

        let mut value = 0u64;
        for pattern in &outputs[idx] {
            let digit = map
                .get(pattern)
                .copied()
                .ok_or("invalid input: unknown output pattern")?;
            value = 10 * value + digit;
        }
        ans2 += value;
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_missing_separator() {
        test_invalid_msg(&["a | b"], solve, "invalid input");
    }

    #[test]
    fn invalid_pattern_count() {
        test_invalid_msg(
            &["ab bc cd de ef fg ga ab bc | ab bc cd de"],
            solve,
            "expected 10 signal patterns",
        );
    }

    #[test]
    fn invalid_signal_character() {
        test_invalid_msg(
            &["ab bc cd de ef fg gh ha ab bc cd | ab bc cd de"],
            solve,
            "invalid input",
        );
    }
}
