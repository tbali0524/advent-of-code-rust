//! [aoc](https://adventofcode.com/2020/day/13)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 13,
        title: "Shuttle Search",
        solution: ("261", "807435693182510"),
        example_solutions: vec![("295", "1068781")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 2 {
        return Err("input must have two lines".into());
    }
    let time = input[0]
        .parse::<i64>()
        .map_err(|_| format!("invalid timestamp `{}`", input[0]))?;
    let mut buses: Vec<(usize, i64)> = Vec::new();
    for (pos, token) in input[1].split(',').enumerate() {
        if token == "x" {
            continue;
        }
        let id = token
            .parse::<i64>()
            .map_err(|_| format!("invalid bus id `{token}`"))?;
        if id <= 0 {
            return Err(format!("bus id must be positive, found `{token}`").into());
        }
        buses.push((pos, id));
    }
    if buses.is_empty() {
        return Err("Invalid input".into());
    }
    // ---------- Part 1
    let mut min_wait = i64::MAX;
    let mut best_id = 0i64;
    for &(_, id) in &buses {
        let wait = (id - (time % id)) % id;
        if wait < min_wait {
            min_wait = wait;
            best_id = id;
        }
    }
    let ans1 = best_id * min_wait;
    // ---------- Part 2
    buses.sort_by_key(|&(_, id)| std::cmp::Reverse(id));
    let mut remainders = Vec::with_capacity(buses.len());
    let mut modulos = Vec::with_capacity(buses.len());
    for &(pos, id) in &buses {
        let mut remainder = (id - pos as i64) % id;
        if remainder < 0 {
            remainder += id;
        }
        remainders.push(remainder);
        modulos.push(id);
    }
    let mut from = remainders[0];
    let mut step = modulos[0];
    let mut cand = 0i64;
    for i in 1..buses.len() {
        let rem = remainders[i];
        let modulus = modulos[i];
        cand = from;
        loop {
            if cand % modulus == rem {
                break;
            }
            cand += step;
        }
        from = cand;
        step *= modulus;
    }
    let ans2 = cand;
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
    fn invalid_line_count() {
        test_invalid_msg(&["939"], solve, "input must have two lines");
    }

    #[test]
    fn invalid_timestamp() {
        test_invalid_msg(&["abc", "7,13"], solve, "invalid timestamp");
    }

    #[test]
    fn invalid_bus_id() {
        test_invalid_msg(&["939", "7,x,foo"], solve, "invalid bus id");
    }

    #[test]
    fn invalid_no_buses() {
        test_invalid_msg(&["939", "x,x"], solve, "Invalid input");
    }
}
