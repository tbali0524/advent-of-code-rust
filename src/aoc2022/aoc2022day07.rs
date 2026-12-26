//! [aoc](https://adventofcode.com/2022/day/7)

use std::collections::HashMap;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2022,
        day: 7,
        title: "No Space Left On Device",
        solution: ("1390824", "7490863"),
        example_solutions: vec![("95437", "24933642")],
        solve_method: SolveMethod::AITranslated,
    }
}

const DIR_LIMIT: i64 = 100_000;
const TOTAL_SPACE: i64 = 70_000_000;
const SPACE_NEEDED: i64 = 30_000_000;

struct Directory {
    parent: Option<usize>,
    subdirs: HashMap<String, usize>,
    files_size: i64,
    was_listed: bool,
    total_size: i64,
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        return Err("input must not be empty".into());
    }
    let mut dirs = vec![Directory {
        parent: None,
        subdirs: HashMap::new(),
        files_size: 0,
        was_listed: false,
        total_size: 0,
    }];
    let mut workdir = 0usize;
    let mut i: isize = -1;
    let n = input.len() as isize;
    while i < n - 1 {
        i += 1;
        let line = input[i as usize];
        if line.is_empty() {
            return Err(format!("line {} must not be empty", i + 1).into());
        }
        let tokens = line.split(' ').collect::<Vec<_>>();
        if tokens.len() < 2 || tokens[0] != "$" {
            return Err(format!("each command line must start with `$ `, found `{line}`").into());
        }
        if tokens[1] == "cd" && tokens.len() == 3 {
            let target = tokens[2];
            if target == "/" {
                workdir = 0;
            } else if target == ".." {
                workdir = dirs[workdir]
                    .parent
                    .ok_or_else(|| format!("cannot use `cd ..` above root on line {}", i + 1))?;
            } else {
                if !dirs[workdir].was_listed {
                    return Err(format!(
                        "directory `{target}` not found because current directory was not listed yet on line {}",
                        i + 1
                    )
                    .into());
                }
                workdir = *dirs[workdir]
                    .subdirs
                    .get(target)
                    .ok_or_else(|| format!("directory `{target}` not found on line {}", i + 1))?;
            }
            continue;
        }
        if tokens[1] == "ls" && tokens.len() == 2 {
            loop {
                i += 1;
                if i >= n || input[i as usize].starts_with('$') {
                    break;
                }
                let entry = input[i as usize];
                if entry.is_empty() {
                    return Err(format!("line {} must not be empty", i + 1).into());
                }
                if dirs[workdir].was_listed {
                    continue;
                }
                let parts = entry.split(' ').collect::<Vec<_>>();
                if parts.len() != 2 {
                    return Err(
                        format!("`ls` output line must have two fields, found `{entry}`").into(),
                    );
                }
                if parts[0] == "dir" {
                    if dirs[workdir].subdirs.contains_key(parts[1]) {
                        return Err(format!(
                            "duplicate directory `{}` on line {}",
                            parts[1],
                            i + 1
                        )
                        .into());
                    }
                    let new_idx = dirs.len();
                    dirs.push(Directory {
                        parent: Some(workdir),
                        subdirs: HashMap::new(),
                        files_size: 0,
                        was_listed: false,
                        total_size: 0,
                    });
                    dirs[workdir].subdirs.insert(parts[1].to_string(), new_idx);
                } else {
                    let size = parts[0].parse::<i64>().map_err(|_| {
                        format!(
                            "file size must be a non-negative integer, found `{}` on line {}",
                            parts[0],
                            i + 1
                        )
                    })?;
                    if size < 0 {
                        return Err(format!(
                            "file size must be a non-negative integer, found `{}` on line {}",
                            parts[0],
                            i + 1
                        )
                        .into());
                    }
                    let new_size = dirs[workdir]
                        .files_size
                        .checked_add(size)
                        .ok_or("directory size overflow")?;
                    dirs[workdir].files_size = new_size;
                }
            }
            i -= 1;
            dirs[workdir].was_listed = true;
            continue;
        }
        return Err(format!("invalid command on line {}: `{line}`", i + 1).into());
    }
    // ---------- Compute directory total sizes
    for idx in (0..dirs.len()).rev() {
        let mut total = dirs[idx].files_size;
        for &child in dirs[idx].subdirs.values() {
            total = total
                .checked_add(dirs[child].total_size)
                .ok_or("directory total size overflow")?;
        }
        dirs[idx].total_size = total;
    }
    // ---------- Part 1
    let ans1 = dirs
        .iter()
        .filter(|dir| dir.total_size <= DIR_LIMIT)
        .map(|dir| dir.total_size)
        .sum::<i64>();
    // ---------- Part 2
    let extra_needed = dirs[0]
        .total_size
        .checked_sub(TOTAL_SPACE - SPACE_NEEDED)
        .ok_or("disk space calculation overflow")?;
    let ans2 = dirs
        .iter()
        .filter(|dir| dir.total_size >= extra_needed)
        .map(|dir| dir.total_size)
        .min()
        .ok_or("no directory large enough to free the required space")?;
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
    fn invalid_command() {
        test_invalid_msg(&["ls"], solve, "each command line must start with `$ `");
    }

    #[test]
    fn invalid_cd_unknown() {
        test_invalid_msg(
            &["$ cd /", "$ ls", "$ cd missing"],
            solve,
            "directory `missing` not found",
        );
    }

    #[test]
    fn invalid_cd_above_root() {
        test_invalid_msg(
            &["$ cd /", "$ cd .."],
            solve,
            "cannot use `cd ..` above root",
        );
    }

    #[test]
    fn invalid_ls_entry() {
        test_invalid_msg(
            &["$ cd /", "$ ls", "123"],
            solve,
            "`ls` output line must have two fields",
        );
    }

    #[test]
    fn invalid_file_size() {
        test_invalid_msg(
            &["$ cd /", "$ ls", "abc file.txt"],
            solve,
            "file size must be a non-negative integer",
        );
    }
}
