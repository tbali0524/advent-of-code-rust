# Instructions for coding [agents](https://agents.md/)

## Overview

This repo is used to solve __Advent of Code__ ("__AoC__") solo I/O coding puzzles, either manually or with an AI agent.

## Repo structure

- Each puzzle has a __Year__ and a __Day__. In the description below, replace `{YYYY}` with the Year and `{DD}` with the Day (also remove the curly brackets). Year is between 2015 and 2026. Day is between 1 and 25 for years before 2025, and only between 1 and 12 from year 2025. The day must be padded to two digits with a leading `0`.
- Each puzzle has two related __Parts__ (except the last puzzle in the year which has only 1 part). The second part is accessible only after the correct solution for the first part has been ever submitted to the AoC website by the user.
- Each puzzle __statement__ is a text file in the `statements/{YYYY}/` subfolder. Filename convention is `aoc{YYYY}day{DD}.statement.txt`.
- Each puzzle __input__ is a text file in the `input/{YYYY}/` subfolder. Filename convention is `Aoc{YYYY}Day{DD}.txt`.
- Most puzzle statements also contain 1 or more (typically shorter) example inputs and the expected result for these inputs. These example inputs are also in the `input/{YYYY}/` subfolder, with filenames `Aoc{YYYY}Day{DD}ex{N}.txt`, where {N} is 1, 2, etc.
- Each puzzle __solution__ is in a Rust source file in the `src/aoc{YYYY}/` subfolder. Filename convention is `aoc{YYYY}day{DD}.rs`.
    - Empty template for starting a new puzzle solutions is in `src/aocYYYYdayDD.rs`.
    - Each puzzle solution implements the function `pub fn solve()`.
    - Each puzzle solution contains a `pub fn metadata()` function with the puzzle title, year, day and the example solution(s).
    - No puzzle has "0" as the valid solution, so "0" is used as a placeholder for unknown, unsolved values. (These are not reported as FAIL by the CLI runner.) Some example inputs are meant for only one part of the puzzle, for these example_solutions also contain placeholder.
    - The solution functions are referenced in the `PUZZLES` array in `src/aoc.rs` and in the `src/aoc{YYYY}.rs` files, the CLI runner uses this array.

## Skills

- Use the repo-skills `download-puzzle`, `solve-puzzle` and `translate-solution` as needed.

## Running and testing puzzles

The repo has a simple CLI runner in the `main()`.

- Use `cargo run --release -- {YYYY} {DD}` to run a specific puzzle.
- Use `cargo run --release -- {YYYY}` to run all puzzles for a given Year.
- Use `cargo run --release` to run all puzzles for all years.
- Use `cargo test {YYYY}day{DD}` to run unit tests for a given puzzle.

## Coding style

- Use only stable Rust features. Never use unsafe code.
- Preferably use only the standard library. If needed, use the dependencies already added to `Cargo.toml`. Add new dependencies only as a last resort.
- Use common Rust coding style and best practices.
- Use `cargo check --workspace --all-targets --message-format=short --color=never` after editing Rust files to check if the source code builds.
- Use `cargo clippy --workspace --all-targets --message-format=short --fix --allow-dirty -- -D warnings` before finishing the task to detect and fix any clippy issues.
- Use `cargo fmt --all` before finishing the task to format the code you generated.
- When making markdown files, use indent_size = 4.
