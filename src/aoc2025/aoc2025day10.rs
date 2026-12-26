//! [aoc](https://adventofcode.com/2025/day/10)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashSet;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 10,
        title: "Factory",
        solution: ("509", "20083"),
        example_solutions: vec![("7", "33")],
        solve_method: SolveMethod::AISolved, // part 1 was AI-translated
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut machines = Vec::new();
    for &line in input.iter() {
        machines.push(Machine::from_str(line)?);
    }
    // ---------- Part 1
    let mut ans1 = 0;
    for machine in machines.iter() {
        ans1 += machine.solve_part1();
    }
    // ---------- Part 2
    let mut ans2 = 0;
    for machine in machines.iter() {
        ans2 += machine.solve_part2();
    }
    Ok((ans1.to_string(), ans2.to_string()))
}

#[derive(Debug)]
struct Machine {
    // used for part 1:
    target_bitmap: usize, // input: indicator light diagram target as bitmap
    button_bitmaps: Vec<usize>, // input: button wiring schematics as bitmap
    // used for part 2:
    buttons: Vec<Vec<usize>>, // input: buttons as list of counter ids
    joltages: Vec<usize>,     // input: joltage targets
}

impl Machine {
    fn from_str(line: &str) -> Result<Self, PuzzleError> {
        let mut target_bitmap = 0;
        let mut button_bitmaps = Vec::new();
        let mut buttons = Vec::new();
        let mut joltages = Vec::new();
        for (idx, item) in line.split(' ').enumerate() {
            if item.len() < 3 {
                Err("all items must be at least 3 chars long")?;
            }
            let inside = &item[1..item.len() - 1];
            match item.chars().next().unwrap_or(' ') {
                '[' => {
                    if idx != 0 {
                        Err("indicator light diagram must be the first item in line")?;
                    }
                    for (bit_pos, c) in inside.chars().enumerate() {
                        let bit = match c {
                            '#' => 1,
                            '.' => 0,
                            _ => Err("indicator light diagram must contain only `.` or `#`")?,
                        };
                        target_bitmap |= bit << bit_pos;
                    }
                }
                '(' => {
                    if !joltages.is_empty() {
                        Err("joltage list must be the last item in the line")?;
                    }
                    let button = inside
                        .split(',')
                        .map(|x| {
                            x.parse::<usize>()
                                .map_err(|_| "wiring schematics must be comma-separated integers")
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let mut wiring = 0;
                    for &pos in &button {
                        wiring |= 1 << pos;
                    }
                    button_bitmaps.push(wiring);
                    buttons.push(button);
                }
                '{' => {
                    if !joltages.is_empty() {
                        Err("there must be only 1 joltage list per line, more found")?;
                    }
                    joltages = inside
                        .split(',')
                        .map(|x| {
                            x.parse::<usize>()
                                .map_err(|_| "joltages must be comma-separated integers")
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                }
                _ => Err("all items in input must start with `[`, `(` or `{`")?,
            }
        }
        if target_bitmap == 0 {
            Err("missing indicator light diagram")?;
        }
        if button_bitmaps.is_empty() {
            Err("missing wiring schematics")?;
        }
        if joltages.is_empty() {
            Err("missing joltages list")?;
        }
        Ok(Machine {
            target_bitmap,
            button_bitmaps,
            buttons,
            joltages,
        })
    }

    fn solve_part1(&self) -> usize {
        let mut visited = HashSet::new();
        let mut q = Vec::new();
        q.push((0, 0));
        visited.insert(0);
        let mut idx_read = 0;
        while idx_read < q.len() {
            let (state, step) = q[idx_read];
            idx_read += 1;
            if state == self.target_bitmap {
                return step;
            }
            for button_bitmap in &self.button_bitmaps {
                let next_state = state ^ button_bitmap;
                if visited.contains(&next_state) {
                    continue;
                }
                visited.insert(next_state);
                q.push((next_state, step + 1));
            }
        }
        0
    }

    fn solve_part2(&self) -> usize {
        self.solve_joltage().unwrap_or_default()
    }

    fn solve_joltage(&self) -> Option<usize> {
        let n = self.joltages.len();
        let m = self.buttons.len();
        let mut a = vec![vec![0i128; m]; n];
        for (j, button) in self.buttons.iter().enumerate() {
            for &i in button {
                a[i][j] = 1;
            }
        }
        let b: Vec<i128> = self.joltages.iter().map(|&v| v as i128).collect();
        let param = solve_param(&a, &b)?;
        let r = param.pivot_cols.len();
        let d = param.free_cols.len();
        let mut ymax = Vec::with_capacity(d);
        for &fc in &param.free_cols {
            let bound = self.buttons[fc]
                .iter()
                .map(|&i| b[i])
                .min()
                .unwrap_or_else(|| b.iter().sum());
            ymax.push(bound.max(0));
        }
        let cnum: Vec<i128> = (0..d)
            .map(|j| param.den + (0..r).map(|i| param.w[i][j]).sum::<i128>())
            .collect();
        let s0: i128 = param.p.iter().sum();
        let mut search = Part2Search {
            r,
            d,
            den: param.den,
            p: param.p,
            w: param.w,
            cnum,
            s0,
            ymax,
            best: None,
        };
        search.run()
    }
}

struct Param {
    pivot_cols: Vec<usize>,
    free_cols: Vec<usize>,
    den: i128,
    p: Vec<i128>,
    w: Vec<Vec<i128>>, // w[i][j] for basic variable i and free parameter j
}

#[derive(Clone, Copy, Debug)]
struct Frac {
    num: i128,
    den: i128, // always positive and gcd(|num|, den) == 1
}

impl Frac {
    fn new(num: i128, den: i128) -> Self {
        debug_assert!(den != 0);
        if num == 0 {
            return Self { num: 0, den: 1 };
        }
        let (mut n, mut d) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd_i128(n, d);
        n /= g;
        d /= g;
        Self { num: n, den: d }
    }

    fn from_i128(v: i128) -> Self {
        Self { num: v, den: 1 }
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    fn sub(self, other: Self) -> Self {
        Self::new(
            self.num * other.den - other.num * self.den,
            self.den * other.den,
        )
    }

    fn mul(self, other: Self) -> Self {
        Self::new(self.num * other.num, self.den * other.den)
    }

    fn div(self, other: Self) -> Self {
        debug_assert!(!other.is_zero());
        Self::new(self.num * other.den, self.den * other.num)
    }
}

fn gcd_i128(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn lcm_i128(a: i128, b: i128) -> i128 {
    a / gcd_i128(a, b) * b
}

fn floor_div(a: i128, b: i128) -> i128 {
    debug_assert!(b != 0);
    let q = a / b;
    let r = a % b;
    if r != 0 && ((r < 0) != (b < 0)) {
        q - 1
    } else {
        q
    }
}

fn ceil_div(a: i128, b: i128) -> i128 {
    debug_assert!(b != 0);
    let q = a / b;
    let r = a % b;
    if r != 0 && ((r < 0) == (b < 0)) {
        q + 1
    } else {
        q
    }
}

fn egcd(a: i128, b: i128) -> (i128, i128, i128) {
    let (mut old_r, mut r) = (a, b);
    let (mut old_s, mut s) = (1i128, 0i128);
    let (mut old_t, mut t) = (0i128, 1i128);
    while r != 0 {
        let q = old_r / r;
        let nr = old_r - q * r;
        old_r = r;
        r = nr;
        let ns = old_s - q * s;
        old_s = s;
        s = ns;
        let nt = old_t - q * t;
        old_t = t;
        t = nt;
    }
    if old_r < 0 {
        (-old_r, -old_s, -old_t)
    } else {
        (old_r, old_s, old_t)
    }
}

fn mod_inverse(a: i128, m: i128) -> i128 {
    debug_assert!(m > 1);
    let (g, x, _) = egcd(a.rem_euclid(m), m);
    debug_assert_eq!(g, 1);
    x.rem_euclid(m)
}

fn crt_pair(r1: i128, m1: i128, r2: i128, m2: i128) -> Option<(i128, i128)> {
    if m1 == 1 {
        return Some((r2.rem_euclid(m2), m2));
    }
    if m2 == 1 {
        return Some((r1.rem_euclid(m1), m1));
    }
    let (g, _, _) = egcd(m1, m2);
    let diff = r2 - r1;
    if diff % g != 0 {
        return None;
    }
    let lcm = m1 / g * m2;
    let m2g = m2 / g;
    let k = if m2g == 1 {
        0
    } else {
        let inv = mod_inverse(m1 / g, m2g);
        (diff / g).rem_euclid(m2g) * inv % m2g
    };
    let r = (r1 + m1 * k).rem_euclid(lcm);
    Some((r, lcm))
}

/// Find the pivot columns of `a` via Gauss-Jordan elimination over the rationals.
fn pivot_columns(a: &[Vec<i128>]) -> Vec<usize> {
    let n = a.len();
    let m = a[0].len();
    let mut mat: Vec<Vec<Frac>> = a
        .iter()
        .map(|row| row.iter().map(|&v| Frac::from_i128(v)).collect())
        .collect();
    let mut pivots = Vec::new();
    let mut row = 0usize;
    for col in 0..m {
        if row >= n {
            break;
        }
        let Some(p) = (row..n).find(|&i| !mat[i][col].is_zero()) else {
            continue;
        };
        mat.swap(row, p);
        let pivot = mat[row][col];
        for v in mat[row].iter_mut() {
            *v = v.div(pivot);
        }
        let pivot_row = mat[row].clone();
        for (i, mat_row) in mat.iter_mut().enumerate() {
            if i == row || mat_row[col].is_zero() {
                continue;
            }
            let factor = mat_row[col];
            for (v, &pv) in mat_row.iter_mut().zip(pivot_row.iter()) {
                *v = v.sub(factor.mul(pv));
            }
        }
        pivots.push(col);
        row += 1;
    }
    pivots
}

/// Express the basic variables as `x_basic[i] = (p[i] + sum_j w[i][j] * y[j]) / den`,
/// where `y` are the free variables.
fn solve_param(a: &[Vec<i128>], b: &[i128]) -> Option<Param> {
    let n = a.len();
    let m = a[0].len();
    let pivot_cols = pivot_columns(a);
    let r = pivot_cols.len();
    let free_cols: Vec<usize> = (0..m).filter(|&c| !pivot_cols.contains(&c)).collect();
    let d = free_cols.len();
    let cols = r + 1 + d;
    let mut aug: Vec<Vec<Frac>> = Vec::with_capacity(n);
    for i in 0..n {
        let mut row = Vec::with_capacity(cols);
        for &pc in &pivot_cols {
            row.push(Frac::from_i128(a[i][pc]));
        }
        row.push(Frac::from_i128(b[i]));
        for &fc in &free_cols {
            row.push(Frac::from_i128(-a[i][fc]));
        }
        aug.push(row);
    }
    let mut piv_rows = Vec::with_capacity(r);
    let mut row = 0usize;
    for col in 0..r {
        let p = (row..n).find(|&i| !aug[i][col].is_zero())?;
        aug.swap(row, p);
        let pivot = aug[row][col];
        for v in aug[row].iter_mut() {
            *v = v.div(pivot);
        }
        let pivot_row = aug[row].clone();
        for (i, aug_row) in aug.iter_mut().enumerate() {
            if i == row || aug_row[col].is_zero() {
                continue;
            }
            let factor = aug_row[col];
            for (v, &pv) in aug_row.iter_mut().zip(pivot_row.iter()) {
                *v = v.sub(factor.mul(pv));
            }
        }
        piv_rows.push(row);
        row += 1;
    }
    // Check consistency of the remaining (dependent) rows.
    for (i, aug_row) in aug.iter().enumerate() {
        if !piv_rows.contains(&i) && aug_row[r..cols].iter().any(|x| !x.is_zero()) {
            return None;
        }
    }
    let sol0: Vec<Frac> = (0..r).map(|i| aug[piv_rows[i]][r]).collect();
    let solj: Vec<Vec<Frac>> = (0..d)
        .map(|j| (0..r).map(|i| aug[piv_rows[i]][r + 1 + j]).collect())
        .collect();
    let mut den = 1i128;
    for f in sol0.iter().chain(solj.iter().flatten()) {
        den = lcm_i128(den, f.den);
    }
    let p: Vec<i128> = sol0.iter().map(|f| f.num * (den / f.den)).collect();
    let w: Vec<Vec<i128>> = (0..r)
        .map(|i| {
            (0..d)
                .map(|j| solj[j][i].num * (den / solj[j][i].den))
                .collect()
        })
        .collect();
    Some(Param {
        pivot_cols,
        free_cols,
        den,
        p,
        w,
    })
}

struct Part2Search {
    r: usize,
    d: usize,
    den: i128,
    p: Vec<i128>,
    w: Vec<Vec<i128>>,
    cnum: Vec<i128>,
    s0: i128,
    ymax: Vec<i128>,
    best: Option<i128>,
}

impl Part2Search {
    fn run(&mut self) -> Option<usize> {
        if self.d == 0 {
            if self.p.iter().all(|&v| v >= 0 && v % self.den == 0) {
                return Some((self.s0 / self.den) as usize);
            }
            return None;
        }
        let mut partial = Vec::with_capacity(self.d - 1);
        self.rec(0, &mut partial);
        self.best.map(|num| (num / self.den) as usize)
    }

    fn rec(&mut self, k: usize, partial: &mut Vec<i128>) {
        if k + 1 == self.d {
            self.eval_last(k, partial);
            return;
        }
        let ymax = self.ymax[k];
        for y in 0..=ymax {
            partial.push(y);
            self.rec(k + 1, partial);
            partial.pop();
        }
    }

    fn eval_last(&mut self, k: usize, partial: &[i128]) {
        let r = self.r;
        let den = self.den;
        let mut p2 = vec![0i128; r];
        for (i, p2_i) in p2.iter_mut().enumerate() {
            let mut v = self.p[i];
            for (j, &yj) in partial.iter().enumerate() {
                v += self.w[i][j] * yj;
            }
            *p2_i = v;
        }
        let mut lo = 0i128;
        let mut hi = self.ymax[k];
        for i in 0..r {
            let a = self.w[i][k];
            let c = p2[i];
            if a > 0 {
                lo = lo.max(ceil_div(-c, a));
            } else if a < 0 {
                hi = hi.min(floor_div(-c, a));
            } else if c < 0 {
                return;
            }
        }
        if lo > hi {
            return;
        }
        // Integrality of basic variables: w[i][k] * y == -p2[i] (mod den).
        let mut cr = 0i128;
        let mut cm = 1i128;
        for i in 0..r {
            let a = self.w[i][k].rem_euclid(den);
            let rhs = (-p2[i]).rem_euclid(den);
            let g = gcd_i128(a, den);
            if rhs % g != 0 {
                return;
            }
            let md = den / g;
            if md == 1 {
                continue;
            }
            let inv = mod_inverse(a / g, md);
            let ri = (rhs / g * inv).rem_euclid(md);
            match crt_pair(cr, cm, ri, md) {
                Some((nr, nm)) => {
                    cr = nr;
                    cm = nm;
                }
                None => return,
            }
        }
        let mut const_num = self.s0;
        for (j, &yj) in partial.iter().enumerate() {
            const_num += self.cnum[j] * yj;
        }
        let ck = self.cnum[k];
        let y = if ck < 0 {
            hi - (hi - cr).rem_euclid(cm)
        } else {
            lo + (cr - lo).rem_euclid(cm)
        };
        if y < lo || y > hi {
            return;
        }
        let num = const_num + ck * y;
        if self.best.is_none_or(|b| num < b) {
            self.best = Some(num);
        }
    }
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
    fn invalid_item_too_short() {
        test_invalid_msg(
            &["[.#] () {1}"],
            solve,
            "all items must be at least 3 chars long",
        );
    }

    #[test]
    fn invalid_target_must_be_first() {
        test_invalid_msg(
            &["(0,1) [.#] {1}"],
            solve,
            "indicator light diagram must be the first item in line",
        );
    }

    #[test]
    fn invalid_indicator_char() {
        test_invalid_msg(
            &["[a] (0,1) {1}"],
            solve,
            "indicator light diagram must contain only `.` or `#`",
        );
    }

    #[test]
    fn invalid_joltages_must_be_last() {
        test_invalid_msg(
            &["[.#] {1} (0,1)"],
            solve,
            "joltage list must be the last item in the line",
        );
    }

    #[test]
    fn invalid_wiring_must_be_integers() {
        test_invalid_msg(
            &["[.#] (0,a) {1}"],
            solve,
            "wiring schematics must be comma-separated integers",
        );
    }

    #[test]
    fn invalid_joltige_must_be_single() {
        test_invalid_msg(
            &["[.#] (0,1) {1} {2}"],
            solve,
            "there must be only 1 joltage list per line, more found",
        );
    }

    #[test]
    fn invalid_joltige_must_be_integers() {
        test_invalid_msg(
            &["[.#] (0,1) {a}"],
            solve,
            "joltages must be comma-separated integers",
        );
    }

    #[test]
    fn invalid_item_start_char() {
        test_invalid_msg(
            &["[.#] a0,1) {1}"],
            solve,
            "all items in input must start with `[`, `(` or `{`",
        );
    }

    #[test]
    fn invalid_missing_indicator() {
        test_invalid_msg(&["(0,1) {1}"], solve, "missing indicator light diagram");
    }

    #[test]
    fn invalid_missing_wiring() {
        test_invalid_msg(&["[.#] {1}"], solve, "missing wiring schematics");
    }

    #[test]
    fn invalid_missing_joltages() {
        test_invalid_msg(&["[.#] (0,1)"], solve, "missing joltages list");
    }
}
