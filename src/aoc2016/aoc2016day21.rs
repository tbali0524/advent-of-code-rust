//! [aoc](https://adventofcode.com/2016/day/21)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2016,
        day: 21,
        title: "Scrambled Letters and Hash",
        solution: ("bfheacgd", "gcehdbfa"),
        example_solutions: vec![("decab", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_position(s: &str, len: usize) -> Result<usize, PuzzleError> {
    let pos = s.parse::<usize>().map_err(|_| "invalid position")?;
    if pos >= len {
        Err("invalid position")?;
    }
    Ok(pos)
}

fn parse_letter(s: &str) -> Result<char, PuzzleError> {
    let mut chars = s.chars();
    let c = chars.next().ok_or("invalid letter")?;
    if chars.next().is_some() {
        Err("invalid letter")?;
    }
    Ok(c)
}

fn execute(s: &str, instruction: &str, reverse: bool) -> Result<String, PuzzleError> {
    let a = instruction.split_whitespace().collect::<Vec<_>>();
    if a.is_empty() {
        Err("invalid instruction")?;
    }
    let mut chars = s.chars().collect::<Vec<char>>();
    let len = chars.len();
    if instruction.starts_with("swap position ") {
        if a.len() != 6 || a[1] != "position" || a[3] != "with" || a[4] != "position" {
            Err("invalid instruction")?;
        }
        let pos1 = parse_position(a[2], len)?;
        let pos2 = parse_position(a[5], len)?;
        chars.swap(pos1, pos2);
        return Ok(chars.into_iter().collect());
    }
    if instruction.starts_with("swap letter ") {
        if a.len() != 6 || a[1] != "letter" || a[3] != "with" || a[4] != "letter" {
            Err("invalid instruction")?;
        }
        let ch1 = parse_letter(a[2])?;
        let ch2 = parse_letter(a[5])?;
        let pos1 = chars
            .iter()
            .position(|&c| c == ch1)
            .ok_or("invalid letter")?;
        let pos2 = chars
            .iter()
            .position(|&c| c == ch2)
            .ok_or("invalid letter")?;
        chars.swap(pos1, pos2);
        return Ok(chars.into_iter().collect());
    }
    if instruction.starts_with("rotate left ") {
        if a.len() != 4 || a[1] != "left" || (a[3] != "step" && a[3] != "steps") {
            Err("invalid instruction")?;
        }
        let by = a[2]
            .parse::<usize>()
            .map_err(|_| "invalid number of steps")?
            % len;
        if reverse {
            chars.rotate_right(by);
        } else {
            chars.rotate_left(by);
        }
        return Ok(chars.into_iter().collect());
    }
    if instruction.starts_with("rotate right ") {
        if a.len() != 4 || a[1] != "right" || (a[3] != "step" && a[3] != "steps") {
            Err("invalid instruction")?;
        }
        let by = a[2]
            .parse::<usize>()
            .map_err(|_| "invalid number of steps")?
            % len;
        if reverse {
            chars.rotate_left(by);
        } else {
            chars.rotate_right(by);
        }
        return Ok(chars.into_iter().collect());
    }
    if instruction.starts_with("rotate based on position of letter ") {
        if a.len() != 7
            || a[1] != "based"
            || a[2] != "on"
            || a[3] != "position"
            || a[4] != "of"
            || a[5] != "letter"
        {
            Err("invalid instruction")?;
        }
        let ch = parse_letter(a[6])?;
        let pos1 = chars
            .iter()
            .position(|&c| c == ch)
            .ok_or("invalid letter")?;
        if reverse {
            let map: &[usize] = if len == 8 {
                &[1, 3, 5, 7, 2, 4, 6, 0]
            } else if len == 5 {
                &[1, 3, 0, 2, 0]
            } else {
                return Err("only strings of 5 or 8 length supported".into());
            };
            let pos2 = map
                .iter()
                .position(|&v| v == pos1)
                .ok_or("only strings of 5 or 8 length supported")?;
            let by = pos2 as isize - pos1 as isize;
            let shift = by.rem_euclid(len as isize) as usize;
            chars.rotate_right(shift);
        } else {
            let by = (if pos1 >= 4 { pos1 + 2 } else { pos1 + 1 }) % len;
            chars.rotate_right(by);
        }
        return Ok(chars.into_iter().collect());
    }
    if instruction.starts_with("reverse positions ") {
        if a.len() != 5 || a[1] != "positions" || a[3] != "through" {
            Err("invalid instruction")?;
        }
        let pos1 = parse_position(a[2], len)?;
        let pos2 = parse_position(a[4], len)?;
        if pos2 < pos1 {
            Err("invalid position")?;
        }
        chars[pos1..=pos2].reverse();
        return Ok(chars.into_iter().collect());
    }
    if instruction.starts_with("move position ") {
        if a.len() != 6 || a[1] != "position" || a[3] != "to" || a[4] != "position" {
            Err("invalid instruction")?;
        }
        let mut pos1 = parse_position(a[2], len)?;
        let mut pos2 = parse_position(a[5], len)?;
        if reverse {
            std::mem::swap(&mut pos1, &mut pos2);
        }
        let ch = chars.remove(pos1);
        chars.insert(pos2, ch);
        return Ok(chars.into_iter().collect());
    }
    Err("invalid instruction".into())
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    // Detect example input by its instruction count.
    let (clear, encrypt) = if input.len() == 8 {
        ("abcde", "decab")
    } else {
        ("abcdefgh", "fbgdceah")
    };
    // ---------- Part 1
    let mut ans1 = clear.to_string();
    for &line in input {
        ans1 = execute(&ans1, line, false)?;
    }
    // ---------- Part 2
    let mut ans2 = encrypt.to_string();
    for &line in input.iter().rev() {
        ans2 = execute(&ans2, line, true)?;
    }
    Ok((ans1, ans2))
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
    fn invalid_instruction() {
        test_invalid_msg(&["foo bar"], solve, "invalid instruction");
    }

    #[test]
    fn invalid_position() {
        test_invalid_msg(
            &["swap position 0 with position 99"],
            solve,
            "invalid position",
        );
    }

    #[test]
    fn invalid_letter() {
        test_invalid_msg(&["swap letter a with letter z"], solve, "invalid letter");
    }
}
