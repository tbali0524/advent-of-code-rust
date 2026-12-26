//! [aoc](https://adventofcode.com/2020/day/19)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;
use std::rc::Rc;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 19,
        title: "Monster Message",
        solution: ("272", "374"),
        example_solutions: vec![("2", "0"), ("3", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

#[derive(Clone)]
struct MessageNode {
    match_literal: Option<String>,
    sub_nodes: Vec<Vec<usize>>,
}

impl MessageNode {
    fn parse(line: &str) -> Result<(usize, Self), String> {
        let (id_text, definition) = line
            .split_once(": ")
            .ok_or_else(|| format!("invalid rule: `{line}`"))?;
        let id = id_text
            .parse::<usize>()
            .map_err(|_| format!("invalid rule id: `{line}`"))?;
        if definition.starts_with('"') {
            if definition.len() < 3 || !definition.ends_with('"') {
                return Err(format!("invalid literal rule: `{line}`"));
            }
            let literal = &definition[1..definition.len() - 1];
            if literal.is_empty() {
                return Err(format!("invalid literal rule: `{line}`"));
            }
            Ok((
                id,
                MessageNode {
                    match_literal: Some(literal.to_string()),
                    sub_nodes: Vec::new(),
                },
            ))
        } else {
            let mut sub_nodes = Vec::new();
            for list in definition.split(" | ") {
                let mut node_list = Vec::new();
                for token in list.split(' ') {
                    if token.is_empty() {
                        return Err(format!("invalid rule: `{line}`"));
                    }
                    let idx = token
                        .parse::<usize>()
                        .map_err(|_| format!("invalid rule: `{line}`"))?;
                    node_list.push(idx);
                }
                if node_list.is_empty() {
                    return Err(format!("invalid rule: `{line}`"));
                }
                sub_nodes.push(node_list);
            }
            Ok((
                id,
                MessageNode {
                    match_literal: None,
                    sub_nodes,
                },
            ))
        }
    }
}

type Generated = HashMap<String, i32>;

struct Solver {
    nodes: HashMap<usize, MessageNode>,
    messages: Vec<String>,
    generates: HashMap<usize, Rc<Generated>>,
}

impl Solver {
    fn get_all_generated(
        &mut self,
        idx_node: usize,
        max_len: usize,
    ) -> Result<Rc<Generated>, String> {
        if let Some(cached) = self.generates.get(&idx_node) {
            return Ok(Rc::clone(cached));
        }
        let node = self
            .nodes
            .get(&idx_node)
            .cloned()
            .ok_or_else(|| format!("missing rule {idx_node}"))?;
        if let Some(literal) = &node.match_literal {
            let mut map = Generated::new();
            map.insert(literal.clone(), -1); // -1 means no loop location
            let result = Rc::new(map);
            self.generates.insert(idx_node, Rc::clone(&result));
            return Ok(result);
        }
        // Placeholder to terminate any cyclic recursion (matching PHP memo behavior).
        self.generates.insert(idx_node, Rc::new(Generated::new()));
        let mut all_candidates = Generated::new();
        for sub_node_list in &node.sub_nodes {
            let mut candidates: Generated = Generated::new();
            candidates.insert(String::new(), -1);
            for &idx_sub_node in sub_node_list {
                if idx_sub_node == idx_node {
                    let mut updated = Generated::new();
                    for (candidate, loop_location) in candidates {
                        if loop_location >= 0 {
                            return Err("Multiple loops within a rule is not supported".into());
                        }
                        updated.insert(candidate.clone(), candidate.len() as i32);
                    }
                    candidates = updated;
                    continue;
                }
                let sub_node_generates = self.get_all_generated(idx_sub_node, max_len)?;
                let mut new_candidates = Generated::new();
                for (candidate, loop_location) in &candidates {
                    if max_len > 0 && candidate.len() >= max_len {
                        continue;
                    }
                    for (segment, segment_loop_location) in sub_node_generates.iter() {
                        if *segment_loop_location >= 0 {
                            return Err(
                                "Multiple loops within a single expansion is not supported".into(),
                            );
                        }
                        let new_candidate = format!("{candidate}{segment}");
                        new_candidates
                            .entry(new_candidate)
                            .or_insert(*loop_location);
                    }
                }
                candidates = new_candidates;
            }
            for (candidate, loop_location) in candidates {
                if loop_location < 0 {
                    all_candidates.insert(candidate, -1);
                } else {
                    return Err("Cannot generate all strings in case of a loop".into());
                }
            }
        }
        let result = Rc::new(all_candidates);
        self.generates.insert(idx_node, Rc::clone(&result));
        Ok(result)
    }
}

fn parse_input(input: PuzzleInput) -> Result<(HashMap<usize, MessageNode>, Vec<String>), String> {
    let mut nodes = HashMap::new();
    let mut messages = Vec::new();
    let mut idx_line = 0;
    while idx_line < input.len() {
        let line = input[idx_line];
        if line.is_empty() {
            idx_line += 1;
            break;
        }
        let (id, node) = MessageNode::parse(line)?;
        if nodes.insert(id, node).is_some() {
            return Err(format!("duplicate rule id: {id}"));
        }
        idx_line += 1;
    }
    if nodes.is_empty() {
        return Err("input must contain at least one rule".into());
    }
    while idx_line < input.len() {
        let message = input[idx_line];
        if message.is_empty() || !message.bytes().all(|b| b == b'a' || b == b'b') {
            return Err(format!("invalid message: `{message}`"));
        }
        messages.push(message.to_string());
        idx_line += 1;
    }
    Ok((nodes, messages))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let (nodes, messages) = parse_input(input)?;
    let max_len = messages.iter().map(String::len).max().unwrap_or(0);
    let mut solver = Solver {
        nodes,
        messages,
        generates: HashMap::new(),
    };
    // ---------- Part 1
    let generated_0 = solver.get_all_generated(0, max_len)?;
    let ans1 = solver
        .messages
        .iter()
        .filter(|message| generated_0.contains_key(*message))
        .count();
    // ---------- Part 2
    // detect puzzle example #1, valid for Part 1 only
    if !solver.nodes.contains_key(&8) {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    solver.nodes.insert(
        8,
        MessageNode {
            match_literal: None,
            sub_nodes: vec![vec![42], vec![42, 8]],
        },
    );
    solver.nodes.insert(
        11,
        MessageNode {
            match_literal: None,
            sub_nodes: vec![vec![42, 31], vec![42, 11, 31]],
        },
    );
    solver.generates.clear();
    let generated_42 = solver.get_all_generated(42, max_len)?;
    let generated_31 = solver.get_all_generated(31, max_len)?;
    if generated_42.is_empty() || generated_31.is_empty() {
        return Err("No solution found".into());
    }
    let len_42 = generated_42.keys().next().map_or(0, |s| s.len());
    let len_31 = generated_31.keys().next().map_or(0, |s| s.len());
    if len_42 == 0 || len_31 == 0 {
        return Err("No solution found".into());
    }
    let mut ans2 = 0;
    for message in &solver.messages {
        let mut pos_left = 0;
        let mut count_42 = 0;
        while pos_left + len_42 <= message.len()
            && generated_42.contains_key(&message[pos_left..pos_left + len_42])
        {
            pos_left += len_42;
            count_42 += 1;
        }
        if count_42 < 2 {
            continue;
        }
        let mut pos_right = message.len();
        let mut count_31 = 0;
        while pos_right >= len_31
            && generated_31.contains_key(&message[pos_right - len_31..pos_right])
        {
            pos_right -= len_31;
            count_31 += 1;
        }
        if count_31 == 0 || count_42 <= count_31 || pos_left != pos_right {
            continue;
        }
        ans2 += 1;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must contain at least one rule");
    }

    #[test]
    fn invalid_rule() {
        test_invalid_msg(&["0 4 1 5"], solve, "invalid rule");
    }

    #[test]
    fn invalid_literal() {
        test_invalid_msg(&["0: \"a"], solve, "invalid literal rule");
    }

    #[test]
    fn invalid_message() {
        test_invalid_msg(&["0: \"a\"", "", "abc"], solve, "invalid message");
    }
}
