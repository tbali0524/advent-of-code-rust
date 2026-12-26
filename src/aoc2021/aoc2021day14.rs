//! [aoc](https://adventofcode.com/2021/day/14)

use std::collections::HashMap;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const MAX_STEPS_PART1: usize = 10;
const MAX_STEPS_PART2: usize = 40;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 14,
        title: "Extended Polymerization",
        solution: ("2988", "3572761917024"),
        example_solutions: vec![("1588", "2188189693529")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() < 3 {
        Err("input must have at least 3 lines")?;
    }
    let template = input[0].as_bytes();
    if template.len() < 2 {
        Err("polymer template must have at least 2 elements")?;
    }
    if !input[1].is_empty() {
        Err("second input line must be empty")?;
    }
    let mut rules = HashMap::new();
    for &line in &input[2..] {
        let bytes = line.as_bytes();
        if bytes.len() != 7 || bytes.get(2..6) != Some(b" -> ".as_slice()) {
            Err(format!("invalid rule: `{line}`"))?;
        }
        rules.insert((bytes[0], bytes[1]), bytes[6]);
    }
    // ---------- Part 1
    let mut polymer = template.to_vec();
    for _ in 0..MAX_STEPS_PART1 {
        let mut next_polymer = Vec::with_capacity(polymer.len() * 2);
        next_polymer.push(polymer[0]);
        for pair in polymer.windows(2) {
            if let Some(&middle) = rules.get(&(pair[0], pair[1])) {
                next_polymer.push(middle);
            }
            next_polymer.push(pair[1]);
        }
        polymer = next_polymer;
    }
    let mut counts = [0u64; 256];
    for &element in &polymer {
        counts[usize::from(element)] += 1;
    }
    let min_count = counts.iter().filter(|&&c| c > 0).min().copied().unwrap();
    let max_count = counts.iter().filter(|&&c| c > 0).max().copied().unwrap();
    let ans1 = max_count - min_count;
    // ---------- Part 2
    let first = template[0];
    let last = *template.last().unwrap();
    let mut pairs: HashMap<(u8, u8), u64> = HashMap::new();
    for pair in template.windows(2) {
        *pairs.entry((pair[0], pair[1])).or_insert(0) += 1;
    }
    for _ in 0..MAX_STEPS_PART2 {
        let mut next_pairs: HashMap<(u8, u8), u64> = HashMap::new();
        for (&(a, b), &count) in &pairs {
            if let Some(&middle) = rules.get(&(a, b)) {
                *next_pairs.entry((a, middle)).or_insert(0) += count;
                *next_pairs.entry((middle, b)).or_insert(0) += count;
            } else {
                *next_pairs.entry((a, b)).or_insert(0) += count;
            }
        }
        pairs = next_pairs;
    }
    let mut counts = [0u64; 256];
    for (&(a, b), &count) in &pairs {
        counts[usize::from(a)] += count;
        counts[usize::from(b)] += count;
    }
    counts[usize::from(first)] += 1;
    counts[usize::from(last)] += 1;
    let min_count = counts.iter().filter(|&&c| c > 0).min().copied().unwrap();
    let max_count = counts.iter().filter(|&&c| c > 0).max().copied().unwrap();
    let ans2 = (max_count - min_count) / 2;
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
    fn invalid_min_lines() {
        test_invalid_msg(&["AB", ""], solve, "input must have at least 3 lines");
    }

    #[test]
    fn invalid_template() {
        test_invalid_msg(
            &["A", "", "AB -> C"],
            solve,
            "polymer template must have at least 2 elements",
        );
    }

    #[test]
    fn invalid_second_line() {
        test_invalid_msg(
            &["AB", "x", "AB -> C"],
            solve,
            "second input line must be empty",
        );
    }

    #[test]
    fn invalid_rule() {
        test_invalid_msg(&["AB", "", "AB => C"], solve, "invalid rule");
    }
}
