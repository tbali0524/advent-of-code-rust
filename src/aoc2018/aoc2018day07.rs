//! [aoc](https://adventofcode.com/2018/day/7)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::cmp::min;
use std::collections::BTreeSet;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 7,
        title: "The Sum of Its Parts",
        solution: ("BKCJMSDVGHQRXFYZOAULPIEWTN", "1040"),
        example_solutions: vec![("CABDFE", "15")],
        solve_method: SolveMethod::AITranslated,
    }
}

const LINE_FORMAT: &str =
    "input line must match `Step X must be finished before step Y can begin.`";

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut present = [false; 26];
    let mut prereqs = [0u32; 26];
    for &line in input {
        let Some(rest) = line.strip_prefix("Step ") else {
            return Err(LINE_FORMAT.into());
        };
        let Some((before, rest)) = rest.split_once(" must be finished before step ") else {
            return Err(LINE_FORMAT.into());
        };
        let Some(after) = rest.strip_suffix(" can begin.") else {
            return Err(LINE_FORMAT.into());
        };
        if before.len() != 1 || after.len() != 1 {
            Err(LINE_FORMAT)?;
        }
        let before = before.as_bytes()[0];
        let after = after.as_bytes()[0];
        if !before.is_ascii_uppercase() || !after.is_ascii_uppercase() {
            Err(LINE_FORMAT)?;
        }
        let before = usize::from(before - b'A');
        let after = usize::from(after - b'A');
        present[before] = true;
        present[after] = true;
        prereqs[after] |= 1 << before;
    }
    let step_count = present.iter().filter(|&&p| p).count();
    // ---------- Part 1
    let mut remaining = prereqs;
    let mut completed = [false; 26];
    let mut ans1 = String::new();
    while ans1.len() < step_count {
        let mut selected = None;
        for step in 0..26 {
            if present[step] && !completed[step] && remaining[step] == 0 {
                selected = Some(step);
                break;
            }
        }
        let Some(step) = selected else {
            return Err("input must describe an acyclic dependency graph".into());
        };
        completed[step] = true;
        ans1.push(char::from(b'A' + step as u8));
        for mask in &mut remaining {
            *mask &= !(1u32 << step);
        }
    }
    // ---------- Part 2
    let is_example = input.len() == 7;
    let max_workers = if is_example { 2 } else { 5 };
    let duration_base: u64 = if is_example { 0 } else { 60 };
    let mut remaining = prereqs;
    let mut workers_idle_at = vec![0u64; max_workers];
    let mut steps_complete_at = [-1i64; 26];
    let mut times = BTreeSet::new();
    times.insert(0u64);
    let mut completed = [false; 26];
    let mut completed_count = 0usize;
    let mut ans2 = 0u64;
    while let Some(t) = times.pop_first() {
        let finishing = (0..26)
            .filter(|&step| present[step] && steps_complete_at[step] == t as i64)
            .collect::<Vec<_>>();
        for &step in &finishing {
            for mask in &mut remaining {
                *mask &= !(1u32 << step);
            }
            if !completed[step] {
                completed[step] = true;
                completed_count += 1;
            }
        }
        if completed_count == step_count {
            break;
        }
        let available_workers = (0..max_workers)
            .filter(|&worker| workers_idle_at[worker] <= t)
            .collect::<Vec<_>>();
        if available_workers.is_empty() {
            continue;
        }
        let possible_steps = (0..26)
            .filter(|&step| {
                present[step]
                    && remaining[step] == 0
                    && !completed[step]
                    && steps_complete_at[step] == -1
            })
            .collect::<Vec<_>>();
        for i in 0..min(available_workers.len(), possible_steps.len()) {
            let step = possible_steps[i];
            let duration = duration_base + step as u64 + 1;
            let finish = t + duration;
            workers_idle_at[available_workers[i]] = finish;
            steps_complete_at[step] = finish as i64;
            times.insert(finish);
            ans2 = ans2.max(finish);
        }
    }
    Ok((ans1, ans2.to_string()))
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_line_format() {
        test_invalid_msg(
            &["Step A must be finished before step B can begin"],
            solve,
            "input line must match",
        );
    }

    #[test]
    fn invalid_cycle() {
        test_invalid(
            &[
                "Step A must be finished before step B can begin.",
                "Step B must be finished before step A can begin.",
            ],
            solve,
        );
    }
}
