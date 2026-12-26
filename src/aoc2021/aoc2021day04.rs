//! [aoc](https://adventofcode.com/2021/day/4)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 4,
        title: "Giant Squid",
        solution: ("6592", "31755"),
        example_solutions: vec![("4512", "1924")],
        solve_method: SolveMethod::AITranslated,
    }
}

const BOARD_SIZE: usize = 5;
const MAX_NUMBER: usize = 100;
const WIN_MASKS: [u32; 10] = [
    0b00000_00000_00000_00000_11111,
    0b00000_00000_00000_11111_00000,
    0b00000_00000_11111_00000_00000,
    0b00000_11111_00000_00000_00000,
    0b11111_00000_00000_00000_00000,
    0b00001_00001_00001_00001_00001,
    0b00010_00010_00010_00010_00010,
    0b00100_00100_00100_00100_00100,
    0b01000_01000_01000_01000_01000,
    0b10000_10000_10000_10000_10000,
];

struct Bingo {
    board: [i32; MAX_NUMBER],
    marked_mask: u32,
    is_won: bool,
}

impl Bingo {
    fn from_lines(lines: &[&str]) -> Result<Self, String> {
        if lines.len() != BOARD_SIZE {
            return Err("each board must have exactly 5 lines".to_string());
        }
        let mut board = [-1i32; MAX_NUMBER];
        for (y, &line) in lines.iter().enumerate() {
            if line.len() != 14 {
                return Err(format!(
                    "board lines must be 14 characters long, found `{line}`"
                ));
            }
            if !line.is_ascii() {
                return Err("board lines must contain only ASCII characters".to_string());
            }
            let bytes = line.as_bytes();
            for x in 0..BOARD_SIZE {
                if x > 0 && bytes[3 * x - 1] != b' ' {
                    return Err(format!("invalid board layout in line `{line}`"));
                }
                let cell = &line[3 * x..3 * x + 2];
                let number = cell
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| format!("board numbers must be integers, found `{cell}`"))?;
                if number >= MAX_NUMBER {
                    return Err(format!(
                        "board number must be between 0 and 99, found `{number}`"
                    ));
                }
                if board[number] != -1 {
                    return Err(format!("duplicate number on a board: `{number}`"));
                }
                board[number] = (y * BOARD_SIZE + x) as i32;
            }
        }
        Ok(Self {
            board,
            marked_mask: 0,
            is_won: false,
        })
    }

    fn mark(&mut self, number: usize) {
        if self.is_won {
            return;
        }
        let pos = self.board[number];
        if pos < 0 {
            return;
        }
        self.marked_mask |= 1 << pos;
        for mask in WIN_MASKS {
            if (self.marked_mask & mask) == mask {
                self.is_won = true;
                return;
            }
        }
    }

    fn sum_unmarked(&self) -> i64 {
        if !self.is_won {
            return 0;
        }
        let mut ans = 0i64;
        for number in 0..MAX_NUMBER {
            let pos = self.board[number];
            if pos < 0 {
                continue;
            }
            if ((self.marked_mask >> pos) & 1) == 0 {
                ans += number as i64;
            }
        }
        ans
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    if input.len() < 2 || !(input.len() - 1).is_multiple_of(BOARD_SIZE + 1) {
        return Err("invalid number of lines for bingo input".into());
    }
    let draw = input[0]
        .split(',')
        .map(|s| {
            let number = s
                .trim()
                .parse::<usize>()
                .map_err(|_| format!("draw numbers must be integers, found `{s}`"))?;
            if number >= MAX_NUMBER {
                return Err(format!(
                    "draw number must be between 0 and 99, found `{number}`"
                ));
            }
            Ok(number)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let board_count = (input.len() - 1) / (BOARD_SIZE + 1);
    let mut boards = Vec::with_capacity(board_count);
    for id in 0..board_count {
        if !input[1 + id * (BOARD_SIZE + 1)].is_empty() {
            return Err("board separator lines must be empty".into());
        }
        let start = 2 + id * (BOARD_SIZE + 1);
        let lines = &input[start..start + BOARD_SIZE];
        boards.push(Bingo::from_lines(lines)?);
    }
    // ---------- Part 1 + 2
    let mut ans1 = 0i64;
    let mut ans2 = 0i64;
    let mut count_won = 0usize;
    'outer: for &number in &draw {
        for board in &mut boards {
            if board.is_won {
                continue;
            }
            board.mark(number);
            if !board.is_won {
                continue;
            }
            count_won += 1;
            if count_won == 1 {
                ans1 = number as i64 * board.sum_unmarked();
            }
            if count_won == board_count {
                ans2 = number as i64 * board.sum_unmarked();
                break 'outer;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_line_count() {
        test_invalid_msg(&["1,2", ""], solve, "invalid number of lines");
    }

    #[test]
    fn invalid_draw_number() {
        test_invalid_msg(
            &["1,x", "", "a", "a", "a", "a", "a"],
            solve,
            "draw numbers must be integers",
        );
    }
}
