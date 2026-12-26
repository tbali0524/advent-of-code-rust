//! [aoc](https://adventofcode.com/2021/day/19)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 19,
        title: "Beacon Scanner",
        solution: ("308", "12124"),
        example_solutions: vec![("79", "3621")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_COORD: i64 = 10_000;
const MAX_D: i64 = 2 * MAX_COORD;
const MAX_S: i64 = MAX_D * MAX_D;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Vector3D {
    p: [i64; 3],
}

impl Vector3D {
    fn new(p: [i64; 3]) -> Self {
        Self { p }
    }

    fn to_hash(self) -> i64 {
        (self.p[0] + MAX_COORD) * MAX_S + (self.p[1] + MAX_COORD) * MAX_D + (self.p[2] + MAX_COORD)
    }

    fn add(&self, b: &Vector3D) -> Self {
        Self::new([self.p[0] + b.p[0], self.p[1] + b.p[1], self.p[2] + b.p[2]])
    }

    fn subtract(&self, b: &Vector3D) -> Self {
        Self::new([self.p[0] - b.p[0], self.p[1] - b.p[1], self.p[2] - b.p[2]])
    }

    fn multiply_by_matrix(&self, m: &Matrix) -> Self {
        let mut p = [0i64; 3];
        for j in 0..3 {
            for k in 0..3 {
                p[j] += self.p[k] * m[k][j];
            }
        }
        Self::new(p)
    }

    fn manhattan(&self, b: &Vector3D) -> i64 {
        (self.p[0] - b.p[0]).abs() + (self.p[1] - b.p[1]).abs() + (self.p[2] - b.p[2]).abs()
    }

    fn from_hash(hash: i64) -> Self {
        let z = hash % MAX_D - MAX_COORD;
        let y = (hash / MAX_D) % MAX_D - MAX_COORD;
        let x = hash / MAX_S - MAX_COORD;
        Self::new([x, y, z])
    }
}

type Matrix = [[i64; 3]; 3];

fn matrix_multiply(a: &Matrix, b: &Matrix) -> Matrix {
    let mut m = [[0i64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                m[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    m
}

fn build_rotations() -> Vec<Matrix> {
    let single_x: [Matrix; 4] = [
        [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
        [[1, 0, 0], [0, 0, -1], [0, 1, 0]],
        [[1, 0, 0], [0, -1, 0], [0, 0, -1]],
        [[1, 0, 0], [0, 0, 1], [0, -1, 0]],
    ];
    let single_y: [Matrix; 4] = [
        [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
        [[0, 0, -1], [0, 1, 0], [1, 0, 0]],
        [[-1, 0, 0], [0, 1, 0], [0, 0, -1]],
        [[0, 0, 1], [0, 1, 0], [-1, 0, 0]],
    ];
    let single_z: [Matrix; 4] = [
        [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
        [[0, -1, 0], [1, 0, 0], [0, 0, 1]],
        [[-1, 0, 0], [0, -1, 0], [0, 0, 1]],
        [[0, 1, 0], [-1, 0, 0], [0, 0, 1]],
    ];
    let singles = [single_x, single_y, single_z];
    let mut rotations = Vec::with_capacity(24);
    let mut already_seen: HashSet<Matrix> = HashSet::new();
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                let product = matrix_multiply(
                    &matrix_multiply(&singles[0][i], &singles[1][j]),
                    &singles[2][k],
                );
                if already_seen.insert(product) {
                    rotations.push(product);
                }
            }
        }
    }
    rotations
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut scanners: Vec<Vec<Vector3D>> = Vec::new();
    for &line in input {
        if line.is_empty() {
            continue;
        }
        if line.starts_with("--- scanner ") {
            scanners.push(Vec::new());
            continue;
        }
        if scanners.is_empty() {
            return Err("Invalid input".into());
        }
        let parts = line.split(',').collect::<Vec<_>>();
        if parts.len() != 3 {
            return Err("Invalid input".into());
        }
        let mut p = [0i64; 3];
        for (idx, part) in parts.iter().enumerate() {
            p[idx] = part
                .parse::<i64>()
                .map_err(|_| "Invalid input".to_string())?;
        }
        let scanner = scanners.last_mut().expect("scanner list is not empty");
        scanner.push(Vector3D::new(p));
    }
    if scanners.is_empty() {
        return Err("Invalid input".into());
    }
    let max_scanners = scanners.len();

    // ---------- Part 1
    let rotations = build_rotations();
    let rot_count = rotations.len();
    let mut rot_scanners: Vec<Vec<Vec<Vector3D>>> = Vec::with_capacity(max_scanners);
    for scanner in &scanners {
        let mut per_rotation = Vec::with_capacity(rot_count);
        for rot_matrix in &rotations {
            let rotated = scanner
                .iter()
                .map(|beacon| beacon.multiply_by_matrix(rot_matrix))
                .collect::<Vec<_>>();
            per_rotation.push(rotated);
        }
        rot_scanners.push(per_rotation);
    }

    let mut found_scanner = vec![false; max_scanners];
    let mut scanner_positions = vec![Vector3D::new([0, 0, 0]); max_scanners];
    let mut scanner_rotations = vec![0usize; max_scanners];
    found_scanner[0] = true;
    scanner_rotations[0] = 0;
    let mut already_seen: HashSet<i64> = HashSet::new();
    for beacon in &scanners[0] {
        already_seen.insert(beacon.to_hash());
    }
    let mut found_count = 1usize;
    while found_count != max_scanners {
        let previous_found_count = found_count;
        for id1 in 0..max_scanners {
            if !found_scanner[id1] {
                continue;
            }
            let scanner1 = &rot_scanners[id1][scanner_rotations[id1]];
            for id2 in 0..max_scanners {
                if found_scanner[id2] || id1 == id2 {
                    continue;
                }
                for (id_rot, rotated_scanner2) in rot_scanners[id2].iter().enumerate() {
                    let mut count_deltas: HashMap<i64, usize> = HashMap::new();
                    for beacon1 in scanner1 {
                        for beacon2 in rotated_scanner2 {
                            let hash = beacon1.subtract(beacon2).to_hash();
                            *count_deltas.entry(hash).or_insert(0) += 1;
                        }
                    }
                    let mut max_hash = 0i64;
                    let mut max_count = 0usize;
                    for (&hash, &count) in &count_deltas {
                        if count > max_count {
                            max_count = count;
                            max_hash = hash;
                        }
                    }
                    if max_count < 12 {
                        continue;
                    }
                    let delta = Vector3D::from_hash(max_hash).add(&scanner_positions[id1]);
                    found_scanner[id2] = true;
                    found_count += 1;
                    scanner_positions[id2] = delta;
                    scanner_rotations[id2] = id_rot;
                    for beacon2 in rotated_scanner2 {
                        let moved = beacon2.add(&delta);
                        already_seen.insert(moved.to_hash());
                    }
                    break;
                }
            }
        }
        if found_count == previous_found_count {
            return Err("Invalid input".into());
        }
    }
    let ans1 = already_seen.len();

    // ---------- Part 2
    let mut ans2 = 0i64;
    for id1 in 0..max_scanners {
        for id2 in 0..max_scanners {
            if id1 == id2 {
                continue;
            }
            let distance = scanner_positions[id1].manhattan(&scanner_positions[id2]);
            if distance > ans2 {
                ans2 = distance;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[""], solve, "Invalid input");
    }

    #[test]
    fn invalid_beacon_columns() {
        test_invalid_msg(&["--- scanner 0 ---", "1,2"], solve, "Invalid input");
    }

    #[test]
    fn invalid_beacon_coordinate() {
        test_invalid_msg(&["--- scanner 0 ---", "1,a,3"], solve, "Invalid input");
    }

    #[test]
    fn invalid_beacon_without_scanner() {
        test_invalid_msg(&["1,2,3"], solve, "Invalid input");
    }
}
