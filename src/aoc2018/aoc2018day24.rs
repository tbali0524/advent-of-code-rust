//! [aoc](https://adventofcode.com/2018/day/24)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2018,
        day: 24,
        title: "Immune System Simulator 20XX",
        solution: ("22859", "2834"),
        example_solutions: vec![("5216", "51")],
        solve_method: SolveMethod::AITranslated,
    }
}

const IMMUNE_SYSTEM: usize = 0;
const INFECTION: usize = 1;

#[derive(Clone)]
struct ArmyGroup {
    army_type: usize,
    hp: u64,
    weaknesses: Vec<String>,
    immunities: Vec<String>,
    damage: u64,
    damage_type: String,
    initiative: u64,
    units: u64,
    targeting: Option<usize>,
    targeted_by: Option<usize>,
}

fn parse_positive(s: &str, what: &str) -> Result<u64, String> {
    let value = s
        .parse::<u64>()
        .map_err(|_| format!("{what} must be a non-negative integer, found `{s}`"))?;
    if value == 0 {
        return Err(format!("{what} must be positive"));
    }
    Ok(value)
}

fn parse_damage_types(s: &str) -> Result<Vec<String>, String> {
    let mut types = Vec::new();
    for item in s.split(", ") {
        if item.is_empty() || !item.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(format!("invalid damage type `{item}`"));
        }
        types.push(item.to_string());
    }
    Ok(types)
}

fn parse_group(line: &str, army_type: usize) -> Result<ArmyGroup, String> {
    let (left, right) = line
        .split_once(" with an attack that does ")
        .ok_or_else(|| format!("invalid unit group line `{line}`"))?;
    let right_parts = right.split_whitespace().collect::<Vec<&str>>();
    if right_parts.len() != 6
        || right_parts[2] != "damage"
        || right_parts[3] != "at"
        || right_parts[4] != "initiative"
    {
        return Err(format!("invalid attack description in line `{line}`"));
    }
    let damage = parse_positive(right_parts[0], "damage")?;
    let damage_type = right_parts[1];
    if !damage_type.bytes().all(|b| b.is_ascii_lowercase()) {
        return Err(format!(
            "invalid damage type `{damage_type}` in line `{line}`"
        ));
    }
    let initiative = parse_positive(right_parts[5], "initiative")?;

    let (units_part, rest) = left
        .split_once(" units each with ")
        .ok_or_else(|| format!("invalid unit count in line `{line}`"))?;
    let units = parse_positive(units_part, "units")?;
    let (hp_part, tail) = rest
        .split_once(" hit points")
        .ok_or_else(|| format!("invalid hit points in line `{line}`"))?;
    let hp = parse_positive(hp_part, "hit points")?;

    let mut weaknesses = Vec::new();
    let mut immunities = Vec::new();
    if !tail.is_empty() {
        let inner = tail
            .strip_prefix(" (")
            .and_then(|s| s.strip_suffix(')'))
            .ok_or_else(|| format!("invalid modifier list in line `{line}`"))?;
        for clause in inner.split("; ") {
            if let Some(list) = clause.strip_prefix("weak to ") {
                weaknesses = parse_damage_types(list)?;
            } else if let Some(list) = clause.strip_prefix("immune to ") {
                immunities = parse_damage_types(list)?;
            } else {
                return Err(format!("invalid modifier `{clause}` in line `{line}`"));
            }
        }
    }

    Ok(ArmyGroup {
        army_type,
        hp,
        weaknesses,
        immunities,
        damage,
        damage_type: damage_type.to_string(),
        initiative,
        units,
        targeting: None,
        targeted_by: None,
    })
}

fn parse_input(input: PuzzleInput) -> Result<Vec<ArmyGroup>, String> {
    if input.is_empty() {
        return Err("input must not be empty".to_string());
    }
    let mut groups = Vec::new();
    let mut current_army = None;
    let mut seen_army = [false; 2];
    for &line in input {
        if line.is_empty() {
            continue;
        }
        if line == "Immune System:" {
            if seen_army[IMMUNE_SYSTEM] {
                return Err("input must contain only one `Immune System:` header".to_string());
            }
            seen_army[IMMUNE_SYSTEM] = true;
            current_army = Some(IMMUNE_SYSTEM);
            continue;
        }
        if line == "Infection:" {
            if seen_army[INFECTION] {
                return Err("input must contain only one `Infection:` header".to_string());
            }
            seen_army[INFECTION] = true;
            current_army = Some(INFECTION);
            continue;
        }
        let army_type =
            current_army.ok_or_else(|| "unit group line must follow an army header".to_string())?;
        groups.push(parse_group(line, army_type)?);
    }
    if !seen_army[IMMUNE_SYSTEM] {
        return Err("input must contain `Immune System:` header".to_string());
    }
    if !seen_army[INFECTION] {
        return Err("input must contain `Infection:` header".to_string());
    }
    if !groups.iter().any(|g| g.army_type == IMMUNE_SYSTEM) {
        return Err("input must contain at least one immune system unit group".to_string());
    }
    if !groups.iter().any(|g| g.army_type == INFECTION) {
        return Err("input must contain at least one infection unit group".to_string());
    }
    Ok(groups)
}

fn effective_power(group: &ArmyGroup) -> u64 {
    group.units.saturating_mul(group.damage)
}

