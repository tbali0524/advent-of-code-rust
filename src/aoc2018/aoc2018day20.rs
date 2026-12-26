//! [aoc](https://adventofcode.com/2018/day/20)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 20,
        title: "A Regular Map",
        solution: ("3991", "8394"),
        example_solutions: vec![
            ("3", "0"),
            ("10", "0"),
            ("18", "0"),
            ("23", "0"),
            ("31", "0"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

const THRESHOLD_PART2: usize = 1000;

fn delta(ch: u8) -> Option<(i32, i32)> {
    match ch {
        b'N' => Some((0, -1)),
        b'E' => Some((1, 0)),
        b'S' => Some((0, 1)),
        b'W' => Some((-1, 0)),
        _ => None,
    }
}

fn opposite(ch: u8) -> Option<u8> {
    match ch {
        b'N' => Some(b'S'),
        b'E' => Some(b'W'),
        b'S' => Some(b'N'),
        b'W' => Some(b'E'),
        _ => None,
    }
}

fn find_pos_next_alternative(regex: &[u8], pos: usize) -> Result<usize, &'static str> {
    let mut pos = pos;
    let mut par_level = 0i32;
    loop {
        pos += 1;
        if pos >= regex.len() {
            return Err("unmatched `(` in input");
        }
        if par_level == 0 && (regex[pos] == b')' || regex[pos] == b'|') {
            return Ok(pos);
        }
        match regex[pos] {
            b'(' => par_level += 1,
            b')' => par_level -= 1,
            _ => {}
        }
    }
}

fn find_pos_after_alternatives(regex: &[u8], pos: usize) -> Result<usize, &'static str> {
    let mut pos = pos;
    let mut par_level = 0i32;
    loop {
        pos += 1;
        if pos >= regex.len() {
            return Err("unmatched `(` in input");
        }
        if par_level == 0 && regex[pos] == b')' {
            return Ok(pos + 1);
        }
        match regex[pos] {
            b'(' => par_level += 1,
            b')' => par_level -= 1,
            _ => {}
        }
    }
}

fn explore_map(regex: &[u8]) -> Result<HashMap<(i32, i32), Vec<u8>>, &'static str> {
    let mut doors: HashMap<(i32, i32), Vec<u8>> = HashMap::new();
    let mut visited = HashSet::new();
    visited.insert(((0, 0), 0usize));
    let mut queue = VecDeque::new();
    queue.push_back((0i32, 0i32, 0usize));
    while let Some((start_x, start_y, start_pos)) = queue.pop_front() {
        let mut x = start_x;
        let mut y = start_y;
        let mut pos = start_pos;
        loop {
            if pos >= regex.len() {
                break;
            }
            let ch = regex[pos];
            if ch == b'(' {
                // Start of an alternatives section: enqueue each alternative.
                loop {
                    pos += 1;
                    if pos >= regex.len() {
                        return Err("unmatched `(` in input");
                    }
                    queue.push_back((x, y, pos));
                    if regex[pos] == b')' {
                        break;
                    }
                    pos = find_pos_next_alternative(regex, pos)?;
                    if regex[pos] == b')' {
                        break;
                    }
                }
                break;
            }
            if ch == b'|' {
                pos = find_pos_after_alternatives(regex, pos)?;
                continue;
            }
            if ch == b')' {
                pos += 1;
                continue;
            }
            let Some((dx, dy)) = delta(ch) else {
                return Err("invalid direction character in input");
            };
            let Some(opp) = opposite(ch) else {
                return Err("invalid direction character in input");
            };
            let x1 = x + dx;
            let y1 = y + dy;
            doors.entry((x, y)).or_default().push(ch);
            doors.entry((x1, y1)).or_default().push(opp);
            x = x1;
            y = y1;
            pos += 1;
            if !visited.insert(((x, y), pos)) {
                break;
            }
        }
    }
    Ok(doors)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let line = input[0];
    let bytes = line.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'^' || bytes[bytes.len() - 1] != b'$' {
        Err("input must start with `^` and end with `$`")?;
    }
    let regex = &bytes[1..bytes.len() - 1];
    let mut depth = 0i32;
    for &b in regex {
        match b {
            b'N' | b'E' | b'S' | b'W' => {}
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth < 0 {
                    Err("unmatched `)` in input")?;
                }
            }
            b'|' => {
                if depth == 0 {
                    Err("alternatives must be inside parentheses")?;
                }
            }
            _ => Err(format!("invalid character `{}` in input", char::from(b)))?,
        }
    }
    if depth != 0 {
        Err("unmatched `(` in input")?;
    }
    // ---------- Part 1 + 2
    let doors = explore_map(regex)?;
    let mut ans1 = 0usize;
    let mut ans2 = 0usize;
    let mut visited = HashSet::new();
    visited.insert((0i32, 0i32));
    let mut queue = VecDeque::new();
    queue.push_back((0i32, 0i32, 0usize));
    while let Some((x, y, depth)) = queue.pop_front() {
        if depth > ans1 {
            ans1 = depth;
        }
        if depth >= THRESHOLD_PART2 {
            ans2 += 1;
        }
        if let Some(dirs) = doors.get(&(x, y)) {
            for &dir in dirs {
                let Some((dx, dy)) = delta(dir) else {
                    Err("invalid direction character in input")?;
                    continue;
                };
                let x1 = x + dx;
                let y1 = y + dy;
                if visited.insert((x1, y1)) {
                    queue.push_back((x1, y1, depth + 1));
                }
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn example4() {
        test_case(metadata, solve, 4);
    }

    #[test]
    fn example5() {
        test_case(metadata, solve, 5);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_multiple_lines() {
        test_invalid_msg(&["^N$", "^E$"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_delimiters() {
        test_invalid_msg(
            &["NES"],
            solve,
            "input must start with `^` and end with `$`",
        );
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(&["^NX$"], solve, "invalid character");
    }

    #[test]
    fn invalid_unmatched_open() {
        test_invalid_msg(&["^(N$"], solve, "unmatched `(` in input");
    }

    #[test]
    fn invalid_unmatched_close() {
        test_invalid_msg(&["^N)$"], solve, "unmatched `)` in input");
    }

    #[test]
    fn invalid_toplevel_alternative() {
        test_invalid_msg(&["^N|E$"], solve, "alternatives must be inside parentheses");
    }
}
