//! [aoc](https://adventofcode.com/2019/day/18)

use std::collections::{HashSet, VecDeque};

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 18,
        title: "Many-Worlds Interpretation",
        solution: ("5858", "2144"),
        example_solutions: vec![
            ("8", "0"),
            ("86", "0"),
            ("132", "0"),
            ("136", "0"),
            ("81", "0"),
            ("0", "8"),
            ("0", "24"),
            ("0", "32"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

const BITS_PER_POS: u32 = 8;
const BITS_PER_COORD: u32 = 2 * BITS_PER_POS;
const MASK_POS: u64 = (1 << BITS_PER_POS) - 1;
const MASK_COORD: u64 = (1 << BITS_PER_COORD) - 1;

fn cell(grid: &[Vec<u8>], y: i32, x: i32) -> u8 {
    if y < 0 || x < 0 {
        return b'#';
    }
    grid.get(y as usize)
        .and_then(|row| row.get(x as usize))
        .copied()
        .unwrap_or(b'#')
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    if input.iter().any(|line| line.is_empty()) {
        Err("input must not contain empty lines")?;
    }
    let max_y = input.len();
    let max_x = input[0].len();
    if input.iter().any(|line| line.len() != max_x) {
        Err("all input lines must have the same length")?;
    }
    if max_x > 256 || max_y > 256 {
        Err("invalid input: grid dimensions must not exceed 256")?;
    }
    let mut grid = input
        .iter()
        .map(|line| line.bytes().collect::<Vec<u8>>())
        .collect::<Vec<_>>();
    if grid
        .iter()
        .flat_map(|row| row.iter())
        .any(|&c| !(c == b'#' || c == b'.' || c == b'@' || c.is_ascii_alphabetic()))
    {
        Err("invalid input: unknown character")?;
    }
    let mut max_keys = 0u32;
    let mut start_x: i32 = -1;
    let mut start_y: i32 = -1;
    for (y, row) in grid.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == b'@' {
                start_x = x as i32;
                start_y = y as i32;
                continue;
            }
            if c.is_ascii_lowercase() {
                let key = u32::from(c - b'a');
                if key >= max_keys {
                    max_keys = key + 1;
                }
            }
        }
    }
    if start_x < 0 || max_keys == 0 {
        Err("invalid input: grid must contain a start position and at least one key")?;
    }
    if start_x < 1 || start_y < 1 || start_x + 1 >= max_x as i32 || start_y + 1 >= max_y as i32 {
        Err("invalid input: start position must not be on the border")?;
    }
    let mut pattern = String::new();
    for dy in -1i32..=1 {
        let row = &grid[(start_y + dy) as usize];
        for dx in -1i32..=1 {
            pattern.push(char::from(row[(start_x + dx) as usize]));
        }
    }
    let pattern_ok = pattern == "....@....";
    // ---------- Part 1
    let mut ans1 = 0u64;
    if !pattern_ok || max_x >= 80 {
        let robot_hash = ((start_y as u64) << BITS_PER_POS) | (start_x as u64);
        ans1 = solve_part1(&grid, robot_hash, max_keys, 1)?;
    }
    if !pattern_ok {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    // ---------- Part 2
    let sx = start_x as usize;
    let sy = start_y as usize;
    grid[sy - 1][sx - 1] = b'@';
    grid[sy - 1][sx] = b'#';
    grid[sy - 1][sx + 1] = b'@';
    grid[sy][sx - 1] = b'#';
    grid[sy][sx] = b'#';
    grid[sy][sx + 1] = b'#';
    grid[sy + 1][sx - 1] = b'@';
    grid[sy + 1][sx] = b'#';
    grid[sy + 1][sx + 1] = b'@';
    let robot_hashes = [
        (((start_y - 1) as u64) << BITS_PER_POS) | ((start_x - 1) as u64),
        (((start_y - 1) as u64) << BITS_PER_POS) | ((start_x + 1) as u64),
        (((start_y + 1) as u64) << BITS_PER_POS) | ((start_x - 1) as u64),
        (((start_y + 1) as u64) << BITS_PER_POS) | ((start_x + 1) as u64),
    ];
    let mut ans2 = 0u64;
    for robot_hash in robot_hashes {
        ans2 += solve_part2(&grid, robot_hash);
    }
    Ok((ans1.to_string(), ans2.to_string()))
}

fn solve_part1(
    grid: &[Vec<u8>],
    robot_hash: u64,
    max_keys: u32,
    max_robots: u32,
) -> Result<u64, String> {
    let target_keys = (1u32 << max_keys) - 1;
    let mut visited: HashSet<(u32, u64)> = HashSet::new();
    visited.insert((0, robot_hash));
    let mut q = VecDeque::new();
    q.push_back((robot_hash, 0u32, 0u64));
    while let Some((robot_hash, keys, steps)) = q.pop_front() {
        if keys == target_keys {
            return Ok(steps);
        }
        for idx_robot in 0..max_robots {
            let shift = idx_robot * BITS_PER_COORD;
            let xy = (robot_hash >> shift) & MASK_COORD;
            let x = (xy & MASK_POS) as i32;
            let y = ((xy >> BITS_PER_POS) & MASK_POS) as i32;
            for (dx, dy) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                let x1 = x + dx;
                let y1 = y + dy;
                let mut keys1 = keys;
                let c = cell(grid, y1, x1);
                if c == b'#' {
                    continue;
                }
                if c.is_ascii_lowercase() {
                    keys1 |= 1u32 << u32::from(c - b'a');
                } else if c.is_ascii_uppercase() && (keys & (1u32 << u32::from(c - b'A'))) == 0 {
                    continue;
                }
                let robot_hash1 = (robot_hash & !(MASK_COORD << shift))
                    | ((((y1 as u64) << BITS_PER_POS) | (x1 as u64)) << shift);
                if visited.contains(&(keys1, robot_hash1)) {
                    continue;
                }
                visited.insert((keys1, robot_hash1));
                q.push_back((robot_hash1, keys1, steps + 1));
            }
        }
    }
    Err("No solution found".to_string())
}

