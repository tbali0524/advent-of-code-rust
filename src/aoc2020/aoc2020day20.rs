//! [aoc](https://adventofcode.com/2020/day/20)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

const SIZE: usize = 10;
const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

const MONSTER: [&str; 3] = [
    "                  # ",
    "#    ##    ##    ###",
    " #  #  #  #  #  #   ",
];

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 20,
        title: "Jurassic Jigsaw",
        solution: ("17250897231301", "1576"),
        example_solutions: vec![("20899048083289", "273")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn mirror(mut edge: u32) -> u32 {
    let mut ans = 0u32;
    for i in (0..SIZE).rev() {
        ans |= (edge & 1) << i;
        edge >>= 1;
    }
    ans
}

fn edge_value(bytes: impl Iterator<Item = u8>) -> u32 {
    let mut ans = 0u32;
    for b in bytes {
        ans = (ans << 1) | u32::from(b == b'#');
    }
    ans
}

fn rotate_last(edges: &mut Vec<[u32; 4]>) {
    let idx = edges.len() - 1;
    let a = edges[idx];
    edges.push([mirror(a[3]), a[0], mirror(a[1]), a[2]]);
    edges.push([mirror(a[2]), mirror(a[3]), mirror(a[0]), mirror(a[1])]);
    edges.push([a[1], mirror(a[2]), a[3], mirror(a[0])]);
}

struct ImageTile {
    id: i32,
    grid: Vec<String>,
    edges: Vec<[u32; 4]>,
}

impl ImageTile {
    fn new(id: i32, grid: Vec<String>) -> Self {
        let top: Vec<u8> = grid[0].bytes().collect();
        let bottom: Vec<u8> = grid[SIZE - 1].bytes().collect();
        let right: Vec<u8> = (0..SIZE).map(|i| grid[i].as_bytes()[SIZE - 1]).collect();
        let left: Vec<u8> = (0..SIZE).map(|i| grid[i].as_bytes()[0]).collect();
        let base = [
            edge_value(top.into_iter()),
            edge_value(right.into_iter()),
            edge_value(bottom.into_iter()),
            edge_value(left.into_iter()),
        ];
        let mut edges = vec![base];
        rotate_last(&mut edges);
        edges.push([mirror(base[0]), base[3], mirror(base[2]), base[1]]);
        rotate_last(&mut edges);
        edges.push([base[2], mirror(base[1]), base[0], mirror(base[3])]);
        rotate_last(&mut edges);
        edges.push([
            mirror(base[2]),
            mirror(base[3]),
            mirror(base[0]),
            mirror(base[1]),
        ]);
        rotate_last(&mut edges);
        Self { id, grid, edges }
    }

    fn get_inner_image(&self) -> Vec<Vec<char>> {
        (1..SIZE - 1)
            .map(|y| self.grid[y].chars().skip(1).take(SIZE - 2).collect())
            .collect()
    }
}

fn rotate_right(image: &[Vec<char>]) -> Vec<Vec<char>> {
    let max_y = image.len();
    if max_y == 0 {
        return Vec::new();
    }
    let max_x = image[0].len();
    let mut ans = vec![vec![' '; max_x]; max_y];
    for (y, row) in image.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            if x < max_y && max_y - 1 - y < max_x {
                ans[x][max_y - 1 - y] = ch;
            }
        }
    }
    ans
}

fn flip_x(image: &[Vec<char>]) -> Vec<Vec<char>> {
    image
        .iter()
        .map(|row| {
            let mut r = row.clone();
            r.reverse();
            r
        })
        .collect()
}

fn flip_y(image: &[Vec<char>]) -> Vec<Vec<char>> {
    image.iter().rev().cloned().collect()
}

fn orient_image(image: &[Vec<char>], pos: usize) -> Vec<Vec<char>> {
    let mut ans = match pos / 4 {
        0 => image.to_vec(),
        1 => flip_x(image),
        2 => flip_y(image),
        3 => flip_y(&flip_x(image)),
        _ => image.to_vec(),
    };
    for _ in 0..(pos % 4) {
        ans = rotate_right(&ans);
    }
    ans
}

fn build_image(
    tiles: &[ImageTile],
    grid_tile: &[Vec<usize>],
    grid_pos: &[Vec<usize>],
) -> Vec<Vec<char>> {
    let max_y = grid_tile.len() * (SIZE - 2);
    let max_x = grid_tile[0].len() * (SIZE - 2);
    let mut image = vec![vec![' '; max_x]; max_y];
    for y in 0..grid_tile.len() {
        for x in 0..grid_tile[y].len() {
            let inner = tiles[grid_tile[y][x]].get_inner_image();
            let oriented = orient_image(&inner, grid_pos[y][x]);
            for (idx, line) in oriented.iter().enumerate() {
                let row = y * (SIZE - 2) + idx;
                for (col, &ch) in line.iter().enumerate() {
                    image[row][x * (SIZE - 2) + col] = ch;
                }
            }
        }
    }
    image
}

