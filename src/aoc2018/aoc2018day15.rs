//! [aoc](https://adventofcode.com/2018/day/15)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 15,
        title: "Beverage Bandits",
        solution: ("207542", "64688"),
        example_solutions: vec![
            ("27730", "4988"),
            ("36334", "0"),
            ("39514", "31284"),
            ("27755", "3478"),
            ("28944", "6474"),
            ("18740", "1140"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

const START_HP: i32 = 200;
const ATTACK: i32 = 3;
const ELF: usize = 0;
const GOBLIN: usize = 1;
const EMPTY: u8 = b'.';
// Neighbor order is reading order: up, left, right, down.
const DELTAS: [(isize, isize); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

#[derive(Clone)]
struct Creature {
    id: usize,
    kind: usize,
    x: usize,
    y: usize,
    hp: i32,
}

fn is_adjacent(x: usize, y: usize, other: &Creature) -> bool {
    (x == other.x && y.abs_diff(other.y) == 1) || (y == other.y && x.abs_diff(other.x) == 1)
}

fn simulate(
    start_grid: &[Vec<u8>],
    start_creatures: &[Creature],
    elf_attack: i32,
) -> (usize, i64, usize) {
    let max_y = start_grid.len();
    let max_x = start_grid[0].len();
    let mut grid = start_grid.to_vec();
    let mut creatures = start_creatures.to_vec();
    let mut turn = 0usize;
    let mut elves_died = 0usize;
    let survivors: Vec<usize>;
    'outer: loop {
        // Eliminate killed creatures and recompute both sides.
        let mut alive: Vec<usize> = creatures
            .iter()
            .filter(|creature| creature.hp > 0)
            .map(|creature| creature.id)
            .collect();
        let mut sides = [Vec::new(), Vec::new()];
        for &id in &alive {
            sides[creatures[id].kind].push(id);
        }
        // Turn order is the reading order at the start of the round.
        alive.sort_by_key(|&id| (creatures[id].y, creatures[id].x));
        for &attacker_id in &alive {
            if creatures[attacker_id].hp == 0 {
                continue;
            }
            let attacker_kind = creatures[attacker_id].kind;
            // Check winning condition.
            if sides[1 - attacker_kind].is_empty() {
                survivors = sides[attacker_kind].clone();
                break 'outer;
            }
            let ax = creatures[attacker_id].x;
            let ay = creatures[attacker_id].y;
            let mut in_range: Vec<usize> = sides[1 - attacker_kind]
                .iter()
                .copied()
                .filter(|&id| is_adjacent(ax, ay, &creatures[id]))
                .collect();
            if in_range.is_empty() {
                // BFS for the nearest in-range square; ties by reading order.
                let cell_count = max_x * max_y;
                let start = ay * max_x + ax;
                let mut visited = vec![false; cell_count];
                let mut prev = vec![usize::MAX; cell_count];
                visited[start] = true;
                let mut queue: Vec<(usize, usize)> = vec![(start, 0)];
                let mut head = 0usize;
                let mut best_dist = usize::MAX;
                let mut best_target: Option<usize> = None;
                while head < queue.len() {
                    let (idx, step) = queue[head];
                    head += 1;
                    if step >= best_dist {
                        break;
                    }
                    let x = idx % max_x;
                    let y = idx / max_x;
                    for (dx, dy) in DELTAS {
                        let nx_i = x as isize + dx;
                        let ny_i = y as isize + dy;
                        if nx_i < 0 || ny_i < 0 {
                            continue;
                        }
                        let nx = nx_i as usize;
                        let ny = ny_i as usize;
                        if nx >= max_x || ny >= max_y {
                            continue;
                        }
                        if grid[ny][nx] != EMPTY {
                            continue;
                        }
                        let nidx = ny * max_x + nx;
                        if visited[nidx] {
                            continue;
                        }
                        let next_dist = step + 1;
                        let is_target = sides[1 - attacker_kind]
                            .iter()
                            .any(|&id| is_adjacent(nx, ny, &creatures[id]));
                        if is_target {
                            if next_dist < best_dist {
                                best_dist = next_dist;
                                best_target = Some(nidx);
                            } else if next_dist == best_dist
                                && best_target.is_none_or(|target| nidx < target)
                            {
                                best_target = Some(nidx);
                            }
                        }
                        visited[nidx] = true;
                        prev[nidx] = idx;
                        queue.push((nidx, next_dist));
                    }
                }
                if let Some(target) = best_target {
                    let mut first_step = target;
                    while prev[first_step] != start {
                        first_step = prev[first_step];
                    }
                    let nx = first_step % max_x;
                    let ny = first_step / max_x;
                    grid[ay][ax] = EMPTY;
                    creatures[attacker_id].x = nx;
                    creatures[attacker_id].y = ny;
                    grid[ny][nx] = if attacker_kind == ELF { b'E' } else { b'G' };
                }
                let ax = creatures[attacker_id].x;
                let ay = creatures[attacker_id].y;
                in_range = sides[1 - attacker_kind]
                    .iter()
                    .copied()
                    .filter(|&id| is_adjacent(ax, ay, &creatures[id]))
                    .collect();
            }
            if in_range.is_empty() {
                continue;
            }
            // Select attack target: lowest HP, then reading order.
            let defender_id = *in_range
                .iter()
                .min_by_key(|&&id| {
                    let creature = &creatures[id];
                    (creature.hp, creature.y, creature.x)
                })
                .unwrap();
            let damage = if attacker_kind == ELF {
                elf_attack
            } else {
                ATTACK
            };
            creatures[defender_id].hp = (creatures[defender_id].hp - damage).max(0);
            if creatures[defender_id].hp == 0 {
                let defender_kind = creatures[defender_id].kind;
                if defender_kind == ELF {
                    elves_died += 1;
                }
                let dx = creatures[defender_id].x;
                let dy = creatures[defender_id].y;
                grid[dy][dx] = EMPTY;
                sides[defender_kind].retain(|&id| id != defender_id);
            }
        }
        turn += 1;
    }
    let total_hp: i64 = survivors
        .iter()
        .map(|&id| i64::from(creatures[id].hp))
        .sum();
    (turn, total_hp, elves_died)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let max_y = input.len();
    let max_x = input[0].len();
    if max_x == 0 {
        Err("input lines must not be empty")?;
    }
    let mut start_grid: Vec<Vec<u8>> = Vec::with_capacity(max_y);
    let mut start_creatures: Vec<Creature> = Vec::new();
    for (y, &line) in input.iter().enumerate() {
        if line.is_empty() {
            Err("input lines must not be empty")?;
        }
        if line.len() != max_x {
            Err("all input lines must have the same length")?;
        }
        let row = line.as_bytes();
        for (x, &ch) in row.iter().enumerate() {
            let kind = match ch {
                b'E' => Some(ELF),
                b'G' => Some(GOBLIN),
                b'#' | b'.' => None,
                _ => {
                    return Err(format!(
                        "input lines must contain only `#`, `.`, `E` and `G`, found `{}`",
                        ch as char
                    )
                    .into());
                }
            };
            if let Some(kind) = kind {
                let id = start_creatures.len();
                start_creatures.push(Creature {
                    id,
                    kind,
                    x,
                    y,
                    hp: START_HP,
                });
            }
        }
        start_grid.push(row.to_vec());
    }
    if start_creatures.is_empty() {
        Err("input must contain at least one unit")?;
    }
    // ---------- Part 1
    let (turn, total_hp, _) = simulate(&start_grid, &start_creatures, ATTACK);
    let ans1 = turn as i64 * total_hp;
    // ---------- Part 2
    let mut elf_attack = 4;
    let ans2 = loop {
        let (turn, total_hp, elves_died) = simulate(&start_grid, &start_creatures, elf_attack);
        if elves_died == 0 {
            break turn as i64 * total_hp;
        }
        elf_attack += 1;
    };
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
    fn example6() {
        test_case(metadata, solve, 6);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_empty_line() {
        test_invalid_msg(&["###", ""], solve, "input lines must not be empty");
    }

    #[test]
    fn invalid_ragged_rows() {
        test_invalid_msg(
            &["####", "###"],
            solve,
            "all input lines must have the same length",
        );
    }

    #[test]
    fn invalid_characters() {
        test_invalid_msg(&["##X##"], solve, "only `#`, `.`, `E` and `G`");
    }

    #[test]
    fn invalid_no_units() {
        test_invalid_msg(&["###", "#.#", "###"], solve, "at least one unit");
    }
}
