//! [aoc](https://adventofcode.com/2020/day/16)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 16,
        title: "Ticket Translation",
        solution: ("27870", "3173135507987"),
        example_solutions: vec![("71", "0"), ("0", "156")],
        solve_method: SolveMethod::AITranslated,
    }
}

struct FieldValidator {
    name: String,
    min1: i64,
    max1: i64,
    min2: i64,
    max2: i64,
}

impl FieldValidator {
    fn validate(&self, n: i64) -> bool {
        (n >= self.min1 && n <= self.max1) || (n >= self.min2 && n <= self.max2)
    }

    fn validate_array(&self, values: &[i64]) -> bool {
        values.iter().all(|&value| self.validate(value))
    }
}

fn parse_range(range: &str) -> Result<(i64, i64), String> {
    let (min, max) = range
        .split_once('-')
        .ok_or_else(|| format!("invalid range: `{range}`"))?;
    let min = min
        .parse::<i64>()
        .map_err(|_| format!("invalid range: `{range}`"))?;
    let max = max
        .parse::<i64>()
        .map_err(|_| format!("invalid range: `{range}`"))?;
    if min > max {
        return Err(format!("invalid range: `{range}`"));
    }
    Ok((min, max))
}

fn parse_ticket(line: &str, expected_len: usize) -> Result<Vec<i64>, String> {
    let ticket = line
        .split(',')
        .map(|part| {
            part.parse::<i64>()
                .map_err(|_| format!("invalid ticket value: `{part}`"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if ticket.len() != expected_len {
        return Err(format!(
            "invalid ticket length: expected {expected_len}, found {}",
            ticket.len()
        ));
    }
    Ok(ticket)
}

type ParsedInput = (Vec<FieldValidator>, Vec<i64>, Vec<Vec<i64>>);

fn parse_input(input: PuzzleInput) -> Result<ParsedInput, String> {
    let mut validators = Vec::new();
    let mut idx_line = 0;
    while idx_line < input.len() {
        let line = input[idx_line];
        if line.is_empty() {
            idx_line += 1;
            break;
        }
        let (name, ranges) = line
            .split_once(": ")
            .ok_or_else(|| format!("invalid field definition: `{line}`"))?;
        let (range1, range2) = ranges
            .split_once(" or ")
            .ok_or_else(|| format!("invalid field definition: `{line}`"))?;
        let (min1, max1) = parse_range(range1)?;
        let (min2, max2) = parse_range(range2)?;
        validators.push(FieldValidator {
            name: name.to_string(),
            min1,
            max1,
            min2,
            max2,
        });
        idx_line += 1;
    }
    if validators.is_empty() {
        return Err("input must contain at least one field".into());
    }
    if idx_line + 5 > input.len() {
        return Err("invalid input: missing ticket sections".into());
    }
    if input[idx_line] != "your ticket:"
        || !input[idx_line + 2].is_empty()
        || input[idx_line + 3] != "nearby tickets:"
    {
        return Err("invalid input: malformed ticket sections".into());
    }
    let expected_len = validators.len();
    let my_ticket = parse_ticket(input[idx_line + 1], expected_len)?;
    let mut nearby_tickets = Vec::new();
    for &line in &input[idx_line + 4..] {
        nearby_tickets.push(parse_ticket(line, expected_len)?);
    }
    Ok((validators, my_ticket, nearby_tickets))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let (validators, my_ticket, nearby_tickets) = parse_input(input)?;
    // ---------- Part 1 + prepare for Part 2
    let mut ans1 = 0i64;
    let mut valid_tickets = Vec::new();
    for ticket in &nearby_tickets {
        let mut is_ticket_ok = true;
        for &value in ticket {
            let is_ok = validators.iter().any(|v| v.validate(value));
            if !is_ok {
                is_ticket_ok = false;
                ans1 += value;
            }
        }
        if is_ticket_ok {
            valid_tickets.push(ticket.clone());
        }
    }
    // A part-1-only example may have no valid nearby tickets.
    if valid_tickets.is_empty() {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    // ---------- Part 2
    let n = my_ticket.len();
    let mut pos_valid_fields = vec![vec![false; n]; n];
    for idx_pos in 0..n {
        let values_at_pos = valid_tickets
            .iter()
            .map(|ticket| ticket[idx_pos])
            .collect::<Vec<_>>();
        for (idx_field, validator) in validators.iter().enumerate() {
            if validator.validate_array(&values_at_pos) {
                pos_valid_fields[idx_pos][idx_field] = true;
            }
        }
    }
    let mut remaining_pos = vec![true; n];
    let mut pos_to_field_map = vec![usize::MAX; n];
    for _ in 0..n {
        let mut best_pos = None;
        let mut best_count = usize::MAX;
        for idx_pos in 0..n {
            if !remaining_pos[idx_pos] {
                continue;
            }
            let count = pos_valid_fields[idx_pos]
                .iter()
                .filter(|&&possible| possible)
                .count();
            if count < best_count {
                best_count = count;
                best_pos = Some(idx_pos);
            }
        }
        let Some(idx_pos) = best_pos else {
            break;
        };
        if best_count != 1 {
            return Err("No solution found".into());
        }
        let idx_field = pos_valid_fields[idx_pos]
            .iter()
            .position(|&possible| possible)
            .ok_or("No solution found")?;
        pos_to_field_map[idx_pos] = idx_field;
        for idx in 0..n {
            if remaining_pos[idx] {
                pos_valid_fields[idx][idx_field] = false;
            }
        }
        remaining_pos[idx_pos] = false;
    }
    let mut ans2 = 1i64;
    for idx_pos in 0..n {
        let idx_field = pos_to_field_map[idx_pos];
        if idx_field == usize::MAX {
            return Err("No solution found".into());
        }
        if validators[idx_field].name.contains("departure") {
            ans2 *= my_ticket[idx_pos];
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_field_definition() {
        test_invalid_msg(&["class 1-3 or 5-7"], solve, "invalid field definition");
    }

    #[test]
    fn invalid_range() {
        test_invalid_msg(&["class: 1-x or 5-7"], solve, "invalid range");
    }

    #[test]
    fn invalid_missing_sections() {
        test_invalid_msg(&["class: 1-3 or 5-7"], solve, "missing ticket sections");
    }

    #[test]
    fn invalid_ticket_length() {
        test_invalid_msg(
            &[
                "class: 1-3 or 5-7",
                "",
                "your ticket:",
                "1,2",
                "",
                "nearby tickets:",
                "1,2",
            ],
            solve,
            "invalid ticket length",
        );
    }
}
