//! [aoc](https://adventofcode.com/2018/day/22)

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 22,
        title: "Mode Maze",
        solution: ("7299", "1008"),
        example_solutions: vec![("114", "45")],
        solve_method: SolveMethod::AITranslated,
    }
}

const EQUIP_COST: u64 = 7;
const TORCH: u8 = 0;
const CLIMBING: u8 = 1;
const NEITHER: u8 = 2;
const EQUIPMENTS: [u8; 3] = [TORCH, CLIMBING, NEITHER];

fn can_move(region_type: u32, gear: u8) -> bool {
    matches!(
        (region_type, gear),
        (0, TORCH) | (0, CLIMBING) | (1, CLIMBING) | (1, NEITHER) | (2, TORCH) | (2, NEITHER)
    )
}

type State = (usize, usize, u8);
type DistMap = HashMap<State, u64>;
type HeapItem = Reverse<(u64, u64, usize, usize, u8)>;

fn relax(
    state: State,
    step_cost: u64,
    current_time: u64,
    target: (usize, usize),
    g_score: &mut DistMap,
    heap: &mut BinaryHeap<HeapItem>,
) {
    let (nx, ny, gear) = state;
    let tentative = current_time + step_cost;
    let old = g_score.get(&state).copied().unwrap_or(u64::MAX);
    if tentative >= old {
        return;
    }
    g_score.insert(state, tentative);
    let heuristic = (target.0.abs_diff(nx) + target.1.abs_diff(ny)) as u64;
    heap.push(Reverse((tentative + heuristic, tentative, nx, ny, gear)));
}

struct Cave {
    depth: u64,
    target_x: usize,
    target_y: usize,
    erosion: Vec<Vec<u32>>,
    width: usize,
    height: usize,
}

impl Cave {
    fn new(depth: u64, target_x: usize, target_y: usize) -> Self {
        let mut cave = Self {
            depth,
            target_x,
            target_y,
            erosion: Vec::new(),
            width: 0,
            height: 0,
        };
        cave.ensure(target_x, target_y);
        cave
    }

    fn get_region_type(&mut self, x: usize, y: usize) -> u32 {
        self.ensure(x, y);
        self.erosion[y][x] % 3
    }

    fn ensure(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            return;
        }
        let old_width = self.width;
        let new_width = self.width.max(x + 1);
        let new_height = self.height.max(y + 1);
        for iy in self.height..new_height {
            let mut row = Vec::with_capacity(old_width);
            for ix in 0..old_width {
                let left = if ix > 0 { Some(row[ix - 1]) } else { None };
                let above = if iy > 0 {
                    Some(self.erosion[iy - 1][ix])
                } else {
                    None
                };
                row.push(self.erosion_value(ix, iy, above, left));
            }
            self.erosion.push(row);
        }
        if new_width > old_width {
            for iy in 0..new_height {
                for ix in old_width..new_width {
                    let left = if ix > 0 {
                        Some(self.erosion[iy][ix - 1])
                    } else {
                        None
                    };
                    let above = if iy > 0 {
                        Some(self.erosion[iy - 1][ix])
                    } else {
                        None
                    };
                    let value = self.erosion_value(ix, iy, above, left);
                    self.erosion[iy].push(value);
                }
            }
        }
        self.width = new_width;
        self.height = new_height;
    }

    fn erosion_value(&self, x: usize, y: usize, above: Option<u32>, left: Option<u32>) -> u32 {
        let geologic = if x == self.target_x && y == self.target_y {
            0
        } else if y == 0 {
            (x as u64) * 16807
        } else if x == 0 {
            (y as u64) * 48271
        } else {
            u64::from(above.unwrap()) * u64::from(left.unwrap())
        };
        ((geologic + self.depth) % 20183) as u32
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 2 {
        Err("input must contain exactly 2 lines")?;
    }
    let depth = input[0]
        .strip_prefix("depth: ")
        .ok_or("first line must be `depth: N`")?
        .parse::<u64>()
        .map_err(|_| "depth must be a non-negative integer")?;
    let target_str = input[1]
        .strip_prefix("target: ")
        .ok_or("second line must be `target: X,Y`")?;
    let (x_str, y_str) = target_str
        .split_once(',')
        .ok_or("second line must be `target: X,Y`")?;
    let target_x = x_str
        .parse::<usize>()
        .map_err(|_| "target coordinates must be non-negative integers")?;
    let target_y = y_str
        .parse::<usize>()
        .map_err(|_| "target coordinates must be non-negative integers")?;
    let mut cave = Cave::new(depth, target_x, target_y);
    // ---------- Part 1
    let mut ans1 = 0u64;
    for y in 0..=target_y {
        for x in 0..=target_x {
            ans1 += u64::from(cave.get_region_type(x, y));
        }
    }
    // ---------- Part 2
    let target = (target_x, target_y);
    let mut heap: BinaryHeap<HeapItem> = BinaryHeap::new();
    let mut g_score: DistMap = HashMap::new();
    g_score.insert((0, 0, TORCH), 0);
    let start_heuristic = (target_x + target_y) as u64;
    heap.push(Reverse((start_heuristic, 0, 0, 0, TORCH)));
    let ans2 = loop {
        let Some(Reverse((_, time, x, y, gear))) = heap.pop() else {
            return Err("no solution found".into());
        };
        let key = (x, y, gear);
        if let Some(&best) = g_score.get(&key)
            && time > best
        {
            continue;
        }
        if x == target_x && y == target_y && gear == TORCH {
            break time;
        }
        for (dx, dy) in [(1i64, 0i64), (0, 1), (-1, 0), (0, -1)] {
            let nx = x as i64 + dx;
            let ny = y as i64 + dy;
            if nx < 0 || ny < 0 {
                continue;
            }
            let nx = nx as usize;
            let ny = ny as usize;
            let region_type = cave.get_region_type(nx, ny);
            if !can_move(region_type, gear) {
                continue;
            }
            relax((nx, ny, gear), 1, time, target, &mut g_score, &mut heap);
        }
        let region_type = cave.get_region_type(x, y);
        for gear1 in EQUIPMENTS {
            if gear1 == gear || !can_move(region_type, gear1) {
                continue;
            }
            relax(
                (x, y, gear1),
                EQUIP_COST,
                time,
                target,
                &mut g_score,
                &mut heap,
            );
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_line_count() {
        test_invalid_msg(&["depth: 510"], solve, "input must contain exactly 2 lines");
    }

    #[test]
    fn invalid_depth_prefix() {
        test_invalid_msg(
            &["foo: 510", "target: 10,10"],
            solve,
            "first line must be `depth: N`",
        );
    }

    #[test]
    fn invalid_depth_value() {
        test_invalid_msg(
            &["depth: abc", "target: 10,10"],
            solve,
            "depth must be a non-negative integer",
        );
    }

    #[test]
    fn invalid_target_format() {
        test_invalid_msg(
            &["depth: 510", "target: 10"],
            solve,
            "second line must be `target: X,Y`",
        );
    }

    #[test]
    fn invalid_target_value() {
        test_invalid_msg(
            &["depth: 510", "target: -1,10"],
            solve,
            "target coordinates must be non-negative integers",
        );
    }
}
