//! [aoc](https://adventofcode.com/2026/day/12)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

type Mat = [[u128; 4]; 4];

const INF: u128 = u128::MAX / 4;
const ROUNDS: usize = 9;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 12,
        title: "Unfathomable Workshop",
        solution: ("1006568162718594", "0"),
        example_solutions: vec![("19472200", "0")],
        solve_method: SolveMethod::AISolved,
    }
}

struct RawRoom {
    name: char,
    template: Vec<String>,
    mundane: Vec<String>,
}

struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb {
            return;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
    }
}

fn parse_rooms(input: PuzzleInput) -> Result<(Vec<RawRoom>, HashMap<char, usize>), String> {
    let mut rooms = Vec::new();
    let mut name_to_idx = HashMap::new();
    let mut i = 0;
    while i < input.len() {
        if input[i].is_empty() {
            i += 1;
            continue;
        }
        let line = input[i];
        if !line.starts_with("Room \"") || !line.ends_with("\":") {
            return Err(format!("invalid room header: `{line}`"));
        }
        let inner = &line[6..line.len() - 2];
        let mut chars = inner.chars();
        let name = chars
            .next()
            .ok_or_else(|| format!("missing room name in header `{line}`"))?;
        if chars.next().is_some() {
            return Err(format!("room name must be a single character: `{line}`"));
        }
        if name_to_idx.contains_key(&name) {
            return Err(format!("duplicate room name `{name}`"));
        }
        let idx = rooms.len();
        name_to_idx.insert(name, idx);
        i += 1;

        while i < input.len() && input[i].is_empty() {
            i += 1;
        }
        let template_start = i;
        while i < input.len() && !input[i].is_empty() {
            i += 1;
        }
        let template = input[template_start..i]
            .iter()
            .map(|s| (*s).to_string())
            .collect::<Vec<_>>();

        while i < input.len() && input[i].is_empty() {
            i += 1;
        }
        let mundane_start = i;
        while i < input.len() && !input[i].is_empty() {
            i += 1;
        }
        let mundane = input[mundane_start..i]
            .iter()
            .map(|s| (*s).to_string())
            .collect::<Vec<_>>();

        if template.is_empty() {
            return Err(format!("room `{name}` has no recursive diagram"));
        }
        if mundane.is_empty() {
            return Err(format!("room `{name}` has no mundane diagram"));
        }
        rooms.push(RawRoom {
            name,
            template,
            mundane,
        });
    }
    if rooms.is_empty() {
        return Err("input must contain at least one room".to_string());
    }
    Ok((rooms, name_to_idx))
}

fn parse_square_grid(lines: &[String], what: &str, room_name: char) -> Result<usize, String> {
    let n = lines.len();
    for line in lines {
        if line.chars().count() != n {
            return Err(format!(
                "{what} diagram for room `{room_name}` must be a square grid"
            ));
        }
    }
    Ok(n)
}

fn find_single_opening(
    grid: &[Vec<u8>],
    positions: impl Iterator<Item = (usize, usize)>,
    side_name: &str,
    room_name: char,
) -> Result<usize, String> {
    let mut found = None;
    for (r, c) in positions {
        if grid[r][c] == b'.' {
            if found.is_some() {
                return Err(format!(
                    "room `{room_name}` has more than one opening on its {side_name} wall"
                ));
            }
            found = Some((r, c));
        }
    }
    let (r, c) = found
        .ok_or_else(|| format!("room `{room_name}` has no opening on its {side_name} wall"))?;
    Ok(if side_name == "left" || side_name == "right" {
        r
    } else {
        c
    })
}

