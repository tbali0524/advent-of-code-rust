//! [aoc](https://adventofcode.com/2021/day/15)

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const REPEAT_PART2: usize = 5;
const INFINITY: u64 = u64::MAX / 4;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 15,
        title: "Chiton",
        solution: ("613", "2899"),
        example_solutions: vec![("40", "315")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn astar(grid: &[Vec<u32>], repeats: usize) -> Option<u64> {
    let base_height = grid.len();
    let base_width = grid[0].len();
    let width = base_width * repeats;
    let height = base_height * repeats;
    let mut g_score = vec![INFINITY; width * height];
    g_score[0] = 0;
    // Min-heap via Reverse: (estimated total cost, actual risk, x, y)
    let mut open_set: BinaryHeap<(Reverse<u64>, u64, usize, usize)> = BinaryHeap::new();
    open_set.push((Reverse(0), 0, 0, 0));
    while let Some((_, risk, x, y)) = open_set.pop() {
        if x == width - 1 && y == height - 1 {
            return Some(risk);
        }
        let current_g = g_score[y * width + x];
        for (dx, dy) in [(1i32, 0i32), (0, 1), (-1, 0), (0, -1)] {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || nx >= width as i32 || ny < 0 || ny >= height as i32 {
                continue;
            }
            let nx = nx as usize;
            let ny = ny as usize;
            let mut cost = grid[ny % base_height][nx % base_width];
            if repeats > 1 {
                let repeat = (nx / base_width + ny / base_height) as u32;
                cost += repeat;
                if cost > 9 {
                    cost -= 9;
                }
            }
            let tentative = current_g + u64::from(cost);
            let idx = ny * width + nx;
            if tentative >= g_score[idx] {
                continue;
            }
            g_score[idx] = tentative;
            let heuristic = ((width - 1 - nx) as u64) + ((height - 1 - ny) as u64);
            open_set.push((Reverse(tentative + heuristic), tentative, nx, ny));
        }
    }
    None
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    if input[0].is_empty() {
        Err("input rows must not be empty")?;
    }
    let width = input[0].len();
    let mut grid = Vec::with_capacity(input.len());
    for &line in input {
        if line.len() != width {
            Err("all input rows must have the same length")?;
        }
        if !line.bytes().all(|b| b.is_ascii_digit()) {
            Err(format!(
                "input rows must contain only digits, found `{line}`"
            ))?;
        }
        grid.push(
            line.bytes()
                .map(|b| u32::from(b - b'0'))
                .collect::<Vec<_>>(),
        );
    }
    // ---------- Part 1
    let ans1 = astar(&grid, 1).ok_or("no path found for part 1")?;
    // ---------- Part 2
    let ans2 = astar(&grid, REPEAT_PART2).ok_or("no path found for part 2")?;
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
    fn invalid_empty_row() {
        test_invalid_msg(&[""], solve, "input rows must not be empty");
    }

    #[test]
    fn invalid_row_length() {
        test_invalid_msg(
            &["12", "1"],
            solve,
            "all input rows must have the same length",
        );
    }

    #[test]
    fn invalid_digit() {
        test_invalid_msg(&["12", "1a"], solve, "input rows must contain only digits");
    }
}
