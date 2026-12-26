//! [aoc](https://adventofcode.com/2018/day/23)

use std::collections::BinaryHeap;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 23,
        title: "Experimental Emergency Teleportation",
        solution: ("599", "94481130"),
        example_solutions: vec![("7", "0"), ("0", "36")],
        solve_method: SolveMethod::AITranslated,
    }
}

const OCTANTS: [[i64; 3]; 8] = [
    [0, 0, 0],
    [0, 0, 1],
    [0, 1, 0],
    [0, 1, 1],
    [1, 0, 0],
    [1, 0, 1],
    [1, 1, 0],
    [1, 1, 1],
];

struct Nanobot {
    p: [i64; 3],
    r: i64,
}

type QueueItem = (i128, usize, i64, i64, [i64; 3], [i64; 3]);

fn manhattan(a: [i64; 3], b: [i64; 3]) -> i64 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()
}

fn manhattan_to_origin(p: [i64; 3]) -> i64 {
    p[0].abs() + p[1].abs() + p[2].abs()
}

impl Nanobot {
    fn is_intersecting(&self, corner_low: [i64; 3], corner_high: [i64; 3]) -> bool {
        let mut d = 0i64;
        for i in 0..3 {
            let low = corner_low[i];
            let high = corner_high[i] - 1;
            d += (self.p[i] - low).abs() + (self.p[i] - high).abs();
            d -= high - low;
        }
        d / 2 <= self.r
    }
}

fn parse_nanobot(line: &str) -> Result<Nanobot, String> {
    let rest = line
        .strip_prefix("pos=<")
        .ok_or_else(|| format!("line must be in `pos=<x,y,z>, r=r` format, found `{line}`"))?;
    let (coords_str, radius_str) = rest
        .split_once(">, r=")
        .ok_or_else(|| format!("line must be in `pos=<x,y,z>, r=r` format, found `{line}`"))?;
    let coords: Vec<&str> = coords_str.split(',').collect();
    if coords.len() != 3 {
        return Err(format!(
            "line must be in `pos=<x,y,z>, r=r` format, found `{line}`"
        ));
    }
    let parse_coord = |s: &str| -> Result<i64, String> {
        s.parse::<i64>()
            .map_err(|_| format!("position coordinates must be integers, found `{line}`"))
    };
    let p = [
        parse_coord(coords[0])?,
        parse_coord(coords[1])?,
        parse_coord(coords[2])?,
    ];
    let r = radius_str
        .parse::<i64>()
        .map_err(|_| format!("radius must be a non-negative integer, found `{line}`"))?;
    if r < 0 {
        return Err(format!(
            "radius must be a non-negative integer, found `{line}`"
        ));
    }
    Ok(Nanobot { p, r })
}

fn priority_value(count: usize, size: i64, dist: i64) -> i128 {
    ((count as i128) << 52) + ((size as i128) << 26) + ((1i128 << 26) - i128::from(dist))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let nanobots = input
        .iter()
        .map(|&line| parse_nanobot(line))
        .collect::<Result<Vec<_>, _>>()?;
    // ---------- Part 1
    let mut best_bot = &nanobots[0];
    for bot in &nanobots[1..] {
        if bot.r > best_bot.r {
            best_bot = bot;
        }
    }
    let ans1 = nanobots
        .iter()
        .filter(|bot| manhattan(bot.p, best_bot.p) <= best_bot.r)
        .count();
    // ---------- Part 2
    let mut max_range_coord = 0i64;
    for bot in &nanobots {
        let max_abs = bot.p.iter().map(|v| v.abs()).max().unwrap_or(0);
        max_range_coord = max_range_coord.max(max_abs + bot.r);
    }
    let mut box_size = 1i64;
    while box_size <= max_range_coord {
        box_size = box_size.checked_mul(2).ok_or("coordinates are too large")?;
    }
    let size = box_size.checked_mul(2).ok_or("coordinates are too large")?;
    let corner_low = [-box_size; 3];
    let corner_high = [box_size; 3];
    let count = nanobots.len();
    let dist = manhattan_to_origin(corner_low);
    let initial_priority = priority_value(count, size, dist);
    let mut heap: BinaryHeap<QueueItem> = BinaryHeap::new();
    heap.push((initial_priority, count, size, dist, corner_low, corner_high));
    let ans2 = loop {
        let Some((_, _, size, dist, corner_low, _corner_high)) = heap.pop() else {
            return Err("no solution found".into());
        };
        if size == 1 {
            break dist;
        }
        let new_size = size >> 1;
        for octant in OCTANTS {
            let mut new_corner_low = corner_low;
            for i in 0..3 {
                new_corner_low[i] += octant[i] * new_size;
            }
            let mut new_corner_high = new_corner_low;
            for high in &mut new_corner_high {
                *high += new_size;
            }
            let new_dist = manhattan_to_origin(new_corner_low);
            let new_count = nanobots
                .iter()
                .filter(|bot| bot.is_intersecting(new_corner_low, new_corner_high))
                .count();
            let new_priority = priority_value(new_count, new_size, new_dist);
            heap.push((
                new_priority,
                new_count,
                new_size,
                new_dist,
                new_corner_low,
                new_corner_high,
            ));
        }
    };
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_format() {
        test_invalid_msg(
            &["pos=<1,2,3> r=4"],
            solve,
            "line must be in `pos=<x,y,z>, r=r` format",
        );
    }

    #[test]
    fn invalid_coordinate() {
        test_invalid_msg(
            &["pos=<1,x,3>, r=4"],
            solve,
            "position coordinates must be integers",
        );
    }

    #[test]
    fn invalid_radius() {
        test_invalid_msg(
            &["pos=<1,2,3>, r=-4"],
            solve,
            "radius must be a non-negative integer",
        );
    }
}
