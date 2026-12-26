//! [aoc](https://adventofcode.com/2026/day/7)

use std::collections::{BTreeMap, HashMap};

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Rat {
    num: i128,
    den: i128,
}

impl Rat {
    const ZERO: Rat = Rat { num: 0, den: 1 };
    const ONE: Rat = Rat { num: 1, den: 1 };

    fn new(num: i128, den: i128) -> Self {
        assert!(den != 0, "rational denominator must not be zero");
        if num == 0 {
            return Rat::ZERO;
        }
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd(num, den);
        Rat {
            num: num / g,
            den: den / g,
        }
    }

    fn from_i64(value: i64) -> Self {
        Rat {
            num: value as i128,
            den: 1,
        }
    }

    fn add(self, other: Rat) -> Rat {
        Rat::new(
            self.num * other.den + other.num * self.den,
            self.den * other.den,
        )
    }

    fn sub(self, other: Rat) -> Rat {
        self.add(other.neg())
    }

    fn mul(self, other: Rat) -> Rat {
        Rat::new(self.num * other.num, self.den * other.den)
    }

    fn div(self, other: Rat) -> Rat {
        Rat::new(self.num * other.den, self.den * other.num)
    }

    fn neg(self) -> Rat {
        Rat {
            num: -self.num,
            den: self.den,
        }
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Point {
    x: Rat,
    y: Rat,
}

impl Point {
    const ZERO: Point = Point {
        x: Rat::ZERO,
        y: Rat::ZERO,
    };

    fn from_i64(x: i64, y: i64) -> Self {
        Point {
            x: Rat::from_i64(x),
            y: Rat::from_i64(y),
        }
    }

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x.add(other.x),
            y: self.y.add(other.y),
        }
    }

    fn sub(self, other: Point) -> Point {
        Point {
            x: self.x.sub(other.x),
            y: self.y.sub(other.y),
        }
    }

    fn scale(self, factor: Rat) -> Point {
        Point {
            x: self.x.mul(factor),
            y: self.y.mul(factor),
        }
    }

    fn neg(self) -> Point {
        Point {
            x: self.x.neg(),
            y: self.y.neg(),
        }
    }

    fn is_zero(self) -> bool {
        self.x.is_zero() && self.y.is_zero()
    }
}

#[derive(Clone, Copy)]
enum Rule {
    At {
        loc: usize,
        coord: (i64, i64),
    },
    From {
        to: usize,
        from: usize,
        delta: (i64, i64),
    },
    Between {
        mid: usize,
        a: usize,
        b: usize,
    },
}

struct Puzzle {
    names: HashMap<String, usize>,
    rules: Vec<Rule>,
}

impl Puzzle {
    fn new() -> Self {
        Self {
            names: HashMap::new(),
            rules: Vec::new(),
        }
    }

    fn intern(&mut self, name: &str) -> usize {
        if let Some(&index) = self.names.get(name) {
            return index;
        }
        let index = self.names.len();
        self.names.insert(name.to_string(), index);
        index
    }
}

fn parse_name(token: &str) -> Result<&str, PuzzleError> {
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_uppercase()) {
        Err(format!("invalid location name `{token}`"))?;
    }
    Ok(token)
}

fn parse_coord(token: &str) -> Result<(i64, i64), PuzzleError> {
    let (x, y) = token
        .split_once(',')
        .ok_or_else(|| format!("invalid coordinate `{token}`"))?;
    let x = x
        .parse::<i64>()
        .map_err(|_| format!("invalid coordinate `{token}`"))?;
    let y = y
        .parse::<i64>()
        .map_err(|_| format!("invalid coordinate `{token}`"))?;
    Ok((x, y))
}

fn parse_input(input: PuzzleInput) -> Result<Puzzle, PuzzleError> {
    if input.is_empty() {
        Err("input must contain at least one line")?;
    }
    let mut puzzle = Puzzle::new();
    for (line_index, raw_line) in input.iter().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            Err(format!("input line {} must not be empty", line_index + 1))?;
        }
        let tokens = line.split_whitespace().collect::<Vec<_>>();
        let rule = match tokens.as_slice() {
            [name, "is", "at", coord] => {
                let loc = puzzle.intern(parse_name(name)?);
                Rule::At {
                    loc,
                    coord: parse_coord(coord)?,
                }
            }
            [name, "is", delta, "from", from] => {
                let to = puzzle.intern(parse_name(name)?);
                let from = puzzle.intern(parse_name(from)?);
                Rule::From {
                    to,
                    from,
                    delta: parse_coord(delta)?,
                }
            }
            [name, "is", "between", left, "and", right] => {
                let mid = puzzle.intern(parse_name(name)?);
                let a = puzzle.intern(parse_name(left)?);
                let b = puzzle.intern(parse_name(right)?);
                Rule::Between { mid, a, b }
            }
            _ => Err(format!("invalid instruction on line {}", line_index + 1))?,
        };
        puzzle.rules.push(rule);
    }
    Ok(puzzle)
}

