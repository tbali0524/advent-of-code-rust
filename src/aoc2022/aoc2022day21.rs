//! [aoc](https://adventofcode.com/2022/day/21)

use std::collections::HashMap;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 21,
        title: "Monkey Math",
        solution: ("78342931359552", "3296135418820"),
        example_solutions: vec![("152", "301")],
        solve_method: SolveMethod::AITranslated,
    }
}

enum TempJob {
    Value(i64),
    Op {
        op: char,
        left: String,
        right: String,
    },
}

enum Job {
    Value(i64),
    Op { op: char, left: usize, right: usize },
}

struct MonkeyBusiness {
    jobs: Vec<Job>,
    index: HashMap<String, usize>,
}

#[derive(Clone, Copy, Default)]
struct EvalState {
    is_known: bool,
    value: i64,
    human_involved: bool,
}

fn validate_name(name: &str) -> Result<(), String> {
    if name.len() != 4 || !name.bytes().all(|b| b.is_ascii_lowercase()) {
        return Err(format!(
            "monkey name must be 4 lowercase letters, found `{name}`"
        ));
    }
    Ok(())
}

fn parse_line(line: &str) -> Result<(String, TempJob), String> {
    let (name, rest) = line.split_once(": ").ok_or_else(|| {
        format!("line must be in `name: number` or `name: op1 + op2` format, found `{line}`")
    })?;
    validate_name(name)?;
    if rest.is_empty() {
        return Err(format!(
            "line must be in `name: number` or `name: op1 + op2` format, found `{line}`"
        ));
    }
    if rest.contains(' ') {
        let parts = rest.split(' ').collect::<Vec<_>>();
        if parts.len() != 3 {
            return Err(format!(
                "operation must be in `op1 + op2` format, found `{rest}`"
            ));
        }
        validate_name(parts[0])?;
        validate_name(parts[2])?;
        if parts[1].len() != 1 {
            return Err(format!(
                "operator must be +, -, * or /, found `{}`",
                parts[1]
            ));
        }
        let op = parts[1].chars().next().unwrap();
        if !matches!(op, '+' | '-' | '*' | '/') {
            return Err(format!("operator must be +, -, * or /, found `{op}`"));
        }
        Ok((
            name.to_string(),
            TempJob::Op {
                op,
                left: parts[0].to_string(),
                right: parts[2].to_string(),
            },
        ))
    } else {
        let value = rest
            .parse::<i64>()
            .map_err(|_| format!("monkey number must be an integer, found `{rest}`"))?;
        Ok((name.to_string(), TempJob::Value(value)))
    }
}

fn parse_input(input: PuzzleInput) -> Result<MonkeyBusiness, String> {
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut temp_jobs = Vec::with_capacity(input.len());
    let mut index = HashMap::with_capacity(input.len());
    for (i, &line) in input.iter().enumerate() {
        let (name, job) = parse_line(line)?;
        if index.insert(name.clone(), i).is_some() {
            return Err(format!("duplicate monkey name `{name}`"));
        }
        temp_jobs.push(job);
    }
    let mut jobs = Vec::with_capacity(temp_jobs.len());
    for job in temp_jobs {
        match job {
            TempJob::Value(value) => jobs.push(Job::Value(value)),
            TempJob::Op { op, left, right } => {
                let left_idx = *index
                    .get(&left)
                    .ok_or_else(|| format!("unknown monkey `{left}`"))?;
                let right_idx = *index
                    .get(&right)
                    .ok_or_else(|| format!("unknown monkey `{right}`"))?;
                jobs.push(Job::Op {
                    op,
                    left: left_idx,
                    right: right_idx,
                });
            }
        }
    }
    Ok(MonkeyBusiness { jobs, index })
}

fn init_eval_state(business: &MonkeyBusiness) -> Vec<EvalState> {
    business
        .jobs
        .iter()
        .map(|job| match job {
            Job::Value(value) => EvalState {
                is_known: true,
                value: *value,
                human_involved: false,
            },
            Job::Op { .. } => EvalState::default(),
        })
        .collect()
}

fn apply_op(op: char, a: i64, b: i64) -> Result<i64, String> {
    match op {
        '+' => Ok(a + b),
        '-' => Ok(a - b),
        '*' => Ok(a * b),
        '/' => {
            if b == 0 {
                Err("division by zero".into())
            } else {
                Ok(a / b)
            }
        }
        _ => Err(format!("invalid operator `{op}`")),
    }
}

fn eval(
    idx: usize,
    business: &MonkeyBusiness,
    states: &mut [EvalState],
    visiting: &mut [bool],
) -> Result<i64, String> {
    if states[idx].is_known {
        return Ok(states[idx].value);
    }
    if visiting[idx] {
        return Err("cyclic monkey dependency".into());
    }
    visiting[idx] = true;
    let result = match business.jobs[idx] {
        Job::Value(value) => Ok(value),
        Job::Op { op, left, right } => {
            let v1 = eval(left, business, states, visiting)?;
            let v2 = eval(right, business, states, visiting)?;
            apply_op(op, v1, v2)
        }
    };
    visiting[idx] = false;
    let value = result?;
    states[idx].value = value;
    states[idx].is_known = true;
    Ok(value)
}

fn eval_check_human(
    idx: usize,
    human_idx: usize,
    business: &MonkeyBusiness,
    states: &mut [EvalState],
    visiting: &mut [bool],
) -> Result<i64, String> {
    if idx == human_idx {
        states[idx].human_involved = true;
        return Ok(0);
    }
    if states[idx].is_known {
        return Ok(states[idx].value);
    }
    if visiting[idx] {
        return Err("cyclic monkey dependency".into());
    }
    visiting[idx] = true;
    let result = eval_check_human_inner(idx, human_idx, business, states, visiting);
    visiting[idx] = false;
    result
}

