//! [aoc](https://adventofcode.com/2026/day/10)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const INF_COST: i64 = 1_000_000_000;
const MAX_PDB_ENTRIES: usize = 12_000_000;
const MAX_SINGLE_PDB: usize = 4_000_000;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 10,
        title: "Icy Expanse",
        solution: ("37021630464", "677055600"),
        example_solutions: vec![("48384", "11424")],
        solve_method: SolveMethod::AISolved,
    }
}

fn parse_regions(input: PuzzleInput) -> Result<Vec<Vec<Vec<char>>>, PuzzleError> {
    let mut regions = Vec::new();
    let mut current: Vec<Vec<char>> = Vec::new();
    for raw_line in input {
        let line = raw_line.trim_end();
        if line.is_empty() {
            if !current.is_empty() {
                regions.push(std::mem::take(&mut current));
            }
            continue;
        }
        let row: Vec<char> = line.chars().collect();
        for &ch in &row {
            if ch != '.' && ch != '#' && ch != '@' && ch != 'S' {
                Err(format!("invalid tile `{ch}`"))?;
            }
        }
        if let Some(first) = current.first()
            && first.len() != row.len()
        {
            Err("all grid rows in a region must have the same length")?;
        }
        current.push(row);
    }
    if !current.is_empty() {
        regions.push(current);
    }
    if regions.is_empty() {
        Err("input must contain at least one region")?;
    }
    Ok(regions)
}

struct Component {
    trans: Vec<[usize; 4]>,
    inv: Vec<[Vec<usize>; 4]>,
    global: Vec<usize>,
    is_shelter: Vec<bool>,
}

struct RegionData {
    comps: Vec<Component>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

fn analyze_region(grid: &[Vec<char>]) -> Result<RegionData, PuzzleError> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut comp_id = vec![vec![usize::MAX; cols]; rows];
    let mut local_idx = vec![vec![usize::MAX; cols]; rows];
    let mut comps = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == '#' || comp_id[r][c] != usize::MAX {
                continue;
            }
            let id = comps.len();
            let mut cells = Vec::new();
            let mut queue = VecDeque::new();
            comp_id[r][c] = id;
            queue.push_back((r, c));
            while let Some((x, y)) = queue.pop_front() {
                local_idx[x][y] = cells.len();
                cells.push((x, y));
                for &(dx, dy) in &DIRS {
                    let nx = x as isize + dx;
                    let ny = y as isize + dy;
                    if nx >= 0 && nx < rows as isize && ny >= 0 && ny < cols as isize {
                        let (nx, ny) = (nx as usize, ny as usize);
                        if grid[nx][ny] != '#' && comp_id[nx][ny] == usize::MAX {
                            comp_id[nx][ny] = id;
                            queue.push_back((nx, ny));
                        }
                    }
                }
            }
            let n = cells.len();
            let mut trans = vec![[0usize; 4]; n];
            for (i, &(x, y)) in cells.iter().enumerate() {
                for (d, &(dx, dy)) in DIRS.iter().enumerate() {
                    let nx = x as isize + dx;
                    let ny = y as isize + dy;
                    if nx >= 0 && nx < rows as isize && ny >= 0 && ny < cols as isize {
                        let (nx, ny) = (nx as usize, ny as usize);
                        trans[i][d] = if grid[nx][ny] != '#' {
                            local_idx[nx][ny]
                        } else {
                            i
                        };
                    } else {
                        trans[i][d] = i;
                    }
                }
            }
            let mut inv: Vec<[Vec<usize>; 4]> = (0..n)
                .map(|_| [Vec::new(), Vec::new(), Vec::new(), Vec::new()])
                .collect();
            for p in 0..n {
                for d in 0..4 {
                    inv[trans[p][d]][d].push(p);
                }
            }
            let global = cells.iter().map(|&(x, y)| x * cols + y).collect();
            let is_shelter = cells.iter().map(|&(x, y)| grid[x][y] == 'S').collect();
            comps.push(Component {
                trans,
                inv,
                global,
                is_shelter,
            });
        }
    }
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == '@' {
                robots.push((comp_id[r][c], local_idx[r][c]));
            } else if ch == 'S' {
                shelters.push((comp_id[r][c], local_idx[r][c]));
            }
        }
    }
    if robots.is_empty() {
        Err("region must contain at least one robot")?;
    }
    if robots.len() != shelters.len() {
        Err("region must contain the same number of robots and shelters")?;
    }
    Ok(RegionData {
        comps,
        robots,
        shelters,
    })
}

