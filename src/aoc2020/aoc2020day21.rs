//! AoC 2020 Day 21: Allergen Assessment.
//!
//! [aoc](https://adventofcode.com/2020/day/21)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2020,
        day: 21,
        title: "Allergen Assessment",
        solution: (
            "2380",
            "ktpbgdn,pnpfjb,ndfb,rdhljms,xzfj,bfgcms,fkcmf,hdqkqhh",
        ),
        example_solutions: vec![("5", "mxmxvkd,sqjhc,fvjkl")],
        solve_method: SolveMethod::AITranslated,
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.is_empty() {
        Err("invalid input")?;
    }
    let mut ingredients: HashMap<String, usize> = HashMap::new();
    let mut ingredient_names: Vec<String> = Vec::new();
    let mut allergens: HashMap<String, usize> = HashMap::new();
    let mut allergen_names: Vec<String> = Vec::new();
    let mut recipes: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();

    for &line in input {
        let parts: Vec<&str> = line.split(" (contains ").collect();
        if line.is_empty() || parts.len() != 2 {
            Err("invalid input")?;
        }
        let ingredient_part = parts[0];
        let allergen_part = parts[1];
        if !allergen_part.ends_with(')') {
            Err("invalid input")?;
        }
        let allergen_inner = &allergen_part[..allergen_part.len() - 1];
        if ingredient_part.is_empty() || allergen_inner.is_empty() {
            Err("invalid input")?;
        }

        let mut id_ingreds = Vec::new();
        for name in ingredient_part.split(' ') {
            if name.is_empty() {
                Err("invalid input")?;
            }
            let id = match ingredients.get(name) {
                Some(&id) => id,
                None => {
                    let id = ingredient_names.len();
                    ingredients.insert(name.to_string(), id);
                    ingredient_names.push(name.to_string());
                    id
                }
            };
            id_ingreds.push(id);
        }

        let mut id_allergs = Vec::new();
        for name in allergen_inner.split(", ") {
            if name.is_empty() {
                Err("invalid input")?;
            }
            let id = match allergens.get(name) {
                Some(&id) => id,
                None => {
                    let id = allergen_names.len();
                    allergens.insert(name.to_string(), id);
                    allergen_names.push(name.to_string());
                    id
                }
            };
            id_allergs.push(id);
        }

        recipes.push((id_ingreds, id_allergs));
    }

    // ---------- Part 1
    let mut can_come_from: Vec<HashSet<usize>> = vec![HashSet::new(); allergen_names.len()];
    let mut can_contain: Vec<HashSet<usize>> = vec![HashSet::new(); ingredient_names.len()];

    for recipe in &recipes {
        let id_ingreds: HashSet<usize> = recipe.0.iter().copied().collect();
        for &id_allerg in &recipe.1 {
            if can_come_from[id_allerg].is_empty() {
                for &id_ingred in &id_ingreds {
                    can_come_from[id_allerg].insert(id_ingred);
                    can_contain[id_ingred].insert(id_allerg);
                }
            } else {
                let removed: Vec<usize> = can_come_from[id_allerg]
                    .iter()
                    .copied()
                    .filter(|id_ingred| !id_ingreds.contains(id_ingred))
                    .collect();
                for id_ingred in removed {
                    can_come_from[id_allerg].remove(&id_ingred);
                    can_contain[id_ingred].remove(&id_allerg);
                }
            }
        }
    }

    let mut ans1 = 0;
    for recipe in &recipes {
        for &id_ingred in &recipe.0 {
            if can_contain[id_ingred].is_empty() {
                ans1 += 1;
            }
        }
    }

    // ---------- Part 2
    let mut remaining_allergs = vec![true; allergen_names.len()];
    let mut pairs: Vec<(String, String)> = Vec::new();
    while remaining_allergs.iter().any(|&remaining| remaining) {
        let mut id_best_allerg = None;
        let mut best = usize::MAX;
        for (id_allerg, &remaining) in remaining_allergs.iter().enumerate() {
            if remaining {
                let current = can_come_from[id_allerg].len();
                if current < best {
                    id_best_allerg = Some(id_allerg);
                    best = current;
                }
            }
        }
        let id_best_allerg = id_best_allerg.ok_or("no solution found")?;
        if best != 1 {
            Err("no solution found")?;
        }
        let id_ingred = *can_come_from[id_best_allerg]
            .iter()
            .next()
            .ok_or("no solution found")?;
        let name_ingred = ingredient_names[id_ingred].clone();
        let name_allerg = allergen_names[id_best_allerg].clone();
        pairs.push((name_ingred, name_allerg));
        remaining_allergs[id_best_allerg] = false;
        for can_from in &mut can_come_from {
            can_from.remove(&id_ingred);
        }
    }
    pairs.sort_by(|a, b| a.1.cmp(&b.1));
    let ans2 = pairs
        .iter()
        .map(|pair| pair.0.as_str())
        .collect::<Vec<_>>()
        .join(",");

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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "invalid input");
    }

    #[test]
    fn invalid_missing_allergen_part() {
        test_invalid_msg(&["abc def"], solve, "invalid input");
    }

    #[test]
    fn invalid_missing_close_paren() {
        test_invalid_msg(&["abc def (contains xyz"], solve, "invalid input");
    }

    #[test]
    fn invalid_empty_ingredient() {
        test_invalid_msg(&["abc  def (contains xyz)"], solve, "invalid input");
    }
}
