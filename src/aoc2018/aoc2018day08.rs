//! [aoc](https://adventofcode.com/2018/day/8)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 8,
        title: "Memory Maneuver",
        solution: ("47244", "17267"),
        example_solutions: vec![("138", "66")],
        solve_method: SolveMethod::AITranslated,
    }
}

struct Node {
    children: Vec<Node>,
    metadata: Vec<i64>,
}

impl Node {
    fn sum_metadata(&self) -> i64 {
        self.metadata.iter().sum::<i64>()
            + self.children.iter().map(Node::sum_metadata).sum::<i64>()
    }

    fn value(&self) -> i64 {
        if self.children.is_empty() {
            return self.metadata.iter().sum();
        }
        let mut ans = 0;
        for &meta in &self.metadata {
            if meta <= 0 {
                continue;
            }
            let Ok(idx) = usize::try_from(meta) else {
                continue;
            };
            if idx > self.children.len() {
                continue;
            }
            ans += self.children[idx - 1].value();
        }
        ans
    }
}

fn parse_node(data: &[i64], pos: &mut usize) -> Result<Node, PuzzleError> {
    if *pos + 2 > data.len() {
        Err("input tree is incomplete")?;
    }
    let child_count = usize::try_from(data[*pos]).map_err(|_| "invalid node header")?;
    let meta_count = usize::try_from(data[*pos + 1]).map_err(|_| "invalid node header")?;
    *pos += 2;
    let remaining = data.len() - *pos;
    let min_needed = child_count
        .checked_mul(2)
        .and_then(|value| value.checked_add(meta_count))
        .ok_or("invalid node header")?;
    if min_needed > remaining {
        Err("input tree is incomplete")?;
    }
    let mut children = Vec::with_capacity(child_count);
    for _ in 0..child_count {
        children.push(parse_node(data, pos)?);
    }
    if *pos + meta_count > data.len() {
        Err("input tree is incomplete")?;
    }
    let metadata = data[*pos..*pos + meta_count].to_vec();
    *pos += meta_count;
    Ok(Node { children, metadata })
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let data = input[0]
        .split_whitespace()
        .map(|token| {
            let value = token.parse::<i64>().map_err(|_| {
                format!("input must contain only non-negative integers, found `{token}`")
            })?;
            if value < 0 {
                Err(format!(
                    "input must contain only non-negative integers, found `{token}`"
                ))?;
            }
            Ok(value)
        })
        .collect::<Result<Vec<i64>, String>>()?;
    if data.is_empty() {
        Err("input must not be empty")?;
    }
    let mut pos = 0;
    let root = parse_node(&data, &mut pos)?;
    if pos != data.len() {
        Err("input contains trailing integers after the tree")?;
    }
    // ---------- Part 1 + 2
    let ans1 = root.sum_metadata();
    let ans2 = root.value();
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
    fn invalid_single_line() {
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[""], solve, "input must not be empty");
    }

    #[test]
    fn invalid_non_integer() {
        test_invalid_msg(
            &["1 x"],
            solve,
            "input must contain only non-negative integers",
        );
    }

    #[test]
    fn invalid_negative_integer() {
        test_invalid_msg(
            &["-1 0"],
            solve,
            "input must contain only non-negative integers",
        );
    }

    #[test]
    fn invalid_incomplete_tree() {
        test_invalid_msg(&["1 0"], solve, "input tree is incomplete");
    }

    #[test]
    fn invalid_trailing_data() {
        test_invalid(&["0 0 5"], solve);
    }
}
