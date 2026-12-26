//! [aoc](https://adventofcode.com/2019/day/17)

use crate::aoc::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2019,
        day: 17,
        title: "Set and Forget",
        solution: ("5724", "732985"),
        example_solutions: vec![],
        solve_method: SolveMethod::AITranslated,
    }
}

fn parse_memory(input: PuzzleInput) -> Result<Vec<i64>, String> {
    if input.len() != 1 {
        return Err("input must have a single line".into());
    }
    let line = input[0].trim();
    if line.is_empty() {
        return Err("program must not be empty".into());
    }
    let mut memory = Vec::new();
    for token in line.split(',') {
        let trimmed = token.trim();
        let value = trimmed
            .parse::<i64>()
            .map_err(|_| format!("invalid integer in program: `{trimmed}`"))?;
        memory.push(value);
    }
    Ok(memory)
}

struct Intcode {
    memory: Vec<i64>,
    ic: usize,
    rel_base: i64,
    inputs: Vec<i64>,
    idx_input: usize,
    outputs: Vec<i64>,
}

impl Intcode {
    fn new(memory: Vec<i64>) -> Self {
        Self {
            memory,
            ic: 0,
            rel_base: 0,
            inputs: Vec::new(),
            idx_input: 0,
            outputs: Vec::new(),
        }
    }

    fn read(&self, address: i64) -> i64 {
        if address < 0 {
            return 0;
        }
        self.memory.get(address as usize).copied().unwrap_or(0)
    }

    fn write(&mut self, address: i64, value: i64) {
        if address < 0 {
            return;
        }
        let idx = address as usize;
        if idx >= self.memory.len() {
            self.memory.resize(idx + 1, 0);
        }
        self.memory[idx] = value;
    }

    fn push_string_input(&mut self, line: &str) {
        for byte in line.bytes() {
            self.inputs.push(byte as i64);
        }
        self.inputs.push(10);
    }

    fn run(&mut self) -> Result<(), String> {
        loop {
            let instruction = self.read(self.ic as i64);
            let opcode = instruction % 100;
            if opcode == 99 {
                return Ok(());
            }
            let len = match opcode {
                1 | 2 | 7 | 8 => 4usize,
                3 | 4 | 9 => 2,
                5 | 6 => 3,
                _ => return Err(format!("invalid opcode: {opcode}")),
            };
            if self.ic + len > self.memory.len() {
                return Err("program counter out of bounds".into());
            }
            let mut addresses = [0i64; 4];
            let mut params = [0i64; 4];
            for i in 1..len {
                let mode = (instruction / 10i64.pow((i + 1) as u32)) % 10;
                let address = match mode {
                    0 => self.read((self.ic + i) as i64),
                    1 => (self.ic + i) as i64,
                    2 => self.read((self.ic + i) as i64) + self.rel_base,
                    _ => return Err("invalid parameter mode".into()),
                };
                addresses[i] = address;
                params[i] = self.read(address);
            }
            if opcode == 3 && self.idx_input >= self.inputs.len() {
                return Ok(());
            }
            let old_ic = self.ic;
            match opcode {
                1 => self.write(addresses[3], params[1].wrapping_add(params[2])),
                2 => self.write(addresses[3], params[1].wrapping_mul(params[2])),
                3 => {
                    let value = self.inputs[self.idx_input];
                    self.idx_input += 1;
                    self.write(addresses[1], value);
                }
                4 => self.outputs.push(params[1]),
                5 => {
                    if params[1] != 0 {
                        self.ic = params[2] as usize;
                    }
                }
                6 => {
                    if params[1] == 0 {
                        self.ic = params[2] as usize;
                    }
                }
                7 => self.write(addresses[3], if params[1] < params[2] { 1 } else { 0 }),
                8 => self.write(addresses[3], if params[1] == params[2] { 1 } else { 0 }),
                9 => self.rel_base += params[1],
                _ => return Err("invalid opcode".into()),
            }
            if self.ic == old_ic {
                self.ic += len;
            }
        }
    }
}

