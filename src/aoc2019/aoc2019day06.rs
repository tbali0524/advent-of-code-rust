//! [aoc](https://adventofcode.com/2019/day/6)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 6,
        title: "Universal Orbit Map",
        solution: ("247089", "442"),
        example_solutions: vec![("42", "0"), ("0", "4")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut orbits: HashMap<String, String> = HashMap::new();
    for line in input {
        let parts = line.split(')').collect::<Vec<_>>();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            Err(format!("invalid orbit entry `{line}`"))?;
        }
        if orbits
            .insert(parts[1].to_string(), parts[0].to_string())
            .is_some()
        {
            Err(format!("duplicate orbit for `{}`", parts[1]))?;
        }
    }
    // ---------- Part 1
    let mut counts = HashMap::new();
    let mut ans1 = 0i64;
    for planet in orbits.keys() {
        ans1 += count_orbit(planet, &orbits, &mut counts);
    }
    // ---------- Part 2
    let mut ans2 = 0i64;
    if !orbits.contains_key("YOU") {
        return Ok((ans1.to_string(), ans2.to_string()));
    }
    let mut visited_at: HashMap<String, i64> = HashMap::new();
    let mut step = 0i64;
    let mut planet = String::from("YOU");
    while let Some(center) = orbits.get(&planet) {
        planet = center.clone();
        visited_at.insert(planet.clone(), step);
        step += 1;
    }
    step = 0;
    planet = String::from("SAN");
    loop {
        let Some(center) = orbits.get(&planet) else {
            return Err("invalid input: SAN orbit chain does not reach YOU chain".into());
        };
        planet = center.clone();
        if let Some(&visited_step) = visited_at.get(&planet) {
            ans2 = visited_step + step;
            break;
        }
        step += 1;
    }
    Ok((ans1.to_string(), ans2.to_string()))
}

fn count_orbit(
    planet: &str,
    orbits: &HashMap<String, String>,
    memo: &mut HashMap<String, i64>,
) -> i64 {
    if let Some(&count) = memo.get(planet) {
        return count;
    }
    let Some(center) = orbits.get(planet) else {
        return 0;
    };
    let count = count_orbit(center, orbits, memo) + 1;
    memo.insert(planet.to_string(), count);
    count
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_orbit_entry() {
        test_invalid_msg(&["COM-B"], solve, "invalid orbit entry");
    }

    #[test]
    fn invalid_duplicate_orbit() {
        test_invalid_msg(&["COM)B", "COM)C", "D)B"], solve, "duplicate orbit");
    }
}
