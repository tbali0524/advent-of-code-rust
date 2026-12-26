//! [aoc](https://adventofcode.com/2021/day/9)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 9,
        title: "Smoke Basin",
        solution: ("486", "1059300"),
        example_solutions: vec![("15", "1134")],
        solve_method: SolveMethod::AITranslated,
    }
}

const DELTA_XY: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let max_y = input.len();
    let max_x = input[0].len();
    if max_x == 0 {
        Err("input must not contain empty lines")?;
    }
    let mut grid = Vec::with_capacity(max_y);
    for (y, line) in input.iter().enumerate() {
        if line.len() != max_x {
            Err(format!(
                "all lines must have the same length (line {})",
                y + 1
            ))?;
        }
        let row = line
            .bytes()
            .map(|b| {
                if b.is_ascii_digit() {
                    Ok(b - b'0')
                } else {
                    Err(format!("invalid digit in line {}", y + 1))
                }
            })
            .collect::<Result<Vec<u8>, String>>()?;
        grid.push(row);
    }
    // ---------- Part 1
    let mut ans1 = 0u64;
    let mut low_points = Vec::new();
    for y in 0..max_y {
        for x in 0..max_x {
            let value = grid[y][x];
            let mut is_low = true;
            for (dx, dy) in DELTA_XY {
                let x1 = x as isize + dx;
                let y1 = y as isize + dy;
                if !(0..max_x as isize).contains(&x1) || !(0..max_y as isize).contains(&y1) {
                    continue;
                }
                if grid[y1 as usize][x1 as usize] <= value {
                    is_low = false;
                    break;
                }
            }
            if is_low {
                ans1 += u64::from(value) + 1;
                low_points.push((x, y));
            }
        }
    }
    // ---------- Part 2
    let mut basin_sizes = Vec::with_capacity(low_points.len());
    for &(low_x, low_y) in &low_points {
        let mut visited = vec![vec![false; max_x]; max_y];
        let mut queue = VecDeque::new();
        visited[low_y][low_x] = true;
        queue.push_back((low_x, low_y));
        let mut basin_size = 0u64;
        while let Some((x, y)) = queue.pop_front() {
            basin_size += 1;
            for (dx, dy) in DELTA_XY {
                let x1 = x as isize + dx;
                let y1 = y as isize + dy;
                if !(0..max_x as isize).contains(&x1) || !(0..max_y as isize).contains(&y1) {
                    continue;
                }
                let (x1, y1) = (x1 as usize, y1 as usize);
                if grid[y1][x1] == 9 || visited[y1][x1] {
                    continue;
                }
                visited[y1][x1] = true;
                queue.push_back((x1, y1));
            }
        }
        basin_sizes.push(basin_size);
    }
    basin_sizes.sort_unstable_by(|a, b| b.cmp(a));
    let ans2 = basin_sizes.first().copied().unwrap_or(0)
        * basin_sizes.get(1).copied().unwrap_or(0)
        * basin_sizes.get(2).copied().unwrap_or(0);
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
    fn invalid_character() {
        test_invalid_msg(&["12a"], solve, "invalid digit");
    }

    #[test]
    fn invalid_ragged_rows() {
        test_invalid_msg(&["123", "12"], solve, "same length");
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }
}
