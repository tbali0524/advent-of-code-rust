//! [aoc](https://adventofcode.com/2019/day/10)

use std::cmp::Ordering;
use std::f64::consts::{FRAC_PI_2, PI};

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 10,
        title: "Monitoring Station",
        solution: ("292", "317"),
        example_solutions: vec![
            ("8", "0"),
            ("33", "0"),
            ("35", "0"),
            ("41", "0"),
            ("210", "802"),
            ("0", "1303"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

const ASTEROID_COUNT_PART2: usize = 200;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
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
    if input
        .iter()
        .any(|line| line.bytes().any(|c| !matches!(c, b'.' | b'#' | b'X')))
    {
        Err("input must contain only '.', '#' and 'X'")?;
    }
    let grid = input
        .iter()
        .map(|line| line.bytes().collect::<Vec<u8>>())
        .collect::<Vec<_>>();
    if !grid.iter().any(|row| row.contains(&b'#')) {
        Err("input must contain at least one asteroid")?;
    }
    // ---------- Part 1
    let mut ans1 = 0usize;
    let mut station_x = 0usize;
    let mut station_y = 0usize;
    let mut has_x = false;
    'outer: for y in 0..max_y {
        for x in 0..max_x {
            let cell = grid[y][x];
            if cell == b'X' {
                has_x = true;
                ans1 = 0;
                station_x = x;
                station_y = y;
                break 'outer;
            }
            if cell != b'#' {
                continue;
            }
            let mut count = 0usize;
            for ast_y in 0..max_y {
                for ast_x in 0..max_x {
                    if grid[ast_y][ast_x] != b'#' {
                        continue;
                    }
                    if (ast_x == x) && (ast_y == y) {
                        continue;
                    }
                    let dx = (ast_x as i32 - x as i32).signum();
                    let dy = (ast_y as i32 - y as i32).signum();
                    let mut is_ok = true;
                    if dy == 0 {
                        let space_y = y;
                        let mut space_x = x as i32 + dx;
                        while space_x != ast_x as i32 {
                            if grid[space_y][space_x as usize] == b'#' {
                                is_ok = false;
                                break;
                            }
                            space_x += dx;
                        }
                    } else {
                        let max_step = (ast_y as i32 - y as i32).abs();
                        let steepness = (ast_x as i32 - x as i32).abs() as f64 / max_step as f64;
                        for step in 1..max_step {
                            let space_y = (y as i32 + step * dy) as usize;
                            let space_x_f = x as f64 + step as f64 * steepness * dx as f64;
                            if (space_x_f - space_x_f.round()).abs() > 0.0001 {
                                continue;
                            }
                            let space_x = space_x_f.round() as usize;
                            if grid[space_y][space_x] == b'#' {
                                is_ok = false;
                                break;
                            }
                        }
                    }
                    if !is_ok {
                        continue;
                    }
                    count += 1;
                }
            }
            if count > ans1 {
                ans1 = count;
                station_x = x;
                station_y = y;
            }
        }
    }
    // ---------- Part 2
    let mut ans2 = 0i32;
    let x = station_x as i32;
    let y = station_y as i32;
    let mut asteroids: Vec<(f64, i64, i32, i32)> = Vec::new();
    let mut directions: Vec<f64> = Vec::new();
    for (ast_y, row) in grid.iter().enumerate() {
        for (ast_x, &cell) in row.iter().enumerate() {
            if cell != b'#' {
                continue;
            }
            if (x == ast_x as i32) && (y == ast_y as i32) {
                continue;
            }
            let mut direction =
                FRAC_PI_2 - ((y - ast_y as i32) as f64).atan2((ast_x as i32 - x) as f64);
            if direction < 0.0 {
                direction += 2.0 * PI;
            }
            let dx = ast_x as i64 - x as i64;
            let dy = ast_y as i64 - y as i64;
            let dist2 = dx * dx + dy * dy;
            asteroids.push((direction, dist2, ast_x as i32, ast_y as i32));
            if !directions.contains(&direction) {
                directions.push(direction);
            }
        }
    }
    let max_asteroid = asteroids.len();
    asteroids.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.1.cmp(&b.1))
    });
    directions.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let mut count_shot = 0usize;
    let mut idx_direction: isize = -1;
    if !directions.is_empty() {
        loop {
            if asteroids.is_empty() {
                break;
            }
            idx_direction = (idx_direction + 1) % directions.len() as isize;
            let target_direction = directions[idx_direction as usize];
            if let Some(pos) = asteroids.iter().position(|a| a.0 == target_direction) {
                count_shot += 1;
                if count_shot == ASTEROID_COUNT_PART2 {
                    let asteroid = asteroids[pos];
                    ans2 = asteroid.2 * 100 + asteroid.3;
                    break;
                }
                if count_shot == max_asteroid - 1 {
                    if has_x {
                        let asteroid = asteroids[pos];
                        ans2 = asteroid.2 * 100 + asteroid.3;
                    }
                    break;
                }
                asteroids.remove(pos);
            }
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_char() {
        test_invalid_msg(&["a"], solve, "input must contain only");
    }

    #[test]
    fn invalid_ragged() {
        test_invalid_msg(&["#.", "#"], solve, "same length");
    }
}
