//! [aoc](https://adventofcode.com/2018/day/11)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 11,
        title: "Chronal Charge",
        solution: ("20,50", "238,278,9"),
        example_solutions: vec![("33,45", "90,269,16"), ("21,61", "232,251,12")],
        solve_method: SolveMethod::AITranslated,
    }
}

const SIZE: usize = 300;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let line = input[0];
    let serial = line
        .parse::<i64>()
        .map_err(|_| format!("input must contain only an integer, found `{line}`"))?;
    // ---------- Part 1 + 2
    let width = SIZE + 1;
    let mut sum_powers = vec![0i64; width * width];
    for y in 1..=SIZE {
        let row = y * width;
        let prev_row = (y - 1) * width;
        for x in 1..=SIZE {
            let id = 10 + x as i64;
            let power = (((id * y as i64 + serial) * id) % 1000) / 100 - 5;
            sum_powers[row + x] = power + sum_powers[prev_row + x] + sum_powers[row + x - 1]
                - sum_powers[prev_row + x - 1];
        }
    }
    let mut ans1 = String::new();
    let mut ans2 = String::new();
    let mut best_power1 = 0i64;
    let mut best_power2 = 0i64;
    for y in 1..=SIZE {
        let top = (y - 1) * width;
        for x in 1..=SIZE {
            let max_size = (SIZE - x + 1).min(SIZE - y + 1);
            let left = x - 1;
            for size in 1..=max_size {
                let bottom = (y + size - 1) * width;
                let right = x + size - 1;
                let power = sum_powers[bottom + right]
                    - sum_powers[bottom + left]
                    - sum_powers[top + right]
                    + sum_powers[top + left];
                if size == 3 && power > best_power1 {
                    best_power1 = power;
                    ans1 = format!("{x},{y}");
                }
                if power > best_power2 {
                    best_power2 = power;
                    ans2 = format!("{x},{y},{size}");
                }
            }
        }
    }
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_integer() {
        test_invalid_msg(&["abc"], solve, "input must contain only an integer");
    }
}