fn find_if_oriented(
    grid: &[Vec<char>],
    points: &[(usize, usize)],
    monster_x: usize,
    monster_y: usize,
) -> usize {
    if grid.is_empty() {
        return 0;
    }
    let max_y = grid.len();
    let max_x = grid[0].len();
    if max_y < monster_y || max_x < monster_x {
        return 0;
    }
    let mut ans = 0;
    for y in 0..=max_y - monster_y {
        for x in 0..=max_x - monster_x {
            let mut is_ok = true;
            for &(px, py) in points {
                if grid[y + py][x + px] != '#' {
                    is_ok = false;
                    break;
                }
            }
            if is_ok {
                ans += points.len();
            }
        }
    }
    ans
}

fn find_monsters(grid: &[Vec<char>], monster: &[&str]) -> usize {
    let monster_y = monster.len();
    let monster_x = monster[0].len();
    let mut points = Vec::new();
    for (y, line) in monster.iter().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' {
                points.push((x, y));
            }
        }
    }
    let mut best = 0;
    for pos in 0..16 {
        let haystack = orient_image(grid, pos);
        let result = find_if_oriented(&haystack, &points, monster_x, monster_y);
        if result > best {
            best = result;
        }
    }
    let total = grid.iter().flatten().filter(|&&ch| ch == '#').count();
    total - best
}

struct Solver {
    tiles: Vec<ImageTile>,
    max_x: usize,
    max_y: usize,
    valid_right: HashMap<u32, Vec<(usize, usize)>>,
    valid_down: HashMap<u32, Vec<(usize, usize)>>,
    is_corner: Vec<bool>,
    is_border: Vec<bool>,
    grid_tile: Vec<Vec<usize>>,
    grid_pos: Vec<Vec<usize>>,
    assigned: Vec<bool>,
}

