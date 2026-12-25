---
name: solve-puzzle
description: Solve an Advent of Code puzzle. Use this skill when the user asks to solve a puzzle.
---

# Instructions

- This repo is for solutions is __Rust__. Refuse if the user asks for a different coding language.
- You need Rust installed on your system. You can check it with `rustc --version`. If it is not installed, do not install it, just terminate with an error message.
- For the correct local filenames and locations refer to the "Repo structure" section in the agent instructions.
- First check if the puzzle __statement__ and __input__ is available in the repo. If not, download them using the`download-puzzle` skill.
- If Part 1 is already solved, and yoe are working on Part 2, check if the statement also contains Part 2 description. If not, download and append it to the statement using the `download-puzzle` skill.
- Read the statement carefully and plan the solution.
- Check if the source code file for the puzzle solution already exists. If not, create it based on the empty template in `src/aoc{YYYY}da{yDD}.rs`.
- Implement the solution in Rust by writing the body of the function `pub fn solve()` in the puzzle solution file. Do not change the function signature.
- You can work on Part 1 and Part 2 of the puzzle in separete runs. The Part 2 description is available only after Part 1 is solved and submitted. When solving Part 2 update the same `solve()` funtion you used ifor Part 1.
- The function must return answers to both parts of the puzzle as a tuple. If you are still working on Part 1 only, then return "0" for Part 2.
- You can create additional functions but only in the same source file. Do not create new additional source files.
- Do not modify the CLI runner, do not modify source files in `src/aoc/` unless it is explicitely asked.
- Most puzzles (especially in part 2 and in later days within a year) require an efficient algorithm. Even if the puzzle example is simple the real input is usually larger. Optimize your solutionso that it should be able to run within a few seconds at most.
- Do not hardcode the inputs. The solutions shall be generic and work for any valid example inputs and the input.
- Add some basic input validation but do not focus too much on it. The puzzle input is expected to be valid according to the statement.
- The solution templates already contains test functions to run the solution for an example input and the input. Add more unit tests in the same file as neede to run additional examples (if there are any) and to test input validation.
- After solving the puzzle also update its `pub fn metadata()` function with the puzzle title, year, day and the example solution(s). After the puzzle is solved, the solution for the normal input shall be also stored here for later runs. The `solve_method` field shall be `SolveMethod::AISolved`.
- Answer the puzzles by running the CLI runner.
- Do not submit the solution to the AoC webiste, the user will do this manually.

## Report

- After solving the puzzle create or update a report markdown file in the `reports/{YYYY}/` subfolder. Create the folder if it does not exist. Filename convention is `aoc{YYYY}day{DD}.report.md`. It shall contain a summary of the solution approach, used algorithms and any important implementation decisions you made for Part 1 and 2.
