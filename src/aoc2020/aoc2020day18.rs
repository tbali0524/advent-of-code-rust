//! [aoc](https://adventofcode.com/2020/day/18)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 18,
        title: "Operation Order",
        solution: ("12956356593940", "94240043727614"),
        example_solutions: vec![("71", "231"), ("13632", "23340")],
        solve_method: SolveMethod::AITranslated,
    }
}

fn skip_space(bytes: &[u8], from: usize) -> usize {
    let mut pos = from;
    while pos < bytes.len() && bytes[pos] == b' ' {
        pos += 1;
    }
    pos
}

fn get_close_par_pos(bytes: &[u8], from: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (idx, &b) in bytes.iter().enumerate().skip(from) {
        if b == b'(' {
            depth += 1;
        } else if b == b')' {
            depth -= 1;
            if depth < 0 {
                return None;
            }
            if depth == 0 {
                return Some(idx);
            }
        }
    }
    None
}

fn simplify_step(operands: &mut Vec<i64>, operators: &mut Vec<u8>) -> Result<(), String> {
    if operands.len() < 2 || operators.is_empty() {
        return Err("invalid formula".into());
    }
    let operand2 = operands.pop().unwrap();
    let operand1 = operands.pop().unwrap();
    let operator = operators.pop().unwrap();
    let new_operand = match operator {
        b'+' => operand1 + operand2,
        b'*' => operand1 * operand2,
        _ => return Err("invalid formula".into()),
    };
    operands.push(new_operand);
    Ok(())
}

fn evaluate_formula(formula: &str, plus_precedence: i32) -> Result<i64, String> {
    let expr = formula.trim();
    if expr.is_empty() || !expr.is_ascii() {
        return Err("invalid formula".into());
    }
    let bytes = expr.as_bytes();
    let mut operands: Vec<i64> = Vec::new();
    let mut operators: Vec<u8> = Vec::new();
    let mut start = 0;
    loop {
        start = skip_space(bytes, start);
        if start == bytes.len() {
            break;
        }
        if bytes[start] == b'(' {
            let end = get_close_par_pos(bytes, start).ok_or("invalid formula")?;
            let inner = &expr[start + 1..end];
            operands.push(evaluate_formula(inner, plus_precedence)?);
            start = end + 1;
        } else if bytes[start].is_ascii_digit() {
            let mut end = start + 1;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            let value = expr[start..end]
                .parse::<i64>()
                .map_err(|_| "invalid formula")?;
            operands.push(value);
            start = end;
        } else {
            return Err("invalid formula".into());
        }
        start = skip_space(bytes, start);
        if start == bytes.len() {
            break;
        }
        let operator = bytes[start];
        let precedence = match operator {
            b'+' => plus_precedence,
            b'*' => 0,
            _ => return Err("invalid formula".into()),
        };
        while let Some(&top_operator) = operators.last() {
            let top_precedence = if top_operator == b'+' {
                plus_precedence
            } else {
                0
            };
            if precedence <= top_precedence {
                simplify_step(&mut operands, &mut operators)?;
            } else {
                break;
            }
        }
        operators.push(operator);
        start += 1;
    }
    while !operators.is_empty() {
        simplify_step(&mut operands, &mut operators)?;
    }
    if operands.len() != 1 {
        return Err("invalid formula".into());
    }
    Ok(operands[0])
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    // ---------- Part 1 + 2
    let mut ans1 = 0i64;
    let mut ans2 = 0i64;
    for &line in input {
        ans1 += evaluate_formula(line, 0)?;
        ans2 += evaluate_formula(line, 1)?;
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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_empty_formula() {
        test_invalid_msg(&[""], solve, "invalid formula");
    }

    #[test]
    fn invalid_character() {
        test_invalid_msg(&["1 + x"], solve, "invalid formula");
    }

    #[test]
    fn invalid_parentheses() {
        test_invalid_msg(&["(1 + 2"], solve, "invalid formula");
    }

    #[test]
    fn invalid_operator_position() {
        test_invalid_msg(&["1 + * 2"], solve, "invalid formula");
    }
}
