//! [aoc](https://adventofcode.com/2020/day/4)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 4,
        title: "Passport Processing",
        solution: ("245", "133"),
        example_solutions: vec![("2", "0"), ("0", "4")],
        solve_method: SolveMethod::AITranslated,
    }
}

type Passport<'a> = HashMap<&'a str, &'a str>;

fn parse_input<'a>(input: PuzzleInput<'a>) -> Result<Vec<Passport<'a>>, PuzzleError> {
    let mut passports = Vec::new();
    let mut passport = Passport::new();
    for &line in input {
        if line.is_empty() {
            passports.push(std::mem::take(&mut passport));
            continue;
        }
        for item in line.split(' ') {
            let fields = item.split(':').collect::<Vec<_>>();
            if fields.len() != 2 {
                return Err(PuzzleError::from("invalid passport field"));
            }
            passport.insert(fields[0], fields[1]);
        }
    }
    if !passport.is_empty() {
        passports.push(passport);
    }
    Ok(passports)
}

fn year_in_range(value: &str, min: u32, max: u32) -> bool {
    matches!(value.parse::<u32>(), Ok(year) if year >= min && year <= max)
}

fn is_valid_field(key: &str, value: &str) -> bool {
    match key {
        "byr" => year_in_range(value, 1920, 2002),
        "iyr" => year_in_range(value, 2010, 2020),
        "eyr" => year_in_range(value, 2020, 2030),
        "hgt" => {
            if let Some(number) = value.strip_suffix("cm") {
                matches!(number.parse::<u32>(), Ok(h) if (150..=193).contains(&h))
            } else if let Some(number) = value.strip_suffix("in") {
                matches!(number.parse::<u32>(), Ok(h) if (59..=76).contains(&h))
            } else {
                false
            }
        }
        "hcl" => {
            value.len() == 7
                && value.starts_with('#')
                && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
        }
        "ecl" => matches!(value, "amb" | "blu" | "brn" | "gry" | "grn" | "hzl" | "oth"),
        "pid" => value.len() == 9 && value.bytes().all(|b| b.is_ascii_digit()),
        "cid" => true,
        _ => false,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let passports = parse_input(input)?;
    // ---------- Part 1
    let ans1 = passports
        .iter()
        .filter(|passport| passport.len() >= 7 + usize::from(passport.contains_key("cid")))
        .count();
    // ---------- Part 2
    let mut ans2 = 0;
    for passport in &passports {
        if passport.len() < 7 + usize::from(passport.contains_key("cid")) {
            continue;
        }
        let mut is_ok = true;
        for (&key, &value) in passport {
            if !is_valid_field(key, value) {
                is_ok = false;
                break;
            }
        }
        if is_ok {
            ans2 += 1;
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
    fn invalid_missing_colon() {
        test_invalid_msg(&["byr"], solve, "invalid passport field");
    }

    #[test]
    fn invalid_extra_colon() {
        test_invalid_msg(&["byr:2000:extra"], solve, "invalid passport field");
    }
}
