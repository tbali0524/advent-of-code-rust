//! [aoc](https://adventofcode.com/2022/day/11)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 11,
        title: "Monkey in the Middle",
        solution: ("121450", "28244037010"),
        example_solutions: vec![("10605", "2713310158")],
        solve_method: SolveMethod::AITranslated,
    }
}

#[derive(Clone)]
struct Monkey {
    items: Vec<i128>,
    operator: char,
    operand: i128,
    test_operand: i128,
    true_target: usize,
    false_target: usize,
    inspections: u64,
}

fn parse_items(s: &str) -> Result<Vec<i128>, String> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(", ")
        .map(|token| {
            token.parse::<i128>().map_err(|_| {
                format!("starting items must be comma-separated integers, found `{s}`")
            })
        })
        .collect()
}

fn parse_monkeys(input: &[&str]) -> Result<Vec<Monkey>, String> {
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    if (input.len() + 1) % 7 != 0 {
        return Err("input must consist of 7-line monkey blocks separated by blank lines".into());
    }
    let count = (input.len() + 1) / 7;
    let mut monkeys = Vec::with_capacity(count);
    for i in 0..count {
        let base = i * 7;
        let header = input[base];
        if !header.starts_with("Monkey ") || !header.ends_with(':') {
            return Err(format!("invalid monkey header `{header}`"));
        }
        let id_str = &header["Monkey ".len()..header.len() - 1];
        let id = id_str
            .parse::<usize>()
            .map_err(|_| format!("invalid monkey id in `{header}`"))?;
        if id != i {
            return Err(format!("monkey id must be {i}, found `{header}`"));
        }
        let items_line = input[base + 1];
        let items_str = items_line
            .strip_prefix("  Starting items: ")
            .ok_or_else(|| {
                format!(
                    "starting items line must start with `  Starting items: `, found `{items_line}`"
                )
            })?;
        let items = parse_items(items_str)?;
        let op_line = input[base + 2];
        let op_str = op_line
            .strip_prefix("  Operation: new = old ")
            .ok_or_else(|| {
                format!(
                    "operation line must start with `  Operation: new = old `, found `{op_line}`"
                )
            })?;
        let (operator, operand) = {
            let (op_part, value_part) = op_str.split_once(' ').ok_or_else(|| {
                format!("operation must be `old * N`, `old + N` or `old`, found `{op_line}`")
            })?;
            if value_part == "old" {
                ('^', 2)
            } else {
                let operator = match op_part {
                    "+" => '+',
                    "*" => '*',
                    _ => {
                        return Err(format!(
                            "operation must be `old * N`, `old + N` or `old`, found `{op_line}`"
                        ));
                    }
                };
                let operand = value_part.parse::<i128>().map_err(|_| {
                    format!("operation operand must be an integer, found `{op_line}`")
                })?;
                (operator, operand)
            }
        };
        let test_line = input[base + 3];
        let divisor_str = test_line
            .strip_prefix("  Test: divisible by ")
            .ok_or_else(|| {
                format!("test line must start with `  Test: divisible by `, found `{test_line}`")
            })?;
        let test_operand = divisor_str
            .parse::<i128>()
            .map_err(|_| format!("test divisor must be a positive integer, found `{test_line}`"))?;
        if test_operand <= 0 {
            return Err(format!(
                "test divisor must be a positive integer, found `{test_line}`"
            ));
        }
        let true_line = input[base + 4];
        let true_str = true_line
            .strip_prefix("    If true: throw to monkey ")
            .ok_or_else(|| {
                format!(
                    "true branch line must start with `    If true: throw to monkey `, found `{true_line}`"
                )
            })?;
        let true_target = true_str.parse::<usize>().map_err(|_| {
            format!("true target monkey must be a non-negative integer, found `{true_line}`")
        })?;
        if true_target >= count {
            return Err(format!(
                "true target monkey {true_target} is out of range (only {count} monkeys)"
            ));
        }
        let false_line = input[base + 5];
        let false_str = false_line
            .strip_prefix("    If false: throw to monkey ")
            .ok_or_else(|| {
                format!(
                    "false branch line must start with `    If false: throw to monkey `, found `{false_line}`"
                )
            })?;
        let false_target = false_str.parse::<usize>().map_err(|_| {
            format!("false target monkey must be a non-negative integer, found `{false_line}`")
        })?;
        if false_target >= count {
            return Err(format!(
                "false target monkey {false_target} is out of range (only {count} monkeys)"
            ));
        }
        if i + 1 < count && !input[base + 6].is_empty() {
            return Err(format!(
                "monkey blocks must be separated by a blank line, found `{}`",
                input[base + 6]
            ));
        }
        monkeys.push(Monkey {
            items,
            operator,
            operand,
            test_operand,
            true_target,
            false_target,
            inspections: 0,
        });
    }
    Ok(monkeys)
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

fn lcm(a: i128, b: i128) -> i128 {
    let g = gcd(a, b);
    if g == 0 { 0 } else { (a.abs() / g) * b.abs() }
}

fn simulate(start_monkeys: &[Monkey], count_turns: usize, worry_divide: i128) -> u128 {
    let mut monkeys = start_monkeys.to_vec();
    let mut worry_modulo: i128 = 1;
    for monkey in start_monkeys {
        worry_modulo = lcm(worry_modulo, monkey.test_operand);
    }
    for _ in 0..count_turns {
        for i in 0..monkeys.len() {
            let items = std::mem::take(&mut monkeys[i].items);
            monkeys[i].inspections += items.len() as u64;
            let operator = monkeys[i].operator;
            let operand = monkeys[i].operand;
            let test_operand = monkeys[i].test_operand;
            let true_target = monkeys[i].true_target;
            let false_target = monkeys[i].false_target;
            for item in items {
                let mut item = match operator {
                    '+' => item + operand,
                    '*' => item * operand,
                    '^' => item * item,
                    _ => item,
                };
                item = (item / worry_divide) % worry_modulo;
                let target = if item % test_operand == 0 {
                    true_target
                } else {
                    false_target
                };
                monkeys[target].items.push(item);
            }
            // The PHP loop resets the monkey's item list after its turn, which
            // also discards any item that the monkey threw to itself.
            monkeys[i].items.clear();
        }
    }
    let mut inspections = monkeys.iter().map(|m| m.inspections).collect::<Vec<_>>();
    inspections.sort_unstable_by(|a, b| b.cmp(a));
    let first = inspections.first().copied().unwrap_or(0) as u128;
    let second = inspections.get(1).copied().unwrap_or(1) as u128;
    first * second
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let start_monkeys = parse_monkeys(input)?;
    // ---------- Part 1
    let ans1 = simulate(&start_monkeys, 20, 3);
    // ---------- Part 2
    let ans2 = simulate(&start_monkeys, 10_000, 1);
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
    fn invalid_line_count() {
        test_invalid_msg(
            &["Monkey 0:", "  Starting items: 79"],
            solve,
            "input must consist of 7-line monkey blocks separated by blank lines",
        );
    }

    #[test]
    fn invalid_monkey_id() {
        test_invalid_msg(
            &[
                "Monkey X:",
                "  Starting items: 79",
                "  Operation: new = old * 19",
                "  Test: divisible by 23",
                "    If true: throw to monkey 0",
                "    If false: throw to monkey 0",
            ],
            solve,
            "invalid monkey id",
        );
    }

    #[test]
    fn invalid_items() {
        test_invalid_msg(
            &[
                "Monkey 0:",
                "  Starting items: 79, x",
                "  Operation: new = old * 19",
                "  Test: divisible by 23",
                "    If true: throw to monkey 0",
                "    If false: throw to monkey 0",
            ],
            solve,
            "starting items must be comma-separated integers",
        );
    }

    #[test]
    fn invalid_operation() {
        test_invalid_msg(
            &[
                "Monkey 0:",
                "  Starting items: 79",
                "  Operation: new = old / 2",
                "  Test: divisible by 23",
                "    If true: throw to monkey 0",
                "    If false: throw to monkey 0",
            ],
            solve,
            "operation must be `old * N`, `old + N` or `old`",
        );
    }

    #[test]
    fn invalid_divisor() {
        test_invalid_msg(
            &[
                "Monkey 0:",
                "  Starting items: 79",
                "  Operation: new = old * 19",
                "  Test: divisible by 0",
                "    If true: throw to monkey 0",
                "    If false: throw to monkey 0",
            ],
            solve,
            "test divisor must be a positive integer",
        );
    }

    #[test]
    fn invalid_target() {
        test_invalid_msg(
            &[
                "Monkey 0:",
                "  Starting items: 79",
                "  Operation: new = old * 19",
                "  Test: divisible by 23",
                "    If true: throw to monkey 5",
                "    If false: throw to monkey 0",
            ],
            solve,
            "true target monkey 5 is out of range",
        );
    }
}
