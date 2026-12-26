//! [aoc](https://adventofcode.com/2020/day/10)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 10,
        title: "Adapter Array",
        solution: ("2112", "3022415986688"),
        example_solutions: vec![("35", "8"), ("220", "19208")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn solve_part2(a: &[i64], idx: isize, memo: &mut [i64]) -> i64 {
    let idx = if idx < 0 { a.len() as isize - 1 } else { idx };
    let idx_usize = idx as usize;
    if memo[idx_usize] != -1 {
        return memo[idx_usize];
    }
    let ans = if idx == 0 {
        1
    } else {
        let mut ans = 0;
        for i in 1..=3 {
            if idx - i < 0 {
                break;
            }
            let prev = (idx - i) as usize;
            if a[idx_usize] - a[prev] > 3 {
                break;
            }
            ans += solve_part2(a, prev as isize, memo);
        }
        ans
    };
    memo[idx_usize] = ans;
    ans
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let data = input
        .iter()
        .map(|&line| {
            line.parse::<i64>()
                .map_err(|_| format!("input must contain only integers, found `{line}`"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    // ---------- Part 1
    let mut a = data;
    let max_val = *a.iter().max().unwrap();
    a.push(max_val + 3);
    a.push(0);
    a.sort();
    let mut counts = [0i64; 4];
    for i in 1..a.len() {
        let diff = a[i] - a[i - 1];
        if !(0..=3).contains(&diff) {
            return Err("adapter jolt difference exceeds 3".into());
        }
        counts[diff as usize] += 1;
    }
    let ans1 = counts[1] * counts[3];
    // ---------- Part 2
    let mut memo = vec![-1i64; a.len()];
    let ans2 = solve_part2(&a, -1, &mut memo);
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
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_non_integer() {
        test_invalid_msg(&["1", "a"], solve, "input must contain only integers");
    }
}
