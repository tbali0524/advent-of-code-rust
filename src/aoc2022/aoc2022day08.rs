//! [aoc](https://adventofcode.com/2022/day/8)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 8,
        title: "Treetop Tree House",
        solution: ("1796", "288120"),
        example_solutions: vec![("21", "8")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let width = input[0].len();
    if width == 0 {
        return Err("grid rows must not be empty".into());
    }
    let height = input.len();
    let mut grid = Vec::with_capacity(height);
    for (y, &line) in input.iter().enumerate() {
        if line.len() != width {
            return Err(format!(
                "all grid rows must have the same width, row {} has length {} instead of {}",
                y + 1,
                line.len(),
                width
            )
            .into());
        }
        let mut row = Vec::with_capacity(width);
        for (x, &b) in line.as_bytes().iter().enumerate() {
            if !b.is_ascii_digit() {
                return Err(format!(
                    "tree height must be a digit, found `{}` at row {}, column {}",
                    b as char,
                    y + 1,
                    x + 1
                )
                .into());
            }
            row.push(b - b'0');
        }
        grid.push(row);
    }
    // ---------- Part 1
    let mut visible = vec![vec![false; width]; height];
    for y in 0..height {
        let mut max = -1i8;
        for x in 0..width {
            let h = grid[y][x] as i8;
            if h > max {
                max = h;
                visible[y][x] = true;
            }
        }
        let mut max = -1i8;
        for x in (1..width).rev() {
            let h = grid[y][x] as i8;
            if h > max {
                max = h;
                visible[y][x] = true;
            }
        }
    }
    for x in 0..width {
        let mut max = -1i8;
        for y in 0..height {
            let h = grid[y][x] as i8;
            if h > max {
                max = h;
                visible[y][x] = true;
            }
        }
        let mut max = -1i8;
        for y in (0..height).rev() {
            let h = grid[y][x] as i8;
            if h > max {
                max = h;
                visible[y][x] = true;
            }
        }
    }
    let ans1 = visible.iter().flatten().filter(|&&v| v).count();
    // ---------- Part 2
    let directions = [(1i32, 0i32), (0, 1), (-1, 0), (0, -1)];
    let mut ans2 = 0u64;
    for y in 0..height {
        for x in 0..width {
            let mut score = 1u64;
            let own_height = grid[y][x];
            for (dx, dy) in directions {
                let mut x1 = x as i32;
                let mut y1 = y as i32;
                let mut dir_score = 0u64;
                loop {
                    x1 += dx;
                    y1 += dy;
                    if x1 < 0 || y1 < 0 || x1 >= width as i32 || y1 >= height as i32 {
                        break;
                    }
                    dir_score += 1;
                    if grid[y1 as usize][x1 as usize] >= own_height {
                        break;
                    }
                }
                score *= dir_score;
            }
            ans2 = ans2.max(score);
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_empty_row() {
        test_invalid_msg(&[""], solve, "grid rows must not be empty");
    }

    #[test]
    fn invalid_row_width() {
        test_invalid_msg(
            &["123", "12"],
            solve,
            "all grid rows must have the same width",
        );
    }

    #[test]
    fn invalid_height_character() {
        test_invalid_msg(&["12a"], solve, "tree height must be a digit");
    }
}