fn last_output_or_debug(outputs: &[i64]) -> Result<i64, String> {
    let ans = *outputs
        .last()
        .ok_or_else(|| "program produced no output".to_string())?;
    if (0..=255).contains(&ans) {
        Ok(0)
    } else {
        Ok(ans)
    }
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    let mut memory = parse_memory(input)?;
    // ---------- Get camera view
    let mut ascii = Intcode::new(memory.clone());
    ascii.run()?;
    let mut grid: Vec<Vec<u8>> = Vec::new();
    let mut x = 0usize;
    let mut y = 0usize;
    let mut robot_x = 0usize;
    let mut robot_y = 0usize;
    let mut robot_dir = 0usize;
    const DIRS: &[u8] = b"^>v<";
    for &c in &ascii.outputs {
        if c == 10 {
            x = 0;
            y += 1;
            continue;
        }
        if x == 0 && grid.len() <= y {
            grid.resize(y + 1, Vec::new());
        }
        let ch = c.rem_euclid(256) as u8;
        if let Some(pos) = DIRS.iter().position(|&d| d == ch) {
            robot_x = x;
            robot_y = y;
            robot_dir = pos;
            grid[y].push(b'#');
        } else {
            grid[y].push(ch);
        }
        x += 1;
    }
    if grid.is_empty() || grid[0].is_empty() {
        return Err("camera output did not contain a map".into());
    }
    let max_x = grid[0].len();
    let max_y = grid.len();
    if grid.iter().any(|row| row.len() != max_x) {
        return Err("camera output map rows must have equal length".into());
    }
    // ---------- Part 1
    let mut ans1 = 0i64;
    for y in 0..max_y {
        for x in 0..max_x {
            if x > 0
                && x < max_x - 1
                && y > 0
                && y < max_y - 1
                && grid[y][x] == b'#'
                && grid[y][x - 1] == b'#'
                && grid[y][x + 1] == b'#'
                && grid[y - 1][x] == b'#'
                && grid[y + 1][x] == b'#'
            {
                ans1 += (x * y) as i64;
            }
        }
    }
    // ---------- Part 2
    const DELTA_XY: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    let commands_order: [(i32, char); 3] = [(0, 'F'), (-1, 'L'), (1, 'R')];
    let mut commands: Vec<char> = Vec::new();
    let mut x = robot_x as i32;
    let mut y = robot_y as i32;
    let mut dir = robot_dir as i32;
    loop {
        let mut is_ok = false;
        for &(ddir, command) in &commands_order {
            let dir1 = ((dir + ddir + 4) % 4) as usize;
            let (dx, dy) = DELTA_XY[dir1];
            let x1 = x + dx;
            let y1 = y + dy;
            if x1 < 0
                || x1 >= max_x as i32
                || y1 < 0
                || y1 >= max_y as i32
                || grid[y1 as usize][x1 as usize] != b'#'
            {
                continue;
            }
            is_ok = true;
            if ddir != 0 {
                commands.push(command);
                dir = dir1 as i32;
                break;
            }
            commands.push('F');
            x = x1;
            y = y1;
            break;
        }
        if !is_ok {
            break;
        }
    }
    let command_str = commands
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let mut command_str1 = command_str;
    for i in (2..=14usize).rev().step_by(2) {
        let pattern = format!("{}F", "F,".repeat(i - 1));
        command_str1 = command_str1.replace(&pattern, &i.to_string());
    }
    let selected_functions = ["L,12,L,12,R,4", "R,10,R,6,R,4,R,4", "R,6,L,12,L,12"];
    let mut command_str2 = command_str1;
    for (i, function) in selected_functions.iter().enumerate() {
        command_str2 = command_str2.replace(function, &((b'A' + i as u8) as char).to_string());
    }
    memory[0] = 2;
    let mut vacuum = Intcode::new(memory);
    vacuum.push_string_input(&command_str2);
    for function in selected_functions {
        vacuum.push_string_input(function);
    }
    vacuum.push_string_input("n");
    vacuum.run()?;
    let ans2 = last_output_or_debug(&vacuum.outputs)?;
    Ok((ans1.to_string(), ans2.to_string()))
}

// ------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::aoc::runner::tests::*;

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
    }

    #[test]
    fn invalid_empty_line() {
        test_invalid_msg(&[""], solve, "program must not be empty");
    }

    #[test]
    fn invalid_non_integer() {
        test_invalid_msg(&["1,2,x"], solve, "invalid integer in program");
    }
}
