//! [aoc](https://adventofcode.com/2021/day/12)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{BTreeMap, BTreeSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 12,
        title: "Passage Pathing",
        solution: ("3779", "96988"),
        example_solutions: vec![("10", "36"), ("19", "103"), ("226", "3509")],
        solve_method: SolveMethod::AITranslated,
    }
}

struct CaveSystem {
    neighbors: Vec<Vec<usize>>,
    big_cave: Vec<bool>,
    start: usize,
    end: usize,
}

impl CaveSystem {
    fn count_routes_part1(&self, node: usize, visited: &mut [bool]) -> u64 {
        if node == self.end {
            return 1;
        }
        let mut ans = 0;
        for &next in &self.neighbors[node] {
            if !self.big_cave[next] && visited[next] {
                continue;
            }
            let was_visited = visited[next];
            visited[next] = true;
            ans += self.count_routes_part1(next, visited);
            visited[next] = was_visited;
        }
        ans
    }

    fn count_routes_part2(&self, node: usize, visited: &mut [bool], used_double: bool) -> u64 {
        if node == self.end {
            return 1;
        }
        let mut ans = 0;
        for &next in &self.neighbors[node] {
            if next == self.start {
                continue;
            }
            let mut next_used_double = used_double;
            if !self.big_cave[next] && visited[next] {
                if used_double {
                    continue;
                }
                next_used_double = true;
            }
            let was_visited = visited[next];
            visited[next] = true;
            ans += self.count_routes_part2(next, visited, next_used_double);
            visited[next] = was_visited;
        }
        ans
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut edges = Vec::new();
    let mut cave_names = BTreeSet::new();
    for (idx, line) in input.iter().enumerate() {
        let caves = line.split('-').collect::<Vec<_>>();
        if caves.len() != 2 || caves[0].is_empty() || caves[1].is_empty() {
            Err(format!("invalid input at line {}", idx + 1))?;
        }
        edges.push((caves[0].to_string(), caves[1].to_string()));
        cave_names.insert(caves[0].to_string());
        cave_names.insert(caves[1].to_string());
    }
    let names = cave_names.into_iter().collect::<Vec<_>>();
    let name_to_idx = names
        .iter()
        .enumerate()
        .map(|(idx, name)| (name.clone(), idx))
        .collect::<BTreeMap<_, _>>();
    let start = *name_to_idx
        .get("start")
        .ok_or("invalid input: missing start cave")?;
    let end = *name_to_idx
        .get("end")
        .ok_or("invalid input: missing end cave")?;
    let big_cave = names
        .iter()
        .map(|name| !name.chars().any(|c| c.is_ascii_lowercase()))
        .collect::<Vec<_>>();
    let mut adjacency_sets = vec![BTreeSet::new(); names.len()];
    for (a, b) in &edges {
        let a_idx = name_to_idx[a];
        let b_idx = name_to_idx[b];
        adjacency_sets[a_idx].insert(b_idx);
        adjacency_sets[b_idx].insert(a_idx);
    }
    let neighbors = adjacency_sets
        .into_iter()
        .map(|set| set.into_iter().collect::<Vec<_>>())
        .collect();
    let cave_system = CaveSystem {
        neighbors,
        big_cave,
        start,
        end,
    };
    // ---------- Part 1 + Part 2
    let mut visited = vec![false; cave_system.neighbors.len()];
    visited[start] = true;
    let ans1 = cave_system.count_routes_part1(start, &mut visited);
    let mut visited = vec![false; cave_system.neighbors.len()];
    visited[start] = true;
    let ans2 = cave_system.count_routes_part2(start, &mut visited, false);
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
    fn invalid_edge_format() {
        test_invalid_msg(&["start-end-extra"], solve, "invalid input");
    }

    #[test]
    fn invalid_missing_start() {
        test_invalid_msg(&["a-end"], solve, "missing start cave");
    }

    #[test]
    fn invalid_missing_end() {
        test_invalid_msg(&["start-a"], solve, "missing end cave");
    }
}
