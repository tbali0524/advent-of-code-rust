//! [aoc](https://adventofcode.com/2022/day/24)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 24,
        title: "Blizzard Basin",
        solution: ("297", "856"),
        example_solutions: vec![("10", "30"), ("18", "54")],
        solve_method: SolveMethod::AITranslated,
    }
}

const DELTAS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

struct Blizzard {
    dx: isize,
    dy: isize,
    from_x: usize,
    from_y: usize,
    start_pos: usize,
    cycle: usize,
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

fn lcm(a: usize, b: usize) -> usize {
    a / gcd(a, b) * b
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let max_y = input.len();
    let max_x = input[0].len();
    if max_x == 0 {
        return Err("input lines must not be empty".into());
    }
    let mut grid = Vec::with_capacity(max_y);
    for &line in input {
        if line.len() != max_x {
            return Err("all input lines must have the same length".into());
        }
        grid.push(line.as_bytes().to_vec());
    }
    let start_y = 0;
    let target_y = max_y - 1;
    let start_x = grid[start_y]
        .iter()
        .position(|&c| c == b'.')
        .ok_or("top row must contain an entrance")?;
    let target_x = grid[target_y]
        .iter()
        .position(|&c| c == b'.')
        .ok_or("bottom row must contain an exit")?;
    let mut blizzards = Vec::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            let (dx, dy) = match c {
                b'#' | b'.' => continue,
                b'>' => (1, 0),
                b'v' => (0, 1),
                b'<' => (-1, 0),
                b'^' => (0, -1),
                _ => {
                    return Err(format!("invalid grid character `{}`", c as char).into());
                }
            };
            let mut from_x = x as isize;
            let mut from_y = y as isize;
            let mut start_pos = 0usize;
            loop {
                from_x -= dx;
                from_y -= dy;
                if from_x < 0 || from_x >= max_x as isize || from_y < 0 || from_y >= max_y as isize
                {
                    break;
                }
                if grid[from_y as usize][from_x as usize] == b'#' {
                    break;
                }
                start_pos += 1;
            }
            from_x += dx;
            from_y += dy;
            let mut to_x = x as isize;
            let mut to_y = y as isize;
            let mut cycle = start_pos + 1;
            loop {
                to_x += dx;
                to_y += dy;
                if to_x < 0 || to_x >= max_x as isize || to_y < 0 || to_y >= max_y as isize {
                    break;
                }
                if grid[to_y as usize][to_x as usize] == b'#' {
                    break;
                }
                cycle += 1;
            }
            blizzards.push(Blizzard {
                dx,
                dy,
                from_x: from_x as usize,
                from_y: from_y as usize,
                start_pos,
                cycle,
            });
        }
    }
    // ---------- Precalculate blizzard positions
    let mut lcm_cycles = 1usize;
    for blizzard in &blizzards {
        lcm_cycles = lcm(lcm_cycles, blizzard.cycle);
    }
    let cell_count = max_x * max_y;
    let mut has_blizzard = vec![false; lcm_cycles * cell_count];
    for step in 0..lcm_cycles {
        for blizzard in &blizzards {
            let pos = (step + blizzard.start_pos) % blizzard.cycle;
            let x = (blizzard.from_x as isize + blizzard.dx * pos as isize) as usize;
            let y = (blizzard.from_y as isize + blizzard.dy * pos as isize) as usize;
            has_blizzard[step * cell_count + y * max_x + x] = true;
        }
    }
    // ---------- Part 1 + 2
    let mut ans1: Option<usize> = None;
    let mut q = VecDeque::new();
    q.push_back((start_x, start_y, 0usize, 0u8));
    let mut visited = vec![false; 3 * lcm_cycles * cell_count];
    visited[start_y * max_x + start_x] = true;
    while let Some((x, y, step, phase)) = q.pop_front() {
        let next_step = step + 1;
        let next_step_phase = next_step % lcm_cycles;
        let blizzard_offset = next_step_phase * cell_count;
        for &(dx, dy) in &DELTAS {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx < 0 || nx >= max_x as isize || ny < 0 || ny >= max_y as isize {
                continue;
            }
            let nx = nx as usize;
            let ny = ny as usize;
            if grid[ny][nx] == b'#' {
                continue;
            }
            let mut next_phase = phase;
            if phase == 1 && nx == start_x && ny == start_y {
                next_phase = 2;
            } else if phase != 1 && nx == target_x && ny == target_y {
                if ans1.is_none() {
                    ans1 = Some(next_step);
                }
                if phase == 2 {
                    return Ok((ans1.unwrap().to_string(), next_step.to_string()));
                }
                next_phase = phase + 1;
            }
            let cell_idx = blizzard_offset + ny * max_x + nx;
            if has_blizzard[cell_idx] {
                continue;
            }
            let visited_idx = next_phase as usize * lcm_cycles * cell_count + cell_idx;
            if visited[visited_idx] {
                continue;
            }
            visited[visited_idx] = true;
            q.push_back((nx, ny, next_step, next_phase));
        }
        // wait
        let next_phase = phase;
        let cell_idx = blizzard_offset + y * max_x + x;
        if has_blizzard[cell_idx] {
            continue;
        }
        let visited_idx = next_phase as usize * lcm_cycles * cell_count + cell_idx;
        if visited[visited_idx] {
            continue;
        }
        visited[visited_idx] = true;
        q.push_back((x, y, next_step, next_phase));
    }
    Err("no solution found".into())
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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_empty_line() {
        test_invalid_msg(&[""], solve, "input lines must not be empty");
    }

    #[test]
    fn invalid_not_rectangular() {
        test_invalid_msg(
            &["#.#", "#."],
            solve,
            "all input lines must have the same length",
        );
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(&["#.#", "#x#", "#.#"], solve, "invalid grid character");
    }

    #[test]
    fn invalid_top_entrance() {
        test_invalid_msg(
            &["###", "#.#", "#.#"],
            solve,
            "top row must contain an entrance",
        );
    }

    #[test]
    fn invalid_bottom_exit() {
        test_invalid_msg(
            &["#.#", "#.#", "###"],
            solve,
            "bottom row must contain an exit",
        );
    }
}
