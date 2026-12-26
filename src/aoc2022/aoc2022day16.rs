//! [aoc](https://adventofcode.com/2022/day/16)

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 16,
        title: "Proboscidea Volcanium",
        solution: ("1871", "2416"),
        example_solutions: vec![("1646", "1706")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_MINUTES_PART1: i32 = 30;
const MAX_MINUTES_PART2: i32 = 26;
const BEAM_WIDTH: usize = 1_000;

struct Valves {
    start_node: usize,
    flow_rates: Vec<i64>,
    adj_list: Vec<Vec<usize>>,
}

#[derive(Clone, Copy)]
struct ValveState {
    minutes_remaining: i32,
    current_node: usize,
    elephant_node: usize,
    total_released: i64,
    current_flow: i64,
    count_opened: i64,
    mask_opened: u64,
    score: i64,
}

impl ValveState {
    fn hash(&self) -> u64 {
        self.mask_opened | ((self.current_node as u64) << 46) | ((self.elephant_node as u64) << 54)
    }

    fn update_score(&mut self) {
        self.score = self.total_released
            + self.current_flow * i64::from(self.minutes_remaining)
            + self.count_opened;
    }
}

fn is_valve_name(name: &str) -> bool {
    name.len() == 2 && name.bytes().all(|b| b.is_ascii_uppercase())
}

fn get_or_add_node(
    name_to_idx: &mut HashMap<String, usize>,
    flow_rates: &mut Vec<i64>,
    adj_list: &mut Vec<Vec<usize>>,
    name: &str,
) -> Result<usize, String> {
    if let Some(&idx) = name_to_idx.get(name) {
        return Ok(idx);
    }
    let idx = name_to_idx.len();
    if idx >= 64 {
        return Err("too many valves (at most 64 supported)".into());
    }
    // 64 valves are supported because the opened-valve set is stored in a u64 bitmask.
    name_to_idx.insert(name.to_string(), idx);
    flow_rates.push(0);
    adj_list.push(Vec::new());
    Ok(idx)
}

fn parse_valves(input: &[&str]) -> Result<Valves, String> {
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut name_to_idx: HashMap<String, usize> = HashMap::new();
    let mut flow_rates: Vec<i64> = Vec::new();
    let mut adj_list: Vec<Vec<usize>> = Vec::new();
    for &line in input {
        let after = line
            .strip_prefix("Valve ")
            .ok_or_else(|| format!("invalid valve line `{line}`"))?;
        let name = after
            .get(..2)
            .ok_or_else(|| format!("invalid valve line `{line}`"))?;
        if !is_valve_name(name) {
            return Err(format!(
                "valve name must be two uppercase letters in line `{line}`"
            ));
        }
        let rest = after
            .get(2..)
            .and_then(|s| s.strip_prefix(" has flow rate="))
            .ok_or_else(|| format!("invalid valve line `{line}`"))?;
        let (flow_s, rest) = rest
            .split_once(';')
            .ok_or_else(|| format!("invalid valve line `{line}`"))?;
        let flow = flow_s
            .parse::<i64>()
            .map_err(|_| format!("invalid flow rate in line `{line}`"))?;
        if flow < 0 {
            return Err(format!("flow rate must be non-negative in line `{line}`"));
        }
        let adj_names = rest
            .strip_prefix(" tunnel leads to valve ")
            .or_else(|| rest.strip_prefix(" tunnels lead to valves "))
            .ok_or_else(|| format!("invalid tunnels in line `{line}`"))?;
        let node_idx = get_or_add_node(&mut name_to_idx, &mut flow_rates, &mut adj_list, name)?;
        flow_rates[node_idx] = flow;
        for adj_name in adj_names.split(", ") {
            if !is_valve_name(adj_name) {
                return Err(format!("invalid valve name `{adj_name}` in line `{line}`"));
            }
            let target_idx =
                get_or_add_node(&mut name_to_idx, &mut flow_rates, &mut adj_list, adj_name)?;
            adj_list[node_idx].push(target_idx);
        }
    }
    let start_node = *name_to_idx
        .get("AA")
        .ok_or_else(|| "valve AA is missing from the input".to_string())?;
    Ok(Valves {
        start_node,
        flow_rates,
        adj_list,
    })
}

fn push_if_new(
    all_next_states: &mut Vec<ValveState>,
    visited: &mut HashSet<u64>,
    new_state: ValveState,
) {
    if visited.insert(new_state.hash()) {
        all_next_states.push(new_state);
    }
}

impl Valves {
    fn flow_rate(&self, node: usize) -> i64 {
        self.flow_rates.get(node).copied().unwrap_or(0)
    }

    fn open_valve(&self, state: &ValveState) -> Option<ValveState> {
        if (state.mask_opened >> state.current_node) & 1 != 0 {
            return None;
        }
        let flow = self.flow_rate(state.current_node);
        if flow == 0 {
            return None;
        }
        let mut new_state = *state;
        new_state.minutes_remaining -= 1;
        new_state.total_released += state.current_flow;
        new_state.current_flow += flow;
        new_state.count_opened += 1;
        new_state.mask_opened |= 1u64 << state.current_node;
        new_state.update_score();
        Some(new_state)
    }

    fn move_to(&self, state: &ValveState, adj_node: usize) -> ValveState {
        let mut new_state = *state;
        new_state.minutes_remaining -= 1;
        new_state.current_node = adj_node;
        new_state.total_released += state.current_flow;
        new_state.update_score();
        new_state
    }

    fn wait(&self, state: &ValveState) -> ValveState {
        let mut new_state = *state;
        new_state.minutes_remaining -= 1;
        new_state.total_released += state.current_flow;
        new_state.update_score();
        new_state
    }

    fn next_state_part2(
        &self,
        state: &ValveState,
        adj_node: Option<usize>,
        elephant_adj_node: Option<usize>,
    ) -> Option<ValveState> {
        if adj_node.is_none() {
            if (state.mask_opened >> state.current_node) & 1 != 0 {
                return None;
            }
            if self.flow_rate(state.current_node) == 0 {
                return None;
            }
        }
        if elephant_adj_node.is_none() {
            if (state.mask_opened >> state.elephant_node) & 1 != 0 {
                return None;
            }
            if self.flow_rate(state.elephant_node) == 0 {
                return None;
            }
        }
        let mut new_state = *state;
        new_state.minutes_remaining -= 1;
        new_state.total_released += state.current_flow;
        if adj_node.is_none() {
            new_state.current_flow += self.flow_rate(state.current_node);
            new_state.count_opened += 1;
            new_state.mask_opened |= 1u64 << state.current_node;
        }
        if elephant_adj_node.is_none()
            && (adj_node.is_some() || state.current_node != state.elephant_node)
        {
            new_state.current_flow += self.flow_rate(state.elephant_node);
            new_state.count_opened += 1;
            new_state.mask_opened |= 1u64 << state.elephant_node;
        }
        if let Some(node) = adj_node {
            new_state.current_node = node;
        }
        if let Some(node) = elephant_adj_node {
            new_state.elephant_node = node;
        }
        new_state.update_score();
        Some(new_state)
    }

    fn solve_beam_search_part1(&self, start_state: ValveState) -> i64 {
        let mut states = vec![start_state];
        for _ in 0..start_state.minutes_remaining {
            let mut all_next_states = Vec::new();
            let mut visited = HashSet::new();
            for state in &states {
                if let Some(new_state) = self.open_valve(state) {
                    push_if_new(&mut all_next_states, &mut visited, new_state);
                }
                let adj = self
                    .adj_list
                    .get(state.current_node)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                for &adj_node in adj {
                    let new_state = self.move_to(state, adj_node);
                    push_if_new(&mut all_next_states, &mut visited, new_state);
                }
                if all_next_states.is_empty() {
                    all_next_states.push(self.wait(state));
                }
            }
            all_next_states.sort_by_key(|s| Reverse(s.score));
            all_next_states.truncate(BEAM_WIDTH);
            states = all_next_states;
        }
        states[0].total_released
    }

    fn solve_beam_search_part2(&self, start_state: ValveState) -> i64 {
        let mut states = vec![start_state];
        for _ in 0..start_state.minutes_remaining {
            let mut all_next_states = Vec::new();
            let mut visited = HashSet::new();
            for state in &states {
                if let Some(new_state) = self.next_state_part2(state, None, None) {
                    push_if_new(&mut all_next_states, &mut visited, new_state);
                }
                let current_adj = self
                    .adj_list
                    .get(state.current_node)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let elephant_adj = self
                    .adj_list
                    .get(state.elephant_node)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                for &adj_node in current_adj {
                    if let Some(new_state) = self.next_state_part2(state, Some(adj_node), None) {
                        push_if_new(&mut all_next_states, &mut visited, new_state);
                    }
                }
                for &elephant_adj_node in elephant_adj {
                    if let Some(new_state) =
                        self.next_state_part2(state, None, Some(elephant_adj_node))
                    {
                        push_if_new(&mut all_next_states, &mut visited, new_state);
                    }
                }
                for &adj_node in current_adj {
                    for &elephant_adj_node in elephant_adj {
                        if let Some(new_state) =
                            self.next_state_part2(state, Some(adj_node), Some(elephant_adj_node))
                        {
                            push_if_new(&mut all_next_states, &mut visited, new_state);
                        }
                    }
                }
                if all_next_states.is_empty() {
                    all_next_states.push(self.wait(state));
                }
            }
            all_next_states.sort_by_key(|s| Reverse(s.score));
            all_next_states.truncate(BEAM_WIDTH);
            states = all_next_states;
        }
        states[0].total_released
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let valves = parse_valves(input)?;
    // ---------- Part 1
    let start_state = ValveState {
        minutes_remaining: MAX_MINUTES_PART1,
        current_node: valves.start_node,
        elephant_node: 0,
        total_released: 0,
        current_flow: 0,
        count_opened: 0,
        mask_opened: 0,
        score: 0,
    };
    let ans1 = valves.solve_beam_search_part1(start_state);
    // ---------- Part 2
    let start_state_part2 = ValveState {
        minutes_remaining: MAX_MINUTES_PART2,
        current_node: valves.start_node,
        elephant_node: valves.start_node,
        total_released: 0,
        current_flow: 0,
        count_opened: 0,
        mask_opened: 0,
        score: 0,
    };
    let ans2 = valves.solve_beam_search_part2(start_state_part2);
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
    fn invalid_missing_start() {
        test_invalid_msg(
            &["Valve BB has flow rate=0; tunnel leads to valve BB"],
            solve,
            "valve AA is missing",
        );
    }

    #[test]
    fn invalid_valve_name() {
        test_invalid_msg(
            &["Valve A has flow rate=0; tunnel leads to valve BB"],
            solve,
            "valve name must be two uppercase letters",
        );
    }

    #[test]
    fn invalid_flow_rate() {
        test_invalid_msg(
            &["Valve AA has flow rate=x; tunnel leads to valve AA"],
            solve,
            "invalid flow rate",
        );
    }

    #[test]
    fn invalid_tunnels() {
        test_invalid_msg(
            &["Valve AA has flow rate=1; goes to BB"],
            solve,
            "invalid tunnels",
        );
    }
}
