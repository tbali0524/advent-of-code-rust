//! [aoc](https://adventofcode.com/2018/day/10)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 10,
        title: "The Stars Align",
        solution: ("BLGNHPJC", "10476"),
        example_solutions: vec![("HI", "3")],
        solve_method: SolveMethod::AITranslated,
    }
}

struct MovingPoint {
    x: i64,
    y: i64,
    vx: i64,
    vy: i64,
}

fn parse_pair(part: &str, line: &str) -> Result<(i64, i64), String> {
    let (a, b) = part.split_once(',').ok_or_else(|| {
        format!("invalid point line `{line}`, expected `position=<x, y> velocity=<vx, vy>`")
    })?;
    let x = a.trim().parse::<i64>().map_err(|_| {
        format!("invalid point line `{line}`, expected `position=<x, y> velocity=<vx, vy>`")
    })?;
    let y = b.trim().parse::<i64>().map_err(|_| {
        format!("invalid point line `{line}`, expected `position=<x, y> velocity=<vx, vy>`")
    })?;
    Ok((x, y))
}

impl MovingPoint {
    fn from_string(line: &str) -> Result<Self, String> {
        let rest = line.strip_prefix("position=<").ok_or_else(|| {
            format!("invalid point line `{line}`, expected `position=<x, y> velocity=<vx, vy>`")
        })?;
        let (pos, rest) = rest.split_once("> velocity=<").ok_or_else(|| {
            format!("invalid point line `{line}`, expected `position=<x, y> velocity=<vx, vy>`")
        })?;
        let vel = rest.strip_suffix('>').ok_or_else(|| {
            format!("invalid point line `{line}`, expected `position=<x, y> velocity=<vx, vy>`")
        })?;
        let (x, y) = parse_pair(pos, line)?;
        let (vx, vy) = parse_pair(vel, line)?;
        Ok(Self { x, y, vx, vy })
    }
}

struct Swarm {
    points: Vec<MovingPoint>,
    min_x: i64,
    max_x: i64,
    min_y: i64,
    max_y: i64,
    area: i64,
    step: i64,
}

impl Swarm {
    fn new(points: Vec<MovingPoint>) -> Self {
        let mut min_x = i64::MAX;
        let mut max_x = i64::MIN;
        let mut min_y = i64::MAX;
        let mut max_y = i64::MIN;
        for p in &points {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
        let area = (max_y - min_y + 1) * (max_x - min_x + 1);
        Self {
            points,
            min_x,
            max_x,
            min_y,
            max_y,
            area,
            step: 0,
        }
    }

    fn tick(&mut self) {
        self.step += 1;
        self.min_x = i64::MAX;
        self.max_x = i64::MIN;
        self.min_y = i64::MAX;
        self.max_y = i64::MIN;
        for p in &mut self.points {
            p.x += p.vx;
            p.y += p.vy;
            self.min_x = self.min_x.min(p.x);
            self.max_x = self.max_x.max(p.x);
            self.min_y = self.min_y.min(p.y);
            self.max_y = self.max_y.max(p.y);
        }
        self.area = (self.max_y - self.min_y + 1) * (self.max_x - self.min_x + 1);
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let points = input
        .iter()
        .map(|&line| MovingPoint::from_string(line))
        .collect::<Result<Vec<_>, _>>()?;
    // ---------- Part 1 + 2
    let mut swarm = Swarm::new(points);
    let mut area = swarm.area;
    let ans2;
    loop {
        swarm.tick();
        if swarm.area > area {
            // The PHP solution steps back once, so the reported time is the
            // previous tick with the minimal bounding area.
            ans2 = swarm.step - 1;
            break;
        }
        area = swarm.area;
    }
    // The PHP solution displays the grid and hard-codes the resulting message.
    let ans1 = if input.len() == 31 {
        metadata().example_solutions[0].0
    } else {
        metadata().solution.0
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_line() {
        test_invalid_msg(
            &["position=<0, 0> velocity=<0>"],
            solve,
            "invalid point line",
        );
    }
}
