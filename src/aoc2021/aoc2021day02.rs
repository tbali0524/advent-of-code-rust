//! [aoc](https://adventofcode.com/2021/day/2)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 2,
        title: "Dive!",
        solution: ("2117664", "2073416724"),
        example_solutions: vec![("150", "900")],
        solve_method: SolveMethod::AITranslated,
    }
}

#[derive(Clone, Copy)]
enum Command {
    Forward(i64),
    Up(i64),
    Down(i64),
}

fn parse_input(input: PuzzleInput) -> Result<Vec<Command>, String> {
    if input.is_empty() {
        return Err("input must not be empty".to_string());
    }
    let mut commands = Vec::with_capacity(input.len());
    for &line in input {
        let mut parts = line.split(' ');
        let direction = parts
            .next()
            .ok_or_else(|| "invalid input: missing direction".to_string())?;
        let param_str = parts
            .next()
            .ok_or_else(|| "invalid input: missing distance".to_string())?;
        if parts.next().is_some() {
            return Err(format!("invalid input line `{line}`"));
        }
        let param = param_str
            .parse::<i64>()
            .map_err(|_| format!("distance must be an integer, found `{param_str}`"))?;
        let command = match direction {
            "forward" => Command::Forward(param),
            "up" => Command::Up(param),
            "down" => Command::Down(param),
            _ => return Err(format!("invalid direction `{direction}`")),
        };
        commands.push(command);
    }
    Ok(commands)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let commands = parse_input(input)?;
    // ---------- Part 1
    let mut x = 0i64;
    let mut y = 0i64;
    for command in &commands {
        match *command {
            Command::Forward(param) => x += param,
            Command::Up(param) => y -= param,
            Command::Down(param) => y += param,
        }
    }
    let ans1 = x * y;
    // ---------- Part 2
    let mut x = 0i64;
    let mut y = 0i64;
    let mut aim = 0i64;
    for command in &commands {
        match *command {
            Command::Forward(param) => {
                x += param;
                y += param * aim;
            }
            Command::Up(param) => aim -= param,
            Command::Down(param) => aim += param,
        }
    }
    let ans2 = x * y;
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
    fn invalid_direction() {
        test_invalid_msg(&["sideways 3"], solve, "invalid direction");
    }

    #[test]
    fn invalid_distance() {
        test_invalid_msg(&["forward abc"], solve, "distance must be an integer");
    }
}
