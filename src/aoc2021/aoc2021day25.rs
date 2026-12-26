//! [aoc](https://adventofcode.com/2021/day/25)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 25,
        title: "Sea Cucumber",
        solution: ("579", "0"),
        example_solutions: vec![("58", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let max_y = input.len();
    let max_x = input[0].len();
    if max_x == 0 {
        Err("input lines must not be empty")?;
    }
    if input.iter().any(|&line| line.len() != max_x) {
        Err("input lines must have the same length")?;
    }
    if input
        .iter()
        .any(|&line| line.bytes().any(|b| !matches!(b, b'.' | b'>' | b'v')))
    {
        Err("input may contain only `.`, `>` and `v` characters")?;
    }
    // ---------- Part 1
    let mut grid = input
        .iter()
        .map(|line| line.bytes().collect::<Vec<u8>>())
        .collect::<Vec<_>>();
    let mut step = 0;
    loop {
        let mut count_moves = 0;
        for &(ch, dx, dy) in &[(b'>', 1usize, 0usize), (b'v', 0usize, 1usize)] {
            let mut next_grid = grid.clone();
            for y in 0..max_y {
                let y1 = (y + dy) % max_y;
                for x in 0..max_x {
                    if grid[y][x] != ch {
                        continue;
                    }
                    let x1 = (x + dx) % max_x;
                    if grid[y1][x1] != b'.' {
                        continue;
                    }
                    next_grid[y][x] = b'.';
                    next_grid[y1][x1] = ch;
                    count_moves += 1;
                }
            }
            grid = next_grid;
        }
        if count_moves == 0 {
            break;
        }
        step += 1;
    }
    let ans1 = step + 1;
    // ---------- Part 2 (not applicable, returns placeholder)
    let ans2 = 0;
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
    fn invalid_ragged() {
        test_invalid_msg(&[">.", "."], solve, "input lines must have the same length");
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(&[">x"], solve, "input may contain only");
    }
}
