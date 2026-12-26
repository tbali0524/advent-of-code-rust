# Advent of Code solutions in Rust by TBali

![rust v1.101](https://shields.io/badge/rust-1.101-blue?logo=rust)
![build](https://img.shields.io/github/actions/workflow/status/tbali0524/advent-of-code-rust/qa.yml)
![AoC stars](https://img.shields.io/badge/total%20AoC%20⭐-548-green)
![license](https://img.shields.io/github/license/tbali0524/advent-of-code-rust)

* [AoC website](https://adventofcode.com/)
* My AoC username: `tbali0524`
* [Puzzle list](puzzles.md) with topics and my completion status (in Rust)
* [Results and running times](results.md)
* [This repo on GitHub](https://github.com/tbali0524/advent-of-code-rust)
* [My AoC solutions in PHP](https://github.com/tbali0524/advent-of-code-solutions) (complete 10 + partial 2 seasons, 538⭐, no AI usage)

This repo contains AoC solutions in Rust (complete for all 12 seasons), and a simple CLI runner.

* In the first 9 seasons:
    * First I solved all puzzles manually in PHP.
    * Later I rewrote manually some of these solutions (~3.5 seasons) in Rust.
    * In late 20226 I used AI to translate the remaining PHP solutions (~5.5 seasons) to Rust.
* In seasons 2024 and 2025:
    * First I solved the puzzles manually in Rust.
    * Later I rewrote them manually in PHP.
* In season 2026:
    * First I solved some puzzles (16 stars) manually in PHP.
    * Later I used AI to translate some of them to Rust.
    * Later I used AI to solve all remaining un-translated puzzles in Rust.
* Solution reports are AI-generated based on the solution code (either manual, AI-solved or AI-translated).
* Model used for AI-translations and AI-solutions: `DeepSeek v4.1 Flash 1214 (high)`. Total spending: below 1 USD.

## Common usage

```sh
# -- setup
# install Rust: https://www.rust-lang.org/tools/install
rustup update stable
cargo update
# -- info
cargo version
cargo tree
# -- lint
cargo audit # needs cargo plugin: cargo-audit
cargo check
cargo fmt
cargo clippy
# -- doc
cargo doc --no-deps --document-private-items --open
# -- test
cargo nextest run # needs cargo plugin: <https://nexte.st/>
cargo test
cargo test 2026
cargo test 2026day01
cargo test cli
# in Powershell:
$Env:RUST_BACKTRACE=1; cargo test
cargo run
cargo run -- 2026
cargo run -- 2026 1
# -- run
cargo build --release
target/release/aoc
target/release/aoc 2026
target/release/aoc 2026 1
cargo run --release
# -- shortcut run after build (Windows)
./aoc.bat
./aoc.bat 2026
./aoc.bat 2026 1
./aoc.bat --help
# -- profiling (Windows), using [samply](https://github.com/mstange/samply/)
cargo build --profile profiling
samply record ./target/profiling/aoc.exe
# -- cleanup
cargo clean
```

See also the [justfile](./justfile) for possible usage.

## Adding a new solution manually

* for puzzle year `YYYY`, day `DD`:
* add puzzle input in `input/YYYY/AocYYYYDayDD.txt` and example inputs in `...exX.txt`
* add and edit source in `src/aocYYYY/aocYYYYdayDD.rs`, using the template in `src/aocYYYYdayDD.rs`
    * update `pub fn metadata()`, write `solve()`, add unit tests as needed
* edit `src/aocYYYY.rs`:
    * uncomment the `pub mod aocYYYYdayDD;` line
    * update the `PUZZLES` list: replace `None` with `Some(...)`
* for a completely new season:
    * edit `src/lib.rs`: add a `pub mod aocYYYY;` line
    * edit `src/aoc.rs`: increase `MAX_SEASONS` and add a `Some(...)` item to `PUZZLES`
    * add and update `src/aocYYYY.rs` using the template in `src/aocYYYY.rs`

## Agentic coding

The repo contains generic [instructions](./AGENTS.md) and some specific skills for AI agents:

* [download-puzzle](.agents/skills/download-puzzle/SKILL.md)
* [solve-puzzle](.agents/skills/solve-puzzle/SKILL.md)
* [translate-solution](.agents/skills/translate-solution/SKILL.md)

There is a build script to generate symlinks for other locations such as `.claude/`
