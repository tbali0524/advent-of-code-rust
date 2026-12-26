//! [aoc](https://adventofcode.com/2020/day/11)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 11,
        title: "Seating System",
        solution: ("2263", "2002"),
        example_solutions: vec![("37", "26")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn simulate(input: &[Vec<u8>], leave_threshold: usize, neighbor_only: bool) -> usize {
    let max_y = input.len();
    let max_x = input[0].len();
    let mut prev = input.to_vec();
    loop {
        let mut next = prev.clone();
        for y in 0..max_y {
            for x in 0..max_x {
                if prev[y][x] == b'.' {
                    continue;
                }
                let mut count = 0usize;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let mut x1 = x as i32;
                        let mut y1 = y as i32;
                        loop {
                            x1 += dx;
                            y1 += dy;
                            if x1 < 0 || x1 >= max_x as i32 || y1 < 0 || y1 >= max_y as i32 {
                                break;
                            }
                            let cell = prev[y1 as usize][x1 as usize];
                            if cell == b'L' {
                                break;
                            }
                            if cell == b'#' {
                                count += 1;
                                break;
                            }
                            if neighbor_only {
                                break;
                            }
                        }
                    }
                }
                if prev[y][x] == b'L' && count == 0 {
                    next[y][x] = b'#';
                } else if prev[y][x] == b'#' && count >= leave_threshold {
                    next[y][x] = b'L';
                }
            }
        }
        if next == prev {
            break;
        }
        prev = next;
    }
    prev.iter()
        .map(|row| row.iter().filter(|&&cell| cell == b'#').count())
        .sum()
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut grid = Vec::with_capacity(input.len());
    let max_x = input[0].len();
    for &line in input {
        if line.is_empty() {
            return Err("input rows must not be empty".into());
        }
        if line.len() != max_x {
            return Err("all grid rows must have the same length".into());
        }
        for ch in line.chars() {
            if !matches!(ch, '.' | 'L' | '#') {
                return Err(format!("invalid grid character `{ch}`").into());
            }
        }
        grid.push(line.as_bytes().to_vec());
    }
    // ---------- Part 1 + 2
    let ans1 = simulate(&grid, 4, true);
    let ans2 = simulate(&grid, 5, false);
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
    fn invalid_character() {
        test_invalid_msg(&["L.X"], solve, "invalid grid character");
    }

    #[test]
    fn invalid_ragged_rows() {
        test_invalid_msg(
            &["LL", "L"],
            solve,
            "all grid rows must have the same length",
        );
    }
}
