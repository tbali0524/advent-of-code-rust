//! [aoc](https://adventofcode.com/2022/day/23)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 23,
        title: "Unstable Diffusion",
        solution: ("3766", "954"),
        example_solutions: vec![("110", "20")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_TURNS_PART1: i64 = 10;
const DELTA_CONSIDERING: [[(i64, i64); 3]; 4] = [
    [(0, -1), (-1, -1), (1, -1)],
    [(0, 1), (-1, 1), (1, 1)],
    [(-1, 0), (-1, -1), (-1, 1)],
    [(1, 0), (1, -1), (1, 1)],
];

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut elves = Vec::new();
    for (y, &line) in input.iter().enumerate() {
        if line.is_empty() {
            return Err("input lines must not be empty".into());
        }
        for (x, c) in line.chars().enumerate() {
            match c {
                '#' => elves.push((x as i64, y as i64)),
                '.' => {}
                _ => {
                    return Err(
                        format!("only `#` and `.` are allowed in the map, found `{c}`").into(),
                    );
                }
            }
        }
    }
    if elves.is_empty() {
        return Err("input must contain at least one elf".into());
    }
    // ---------- Part 1 + 2
    let mut ans1: Option<i64> = None;
    let mut ans2: Option<i64> = None;
    let mut turn: i64 = 0;
    loop {
        let is_tile_elf = elves.iter().copied().collect::<HashSet<_>>();
        let first_dir = (turn % 4) as usize;
        let mut proposed_elves = Vec::with_capacity(elves.len());
        let mut count_tile_proposed: HashMap<(i64, i64), usize> = HashMap::new();
        for &(x, y) in &elves {
            let mut ok_dir: Option<usize> = None;
            let mut count_dir_ok = 0;
            for i in 0..4 {
                let dir = (first_dir + i) % 4;
                let is_dir_ok = DELTA_CONSIDERING[dir]
                    .iter()
                    .all(|&(dx, dy)| !is_tile_elf.contains(&(x + dx, y + dy)));
                if is_dir_ok {
                    count_dir_ok += 1;
                    if ok_dir.is_none() {
                        ok_dir = Some(dir);
                    }
                }
            }
            let proposed_elf = if count_dir_ok == 4 || count_dir_ok == 0 {
                (x, y)
            } else {
                let (dx, dy) = DELTA_CONSIDERING[ok_dir.unwrap()][0];
                (x + dx, y + dy)
            };
            proposed_elves.push(proposed_elf);
            *count_tile_proposed.entry(proposed_elf).or_insert(0) += 1;
        }
        let mut new_elves = Vec::with_capacity(elves.len());
        for (idx, &proposed_elf) in proposed_elves.iter().enumerate() {
            if count_tile_proposed[&proposed_elf] > 1 {
                new_elves.push(elves[idx]);
            } else {
                new_elves.push(proposed_elf);
            }
        }
        turn += 1;
        if ans1.is_none() && turn == MAX_TURNS_PART1 {
            let min_x = new_elves.iter().map(|elf| elf.0).min().unwrap();
            let max_x = new_elves.iter().map(|elf| elf.0).max().unwrap();
            let min_y = new_elves.iter().map(|elf| elf.1).min().unwrap();
            let max_y = new_elves.iter().map(|elf| elf.1).max().unwrap();
            ans1 = Some((max_x - min_x + 1) * (max_y - min_y + 1) - elves.len() as i64);
        }
        if ans2.is_none() && elves == new_elves {
            ans2 = Some(turn);
        }
        if let (Some(a1), Some(a2)) = (ans1, ans2) {
            return Ok((a1.to_string(), a2.to_string()));
        }
        elves = new_elves;
    }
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
        test_invalid_msg(&["#.", ""], solve, "input lines must not be empty");
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(&["#x"], solve, "only `#` and `.` are allowed");
    }

    #[test]
    fn invalid_no_elves() {
        test_invalid_msg(&["..", ".."], solve, "input must contain at least one elf");
    }
}
