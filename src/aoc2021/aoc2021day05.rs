//! [aoc](https://adventofcode.com/2021/day/5)

use std::collections::HashMap;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 5,
        title: "Hydrothermal Venture",
        solution: ("6841", "19258"),
        example_solutions: vec![("5", "12")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_point(s: &str) -> Result<(i64, i64), String> {
    let mut parts = s.split(',');
    let x_str = parts.next().ok_or_else(|| format!("invalid point `{s}`"))?;
    let y_str = parts.next().ok_or_else(|| format!("invalid point `{s}`"))?;
    if parts.next().is_some() {
        return Err(format!("invalid point `{s}`"));
    }
    let x = x_str
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("coordinates must be integers, found `{x_str}`"))?;
    let y = y_str
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("coordinates must be integers, found `{y_str}`"))?;
    Ok((x, y))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut visited_part1: HashMap<(i64, i64), u32> = HashMap::new();
    let mut visited_part2: HashMap<(i64, i64), u32> = HashMap::new();
    for &line in input {
        let parts = line.split(" -> ").collect::<Vec<_>>();
        if parts.len() != 2 {
            return Err(format!("invalid line `{line}`").into());
        }
        let (from_x, from_y) = parse_point(parts[0])?;
        let (to_x, to_y) = parse_point(parts[1])?;
        let dx = (to_x - from_x).signum();
        let dy = (to_y - from_y).signum();
        let steps = (to_x - from_x).abs().max((to_y - from_y).abs());
        let mut x = from_x;
        let mut y = from_y;
        for _ in 0..=steps {
            if dx == 0 || dy == 0 {
                *visited_part1.entry((x, y)).or_insert(0) += 1;
            }
            *visited_part2.entry((x, y)).or_insert(0) += 1;
            x += dx;
            y += dy;
        }
    }
    // ---------- Part 1 + 2
    let ans1 = visited_part1.values().filter(|&&count| count > 1).count();
    let ans2 = visited_part2.values().filter(|&&count| count > 1).count();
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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_line_format() {
        test_invalid_msg(&["0,9 -> 5"], solve, "invalid point");
    }

    #[test]
    fn invalid_coordinate() {
        test_invalid_msg(&["0,x -> 5,9"], solve, "coordinates must be integers");
    }
}