struct WeightedDsu {
    parent: Vec<usize>,
    rank: Vec<u8>,
    /// Coordinates of each node relative to its parent: value[node] = value[parent] + offset[node].
    offset: Vec<Point>,
}

impl WeightedDsu {
    fn new(size: usize) -> Self {
        Self {
            parent: (0..size).collect(),
            rank: vec![0; size],
            offset: vec![Point::ZERO; size],
        }
    }

    fn find(&mut self, node: usize) -> (usize, Point) {
        if self.parent[node] == node {
            return (node, Point::ZERO);
        }
        let parent = self.parent[node];
        let (root, upper_offset) = self.find(parent);
        self.offset[node] = self.offset[node].add(upper_offset);
        self.parent[node] = root;
        (root, self.offset[node])
    }

    /// Adds the constraint value[b] - value[a] = delta.
    fn union(&mut self, a: usize, b: usize, delta: Point) -> Result<(), PuzzleError> {
        let (root_a, offset_a) = self.find(a);
        let (root_b, offset_b) = self.find(b);
        if root_a == root_b {
            if offset_b.sub(offset_a) != delta {
                Err("conflicting relative location instruction")?;
            }
            return Ok(());
        }
        // value[root_b] - value[root_a] = offset_a + delta - offset_b
        let root_b_from_a = offset_a.add(delta).sub(offset_b);
        if self.rank[root_a] < self.rank[root_b] {
            self.parent[root_a] = root_b;
            self.offset[root_a] = root_b_from_a.neg();
        } else {
            self.parent[root_b] = root_a;
            self.offset[root_b] = root_b_from_a;
            if self.rank[root_a] == self.rank[root_b] {
                self.rank[root_a] += 1;
            }
        }
        Ok(())
    }
}

struct Equation {
    terms: BTreeMap<usize, Rat>,
    rhs: Point,
}

struct Expression {
    constant: Point,
    coeffs: BTreeMap<usize, Rat>,
}

fn build_equations(
    puzzle: &Puzzle,
    dsu: &mut WeightedDsu,
) -> Result<(Vec<Option<Point>>, Vec<Equation>), PuzzleError> {
    let mut fixed = vec![None; puzzle.names.len()];
    for &rule in &puzzle.rules {
        if let Rule::At { loc, coord } = rule {
            let (root, offset) = dsu.find(loc);
            let value = Point::from_i64(coord.0, coord.1).sub(offset);
            if let Some(existing) = fixed[root] {
                if existing != value {
                    Err("conflicting absolute location instruction")?;
                }
            } else {
                fixed[root] = Some(value);
            }
        }
    }

    let mut equations = Vec::new();
    for &rule in &puzzle.rules {
        if let Rule::Between { mid, a, b } = rule {
            let (root_mid, offset_mid) = dsu.find(mid);
            let (root_a, offset_a) = dsu.find(a);
            let (root_b, offset_b) = dsu.find(b);
            // 2*R_mid - R_a - R_b = offset_a + offset_b - 2*offset_mid
            let mut rhs = offset_a
                .add(offset_b)
                .sub(offset_mid.scale(Rat::from_i64(2)));
            let mut terms = BTreeMap::new();
            for (root, coefficient) in [(root_mid, 2), (root_a, -1), (root_b, -1)] {
                let coefficient = Rat::from_i64(coefficient);
                if let Some(value) = fixed[root] {
                    rhs = rhs.sub(value.scale(coefficient));
                } else {
                    let new_coefficient = terms
                        .get(&root)
                        .copied()
                        .unwrap_or(Rat::ZERO)
                        .add(coefficient);
                    if new_coefficient.is_zero() {
                        terms.remove(&root);
                    } else {
                        terms.insert(root, new_coefficient);
                    }
                }
            }
            equations.push(Equation { terms, rhs });
        }
    }
    Ok((fixed, equations))
}

