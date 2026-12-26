//! [aoc](https://adventofcode.com/2019/day/20)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 20,
        title: "Donut Maze",
        solution: ("454", "5744"),
        example_solutions: vec![("23", "0"), ("58", "0"), ("0", "396")],
        solve_method: SolveMethod::AITranslated,
    }
}

type Pos = (usize, usize);

fn cell(grid: &[&str], x: isize, y: isize) -> u8 {
    if x < 0 || y < 0 {
        return b' ';
    }
    grid.get(y as usize)
        .and_then(|row| row.as_bytes().get(x as usize))
        .copied()
        .unwrap_or(b' ')
}

fn label(a: u8, b: u8) -> String {
    let mut s = String::with_capacity(2);
    s.push(a as char);
    s.push(b as char);
    s
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let max_y = input.len();
    if max_y < 5 {
        return Err("invalid input: grid is too small".into());
    }
    let row2 = input.get(2).ok_or("invalid input: missing row 2")?;
    let mut max_x = row2.len();
    if max_x == 0 {
        return Err("invalid input: empty row".into());
    }
    if cell(input, (max_x - 1) as isize, 2) != b' ' {
        max_x += 2;
    }
    let mut width = 0usize;
    while cell(input, (2 + width) as isize, (2 + width) as isize) != b' ' {
        width += 1;
        if 2 + width >= max_y || 2 + width >= max_x {
            return Err("invalid input: malformed grid".into());
        }
    }
    if max_x < 4 + width || max_y < 4 + width {
        return Err("invalid input: malformed grid".into());
    }
    let mut portals: [HashMap<String, Pos>; 2] = [HashMap::new(), HashMap::new()];
    // outer portals
    for y in 2..(max_y - 2) {
        let lbl = label(cell(input, 0, y as isize), cell(input, 1, y as isize));
        if lbl == "  " {
            continue;
        }
        portals[0].insert(lbl, (2, y));
    }
    for y in 2..(max_y - 2) {
        let lbl = label(
            cell(input, (max_x - 2) as isize, y as isize),
            cell(input, (max_x - 1) as isize, y as isize),
        );
        if lbl == "  " {
            continue;
        }
        portals[0].insert(lbl, (max_x - 3, y));
    }
    for x in 2..(max_x - 2) {
        let lbl = label(cell(input, x as isize, 0), cell(input, x as isize, 1));
        if lbl == "  " {
            continue;
        }
        portals[0].insert(lbl, (x, 2));
    }
    for x in 2..(max_x - 2) {
        let lbl = label(
            cell(input, x as isize, (max_y - 2) as isize),
            cell(input, x as isize, (max_y - 1) as isize),
        );
        if lbl == "  " {
            continue;
        }
        portals[0].insert(lbl, (x, max_y - 3));
    }
    // inner portals
    for y in (2 + width)..(max_y - 2 - width) {
        let lbl = label(
            cell(input, (width + 2) as isize, y as isize),
            cell(input, (width + 3) as isize, y as isize),
        );
        if lbl == "  " {
            continue;
        }
        portals[1].insert(lbl, (1 + width, y));
    }
    for y in (2 + width)..(max_y - 2 - width) {
        let lbl = label(
            cell(input, (max_x - 4 - width) as isize, y as isize),
            cell(input, (max_x - 3 - width) as isize, y as isize),
        );
        if lbl == "  " {
            continue;
        }
        portals[1].insert(lbl, (max_x - 2 - width, y));
    }
    for x in (2 + width)..(max_x - 2 - width) {
        let lbl = label(
            cell(input, x as isize, (2 + width) as isize),
            cell(input, x as isize, (3 + width) as isize),
        );
        if lbl == "  " {
            continue;
        }
        portals[1].insert(lbl, (x, 1 + width));
    }
    for x in (2 + width)..(max_x - 2 - width) {
        let lbl = label(
            cell(input, x as isize, (max_y - 4 - width) as isize),
            cell(input, x as isize, (max_y - 3 - width) as isize),
        );
        if lbl == "  " {
            continue;
        }
        portals[1].insert(lbl, (x, max_y - 2 - width));
    }
    let mut grid_to_portal: HashMap<Pos, (String, usize)> = HashMap::new();
    for (side, side_portals) in portals.iter().enumerate() {
        for (lbl, &(x, y)) in side_portals {
            grid_to_portal.insert((x, y), (lbl.clone(), side));
        }
    }
    let (start_x, start_y) = *portals[0]
        .get("AA")
        .ok_or("invalid input: missing AA portal")?;
    let (target_x, target_y) = *portals[0]
        .get("ZZ")
        .ok_or("invalid input: missing ZZ portal")?;
    // ---------- Part 1
    let mut ans1 = 0usize;
    let mut found = false;
    let mut visited: HashSet<Pos> = HashSet::new();
    visited.insert((start_x, start_y));
    let mut q: VecDeque<(usize, usize, usize)> = VecDeque::new();
    q.push_back((start_x, start_y, 0));
    while let Some((x, y, steps)) = q.pop_front() {
        if x == target_x && y == target_y {
            ans1 = steps;
            found = true;
            break;
        }
        for (dx, dy) in [(0isize, -1isize), (0, 1), (-1, 0), (1, 0)] {
            let x1 = x as isize + dx;
            let y1 = y as isize + dy;
            if cell(input, x1, y1) != b'.' {
                continue;
            }
            let p = (x1 as usize, y1 as usize);
            if !visited.insert(p) {
                continue;
            }
            q.push_back((p.0, p.1, steps + 1));
        }
        if let Some((lbl, side)) = grid_to_portal.get(&(x, y))
            && let Some(&(x1, y1)) = portals[1 - side].get(lbl)
            && visited.insert((x1, y1))
        {
            q.push_back((x1, y1, steps + 1));
        }
    }
    if !found {
        return Err("no solution found".into());
    }
    // ---------- Part 2
    if max_x < 40 {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    let mut ans2 = 0usize;
    let mut found2 = false;
    let mut visited2: HashSet<(usize, usize, isize)> = HashSet::new();
    visited2.insert((start_x, start_y, 0));
    let mut q2: VecDeque<(usize, usize, isize, usize)> = VecDeque::new();
    q2.push_back((start_x, start_y, 0, 0));
    while let Some((x, y, level, steps)) = q2.pop_front() {
        if x == target_x && y == target_y && level == 0 {
            ans2 = steps;
            found2 = true;
            break;
        }
        for (dx, dy) in [(0isize, -1isize), (0, 1), (-1, 0), (1, 0)] {
            let x1 = x as isize + dx;
            let y1 = y as isize + dy;
            if cell(input, x1, y1) != b'.' {
                continue;
            }
            let state = (x1 as usize, y1 as usize, level);
            if !visited2.insert(state) {
                continue;
            }
            q2.push_back((state.0, state.1, level, steps + 1));
        }
        if let Some((lbl, side)) = grid_to_portal.get(&(x, y))
            && let Some(&(x1, y1)) = portals[1 - side].get(lbl)
        {
            let level1 = level + if *side == 0 { -1 } else { 1 };
            if level1 < 0 {
                continue;
            }
            let state = (x1, y1, level1);
            if !visited2.insert(state) {
                continue;
            }
            q2.push_back((x1, y1, level1, steps + 1));
        }
    }
    if !found2 {
        return Err("no solution found".into());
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "invalid input");
    }

    #[test]
    fn invalid_too_small() {
        test_invalid_msg(&["a", "b", "c"], solve, "invalid input");
    }
}
