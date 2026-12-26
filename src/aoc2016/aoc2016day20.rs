//! [aoc](https://adventofcode.com/2016/day/20)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 20,
        title: "Firewall Rules",
        solution: ("19449262", "119"),
        example_solutions: vec![("3", "4294967288")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_IP: u64 = 4_294_967_295;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    // ---------- Part 1 + 2
    let mut ranges = vec![(0u64, MAX_IP)];
    for &line in input {
        let (from_s, to_s) = line.split_once('-').ok_or("invalid range")?;
        let from_b = from_s.parse::<u64>().map_err(|_| "invalid range")?;
        let to_b = to_s.parse::<u64>().map_err(|_| "invalid range")?;
        if from_b > MAX_IP || to_b > MAX_IP || from_b > to_b {
            Err("invalid range")?;
        }
        let mut new_ranges = Vec::with_capacity(ranges.len() + 1);
        for &(from_w, to_w) in &ranges {
            if to_w < from_b || to_b < from_w {
                new_ranges.push((from_w, to_w));
                continue;
            }
            if from_w < from_b {
                new_ranges.push((from_w, from_b - 1));
            }
            if to_b < to_w {
                new_ranges.push((to_b + 1, to_w));
            }
        }
        ranges = new_ranges;
    }
    let Some(&(ans1, _)) = ranges.first() else {
        return Err("no allowed IP address".into());
    };
    let ans2 = ranges.iter().map(|&(from, to)| to - from + 1).sum::<u64>();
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
    fn invalid_range() {
        test_invalid_msg(&["5-8", "invalid"], solve, "invalid range");
    }

    #[test]
    fn invalid_reversed_range() {
        test_invalid_msg(&["8-5"], solve, "invalid range");
    }

    #[test]
    fn invalid_ip_above_max() {
        test_invalid_msg(&["0-4294967296"], solve, "invalid range");
    }
}
