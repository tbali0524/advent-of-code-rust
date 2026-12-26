//! [aoc](https://adventofcode.com/2021/day/13)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashSet;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 13,
        title: "Transparent Origami",
        solution: ("724", "CPJBERUL"),
        example_solutions: vec![("17", "0")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut dots = Vec::new();
    let mut folds = Vec::new();
    let mut section_dots = true;
    for (idx, line) in input.iter().enumerate() {
        if section_dots {
            if line.is_empty() {
                section_dots = false;
                continue;
            }
            let coordinates = line.split(',').collect::<Vec<_>>();
            if coordinates.len() != 2 {
                Err(format!("invalid input: malformed dot at line {}", idx + 1))?;
            }
            let x = coordinates[0]
                .parse::<i32>()
                .map_err(|_| format!("invalid input: malformed dot at line {}", idx + 1))?;
            let y = coordinates[1]
                .parse::<i32>()
                .map_err(|_| format!("invalid input: malformed dot at line {}", idx + 1))?;
            if x < 0 || y < 0 {
                Err(format!(
                    "invalid input: negative dot coordinate at line {}",
                    idx + 1
                ))?;
            }
            dots.push([x, y]);
            continue;
        }
        let Some(fold) = line.strip_prefix("fold along ") else {
            return Err(format!("invalid input: malformed fold at line {}", idx + 1).into());
        };
        let Some((axis_str, position_str)) = fold.split_once('=') else {
            return Err(format!("invalid input: malformed fold at line {}", idx + 1).into());
        };
        let axis = match axis_str {
            "x" => 0,
            "y" => 1,
            _ => Err(format!("invalid input: malformed fold at line {}", idx + 1))?,
        };
        let position = position_str
            .parse::<i32>()
            .map_err(|_| format!("invalid input: malformed fold at line {}", idx + 1))?;
        if position <= 0 {
            Err(format!(
                "invalid input: fold position must be positive at line {}",
                idx + 1
            ))?;
        }
        folds.push((axis, position));
    }
    if folds.is_empty() {
        Err("invalid input: missing fold instructions")?;
    }
    // ---------- Part 1 + Part 2
    let mut ans1 = 0u64;
    let mut max_xy = [0usize, 0];
    for (i, &(axis, position)) in folds.iter().enumerate() {
        max_xy[axis] = position as usize;
        for dot in &mut dots {
            if dot[axis] > position {
                let reflected = 2 * position - dot[axis];
                if reflected < 0 {
                    Err("invalid input: dot lies outside foldable paper")?;
                }
                dot[axis] = reflected;
            }
        }
        if i == 0 {
            let unique_dots = dots
                .iter()
                .map(|dot| (dot[0], dot[1]))
                .collect::<HashSet<_>>();
            ans1 = unique_dots.len() as u64;
        }
    }
    let max_dot_x = dots
        .iter()
        .map(|dot| dot[0] as usize + 1)
        .max()
        .unwrap_or(0);
    let max_dot_y = dots
        .iter()
        .map(|dot| dot[1] as usize + 1)
        .max()
        .unwrap_or(0);
    let width = max_xy[0].max(max_dot_x);
    let height = max_xy[1].max(max_dot_y);
    let mut grid = vec![vec![' '; width]; height];
    for dot in &dots {
        grid[dot[1] as usize][dot[0] as usize] = '#';
    }
    let mut ans2 = String::new();
    let mut col = 0;
    while col < width {
        let mut glyph_rows = Vec::with_capacity(6);
        for row in &grid {
            let mut glyph_row = String::with_capacity(5);
            for dx in 0..5 {
                if col + dx < width {
                    glyph_row.push(row[col + dx]);
                } else {
                    glyph_row.push(' ');
                }
            }
            glyph_rows.push(glyph_row);
        }
        let glyph = glyph_rows.join("\n");
        let letter = match glyph.as_str() {
            " ##  \n#  # \n#    \n#    \n#  # \n ##  " => 'C',
            "###  \n#  # \n#  # \n###  \n#    \n#    " => 'P',
            "  ## \n   # \n   # \n   # \n#  # \n ##  " => 'J',
            "###  \n#  # \n###  \n#  # \n#  # \n###  " => 'B',
            "#### \n#    \n###  \n#    \n#    \n#### " => 'E',
            "###  \n#  # \n#  # \n###  \n# #  \n#  # " => 'R',
            "#  # \n#  # \n#  # \n#  # \n#  # \n ##  " => 'U',
            "#    \n#    \n#    \n#    \n#    \n#### " => 'L',
            _ => '?',
        };
        ans2.push(letter);
        col += 5;
    }
    Ok((ans1.to_string(), ans2))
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
    fn invalid_dot() {
        test_invalid_msg(&["1,2,3"], solve, "malformed dot");
    }

    #[test]
    fn invalid_fold_axis() {
        test_invalid_msg(&["1,2", "", "fold along z=3"], solve, "malformed fold");
    }

    #[test]
    fn invalid_fold_prefix() {
        test_invalid_msg(&["1,2", "", "not a fold"], solve, "malformed fold");
    }
}
