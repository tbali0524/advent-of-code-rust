//! [aoc](https://adventofcode.com/2026/day/1)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use ordermap::OrderMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 1,
        title: "Dusty Shed",
        solution: ("138371296", "445611491"),
        example_solutions: vec![("186276", "193050")],
        solve_method: SolveMethod::ManualTranslated,
    }
}

type ItemType = u64;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut id_counts = OrderMap::new();
    for &id in input.iter() {
        id_counts
            .entry(id)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }
    if id_counts.len() < 3 {
        Err("input lines must contain at least three different numbers")?;
    }
    // ---------- Part 1 + 2
    let mut ans1 = 1;
    let mut ans2 = 1;
    // Sort by value in descending order, consuming `scores`
    let sorted_id_counts: OrderMap<_, _> =
        id_counts.sorted_by(|_k1, v1, _k2, v2| v2.cmp(v1)).collect();
    for i in 0..3 {
        ans1 *= sorted_id_counts
            .get_index(i)
            .unwrap()
            .0
            .parse::<ItemType>()
            .map_err(|_| "input must contain only non-negative integers")?;
        ans2 *= sorted_id_counts
            .get_index(sorted_id_counts.len() - 1 - i)
            .unwrap()
            .0
            .parse::<ItemType>()
            .map_err(|_| "input must contain only non-negative integers")?;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_must_contain_3_ids() {
        test_invalid_msg(
            &[&"1", &"2"],
            solve,
            "input lines must contain at least three different numbers",
        );
    }

    #[test]
    fn invalid_must_contain_3_different_ids() {
        test_invalid_msg(
            &[&"1", &"2", &"1"],
            solve,
            "input lines must contain at least three different numbers",
        );
    }

    #[test]
    fn invalid_must_contain_integers() {
        test_invalid_msg(
            &[&"1", &"2", &"a"],
            solve,
            "input must contain only non-negative integers",
        );
    }
}