fn calculate_damage(attacker: &ArmyGroup, defender: &ArmyGroup) -> u64 {
    if defender
        .immunities
        .iter()
        .any(|t| t == &attacker.damage_type)
    {
        return 0;
    }
    let multiplier = if defender
        .weaknesses
        .iter()
        .any(|t| t == &attacker.damage_type)
    {
        2
    } else {
        1
    };
    attacker
        .units
        .saturating_mul(attacker.damage)
        .saturating_mul(multiplier)
}

fn simulate(mut groups: Vec<ArmyGroup>) -> Vec<ArmyGroup> {
    let mut draw = false;
    let alive = loop {
        let alive = groups
            .iter()
            .enumerate()
            .filter_map(|(id, g)| (g.units > 0).then_some(id))
            .collect::<Vec<usize>>();
        let sides = [
            alive
                .iter()
                .copied()
                .filter(|&id| groups[id].army_type == IMMUNE_SYSTEM)
                .collect::<Vec<usize>>(),
            alive
                .iter()
                .copied()
                .filter(|&id| groups[id].army_type == INFECTION)
                .collect::<Vec<usize>>(),
        ];
        if sides[IMMUNE_SYSTEM].is_empty() || sides[INFECTION].is_empty() {
            break alive;
        }

        // Targeting phase
        for &id in &alive {
            groups[id].targeting = None;
            groups[id].targeted_by = None;
        }
        let mut attackers = alive.clone();
        attackers.sort_by(|&a, &b| {
            effective_power(&groups[b])
                .cmp(&effective_power(&groups[a]))
                .then_with(|| groups[b].initiative.cmp(&groups[a].initiative))
        });
        for &attacker in &attackers {
            let enemy = 1 - groups[attacker].army_type;
            let mut candidates = sides[enemy]
                .iter()
                .copied()
                .filter(|&id| groups[id].targeted_by.is_none())
                .collect::<Vec<usize>>();
            candidates.sort_by(|&a, &b| {
                let damage_a = calculate_damage(&groups[attacker], &groups[a]);
                let damage_b = calculate_damage(&groups[attacker], &groups[b]);
                damage_b
                    .cmp(&damage_a)
                    .then_with(|| effective_power(&groups[b]).cmp(&effective_power(&groups[a])))
                    .then_with(|| groups[b].initiative.cmp(&groups[a].initiative))
            });
            if let Some(&defender) = candidates.first()
                && calculate_damage(&groups[attacker], &groups[defender]) > 0
            {
                groups[attacker].targeting = Some(defender);
                groups[defender].targeted_by = Some(attacker);
            }
        }

        // Attacking phase
        let mut attack_order = alive.clone();
        attack_order.sort_by(|&a, &b| groups[b].initiative.cmp(&groups[a].initiative));
        let mut total_kills = 0u64;
        for &attacker in &attack_order {
            if groups[attacker].units == 0 {
                continue;
            }
            let Some(defender) = groups[attacker].targeting else {
                continue;
            };
            let damage = calculate_damage(&groups[attacker], &groups[defender]);
            let killed = (damage / groups[defender].hp).min(groups[defender].units);
            total_kills = total_kills.saturating_add(killed);
            groups[defender].units -= killed;
        }
        if total_kills == 0 {
            draw = true;
            break alive;
        }
    };
    if draw {
        Vec::new()
    } else {
        alive.into_iter().map(|id| groups[id].clone()).collect()
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let groups = parse_input(input)?;
    // ---------- Part 1
    let survivors = simulate(groups.clone());
    let ans1 = survivors.iter().map(|g| g.units).sum::<u64>();
    // ---------- Part 2
    let mut boost = 0u64;
    let ans2;
    loop {
        boost = boost.checked_add(1).ok_or("boost value is too large")?;
        let mut boosted_groups = groups.clone();
        for group in &mut boosted_groups {
            if group.army_type == IMMUNE_SYSTEM {
                group.damage = group
                    .damage
                    .checked_add(boost)
                    .ok_or("boosted damage is too large")?;
            }
        }
        let survivors = simulate(boosted_groups);
        if survivors.is_empty() {
            continue;
        }
        if survivors[0].army_type == IMMUNE_SYSTEM {
            ans2 = survivors.iter().map(|g| g.units).sum::<u64>();
            break;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_group_without_header() {
        test_invalid_msg(
            &[
                "17 units each with 5390 hit points with an attack that does 4507 fire damage at initiative 2",
            ],
            solve,
            "must follow an army header",
        );
    }

    #[test]
    fn invalid_missing_header() {
        test_invalid_msg(
            &["Immune System:"],
            solve,
            "must contain `Infection:` header",
        );
    }

    #[test]
    fn invalid_group_format() {
        test_invalid_msg(
            &["Immune System:", "garbage", "Infection:"],
            solve,
            "invalid unit group line",
        );
    }

    #[test]
    fn invalid_zero_hit_points() {
        test_invalid_msg(
            &[
                "Immune System:",
                "1 units each with 0 hit points with an attack that does 1 fire damage at initiative 1",
                "Infection:",
                "1 units each with 1 hit points with an attack that does 1 fire damage at initiative 2",
            ],
            solve,
            "hit points must be positive",
        );
    }
}
