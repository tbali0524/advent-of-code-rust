//! [aoc](https://adventofcode.com/2018/day/25)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 25,
        title: "Four-Dimensional Adventure",
        solution: ("324", "0"),
        example_solutions: vec![("2", "0"), ("4", "0"), ("3", "0"), ("8", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_point(line: &str) -> Result<[i64; 4], String> {
    let parts = line.split(',').collect::<Vec<&str>>();
    if parts.len() != 4 {
        return Err(format!(
            "point must have exactly 4 coordinates, found `{line}`"
        ));
    }
    let mut point = [0i64; 4];
    for (i, part) in parts.iter().enumerate() {
        let trimmed = part.trim();
        point[i] = trimmed
            .parse::<i64>()
            .map_err(|_| format!("coordinate must be an integer, found `{trimmed}`"))?;
    }
    Ok(point)
}

fn distance(a: &[i64; 4], b: &[i64; 4]) -> i128 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| (i128::from(x) - i128::from(y)).abs())
        .sum()
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut points = Vec::with_capacity(input.len());
    for &line in input {
        points.push(parse_point(line)?);
    }
    // ---------- Part 1
    let mut constellations = vec![None; points.len()];
    let mut count_const = 0usize;
    let mut i = 0;
    while i < points.len() {
        if constellations[i].is_some() {
            i += 1;
            continue;
        }
        constellations[i] = Some(count_const);
        let mut queue = vec![i];
        let mut read_idx = 0;
        while read_idx < queue.len() {
            let current = queue[read_idx];
            read_idx += 1;
            let mut j = 0;
            while j < points.len() {
                if constellations[j].is_none() && distance(&points[current], &points[j]) <= 3 {
                    constellations[j] = Some(count_const);
                    queue.push(j);
                }
                j += 1;
            }
        }
        count_const += 1;
        i += 1;
    }
    let ans1 = count_const;
    // ---------- Part 2 is not part of this puzzle
    Ok((ans1.to_string(), "0".to_string()))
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
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn example4() {
        test_case(metadata, solve, 4);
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
    fn invalid_coordinate_count() {
        test_invalid_msg(&["1,2,3"], solve, "exactly 4 coordinates");
    }

    #[test]
    fn invalid_non_integer_coordinate() {
        test_invalid_msg(&["1,2,3,x"], solve, "coordinate must be an integer");
    }

    #[test]
    fn invalid_empty_line() {
        test_invalid_msg(&["1,2,3,4", ""], solve, "exactly 4 coordinates");
    }
}
