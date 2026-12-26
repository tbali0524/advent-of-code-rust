//! [aoc](https://adventofcode.com/2018/day/17)

use std::collections::HashSet;

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 17,
        title: "Reservoir Research",
        solution: ("33052", "27068"),
        example_solutions: vec![("57", "29")],
        solve_method: SolveMethod::AITranslated,
    }
}

const START_X: i32 = 500;

fn parse_coordinate(token: &str, line: &str) -> Result<i32, PuzzleError> {
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_digit()) {
        Err(format!(
            "coordinates must be non-negative integers in line `{line}`, found `{token}`"
        ))?;
    }
    token
        .parse::<i32>()
        .map_err(|_| format!("coordinate out of range in line `{line}`").into())
}

struct Reservoir {
    min_x: i32,
    max_x: i32,
    min_y: i32,
    max_y: i32,
    walls: HashSet<(i32, i32)>,
    flows: HashSet<(i32, i32)>,
    waters: HashSet<(i32, i32)>,
}

impl Reservoir {
    fn new() -> Self {
        Self {
            min_x: i32::MAX,
            max_x: i32::MIN,
            min_y: i32::MAX,
            max_y: i32::MIN,
            walls: HashSet::new(),
            flows: HashSet::new(),
            waters: HashSet::new(),
        }
    }

    fn parse(input: PuzzleInput) -> Result<Self, PuzzleError> {
        if input.is_empty() {
            Err("input must not be empty")?;
        }
        let mut reservoir = Self::new();
        for (idx, &line) in input.iter().enumerate() {
            let line_no = idx + 1;
            if let Some(rest) = line.strip_prefix("x=") {
                let (x_str, y_part) = rest
                    .split_once(", y=")
                    .ok_or_else(|| format!("invalid wall line at line {line_no}: `{line}`"))?;
                let (from_y_str, to_y_str) = y_part
                    .split_once("..")
                    .ok_or_else(|| format!("invalid wall line at line {line_no}: `{line}`"))?;
                let x = parse_coordinate(x_str, line)?;
                let from_y = parse_coordinate(from_y_str, line)?;
                let to_y = parse_coordinate(to_y_str, line)?;
                if from_y > to_y {
                    Err(format!("invalid range at line {line_no}: `{line}`"))?;
                }
                for y in from_y..=to_y {
                    reservoir.walls.insert((x, y));
                }
                reservoir.min_x = reservoir.min_x.min(x);
                reservoir.max_x = reservoir.max_x.max(x);
                reservoir.min_y = reservoir.min_y.min(from_y);
                reservoir.max_y = reservoir.max_y.max(to_y);
            } else if let Some(rest) = line.strip_prefix("y=") {
                let (y_str, x_part) = rest
                    .split_once(", x=")
                    .ok_or_else(|| format!("invalid wall line at line {line_no}: `{line}`"))?;
                let (from_x_str, to_x_str) = x_part
                    .split_once("..")
                    .ok_or_else(|| format!("invalid wall line at line {line_no}: `{line}`"))?;
                let y = parse_coordinate(y_str, line)?;
                let from_x = parse_coordinate(from_x_str, line)?;
                let to_x = parse_coordinate(to_x_str, line)?;
                if from_x > to_x {
                    Err(format!("invalid range at line {line_no}: `{line}`"))?;
                }
                for x in from_x..=to_x {
                    reservoir.walls.insert((x, y));
                }
                reservoir.min_x = reservoir.min_x.min(from_x);
                reservoir.max_x = reservoir.max_x.max(to_x);
                reservoir.min_y = reservoir.min_y.min(y);
                reservoir.max_y = reservoir.max_y.max(y);
            } else {
                Err(format!("invalid wall line at line {line_no}: `{line}`"))?;
            }
        }
        Ok(reservoir)
    }

    fn is_wall(&self, x: i32, y: i32) -> bool {
        self.walls.contains(&(x, y))
    }

    fn is_flow(&self, x: i32, y: i32) -> bool {
        self.flows.contains(&(x, y))
    }

    fn is_water(&self, x: i32, y: i32) -> bool {
        self.waters.contains(&(x, y))
    }

    fn flow(&mut self, x: i32, y: i32) -> bool {
        if y < self.min_y || y > self.max_y {
            return false;
        }
        self.flows.insert((x, y));
        let mut filled_below =
            if !self.is_wall(x, y + 1) && !self.is_flow(x, y + 1) && !self.is_water(x, y + 1) {
                self.flow(x, y + 1)
            } else {
                self.is_wall(x, y + 1) || self.is_water(x, y + 1)
            };
        if !filled_below {
            return false;
        }
        let mut can_fill = true;
        for dx in [-1, 1] {
            let mut x1 = x + dx;
            while x1 >= self.min_x - 1 && x1 <= self.max_x + 1 && !self.is_wall(x1, y) {
                self.flows.insert((x1, y));
                filled_below = if !self.is_wall(x1, y + 1)
                    && !self.is_flow(x1, y + 1)
                    && !self.is_water(x1, y + 1)
                {
                    self.flow(x1, y + 1)
                } else {
                    self.is_wall(x1, y + 1) || self.is_water(x1, y + 1)
                };
                if !filled_below {
                    break;
                }
                x1 += dx;
            }
            if !filled_below {
                can_fill = false;
            }
        }
        if !can_fill {
            return false;
        }
        self.waters.insert((x, y));
        for dx in [-1, 1] {
            let mut x1 = x + dx;
            while x1 >= self.min_x - 1 && x1 <= self.max_x + 1 && !self.is_wall(x1, y) {
                self.waters.insert((x1, y));
                x1 += dx;
            }
        }
        true
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut reservoir = Reservoir::parse(input)?;
    // ---------- Part 1 + 2
    let start_y = reservoir.min_y;
    reservoir.flow(START_X, start_y);
    let ans1 = reservoir.flows.len();
    let ans2 = reservoir.waters.len();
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_wall_line() {
        test_invalid_msg(&["x=1, y=2"], solve, "invalid wall line");
    }

    #[test]
    fn invalid_range() {
        test_invalid_msg(&["x=1, y=5..2"], solve, "invalid range");
    }

    #[test]
    fn invalid_coordinate() {
        test_invalid_msg(&["x=a, y=1..2"], solve, "non-negative integers");
    }
}
