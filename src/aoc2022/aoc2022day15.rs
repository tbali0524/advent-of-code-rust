//! [aoc](https://adventofcode.com/2022/day/15)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 15,
        title: "Beacon Exclusion Zone",
        solution: ("5142231", "10884459367718"),
        example_solutions: vec![("26", "56000011")],
        solve_method: SolveMethod::AITranslated,
    }
}

const TARGET_Y_EXAMPLE: i64 = 10;
const TARGET_Y_PART1: i64 = 2_000_000;
const MAX_COORD_EXAMPLE: i64 = 20;
const MAX_COORD_PART2: i64 = 4_000_000;

#[derive(Clone, Copy)]
struct Sensor {
    x: i64,
    y: i64,
    beacon_x: i64,
    beacon_y: i64,
    distance: i64,
}

impl Sensor {
    fn parse(line: &str) -> Result<Self, String> {
        let rest = line
            .strip_prefix("Sensor at x=")
            .ok_or_else(|| format!("invalid sensor line `{line}`"))?;
        let (x_s, rest) = rest
            .split_once(", y=")
            .ok_or_else(|| format!("invalid sensor line `{line}`"))?;
        let (y_s, rest) = rest
            .split_once(": closest beacon is at x=")
            .ok_or_else(|| format!("invalid sensor line `{line}`"))?;
        let (beacon_x_s, beacon_y_s) = rest
            .split_once(", y=")
            .ok_or_else(|| format!("invalid sensor line `{line}`"))?;
        let parse = |s: &str| {
            s.parse::<i64>()
                .map_err(|_| format!("invalid sensor line `{line}`"))
        };
        let x = parse(x_s)?;
        let y = parse(y_s)?;
        let beacon_x = parse(beacon_x_s)?;
        let beacon_y = parse(beacon_y_s)?;
        let distance = (x - beacon_x).abs() + (y - beacon_y).abs();
        Ok(Self {
            x,
            y,
            beacon_x,
            beacon_y,
            distance,
        })
    }
}

#[derive(Clone, Copy)]
struct Rect {
    a0: i64,
    b0: i64,
    a1: i64,
    b1: i64,
}

impl Rect {
    fn from_xy(x0: i64, y0: i64, x1: i64, y1: i64) -> Self {
        if x0 - y0 <= x1 - y1 {
            Self {
                a0: x0 - y0,
                b0: x0 + y0,
                a1: x1 - y1,
                b1: x1 + y1,
            }
        } else {
            Self {
                a0: x1 - y1,
                b0: x1 + y1,
                a1: x0 - y0,
                b1: x0 + y0,
            }
        }
    }

    fn from_sensor(sensor: &Sensor) -> Self {
        Self::from_xy(
            sensor.x - sensor.distance,
            sensor.y,
            sensor.x + sensor.distance,
            sensor.y,
        )
    }

    fn diff(&self, r: &Self) -> Vec<Self> {
        if self.b1 < r.b0 || r.b1 < self.b0 || self.a1 < r.a0 || r.a1 < self.a0 {
            return vec![*self];
        }
        let mut ans = Vec::new();
        if self.a0 < r.a0 {
            ans.push(Self {
                a0: self.a0,
                b0: self.b0,
                a1: r.a0 - 1,
                b1: self.b1,
            });
        }
        if r.a1 < self.a1 {
            ans.push(Self {
                a0: r.a1 + 1,
                b0: self.b0,
                a1: self.a1,
                b1: self.b1,
            });
        }
        if self.b0 < r.b0 {
            ans.push(Self {
                a0: r.a0.max(self.a0),
                b0: self.b0,
                a1: r.a1.min(self.a1),
                b1: r.b0 - 1,
            });
        }
        if r.b1 < self.b1 {
            ans.push(Self {
                a0: r.a0.max(self.a0),
                b0: r.b1 + 1,
                a1: r.a1.min(self.a1),
                b1: self.b1,
            });
        }
        ans
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let target_y = if input.len() == 14 {
        TARGET_Y_EXAMPLE
    } else {
        TARGET_Y_PART1
    };
    let max_coord = if input.len() == 14 {
        MAX_COORD_EXAMPLE
    } else {
        MAX_COORD_PART2
    };
    let mut sensors = Vec::with_capacity(input.len());
    for &line in input {
        sensors.push(Sensor::parse(line)?);
    }
    // ---------- Part 1
    let mut intervals: Vec<(i64, i64)> = Vec::new();
    for sensor in &sensors {
        let dy = (sensor.y - target_y).abs();
        if dy > sensor.distance {
            continue;
        }
        let half_width = sensor.distance - dy;
        let mut x0 = sensor.x - half_width;
        let mut x1 = sensor.x + half_width;
        if target_y == sensor.beacon_y {
            if sensor.beacon_x == x0 {
                x0 += 1;
            } else if sensor.beacon_x == x1 {
                x1 -= 1;
            }
        }
        if x0 <= x1 {
            intervals.push((x0, x1));
        }
    }
    intervals.sort_unstable();
    let mut ans1 = 0i64;
    if let Some((mut cur_a, mut cur_b)) = intervals.first().copied() {
        for &(a, b) in &intervals[1..] {
            if a <= cur_b + 1 {
                cur_b = cur_b.max(b);
            } else {
                ans1 += cur_b - cur_a + 1;
                cur_a = a;
                cur_b = b;
            }
        }
        ans1 += cur_b - cur_a + 1;
    }
    // ---------- Part 2
    let half = max_coord / 2;
    let big_rect = Rect::from_xy(-half, half, max_coord + half, half);
    let mut possibles = vec![big_rect];
    for sensor in &sensors {
        let invalid_rect = Rect::from_sensor(sensor);
        let mut new_possibles = Vec::new();
        for possible in &possibles {
            new_possibles.extend(possible.diff(&invalid_rect));
        }
        possibles = new_possibles;
    }
    let mut ans2 = 0i64;
    for r in &possibles {
        if r.b0 != r.b1 || r.a0 != r.a1 {
            continue;
        }
        let a = r.a0;
        let b = r.b0;
        if (a + b) % 2 != 0 || (a - b) % 2 != 0 {
            continue;
        }
        let x = (a + b) / 2;
        let y = b - x;
        if (0..=max_coord).contains(&x) && (0..=max_coord).contains(&y) {
            ans2 = x * MAX_COORD_PART2 + y;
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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_prefix() {
        test_invalid_msg(
            &["Sensor at 2, y=18: closest beacon is at x=-2, y=15"],
            solve,
            "invalid sensor line",
        );
    }

    #[test]
    fn invalid_missing_beacon() {
        test_invalid_msg(&["Sensor at x=2, y=18"], solve, "invalid sensor line");
    }

    #[test]
    fn invalid_coordinate() {
        test_invalid_msg(
            &["Sensor at x=2, y=abc: closest beacon is at x=-2, y=15"],
            solve,
            "invalid sensor line",
        );
    }
}
