//! [aoc](https://adventofcode.com/2020/day/24)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashSet;

const EVEN_NB: [(i32, i32); 6] = [(-1, -1), (0, -1), (-1, 0), (1, 0), (-1, 1), (0, 1)];
const ODD_NB: [(i32, i32); 6] = [(0, -1), (1, -1), (-1, 0), (1, 0), (0, 1), (1, 1)];
const MAX_STEPS: usize = 100;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 24,
        title: "Lobby Layout",
        solution: ("391", "3876"),
        example_solutions: vec![("10", "2208")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn move_index(dir: &str) -> Result<usize, &'static str> {
    match dir {
        "nw" => Ok(0),
        "ne" => Ok(1),
        "w" => Ok(2),
        "e" => Ok(3),
        "sw" => Ok(4),
        "se" => Ok(5),
        _ => Err("Invalid input"),
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut flipped: HashSet<(i32, i32)> = HashSet::new();
    let mut ans1: i32 = 0;
    for &line in input {
        let chars: Vec<char> = line.chars().collect();
        let mut x = 0i32;
        let mut y = 0i32;
        let mut i = 0usize;
        while i < chars.len() {
            let dir = if chars[i] == 's' || chars[i] == 'n' {
                if i + 1 >= chars.len() {
                    return Err("Invalid input".into());
                }
                let mut s = String::new();
                s.push(chars[i]);
                s.push(chars[i + 1]);
                i += 1;
                s
            } else {
                chars[i].to_string()
            };
            let idx_dir = move_index(&dir)?;
            let (dx, dy) = if y % 2 == 0 {
                EVEN_NB[idx_dir]
            } else {
                ODD_NB[idx_dir]
            };
            x += dx;
            y += dy;
            i += 1;
        }
        if flipped.contains(&(x, y)) {
            flipped.remove(&(x, y));
            ans1 -= 1;
        } else {
            flipped.insert((x, y));
            ans1 += 1;
        }
    }
    // ---------- Part 2
    let mut prev_tiles: Vec<(i32, i32)> = flipped.into_iter().collect();
    for _ in 0..MAX_STEPS {
        let mut to_check_list: Vec<(i32, i32)> = Vec::new();
        let mut to_check_set: HashSet<(i32, i32)> = HashSet::new();
        let mut prev_grid: HashSet<(i32, i32)> = HashSet::new();
        for &(x, y) in &prev_tiles {
            if to_check_set.insert((x, y)) {
                to_check_list.push((x, y));
            }
            prev_grid.insert((x, y));
            let nb_deltas = if y % 2 == 0 { EVEN_NB } else { ODD_NB };
            for &(dx, dy) in &nb_deltas {
                let (x1, y1) = (x + dx, y + dy);
                if to_check_set.insert((x1, y1)) {
                    to_check_list.push((x1, y1));
                }
            }
        }
        let mut next_tiles: Vec<(i32, i32)> = Vec::new();
        for &(x, y) in &to_check_list {
            let mut count = 0;
            let nb_deltas = if y % 2 == 0 { EVEN_NB } else { ODD_NB };
            for &(dx, dy) in &nb_deltas {
                let (x1, y1) = (x + dx, y + dy);
                if prev_grid.contains(&(x1, y1)) {
                    count += 1;
                }
            }
            let is_black = prev_grid.contains(&(x, y));
            if (is_black && (count == 1 || count == 2)) || (!is_black && count == 2) {
                next_tiles.push((x, y));
            }
        }
        prev_tiles = next_tiles;
    }
    let ans2 = prev_tiles.len();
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
    fn invalid_direction() {
        test_invalid_msg(&["x"], solve, "Invalid input");
    }

    #[test]
    fn invalid_short_direction() {
        test_invalid_msg(&["n"], solve, "Invalid input");
    }
}
