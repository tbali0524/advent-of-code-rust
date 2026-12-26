//! [aoc](https://adventofcode.com/2026/day/6)

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

type Coordinate = (isize, isize);
type Coordinates = HashMap<usize, Coordinate>;

const TARGET_ID: usize = 2026;
const ACTUAL_ANCHORS: [Coordinate; 3] = [(47, 30), (29, 59), (56, 35)];
const EXAMPLE_ANCHORS: [Coordinate; 3] = [(11, 20), (10, 22), (12, 20)];

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 6,
        title: "Obscured Airfield",
        solution: ("215", "37,52"),
        example_solutions: vec![("6", "12,22")],
        solve_method: SolveMethod::AISolved,
    }
}

fn parse_id(token: &str) -> Result<usize, PuzzleError> {
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_digit()) {
        Err(format!("expected a light ID, found `{token}`"))?;
    }
    token
        .parse::<usize>()
        .map_err(|_| format!("invalid light ID `{token}`").into())
}

fn parse_graph(input: PuzzleInput) -> Result<BTreeMap<usize, BTreeSet<usize>>, PuzzleError> {
    if input.is_empty() {
        Err("input must contain at least one line")?;
    }
    let mut adjacency = BTreeMap::<usize, BTreeSet<usize>>::new();
    for (line_index, raw_line) in input.iter().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            Err(format!("input line {} must not be empty", line_index + 1))?;
        }
        let (left, right) = line
            .split_once('-')
            .ok_or_else(|| format!("input line {} must contain `-`", line_index + 1))?;
        let from = parse_id(left)?;
        adjacency.entry(from).or_default();
        for token in right.split(',') {
            let to = parse_id(token)?;
            if from == to {
                Err("a light cannot be connected to itself")?;
            }
            adjacency.entry(to).or_default();
            adjacency.entry(from).or_default().insert(to);
            adjacency.entry(to).or_default().insert(from);
        }
    }
    Ok(adjacency)
}

fn walk_boundary_side(
    adjacency: &BTreeMap<usize, BTreeSet<usize>>,
    degree: &HashMap<usize, usize>,
    start: usize,
    first: usize,
) -> Result<Vec<usize>, PuzzleError> {
    let mut path = vec![start, first];
    let mut previous = start;
    let mut current = first;
    while degree[&current] != 2 {
        if path.len() > adjacency.len() {
            Err("wire graph boundary is not a closed square")?;
        }
        let next = adjacency[&current]
            .iter()
            .filter(|&&neighbor| neighbor != previous)
            .min_by_key(|&&neighbor| (degree[&neighbor], neighbor))
            .copied()
            .ok_or("wire graph contains a dead end")?;
        if path.contains(&next) {
            Err("wire graph boundary does not end at an adjacent corner")?;
        }
        path.push(next);
        previous = current;
        current = next;
    }
    if current == start {
        Err("wire graph boundary does not end at an adjacent corner")?;
    }
    Ok(path)
}

fn bfs_distances(
    adjacency: &BTreeMap<usize, BTreeSet<usize>>,
    start: usize,
) -> HashMap<usize, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();
    distances.insert(start, 0usize);
    queue.push_back(start);
    while let Some(current) = queue.pop_front() {
        let next_distance = distances[&current] + 1;
        for &neighbor in &adjacency[&current] {
            if let std::collections::hash_map::Entry::Vacant(e) = distances.entry(neighbor) {
                e.insert(next_distance);
                queue.push_back(neighbor);
            }
        }
    }
    distances
}

fn reconstruct_grid(
    adjacency: &BTreeMap<usize, BTreeSet<usize>>,
) -> Result<(usize, Coordinates), PuzzleError> {
    let degree = adjacency
        .iter()
        .map(|(&light, neighbors)| (light, neighbors.len()))
        .collect::<HashMap<_, _>>();
    if degree.values().any(|&d| !(2..=4).contains(&d)) {
        Err("every light must have between 2 and 4 connections")?;
    }
    let corners = degree
        .iter()
        .filter_map(|(&light, &d)| (d == 2).then_some(light))
        .collect::<BTreeSet<_>>();
    if corners.len() != 4 {
        Err("wire graph must have exactly four corner lights")?;
    }

    let corner = *corners.first().ok_or("wire graph must have corners")?;
    let corner_neighbors = adjacency[&corner].iter().copied().collect::<Vec<_>>();
    if corner_neighbors.len() != 2 {
        Err("corner light must have two connections")?;
    }

    let side_a = walk_boundary_side(adjacency, &degree, corner, corner_neighbors[0])?;
    let side_b = walk_boundary_side(adjacency, &degree, corner, corner_neighbors[1])?;
    let size = side_a.len();
    if side_b.len() != size {
        Err("wire graph must form a square grid")?;
    }
    if size < 3 || size % 2 == 0 {
        Err("wire graph must form an odd-sized square grid with a middle light")?;
    }
    if adjacency.len() != size * size {
        Err("wire graph must form a full square grid")?;
    }

    let adjacent_corner = *side_a.last().ok_or("wire graph must have corners")?;
    let dist_from_corner = bfs_distances(adjacency, corner);
    let dist_from_adjacent_corner = bfs_distances(adjacency, adjacent_corner);
    let max_coordinate = (size - 1) as isize;

    let mut coordinates = HashMap::with_capacity(adjacency.len());
    let mut grid = HashMap::with_capacity(adjacency.len());
    for &light in adjacency.keys() {
        let dc = *dist_from_corner
            .get(&light)
            .ok_or("wire graph must be connected")? as isize;
        let db = *dist_from_adjacent_corner
            .get(&light)
            .ok_or("wire graph must be connected")? as isize;
        let doubled_x = dc + max_coordinate - db;
        if doubled_x < 0 || doubled_x % 2 != 0 {
            Err("wire graph must form a square grid")?;
        }
        let x = doubled_x / 2;
        let y = dc - x;
        if !(0..=max_coordinate).contains(&x) || !(0..=max_coordinate).contains(&y) {
            Err("wire graph coordinates are out of bounds")?;
        }
        if grid.insert((x, y), light).is_some() {
            Err("wire graph folds onto itself")?;
        }
        coordinates.insert(light, (x, y));
    }
    if grid.len() != size * size {
        Err("wire graph must form a full square grid")?;
    }

    for (&light, &(x, y)) in &coordinates {
        let mut expected_neighbors = BTreeSet::new();
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some(&neighbor) = grid.get(&(x + dx, y + dy)) {
                expected_neighbors.insert(neighbor);
            }
        }
        if adjacency[&light] != expected_neighbors {
            Err("wire graph must contain exactly the orthogonal grid connections")?;
        }
    }

    Ok((size, coordinates))
}

