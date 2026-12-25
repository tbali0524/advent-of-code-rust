//! [aoc](https://adventofcode.com/2026/day/3)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 3,
        title: "Foggy Forest",
        solution: ("413", "2467"),
        example_solutions: vec![
            ("1", "0"),
            ("2", "0"),
            ("5", "0"),
            ("30", "0"),
            ("0", "1"),
            ("0", "6"),
            ("0", "5"),
            ("0", "196"),
        ],
        solve_method: SolveMethod::AISolved,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must contain at least one line")?;
    }
    let width = input[0].len();
    if width == 0 {
        Err("input lines must not be empty")?;
    }
    for &line in input.iter() {
        if line.len() != width {
            Err("all input lines must have the same length")?;
        }
        if !line.bytes().all(|b| b == b'#' || b == b'.') {
            Err("input must contain only chars '#' and '.'")?;
        }
    }
    let grid = input.iter().map(|line| line.as_bytes()).collect::<Vec<_>>();
    let height = grid.len();
    // ---------- Part 1
    let mut ans1 = 0;
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] != b'#' {
                continue;
            }
            let max_side = (height - 1 - r).min(width - 1 - c);
            for side in 1..=max_side {
                if grid[r][c + side] == b'#'
                    && grid[r + side][c] == b'#'
                    && grid[r + side][c + side] == b'#'
                {
                    ans1 += 1;
                }
            }
        }
    }
    // ---------- Part 2
    let mut trees = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                trees.push((r as isize, c as isize));
            }
        }
    }
    let is_tree = |r: isize, c: isize| {
        r >= 0
            && c >= 0
            && (r as usize) < height
            && (c as usize) < width
            && grid[r as usize][c as usize] == b'#'
    };
    let mut ans2 = 0usize;
    for i in 0..trees.len() {
        let (r1, c1) = trees[i];
        for &(r2, c2) in trees.iter().skip(i + 1) {
            let dr = r2 - r1;
            let dc = c2 - c1;
            // Rotate the side vector by +90 degrees and by -90 degrees.
            if is_tree(r1 - dc, c1 + dr) && is_tree(r2 - dc, c2 + dr) {
                ans2 += 1;
            }
            if is_tree(r1 + dc, c1 - dr) && is_tree(r2 + dc, c2 - dr) {
                ans2 += 1;
            }
        }
    }
    // Each square is found once from each of its 4 sides.
    ans2 /= 4;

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
    fn example4() {
        test_case(metadata, solve, 4);
    }

    #[test]
    fn example5() {
        test_case(metadata, solve, 5);
    }

    #[test]
    fn example6() {
        test_case(metadata, solve, 6);
    }

    #[test]
    fn example7() {
        test_case(metadata, solve, 7);
    }

    #[test]
    fn example8() {
        test_case(metadata, solve, 8);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must contain at least one line");
    }

    #[test]
    fn invalid_ragged() {
        test_invalid_msg(
            &["#.", "#"],
            solve,
            "all input lines must have the same length",
        );
    }

    #[test]
    fn invalid_char() {
        test_invalid_msg(&["#x"], solve, "input must contain only chars '#' and '.'");
    }
}
