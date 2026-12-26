//! [aoc](https://adventofcode.com/2018/day/4)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::BTreeMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 4,
        title: "Repose Record",
        solution: ("19830", "43695"),
        example_solutions: vec![("240", "4455")],
        solve_method: SolveMethod::AITranslated,
    }
}

enum Event {
    Guard(i64),
    FallAsleep(usize),
    WakeUp(usize),
}

fn parse_line(line: &str) -> Result<Event, String> {
    let invalid = format!("invalid log line: `{line}`");
    if line.len() < 27 || !line.is_ascii() {
        return Err(invalid);
    }
    let b = line.as_bytes();
    let digits_ok = b[1..5].iter().all(|c| c.is_ascii_digit())
        && b[6..8].iter().all(|c| c.is_ascii_digit())
        && b[9..11].iter().all(|c| c.is_ascii_digit())
        && b[12..14].iter().all(|c| c.is_ascii_digit())
        && b[15..17].iter().all(|c| c.is_ascii_digit());
    if !digits_ok
        || b[0] != b'['
        || b[5] != b'-'
        || b[8] != b'-'
        || b[11] != b' '
        || b[14] != b':'
        || b[17] != b']'
        || b[18] != b' '
    {
        return Err(invalid);
    }
    let month = line[6..8].parse::<u32>().map_err(|_| invalid.clone())?;
    let day = line[9..11].parse::<u32>().map_err(|_| invalid.clone())?;
    let hour = line[12..14].parse::<u32>().map_err(|_| invalid.clone())?;
    let minute = line[15..17].parse::<u32>().map_err(|_| invalid.clone())?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return Err(invalid);
    }
    let action = &line[19..];
    if let Some(rest) = action.strip_prefix("Guard #") {
        let Some(id_token) = rest.split_whitespace().next() else {
            return Err(invalid);
        };
        let guard = id_token.parse::<i64>().map_err(|_| invalid.clone())?;
        if guard < 0 || rest[id_token.len()..].trim() != "begins shift" {
            return Err(invalid);
        }
        return Ok(Event::Guard(guard));
    }
    if action == "falls asleep" {
        return Ok(Event::FallAsleep(minute as usize));
    }
    if action == "wakes up" {
        return Ok(Event::WakeUp(minute as usize));
    }
    Err(invalid)
}

fn best_minute(counts: &[u32; 60]) -> (usize, u32) {
    let mut best_min = 0usize;
    let mut best_count = counts[0];
    for (minute, &count) in counts.iter().enumerate().skip(1) {
        if count > best_count {
            best_count = count;
            best_min = minute;
        }
    }
    (best_min, best_count)
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut lines = input.to_vec();
    lines.sort_unstable();
    let mut guard: Option<i64> = None;
    let mut last_fall: Option<usize> = None;
    let mut total_sleeps: BTreeMap<i64, i64> = BTreeMap::new();
    let mut count_sleeping_at: BTreeMap<i64, [u32; 60]> = BTreeMap::new();
    for line in lines {
        match parse_line(line)? {
            Event::Guard(id) => guard = Some(id),
            Event::FallAsleep(minute) => last_fall = Some(minute),
            Event::WakeUp(minute) => {
                let Some(guard_id) = guard else {
                    return Err("invalid log sequence: wake up before guard begins shift".into());
                };
                let Some(fall_minute) = last_fall else {
                    return Err("invalid log sequence: wake up without falling asleep".into());
                };
                if minute < fall_minute {
                    return Err("invalid log sequence: wake up before falling asleep".into());
                }
                *total_sleeps.entry(guard_id).or_insert(0) += (minute - fall_minute) as i64;
                let counts = count_sleeping_at.entry(guard_id).or_insert([0u32; 60]);
                for count in &mut counts[fall_minute..minute] {
                    *count += 1;
                }
                last_fall = None;
            }
        }
    }
    if total_sleeps.is_empty() || count_sleeping_at.is_empty() {
        Err("invalid input: no completed sleep intervals")?;
    }
    // ---------- Part 1
    let mut best_guard1 = 0i64;
    let mut best_sleep = -1i64;
    for (&guard_id, &sleeps) in &total_sleeps {
        if sleeps > best_sleep {
            best_sleep = sleeps;
            best_guard1 = guard_id;
        }
    }
    let counts1 = count_sleeping_at
        .get(&best_guard1)
        .ok_or("invalid input: missing sleep counts")?;
    let (best_min1, _) = best_minute(counts1);
    let ans1 = best_guard1 * best_min1 as i64;
    // ---------- Part 2
    let mut best_guard2 = 0i64;
    let mut best_min2 = 0usize;
    let mut best_count2 = 0u32;
    for (&guard_id, counts) in &count_sleeping_at {
        let (minute, count) = best_minute(counts);
        if count > best_count2 {
            best_count2 = count;
            best_min2 = minute;
            best_guard2 = guard_id;
        }
    }
    let ans2 = best_guard2 * best_min2 as i64;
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
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_log_line() {
        test_invalid_msg(&["not a log line"], solve, "invalid log line");
    }

    #[test]
    fn invalid_wake_without_sleep() {
        test_invalid_msg(
            &[
                "[1518-11-01 00:00] Guard #10 begins shift",
                "[1518-11-01 00:05] wakes up",
            ],
            solve,
            "invalid log sequence",
        );
    }
}