impl Solver {
    fn parse(input: PuzzleInput) -> Result<Self, &'static str> {
        let mut tiles = Vec::new();
        let mut seen = HashSet::new();
        let mut idx = 0usize;
        while idx < input.len() {
            let line = input[idx];
            if line.is_empty() {
                idx += 1;
                continue;
            }
            if line.len() < 7 || !line.starts_with("Tile ") || !line.ends_with(':') {
                return Err("Invalid input");
            }
            let id = line[5..line.len() - 1]
                .parse::<i32>()
                .map_err(|_| "Invalid input")?;
            if !seen.insert(id) {
                return Err("Invalid input");
            }
            if idx + SIZE >= input.len() {
                return Err("Invalid input");
            }
            let mut grid = Vec::with_capacity(SIZE);
            for i in 1..=SIZE {
                let row = input[idx + i];
                if row.len() != SIZE || row.bytes().any(|b| b != b'.' && b != b'#') {
                    return Err("Invalid tile grid size");
                }
                grid.push(row.to_string());
            }
            tiles.push(ImageTile::new(id, grid));
            idx += SIZE + 1;
        }
        let max_x = (tiles.len() as f64).sqrt() as usize;
        if max_x * max_x != tiles.len() {
            return Err("Invalid input");
        }
        Ok(Self {
            tiles,
            max_x,
            max_y: max_x,
            valid_right: HashMap::new(),
            valid_down: HashMap::new(),
            is_corner: Vec::new(),
            is_border: Vec::new(),
            grid_tile: Vec::new(),
            grid_pos: Vec::new(),
            assigned: Vec::new(),
        })
    }

    fn search_corner_and_border_tiles(&mut self) {
        let mut edge_occ: HashMap<u32, u32> = HashMap::new();
        for tile in &self.tiles {
            for &pos in &tile.edges[0] {
                *edge_occ.entry(pos).or_insert(0) += 1;
                let m = mirror(pos);
                *edge_occ.entry(m).or_insert(0) += 1;
            }
        }
        let mut is_corner = vec![false; self.tiles.len()];
        let mut is_border = vec![false; self.tiles.len()];
        for (idx, tile) in self.tiles.iter().enumerate() {
            let mut count = 0u32;
            for &pos in &tile.edges[0] {
                if edge_occ.get(&pos).copied().unwrap_or(0) % 2 == 1 {
                    count += 1;
                }
                let m = mirror(pos);
                if edge_occ.get(&m).copied().unwrap_or(0) % 2 == 1 {
                    count += 1;
                }
            }
            if count > 2 {
                is_corner[idx] = true;
            } else if count == 2 {
                is_border[idx] = true;
            }
        }
        self.is_corner = is_corner;
        self.is_border = is_border;
    }

    fn calculate_neighbors(&mut self) {
        let mut valid_right: HashMap<u32, Vec<(usize, usize)>> = HashMap::new();
        let mut valid_down: HashMap<u32, Vec<(usize, usize)>> = HashMap::new();
        for (idx, tile) in self.tiles.iter().enumerate() {
            for (pos, edges) in tile.edges.iter().enumerate() {
                valid_right.entry(edges[LEFT]).or_default().push((idx, pos));
                valid_down.entry(edges[UP]).or_default().push((idx, pos));
            }
        }
        self.valid_right = valid_right;
        self.valid_down = valid_down;
    }

    fn get_valid_tiles_and_pos(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        if x == 0 && y == 0 {
            let mut res = Vec::new();
            for (idx, tile) in self.tiles.iter().enumerate() {
                for pos in 0..tile.edges.len() {
                    res.push((idx, pos));
                }
            }
            res
        } else if y == 0 {
            let left_idx = self.grid_tile[0][x - 1];
            let left_pos = self.grid_pos[0][x - 1];
            let left_edge = self.tiles[left_idx].edges[left_pos][RIGHT];
            self.valid_right
                .get(&left_edge)
                .cloned()
                .unwrap_or_default()
        } else if x == 0 {
            let up_idx = self.grid_tile[y - 1][0];
            let up_pos = self.grid_pos[y - 1][0];
            let up_edge = self.tiles[up_idx].edges[up_pos][DOWN];
            self.valid_down.get(&up_edge).cloned().unwrap_or_default()
        } else {
            let left_idx = self.grid_tile[y][x - 1];
            let left_pos = self.grid_pos[y][x - 1];
            let left_edge = self.tiles[left_idx].edges[left_pos][RIGHT];
            let up_idx = self.grid_tile[y - 1][x];
            let up_pos = self.grid_pos[y - 1][x];
            let up_edge = self.tiles[up_idx].edges[up_pos][DOWN];
            let mut res = Vec::new();
            if let Some(list) = self.valid_right.get(&left_edge) {
                for &(idx, pos) in list {
                    if self.tiles[idx].edges[pos][UP] == up_edge {
                        res.push((idx, pos));
                    }
                }
            }
            res
        }
    }

    fn backtrack(&mut self, prev_x: usize, prev_y: usize) -> bool {
        let mut x = prev_x + 1;
        let mut y = prev_y;
        if x == self.max_x {
            x = 0;
            y += 1;
            if y == self.max_y {
                return true;
            }
        }
        let valid = self.get_valid_tiles_and_pos(x, y);
        for (idx, pos) in valid {
            if self.assigned[idx] {
                continue;
            }
            if y < self.max_y - 1 {
                let down_edge = self.tiles[idx].edges[pos][DOWN];
                let has_down = self
                    .valid_down
                    .get(&down_edge)
                    .is_some_and(|v| !v.is_empty());
                if !has_down {
                    continue;
                }
            }
            let is_corner_pos = (x == 0 && y == 0)
                || (x == self.max_x - 1 && y == 0)
                || (x == 0 && y == self.max_y - 1)
                || (x == self.max_x - 1 && y == self.max_y - 1);
            if is_corner_pos {
                if !self.is_corner[idx] {
                    continue;
                }
            } else if (x == 0 || x == self.max_x - 1 || y == 0 || y == self.max_y - 1)
                && !self.is_border[idx]
            {
                continue;
            }
            self.grid_tile[y][x] = idx;
            self.grid_pos[y][x] = pos;
            self.assigned[idx] = true;
            if self.backtrack(x, y) {
                return true;
            }
            self.assigned[idx] = false;
        }
        false
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut solver = Solver::parse(input)?;
    // ---------- Part 1
    solver.search_corner_and_border_tiles();
    if !solver.is_corner.iter().any(|&c| c) {
        return Err("No solution found".into());
    }
    let mut ans1 = 1u128;
    for (idx, tile) in solver.tiles.iter().enumerate() {
        if solver.is_corner[idx] {
            ans1 *= tile.id as u128;
        }
    }
    // ---------- Part 2
    solver.calculate_neighbors();
    let top_left = solver
        .is_corner
        .iter()
        .position(|&c| c)
        .ok_or("No solution found")?;
    let max_x = solver.max_x;
    let max_y = solver.max_y;
    let num_tiles = solver.tiles.len();
    let num_orientations = solver.tiles[top_left].edges.len();
    let mut result = false;
    for i in 0..num_orientations {
        solver.grid_tile = vec![vec![usize::MAX; max_x]; max_y];
        solver.grid_pos = vec![vec![0usize; max_x]; max_y];
        solver.assigned = vec![false; num_tiles];
        solver.grid_tile[0][0] = top_left;
        solver.grid_pos[0][0] = i;
        solver.assigned[top_left] = true;
        result = solver.backtrack(0, 0);
        if result {
            break;
        }
    }
    if !result {
        return Err("No solution found".into());
    }
    let image = build_image(&solver.tiles, &solver.grid_tile, &solver.grid_pos);
    let ans2 = find_monsters(&image, &MONSTER);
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
    fn invalid_header() {
        test_invalid_msg(&["not a tile"], solve, "Invalid input");
    }

    #[test]
    fn invalid_tile_grid_size() {
        test_invalid_msg(
            &[
                "Tile 1:",
                "..........",
                "..........",
                "..........",
                "..........",
                "..........",
                "..........",
                "..........",
                "..........",
                "..........",
                "....",
            ],
            solve,
            "Invalid tile grid size",
        );
    }
}
