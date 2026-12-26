//! [aoc](https://adventofcode.com/2016/day/17)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 17,
        title: "Two Steps Forward",
        solution: ("DUDRLRRDDR", "788"),
        example_solutions: vec![("DDRRRD", "370"), ("DRURDRUDDLLDLUURRDULRLDUUDDDRR", "830")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_X: usize = 4;
const MAX_Y: usize = 4;
const DIR_NAMES: [u8; 4] = *b"UDLR";
const DELTAS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let salt = input[0];
    if salt.is_empty() {
        Err("input must not be empty")?;
    }
    // ---------- Part 1 + 2
    let mut ans1 = String::new();
    let mut ans2 = 0usize;
    let mut queue = VecDeque::new();
    queue.push_back((0usize, 0usize, String::new()));
    while let Some((x, y, path)) = queue.pop_front() {
        if x == MAX_X - 1 && y == MAX_Y - 1 {
            if ans1.is_empty() {
                ans1 = path.clone();
            }
            ans2 = ans2.max(path.len());
            continue;
        }
        let lock = format!("{:x}", md5::compute(format!("{salt}{path}")));
        let lock = lock.as_bytes();
        for (dir, &(dx, dy)) in DELTAS.iter().enumerate() {
            let x1 = x as isize + dx;
            let y1 = y as isize + dy;
            if x1 < 0 || x1 >= MAX_X as isize || y1 < 0 || y1 >= MAX_Y as isize {
                continue;
            }
            if !(b'b'..=b'f').contains(&lock[dir]) {
                continue;
            }
            let mut next_path = path.clone();
            next_path.push(DIR_NAMES[dir] as char);
            queue.push_back((x1 as usize, y1 as usize, next_path));
        }
    }
    if ans1.is_empty() {
        Err("no solution found")?;
    }
    Ok((ans1, ans2.to_string()))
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
    fn invalid_single_line() {
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[""], solve, "input must not be empty");
    }
}