fn eliminate(mut equations: Vec<Equation>) -> Result<HashMap<usize, Expression>, PuzzleError> {
    let mut solved = HashMap::new();
    loop {
        let mut remaining = Vec::with_capacity(equations.len());
        for equation in equations {
            if equation.terms.is_empty() {
                if !equation.rhs.is_zero() {
                    Err("inconsistent location instructions")?;
                }
            } else {
                remaining.push(equation);
            }
        }
        equations = remaining;
        if equations.is_empty() {
            break;
        }

        let mut occurrence = HashMap::<usize, usize>::new();
        for equation in &equations {
            for &variable in equation.terms.keys() {
                *occurrence.entry(variable).or_insert(0) += 1;
            }
        }
        let mut best: Option<((usize, usize), usize, usize)> = None;
        for (index, equation) in equations.iter().enumerate() {
            let term_count = equation.terms.len();
            for &variable in equation.terms.keys() {
                let score = (term_count, occurrence[&variable]);
                if best.is_none_or(|(best_score, _, _)| score < best_score) {
                    best = Some((score, index, variable));
                }
            }
        }
        let (_, equation_index, pivot) = best.ok_or("missing pivot equation")?;
        let equation = equations.remove(equation_index);

        let pivot_coefficient = equation.terms[&pivot];
        let inverse = Rat::ONE.div(pivot_coefficient);
        let constant = equation.rhs.scale(inverse);
        let mut coeffs = BTreeMap::new();
        for (&variable, &coefficient) in &equation.terms {
            if variable != pivot {
                coeffs.insert(variable, coefficient.neg().mul(inverse));
            }
        }

        for other in &mut equations {
            if let Some(factor) = other.terms.remove(&pivot) {
                other.rhs = other.rhs.sub(constant.scale(factor));
                for (&variable, &coefficient) in &coeffs {
                    let new_coefficient = other
                        .terms
                        .get(&variable)
                        .copied()
                        .unwrap_or(Rat::ZERO)
                        .add(factor.mul(coefficient));
                    if new_coefficient.is_zero() {
                        other.terms.remove(&variable);
                    } else {
                        other.terms.insert(variable, new_coefficient);
                    }
                }
            }
        }
        solved.insert(pivot, Expression { constant, coeffs });
    }
    Ok(solved)
}

fn evaluate_root(
    root: usize,
    fixed: &[Option<Point>],
    solved: &HashMap<usize, Expression>,
    memo: &mut HashMap<usize, Option<Point>>,
) -> Option<Point> {
    if let Some(value) = fixed[root] {
        return Some(value);
    }
    if let Some(&cached) = memo.get(&root) {
        return cached;
    }
    let Some(expression) = solved.get(&root) else {
        memo.insert(root, None);
        return None;
    };
    let mut result = expression.constant;
    for (&variable, &coefficient) in &expression.coeffs {
        let Some(value) = evaluate_root(variable, fixed, solved, memo) else {
            memo.insert(root, None);
            return None;
        };
        result = result.add(value.scale(coefficient));
    }
    memo.insert(root, Some(result));
    Some(result)
}

fn format_rat(value: Rat) -> String {
    if value.den == 1 {
        value.num.to_string()
    } else {
        format!("{}/{}", value.num, value.den)
    }
}

fn get_coordinate(
    name: &str,
    puzzle: &Puzzle,
    dsu: &mut WeightedDsu,
    fixed: &[Option<Point>],
    solved: &HashMap<usize, Expression>,
    memo: &mut HashMap<usize, Option<Point>>,
) -> Result<String, PuzzleError> {
    let Some(&loc) = puzzle.names.get(name) else {
        return Ok("0".to_string());
    };
    let (root, offset) = dsu.find(loc);
    let value = match fixed[root] {
        Some(value) => value,
        None => evaluate_root(root, fixed, solved, memo)
            .ok_or_else(|| format!("coordinates of {name} are underdetermined"))?,
    };
    let value = value.add(offset);
    Ok(format!("{},{}", format_rat(value.x), format_rat(value.y)))
}

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 7,
        title: "Lava Flows",
        solution: ("11063,10112", "19168,18757"),
        example_solutions: vec![("10185,13797", "0")],
        solve_method: SolveMethod::AISolved,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let puzzle = parse_input(input)?;
    let mut dsu = WeightedDsu::new(puzzle.names.len());
    for &rule in &puzzle.rules {
        if let Rule::From { to, from, delta } = rule {
            dsu.union(from, to, Point::from_i64(delta.0, delta.1))?;
        }
    }
    let (fixed, equations) = build_equations(&puzzle, &mut dsu)?;
    let solved = eliminate(equations)?;
    let mut memo = HashMap::new();
    // ---------- Part 1
    let ans1 = get_coordinate("SHOVEL", &puzzle, &mut dsu, &fixed, &solved, &mut memo)?;
    // ---------- Part 2
    let ans2 = get_coordinate("X", &puzzle, &mut dsu, &fixed, &solved, &mut memo)?;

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
    fn invalid_empty() {
        test_invalid_msg(&[], solve, "input must contain at least one line");
    }

    #[test]
    fn invalid_line() {
        test_invalid_msg(&["A is unknown"], solve, "invalid instruction on line 1");
    }

    #[test]
    fn invalid_name() {
        test_invalid_msg(&["bad is at 1,2"], solve, "invalid location name `bad`");
    }

    #[test]
    fn invalid_conflict() {
        test_invalid_msg(
            &["A is at 1,2", "B is +1,+1 from A", "B is +2,+2 from A"],
            solve,
            "conflicting relative location instruction",
        );
    }
}
