//! [aoc](https://adventofcode.com/2022/day/18)

use std::collections::HashSet;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 18,
        title: "Boiling Boulders",
        solution: ("3498", "2008"),
        example_solutions: vec![("10", "10"), ("64", "58")],
        solve_method: SolveMethod::AITranslated,
    }
}

const DELTAS: [(i64, i64, i64); 6] = [
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (0, 0, 1),
    (0, 0, -1),
];

type Cube = (i64, i64, i64);

fn parse_cube(line: &str) -> Result<Cube, String> {
    let parts = line.split(',').collect::<Vec<_>>();
    if parts.len() != 3 {
        return Err(format!(
            "cube must have three comma-separated coordinates, found `{line}`"
        ));
    }
    let parse = |s: &str| {
        s.parse::<i64>()
            .map_err(|_| format!("cube coordinate must be an integer in `{line}`"))
    };
    let x = parse(parts[0])?;
    let y = parse(parts[1])?;
    let z = parse(parts[2])?;
    Ok((x, y, z))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut cubes = Vec::with_capacity(input.len());
    let mut grid: HashSet<Cube> = HashSet::new();
    for &line in input {
        let cube = parse_cube(line)?;
        grid.insert(cube);
        cubes.push(cube);
    }
    // ---------- Part 1
    let mut ans1 = 0i64;
    for &(x, y, z) in &cubes {
        for (dx, dy, dz) in DELTAS {
            if !grid.contains(&(x + dx, y + dy, z + dz)) {
                ans1 += 1;
            }
        }
    }
    // ---------- Part 2
    let (mut min_x, mut min_y, mut min_z) = cubes[0];
    let (mut max_x, mut max_y, mut max_z) = cubes[0];
    for &(x, y, z) in &cubes {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        min_z = min_z.min(z);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
        max_z = max_z.max(z);
    }
    min_x -= 1;
    min_y -= 1;
    min_z -= 1;
    max_x += 1;
    max_y += 1;
    max_z += 1;
    let mut external: HashSet<Cube> = HashSet::new();
    let start = (min_x, min_y, min_z);
    if !grid.contains(&start) {
        external.insert(start);
        let mut stack = vec![start];
        while let Some((x, y, z)) = stack.pop() {
            for (dx, dy, dz) in DELTAS {
                let next = (x + dx, y + dy, z + dz);
                let (nx, ny, nz) = next;
                if nx < min_x || nx > max_x || ny < min_y || ny > max_y || nz < min_z || nz > max_z
                {
                    continue;
                }
                if grid.contains(&next) || external.contains(&next) {
                    continue;
                }
                external.insert(next);
                stack.push(next);
            }
        }
    }
    let mut ans2 = 0i64;
    for &(x, y, z) in &cubes {
        for (dx, dy, dz) in DELTAS {
            if external.contains(&(x + dx, y + dy, z + dz)) {
                ans2 += 1;
            }
        }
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_component_count() {
        test_invalid_msg(
            &["1,2"],
            solve,
            "cube must have three comma-separated coordinates",
        );
    }

    #[test]
    fn invalid_coordinate() {
        test_invalid_msg(&["1,a,3"], solve, "cube coordinate must be an integer");
    }
}
