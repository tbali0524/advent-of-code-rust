//! [aoc](https://adventofcode.com/2018/day/3)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 3,
        title: "No Matter How You Slice It",
        solution: ("118322", "1178"),
        example_solutions: vec![("4", "3")],
        solve_method: SolveMethod::AITranslated,
    }
}

struct Claim {
    id: usize,
    top_x: usize,
    top_y: usize,
    size_x: usize,
    size_y: usize,
}

fn parse_claim(line: &str) -> Result<Claim, String> {
    let invalid = format!("invalid claim: `{line}`");
    let parts = line.split_whitespace().collect::<Vec<_>>();
    if parts.len() != 4 || parts[1] != "@" {
        return Err(invalid);
    }
    let id = parts[0]
        .strip_prefix('#')
        .ok_or_else(|| invalid.clone())?
        .parse::<usize>()
        .map_err(|_| invalid.clone())?;
    let (x_str, y_str) = parts[2]
        .strip_suffix(':')
        .ok_or_else(|| invalid.clone())?
        .split_once(',')
        .ok_or_else(|| invalid.clone())?;
    let top_x = x_str.parse::<usize>().map_err(|_| invalid.clone())?;
    let top_y = y_str.parse::<usize>().map_err(|_| invalid.clone())?;
    let (sx_str, sy_str) = parts[3].split_once('x').ok_or_else(|| invalid.clone())?;
    let size_x = sx_str.parse::<usize>().map_err(|_| invalid.clone())?;
    let size_y = sy_str.parse::<usize>().map_err(|_| invalid.clone())?;
    if id == 0
        || size_x == 0
        || size_y == 0
        || top_x.checked_add(size_x).is_none()
        || top_y.checked_add(size_y).is_none()
    {
        return Err(invalid);
    }
    Ok(Claim {
        id,
        top_x,
        top_y,
        size_x,
        size_y,
    })
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let claims = input
        .iter()
        .map(|&line| parse_claim(line))
        .collect::<Result<Vec<_>, _>>()?;
    // ---------- Part 1 + 2
    let mut ans1 = 0usize;
    let mut claimed: HashMap<(usize, usize), Option<usize>> = HashMap::new();
    let mut has_overlap = HashSet::new();
    for claim in &claims {
        for y in claim.top_y..claim.top_y + claim.size_y {
            for x in claim.top_x..claim.top_x + claim.size_x {
                if let Some(cell) = claimed.get_mut(&(x, y)) {
                    if let Some(first_id) = *cell {
                        ans1 += 1;
                        has_overlap.insert(first_id);
                        *cell = None;
                    }
                    has_overlap.insert(claim.id);
                } else {
                    claimed.insert((x, y), Some(claim.id));
                }
            }
        }
    }
    let ans2 = claims
        .iter()
        .find(|claim| !has_overlap.contains(&claim.id))
        .map_or(0, |claim| claim.id);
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_claim() {
        test_invalid_msg(&["#1 @ 1,3: 4x4", "bad"], solve, "invalid claim");
    }
}
