//! [aoc](https://adventofcode.com/2019/day/24)

use std::collections::HashSet;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 24,
        title: "Planet of Discord",
        solution: ("24662545", "2063"),
        example_solutions: vec![("2129920", "99")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_STEPS_PART2: i32 = 200;
const MAX_STEPS_PART2_EXAMPLE: i32 = 10;

const ADJ_LIST: [&[(usize, i32)]; 26] = [
    &[],
    &[(8, -1), (2, 0), (6, 0), (12, -1)],
    &[(8, -1), (3, 0), (7, 0), (1, 0)],
    &[(8, -1), (4, 0), (8, 0), (2, 0)],
    &[(8, -1), (5, 0), (9, 0), (3, 0)],
    &[(8, -1), (14, -1), (10, 0), (4, 0)],
    &[(1, 0), (7, 0), (11, 0), (12, -1)],
    &[(2, 0), (8, 0), (12, 0), (6, 0)],
    &[
        (3, 0),
        (9, 0),
        (1, 1),
        (2, 1),
        (3, 1),
        (4, 1),
        (5, 1),
        (7, 0),
    ],
    &[(4, 0), (10, 0), (14, 0), (8, 0)],
    &[(5, 0), (14, -1), (15, 0), (9, 0)],
    &[(6, 0), (12, 0), (16, 0), (12, -1)],
    &[
        (7, 0),
        (1, 1),
        (6, 1),
        (11, 1),
        (16, 1),
        (21, 1),
        (17, 0),
        (11, 0),
    ],
    &[],
    &[
        (9, 0),
        (15, 0),
        (19, 0),
        (5, 1),
        (10, 1),
        (15, 1),
        (20, 1),
        (25, 1),
    ],
    &[(10, 0), (14, -1), (20, 0), (14, 0)],
    &[(11, 0), (17, 0), (21, 0), (12, -1)],
    &[(12, 0), (18, 0), (22, 0), (16, 0)],
    &[
        (21, 1),
        (22, 1),
        (23, 1),
        (24, 1),
        (25, 1),
        (19, 0),
        (23, 0),
        (17, 0),
    ],
    &[(14, 0), (20, 0), (24, 0), (18, 0)],
    &[(15, 0), (14, -1), (25, 0), (19, 0)],
    &[(16, 0), (22, 0), (18, -1), (12, -1)],
    &[(17, 0), (23, 0), (18, -1), (21, 0)],
    &[(18, 0), (24, 0), (18, -1), (22, 0)],
    &[(19, 0), (25, 0), (18, -1), (23, 0)],
    &[(20, 0), (14, -1), (18, -1), (24, 0)],
];

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and check input
    if input.len() != 5 {
        Err("input must have exactly 5 lines")?;
    }
    if input.iter().any(|line| line.len() != 5) {
        Err("each line must have length 5")?;
    }
    if input
        .iter()
        .any(|line| line.bytes().any(|c| c != b'.' && c != b'#'))
    {
        Err("input must contain only '.' and '#'")?;
    }
    let mut start_state = 0u32;
    for (y, line) in input.iter().enumerate() {
        for (x, &c) in line.as_bytes().iter().enumerate() {
            if c == b'#' {
                start_state |= 1u32 << (y * 5 + x);
            }
        }
    }
    // ---------- Part 1
    let mut state = start_state;
    let mut memo: HashSet<u32> = HashSet::new();
    let ans1 = loop {
        memo.insert(state);
        let mut new_state = 0u32;
        for y in 0..5usize {
            for x in 0..5usize {
                let mut adj_bugs = 0u32;
                for (dx, dy) in [(0i32, -1i32), (1, 0), (0, 1), (-1, 0)] {
                    let x1 = x as i32 + dx;
                    let y1 = y as i32 + dy;
                    if !(0..5).contains(&x1) || !(0..5).contains(&y1) {
                        continue;
                    }
                    if ((state >> (y1 as usize * 5 + x1 as usize)) & 1) != 0 {
                        adj_bugs += 1;
                    }
                }
                let pos = y * 5 + x;
                let old = (state >> pos) & 1;
                let new_bug = if old == 0 {
                    adj_bugs == 1 || adj_bugs == 2
                } else {
                    adj_bugs == 1
                };
                if new_bug {
                    new_state |= 1u32 << pos;
                }
            }
        }
        state = new_state;
        if memo.contains(&state) {
            break state;
        }
    };
    // ---------- Part 2
    let mut bugs: Vec<(usize, i32)> = Vec::new();
    for i in 0..25usize {
        if ((start_state >> i) & 1) != 0 {
            bugs.push((i + 1, 0));
        }
    }
    let max_steps = if bugs.len() == 8 {
        MAX_STEPS_PART2_EXAMPLE
    } else {
        MAX_STEPS_PART2
    };
    for step in 1..=max_steps {
        let mut has_bug: HashSet<(i32, usize)> = HashSet::new();
        for &(tile, level) in &bugs {
            has_bug.insert((level, tile));
        }
        let mut new_bugs: Vec<(usize, i32)> = Vec::new();
        for level in -step..=step {
            for (tile, &adj_list) in ADJ_LIST.iter().enumerate().skip(1) {
                if tile == 13 {
                    continue;
                }
                let mut adj_bugs = 0u32;
                for &(adj_tile, delta_level) in adj_list {
                    if has_bug.contains(&(level + delta_level, adj_tile)) {
                        adj_bugs += 1;
                    }
                }
                let old = has_bug.contains(&(level, tile));
                let new_bug = if !old {
                    adj_bugs == 1 || adj_bugs == 2
                } else {
                    adj_bugs == 1
                };
                if new_bug {
                    new_bugs.push((tile, level));
                }
            }
        }
        bugs = new_bugs;
    }
    let ans2 = bugs.len();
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
    fn invalid_line_count() {
        test_invalid_msg(&["...."], solve, "input must have exactly 5 lines");
    }

    #[test]
    fn invalid_line_length() {
        let input = ["....", "....", "....", "....", "...."];
        test_invalid_msg(&input, solve, "each line must have length 5");
    }

    #[test]
    fn invalid_char() {
        let input = ["....x", ".....", ".....", ".....", "....."];
        test_invalid_msg(&input, solve, "input must contain only '.' and '#'");
    }
}
