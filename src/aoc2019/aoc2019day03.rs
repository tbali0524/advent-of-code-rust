//! [aoc](https://adventofcode.com/2019/day/3)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 3,
        title: "Crossed Wires",
        solution: ("245", "48262"),
        example_solutions: vec![("6", "30"), ("159", "610"), ("135", "410")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 2 {
        Err("input must have two lines")?;
    }
    let mut wires = Vec::with_capacity(2);
    for line in input {
        if line.is_empty() {
            Err("input lines must not be empty")?;
        }
        let mut commands = Vec::new();
        for token in line.split(',') {
            let mut chars = token.chars();
            let direction = chars.next().ok_or("input contains an empty command")?;
            let (dx, dy) = match direction {
                'U' => (0i64, -1i64),
                'R' => (1i64, 0i64),
                'D' => (0i64, 1i64),
                'L' => (-1i64, 0i64),
                _ => return Err(format!("invalid direction `{direction}` in `{token}`").into()),
            };
            let length_str = chars.as_str();
            if length_str.is_empty() {
                return Err(format!("missing length in command `{token}`").into());
            }
            let length = length_str
                .parse::<i64>()
                .map_err(|_| format!("invalid length in command `{token}`"))?;
            if length < 0 {
                return Err(format!("negative length in command `{token}`").into());
            }
            commands.push((dx, dy, length));
        }
        wires.push(commands);
    }
    // ---------- Part 1 + 2
    let mut points: HashMap<(i64, i64), (usize, i64)> = HashMap::new();
    let mut ans1 = i64::MAX;
    let mut ans2 = i64::MAX;
    for (idx, wire) in wires.iter().enumerate() {
        let mut x = 0i64;
        let mut y = 0i64;
        let mut step = 0i64;
        for &(dx, dy, length) in wire {
            for _ in 0..length {
                step += 1;
                x += dx;
                y += dy;
                match points.get(&(x, y)) {
                    None => {
                        points.insert((x, y), (idx, step));
                    }
                    Some(&(owner, first_step)) => {
                        if owner == idx {
                            continue;
                        }
                        points.insert((x, y), (idx, first_step));
                        let dist = x.abs() + y.abs();
                        let sum_step = first_step + step;
                        if dist < ans1 {
                            ans1 = dist;
                        }
                        if sum_step < ans2 {
                            ans2 = sum_step;
                        }
                    }
                }
            }
        }
    }
    if ans1 == i64::MAX || ans2 == i64::MAX {
        Err("input wires must intersect")?;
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_two_lines() {
        test_invalid_msg(&["R1"], solve, "input must have two lines");
    }

    #[test]
    fn invalid_direction() {
        test_invalid_msg(&["X1", "R1"], solve, "invalid direction");
    }

    #[test]
    fn invalid_command_length() {
        test_invalid_msg(&["R", "R1"], solve, "missing length");
    }
}
