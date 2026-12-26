//! [aoc](https://adventofcode.com/2022/day/20)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 20,
        title: "Grove Positioning System",
        solution: ("2203", "6641234038999"),
        example_solutions: vec![("3", "1623178306")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MULTIPLIER_PART2: i64 = 811_589_153;
const COUNT_MIX_PART2: i32 = 10;

struct ListItem {
    value: i64,
    prev: usize,
    next: usize,
}

fn create_list(data: &[i64], multiplier: i64) -> Vec<ListItem> {
    let n = data.len();
    let mut list_items = data
        .iter()
        .map(|&value| ListItem {
            value: value * multiplier,
            prev: 0,
            next: 0,
        })
        .collect::<Vec<_>>();
    for (i, item) in list_items.iter_mut().enumerate() {
        item.prev = (i + n - 1) % n;
        item.next = (i + 1) % n;
    }
    list_items
}

fn get_zero_index(list_items: &[ListItem]) -> Option<usize> {
    list_items.iter().position(|item| item.value == 0)
}

/// Get the item index off by `delta` positions (left or right).
fn nth(list_items: &[ListItem], mut idx: usize, delta: i64) -> usize {
    if delta >= 0 {
        let mut remaining = delta;
        while remaining > 0 {
            idx = list_items[idx].next;
            remaining -= 1;
        }
    } else {
        let mut remaining = -delta + 1;
        while remaining > 0 {
            idx = list_items[idx].prev;
            remaining -= 1;
        }
    }
    idx
}

fn mix(list_items: &mut [ListItem], count: i32) {
    let n = list_items.len();
    let modulus = n as i64 - 1;
    for _ in 0..count {
        for idx in 0..n {
            let move_by = list_items[idx].value % modulus;
            if move_by == 0 {
                continue;
            }
            let nth_item = nth(list_items, idx, move_by);
            let prev = list_items[idx].prev;
            let next = list_items[idx].next;
            list_items[prev].next = next;
            list_items[next].prev = prev;
            let nth_next = list_items[nth_item].next;
            list_items[idx].next = nth_next;
            list_items[nth_next].prev = idx;
            list_items[idx].prev = nth_item;
            list_items[nth_item].next = idx;
        }
    }
}

fn get_coord(list_items: &[ListItem], zero_idx: usize) -> i64 {
    let modulus = list_items.len() as i64;
    let idx1 = nth(list_items, zero_idx, 1000 % modulus);
    let idx2 = nth(list_items, zero_idx, 2000 % modulus);
    let idx3 = nth(list_items, zero_idx, 3000 % modulus);
    list_items[idx1].value + list_items[idx2].value + list_items[idx3].value
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut data = Vec::with_capacity(input.len());
    for &line in input {
        data.push(
            line.parse::<i64>()
                .map_err(|_| format!("each line must contain an integer, found `{line}`"))?,
        );
    }
    if data.len() < 2 {
        return Err("input must contain at least two numbers".into());
    }
    // ---------- Part 1
    let mut list_items = create_list(&data, 1);
    let zero_idx =
        get_zero_index(&list_items).ok_or_else(|| "input must contain the number 0".to_string())?;
    mix(&mut list_items, 1);
    let ans1 = get_coord(&list_items, zero_idx);
    // ---------- Part 2
    let mut list_items = create_list(&data, MULTIPLIER_PART2);
    let zero_idx =
        get_zero_index(&list_items).ok_or_else(|| "input must contain the number 0".to_string())?;
    mix(&mut list_items, COUNT_MIX_PART2);
    let ans2 = get_coord(&list_items, zero_idx);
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
    fn invalid_integer() {
        test_invalid_msg(
            &["1", "abc", "0"],
            solve,
            "each line must contain an integer",
        );
    }

    #[test]
    fn invalid_too_short() {
        test_invalid_msg(&["0"], solve, "input must contain at least two numbers");
    }

    #[test]
    fn invalid_missing_zero() {
        test_invalid_msg(&["1", "2"], solve, "input must contain the number 0");
    }
}
