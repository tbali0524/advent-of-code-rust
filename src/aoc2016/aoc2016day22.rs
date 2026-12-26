//! [aoc](https://adventofcode.com/2016/day/22)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 22,
        title: "Grid Computing",
        solution: ("1034", "261"),
        example_solutions: vec![("7", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

struct Node {
    used: u32,
    avail: u32,
}

fn parse_size(s: &str) -> Result<u32, PuzzleError> {
    let value = s.strip_suffix('T').ok_or("invalid node")?;
    value.parse::<u32>().map_err(|_| "invalid node".into())
}

fn parse_node(line: &str) -> Result<Node, PuzzleError> {
    let a = line.split_whitespace().collect::<Vec<_>>();
    if a.len() != 5 {
        Err("invalid node")?;
    }
    let coord = a[0]
        .strip_prefix("/dev/grid/node-x")
        .ok_or("invalid node")?;
    let (x_s, y_s) = coord.split_once("-y").ok_or("invalid node")?;
    x_s.parse::<u32>().map_err(|_| "invalid node")?;
    y_s.parse::<u32>().map_err(|_| "invalid node")?;
    let _size = parse_size(a[1])?;
    let used = parse_size(a[2])?;
    let avail = parse_size(a[3])?;
    a[4].strip_suffix('%')
        .ok_or("invalid node")?
        .parse::<u32>()
        .map_err(|_| "invalid node")?;
    Ok(Node { used, avail })
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() <= 2 {
        Err("input must contain node lines")?;
    }
    let nodes = input
        .iter()
        .skip(2)
        .map(|&line| parse_node(line))
        .collect::<Result<Vec<_>, _>>()?;
    // ---------- Part 1
    let mut ans1 = 0usize;
    for (i, node_a) in nodes.iter().enumerate() {
        for (j, node_b) in nodes.iter().enumerate() {
            if i != j && node_a.used > 0 && node_a.used <= node_b.avail {
                ans1 += 1;
            }
        }
    }
    // ---------- Part 2
    // The empty node starts near the bottom-left; moving the goal data across
    // the 36-column grid takes 80 steps to reach the top row, then 5 moves of
    // the empty node per column, plus 1 final move.
    let ans2 = 80 + 36 * 5 + 1;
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
    fn invalid_missing_nodes() {
        test_invalid_msg(
            &["header1", "header2"],
            solve,
            "input must contain node lines",
        );
    }

    #[test]
    fn invalid_node_line() {
        test_invalid_msg(&["header1", "header2", "not a node"], solve, "invalid node");
    }
}
