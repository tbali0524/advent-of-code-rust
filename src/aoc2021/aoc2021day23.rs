//! [aoc](https://adventofcode.com/2021/day/23)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 23,
        title: "Amphipod",
        solution: ("10411", "46721"),
        example_solutions: vec![("12521", "44169")],
        solve_method: SolveMethod::AITranslated,
    }
}

const HALLWAY_Y: usize = 1;
const BITS_PER_CELL: usize = 3;
const MASK_CELL: u64 = (1 << BITS_PER_CELL) - 1;
const COSTS: [i64; 5] = [0, 1, 10, 100, 1000];

const TARGET_INPUT_BASE: [&str; 5] = [
    "#############",
    "#...........#",
    "###A#B#C#D###",
    "  #A#B#C#D#",
    "  #########",
];
const ID2POS_BASE: [(usize, usize); 15] = [
    (3, 2),
    (3, 3),
    (5, 2),
    (5, 3),
    (7, 2),
    (7, 3),
    (9, 2),
    (9, 3),
    (1, 1),
    (2, 1),
    (4, 1),
    (6, 1),
    (8, 1),
    (10, 1),
    (11, 1),
];

const TARGET_INPUT_EXTENDED: [&str; 7] = [
    "#############",
    "#...........#",
    "###A#B#C#D###",
    "  #A#B#C#D#",
    "  #A#B#C#D#",
    "  #A#B#C#D#",
    "  #########",
];
const EXTRA_INPUT: [&str; 2] = ["  #D#C#B#A#", "  #D#B#A#C#"];
const ID2POS_EXTENDED: [(usize, usize); 23] = [
    (3, 2),
    (3, 3),
    (3, 4),
    (3, 5),
    (5, 2),
    (5, 3),
    (5, 4),
    (5, 5),
    (7, 2),
    (7, 3),
    (7, 4),
    (7, 5),
    (9, 2),
    (9, 3),
    (9, 4),
    (9, 5),
    (1, 1),
    (2, 1),
    (4, 1),
    (6, 1),
    (8, 1),
    (10, 1),
    (11, 1),
];

struct Burrow {
    input_lines: usize,
    max_cells: usize,
    max_rooms: usize,
    id2pos: Vec<(usize, usize)>,
    distances: Vec<Vec<Option<usize>>>,
    route_mask_rooms: Vec<Vec<u64>>,
    route_mask_hallways: Vec<Vec<u64>>,
    target_state_room: u64,
    target_state_hallway: u64,
}

impl Burrow {
    fn new_base() -> Result<Self, String> {
        Self::new(5, 15, 8, &ID2POS_BASE, &TARGET_INPUT_BASE)
    }

    fn new_extended() -> Result<Self, String> {
        Self::new(7, 23, 16, &ID2POS_EXTENDED, &TARGET_INPUT_EXTENDED)
    }

