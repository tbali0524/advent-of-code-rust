//! [aoc](https://adventofcode.com/2022/day/22)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 22,
        title: "Monkey Map",
        solution: ("136054", "122153"),
        example_solutions: vec![("6032", "5031")],
        solve_method: SolveMethod::AITranslated,
    }
}

const RIGHT: i32 = 0;
const DOWN: i32 = 1;
const LEFT: i32 = 2;
const UP: i32 = 3;

fn delta_xy(facing: i32) -> Option<(i32, i32)> {
    match facing {
        RIGHT => Some((1, 0)),
        DOWN => Some((0, 1)),
        LEFT => Some((-1, 0)),
        UP => Some((0, -1)),
        _ => None,
    }
}

struct MonkeyMap {
    grid: Vec<Vec<u8>>,
    max_x: i32,
    max_y: i32,
    row_from: Vec<i32>,
    row_to: Vec<i32>,
    col_from: Vec<i32>,
    col_to: Vec<i32>,
    moves: Vec<i32>,
    turns: Vec<char>,
    start_x: i32,
    start_y: i32,
    start_facing: i32,
}

fn char_at(grid: &[Vec<u8>], x: i32, y: i32) -> u8 {
    if x < 0 || y < 0 {
        return b' ';
    }
    grid.get(y as usize)
        .and_then(|row| row.get(x as usize))
        .copied()
        .unwrap_or(b' ')
}

fn is_wall(grid: &[Vec<u8>], x: i32, y: i32) -> bool {
    if x < 0 || y < 0 {
        return true;
    }
    match grid.get(y as usize).and_then(|row| row.get(x as usize)) {
        Some(&tile) => tile == b'#',
        None => true,
    }
}

fn parse_input(input: PuzzleInput) -> Result<MonkeyMap, String> {
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let blank_idx = input
        .iter()
        .position(|line| line.is_empty())
        .ok_or_else(|| "missing blank line after map".to_string())?;
    if blank_idx == 0 {
        return Err("map must not be empty".into());
    }
    if blank_idx + 1 >= input.len() || input[blank_idx + 1].is_empty() {
        return Err("missing path instructions".into());
    }
    let instr = input[blank_idx + 1];
    let grid_lines = &input[..blank_idx];
    let max_y = grid_lines.len() as i32;
    let mut max_x = 0;
    let mut grid = Vec::with_capacity(grid_lines.len());
    let mut row_from = Vec::with_capacity(grid_lines.len());
    let mut row_to = Vec::with_capacity(grid_lines.len());
    for (y, &line) in grid_lines.iter().enumerate() {
        let bytes = line.as_bytes();
        if bytes.iter().any(|&b| !matches!(b, b' ' | b'.' | b'#')) {
            return Err(format!(
                "map row must contain only space, `.` or `#`, found `{line}`"
            ));
        }
        let len = bytes.len() as i32;
        if len > max_x {
            max_x = len;
        }
        let mut x = 0;
        while x < len && bytes[x as usize] == b' ' {
            x += 1;
        }
        let from = x;
        let mut x_end = len - 1;
        while x_end >= 0 && bytes[x_end as usize] == b' ' {
            x_end -= 1;
        }
        let to = x_end;
        if to < from {
            return Err(format!("map row {} must contain at least one tile", y + 1));
        }
        row_from.push(from);
        row_to.push(to);
        grid.push(bytes.to_vec());
    }
    let mut col_from = vec![0; max_x as usize];
    let mut col_to = vec![0; max_x as usize];
    for x in 0..max_x {
        let mut y = 0;
        while y < max_y && char_at(&grid, x, y) == b' ' {
            y += 1;
        }
        let from = y;
        let mut y_end = max_y - 1;
        while y_end >= 0 && char_at(&grid, x, y_end) == b' ' {
            y_end -= 1;
        }
        let to = y_end;
        if to < from {
            return Err(format!(
                "map column {} must contain at least one tile",
                x + 1
            ));
        }
        col_from[x as usize] = from;
        col_to[x as usize] = to;
    }
    let start_facing = RIGHT;
    let start_y = 0;
    let mut start_x = row_from[0];
    while start_x <= row_to[0] && char_at(&grid, start_x, start_y) == b'#' {
        start_x += 1;
    }
    if start_x > row_to[0] {
        return Err("no open tile in top row".into());
    }
    if !instr.is_ascii() {
        return Err(format!(
            "path instructions must contain only ASCII characters, found `{instr}`"
        ));
    }
    let instr_bytes = instr.as_bytes();
    let mut moves = Vec::new();
    let mut turns = Vec::new();
    let mut pos_from = 0;
    while pos_from < instr_bytes.len() {
        let mut pos_to = pos_from;
        while pos_to < instr_bytes.len()
            && instr_bytes[pos_to] != b'L'
            && instr_bytes[pos_to] != b'R'
        {
            pos_to += 1;
        }
        if pos_to == pos_from {
            return Err(format!("invalid path instructions `{instr}`"));
        }
        let num_s = &instr[pos_from..pos_to];
        if !num_s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!(
                "move amount must be digits, found `{num_s}` in path instructions"
            ));
        }
        let move_by = num_s
            .parse::<i32>()
            .map_err(|_| format!("invalid move amount `{num_s}`"))?;
        moves.push(move_by);
        let turn = if pos_to < instr_bytes.len() {
            instr_bytes[pos_to] as char
        } else {
            ' '
        };
        turns.push(turn);
        pos_from = pos_to + 1;
    }
    if moves.is_empty() {
        return Err("path instructions must contain at least one move".into());
    }
    Ok(MonkeyMap {
        grid,
        max_x,
        max_y,
        row_from,
        row_to,
        col_from,
        col_to,
        moves,
        turns,
        start_x,
        start_y,
        start_facing,
    })
}