fn apply_dihedral(dx: isize, dy: isize, variant: usize) -> (isize, isize) {
    match variant {
        0 => (dx, dy),
        1 => (-dx, dy),
        2 => (dx, -dy),
        3 => (-dx, -dy),
        4 => (dy, dx),
        5 => (-dy, dx),
        6 => (dy, -dx),
        7 => (-dy, -dx),
        _ => unreachable!("there are only 8 dihedral transformations"),
    }
}

fn oriented_coordinates(coordinates: &Coordinates) -> Result<String, PuzzleError> {
    // The statement gives the anchor coordinates for the real input. Its small
    // example uses smaller anchor coordinates and asks for light 7 instead.
    let (anchors, target_id) = if coordinates.contains_key(&TARGET_ID) {
        (ACTUAL_ANCHORS, TARGET_ID)
    } else {
        (EXAMPLE_ANCHORS, 7)
    };
    let anchor_coords = [1usize, 2, 3]
        .into_iter()
        .map(|id| {
            coordinates
                .get(&id)
                .copied()
                .ok_or_else(|| format!("missing anchor light ID {id}").into())
        })
        .collect::<Result<Vec<_>, PuzzleError>>()?;
    let target_coord = coordinates
        .get(&target_id)
        .copied()
        .ok_or_else(|| format!("missing target light ID {target_id}"))?;

    let d21 = (
        anchor_coords[1].0 - anchor_coords[0].0,
        anchor_coords[1].1 - anchor_coords[0].1,
    );
    let d31 = (
        anchor_coords[2].0 - anchor_coords[0].0,
        anchor_coords[2].1 - anchor_coords[0].1,
    );
    let target_d21 = (anchors[1].0 - anchors[0].0, anchors[1].1 - anchors[0].1);
    let target_d31 = (anchors[2].0 - anchors[0].0, anchors[2].1 - anchors[0].1);

    let matching_variants = (0..8)
        .filter(|&variant| {
            apply_dihedral(d21.0, d21.1, variant) == target_d21
                && apply_dihedral(d31.0, d31.1, variant) == target_d31
        })
        .collect::<Vec<_>>();
    let variant = match matching_variants.as_slice() {
        [variant] => *variant,
        [] => Err("anchor lights 1, 2, and 3 cannot be matched to the required coordinates")?,
        _ => Err("anchor lights 1, 2, and 3 determine more than one orientation")?,
    };

    let relative_target = (
        target_coord.0 - anchor_coords[0].0,
        target_coord.1 - anchor_coords[0].1,
    );
    let transformed_target = apply_dihedral(relative_target.0, relative_target.1, variant);
    let answer = (
        anchors[0].0 + transformed_target.0,
        anchors[0].1 + transformed_target.1,
    );
    Ok(format!("{},{}", answer.0, answer.1))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let adjacency = parse_graph(input)?;
    let (size, coordinates) = reconstruct_grid(&adjacency)?;
    // ---------- Part 1
    let middle = (size / 2) as isize;
    let ans1 = coordinates
        .iter()
        .find_map(|(&light, &coord)| (coord == (middle, middle)).then_some(light))
        .ok_or("middle light is missing")?;
    // ---------- Part 2
    let ans2 = oriented_coordinates(&coordinates)?;

    Ok((ans1.to_string(), ans2))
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
        test_invalid_msg(&[], solve, "input must contain at least one line");
    }

    #[test]
    fn invalid_line() {
        test_invalid_msg(&["1-2", "3"], solve, "must contain `-`");
    }

    #[test]
    fn invalid_self_loop() {
        test_invalid_msg(&["1-1"], solve, "cannot be connected to itself");
    }

    #[test]
    fn invalid_non_grid() {
        test_invalid_msg(
            &["1-2", "2-3", "3-4", "4-5", "5-6", "6-7", "7-8", "8-1"],
            solve,
            "must have exactly four corner lights",
        );
    }
}
