//! [aoc](https://adventofcode.com/2021/day/20)

use std::collections::HashSet;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const MAX_STEPS_PART1: usize = 2;
const MAX_STEPS_PART2: usize = 50;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 20,
        title: "Trench Map",
        solution: ("5268", "16875"),
        example_solutions: vec![("35", "3351")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() < 3 {
        Err("input must have at least 3 lines")?;
    }
    if !input[1].is_empty() {
        Err("second input line must be empty")?;
    }
    let enhance_algo = input[0].as_bytes();
    if enhance_algo.len() != 512 || !enhance_algo.iter().all(|&b| b == b'#' || b == b'.') {
        Err("enhancement algorithm must have 512 characters of `.` or `#`")?;
    }
    if input[2].is_empty() {
        Err("image rows must not be empty")?;
    }
    let mut min_y = 0i64;
    let mut min_x = 0i64;
    let mut max_x = input[2].len() as i64;
    let mut max_y = (input.len() - 2) as i64;
    let mut pixels: HashSet<(i64, i64)> = HashSet::new();
    for (y, &row) in input[2..].iter().enumerate() {
        if row.len() as i64 != max_x {
            Err("all image rows must have the same length")?;
        }
        if !row.bytes().all(|b| b == b'#' || b == b'.') {
            Err(format!(
                "image rows must contain only `.` or `#`, found `{row}`"
            ))?;
        }
        for (x, pixel) in row.bytes().enumerate() {
            if pixel == b'#' {
                pixels.insert((y as i64, x as i64));
            }
        }
    }
    // ---------- Part 1 + 2
    let mut ans1 = 0usize;
    let mut background_lit = false;
    let mut count = 0usize;
    for step in 1..=MAX_STEPS_PART2 {
        min_x -= 1;
        min_y -= 1;
        max_x += 1;
        max_y += 1;
        let mut new_pixels = HashSet::new();
        count = 0;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let mut key = 0usize;
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        let x1 = x + dx;
                        let y1 = y + dy;
                        let lit = if x1 <= min_x || x1 >= max_x || y1 <= min_y || y1 >= max_y {
                            background_lit
                        } else {
                            pixels.contains(&(y + dy, x + dx))
                        };
                        key = (key << 1) | usize::from(lit);
                    }
                }
                if enhance_algo[key] == b'#' {
                    new_pixels.insert((y, x));
                    count += 1;
                }
            }
        }
        let background_index = if background_lit { 0b111111111 } else { 0 };
        background_lit = enhance_algo[background_index] == b'#';
        pixels = new_pixels;
        if step == MAX_STEPS_PART1 {
            ans1 = count;
        }
    }
    let ans2 = count;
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
    fn invalid_min_lines() {
        test_invalid_msg(&["##", ""], solve, "input must have at least 3 lines");
    }

    #[test]
    fn invalid_second_line() {
        test_invalid_msg(&["##", "x", "#"], solve, "second input line must be empty");
    }

    #[test]
    fn invalid_algorithm_length() {
        test_invalid_msg(
            &["##", "", "#"],
            solve,
            "enhancement algorithm must have 512 characters",
        );
    }

    #[test]
    fn invalid_image_char() {
        let algo = ".".repeat(512);
        test_invalid_msg(&[&algo, "", "..#a"], solve, "image rows must contain only");
    }

    #[test]
    fn invalid_image_width() {
        let algo = ".".repeat(512);
        test_invalid_msg(
            &[&algo, "", "##", "#"],
            solve,
            "all image rows must have the same length",
        );
    }
}
