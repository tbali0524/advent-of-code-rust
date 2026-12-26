//! [aoc](https://adventofcode.com/2021/day/21)

use std::collections::HashMap;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 21,
        title: "Dirac Dice",
        solution: ("713328", "92399285032143"),
        example_solutions: vec![("739785", "444356092776315")],
        solve_method: SolveMethod::AITranslated,
    }
}

const MAX_POS: usize = 10;
const ROLLS_PER_MOVE: usize = 3;
const DICE_SIDES_PART1: u64 = 100;
const DICE_SIDES_PART2: usize = 3;
const WIN_SCORE_PART1: usize = 1000;
const WIN_SCORE_PART2: usize = 21;

type WinCounts = (u64, u64);
type Memo = HashMap<(usize, usize, usize, usize, usize, usize, usize), WinCounts>;

fn count_wins(
    positions: [usize; 2],
    scores: [usize; 2],
    player: usize,
    idx_roll: usize,
    sum_roll: usize,
    memo: &mut Memo,
) -> WinCounts {
    let hash = (
        positions[0],
        positions[1],
        scores[0],
        scores[1],
        player,
        idx_roll,
        sum_roll,
    );
    if let Some(&result) = memo.get(&hash) {
        return result;
    }
    if scores[0] >= WIN_SCORE_PART2 {
        return (1, 0);
    }
    if scores[1] >= WIN_SCORE_PART2 {
        return (0, 1);
    }
    let mut ans = (0u64, 0u64);
    for roll in 1..=DICE_SIDES_PART2 {
        if idx_roll < ROLLS_PER_MOVE - 1 {
            let result = count_wins(
                positions,
                scores,
                player,
                idx_roll + 1,
                sum_roll + roll,
                memo,
            );
            ans.0 += result.0;
            ans.1 += result.1;
            continue;
        }
        let mut new_positions = positions;
        new_positions[player] = (positions[player] + sum_roll + roll) % MAX_POS;
        let mut new_scores = scores;
        new_scores[player] += new_positions[player] + 1;
        let result = count_wins(new_positions, new_scores, 1 - player, 0, 0, memo);
        ans.0 += result.0;
        ans.1 += result.1;
    }
    memo.insert(hash, ans);
    ans
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 2 {
        Err("input must have two lines")?;
    }
    let mut start_positions = [0usize; 2];
    let mut seen_players = [false; 2];
    for &line in input {
        let rest = line
            .strip_prefix("Player ")
            .ok_or_else(|| format!("invalid input line `{line}`"))?;
        let (player_s, pos_s) = rest
            .split_once(" starting position: ")
            .ok_or_else(|| format!("invalid input line `{line}`"))?;
        let player = player_s
            .parse::<usize>()
            .map_err(|_| format!("invalid input line `{line}`"))?;
        let start_pos = pos_s
            .parse::<usize>()
            .map_err(|_| format!("invalid input line `{line}`"))?;
        if !(1..=2).contains(&player) || !(1..=MAX_POS).contains(&start_pos) {
            Err(format!("invalid input line `{line}`"))?;
        }
        seen_players[player - 1] = true;
        start_positions[player - 1] = start_pos - 1;
    }
    if !seen_players[0] || !seen_players[1] {
        Err("input must contain both players")?;
    }
    // ---------- Part 1
    let mut count_rolls = 0u64;
    let mut positions = start_positions;
    let mut scores = [0usize; 2];
    let ans1 = 'game: loop {
        for player in 0..2 {
            let mut sum_roll = 0usize;
            for _ in 0..ROLLS_PER_MOVE {
                let roll = (count_rolls % DICE_SIDES_PART1 + 1) as usize;
                count_rolls += 1;
                sum_roll += roll;
            }
            positions[player] = (positions[player] + sum_roll) % MAX_POS;
            scores[player] += positions[player] + 1;
            if scores[player] >= WIN_SCORE_PART1 {
                break 'game count_rolls * scores[1 - player] as u64;
            }
        }
    };
    // ---------- Part 2
    let mut memo = Memo::new();
    let (wins0, wins1) = count_wins(start_positions, [0, 0], 0, 0, 0, &mut memo);
    let ans2 = wins0.max(wins1);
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
    fn invalid_line_count() {
        test_invalid_msg(&["a", "b", "c"], solve, "input must have two lines");
    }

    #[test]
    fn invalid_line_format() {
        test_invalid_msg(
            &["Player x starting position: 1", "a"],
            solve,
            "invalid input",
        );
    }

    #[test]
    fn invalid_position() {
        test_invalid_msg(
            &[
                "Player 1 starting position: 0",
                "Player 2 starting position: 11",
            ],
            solve,
            "invalid input",
        );
    }
}
