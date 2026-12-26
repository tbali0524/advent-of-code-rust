//! [aoc](https://adventofcode.com/2020/day/9)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 9,
        title: "Encoding Error",
        solution: ("466456641", "55732936"),
        example_solutions: vec![("127", "62")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let data = input
        .iter()
        .map(|&line| {
            line.parse::<i64>()
                .map_err(|_| format!("input must contain only integers, found `{line}`"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let window = if data.len() <= 20 { 5 } else { 25 };
    if data.len() < window {
        return Err("Invalid input".into());
    }
    // ---------- Part 1
    let mut ans1 = 0i64;
    let mut memo: HashMap<i64, usize> = HashMap::new();
    for i in 0..window {
        for j in (i + 1)..window {
            memo.insert(data[i] + data[j], i);
        }
    }
    for i in window..data.len() {
        let item = data[i];
        let valid = match memo.get(&item) {
            Some(&idx) => i - idx <= window,
            None => false,
        };
        if !valid {
            ans1 = item;
            break;
        }
        for (j, &value) in data.iter().enumerate().take(i).skip(i - window + 1) {
            let entry = memo.entry(item + value).or_insert(0);
            if j > *entry {
                *entry = j;
            }
        }
    }
    // ---------- Part 2
    let mut from = 0usize;
    let mut to = 1usize;
    let mut sum = data[from] + data[to];
    loop {
        if sum == ans1 {
            break;
        }
        while sum < ans1 {
            if to + 1 >= data.len() {
                return Err("No solution found".into());
            }
            to += 1;
            sum += data[to];
        }
        if sum == ans1 {
            break;
        }
        while sum > ans1 && from < to {
            sum -= data[from];
            from += 1;
        }
        if sum == ans1 {
            break;
        }
        if from == to {
            from += 1;
            to = from + 1;
            if to >= data.len() {
                return Err("No solution found".into());
            }
            sum = data[from] + data[to];
        }
    }
    let slice = &data[from..=to];
    let mut min_val = slice[0];
    let mut max_val = slice[0];
    for &value in slice {
        min_val = min_val.min(value);
        max_val = max_val.max(value);
    }
    let ans2 = min_val + max_val;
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
    fn invalid_non_integer() {
        test_invalid_msg(&["1", "a"], solve, "input must contain only integers");
    }

    #[test]
    fn invalid_too_short() {
        test_invalid_msg(&["1", "2", "3", "4"], solve, "Invalid input");
    }
}
