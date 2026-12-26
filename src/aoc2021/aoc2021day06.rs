//! [aoc](https://adventofcode.com/2021/day/6)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 6,
        title: "Lanternfish",
        solution: ("352195", "1600306001288"),
        example_solutions: vec![("5934", "26984457539")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_STEPS_PART1: usize = 80;
const MAX_STEPS_PART2: usize = 256;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        return Err("input must have a single line".into());
    }
    let start_fishes = input[0]
        .split(',')
        .map(|s| {
            let timer = s
                .trim()
                .parse::<usize>()
                .map_err(|_| format!("timers must be integers, found `{s}`"))?;
            if timer > 8 {
                return Err(format!("timer must be between 0 and 8, found `{timer}`"));
            }
            Ok(timer)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut fish_counter = [0u64; 9];
    for timer in start_fishes {
        fish_counter[timer] += 1;
    }
    // ---------- Part 1 + 2
    let mut ans1 = 0u64;
    for step in 1..=MAX_STEPS_PART2 {
        let spawning = fish_counter[0];
        let mut next_fish_counter = [0u64; 9];
        next_fish_counter[..8].copy_from_slice(&fish_counter[1..9]);
        next_fish_counter[6] += spawning;
        next_fish_counter[8] = spawning;
        fish_counter = next_fish_counter;
        if step == MAX_STEPS_PART1 {
            ans1 = fish_counter.iter().sum();
        }
    }
    let ans2 = fish_counter.iter().sum::<u64>();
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
    fn invalid_single_line() {
        test_invalid_msg(&["1,2", "3"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_timer() {
        test_invalid_msg(&["1,x"], solve, "timers must be integers");
    }

    #[test]
    fn invalid_timer_range() {
        test_invalid_msg(&["9"], solve, "timer must be between 0 and 8");
    }
}
