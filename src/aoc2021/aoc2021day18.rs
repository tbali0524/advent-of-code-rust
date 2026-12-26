//! [aoc](https://adventofcode.com/2021/day/18)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 18,
        title: "Snailfish",
        solution: ("4008", "4667"),
        example_solutions: vec![("4140", "3993")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_DEPTH: usize = 4;
const MAX_VALUE: i64 = 10;

#[derive(Clone)]
struct Node {
    is_regular: bool,
    value: i64,
    parent: Option<usize>,
    left: Option<usize>,
    right: Option<usize>,
}

#[derive(Clone)]
struct Snailfish {
    nodes: Vec<Node>,
}

impl Snailfish {
    fn from_string(s: &str) -> Result<Self, String> {
        let mut result = Self { nodes: Vec::new() };
        result.parse_node(s, None)?;
        Ok(result)
    }

    fn parse_node(&mut self, s: &str, parent: Option<usize>) -> Result<usize, String> {
        if s.is_empty() {
            return Err("Invalid input".to_string());
        }
        if !s.starts_with('[') {
            let value = s.parse::<i64>().map_err(|_| "Invalid input".to_string())?;
            if value < 0 {
                return Err("Invalid input".to_string());
            }
            let idx = self.nodes.len();
            self.nodes.push(Node {
                is_regular: true,
                value,
                parent,
                left: None,
                right: None,
            });
            return Ok(idx);
        }
        let bytes = s.as_bytes();
        if bytes.len() < 2 || bytes[bytes.len() - 1] != b']' {
            return Err("Invalid input".to_string());
        }
        let mut depth = 0i32;
        let mut comma = None;
        for (i, &ch) in bytes.iter().enumerate().take(bytes.len() - 1).skip(1) {
            match ch {
                b'[' => depth += 1,
                b']' => {
                    depth -= 1;
                    if depth < 0 {
                        return Err("Invalid input".to_string());
                    }
                }
                b',' if depth == 0 => {
                    comma = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let comma = comma.ok_or_else(|| "Invalid input".to_string())?;
        if comma <= 1 || comma + 1 >= bytes.len() - 1 {
            return Err("Invalid input".to_string());
        }
        let idx = self.nodes.len();
        self.nodes.push(Node {
            is_regular: false,
            value: 0,
            parent,
            left: None,
            right: None,
        });
        let left = self.parse_node(&s[1..comma], Some(idx))?;
        let right = self.parse_node(&s[comma + 1..bytes.len() - 1], Some(idx))?;
        self.nodes[idx].left = Some(left);
        self.nodes[idx].right = Some(right);
        Ok(idx)
    }

    fn clone_subtree(&mut self, src: &Snailfish, idx: usize, parent: Option<usize>) -> usize {
        let node = &src.nodes[idx];
        let new_idx = self.nodes.len();
        self.nodes.push(Node {
            is_regular: node.is_regular,
            value: node.value,
            parent,
            left: None,
            right: None,
        });
        if !node.is_regular {
            let left_idx = node.left.expect("pair node must have left child");
            let right_idx = node.right.expect("pair node must have right child");
            let left = self.clone_subtree(src, left_idx, Some(new_idx));
            let right = self.clone_subtree(src, right_idx, Some(new_idx));
            self.nodes[new_idx].left = Some(left);
            self.nodes[new_idx].right = Some(right);
        }
        new_idx
    }

    fn magnitude(&self, idx: usize) -> i64 {
        let node = &self.nodes[idx];
        if node.is_regular {
            return node.value;
        }
        let left = node.left.expect("pair node must have left child");
        let right = node.right.expect("pair node must have right child");
        3 * self.magnitude(left) + 2 * self.magnitude(right)
    }

    fn find_node_to_explode(&self, idx: usize, depth: usize) -> Option<usize> {
        let node = &self.nodes[idx];
        if node.is_regular {
            return None;
        }
        if depth == MAX_DEPTH {
            return Some(idx);
        }
        if let Some(left) = node.left
            && let Some(result) = self.find_node_to_explode(left, depth + 1)
        {
            return Some(result);
        }
        if let Some(right) = node.right {
            return self.find_node_to_explode(right, depth + 1);
        }
        None
    }

    fn explode(&mut self) -> bool {
        let Some(node_idx) = self.find_node_to_explode(0, 0) else {
            return false;
        };
        let left_idx = self.nodes[node_idx]
            .left
            .expect("pair node must have left child");
        let right_idx = self.nodes[node_idx]
            .right
            .expect("pair node must have right child");
        if !self.nodes[left_idx].is_regular || !self.nodes[right_idx].is_regular {
            return false;
        }
        let left_value = self.nodes[left_idx].value;
        let right_value = self.nodes[right_idx].value;

        let mut left_regular: Option<usize> = None;
        let mut right_regular: Option<usize> = None;
        let mut is_node_passed = false;
        let mut stack: Vec<usize> = Vec::new();
        let mut current: Option<usize> = Some(0);
        while !stack.is_empty() || current.is_some() {
            if let Some(cur) = current {
                stack.push(cur);
                current = self.nodes[cur].left;
            } else {
                let cur = stack.pop().expect("stack is not empty");
                if cur == node_idx {
                    is_node_passed = true;
                }
                if self.nodes[cur].is_regular && self.nodes[cur].parent != Some(node_idx) {
                    if !is_node_passed {
                        left_regular = Some(cur);
                    } else if right_regular.is_none() {
                        right_regular = Some(cur);
                    }
                }
                current = self.nodes[cur].right;
            }
        }

        if let Some(idx) = left_regular {
            self.nodes[idx].value += left_value;
        }
        if let Some(idx) = right_regular {
            self.nodes[idx].value += right_value;
        }
        let node = &mut self.nodes[node_idx];
        node.is_regular = true;
        node.value = 0;
        node.left = None;
        node.right = None;
        true
    }

    fn split(&mut self, idx: usize) -> bool {
        if self.nodes[idx].is_regular {
            if self.nodes[idx].value < MAX_VALUE {
                return false;
            }
            let left_value = self.nodes[idx].value / 2;
            let right_value = self.nodes[idx].value - left_value;
            let left_idx = self.nodes.len();
            self.nodes.push(Node {
                is_regular: true,
                value: left_value,
                parent: Some(idx),
                left: None,
                right: None,
            });
            let right_idx = self.nodes.len();
            self.nodes.push(Node {
                is_regular: true,
                value: right_value,
                parent: Some(idx),
                left: None,
                right: None,
            });
            let node = &mut self.nodes[idx];
            node.is_regular = false;
            node.value = 0;
            node.left = Some(left_idx);
            node.right = Some(right_idx);
            return true;
        }
        let left = self.nodes[idx].left;
        if let Some(left_idx) = left
            && self.split(left_idx)
        {
            return true;
        }
        let right = self.nodes[idx].right;
        if let Some(right_idx) = right {
            return self.split(right_idx);
        }
        false
    }

    fn reduce(&mut self) {
        loop {
            if self.explode() {
                continue;
            }
            if !self.split(0) {
                break;
            }
        }
    }

    fn add(a: &Snailfish, b: &Snailfish) -> Snailfish {
        let mut result = Snailfish { nodes: Vec::new() };
        result.nodes.push(Node {
            is_regular: false,
            value: 0,
            parent: None,
            left: None,
            right: None,
        });
        let left = result.clone_subtree(a, 0, Some(0));
        let right = result.clone_subtree(b, 0, Some(0));
        result.nodes[0].left = Some(left);
        result.nodes[0].right = Some(right);
        result.reduce();
        result
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() < 2 {
        return Err("input must have at least two lines".into());
    }
    let snailfishes = input
        .iter()
        .map(|&line| Snailfish::from_string(line).map_err(|_| "Invalid input".into()))
        .collect::<Result<Vec<_>, crate::aoc::PuzzleError>>()?;
    // ---------- Part 1
    let mut sum = snailfishes[0].clone();
    for snailfish in snailfishes.iter().skip(1) {
        sum = Snailfish::add(&sum, snailfish);
    }
    let ans1 = sum.magnitude(0);
    // ---------- Part 2
    let mut ans2 = 0i64;
    for (id1, sf1) in snailfishes.iter().enumerate() {
        for (id2, sf2) in snailfishes.iter().enumerate() {
            if id1 == id2 {
                continue;
            }
            let magnitude = Snailfish::add(sf1, sf2).magnitude(0);
            if magnitude > ans2 {
                ans2 = magnitude;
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
    fn invalid_too_few_lines() {
        test_invalid_msg(&["[[1,2]]"], solve, "input must have at least two lines");
    }

    #[test]
    fn invalid_malformed_snailfish() {
        test_invalid_msg(&["[1,2]", "[1,]"], solve, "Invalid input");
    }

    #[test]
    fn invalid_non_numeric_value() {
        test_invalid_msg(&["[1,2]", "[a,b]"], solve, "Invalid input");
    }
}
