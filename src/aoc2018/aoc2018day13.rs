//! [aoc](https://adventofcode.com/2018/day/13)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 13,
        title: "Mine Cart Madness",
        solution: ("111,13", "16,73"),
        example_solutions: vec![("7,3", "0"), ("0", "6,4")],
        solve_method: SolveMethod::AITranslated,
    }
}

const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;
const DELTA_XY: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const CART_TURNS: [isize; 3] = [-1, 0, 1]; // left, straight, right

#[derive(Clone, Copy)]
struct Cart {
    x: isize,
    y: isize,
    facing: usize,
    turn_state: usize,
    crashed: bool,
}

fn tile_at(map: &[Vec<u8>], x: isize, y: isize) -> u8 {
    if x < 0 || y < 0 {
        return b' ';
    }
    map.get(y as usize)
        .and_then(|row| row.get(x as usize))
        .copied()
        .unwrap_or(b' ')
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut map: Vec<Vec<u8>> = Vec::with_capacity(input.len());
    let mut carts: Vec<Cart> = Vec::new();
    let mut occupied: HashMap<(isize, isize), usize> = HashMap::new();
    for (y, &line) in input.iter().enumerate() {
        if line.is_empty() {
            Err("input lines must not be empty")?;
        }
        let mut row = line.as_bytes().to_vec();
        for (x, ch) in row.iter_mut().enumerate() {
            let facing = match *ch {
                b'^' => Some(NORTH),
                b'>' => Some(EAST),
                b'v' => Some(SOUTH),
                b'<' => Some(WEST),
                _ => None,
            };
            if let Some(facing) = facing {
                let id = carts.len();
                let x = x as isize;
                let y = y as isize;
                carts.push(Cart {
                    x,
                    y,
                    facing,
                    turn_state: 0,
                    crashed: false,
                });
                *ch = if facing == NORTH || facing == SOUTH {
                    b'|'
                } else {
                    b'-'
                };
                occupied.insert((x, y), id);
            } else if !matches!(*ch, b' ' | b'|' | b'-' | b'/' | b'\\' | b'+') {
                return Err(format!(
                    "input lines must contain only valid track characters, found `{}`",
                    *ch as char
                )
                .into());
            }
        }
        map.push(row);
    }
    if carts.len() < 2 {
        Err("input must contain at least two carts")?;
    }
    // ---------- Part 1 + 2
    let mut ans1 = String::new();
    let mut remaining = carts.len();
    let ans2 = loop {
        let mut order: Vec<usize> = (0..carts.len()).collect();
        order.sort_by_key(|&id| (carts[id].y, carts[id].x));
        for id in order {
            if carts[id].crashed {
                continue;
            }
            let (mut x, mut y) = (carts[id].x, carts[id].y);
            let tile = tile_at(&map, x, y);
            if tile == b'+' {
                let turn = CART_TURNS[carts[id].turn_state];
                carts[id].facing = ((carts[id].facing as isize + turn + 4) % 4) as usize;
                carts[id].turn_state = (carts[id].turn_state + 1) % 3;
            } else if tile == b'/' {
                carts[id].facing = match carts[id].facing {
                    NORTH => EAST,
                    EAST => NORTH,
                    SOUTH => WEST,
                    WEST => SOUTH,
                    _ => unreachable!(),
                };
            } else if tile == b'\\' {
                carts[id].facing = match carts[id].facing {
                    NORTH => WEST,
                    WEST => NORTH,
                    SOUTH => EAST,
                    EAST => SOUTH,
                    _ => unreachable!(),
                };
            }
            let (dx, dy) = DELTA_XY[carts[id].facing];
            occupied.remove(&(x, y));
            x += dx;
            y += dy;
            let next = (x, y);
            if let Some(&other) = occupied.get(&next) {
                if remaining == carts.len() {
                    ans1 = format!("{x},{y}");
                }
                carts[id].crashed = true;
                carts[other].crashed = true;
                occupied.remove(&next);
                remaining -= 2;
            } else {
                occupied.insert(next, id);
            }
            carts[id].x = x;
            carts[id].y = y;
        }
        if remaining == 0 {
            break "0".to_string();
        }
        if remaining == 1 {
            let survivor = carts.iter().find(|cart| !cart.crashed).unwrap();
            break format!("{},{}", survivor.x, survivor.y);
        }
    };
    Ok((ans1, ans2))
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
    fn invalid_empty_line() {
        test_invalid_msg(&["|", ""], solve, "input lines must not be empty");
    }

    #[test]
    fn invalid_characters() {
        test_invalid_msg(&["|X|"], solve, "valid track characters");
    }

    #[test]
    fn invalid_too_few_carts() {
        test_invalid_msg(&["|^|"], solve, "at least two carts");
    }
}