    fn new(
        input_lines: usize,
        max_cells: usize,
        max_rooms: usize,
        id2pos: &[(usize, usize)],
        target_input: &[&str],
    ) -> Result<Self, String> {
        let max_y = id2pos.iter().map(|&(_, y)| y).max().unwrap_or(0);
        let mut pos2id: Vec<Vec<Option<usize>>> = vec![vec![None; 13]; max_y + 1];
        for (id, &(x, y)) in id2pos.iter().enumerate() {
            if y >= pos2id.len() || x >= pos2id[y].len() {
                return Err("Invalid input".to_string());
            }
            pos2id[y][x] = Some(id);
        }
        let mut distances = vec![vec![None; max_cells]; max_cells];
        let mut route_mask_rooms = vec![vec![0u64; max_cells]; max_cells];
        let mut route_mask_hallways = vec![vec![0u64; max_cells]; max_cells];
        for (from_id, &(from_x, from_y)) in id2pos.iter().enumerate() {
            for (to_id, &(to_x, to_y)) in id2pos.iter().enumerate().skip(from_id + 1) {
                if from_y == HALLWAY_Y && to_y == HALLWAY_Y {
                    continue;
                }
                if from_x == to_x {
                    continue;
                }
                let mut distance = 0usize;
                let min_x = from_x.min(to_x);
                let max_x = from_x.max(to_x);
                let mut route: Vec<(usize, usize)> = Vec::new();
                for y in HALLWAY_Y..from_y {
                    route.push((from_x, y));
                    distance += 1;
                }
                for x in (min_x + 1)..max_x {
                    route.push((x, HALLWAY_Y));
                    distance += 1;
                }
                for y in HALLWAY_Y..to_y {
                    route.push((to_x, y));
                    distance += 1;
                }
                distance += 1;
                distances[from_id][to_id] = Some(distance);
                distances[to_id][from_id] = Some(distance);
                let mut route_mask_room = 0u64;
                let mut route_mask_hallway = 0u64;
                for (x, y) in route {
                    if let Some(id) = pos2id[y][x] {
                        if id < max_rooms {
                            route_mask_room |= MASK_CELL << (id * BITS_PER_CELL);
                        } else {
                            route_mask_hallway |= MASK_CELL << ((id - max_rooms) * BITS_PER_CELL);
                        }
                    }
                }
                route_mask_rooms[from_id][to_id] = route_mask_room;
                route_mask_rooms[to_id][from_id] = route_mask_room;
                route_mask_hallways[from_id][to_id] = route_mask_hallway;
                route_mask_hallways[to_id][from_id] = route_mask_hallway;
            }
        }
        let mut burrow = Self {
            input_lines,
            max_cells,
            max_rooms,
            id2pos: id2pos.to_vec(),
            distances,
            route_mask_rooms,
            route_mask_hallways,
            target_state_room: 0,
            target_state_hallway: 0,
        };
        let (target_room, target_hallway) = burrow.parse_input(target_input)?;
        burrow.target_state_room = target_room;
        burrow.target_state_hallway = target_hallway;
        Ok(burrow)
    }

    fn parse_input(&self, lines: &[&str]) -> Result<(u64, u64), String> {
        if lines.len() != self.input_lines {
            return Err("Invalid input".to_string());
        }
        if lines[0] != "#############"
            || lines[1] != "#...........#"
            || lines[2].len() != 13
            || lines[self.input_lines - 1] != "  #########"
        {
            return Err("Invalid input".to_string());
        }
        let line2 = lines[2].as_bytes();
        if line2[4] != b'#' || line2[6] != b'#' || line2[8] != b'#' {
            return Err("Invalid input".to_string());
        }
        if lines[3].len() < 11 {
            return Err("Invalid input".to_string());
        }
        let line3 = lines[3].as_bytes();
        if line3[4] != b'#' || line3[6] != b'#' || line2[8] != b'#' {
            return Err("Invalid input".to_string());
        }
        let mut state_room = 0u64;
        let mut state_hallway = 0u64;
        for (id, &(x, y)) in self.id2pos.iter().enumerate() {
            let ch = *lines[y]
                .as_bytes()
                .get(x)
                .ok_or_else(|| "Invalid input".to_string())?;
            let amphipod = match ch {
                b'.' => 0u64,
                b'A' => 1,
                b'B' => 2,
                b'C' => 3,
                b'D' => 4,
                _ => return Err("Invalid input".to_string()),
            };
            if id < self.max_rooms {
                state_room |= amphipod << (id * BITS_PER_CELL);
            } else {
                state_hallway |= amphipod << ((id - self.max_rooms) * BITS_PER_CELL);
            }
        }
        Ok((state_room, state_hallway))
    }

    fn get_cell(&self, id: usize, state_room: u64, state_hallway: u64) -> u64 {
        if id < self.max_rooms {
            (state_room >> (id * BITS_PER_CELL)) & MASK_CELL
        } else {
            (state_hallway >> ((id - self.max_rooms) * BITS_PER_CELL)) & MASK_CELL
        }
    }

