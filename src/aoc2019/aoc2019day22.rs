//! [aoc](https://adventofcode.com/2019/day/22)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 22,
        title: "Slam Shuffle",
        solution: ("8502", "41685581334351"),
        example_solutions: vec![
            ("369258147", "0"),
            ("3074185296", "0"),
            ("6307418529", "0"),
            ("9258147036", "0"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_CARDS_EXAMPLES: usize = 10;
const MAX_CARDS_PART1: usize = 10_007;
const MAX_CARDS_PART2: i128 = 119_315_717_514_047;
const MAX_SHUFFLES_PART2: i128 = 101_741_582_076_661;
const CARD_TO_SEARCH_PART1: usize = 2019;
const CARD_POSITION_PART2: i128 = 2020;

type ModResult<T> = Result<T, &'static str>;

fn limit(a: i128, modulus: i128) -> i128 {
    let r = a % modulus;
    if r < 0 { r + modulus } else { r }
}

fn add(a: i128, b: i128, modulus: i128) -> i128 {
    limit(limit(a, modulus) + limit(b, modulus), modulus)
}

fn subtract(a: i128, b: i128, modulus: i128) -> i128 {
    limit(limit(a, modulus) - limit(b, modulus), modulus)
}

fn multiply(a: i128, b: i128, modulus: i128) -> i128 {
    limit(limit(a, modulus) * limit(b, modulus), modulus)
}

fn gcd_extended(a: i128, b: i128) -> (i128, i128, i128) {
    if a == 0 {
        return (b, 0, 1);
    }
    let (gcd, x1, y1) = gcd_extended(b % a, a);
    (gcd, y1 - (b / a) * x1, x1)
}

fn inverse(a: i128, modulus: i128) -> ModResult<i128> {
    let a = limit(a, modulus);
    let (gcd, x, _) = gcd_extended(a, modulus);
    if gcd != 1 {
        return Err("division undefined");
    }
    Ok(limit(x, modulus))
}

fn divide(a: i128, b: i128, modulus: i128) -> ModResult<i128> {
    let a = limit(a, modulus);
    let inv = inverse(b, modulus)?;
    Ok(multiply(inv, a, modulus))
}

fn power(mut a: i128, mut b: i128, modulus: i128) -> i128 {
    if modulus == 1 {
        return 0;
    }
    let mut ans = 1;
    a = limit(a, modulus);
    while b != 0 {
        if b & 1 != 0 {
            ans = multiply(ans, a, modulus);
        }
        b >>= 1;
        a = multiply(a, a, modulus);
    }
    ans
}

#[derive(Clone, Copy)]
struct Lcf {
    a: i128,
    b: i128,
    modulus: i128,
}

impl Lcf {
    fn compose(&self, inner: &Lcf) -> ModResult<Lcf> {
        if self.modulus != inner.modulus {
            return Err("composing LCFs must have same modulus");
        }
        Ok(Lcf {
            a: multiply(inner.a, self.a, self.modulus),
            b: add(
                multiply(inner.b, self.a, self.modulus),
                self.b,
                self.modulus,
            ),
            modulus: self.modulus,
        })
    }

    fn apply(&self, x: i128) -> i128 {
        add(multiply(self.a, x, self.modulus), self.b, self.modulus)
    }

    fn from_input(command: &str, modulus: i128) -> ModResult<Lcf> {
        if command == "deal into new stack" {
            return Ok(Lcf {
                a: -1,
                b: -1,
                modulus,
            });
        }
        if let Some(rest) = command.strip_prefix("deal with increment ") {
            let n = parse_number(rest)?;
            return Ok(Lcf {
                a: n,
                b: 0,
                modulus,
            });
        }
        if let Some(rest) = command.strip_prefix("cut ") {
            let n = parse_number(rest)?;
            return Ok(Lcf {
                a: 1,
                b: modulus - n,
                modulus,
            });
        }
        Err("invalid input")
    }
}

fn parse_number(s: &str) -> ModResult<i128> {
    s.trim().parse::<i128>().map_err(|_| "invalid input")
}

fn shuffle_deck(deck: &mut Vec<usize>, command: &str) -> ModResult<()> {
    if command == "deal into new stack" {
        deck.reverse();
        return Ok(());
    }
    if let Some(rest) = command.strip_prefix("deal with increment ") {
        let n = parse_number(rest)?;
        let max_cards = deck.len();
        let step = limit(n, max_cards as i128) as usize;
        let mut new_cards = vec![0usize; max_cards];
        let mut pos = 0usize;
        for &card in deck.iter() {
            new_cards[pos] = card;
            pos = (pos + step) % max_cards;
        }
        *deck = new_cards;
        return Ok(());
    }
    if let Some(rest) = command.strip_prefix("cut ") {
        let n = parse_number(rest)?;
        let max_cards = deck.len() as i128;
        let shift = limit(n, max_cards) as usize;
        deck.rotate_left(shift);
        return Ok(());
    }
    Err("invalid input")
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    // ---------- Part 1
    let is_example = input.len() <= 10;
    let max_cards = if is_example {
        MAX_CARDS_EXAMPLES
    } else {
        MAX_CARDS_PART1
    };
    let mut deck: Vec<usize> = (0..max_cards).collect();
    for &line in input {
        shuffle_deck(&mut deck, line)?;
    }
    let ans1 = if is_example {
        let mut digits = String::new();
        for card in &deck {
            digits.push_str(&card.to_string());
        }
        let value = digits.parse::<u64>().map_err(|_| "invalid input")?;
        value.to_string()
    } else {
        let pos = deck
            .iter()
            .position(|&card| card == CARD_TO_SEARCH_PART1)
            .ok_or("invalid input")?;
        pos.to_string()
    };
    if is_example {
        return Ok((ans1, "0".to_string()));
    }
    // ---------- Part 2
    let mut lcfs = Vec::with_capacity(input.len());
    for &line in input {
        lcfs.push(Lcf::from_input(line, MAX_CARDS_PART2)?);
    }
    let mut f = lcfs[0];
    for lcf in &lcfs[1..] {
        f = lcf.compose(&f)?;
    }
    let pow_a = power(f.a, MAX_SHUFFLES_PART2, MAX_CARDS_PART2);
    let pow_b_nom = multiply(f.b, subtract(1, pow_a, MAX_CARDS_PART2), MAX_CARDS_PART2);
    let pow_b_den = subtract(1, f.a, MAX_CARDS_PART2);
    let pow_b = divide(pow_b_nom, pow_b_den, MAX_CARDS_PART2)?;
    let f_power = Lcf {
        a: pow_a,
        b: pow_b,
        modulus: MAX_CARDS_PART2,
    };
    let f_power_inv = Lcf {
        a: divide(1, f_power.a, MAX_CARDS_PART2)?,
        b: divide(-f_power.b, f_power.a, MAX_CARDS_PART2)?,
        modulus: MAX_CARDS_PART2,
    };
    let ans2 = f_power_inv.apply(CARD_POSITION_PART2);
    Ok((ans1, ans2.to_string()))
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
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn example4() {
        test_case(metadata, solve, 4);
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
    fn invalid_command() {
        test_invalid_msg(&["foo"], solve, "invalid input");
    }

    #[test]
    fn invalid_increment() {
        test_invalid_msg(&["deal with increment x"], solve, "invalid input");
    }
}
