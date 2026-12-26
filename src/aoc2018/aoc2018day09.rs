//! [aoc](https://adventofcode.com/2018/day/9)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 9,
        title: "Marble Mania",
        solution: ("429943", "3615691746"),
        example_solutions: vec![
            ("32", "0"),
            ("8317", "0"),
            ("146373", "0"),
            ("2764", "0"),
            ("54718", "0"),
            ("37305", "0"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

const INPUT_FORMAT: &str =
    "input must match `<players> players; last marble is worth <points> points`";

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    let tokens = input[0].split_whitespace().collect::<Vec<_>>();
    if tokens.len() != 8
        || tokens[1] != "players;"
        || tokens[2] != "last"
        || tokens[3] != "marble"
        || tokens[4] != "is"
        || tokens[5] != "worth"
        || tokens[7] != "points"
    {
        Err(INPUT_FORMAT)?;
    }
    let count_players = tokens[0]
        .parse::<usize>()
        .map_err(|_| "invalid number of players")?;
    let last_marble = tokens[6]
        .parse::<usize>()
        .map_err(|_| "invalid last marble")?;
    if count_players == 0 {
        Err("number of players must be positive")?;
    }
    if last_marble == 0 {
        Err("last marble must be positive")?;
    }
    // ---------- Part 1 + 2
    let part2_multiplier = if last_marble > 10_000 { 100 } else { 1 };
    let total_marbles = last_marble
        .checked_mul(part2_multiplier)
        .ok_or("last marble is too large")?;
    if u32::try_from(total_marbles).is_err() {
        Err("last marble is too large")?;
    }
    let mut scores = vec![0u64; count_players];
    // Node ids are the marble values themselves. Only prev/next links are needed.
    let mut prev = vec![0u32; total_marbles + 1];
    let mut next = vec![0u32; total_marbles + 1];
    let mut current = 0u32;
    let mut player = 0usize;
    let mut ans1 = 0u64;
    for marble in 1..=total_marbles {
        if marble % 23 != 0 {
            current = next[current as usize];
            let marble_id = marble as u32;
            let old_next = next[current as usize];
            prev[marble_id as usize] = current;
            next[marble_id as usize] = old_next;
            next[current as usize] = marble_id;
            prev[old_next as usize] = marble_id;
            current = marble_id;
        } else {
            for _ in 0..6 {
                current = prev[current as usize];
            }
            let removed = prev[current as usize];
            scores[player] += marble as u64 + u64::from(removed);
            let before = prev[removed as usize];
            next[before as usize] = current;
            prev[current as usize] = before;
        }
        player = (player + 1) % count_players;
        if marble == last_marble {
            ans1 = scores.iter().copied().max().unwrap_or(0);
        }
    }
    let ans2 = scores.iter().copied().max().unwrap_or(0);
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
    fn example4() {
        test_case(metadata, solve, 4);
    }

    #[test]
    fn example5() {
        test_case(metadata, solve, 5);
    }

    #[test]
    fn example6() {
        test_case(metadata, solve, 6);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_format() {
        test_invalid_msg(
            &["9 elves; last marble is worth 25 points"],
            solve,
            "input must match",
        );
    }

    #[test]
    fn invalid_zero_players() {
        test_invalid_msg(
            &["0 players; last marble is worth 25 points"],
            solve,
            "number of players must be positive",
        );
    }

    #[test]
    fn invalid_zero_marble() {
        test_invalid_msg(
            &["9 players; last marble is worth 0 points"],
            solve,
            "last marble must be positive",
        );
    }

    #[test]
    fn invalid_non_numeric() {
        test_invalid(&["x players; last marble is worth 25 points"], solve);
    }
}
