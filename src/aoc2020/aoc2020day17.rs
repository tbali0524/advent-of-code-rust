//! [aoc](https://adventofcode.com/2020/day/17)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashSet;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 17,
        title: "Conway Cubes",
        solution: ("388", "2280"),
        example_solutions: vec![("112", "848")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_STEPS: usize = 6;

type Point = (i32, i32, i32, i32);

fn get_nb_deltas_3d() -> Vec<(i32, i32, i32, i32)> {
    let mut deltas = Vec::with_capacity(26);
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                deltas.push((dx, dy, dz, 0));
            }
        }
    }
    deltas
}

fn get_nb_deltas_4d() -> Vec<(i32, i32, i32, i32)> {
    let mut deltas = Vec::with_capacity(80);
    for dw in -1..=1 {
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 && dz == 0 && dw == 0 {
                        continue;
                    }
                    deltas.push((dx, dy, dz, dw));
                }
            }
        }
    }
    deltas
}

fn simulate(start_cubes: &[Point], nb_deltas: &[(i32, i32, i32, i32)]) -> usize {
    let mut prev_cubes: HashSet<Point> = start_cubes.iter().copied().collect();
    for _ in 0..MAX_STEPS {
        let mut to_check: HashSet<Point> = HashSet::new();
        for &(x, y, z, w) in &prev_cubes {
            to_check.insert((x, y, z, w));
            for &(dx, dy, dz, dw) in nb_deltas {
                to_check.insert((x + dx, y + dy, z + dz, w + dw));
            }
        }
        let mut next_cubes: HashSet<Point> = HashSet::new();
        for &(x, y, z, w) in &to_check {
            let mut count = 0;
            for &(dx, dy, dz, dw) in nb_deltas {
                if prev_cubes.contains(&(x + dx, y + dy, z + dz, w + dw)) {
                    count += 1;
                }
            }
            let is_active = prev_cubes.contains(&(x, y, z, w));
            if (is_active && (count == 2 || count == 3)) || (!is_active && count == 3) {
                next_cubes.insert((x, y, z, w));
            }
        }
        prev_cubes = next_cubes;
    }
    prev_cubes.len()
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let width = input[0].len();
    if width == 0 {
        Err("input lines must not be empty")?;
    }
    let mut start_cubes = Vec::new();
    for (y, &line) in input.iter().enumerate() {
        if line.len() != width {
            Err("all input lines must have the same length")?;
        }
        for (x, c) in line.chars().enumerate() {
            match c {
                '#' => start_cubes.push((x as i32, y as i32, 0, 0)),
                '.' => {}
                _ => Err(format!("invalid cube state `{c}`"))?,
            }
        }
    }
    // ---------- Part 1
    let nb_deltas_3d = get_nb_deltas_3d();
    let ans1 = simulate(&start_cubes, &nb_deltas_3d);
    // ---------- Part 2
    let nb_deltas_4d = get_nb_deltas_4d();
    let ans2 = simulate(&start_cubes, &nb_deltas_4d);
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
    fn invalid_empty_line() {
        test_invalid_msg(&[""], solve, "input lines must not be empty");
    }

    #[test]
    fn invalid_ragged_grid() {
        test_invalid_msg(
            &[".#", "#"],
            solve,
            "all input lines must have the same length",
        );
    }

    #[test]
    fn invalid_cube_state() {
        test_invalid_msg(&[".?"], solve, "invalid cube state");
    }
}
