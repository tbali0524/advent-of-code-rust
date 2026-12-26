//! [aoc](https://adventofcode.com/2022/day/19)

use std::cmp::Reverse;
use std::collections::HashSet;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 19,
        title: "Not Enough Minerals",
        solution: ("1550", "18630"),
        example_solutions: vec![("33", "3472")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_MINUTES_PART1: i32 = 24;
const MAX_MINUTES_PART2: i32 = 32;
const BEAM_WIDTH: usize = 8_000;

struct Blueprint {
    id: i64,
    ore_robot_ore_cost: i64,
    clay_robot_ore_cost: i64,
    obsidian_robot_ore_cost: i64,
    obsidian_robot_clay_cost: i64,
    geode_robot_ore_cost: i64,
    geode_robot_obsidian_cost: i64,
}

fn parse_blueprint(line: &str) -> Result<Blueprint, String> {
    let invalid = || format!("invalid blueprint line, found `{line}`");
    let rest = line.strip_prefix("Blueprint ").ok_or_else(invalid)?;
    let (id_s, rest) = rest
        .split_once(": Each ore robot costs ")
        .ok_or_else(invalid)?;
    let (ore_s, rest) = rest
        .split_once(" ore. Each clay robot costs ")
        .ok_or_else(invalid)?;
    let (clay_s, rest) = rest
        .split_once(" ore. Each obsidian robot costs ")
        .ok_or_else(invalid)?;
    let (obs_ore_s, rest) = rest.split_once(" ore and ").ok_or_else(invalid)?;
    let (obs_clay_s, rest) = rest
        .split_once(" clay. Each geode robot costs ")
        .ok_or_else(invalid)?;
    let (geo_ore_s, rest) = rest.split_once(" ore and ").ok_or_else(invalid)?;
    let geo_obs_s = rest.strip_suffix(" obsidian.").ok_or_else(invalid)?;

    let parse_int = |s: &str| -> Result<i64, String> {
        s.parse::<i64>()
            .map_err(|_| format!("blueprint values must be integers, found `{s}` in `{line}`"))
    };

    Ok(Blueprint {
        id: parse_int(id_s)?,
        ore_robot_ore_cost: parse_int(ore_s)?,
        clay_robot_ore_cost: parse_int(clay_s)?,
        obsidian_robot_ore_cost: parse_int(obs_ore_s)?,
        obsidian_robot_clay_cost: parse_int(obs_clay_s)?,
        geode_robot_ore_cost: parse_int(geo_ore_s)?,
        geode_robot_obsidian_cost: parse_int(geo_obs_s)?,
    })
}

#[derive(Clone)]
struct MineState {
    ore: i64,
    clay: i64,
    obsidian: i64,
    geode: i64,
    ore_robot: i64,
    clay_robot: i64,
    obsidian_robot: i64,
    geode_robot: i64,
    score: i64,
}

impl MineState {
    fn new() -> Self {
        Self {
            ore: 0,
            clay: 0,
            obsidian: 0,
            geode: 0,
            ore_robot: 1,
            clay_robot: 0,
            obsidian_robot: 0,
            geode_robot: 0,
            score: 0,
        }
    }

    /// Generates the next state after building a robot.
    ///
    /// `what_to_build`: 0 = none, 1 = ore robot, 2 = clay robot,
    /// 3 = obsidian robot, 4 = geode robot.
    /// Returns `None` if the robot cannot be built.
    fn next_state(&self, what_to_build: usize, b: &Blueprint) -> Option<Self> {
        let mut new_ore = self.ore;
        let mut new_clay = self.clay;
        let mut new_obsidian = self.obsidian;
        match what_to_build {
            0 => {}
            1 => new_ore -= b.ore_robot_ore_cost,
            2 => new_ore -= b.clay_robot_ore_cost,
            3 => {
                new_ore -= b.obsidian_robot_ore_cost;
                new_clay -= b.obsidian_robot_clay_cost;
            }
            4 => {
                new_ore -= b.geode_robot_ore_cost;
                new_obsidian -= b.geode_robot_obsidian_cost;
            }
            _ => return None,
        }
        if new_ore < 0 || new_clay < 0 || new_obsidian < 0 {
            return None;
        }
        let mut new_state = Self {
            ore: new_ore + self.ore_robot,
            clay: new_clay + self.clay_robot,
            obsidian: new_obsidian + self.obsidian_robot,
            geode: self.geode + self.geode_robot,
            ore_robot: self.ore_robot,
            clay_robot: self.clay_robot,
            obsidian_robot: self.obsidian_robot,
            geode_robot: self.geode_robot,
            score: 0,
        };
        match what_to_build {
            1 => new_state.ore_robot += 1,
            2 => new_state.clay_robot += 1,
            3 => new_state.obsidian_robot += 1,
            4 => new_state.geode_robot += 1,
            _ => {}
        }
        new_state.update_score();
        Some(new_state)
    }

    fn hash(&self) -> i64 {
        self.ore
            | (self.clay << 8)
            | (self.obsidian << 16)
            | (self.geode << 24)
            | (self.ore_robot << 32)
            | (self.clay_robot << 40)
            | (self.obsidian_robot << 48)
            | (self.geode_robot << 56)
    }

    fn update_score(&mut self) {
        self.score = self.ore
            + (self.clay << 2)
            + (self.obsidian << 4)
            + (self.geode << 14)
            + (self.ore_robot << 6)
            + (self.clay_robot << 8)
            + (self.obsidian_robot << 10)
            + (self.geode_robot << 12);
    }
}

fn solve_beam_search(blueprint: &Blueprint, max_minutes: i32) -> i64 {
    let mut states = vec![MineState::new()];
    for _ in 0..max_minutes {
        let mut all_next_states = Vec::new();
        let mut visited = HashSet::new();
        for state in &states {
            for what_to_build in 0..5 {
                if let Some(new_state) = state.next_state(what_to_build, blueprint) {
                    let hash = new_state.hash();
                    if visited.insert(hash) {
                        all_next_states.push(new_state);
                    }
                }
            }
        }
        all_next_states.sort_by_key(|state| Reverse(state.score));
        all_next_states.truncate(BEAM_WIDTH);
        states = all_next_states;
    }
    states[0].geode
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut blueprints = Vec::with_capacity(input.len());
    for &line in input {
        blueprints.push(parse_blueprint(line)?);
    }
    // ---------- Part 1
    let mut ans1 = 0;
    for blueprint in &blueprints {
        let best_geode = solve_beam_search(blueprint, MAX_MINUTES_PART1);
        ans1 += blueprint.id * best_geode;
    }
    // ---------- Part 2
    let mut ans2 = 1;
    for blueprint in blueprints.iter().take(3) {
        let best_geode = solve_beam_search(blueprint, MAX_MINUTES_PART2);
        ans2 *= best_geode;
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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_blueprint_format() {
        test_invalid_msg(
            &["Blueprint 1: this is not a valid blueprint"],
            solve,
            "invalid blueprint line",
        );
    }

    #[test]
    fn invalid_blueprint_number() {
        test_invalid_msg(
            &[
                "Blueprint x: Each ore robot costs 4 ore. Each clay robot costs 2 ore. Each obsidian robot costs 3 ore and 14 clay. Each geode robot costs 2 ore and 7 obsidian.",
            ],
            solve,
            "blueprint values must be integers",
        );
    }
}