fn solve_part1(map: &MonkeyMap) -> Result<i64, String> {
    let mut x = map.start_x;
    let mut y = map.start_y;
    let mut facing = map.start_facing;
    for (idx_move, &move_by) in map.moves.iter().enumerate() {
        for _ in 0..move_by {
            let (dx, dy) = delta_xy(facing).ok_or_else(|| "impossible facing".to_string())?;
            let mut x1 = x + dx;
            if x1 < map.row_from[y as usize] {
                x1 = map.row_to[y as usize];
            } else if x1 > map.row_to[y as usize] {
                x1 = map.row_from[y as usize];
            }
            let mut y1 = y + dy;
            if y1 < map.col_from[x as usize] {
                y1 = map.col_to[x as usize];
            } else if y1 > map.col_to[x as usize] {
                y1 = map.col_from[x as usize];
            }
            if is_wall(&map.grid, x1, y1) {
                break;
            }
            x = x1;
            y = y1;
        }
        let df = match map.turns[idx_move] {
            'R' => 1,
            'L' => -1,
            _ => 0,
        };
        facing = (facing + df + 4) % 4;
    }
    Ok(1000 * (y as i64 + 1) + 4 * (x as i64 + 1) + facing as i64)
}

fn wrap_cube(
    map: &MonkeyMap,
    x: i32,
    y: i32,
    facing: i32,
    size: i32,
) -> Result<(i32, i32, i32), String> {
    let cube_x = x / size;
    let cube_y = y / size;
    let mod_x = x % size;
    let mod_y = y % size;
    let (dx, dy) = delta_xy(facing).ok_or_else(|| "impossible facing".to_string())?;
    let mut x1 = x + dx;
    let mut y1 = y + dy;
    let mut facing1 = facing;
    let row_from = map.row_from[y as usize];
    let row_to = map.row_to[y as usize];
    let col_from = map.col_from[x as usize];
    let col_to = map.col_to[x as usize];
    if map.max_x > map.max_y {
        // ---- Folding as in example
        if x1 < row_from {
            // ---- LEFT
            let (nx, ny, nf) = match cube_y {
                0 => (size + mod_y, size, DOWN),
                1 => (4 * size - 1 - mod_y, 3 * size - 1, UP),
                2 => (2 * size - 1 - mod_y, 2 * size - 1, UP),
                _ => return Err("impossible cube fold".into()),
            };
            x1 = nx;
            y1 = ny;
            facing1 = nf;
        } else if x1 > row_to {
            // ---- RIGHT
            let (nx, ny, nf) = match cube_y {
                0 => (4 * size - 1, 3 * size - 1 - mod_y, LEFT),
                1 => (4 * size - 1 - mod_y, 2 * size, DOWN),
                2 => (3 * size - 1, size - 1 - mod_y, LEFT),
                _ => return Err("impossible cube fold".into()),
            };
            x1 = nx;
            y1 = ny;
            facing1 = nf;
        } else if y1 < col_from {
            // ---- UP
            let (nx, ny, nf) = match cube_x {
                0 => (3 * size - 1 - mod_x, 0, DOWN),
                1 => (2 * size, mod_x, RIGHT),
                2 => (size - 1 - mod_x, size, DOWN),
                3 => (3 * size - 1, 2 * size - 1 - mod_x, LEFT),
                _ => return Err("impossible cube fold".into()),
            };
            x1 = nx;
            y1 = ny;
            facing1 = nf;
        } else if y1 > col_to {
            // ---- DOWN
            let (nx, ny, nf) = match cube_x {
                0 => (3 * size - 1 - mod_x, 3 * size - 1, UP),
                1 => (2 * size, 3 * size - 1 - mod_x, RIGHT),
                2 => (size - 1 - mod_x, 2 * size - 1, UP),
                3 => (0, 2 * size - 1 - mod_x, RIGHT),
                _ => return Err("impossible cube fold".into()),
            };
            x1 = nx;
            y1 = ny;
            facing1 = nf;
        }
    } else {
        // ---- Folding as in input
        if x1 < row_from {
            // ---- LEFT
            let (nx, ny, nf) = match cube_y {
                0 => (0, 3 * size - 1 - mod_y, RIGHT),
                1 => (mod_y, 2 * size, DOWN),
                2 => (size, size - 1 - mod_y, RIGHT),
                3 => (size + mod_y, 0, DOWN),
                _ => return Err("impossible cube fold".into()),
            };
            x1 = nx;
            y1 = ny;
            facing1 = nf;
        } else if x1 > row_to {
            // ---- RIGHT
            let (nx, ny, nf) = match cube_y {
                0 => (2 * size - 1, 3 * size - 1 - mod_y, LEFT),
                1 => (2 * size + mod_y, size - 1, UP),
                2 => (3 * size - 1, size - 1 - mod_y, LEFT),
                3 => (size + mod_y, 3 * size - 1, UP),
                _ => return Err("impossible cube fold".into()),
            };
            x1 = nx;
            y1 = ny;
            facing1 = nf;
        } else if y1 < col_from {
            // ---- UP
            let (nx, ny, nf) = match cube_x {
                0 => (size, size + mod_x, RIGHT),
                1 => (0, 3 * size + mod_x, RIGHT),
                2 => (mod_x, 4 * size - 1, UP),
                _ => return Err("impossible cube fold".into()),
            };
            x1 = nx;
            y1 = ny;
            facing1 = nf;
        } else if y1 > col_to {
            // ---- DOWN
            let (nx, ny, nf) = match cube_x {
                0 => (2 * size + mod_x, 0, DOWN),
                1 => (size - 1, 3 * size + mod_x, LEFT),
                2 => (2 * size - 1, size + mod_x, LEFT),
                _ => return Err("impossible cube fold".into()),
            };
            x1 = nx;
            y1 = ny;
            facing1 = nf;
        }
    }
    Ok((x1, y1, facing1))
}

