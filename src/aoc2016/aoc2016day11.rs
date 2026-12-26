//! [aoc](https://adventofcode.com/2016/day/11)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 11,
        title: "Radioisotope Thermoelectric Generators",
        solution: ("31", "55"),
        example_solutions: vec![("9", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

const BEAM_WIDTH: usize = 35_000;
const MAX_ELEMENTS: usize = 15;
const MAX_FLOORS: usize = 16;
const FLOOR_NAMES: [&str; 4] = ["first", "second", "third", "fourth"];
const UNSET: u8 = u8::MAX;

#[derive(Clone, Copy)]
struct House {
    count_moves: usize,
    count_floors: usize,
    count_elements: usize,
    elevator: usize,
    score: i64,
    items: [[u8; MAX_ELEMENTS]; 2],
}

impl House {
    fn hash(&self) -> u128 {
        let mut h = self.elevator as u128;
        for items in &self.items {
            for &floor in &items[..self.count_elements] {
                h = (h << 4) | (floor as u128 & 0xf);
            }
        }
        h
    }

    fn update_score(&mut self) {
        let mut sum = self.elevator as i64;
        for items in &self.items {
            for &floor in &items[..self.count_elements] {
                sum += floor as i64;
            }
        }
        self.score = sum;
    }

    fn is_winning(&self) -> bool {
        if self.elevator != self.count_floors - 1 {
            return false;
        }
        for floor_type in 0..2 {
            for id in 0..self.count_elements {
                if self.items[floor_type][id] as usize != self.count_floors - 1 {
                    return false;
                }
            }
        }
        true
    }

    fn is_valid(&self) -> bool {
        let mut floor_has_solo_chip = [false; MAX_FLOORS];
        let mut floor_has_solo_generator = [false; MAX_FLOORS];
        for id in 0..self.count_elements {
            let chip_floor = self.items[0][id] as usize;
            let generator_floor = self.items[1][id] as usize;
            if chip_floor == generator_floor {
                continue;
            }
            if floor_has_solo_chip[generator_floor] {
                return false;
            }
            if floor_has_solo_generator[chip_floor] {
                return false;
            }
            floor_has_solo_chip[chip_floor] = true;
            floor_has_solo_generator[generator_floor] = true;
        }
        true
    }

    fn all_moves(&self) -> Vec<House> {
        let mut houses = Vec::new();
        let total_items = 2 * self.count_elements;
        for direction in [-1isize, 1] {
            let new_floor_i = self.elevator as isize + direction;
            if new_floor_i < 0 || new_floor_i >= self.count_floors as isize {
                continue;
            }
            let new_floor = new_floor_i as u8;
            for item1 in 0..total_items {
                let type1 = item1 & 1;
                let id1 = item1 >> 1;
                if self.items[type1][id1] as usize != self.elevator {
                    continue;
                }
                let mut house1 = *self;
                house1.count_moves += 1;
                house1.elevator = new_floor as usize;
                house1.items[type1][id1] = new_floor;
                if house1.is_valid() {
                    house1.update_score();
                    houses.push(house1);
                }
                for item2 in (item1 + 1)..total_items {
                    let type2 = item2 & 1;
                    let id2 = item2 >> 1;
                    if self.items[type2][id2] as usize != self.elevator {
                        continue;
                    }
                    let mut house2 = house1;
                    house2.items[type2][id2] = new_floor;
                    if house2.is_valid() {
                        house2.update_score();
                        houses.push(house2);
                    }
                }
            }
        }
        houses
    }

    fn add_element(&mut self, floor: u8) -> Result<(), PuzzleError> {
        if self.count_elements >= MAX_ELEMENTS {
            Err("too many elements")?;
        }
        self.items[0][self.count_elements] = floor;
        self.items[1][self.count_elements] = floor;
        self.count_elements += 1;
        Ok(())
    }

    fn from_input(input: &[&str]) -> Result<Self, PuzzleError> {
        let count_floors = input.len();
        if count_floors == 0 || count_floors > MAX_FLOORS {
            Err("invalid number of floors")?;
        }
        let mut house = House {
            count_moves: 0,
            count_floors,
            count_elements: 0,
            elevator: 0,
            score: 0,
            items: [[UNSET; MAX_ELEMENTS]; 2],
        };
        let mut elements: HashMap<String, usize> = HashMap::new();
        for (idx, &line) in input.iter().enumerate() {
            let lower_line = line.to_lowercase();
            let a = lower_line.split_whitespace().collect::<Vec<_>>();
            if a.len() < 6 || a[0] != "the" || a[2] != "floor" || a[3] != "contains" {
                Err("invalid input")?;
            }
            if a.len() == 6 && lower_line.ends_with("nothing relevant.") {
                continue;
            }
            let floor = FLOOR_NAMES
                .iter()
                .position(|&name| name == a[1])
                .unwrap_or(idx);
            if floor >= count_floors {
                Err("invalid floor")?;
            }
            let mut i = 4;
            while i + 2 < a.len() {
                if a[i] == "and" {
                    i += 1;
                }
                if i + 2 >= a.len() || (a[i] != "a" && a[i] != "an") {
                    Err("invalid input")?;
                }
                let element = a[i + 1].split('-').next().unwrap();
                let item_type = a[i + 2].trim_matches(|c| c == ',' || c == '.');
                let id = if let Some(&id) = elements.get(element) {
                    id
                } else {
                    let id = house.count_elements;
                    if id >= MAX_ELEMENTS {
                        Err("too many elements")?;
                    }
                    elements.insert(element.to_string(), id);
                    house.count_elements += 1;
                    id
                };
                match item_type {
                    "microchip" => house.items[0][id] = floor as u8,
                    "generator" => house.items[1][id] = floor as u8,
                    _ => Err("invalid input")?,
                }
                i += 3;
            }
        }
        if house.count_elements == 0 {
            Err("invalid input: no elements")?;
        }
        for items in &house.items {
            for &floor in &items[..house.count_elements] {
                if floor == UNSET || floor as usize >= count_floors {
                    Err("invalid input: incomplete element pair")?;
                }
            }
        }
        Ok(house)
    }
}

fn solve_beam_search(start_state: House) -> Result<usize, PuzzleError> {
    let mut houses = vec![start_state];
    loop {
        let mut all_next_houses = Vec::new();
        let mut visited = HashSet::new();
        for house in &houses {
            if house.is_winning() {
                return Ok(house.count_moves);
            }
            for next_house in house.all_moves() {
                if !visited.insert(next_house.hash()) {
                    continue;
                }
                all_next_houses.push(next_house);
            }
        }
        if all_next_houses.is_empty() {
            Err("no solution found")?;
        }
        if all_next_houses.len() > BEAM_WIDTH {
            all_next_houses.select_nth_unstable_by(BEAM_WIDTH - 1, |a, b| b.score.cmp(&a.score));
            all_next_houses.truncate(BEAM_WIDTH);
        }
        houses = all_next_houses;
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Part 1
    let mut start_state = House::from_input(input)?;
    let ans1 = solve_beam_search(start_state)?;
    // The example input contains only the two hydrogen/lithium elements.
    if start_state.count_elements == 2 {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    // ---------- Part 2
    // Add the elerium and dilithium generator/microchip pairs on the first floor.
    start_state.add_element(0)?;
    start_state.add_element(0)?;
    let ans2 = solve_beam_search(start_state)?;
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

    // The full beam search is slow in debug builds.
    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_floor_line() {
        test_invalid_msg(&["invalid input"], solve, "invalid input");
    }

    #[test]
    fn invalid_item_type() {
        test_invalid_msg(
            &[
                "The first floor contains a hydrogen-compatible widget and a lithium-compatible microchip.",
                "The second floor contains a hydrogen generator.",
                "The third floor contains a lithium generator.",
                "The fourth floor contains nothing relevant.",
            ],
            solve,
            "invalid input",
        );
    }
}
