//! [aoc](https://adventofcode.com/2022/day/13)

use std::cmp::Ordering;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 13,
        title: "Distress Signal",
        solution: ("5825", "24477"),
        example_solutions: vec![("13", "140")],
        solve_method: SolveMethod::AITranslated,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Item {
    Int(i64),
    List(Vec<Item>),
}

fn parse_item(bytes: &[u8], pos: &mut usize) -> Result<Item, String> {
    if *pos >= bytes.len() {
        return Err("unexpected end of packet".into());
    }
    match bytes[*pos] {
        b'[' => {
            *pos += 1;
            let mut items = Vec::new();
            if *pos < bytes.len() && bytes[*pos] == b']' {
                *pos += 1;
                return Ok(Item::List(items));
            }
            loop {
                items.push(parse_item(bytes, pos)?);
                if *pos >= bytes.len() {
                    return Err("unterminated list in packet".into());
                }
                match bytes[*pos] {
                    b',' => {
                        *pos += 1;
                    }
                    b']' => {
                        *pos += 1;
                        break;
                    }
                    _ => {
                        return Err(format!(
                            "expected `,` or `]` in packet at position {}",
                            *pos
                        ));
                    }
                }
            }
            Ok(Item::List(items))
        }
        b'-' | b'0'..=b'9' => {
            let start = *pos;
            if bytes[*pos] == b'-' {
                *pos += 1;
            }
            let digits_start = *pos;
            while *pos < bytes.len() && bytes[*pos].is_ascii_digit() {
                *pos += 1;
            }
            if *pos == digits_start {
                return Err("invalid integer in packet".into());
            }
            let token = std::str::from_utf8(&bytes[start..*pos])
                .map_err(|_| "invalid packet encoding".to_string())?;
            let value = token
                .parse::<i64>()
                .map_err(|_| format!("integer out of range in packet: `{token}`"))?;
            Ok(Item::Int(value))
        }
        byte => Err(format!(
            "unexpected character `{}` in packet at position {}",
            byte as char, *pos
        )),
    }
}

fn parse_packet(s: &str) -> Result<Item, String> {
    if s.is_empty() {
        return Err("packet must not be empty".into());
    }
    let bytes = s.as_bytes();
    let mut pos = 0;
    let item = parse_item(bytes, &mut pos)?;
    if pos != bytes.len() {
        return Err(format!("unexpected trailing characters in packet `{s}`"));
    }
    if !matches!(&item, Item::List(_)) {
        return Err(format!("packet must be a list, found `{s}`"));
    }
    Ok(item)
}

fn parse_pairs(input: &[&str]) -> Result<Vec<(Item, Item)>, String> {
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    if (input.len() + 1) % 3 != 0 {
        return Err("input must be pairs of packets separated by blank lines".into());
    }
    let count_pairs = (input.len() + 1) / 3;
    let mut pairs = Vec::with_capacity(count_pairs);
    for i in 0..count_pairs {
        if i + 1 < count_pairs && !input[i * 3 + 2].is_empty() {
            return Err(format!(
                "packet pairs must be separated by a blank line, found `{}`",
                input[i * 3 + 2]
            ));
        }
        pairs.push((parse_packet(input[i * 3])?, parse_packet(input[i * 3 + 1])?));
    }
    Ok(pairs)
}

fn compare(a: &Item, b: &Item) -> Ordering {
    match (a, b) {
        (Item::Int(x), Item::Int(y)) => x.cmp(y),
        (Item::List(xs), Item::List(ys)) => {
            for (x, y) in xs.iter().zip(ys.iter()) {
                let result = compare(x, y);
                if result != Ordering::Equal {
                    return result;
                }
            }
            xs.len().cmp(&ys.len())
        }
        (Item::List(_), Item::Int(_)) => compare(a, &Item::List(vec![b.clone()])),
        (Item::Int(_), Item::List(_)) => compare(&Item::List(vec![a.clone()]), b),
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let pairs = parse_pairs(input)?;
    // ---------- Part 1
    let mut ans1 = 0usize;
    for (idx, (left, right)) in pairs.iter().enumerate() {
        if compare(left, right) == Ordering::Less {
            ans1 += idx + 1;
        }
    }
    // ---------- Part 2
    let mut items = Vec::with_capacity(pairs.len() * 2 + 2);
    for (idx, (left, right)) in pairs.iter().enumerate() {
        items.push((left.clone(), input[idx * 3]));
        items.push((right.clone(), input[idx * 3 + 1]));
    }
    items.push((parse_packet("[[2]]")?, "[[2]]"));
    items.push((parse_packet("[[6]]")?, "[[6]]"));
    items.sort_by(|(a, _), (b, _)| compare(a, b));
    let mut ans2 = 1usize;
    for (idx, (_, raw)) in items.iter().enumerate() {
        if *raw == "[[2]]" || *raw == "[[6]]" {
            ans2 *= idx + 1;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_pair_count() {
        test_invalid_msg(
            &["[1]", "[2]", "", "[3]"],
            solve,
            "input must be pairs of packets separated by blank lines",
        );
    }

    #[test]
    fn invalid_separator() {
        test_invalid_msg(
            &["[1]", "[2]", "not blank", "[3]", "[4]"],
            solve,
            "packet pairs must be separated by a blank line",
        );
    }

    #[test]
    fn invalid_not_list() {
        test_invalid_msg(&["1", "[2]"], solve, "packet must be a list");
    }

    #[test]
    fn invalid_packet_syntax() {
        test_invalid_msg(&["[1,]", "[]"], solve, "unexpected character");
    }

    #[test]
    fn invalid_unterminated() {
        test_invalid_msg(&["[[1]", "[]"], solve, "unterminated list in packet");
    }

    #[test]
    fn invalid_trailing() {
        test_invalid_msg(&["[1]x", "[]"], solve, "unexpected trailing characters");
    }
}
