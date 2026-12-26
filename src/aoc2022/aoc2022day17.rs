//! [aoc](https://adventofcode.com/2022/day/17)

use std::collections::HashMap;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 17,
        title: "Pyroclastic Flow",
        solution: ("3161", "1575931232076"),
        example_solutions: vec![("3068", "1514285714288")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_TURNS_PART1: i64 = 2022;
const MAX_TURNS_PART2: i64 = 1_000_000_000_000;
const PIT_WIDTH: i64 = 7;

struct RockShape {
    max_x: i64,
    max_y: i64,
    rows: &'static [u8],
}

const HORIZONTAL_ROWS: &[u8] = &[0b1111];
const CROSS_ROWS: &[u8] = &[0b010, 0b111, 0b010];
const L_ROWS: &[u8] = &[0b111, 0b100, 0b100];
const VERTICAL_ROWS: &[u8] = &[0b1, 0b1, 0b1, 0b1];
const SQUARE_ROWS: &[u8] = &[0b11, 0b11];

const ROCKS: [RockShape; 5] = [
    RockShape {
        max_x: 4,
        max_y: 1,
        rows: HORIZONTAL_ROWS,
    },
    RockShape {
        max_x: 3,
        max_y: 3,
        rows: CROSS_ROWS,
    },
    RockShape {
        max_x: 3,
        max_y: 3,
        rows: L_ROWS,
    },
    RockShape {
        max_x: 1,
        max_y: 4,
        rows: VERTICAL_ROWS,
    },
    RockShape {
        max_x: 2,
        max_y: 2,
        rows: SQUARE_ROWS,
    },
];

struct Pit {
    wind: Vec<u8>,
    max_y: i64,
    shape: Vec<u8>,
    idx_next_rock: usize,
    idx_next_wind: usize,
}

impl Pit {
    fn new(wind: &str) -> Self {
        Self {
            wind: wind.bytes().collect(),
            max_y: 0,
            shape: Vec::new(),
            idx_next_rock: 0,
            idx_next_wind: 0,
        }
    }

    fn can_put_rock_at(&self, rock: &RockShape, x0: i64, y0: i64) -> bool {
        if y0 < 0 || x0 < 0 || x0 + rock.max_x > PIT_WIDTH {
            return false;
        }
        for y in 0..rock.max_y {
            let mask_rock_row = rock.rows[y as usize] << (x0 as u32);
            let row_idx = y0 + y;
            let mask_pit_row = if row_idx >= 0 && row_idx < self.shape.len() as i64 {
                self.shape[row_idx as usize]
            } else {
                0
            };
            if mask_rock_row & mask_pit_row != 0 {
                return false;
            }
        }
        true
    }

    fn put_rock_at(&mut self, rock: &RockShape, x0: i64, y0: i64) {
        if !self.can_put_rock_at(rock, x0, y0) {
            return;
        }
        for y in 0..rock.max_y {
            let row_idx = y0 + y;
            while row_idx >= self.shape.len() as i64 {
                self.shape.push(0);
                self.max_y += 1;
            }
            let mask_rock_row = rock.rows[y as usize] << (x0 as u32);
            self.shape[row_idx as usize] |= mask_rock_row;
        }
    }

    fn sim_rock(&mut self, rock: &RockShape) {
        let mut y = self.max_y + 3;
        let mut x = 2;
        loop {
            if !self.wind.is_empty() {
                let dx = if self.wind[self.idx_next_wind] == b'>' {
                    1
                } else {
                    -1
                };
                self.idx_next_wind = (self.idx_next_wind + 1) % self.wind.len();
                if self.can_put_rock_at(rock, x + dx, y) {
                    x += dx;
                }
            }
            if !self.can_put_rock_at(rock, x, y - 1) {
                self.put_rock_at(rock, x, y);
                break;
            }
            y -= 1;
        }
    }

    fn simulate(&mut self, max_turn: i64) -> i64 {
        for _ in 0..max_turn {
            let rock_idx = self.idx_next_rock;
            self.idx_next_rock = (self.idx_next_rock + 1) % ROCKS.len();
            self.sim_rock(&ROCKS[rock_idx]);
        }
        self.max_y
    }
}

struct MemoPit {
    pit: Pit,
    memo: HashMap<u64, (i64, i64)>,
}

impl MemoPit {
    fn new(wind: &str) -> Self {
        Self {
            pit: Pit::new(wind),
            memo: HashMap::new(),
        }
    }

    fn get_hash(&self) -> u64 {
        let mut hash = 0u64;
        let mut bit = 0u32;
        let max_y = self.pit.max_y;
        for y in (max_y - 6)..max_y {
            let row = if y >= 0 && (y as usize) < self.pit.shape.len() {
                u64::from(self.pit.shape[y as usize])
            } else {
                0b1111111
            };
            hash |= row << bit;
            bit += 7;
        }
        hash |= ((self.pit.idx_next_wind as u64) << 42) | ((self.pit.idx_next_rock as u64) << 56);
        hash
    }

    fn simulate(&mut self, max_turn: i64) -> i64 {
        let mut extra_y = 0i64;
        let mut found_cycle = false;
        let mut turn = 0i64;
        while turn < max_turn {
            let rock_idx = self.pit.idx_next_rock;
            self.pit.idx_next_rock = (self.pit.idx_next_rock + 1) % ROCKS.len();
            self.pit.sim_rock(&ROCKS[rock_idx]);
            let hash = self.get_hash();
            if let Some((old_turn, old_y)) = self.memo.get(&hash).copied() {
                if !found_cycle {
                    found_cycle = true;
                    let cycle_len = turn - old_turn;
                    let cycle_count = (max_turn - turn) / cycle_len;
                    turn += cycle_count * cycle_len;
                    extra_y = cycle_count * (self.pit.max_y - old_y);
                }
            } else {
                self.memo.insert(hash, (turn, self.pit.max_y));
            }
            turn += 1;
        }
        self.pit.max_y + extra_y
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    if input.len() != 1 {
        return Err("input must contain exactly one line".into());
    }
    let wind = input[0];
    if wind.is_empty() {
        return Err("wind pattern must not be empty".into());
    }
    if let Some(bad) = wind.bytes().find(|&b| b != b'>' && b != b'<') {
        return Err(format!(
            "wind pattern may only contain `>` and `<`, found `{}`",
            bad as char
        )
        .into());
    }
    // ---------- Part 1
    let mut pit = Pit::new(wind);
    let ans1 = pit.simulate(MAX_TURNS_PART1);
    // ---------- Part 2
    let mut memo_pit = MemoPit::new(wind);
    let ans2 = memo_pit.simulate(MAX_TURNS_PART2);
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
    fn invalid_multiple_lines() {
        test_invalid_msg(&[">>", "<<"], solve, "input must contain exactly one line");
    }

    #[test]
    fn invalid_empty_wind() {
        test_invalid_msg(&[""], solve, "wind pattern must not be empty");
    }

    #[test]
    fn invalid_direction() {
        test_invalid_msg(
            &[">>x<<"],
            solve,
            "wind pattern may only contain `>` and `<`",
        );
    }
}
