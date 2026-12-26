//! AoC 2020 Day 22: Crab Combat.
//!
//! [aoc](https://adventofcode.com/2020/day/22)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashSet, VecDeque};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 22,
        title: "Crab Combat",
        solution: ("34566", "31854"),
        example_solutions: vec![("306", "291"), ("105", "105")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let players = parse_input(input)?;
    let players_part2 = [players[0].clone(), players[1].clone()];

    // ---------- Part 1
    let mut game = SpaceCardGame::new(players, false);
    let winner = game.battle()?;
    let ans1 = game.get_score(winner);

    // ---------- Part 2
    if players_part2[0].count_cards() > 1000 {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    let mut game = SpaceCardGame::new(players_part2, true);
    let winner = game.battle()?;
    let ans2 = game.get_score(winner);

    Ok((ans1.to_string(), ans2.to_string()))
}

fn parse_input(input: PuzzleInput) -> Result<[SpaceCardDeck; 2], crate::aoc::PuzzleError> {
    if input.len() < 5 {
        Err("invalid input")?;
    }
    let mut players: [Option<SpaceCardDeck>; 2] = [None, None];
    let mut idx_line = 0;
    while idx_line < input.len() {
        let line = input[idx_line];
        if !line.starts_with("Player ") || !line.ends_with(':') || line.len() < 9 {
            Err("invalid input")?;
        }
        let player_number: usize = line[7..line.len() - 1]
            .parse()
            .map_err(|_| "invalid input")?;
        if player_number != 1 && player_number != 2 {
            Err("invalid input")?;
        }
        let idx_player = player_number - 1;
        idx_line += 1;
        let mut cards = Vec::new();
        while idx_line < input.len() && !input[idx_line].is_empty() {
            let card: i64 = input[idx_line].parse().map_err(|_| "invalid input")?;
            if card <= 0 {
                Err("invalid input")?;
            }
            cards.push(card);
            idx_line += 1;
        }
        players[idx_player] = Some(SpaceCardDeck::new(cards));
        while idx_line < input.len() && input[idx_line].is_empty() {
            idx_line += 1;
        }
    }
    match (players[0].take(), players[1].take()) {
        (Some(player0), Some(player1)) => Ok([player0, player1]),
        _ => Err("invalid input".into()),
    }
}

// ------------------------------------------------------------
#[derive(Clone)]
struct SpaceCardDeck {
    /// Cards are stored in top-to-bottom order.
    cards: VecDeque<i64>,
}

impl SpaceCardDeck {
    fn new(cards: Vec<i64>) -> Self {
        Self {
            cards: cards.into(),
        }
    }

    fn count_cards(&self) -> usize {
        self.cards.len()
    }

    fn get_score(&self) -> i64 {
        self.cards
            .iter()
            .rev()
            .enumerate()
            .map(|(idx, &value)| (idx as i64 + 1) * value)
            .sum()
    }

    fn draw_from_top(&mut self) -> i64 {
        self.cards
            .pop_front()
            .expect("deck cannot be empty when drawing")
    }

    fn add_to_bottom(&mut self, loser: i64, winner: i64) {
        // In top-to-bottom order the winner's card lies above the loser's card.
        self.cards.push_back(winner);
        self.cards.push_back(loser);
    }

    fn copy_deck(&self, count_cards: usize) -> Option<Self> {
        if count_cards == 0 {
            return None;
        }
        Some(Self {
            cards: self.cards.iter().take(count_cards).copied().collect(),
        })
    }
}

// ------------------------------------------------------------
struct SpaceCardGame {
    players: [SpaceCardDeck; 2],
    memo: HashSet<Vec<i64>>,
    recursive: bool,
}

impl SpaceCardGame {
    fn new(players: [SpaceCardDeck; 2], recursive: bool) -> Self {
        Self {
            players,
            memo: HashSet::new(),
            recursive,
        }
    }

    fn get_score(&self, idx_player: usize) -> i64 {
        self.players[idx_player].get_score()
    }

    /// Returns the id of the winner.
    fn battle(&mut self) -> Result<usize, crate::aoc::PuzzleError> {
        loop {
            if self.players[0].count_cards() == 0 {
                return Ok(1);
            }
            if self.players[1].count_cards() == 0 {
                return Ok(0);
            }
            let mut state = Vec::with_capacity(
                self.players[0].count_cards() + self.players[1].count_cards() + 1,
            );
            state.extend(self.players[0].cards.iter().copied());
            state.push(0);
            state.extend(self.players[1].cards.iter().copied());
            if !self.memo.insert(state) {
                return Ok(0);
            }
            let drawn_cards = [
                self.players[0].draw_from_top(),
                self.players[1].draw_from_top(),
            ];
            let winner = self.get_turn_result(drawn_cards)?;
            if winner < 0 {
                continue;
            }
            let winner_idx = winner as usize;
            self.players[winner_idx]
                .add_to_bottom(drawn_cards[1 - winner_idx], drawn_cards[winner_idx]);
        }
    }

    fn get_turn_result(&self, drawn_cards: [i64; 2]) -> Result<i64, crate::aoc::PuzzleError> {
        if self.recursive {
            let count_cards0 = self.players[0].count_cards() as i64;
            let count_cards1 = self.players[1].count_cards() as i64;
            if drawn_cards[0] <= count_cards0 && drawn_cards[1] <= count_cards1 {
                let deck0 = self.players[0]
                    .copy_deck(drawn_cards[0] as usize)
                    .ok_or("invalid input")?;
                let deck1 = self.players[1]
                    .copy_deck(drawn_cards[1] as usize)
                    .ok_or("invalid input")?;
                let mut game = SpaceCardGame::new([deck0, deck1], true);
                return Ok(game.battle()? as i64);
            }
        }
        if drawn_cards[0] > drawn_cards[1] {
            return Ok(0);
        }
        if drawn_cards[0] < drawn_cards[1] {
            return Ok(1);
        }
        Ok(-1)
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_too_short() {
        test_invalid_msg(&["Player 1:", "1", "2"], solve, "invalid input");
    }

    #[test]
    fn invalid_header() {
        test_invalid_msg(
            &["Player X:", "1", "", "Player 2:", "2"],
            solve,
            "invalid input",
        );
    }

    #[test]
    fn invalid_card() {
        test_invalid_msg(
            &["Player 1:", "abc", "", "Player 2:", "2"],
            solve,
            "invalid input",
        );
    }

    #[test]
    fn invalid_missing_player() {
        test_invalid_msg(&["Player 1:", "1", "2", "3", "4"], solve, "invalid input");
    }
}
