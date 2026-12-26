//! [aoc](https://adventofcode.com/2021/day/11)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 11,
        title: "Dumbo Octopus",
        solution: ("1747", "505"),
        example_solutions: vec![("1656", "195")],
        solve_method: SolveMethod::AITranslated,
    }
}

const SIZE: usize = 10;
const MAX_STEPS_PART1: usize = 100;

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != SIZE {
        Err(format!("input must have exactly {SIZE} lines"))?;
    }
    let mut energies = Vec::with_capacity(SIZE * SIZE);
    for (y, line) in input.iter().enumerate() {
        if line.len() != SIZE {
            Err(format!(
                "each line must have {SIZE} digits (line {})",
                y + 1
            ))?;
        }
        for c in line.chars() {
            let digit = c
                .to_digit(10)
                .ok_or_else(|| format!("invalid digit in line {}", y + 1))?;
            energies.push(digit as u8);
        }
    }
    // ---------- Part 1 + Part 2
    let mut ans1 = -1i64;
    let mut ans2 = -1i64;
    let mut count_flashes = 0u64;
    let mut step = 0usize;
    loop {
        step += 1;
        for energy in &mut energies {
            *energy += 1;
        }
        let mut flash_queue = Vec::new();
        let mut flashed = [false; SIZE * SIZE];
        for (pos, &energy) in energies.iter().enumerate() {
            if energy == 10 {
                flashed[pos] = true;
                flash_queue.push(pos);
            }
        }
        let mut read_idx = 0;
        while read_idx < flash_queue.len() {
            let pos = flash_queue[read_idx];
            read_idx += 1;
            let x = pos % SIZE;
            let y = pos / SIZE;
            for dy in -1isize..=1 {
                let y1 = y as isize + dy;
                if !(0..SIZE as isize).contains(&y1) {
                    continue;
                }
                for dx in -1isize..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let x1 = x as isize + dx;
                    if !(0..SIZE as isize).contains(&x1) {
                        continue;
                    }
                    let pos1 = y1 as usize * SIZE + x1 as usize;
                    if flashed[pos1] {
                        continue;
                    }
                    energies[pos1] += 1;
                    if energies[pos1] <= 9 {
                        continue;
                    }
                    flashed[pos1] = true;
                    flash_queue.push(pos1);
                }
            }
        }
        let flashed_count = flash_queue.len();
        count_flashes += flashed_count as u64;
        for &pos in &flash_queue {
            energies[pos] = 0;
        }
        if step == MAX_STEPS_PART1 {
            ans1 = count_flashes as i64;
        }
        if ans2 < 0 && flashed_count == SIZE * SIZE {
            ans2 = step as i64;
        }
        if ans1 >= 0 && ans2 >= 0 {
            break;
        }
        if step == 1000 {
            break;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_line_count() {
        test_invalid_msg(&["123"], solve, "exactly 10 lines");
    }

    #[test]
    fn invalid_line_length() {
        let valid = "1234567890";
        test_invalid_msg(
            &[
                valid, valid, valid, valid, valid, valid, valid, valid, valid, "123",
            ],
            solve,
            "10 digits",
        );
    }

    #[test]
    fn invalid_digit() {
        let valid = "1234567890";
        test_invalid_msg(
            &[
                valid,
                valid,
                valid,
                valid,
                valid,
                valid,
                valid,
                valid,
                valid,
                "123456789a",
            ],
            solve,
            "invalid digit",
        );
    }
}
