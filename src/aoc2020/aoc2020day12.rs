//! [aoc](https://adventofcode.com/2020/day/12)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 12,
        title: "Rain Risk",
        solution: ("1710", "62045"),
        example_solutions: vec![("25", "286")],
        solve_method: SolveMethod::AITranslated,
    }
}

const DELTAS: [(i64, i64); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

fn direction_index(command: char) -> Option<usize> {
    match command {
        'N' => Some(0),
        'E' => Some(1),
        'S' => Some(2),
        'W' => Some(3),
        _ => None,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut commands = Vec::with_capacity(input.len());
    for &line in input {
        let mut chars = line.chars();
        let command = chars
            .next()
            .ok_or_else(|| "input line must not be empty".to_string())?;
        if !matches!(command, 'N' | 'E' | 'S' | 'W' | 'L' | 'R' | 'F') {
            return Err(format!("invalid command `{command}`").into());
        }
        let param = chars
            .as_str()
            .parse::<i64>()
            .map_err(|_| format!("invalid parameter in `{line}`"))?;
        commands.push((command, param));
    }
    // ---------- Part 1
    let mut x = 0i64;
    let mut y = 0i64;
    let mut heading = 1i64;
    for &(command, param) in &commands {
        if command == 'L' || command == 'R' {
            let turn = if command == 'R' { 1 } else { -1 };
            heading = (heading + turn * (param / 90)).rem_euclid(4);
            continue;
        }
        let dir = if command == 'F' {
            heading as usize
        } else {
            direction_index(command).unwrap()
        };
        let (dx, dy) = DELTAS[dir];
        x += dx * param;
        y += dy * param;
    }
    let ans1 = x.abs() + y.abs();
    // ---------- Part 2
    x = 0;
    y = 0;
    let mut wx = 10i64;
    let mut wy = 1i64;
    for &(command, param) in &commands {
        if command == 'L' || command == 'R' {
            let turn = if command == 'R' { 1 } else { -1 };
            let rotation = (4 + turn * (param / 90)).rem_euclid(4);
            let (nx, ny) = match rotation {
                0 => (wx, wy),
                1 => (wy, -wx),
                2 => (-wx, -wy),
                3 => (-wy, wx),
                _ => unreachable!(),
            };
            wx = nx;
            wy = ny;
            continue;
        }
        if command == 'F' {
            x += wx * param;
            y += wy * param;
            continue;
        }
        let dir = direction_index(command).unwrap();
        let (dx, dy) = DELTAS[dir];
        wx += dx * param;
        wy += dy * param;
    }
    let ans2 = x.abs() + y.abs();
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
    fn invalid_command() {
        test_invalid_msg(&["X10"], solve, "invalid command");
    }

    #[test]
    fn invalid_parameter() {
        test_invalid_msg(&["Nabc"], solve, "invalid parameter");
    }
}
