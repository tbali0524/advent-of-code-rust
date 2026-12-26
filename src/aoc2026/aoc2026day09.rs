//! [aoc](https://adventofcode.com/2026/day/9)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

const DIRS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
// Connection masks: up=1, right=2, down=4, left=8.
const SHAPES: [u8; 6] = [
    1 | 4, // |
    2 | 8, // -
    4 | 2, // F
    4 | 8, // 7
    1 | 2, // L
    1 | 8, // J
];
const ALL_DOMAIN: u16 = (1 << 5) | (1 << 10) | (1 << 6) | (1 << 12) | (1 << 3) | (1 << 9);

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 9,
        title: "Peaceful Parlor",
        solution: ("8117765593", "8827908951"),
        example_solutions: vec![
            ("290521", "662985"),
            ("50104", "50104"),
            ("1853455", "2663193"),
        ],
        solve_method: SolveMethod::AISolved,
    }
}

fn shape_from_char(ch: char) -> Option<u8> {
    match ch {
        '|' => Some(1 | 4),
        '-' => Some(2 | 8),
        'F' => Some(4 | 2),
        '7' => Some(4 | 8),
        'L' => Some(1 | 2),
        'J' => Some(1 | 8),
        _ => None,
    }
}

fn print_weight(shape: u8) -> u64 {
    match shape {
        5 => 2,  // |
        10 => 3, // -
        6 => 5,  // F
        12 => 7, // 7
        3 => 11, // L
        9 => 13, // J
        _ => 0,
    }
}

fn parse_grid(input: PuzzleInput) -> Result<Vec<Vec<char>>, PuzzleError> {
    let mut grid: Vec<Vec<char>> = Vec::new();
    for raw_line in input {
        let line = raw_line.trim_end();
        if line.is_empty() {
            continue;
        }
        let row: Vec<char> = line.chars().collect();
        for &ch in &row {
            if ch != '.' && ch != '#' && shape_from_char(ch).is_none() {
                Err(format!("invalid tile `{ch}`"))?;
            }
        }
        if let Some(first) = grid.first()
            && first.len() != row.len()
        {
            Err("all grid rows must have the same length")?;
        }
        grid.push(row);
    }
    if grid.is_empty() {
        Err("input must contain a non-empty grid")?;
    }
    Ok(grid)
}

fn can_have_bit(domain: u16, bit: u8, value: bool) -> bool {
    SHAPES
        .iter()
        .any(|&shape| domain & (1u16 << shape) != 0 && ((shape & bit) != 0) == value)
}

/// Keep only shapes compatible with all currently possible neighbor domains.
fn revise_cell(domains: &[u16], neighbors: &[[i32; 4]], cell: usize) -> u16 {
    let old_domain = domains[cell];
    let mut new_domain = 0u16;
    for &shape in &SHAPES {
        if old_domain & (1u16 << shape) == 0 {
            continue;
        }
        let mut ok = true;
        for (di, &dir) in DIRS.iter().enumerate() {
            let _ = dir;
            let bit = 1u8 << di;
            let neighbor = neighbors[cell][di];
            if neighbor < 0 {
                if shape & bit != 0 {
                    ok = false;
                    break;
                }
                continue;
            }
            let other_domain = domains[neighbor as usize];
            let other_bit = 1u8 << ((di + 2) % 4);
            if shape & bit != 0 {
                if !can_have_bit(other_domain, other_bit, true) {
                    ok = false;
                    break;
                }
            } else if !can_have_bit(other_domain, other_bit, false) {
                ok = false;
                break;
            }
        }
        if ok {
            new_domain |= 1u16 << shape;
        }
    }
    new_domain
}

fn propagate_from(domains: &mut [u16], neighbors: &[[i32; 4]], start: usize) -> bool {
    let mut stack = vec![start];
    while let Some(changed) = stack.pop() {
        for (di, _) in DIRS.iter().enumerate() {
            let neighbor = neighbors[changed][di];
            if neighbor < 0 {
                continue;
            }
            let neighbor = neighbor as usize;
            let new_domain = revise_cell(domains, neighbors, neighbor);
            if new_domain != domains[neighbor] {
                if new_domain == 0 {
                    return false;
                }
                domains[neighbor] = new_domain;
                stack.push(neighbor);
            }
        }
    }
    true
}