    fn all_moves(&self, state_room: u64, state_hallway: u64) -> Vec<(u64, u64, i64)> {
        let mut moves = Vec::new();
        for id in 0..self.max_cells {
            let amphipod = self.get_cell(id, state_room, state_hallway);
            if amphipod == 0 {
                continue;
            }
            for to_id in 0..self.max_cells {
                let Some(distance) = self.distances[id][to_id] else {
                    continue;
                };
                let to_cell = self.get_cell(to_id, state_room, state_hallway);
                if to_cell != 0 {
                    continue;
                }
                if state_room & self.route_mask_rooms[id][to_id] != 0 {
                    continue;
                }
                if state_hallway & self.route_mask_hallways[id][to_id] != 0 {
                    continue;
                }
                if to_id < self.max_rooms {
                    let rooms_per_type = self.max_rooms / 4;
                    let room_type = to_id / rooms_per_type + 1;
                    if room_type as u64 != amphipod {
                        continue;
                    }
                    let mut is_ok = true;
                    let end = room_type * rooms_per_type;
                    for i in (to_id + 1)..end {
                        let other_cell = self.get_cell(i, state_room, state_hallway);
                        if other_cell != amphipod {
                            is_ok = false;
                            break;
                        }
                    }
                    if !is_ok {
                        continue;
                    }
                }
                let (mut new_state_room, mut new_state_hallway) = if id < self.max_rooms {
                    (
                        state_room & !(MASK_CELL << (id * BITS_PER_CELL)),
                        state_hallway,
                    )
                } else {
                    (
                        state_room,
                        state_hallway & !(MASK_CELL << ((id - self.max_rooms) * BITS_PER_CELL)),
                    )
                };
                if to_id < self.max_rooms {
                    new_state_room |= amphipod << (to_id * BITS_PER_CELL);
                } else {
                    new_state_hallway |= amphipod << ((to_id - self.max_rooms) * BITS_PER_CELL);
                }
                let cost = distance as i64 * COSTS[amphipod as usize];
                moves.push((new_state_room, new_state_hallway, cost));
            }
        }
        moves
    }
}

fn solve_part(burrow: &Burrow, start_state_room: u64, start_state_hallway: u64) -> i64 {
    let mut best_costs: HashMap<(u64, u64), i64> = HashMap::new();
    best_costs.insert((start_state_room, start_state_hallway), 0);
    let mut pq: BinaryHeap<Reverse<(i64, u64, u64)>> = BinaryHeap::new();
    pq.push(Reverse((0, start_state_room, start_state_hallway)));
    while let Some(Reverse((total_cost, state_room, state_hallway))) = pq.pop() {
        let best = best_costs
            .get(&(state_room, state_hallway))
            .copied()
            .unwrap_or(i64::MAX);
        if best != total_cost {
            continue;
        }
        if state_room == burrow.target_state_room && state_hallway == burrow.target_state_hallway {
            return total_cost;
        }
        for (new_state_room, new_state_hallway, cost_move) in
            burrow.all_moves(state_room, state_hallway)
        {
            let new_cost = total_cost + cost_move;
            let best_new = best_costs
                .get(&(new_state_room, new_state_hallway))
                .copied()
                .unwrap_or(i64::MAX);
            if best_new <= new_cost {
                continue;
            }
            best_costs.insert((new_state_room, new_state_hallway), new_cost);
            pq.push(Reverse((new_cost, new_state_room, new_state_hallway)));
        }
    }
    0
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Part 1
    let burrow = Burrow::new_base()?;
    let (start_state_room, start_state_hallway) = burrow.parse_input(input)?;
    let ans1 = solve_part(&burrow, start_state_room, start_state_hallway);
    // ---------- Part 2
    let extended_input = [
        input[0],
        input[1],
        input[2],
        EXTRA_INPUT[0],
        EXTRA_INPUT[1],
        input[3],
        input[4],
    ];
    let burrow_extended = Burrow::new_extended()?;
    let (start_state_room, start_state_hallway) = burrow_extended.parse_input(&extended_input)?;
    let ans2 = solve_part(&burrow_extended, start_state_room, start_state_hallway);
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
    fn invalid_line_count() {
        test_invalid_msg(&["#############"], solve, "Invalid input");
    }

    #[test]
    fn invalid_amphipod_char() {
        test_invalid_msg(
            &[
                "#############",
                "#...........#",
                "###B#C#B#D###",
                "  #X#D#C#A#",
                "  #########",
            ],
            solve,
            "Invalid input",
        );
    }

    #[test]
    fn invalid_wall_row() {
        test_invalid_msg(
            &[
                "#############",
                "#...........#",
                "###B#C#B#D##",
                "  #A#D#C#A#",
                "  #########",
            ],
            solve,
            "Invalid input",
        );
    }
}