fn hungarian(cost: &[Vec<i64>]) -> i64 {
    let n = cost.len();
    if n == 0 {
        return 0;
    }
    let m = cost[0].len();
    let mut u = vec![0i64; n + 1];
    let mut v = vec![0i64; m + 1];
    let mut p = vec![0usize; m + 1];
    let mut way = vec![0usize; m + 1];
    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0usize;
        let mut minv = vec![i64::MAX; m + 1];
        let mut used = vec![false; m + 1];
        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = i64::MAX;
            let mut j1 = 0usize;
            for j in 1..=m {
                if !used[j] {
                    let cur = cost[i0 - 1][j - 1] - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }
            for j in 0..=m {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else if j > 0 {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }
        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    let mut result = 0i64;
    for j in 1..=m {
        if p[j] != 0 {
            result += cost[p[j] - 1][j - 1];
        }
    }
    result
}

fn part1_region(data: &RegionData) -> Result<u64, PuzzleError> {
    let n = data.robots.len();
    let mut cost = vec![vec![INF_COST; n]; n];
    for (i, &(rcomp, rlocal)) in data.robots.iter().enumerate() {
        let comp = &data.comps[rcomp];
        let mut dist = vec![usize::MAX; comp.trans.len()];
        dist[rlocal] = 0;
        let mut queue = VecDeque::new();
        queue.push_back(rlocal);
        while let Some(p) = queue.pop_front() {
            for &np in &comp.trans[p] {
                if dist[np] == usize::MAX {
                    dist[np] = dist[p] + 1;
                    queue.push_back(np);
                }
            }
        }
        for (j, &(scomp, slocal)) in data.shelters.iter().enumerate() {
            if scomp == rcomp && dist[slocal] != usize::MAX {
                cost[i][j] = dist[slocal] as i64;
            }
        }
    }
    let total = hungarian(&cost);
    if total >= INF_COST / 2 {
        Err("robots cannot all be matched to reachable shelters")?;
    }
    Ok(total as u64)
}

#[derive(Clone, Copy)]
struct RobotInfo {
    comp: usize,
    start: usize,
    goal: usize,
}

fn can_use_independent_model(data: &RegionData) -> bool {
    let mut robot_count = vec![0usize; data.comps.len()];
    let mut shelter_count = vec![0usize; data.comps.len()];
    for &(c, _) in &data.robots {
        robot_count[c] += 1;
    }
    for &(c, _) in &data.shelters {
        shelter_count[c] += 1;
    }
    robot_count
        .iter()
        .zip(shelter_count.iter())
        .all(|(&r, &s)| (r == 0 && s == 0) || (r == 1 && s == 1))
}

fn encode_state(pos: &[usize], mult: &[usize]) -> u64 {
    let mut id = 0u64;
    for (&p, &m) in pos.iter().zip(mult.iter()) {
        id += p as u64 * m as u64;
    }
    id
}

fn decode_state(mut id: u64, mult: &[usize], out: &mut [usize]) {
    for i in (0..out.len()).rev() {
        let m = mult[i] as u64;
        out[i] = (id / m) as usize;
        id %= m;
    }
}

struct Pdb {
    robots: Vec<usize>,
    mult: Vec<usize>,
    dist: Vec<u32>,
}

impl Pdb {
    fn eval(&self, state: &[usize]) -> u32 {
        let mut idx = 0usize;
        for (j, &r) in self.robots.iter().enumerate() {
            idx += state[r] * self.mult[j];
        }
        self.dist[idx]
    }
}

fn build_pdb(
    data: &RegionData,
    robots: &[RobotInfo],
    subset: &[usize],
) -> Result<Pdb, PuzzleError> {
    let m = subset.len();
    if m == 0 || m > 3 {
        Err("internal error: invalid PDB subset size")?;
    }
    let mut sizes = [1usize; 3];
    for j in 0..m {
        sizes[j] = data.comps[robots[subset[j]].comp].trans.len();
    }
    let mut mult = vec![1usize; m];
    for j in 1..m {
        mult[j] = mult[j - 1]
            .checked_mul(sizes[j - 1])
            .ok_or("PDB state space too large")?;
    }
    let total = mult[m - 1]
        .checked_mul(sizes[m - 1])
        .ok_or("PDB state space too large")?;
    if total > u32::MAX as usize {
        Err("PDB state space too large")?;
    }
    let mut dist = vec![u32::MAX; total];
    let mut queue: Vec<u32> = Vec::new();
    let mut goal_idx = 0usize;
    for j in 0..m {
        goal_idx += robots[subset[j]].goal * mult[j];
    }
    dist[goal_idx] = 0;
    queue.push(goal_idx as u32);

    let inv0 = &data.comps[robots[subset[0]].comp].inv;
    let inv1 = if m >= 2 {
        Some(&data.comps[robots[subset[1]].comp].inv)
    } else {
        None
    };
    let inv2 = if m >= 3 {
        Some(&data.comps[robots[subset[2]].comp].inv)
    } else {
        None
    };
    let s0 = sizes[0];
    let s1 = sizes[1];
    let s01 = s0 * s1;

    let mut head = 0usize;
    while head < queue.len() {
        let cur = queue[head] as usize;
        head += 1;
        let nd = dist[cur] + 1;
        let (p0, p1, p2) = match m {
            1 => (cur, 0usize, 0usize),
            2 => (cur % s0, cur / s0, 0usize),
            _ => {
                let tmp = cur / s0;
                (cur % s0, tmp % s1, tmp / s1)
            }
        };
        for dir in 0..4 {
            match m {
                1 => {
                    for &q0 in &inv0[p0][dir] {
                        let ni = q0;
                        if dist[ni] == u32::MAX {
                            dist[ni] = nd;
                            queue.push(ni as u32);
                        }
                    }
                }
                2 => {
                    let inv1 = inv1.unwrap();
                    for &q0 in &inv0[p0][dir] {
                        for &q1 in &inv1[p1][dir] {
                            let ni = q0 + q1 * s0;
                            if dist[ni] == u32::MAX {
                                dist[ni] = nd;
                                queue.push(ni as u32);
                            }
                        }
                    }
                }
                _ => {
                    let inv1 = inv1.unwrap();
                    let inv2 = inv2.unwrap();
                    for &q0 in &inv0[p0][dir] {
                        for &q1 in &inv1[p1][dir] {
                            for &q2 in &inv2[p2][dir] {
                                let ni = q0 + q1 * s0 + q2 * s01;
                                if dist[ni] == u32::MAX {
                                    dist[ni] = nd;
                                    queue.push(ni as u32);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(Pdb {
        robots: subset.to_vec(),
        mult,
        dist,
    })
}

#[derive(Eq, PartialEq)]
struct AStarNode {
    f: u64,
    g: u64,
    state: u64,
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f
            .cmp(&self.f)
            .then_with(|| self.g.cmp(&other.g))
            .then_with(|| other.state.cmp(&self.state))
    }
}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn solve_broadcast_independent(
    data: &RegionData,
    robots: &[RobotInfo],
) -> Result<u64, PuzzleError> {
    let k = robots.len();
    let sizes: Vec<usize> = robots
        .iter()
        .map(|r| data.comps[r.comp].trans.len())
        .collect();
    let mut mult = vec![1usize; k];
    for i in 1..k {
        mult[i] = mult[i - 1]
            .checked_mul(sizes[i - 1])
            .ok_or("state space too large")?;
    }
    let _total = mult[k - 1]
        .checked_mul(sizes[k - 1])
        .ok_or("state space too large")?;
    let start_pos: Vec<usize> = robots.iter().map(|r| r.start).collect();

    if k <= 3 {
        let subset: Vec<usize> = (0..k).collect();
        let pdb = build_pdb(data, robots, &subset)?;
        let ans = pdb.eval(&start_pos);
        if ans == u32::MAX {
            Err("no broadcast instruction sequence reaches all shelters")?;
        }
        return Ok(ans as u64);
    }

    // Build pattern databases for triples when feasible, otherwise pairs.
    let mut pdbs = Vec::new();
    let mut triples = Vec::new();
    let mut total_entries = 0usize;
    let mut triple_feasible = true;
    for a in 0..k {
        for b in a + 1..k {
            for c in b + 1..k {
                let p = sizes[a].saturating_mul(sizes[b]).saturating_mul(sizes[c]);
                if p > MAX_SINGLE_PDB || total_entries.saturating_add(p) > MAX_PDB_ENTRIES {
                    triple_feasible = false;
                }
                total_entries = total_entries.saturating_add(p);
                triples.push([a, b, c]);
            }
        }
    }
    if triple_feasible {
        for t in &triples {
            pdbs.push(build_pdb(data, robots, t)?);
        }
    } else {
        let mut pairs = Vec::new();
        let mut pair_total = 0usize;
        let mut pair_feasible = true;
        for a in 0..k {
            for b in a + 1..k {
                let p = sizes[a].saturating_mul(sizes[b]);
                if p > MAX_SINGLE_PDB || pair_total.saturating_add(p) > MAX_PDB_ENTRIES {
                    pair_feasible = false;
                }
                pair_total = pair_total.saturating_add(p);
                pairs.push([a, b]);
            }
        }
        if pair_feasible {
            for pair in &pairs {
                pdbs.push(build_pdb(data, robots, pair)?);
            }
        }
    }

    let heuristic = |state: &[usize]| -> u32 {
        let mut h = 0u32;
        for pdb in &pdbs {
            let v = pdb.eval(state);
            if v == u32::MAX {
                return u32::MAX;
            }
            if v > h {
                h = v;
            }
        }
        h
    };

    let goal_pos: Vec<usize> = robots.iter().map(|r| r.goal).collect();
    let start_id = encode_state(&start_pos, &mult);
    let goal_id = encode_state(&goal_pos, &mult);
    if start_id == goal_id {
        return Ok(0);
    }
    let h0 = heuristic(&start_pos);
    if h0 == u32::MAX {
        Err("no broadcast instruction sequence reaches all shelters")?;
    }
    let mut heap = BinaryHeap::new();
    let mut best: HashMap<u64, u64> = HashMap::new();
    best.insert(start_id, 0);
    heap.push(AStarNode {
        f: h0 as u64,
        g: 0,
        state: start_id,
    });
    let mut pos = vec![0usize; k];
    let mut next_pos = vec![0usize; k];
    while let Some(node) = heap.pop() {
        if best.get(&node.state).copied() != Some(node.g) {
            continue;
        }
        if node.state == goal_id {
            return Ok(node.g);
        }
        decode_state(node.state, &mult, &mut pos);
        for (dir, _) in DIRS.iter().enumerate() {
            let mut next_id = 0u64;
            for i in 0..k {
                let np = data.comps[robots[i].comp].trans[pos[i]][dir];
                next_pos[i] = np;
                next_id += np as u64 * mult[i] as u64;
            }
            let ng = node.g + 1;
            let better = match best.get(&next_id) {
                Some(&old) => ng < old,
                None => true,
            };
            if better {
                let h = heuristic(&next_pos);
                if h == u32::MAX {
                    continue;
                }
                best.insert(next_id, ng);
                heap.push(AStarNode {
                    f: ng + h as u64,
                    g: ng,
                    state: next_id,
                });
            }
        }
    }
    Err("no broadcast instruction sequence reaches all shelters")?
}

fn solve_broadcast_generic(data: &RegionData) -> Result<u64, PuzzleError> {
    let k = data.robots.len();
    let sizes: Vec<usize> = data
        .robots
        .iter()
        .map(|&(c, _)| data.comps[c].trans.len())
        .collect();
    let mut mult = vec![1usize; k];
    for i in 1..k {
        mult[i] = mult[i - 1]
            .checked_mul(sizes[i - 1])
            .ok_or("state space too large")?;
    }
    let _total = mult[k - 1]
        .checked_mul(sizes[k - 1])
        .ok_or("state space too large")?;
    let start_pos: Vec<usize> = data.robots.iter().map(|&(_, l)| l).collect();
    let start_id = encode_state(&start_pos, &mult);
    let mut visited = HashSet::new();
    visited.insert(start_id);
    let mut queue = VecDeque::new();
    queue.push_back((start_id, 0u64));
    let mut pos = vec![0usize; k];
    let mut next_pos = vec![0usize; k];
    while let Some((id, depth)) = queue.pop_front() {
        decode_state(id, &mult, &mut pos);
        let all_shelters = (0..k).all(|i| {
            let comp = &data.comps[data.robots[i].0];
            comp.is_shelter[pos[i]]
        });
        if all_shelters {
            return Ok(depth);
        }
        let occupied: Vec<usize> = (0..k)
            .map(|i| data.comps[data.robots[i].0].global[pos[i]])
            .collect();
        for dir in 0..4 {
            let mut moved = vec![false; k];
            for i in 0..k {
                let comp = &data.comps[data.robots[i].0];
                let np = comp.trans[pos[i]][dir];
                if np != pos[i] {
                    let target = comp.global[np];
                    let blocked = (0..k).any(|j| j != i && occupied[j] == target);
                    if !blocked {
                        next_pos[i] = np;
                        moved[i] = true;
                    } else {
                        next_pos[i] = pos[i];
                    }
                } else {
                    next_pos[i] = pos[i];
                }
            }
            let targets: Vec<usize> = (0..k)
                .map(|i| data.comps[data.robots[i].0].global[next_pos[i]])
                .collect();
            for i in 0..k {
                if moved[i] {
                    let t = targets[i];
                    let conflict = (0..k).any(|j| j != i && targets[j] == t);
                    if conflict {
                        next_pos[i] = pos[i];
                    }
                }
            }
            let nid = encode_state(&next_pos, &mult);
            if visited.insert(nid) {
                queue.push_back((nid, depth + 1));
            }
        }
    }
    Err("no broadcast instruction sequence reaches all shelters")?
}

fn part2_region(data: &RegionData) -> Result<u64, PuzzleError> {
    if can_use_independent_model(data) {
        let mut shelter_in_comp = vec![usize::MAX; data.comps.len()];
        for &(c, l) in &data.shelters {
            shelter_in_comp[c] = l;
        }
        let robots: Vec<RobotInfo> = data
            .robots
            .iter()
            .map(|&(c, l)| RobotInfo {
                comp: c,
                start: l,
                goal: shelter_in_comp[c],
            })
            .collect();
        solve_broadcast_independent(data, &robots)
    } else {
        solve_broadcast_generic(data)
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    let regions = parse_regions(input)?;
    let mut ans1: u128 = 1;
    let mut ans2: u128 = 1;
    for grid in &regions {
        let data = analyze_region(grid)?;
        let p1 = part1_region(&data)?;
        let p2 = part2_region(&data)?;
        ans1 = ans1
            .checked_mul(p1 as u128)
            .ok_or("part 1 result overflow")?;
        ans2 = ans2
            .checked_mul(p2 as u128)
            .ok_or("part 2 result overflow")?;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty_input() {
        assert!(solve(&[]).is_err());
    }

    #[test]
    fn invalid_grid() {
        assert!(solve(&["#@X", "#S#"]).is_err());
        assert!(solve(&["#@", "#S#"]).is_err());
        assert!(solve(&["#@#", "###"]).is_err());
    }
}
