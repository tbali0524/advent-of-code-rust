//! [aoc](https://adventofcode.com/2026/day/11)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const TARGET_ITEM: i128 = 2026;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 11,
        title: "Sprawling Warehouse",
        solution: ("15492093", "199818374450364"),
        example_solutions: vec![("3545", "40")],
        solve_method: SolveMethod::AISolved,
    }
}

#[derive(Clone, Copy, Debug)]
enum Operation {
    Add(i128),
    Reflect(i128),
}

impl Operation {
    fn apply(self, acc: i128) -> i128 {
        match self {
            Self::Add(value) => acc + value,
            Self::Reflect(value) => value - acc,
        }
    }

    /// Maps every interval of possible outputs back to its preimage under this
    /// bijective operation. The input is sorted and disjoint, so the result is
    /// too.
    fn inverse_intervals(self, intervals: &[Interval]) -> Vec<Interval> {
        match self {
            Self::Add(value) => intervals
                .iter()
                .map(|interval| Interval {
                    lo: interval.lo - value,
                    hi: interval.hi - value,
                })
                .collect(),
            Self::Reflect(value) => intervals
                .iter()
                .rev()
                .map(|interval| Interval {
                    lo: value - interval.hi,
                    hi: value - interval.lo,
                })
                .collect(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Condition {
    Less(i128),
    Greater(i128),
}

#[derive(Clone, Copy, Debug)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn condition_holds(self, acc: i128) -> bool {
        match self.condition {
            None => true,
            Some(Condition::Less(limit)) => acc < limit,
            Some(Condition::Greater(limit)) => acc > limit,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Interval {
    lo: i128,
    hi: i128,
}

fn parse_i128(token: &str) -> Result<i128, PuzzleError> {
    token
        .parse::<i128>()
        .map_err(|_| format!("invalid integer `{token}`").into())
}

fn parse_instruction(line: &str) -> Result<Instruction, PuzzleError> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.len() < 5 || tokens[0] != "acc" || tokens[1] != "=" {
        return Err(format!("invalid instruction `{line}`").into());
    }

    let (operation, next) = if tokens[2] == "acc" {
        if tokens[3] != "+" {
            return Err(format!("invalid instruction `{line}`").into());
        }
        (Operation::Add(parse_i128(tokens[4])?), 5)
    } else {
        if tokens[3] != "-" || tokens[4] != "acc" {
            return Err(format!("invalid instruction `{line}`").into());
        }
        (Operation::Reflect(parse_i128(tokens[2])?), 5)
    };

    let condition = if next == tokens.len() {
        None
    } else {
        if tokens.len() != next + 4 || tokens[next] != "if" || tokens[next + 1] != "acc" {
            return Err(format!("invalid condition in `{line}`").into());
        }
        let limit = parse_i128(tokens[next + 3])?;
        let condition = match tokens[next + 2] {
            "<" => Condition::Less(limit),
            ">" => Condition::Greater(limit),
            _ => return Err(format!("invalid condition in `{line}`").into()),
        };
        Some(condition)
    };

    Ok(Instruction {
        operation,
        condition,
    })
}

fn parse_input(input: PuzzleInput) -> Result<Vec<Instruction>, PuzzleError> {
    let mut instructions = Vec::new();
    for raw_line in input {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        instructions.push(parse_instruction(line)?);
    }
    if instructions.is_empty() {
        return Err("input must contain at least one instruction".into());
    }
    Ok(instructions)
}

/// Intersects a sorted interval list with either the true domain of `condition`
/// (`active == true`) or its false domain (`active == false`).
fn clip_by_condition(intervals: &[Interval], condition: Condition, active: bool) -> Vec<Interval> {
    let mut result = Vec::new();
    match (condition, active) {
        (Condition::Less(limit), true) => {
            // acc < limit  <=>  acc <= limit - 1
            let Some(max_value) = limit.checked_sub(1) else {
                return result;
            };
            for &interval in intervals {
                if interval.lo > max_value {
                    break;
                }
                result.push(Interval {
                    lo: interval.lo,
                    hi: interval.hi.min(max_value),
                });
            }
        }
        (Condition::Less(limit), false) => {
            // acc >= limit
            for &interval in intervals {
                if interval.hi < limit {
                    continue;
                }
                result.push(Interval {
                    lo: interval.lo.max(limit),
                    hi: interval.hi,
                });
            }
        }
        (Condition::Greater(limit), true) => {
            // acc > limit  <=>  acc >= limit + 1
            let Some(min_value) = limit.checked_add(1) else {
                return result;
            };
            for &interval in intervals {
                if interval.hi < min_value {
                    continue;
                }
                result.push(Interval {
                    lo: interval.lo.max(min_value),
                    hi: interval.hi,
                });
            }
        }
        (Condition::Greater(limit), false) => {
            // acc <= limit
            for &interval in intervals {
                if interval.lo > limit {
                    break;
                }
                result.push(Interval {
                    lo: interval.lo,
                    hi: interval.hi.min(limit),
                });
            }
        }
    }
    result
}

fn push_merged(result: &mut Vec<Interval>, interval: Interval) {
    if let Some(last) = result.last_mut()
        && interval.lo <= last.hi.saturating_add(1)
    {
        last.hi = last.hi.max(interval.hi);
        return;
    }
    result.push(interval);
}

fn merge_sorted(left: Vec<Interval>, right: Vec<Interval>) -> Vec<Interval> {
    let mut result = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if left[i].lo <= right[j].lo {
            push_merged(&mut result, left[i]);
            i += 1;
        } else {
            push_merged(&mut result, right[j]);
            j += 1;
        }
    }
    for &interval in &left[i..] {
        push_merged(&mut result, interval);
    }
    for &interval in &right[j..] {
        push_merged(&mut result, interval);
    }
    result
}

fn count_preimages(instructions: &[Instruction], target: i128) -> Result<u128, PuzzleError> {
    // Work backwards through the program. `intervals` is the sorted, disjoint
    // set of accumulator values before the current instruction that eventually
    // reach `target`.
    let mut intervals = vec![Interval {
        lo: target,
        hi: target,
    }];

    for instruction in instructions.iter().rev() {
        let inverse = instruction.operation.inverse_intervals(&intervals);
        intervals = match instruction.condition {
            None => inverse,
            Some(condition) => {
                let taken = clip_by_condition(&inverse, condition, true);
                let skipped = clip_by_condition(&intervals, condition, false);
                merge_sorted(taken, skipped)
            }
        };
    }

    let mut count: u128 = 0;
    for interval in intervals {
        let width = (interval.hi as u128).wrapping_sub(interval.lo as u128);
        let length = width.checked_add(1).ok_or("part 2 result overflow")?;
        count = count.checked_add(length).ok_or("part 2 result overflow")?;
    }
    Ok(count)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let instructions = parse_input(input)?;

    // ---------- Part 1
    let mut acc = TARGET_ITEM;
    for instruction in &instructions {
        if instruction.condition_holds(acc) {
            acc = instruction.operation.apply(acc);
        }
    }
    let ans1 = acc;

    // ---------- Part 2
    let ans2 = count_preimages(&instructions, TARGET_ITEM)?;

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
    fn invalid_empty_input() {
        assert!(solve(&[]).is_err());
        assert!(solve(&["   "]).is_err());
    }

    #[test]
    fn invalid_instructions() {
        assert!(solve(&["acc = acc"]).is_err());
        assert!(solve(&["acc = 5 + acc"]).is_err());
        assert!(solve(&["acc = acc + x"]).is_err());
        assert!(solve(&["acc = acc + 1 if acc = 2"]).is_err());
        assert!(solve(&["acc = acc + 1 if reg < 2"]).is_err());
        assert!(solve(&["acc = acc + 1 if acc < 2 extra"]).is_err());
    }
}