fn base_matrix(
    grid: &[Vec<u8>],
    port_cells: [(usize, usize); 4],
) -> Result<(Mat, [u128; 4]), String> {
    let n = grid.len();
    let mut mat = [[INF; 4]; 4];
    for (a, &(sr, sc)) in port_cells.iter().enumerate() {
        let mut dist = vec![-1i32; n * n];
        dist[sr * n + sc] = 0;
        let mut queue = std::collections::VecDeque::new();
        queue.push_back((sr, sc));
        while let Some((r, c)) = queue.pop_front() {
            let cur = dist[r * n + c];
            for (dr, dc) in [(-1isize, 0isize), (0, 1), (1, 0), (0, -1)] {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr < 0 || nc < 0 || nr >= n as isize || nc >= n as isize {
                    continue;
                }
                let (nr, nc) = (nr as usize, nc as usize);
                if grid[nr][nc] == b'.' && dist[nr * n + nc] < 0 {
                    dist[nr * n + nc] = cur + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        for (b, &(tr, tc)) in port_cells.iter().enumerate() {
            let d = dist[tr * n + tc];
            if a == b || d >= 0 {
                mat[a][b] = d.max(0) as u128;
            }
        }
    }
    let offs = [
        port_cells[0].1 as u128,
        port_cells[1].0 as u128,
        port_cells[2].1 as u128,
        port_cells[3].0 as u128,
    ];
    Ok((mat, offs))
}

fn combine(
    template: &[usize],
    n: usize,
    mats: &[Mat],
    offs: &[[u128; 4]],
    side_len: u128,
) -> Result<(Mat, [u128; 4]), String> {
    let cells = n * n;
    let nodes = cells * 4;
    let mut dsu = Dsu::new(nodes);
    for r in 0..n {
        for c in 0..n {
            let sym = template[r * n + c];
            let base = (r * n + c) * 4;
            for (a, row) in mats[sym].iter().enumerate() {
                for (b, &w) in row.iter().enumerate().skip(a + 1) {
                    if w < INF {
                        dsu.union(base + a, base + b);
                    }
                }
            }
            if c + 1 < n {
                let right_sym = template[r * n + c + 1];
                if offs[sym][1] == offs[right_sym][3] {
                    dsu.union(base + 1, (r * n + c + 1) * 4 + 3);
                }
            }
            if r + 1 < n {
                let below_sym = template[(r + 1) * n + c];
                if offs[sym][2] == offs[below_sym][0] {
                    dsu.union(base + 2, ((r + 1) * n + c) * 4);
                }
            }
        }
    }

    let mut candidates: [Vec<(usize, u128)>; 4] = std::array::from_fn(|_| Vec::new());
    let side_len_u128 = side_len;
    for i in 0..n {
        let top_sym = template[i];
        candidates[0].push((i * 4, i as u128 * side_len_u128 + offs[top_sym][0]));
        let right_cell = i * n + (n - 1);
        let right_sym = template[right_cell];
        candidates[1].push((
            right_cell * 4 + 1,
            i as u128 * side_len_u128 + offs[right_sym][1],
        ));
        let bottom_cell = (n - 1) * n + i;
        let bottom_sym = template[bottom_cell];
        candidates[2].push((
            bottom_cell * 4 + 2,
            i as u128 * side_len_u128 + offs[bottom_sym][2],
        ));
        let left_sym = template[i * n];
        candidates[3].push((
            (i * n) * 4 + 3,
            i as u128 * side_len_u128 + offs[left_sym][3],
        ));
    }

    let mut root_masks: HashMap<usize, u8> = HashMap::new();
    for (side, list) in candidates.iter().enumerate() {
        for &(node, _) in list {
            let root = dsu.find(node);
            *root_masks.entry(root).or_insert(0) |= 1u8 << side;
        }
    }

    let mut chosen_nodes = [0usize; 4];
    let mut new_offs = [0u128; 4];
    for (side, list) in candidates.iter().enumerate() {
        let mut active = Vec::new();
        for &(node, offset) in list {
            let root = dsu.find(node);
            if root_masks.get(&root).copied().unwrap_or(0).count_ones() >= 2 {
                active.push((node, offset));
            }
        }
        match active.len() {
            0 => {
                // A side with no cross-block connection is a dead end. Its
                // distance row/column only keeps the diagonal zero entry.
                chosen_nodes[side] = list[0].0;
                new_offs[side] = list[0].1;
            }
            1 => {
                chosen_nodes[side] = active[0].0;
                new_offs[side] = active[0].1;
            }
            _ => {
                return Err("recursive block has multiple active openings on one side".to_string());
            }
        }
    }

    let mut result = [[INF; 4]; 4];
    for (src_side, &src_node) in chosen_nodes.iter().enumerate() {
        let mut dist = vec![INF; nodes];
        dist[src_node] = 0;
        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0u128, src_node)));
        while let Some(Reverse((cur, node))) = heap.pop() {
            if cur != dist[node] {
                continue;
            }
            let cell = node / 4;
            let port = node % 4;
            let r = cell / n;
            let c = cell % n;
            let sym = template[cell];
            for (b, &w) in mats[sym][port].iter().enumerate() {
                if w >= INF {
                    continue;
                }
                let next = (cell * 4) + b;
                let nd = cur.saturating_add(w);
                if nd < dist[next] {
                    dist[next] = nd;
                    heap.push(Reverse((nd, next)));
                }
            }
            let neighbor = match port {
                0 if r > 0 => {
                    let ns = template[(r - 1) * n + c];
                    (offs[ns][2] == offs[sym][0]).then_some(((r - 1) * n + c) * 4 + 2)
                }
                1 if c + 1 < n => {
                    let ns = template[r * n + c + 1];
                    (offs[sym][1] == offs[ns][3]).then_some((r * n + c + 1) * 4 + 3)
                }
                2 if r + 1 < n => {
                    let ns = template[(r + 1) * n + c];
                    (offs[sym][2] == offs[ns][0]).then_some(((r + 1) * n + c) * 4)
                }
                3 if c > 0 => {
                    let ns = template[r * n + c - 1];
                    (offs[ns][1] == offs[sym][3]).then_some((r * n + c - 1) * 4 + 1)
                }
                _ => None,
            };
            if let Some(next) = neighbor {
                let nd = cur.saturating_add(1);
                if nd < dist[next] {
                    dist[next] = nd;
                    heap.push(Reverse((nd, next)));
                }
            }
        }
        for (dst_side, &dst_node) in chosen_nodes.iter().enumerate() {
            result[src_side][dst_side] = dist[dst_node];
        }
    }
    Ok((result, new_offs))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let (raw_rooms, name_to_idx) = parse_rooms(input)?;
    let n = raw_rooms[0].template.len();
    let m = raw_rooms[0].mundane.len();

    let room_count = raw_rooms.len();
    let mut templates = Vec::with_capacity(room_count);
    let mut base_mats = Vec::with_capacity(room_count);
    let mut base_offs = Vec::with_capacity(room_count);

    for raw in &raw_rooms {
        let room_name = raw.name;
        if raw.template.len() != n {
            return Err(
                format!("recursive diagram for room `{room_name}` must have {n} rows").into(),
            );
        }
        if raw.mundane.len() != m {
            return Err(
                format!("mundane diagram for room `{room_name}` must have {m} rows").into(),
            );
        }
        parse_square_grid(&raw.template, "recursive", room_name)?;
        parse_square_grid(&raw.mundane, "mundane", room_name)?;

        let mut template = Vec::with_capacity(n * n);
        for row in &raw.template {
            for ch in row.chars() {
                let idx = *name_to_idx
                    .get(&ch)
                    .ok_or_else(|| format!("unknown room `{ch}` in template of `{room_name}`"))?;
                template.push(idx);
            }
        }
        templates.push(template);

        let mut grid = Vec::with_capacity(m);
        for row in &raw.mundane {
            let bytes = row.as_bytes();
            if bytes.iter().any(|&b| b != b'.' && b != b'#') {
                return Err(format!(
                    "mundane diagram for room `{room_name}` must contain only `.` and `#`"
                )
                .into());
            }
            grid.push(bytes.to_vec());
        }

        let top_col = find_single_opening(&grid, (0..m).map(|c| (0, c)), "top", room_name)?;
        let right_row = find_single_opening(&grid, (0..m).map(|r| (r, m - 1)), "right", room_name)?;
        let bottom_col =
            find_single_opening(&grid, (0..m).map(|c| (m - 1, c)), "bottom", room_name)?;
        let left_row = find_single_opening(&grid, (0..m).map(|r| (r, 0)), "left", room_name)?;

        let (mat, offs) = base_matrix(
            &grid,
            [
                (0, top_col),
                (right_row, m - 1),
                (m - 1, bottom_col),
                (left_row, 0),
            ],
        )?;
        base_mats.push(mat);
        base_offs.push(offs);
    }

    // ---------- Part 1
    let mut mats = base_mats;
    let mut offs = base_offs;
    let mut side_len = m as u128;
    for _ in 0..ROUNDS {
        let mut next_mats = Vec::with_capacity(room_count);
        let mut next_offs = Vec::with_capacity(room_count);
        for template in &templates {
            let (mat, offset) = combine(template, n, &mats, &offs, side_len)?;
            next_mats.push(mat);
            next_offs.push(offset);
        }
        mats = next_mats;
        offs = next_offs;
        side_len = side_len
            .checked_mul(n as u128)
            .ok_or("workshop dimensions overflow")?;
    }
    let t_idx = *name_to_idx.get(&'T').ok_or("input must define room `T`")?;
    let distance = mats[t_idx][3][1];
    if distance >= INF {
        Err("no path from the leftmost to the rightmost column")?;
    }
    let ans1 = distance;

    // ---------- Part 2
    let ans2 = 0;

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
        test_invalid(&[], solve);
    }
}
