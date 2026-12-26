//! [aoc](https://adventofcode.com/2019/day/12)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 12,
        title: "The N-Body Problem",
        solution: ("7988", "337721412394184"),
        example_solutions: vec![("179", "2772"), ("1940", "4686774924")],
        solve_method: SolveMethod::AITranslated,
    }
}

#[derive(Clone, Copy)]
struct Moon {
    x: i64,
    y: i64,
    z: i64,
    vx: i64,
    vy: i64,
    vz: i64,
}

impl Moon {
    fn gravity(&mut self, other: &Moon) {
        self.vx += (other.x - self.x).signum();
        self.vy += (other.y - self.y).signum();
        self.vz += (other.z - self.z).signum();
    }

    fn move_pos(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
        self.z += self.vz;
    }

    fn energy(&self) -> i64 {
        (self.x.abs() + self.y.abs() + self.z.abs())
            * (self.vx.abs() + self.vy.abs() + self.vz.abs())
    }
}

fn parse_moon(line: &str) -> Result<Moon, String> {
    let inner = line
        .trim()
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .ok_or_else(|| "invalid moon format".to_string())?;
    let mut x = None;
    let mut y = None;
    let mut z = None;
    for part in inner.split(',') {
        let (key, value) = part
            .split_once('=')
            .ok_or_else(|| "invalid moon format".to_string())?;
        let value = value
            .trim()
            .parse::<i64>()
            .map_err(|_| "invalid moon coordinate".to_string())?;
        match key.trim() {
            "x" if x.is_none() => x = Some(value),
            "y" if y.is_none() => y = Some(value),
            "z" if z.is_none() => z = Some(value),
            _ => return Err("invalid moon format".to_string()),
        }
    }
    let (Some(x), Some(y), Some(z)) = (x, y, z) else {
        return Err("invalid moon format".to_string());
    };
    Ok(Moon {
        x,
        y,
        z,
        vx: 0,
        vy: 0,
        vz: 0,
    })
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut moons = input
        .iter()
        .map(|&line| parse_moon(line))
        .collect::<Result<Vec<_>, _>>()?;
    // ---------- Part 1 + 2
    let max_step_part1 = match input[0].trim() {
        "<x=-1, y=0, z=2>" => 10,
        "<x=-8, y=-10, z=0>" => 100,
        _ => 1000,
    };
    let start_state_x = moons.iter().map(|m| (m.x, m.vx)).collect::<Vec<_>>();
    let start_state_y = moons.iter().map(|m| (m.y, m.vy)).collect::<Vec<_>>();
    let start_state_z = moons.iter().map(|m| (m.z, m.vz)).collect::<Vec<_>>();
    let mut ans1 = 0i64;
    let mut cycle_x = 0i64;
    let mut cycle_y = 0i64;
    let mut cycle_z = 0i64;
    let mut step = 0i64;
    loop {
        let moon_count = moons.len();
        for i in 0..moon_count {
            for j in 0..moon_count {
                let other = moons[j];
                moons[i].gravity(&other);
            }
        }
        for moon in &mut moons {
            moon.move_pos();
        }
        step += 1;
        if cycle_x == 0
            && moons
                .iter()
                .zip(start_state_x.iter())
                .all(|(m, &(x, vx))| (m.x == x) && (m.vx == vx))
        {
            cycle_x = step;
        }
        if cycle_y == 0
            && moons
                .iter()
                .zip(start_state_y.iter())
                .all(|(m, &(y, vy))| (m.y == y) && (m.vy == vy))
        {
            cycle_y = step;
        }
        if cycle_z == 0
            && moons
                .iter()
                .zip(start_state_z.iter())
                .all(|(m, &(z, vz))| (m.z == z) && (m.vz == vz))
        {
            cycle_z = step;
        }
        if ans1 == 0 && step == max_step_part1 {
            ans1 = moons.iter().map(Moon::energy).sum();
        }
        if cycle_x != 0 && cycle_y != 0 && cycle_z != 0 && ans1 != 0 {
            break;
        }
    }
    let gcd_xy = gcd(cycle_x, cycle_y);
    let lcm_xy = cycle_x / gcd_xy * cycle_y;
    let gcd_lcm = gcd(lcm_xy, cycle_z);
    let ans2 = lcm_xy / gcd_lcm * cycle_z;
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
    fn invalid_format() {
        test_invalid_msg(&["<x=1, y=2>"], solve, "invalid moon format");
    }

    #[test]
    fn invalid_coordinate() {
        test_invalid_msg(&["<x=a, y=0, z=0>"], solve, "invalid moon coordinate");
    }
}