fn initial_propagation(domains: &mut [u16], neighbors: &[[i32; 4]]) -> Result<(), PuzzleError> {
    let n = domains.len();
    for i in 0..n {
        domains[i] = revise_cell(domains, neighbors, i);
        if domains[i] == 0 {
            Err("inconsistent tile configuration")?;
        }
    }
    let mut queue: VecDeque<usize> = (0..n).collect();
    let mut in_queue = vec![true; n];
    while let Some(changed) = queue.pop_front() {
        in_queue[changed] = false;
        for (di, _) in DIRS.iter().enumerate() {
            let neighbor = neighbors[changed][di];
            if neighbor < 0 {
                continue;
            }
            let neighbor = neighbor as usize;
            let new_domain = revise_cell(domains, neighbors, neighbor);
            if new_domain != domains[neighbor] {
                if new_domain == 0 {
                    Err("inconsistent tile configuration")?;
                }
                domains[neighbor] = new_domain;
                if !in_queue[neighbor] {
                    in_queue[neighbor] = true;
                    queue.push_back(neighbor);
                }
            }
        }
    }
    Ok(())
}

fn enumerate_component(
    component: &[usize],
    base_domains: &[u16],
    neighbors: &[[i32; 4]],
) -> Vec<Vec<u8>> {
    fn recurse(
        component: &[usize],
        domains: &mut [u16],
        neighbors: &[[i32; 4]],
        results: &mut Vec<Vec<u8>>,
    ) {
        let mut best: Option<usize> = None;
        let mut best_len = u32::MAX;
        for &cell in component {
            let len = domains[cell].count_ones();
            if len > 1 && len < best_len {
                best_len = len;
                best = Some(cell);
            }
        }
        let Some(cell) = best else {
            let solution = component
                .iter()
                .map(|&c| domains[c].trailing_zeros() as u8)
                .collect();
            results.push(solution);
            return;
        };
        let domain = domains[cell];
        for &shape in &SHAPES {
            if domain & (1u16 << shape) == 0 {
                continue;
            }
            let mut next_domains = domains.to_vec();
            next_domains[cell] = 1u16 << shape;
            if propagate_from(&mut next_domains, neighbors, cell) {
                recurse(component, &mut next_domains, neighbors, results);
            }
        }
    }

    let mut results = Vec::new();
    let mut domains = base_domains.to_vec();
    recurse(component, &mut domains, neighbors, &mut results);
    results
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

    fn find(&self, mut x: usize) -> usize {
        while self.parent[x] != x {
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        true
    }

    fn rollback(&mut self, changes: &[(usize, usize, usize)]) {
        for &(child, parent, old_size) in changes.iter().rev() {
            self.parent[child] = child;
            self.size[parent] = old_size;
        }
    }

    /// Tests adding all edges without creating any cycle, then rolls back.
    fn test_acyclic(&mut self, edges: &[(usize, usize)]) -> bool {
        let mut changes = Vec::with_capacity(edges.len());
        let mut ok = true;
        for &(a, b) in edges {
            let mut ra = self.find(a);
            let mut rb = self.find(b);
            if ra == rb {
                ok = false;
                break;
            }
            if self.size[ra] < self.size[rb] {
                std::mem::swap(&mut ra, &mut rb);
            }
            changes.push((rb, ra, self.size[ra]));
            self.parent[rb] = ra;
            self.size[ra] += self.size[rb];
        }
        self.rollback(&changes);
        ok
    }
}

fn count_roots(dsu: &Dsu) -> usize {
    (0..dsu.parent.len()).filter(|&i| dsu.find(i) == i).count()
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let grid = parse_grid(input)?;
    let height = grid.len();
    let width = grid[0].len();

    let mut id = vec![vec![usize::MAX; width]; height];
    let mut cells = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch != '#' {
                id[r][c] = cells.len();
                cells.push((r, c));
            }
        }
    }
    if cells.is_empty() {
        Err("input must contain at least one trace tile")?;
    }

    let n = cells.len();
    let mut neighbors = vec![[-1i32; 4]; n];
    for (i, &(r, c)) in cells.iter().enumerate() {
        for (di, &(dr, dc)) in DIRS.iter().enumerate() {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr >= 0 && nr < height as isize && nc >= 0 && nc < width as isize {
                let nr = nr as usize;
                let nc = nc as usize;
                if grid[nr][nc] != '#' {
                    neighbors[i][di] = id[nr][nc] as i32;
                }
            }
        }
    }

    let mut domains = vec![0u16; n];
    for (i, &(r, c)) in cells.iter().enumerate() {
        let ch = grid[r][c];
        domains[i] = if ch == '.' {
            ALL_DOMAIN
        } else {
            1u16 << shape_from_char(ch).ok_or("invalid tile")?
        };
    }
    initial_propagation(&mut domains, &neighbors)?;

    // ---------- Part 1
    let mut ans1 = 0u64;
    for (i, &(r, c)) in cells.iter().enumerate() {
        if domains[i].count_ones() == 1 {
            let shape = domains[i].trailing_zeros() as u8;
            ans1 += print_weight(shape) * (1 + r as u64 + 1000 * c as u64);
        }
    }

    // ---------- Part 2
    let mut comp_id = vec![usize::MAX; n];
    let mut components: Vec<Vec<usize>> = Vec::new();
    for i in 0..n {
        if domains[i].count_ones() <= 1 || comp_id[i] != usize::MAX {
            continue;
        }
        let ci = components.len();
        let mut stack = vec![i];
        comp_id[i] = ci;
        let mut component = Vec::new();
        while let Some(cell) = stack.pop() {
            component.push(cell);
            for (di, _) in DIRS.iter().enumerate() {
                let neighbor = neighbors[cell][di];
                if neighbor < 0 {
                    continue;
                }
                let neighbor = neighbor as usize;
                if domains[neighbor].count_ones() > 1 && comp_id[neighbor] == usize::MAX {
                    comp_id[neighbor] = ci;
                    stack.push(neighbor);
                }
            }
        }
        components.push(component);
    }

    let mut solutions = Vec::with_capacity(components.len());
    let mut solution_edges = Vec::with_capacity(components.len());
    for (ci, component) in components.iter().enumerate() {
        let component_solutions = enumerate_component(component, &domains, &neighbors);
        if component_solutions.is_empty() {
            Err("damaged traces have no valid repair")?;
        }
        let mut all_edges = Vec::with_capacity(component_solutions.len());
        for solution in &component_solutions {
            let mut edges = Vec::new();
            for (li, &cell) in component.iter().enumerate() {
                let shape = solution[li];
                for (di, _) in DIRS.iter().enumerate() {
                    if shape & (1u8 << di) == 0 {
                        continue;
                    }
                    let neighbor = neighbors[cell][di];
                    if neighbor < 0 {
                        continue;
                    }
                    let neighbor = neighbor as usize;
                    if comp_id[neighbor] != ci || cell < neighbor {
                        edges.push((cell, neighbor));
                    }
                }
            }
            all_edges.push(edges);
        }
        solutions.push(component_solutions);
        solution_edges.push(all_edges);
    }

    let mut dsu = Dsu::new(n);
    // Commit the edges between already-fixed tiles.
    for i in 0..n {
        if domains[i].count_ones() != 1 {
            continue;
        }
        let shape = domains[i].trailing_zeros() as u8;
        for (di, _) in DIRS.iter().enumerate() {
            if shape & (1u8 << di) == 0 {
                continue;
            }
            let neighbor = neighbors[i][di];
            if neighbor < 0 {
                continue;
            }
            let neighbor = neighbor as usize;
            if neighbor > i && domains[neighbor].count_ones() == 1 {
                dsu.union(i, neighbor);
            }
        }
    }

    let num_components = components.len();
    let mut active = vec![true; num_components];
    let mut active_count = num_components;
    let mut chosen: Vec<Option<usize>> = vec![None; num_components];

    while active_count > 0 {
        let mut progress = false;
        for ci in 0..num_components {
            if !active[ci] {
                continue;
            }
            let is_last = active_count == 1;
            let mut valid = Vec::new();
            for (si, edges) in solution_edges[ci].iter().enumerate() {
                let ok = if is_last {
                    // On the last component, completing the one giant loop is allowed.
                    let mut scratch = Dsu {
                        parent: dsu.parent.clone(),
                        size: dsu.size.clone(),
                    };
                    let mut cycles = 0usize;
                    for &(a, b) in edges {
                        if !scratch.union(a, b) {
                            cycles += 1;
                        }
                    }
                    cycles == 1 && count_roots(&scratch) == 1
                } else {
                    dsu.test_acyclic(edges)
                };
                if ok {
                    valid.push(si);
                }
            }
            if valid.is_empty() {
                Err(format!("no valid repair for unresolved component {ci}"))?;
            }
            if valid.len() == 1 {
                let si = valid[0];
                for &(a, b) in &solution_edges[ci][si] {
                    dsu.union(a, b);
                }
                chosen[ci] = Some(si);
                active[ci] = false;
                active_count -= 1;
                progress = true;
            }
        }
        if !progress {
            Err("could not uniquely deduce every damaged trace")?;
        }
    }

    let mut final_shapes = vec![0u8; n];
    for i in 0..n {
        if domains[i].count_ones() == 1 {
            final_shapes[i] = domains[i].trailing_zeros() as u8;
        }
    }
    for (ci, component) in components.iter().enumerate() {
        let si = chosen[ci].ok_or("unresolved damaged trace component")?;
        for (li, &cell) in component.iter().enumerate() {
            final_shapes[cell] = solutions[ci][si][li];
        }
    }

    let mut ans2 = 0u64;
    for (i, &(r, c)) in cells.iter().enumerate() {
        ans2 += print_weight(final_shapes[i]) * (1 + r as u64 + 1000 * c as u64);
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
}
