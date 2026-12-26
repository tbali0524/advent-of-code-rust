//! [aoc](https://adventofcode.com/2021/day/22)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 22,
        title: "Reactor Reboot",
        solution: ("644257", "1235484513229032"),
        example_solutions: vec![
            ("39", "39"),
            ("590784", "0"),
            ("474140", "2758514936282235"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

const CLIP_PART1: i64 = 50;

struct Cuboid {
    from: [i64; 3],
    to: [i64; 3],
    is_on: bool,
}

fn parse_range(s: &str, axis_prefix: &str) -> Result<(i64, i64), crate::aoc::PuzzleError> {
    let rest = s.strip_prefix(axis_prefix).ok_or("invalid input")?;
    let (from_s, to_s) = rest.split_once("..").ok_or("invalid input")?;
    let from = from_s.parse::<i64>().map_err(|_| "invalid input")?;
    let to = to_s.parse::<i64>().map_err(|_| "invalid input")?;
    if from > to {
        Err("invalid input")?;
    }
    Ok((from, to))
}

fn cuboid_from_string(line: &str) -> Result<Cuboid, crate::aoc::PuzzleError> {
    let (is_on, rest) = if let Some(rest) = line.strip_prefix("on ") {
        (true, rest)
    } else if let Some(rest) = line.strip_prefix("off ") {
        (false, rest)
    } else {
        Err("invalid input")?;
        unreachable!()
    };
    let (x_s, yz_s) = rest.split_once(',').ok_or("invalid input")?;
    let (y_s, z_s) = yz_s.split_once(',').ok_or("invalid input")?;
    let (fx, tx) = parse_range(x_s, "x=")?;
    let (fy, ty) = parse_range(y_s, "y=")?;
    let (fz, tz) = parse_range(z_s, "z=")?;
    Ok(Cuboid {
        from: [fx, fy, fz],
        to: [tx, ty, tz],
        is_on,
    })
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut dividers: [Vec<i64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut cuboids = Vec::with_capacity(input.len());
    for &line in input {
        let c = cuboid_from_string(line)?;
        for i in 0..3 {
            dividers[i].push(c.from[i]);
            dividers[i].push(c.to[i] + 1);
        }
        cuboids.push(c);
    }
    for axis in &mut dividers {
        axis.push(-CLIP_PART1);
        axis.push(CLIP_PART1 + 1);
        axis.sort_unstable();
        axis.dedup();
    }
    // ---------- Part 1 + 2
    let nx = dividers[0].len();
    let ny = dividers[1].len();
    let nz = dividers[2].len();
    let plane = ny * nz;
    let mut region_on = vec![false; nx * plane];
    for c in &cuboids {
        let mut pos_from = [0usize; 3];
        let mut pos_to = [0usize; 3];
        for i in 0..3 {
            pos_from[i] = dividers[i]
                .binary_search(&c.from[i])
                .map_err(|_| "invalid input")?;
            pos_to[i] = dividers[i]
                .binary_search(&(c.to[i] + 1))
                .map_err(|_| "invalid input")?;
        }
        for idx_x in pos_from[0]..pos_to[0] {
            for idx_y in pos_from[1]..pos_to[1] {
                let base = idx_x * plane + idx_y * nz;
                let start = base + pos_from[2];
                let end = base + pos_to[2];
                region_on[start..end].fill(c.is_on);
            }
        }
    }
    let mut ans1 = 0i64;
    let mut ans2 = 0i64;
    let clip_to = CLIP_PART1 + 1;
    for idx_x in 0..nx - 1 {
        let dx = dividers[0][idx_x + 1] - dividers[0][idx_x];
        let x_inside = dividers[0][idx_x] >= -CLIP_PART1 && dividers[0][idx_x + 1] <= clip_to;
        for idx_y in 0..ny - 1 {
            let dy = dividers[1][idx_y + 1] - dividers[1][idx_y];
            let xy_inside =
                x_inside && dividers[1][idx_y] >= -CLIP_PART1 && dividers[1][idx_y + 1] <= clip_to;
            let base = idx_x * plane + idx_y * nz;
            for idx_z in 0..nz - 1 {
                if !region_on[base + idx_z] {
                    continue;
                }
                let dz = dividers[2][idx_z + 1] - dividers[2][idx_z];
                let size = dx * dy * dz;
                ans2 += size;
                if xy_inside
                    && dividers[2][idx_z] >= -CLIP_PART1
                    && dividers[2][idx_z + 1] <= clip_to
                {
                    ans1 += size;
                }
            }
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn example3() {
        test_case(metadata, solve, 3);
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
        test_invalid_msg(
            &["on x=1..2,y=3..4,z=5..6", "toggle x=1..2,y=3..4,z=5..6"],
            solve,
            "invalid input",
        );
    }

    #[test]
    fn invalid_range() {
        test_invalid_msg(&["on x=5..2,y=3..4,z=5..6"], solve, "invalid input");
    }
}
