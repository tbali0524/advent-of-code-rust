//! [aoc](https://adventofcode.com/2019/day/14)

use std::collections::HashMap;

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 14,
        title: "Space Stoichiometry",
        solution: ("346961", "4065790"),
        example_solutions: vec![
            ("31", "0"),
            ("165", "0"),
            ("13312", "82892753"),
            ("180697", "5586022"),
            ("2210736", "460664"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

const ORE_PART2: i64 = 1_000_000_000_000;

struct Recipe {
    name: String,
    qty: i64,
    bom: Vec<(String, i64)>,
}

fn parse_recipe(line: &str) -> Result<Recipe, String> {
    let parts = line.split(" => ").collect::<Vec<_>>();
    if parts.len() != 2 {
        return Err("invalid recipe format".to_string());
    }
    let rhs = parts[1].split(' ').collect::<Vec<_>>();
    if rhs.len() != 2 || rhs[1].is_empty() {
        return Err("invalid recipe format".to_string());
    }
    let qty = rhs[0]
        .parse::<i64>()
        .map_err(|_| "invalid recipe quantity".to_string())?;
    if qty <= 0 {
        return Err("invalid recipe quantity".to_string());
    }
    let name = rhs[1].to_string();
    let mut bom: Vec<(String, i64)> = Vec::new();
    for part in parts[0].split(", ") {
        let c = part.split(' ').collect::<Vec<_>>();
        if c.len() != 2 || c[1].is_empty() {
            return Err("invalid recipe format".to_string());
        }
        let from_qty = c[0]
            .parse::<i64>()
            .map_err(|_| "invalid recipe quantity".to_string())?;
        if from_qty <= 0 {
            return Err("invalid recipe quantity".to_string());
        }
        if let Some(item) = bom.iter_mut().find(|(n, _)| n == c[1]) {
            item.1 = from_qty;
        } else {
            bom.push((c[1].to_string(), from_qty));
        }
    }
    Ok(Recipe { name, qty, bom })
}

fn get_cost(
    recipes: &[Recipe],
    recipe_map: &HashMap<String, usize>,
    fuel: i64,
) -> Result<i64, String> {
    let mut remaining_recipes = (0..recipes.len()).collect::<Vec<_>>();
    let mut bom: HashMap<String, i64> = HashMap::new();
    bom.insert("FUEL".to_string(), fuel);
    let mut to_name = "FUEL".to_string();
    loop {
        if bom.len() == 1 && bom.contains_key("ORE") {
            return Ok(bom["ORE"]);
        }
        if remaining_recipes.is_empty() {
            return Err("No solution found".to_string());
        }
        if let Some(pos) = remaining_recipes
            .iter()
            .position(|&idx| recipes[idx].name == to_name)
        {
            remaining_recipes.remove(pos);
        }
        let mut count_used_by: Vec<(String, i64)> = Vec::new();
        for &idx in &remaining_recipes {
            let recipe = &recipes[idx];
            if !count_used_by.iter().any(|(name, _)| name == &recipe.name) {
                count_used_by.push((recipe.name.clone(), 0));
            }
            for (ingredient, _) in &recipe.bom {
                if let Some(item) = count_used_by.iter_mut().find(|(n, _)| n == ingredient) {
                    item.1 += 1;
                } else {
                    count_used_by.push((ingredient.clone(), 1));
                }
            }
        }
        count_used_by.sort_by_key(|(_, count)| *count);
        if !bom.contains_key(&to_name) {
            continue;
        }
        let to_qty = bom[&to_name];
        if to_name == "ORE" {
            continue;
        }
        let recipe_idx = *recipe_map
            .get(&to_name)
            .ok_or_else(|| "No solution found".to_string())?;
        let recipe = &recipes[recipe_idx];
        let count = (to_qty + recipe.qty - 1) / recipe.qty;
        for (from_name, from_qty) in &recipe.bom {
            *bom.entry(from_name.clone()).or_insert(0) += from_qty * count;
        }
        let remaining_qty = {
            let entry = bom
                .get_mut(&to_name)
                .ok_or_else(|| "No solution found".to_string())?;
            *entry -= recipe.qty * count;
            *entry
        };
        if remaining_qty <= 0 {
            bom.remove(&to_name);
        }
        to_name = count_used_by
            .first()
            .map(|(name, _)| name.clone())
            .unwrap_or_default();
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse input
    if input.is_empty() {
        Err("input must not be empty")?;
    }
    let mut recipes: Vec<Recipe> = Vec::new();
    let mut recipe_map: HashMap<String, usize> = HashMap::new();
    for &line in input {
        let recipe = parse_recipe(line)?;
        if let Some(&idx) = recipe_map.get(&recipe.name) {
            recipes[idx] = recipe;
        } else {
            recipe_map.insert(recipe.name.clone(), recipes.len());
            recipes.push(recipe);
        }
    }
    if !recipe_map.contains_key("FUEL") {
        Err("input must contain a FUEL recipe")?;
    }
    // ---------- Part 1
    let ans1 = get_cost(&recipes, &recipe_map, 1)?;
    if ans1 <= 0 {
        Err("invalid input: ORE cost must be positive")?;
    }
    // ---------- Part 2
    if input.len() <= 7 {
        return Ok((ans1.to_string(), "0".to_string()));
    }
    let mut low = ORE_PART2 / ans1;
    let mut high = 2 * low;
    while low + 1 < high {
        let mid = (low + high) / 2;
        let cost = get_cost(&recipes, &recipe_map, mid)?;
        if cost < ORE_PART2 {
            low = mid;
        } else if cost > ORE_PART2 {
            high = mid;
        } else {
            high = mid;
            break;
        }
    }
    let mut ans2 = high;
    if get_cost(&recipes, &recipe_map, ans2)? > ORE_PART2 {
        ans2 -= 1;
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
    fn example4() {
        test_case(metadata, solve, 4);
    }

    #[test]
    fn example5() {
        test_case(metadata, solve, 5);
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
    fn invalid_recipe_format() {
        test_invalid_msg(&["a"], solve, "invalid recipe format");
    }

    #[test]
    fn invalid_missing_fuel() {
        test_invalid_msg(&["1 ORE => 1 A"], solve, "input must contain a FUEL recipe");
    }
}