fn solve_part2(grid: &[Vec<u8>], robot_hash: u64) -> u64 {
    let mut visited: HashSet<(u32, u64)> = HashSet::new();
    visited.insert((0, robot_hash));
    let mut q = VecDeque::new();
    q.push_back((robot_hash, 0u32, 0u32, 0u64));
    let mut max_keys = 0u32;
    let mut max_steps = 0u64;
    while let Some((robot_hash, keys, count_keys, steps)) = q.pop_front() {
        let x = (robot_hash & MASK_POS) as i32;
        let y = ((robot_hash >> BITS_PER_POS) & MASK_POS) as i32;
        for (dx, dy) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
            let x1 = x + dx;
            let y1 = y + dy;
            let mut keys1 = keys;
            let mut count_keys1 = count_keys;
            let c = cell(grid, y1, x1);
            if c == b'#' {
                continue;
            }
            if c.is_ascii_lowercase() {
                keys1 |= 1u32 << u32::from(c - b'a');
                if keys1 != keys {
                    count_keys1 += 1;
                    if count_keys1 > max_keys {
                        max_keys = count_keys1;
                        max_steps = steps + 1;
                    }
                }
            }
            let robot_hash1 = ((y1 as u64) << BITS_PER_POS) | (x1 as u64);
            if visited.contains(&(keys1, robot_hash1)) {
                continue;
            }
            visited.insert((keys1, robot_hash1));
            q.push_back((robot_hash1, keys1, count_keys1, steps + 1));
        }
    }
    max_steps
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
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_no_start_or_key() {
        test_invalid_msg(&["###", "#.#", "###"], solve, "invalid input");
    }

    #[test]
    fn invalid_ragged() {
        test_invalid_msg(&["#.#", "#"], solve, "same length");
    }
}