fn eval_check_human_inner(
    idx: usize,
    human_idx: usize,
    business: &MonkeyBusiness,
    states: &mut [EvalState],
    visiting: &mut [bool],
) -> Result<i64, String> {
    let (op, left, right) = match business.jobs[idx] {
        Job::Op { op, left, right } => (op, left, right),
        Job::Value(_) => return Err("invalid monkey job".into()),
    };
    let v1 = eval_check_human(left, human_idx, business, states, visiting)?;
    let v2 = eval_check_human(right, human_idx, business, states, visiting)?;
    if states[left].human_involved || states[right].human_involved {
        states[idx].human_involved = true;
        return Ok(0);
    }
    let value = apply_op(op, v1, v2)?;
    states[idx].value = value;
    states[idx].is_known = true;
    Ok(value)
}

fn solve_human(
    idx: usize,
    goal: i64,
    human_idx: usize,
    business: &MonkeyBusiness,
    states: &[EvalState],
    visiting: &mut [bool],
) -> Result<i64, String> {
    if idx == human_idx {
        return Ok(goal);
    }
    if visiting[idx] {
        return Err("cyclic monkey dependency".into());
    }
    visiting[idx] = true;
    let result = solve_human_inner(idx, goal, human_idx, business, states, visiting);
    visiting[idx] = false;
    result
}

fn solve_human_inner(
    idx: usize,
    goal: i64,
    human_idx: usize,
    business: &MonkeyBusiness,
    states: &[EvalState],
    visiting: &mut [bool],
) -> Result<i64, String> {
    let (op, left, right) = match business.jobs[idx] {
        Job::Op { op, left, right } => (op, left, right),
        Job::Value(_) => {
            return Err("monkey with a number job cannot be on the human path".into());
        }
    };
    let left_human = states[left].human_involved;
    let right_human = states[right].human_involved;
    if left_human && !right_human {
        let v2 = states[right].value;
        match op {
            '+' => solve_human(left, goal - v2, human_idx, business, states, visiting),
            '-' => solve_human(left, goal + v2, human_idx, business, states, visiting),
            '*' => {
                if v2 == 0 {
                    Err("division by zero".into())
                } else {
                    solve_human(left, goal / v2, human_idx, business, states, visiting)
                }
            }
            '/' => {
                if v2 == 0 {
                    Err("division by zero".into())
                } else {
                    solve_human(left, goal * v2, human_idx, business, states, visiting)
                }
            }
            _ => Err(format!("invalid operator `{op}`")),
        }
    } else if !left_human && right_human {
        let v1 = states[left].value;
        match op {
            '+' => solve_human(right, goal - v1, human_idx, business, states, visiting),
            '-' => solve_human(right, v1 - goal, human_idx, business, states, visiting),
            '*' => {
                if v1 == 0 {
                    Err("division by zero".into())
                } else {
                    solve_human(right, goal / v1, human_idx, business, states, visiting)
                }
            }
            '/' => {
                if goal == 0 {
                    Err("division by zero".into())
                } else {
                    solve_human(right, v1 / goal, human_idx, business, states, visiting)
                }
            }
            _ => Err(format!("invalid operator `{op}`")),
        }
    } else {
        Err("human must appear on exactly one side of the operation".into())
    }
}

fn solve_part2(business: &MonkeyBusiness) -> Result<i64, String> {
    let root_idx = *business
        .index
        .get("root")
        .ok_or_else(|| "missing monkey `root`".to_string())?;
    let human_idx = *business
        .index
        .get("humn")
        .ok_or_else(|| "missing monkey `humn`".to_string())?;
    let mut states = init_eval_state(business);
    let mut visiting = vec![false; business.jobs.len()];
    eval_check_human(root_idx, human_idx, business, &mut states, &mut visiting)?;
    let (left, right) = match business.jobs[root_idx] {
        Job::Op { left, right, .. } => (left, right),
        Job::Value(_) => return Err("root monkey must have an operation job".into()),
    };
    let left_human = states[left].human_involved;
    let right_human = states[right].human_involved;
    if left_human && !right_human {
        solve_human(
            left,
            states[right].value,
            human_idx,
            business,
            &states,
            &mut visiting,
        )
    } else if !left_human && right_human {
        solve_human(
            right,
            states[left].value,
            human_idx,
            business,
            &states,
            &mut visiting,
        )
    } else {
        Err("root equality must involve human on exactly one side".into())
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Part 1
    let business = parse_input(input)?;
    let root_idx = *business
        .index
        .get("root")
        .ok_or_else(|| "missing monkey `root`".to_string())?;
    let mut states = init_eval_state(&business);
    let mut visiting = vec![false; business.jobs.len()];
    let ans1 = eval(root_idx, &business, &mut states, &mut visiting)?;
    // ---------- Part 2
    let business = parse_input(input)?;
    let ans2 = solve_part2(&business)?;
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
    fn invalid_line_format() {
        test_invalid_msg(&["root"], solve, "line must be in");
    }

    #[test]
    fn invalid_monkey_name() {
        test_invalid_msg(
            &["abc: 5"],
            solve,
            "monkey name must be 4 lowercase letters",
        );
    }

    #[test]
    fn invalid_number() {
        test_invalid_msg(&["root: abc"], solve, "monkey number must be an integer");
    }

    #[test]
    fn invalid_operator() {
        test_invalid_msg(
            &["root: aaaa ^ bbbb", "aaaa: 1", "bbbb: 2"],
            solve,
            "operator must be +, -, * or /",
        );
    }

    #[test]
    fn invalid_unknown_monkey() {
        test_invalid_msg(
            &["root: aaaa + bbbb", "aaaa: 1"],
            solve,
            "unknown monkey `bbbb`",
        );
    }
}