fn solve_part2(map: &MonkeyMap) -> Result<i64, String> {
    let size = map.max_x.min(map.max_y) / 3;
    if size <= 0 {
        return Err("map is too small to fold into a cube".into());
    }
    let mut x = map.start_x;
    let mut y = map.start_y;
    let mut facing = map.start_facing;
    for (idx_move, &move_by) in map.moves.iter().enumerate() {
        for _ in 0..move_by {
            let (x1, y1, facing1) = wrap_cube(map, x, y, facing, size)?;
            if is_wall(&map.grid, x1, y1) {
                break;
            }
            x = x1;
            y = y1;
            facing = facing1;
        }
        let df = match map.turns[idx_move] {
            'R' => 1,
            'L' => -1,
            _ => 0,
        };
        facing = (facing + df + 4) % 4;
    }
    Ok(1000 * (y as i64 + 1) + 4 * (x as i64 + 1) + facing as i64)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let map = parse_input(input)?;
    // ---------- Part 1
    let ans1 = solve_part1(&map)?;
    // ---------- Part 2
    let ans2 = solve_part2(&map)?;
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
    fn invalid_missing_blank_line() {
        test_invalid_msg(&["..."], solve, "missing blank line after map");
    }

    #[test]
    fn invalid_empty_map() {
        test_invalid_msg(&["", "1R"], solve, "map must not be empty");
    }

    #[test]
    fn invalid_map_character() {
        test_invalid_msg(&["..x", "", "1R"], solve, "map row must contain only space");
    }

    #[test]
    fn invalid_empty_row() {
        test_invalid_msg(
            &["   ", "", "1R"],
            solve,
            "map row 1 must contain at least one tile",
        );
    }

    #[test]
    fn invalid_missing_instructions() {
        test_invalid_msg(&["...", ""], solve, "missing path instructions");
    }

    #[test]
    fn invalid_instructions() {
        test_invalid_msg(&["...", "", "R"], solve, "invalid path instructions");
    }

    #[test]
    fn invalid_move_amount() {
        test_invalid_msg(&["...", "", "1X"], solve, "move amount must be digits");
    }
}
