//! [aoc](https://adventofcode.com/2020/day/7)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 7,
        title: "Handy Haversacks",
        solution: ("115", "1250"),
        example_solutions: vec![("4", "32")],
        solve_method: SolveMethod::AITranslated,
    }
}

type Contains = HashMap<String, HashMap<String, usize>>;
type ContainedBy = HashMap<String, Vec<String>>;

fn parse_input(input: PuzzleInput) -> Result<(Contains, ContainedBy), PuzzleError> {
    let mut contains: Contains = HashMap::new();
    let mut contained_by: ContainedBy = HashMap::new();
    for &line in input {
        let tokens = line.split(' ').collect::<Vec<_>>();
        if tokens.len() < 7 || tokens[2] != "bags" || tokens[3] != "contain" {
            return Err(PuzzleError::from("invalid bag rule line"));
        }
        let bag = format!("{} {}", tokens[0], tokens[1]);
        if tokens.len() == 7 && tokens[4] == "no" && tokens[5] == "other" && tokens[6] == "bags." {
            contains.insert(bag, HashMap::new());
            continue;
        }
        if tokens.len() % 4 != 0 {
            return Err(PuzzleError::from("invalid bag rule line"));
        }
        let mut inner_bags = HashMap::new();
        for i in 1..tokens.len() / 4 {
            let count = tokens[4 * i]
                .parse::<usize>()
                .map_err(|_| PuzzleError::from("invalid bag count"))?;
            if !matches!(tokens[4 * i + 3], "bag," | "bags," | "bag." | "bags.") {
                return Err(PuzzleError::from("invalid bag rule suffix"));
            }
            let inner_bag = format!("{} {}", tokens[4 * i + 1], tokens[4 * i + 2]);
            inner_bags.insert(inner_bag.clone(), count);
            contained_by.entry(inner_bag).or_default().push(bag.clone());
        }
        contains.insert(bag, inner_bags);
    }
    Ok((contains, contained_by))
}

fn sum_container_bags(contained_by: &ContainedBy, start: &str) -> usize {
    let mut bags: HashSet<String> = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(start.to_string());
    while let Some(current) = queue.pop_front() {
        if let Some(containers) = contained_by.get(&current) {
            for container in containers {
                if bags.insert(container.clone()) {
                    queue.push_back(container.clone());
                }
            }
        }
    }
    bags.len()
}

fn sum_contained_bags(contains: &Contains, memo: &mut HashMap<String, usize>, bag: &str) -> usize {
    if let Some(&result) = memo.get(bag) {
        return result;
    }
    let mut ans = 0;
    if let Some(inner_bags) = contains.get(bag) {
        for (inner_bag, &count) in inner_bags {
            ans += count * (sum_contained_bags(contains, memo, inner_bag) + 1);
        }
    }
    memo.insert(bag.to_string(), ans);
    ans
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let (contains, contained_by) = parse_input(input)?;
    // ---------- Part 1
    let ans1 = sum_container_bags(&contained_by, "shiny gold");
    // ---------- Part 2
    let mut memo = HashMap::new();
    let ans2 = sum_contained_bags(&contains, &mut memo, "shiny gold");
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
    fn invalid_line() {
        test_invalid_msg(
            &["shiny gold bag contains no other bags."],
            solve,
            "invalid bag rule line",
        );
    }

    #[test]
    fn invalid_token_count() {
        test_invalid_msg(
            &["shiny gold bags contain 1 dark olive."],
            solve,
            "invalid bag rule line",
        );
    }

    #[test]
    fn invalid_count() {
        test_invalid_msg(
            &["shiny gold bags contain one dark olive bag."],
            solve,
            "invalid bag count",
        );
    }

    #[test]
    fn invalid_suffix() {
        test_invalid_msg(
            &["shiny gold bags contain 1 dark olive bag"],
            solve,
            "invalid bag rule suffix",
        );
    }
}
