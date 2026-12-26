//! Solutions for season 2021

pub mod aoc2021day01;
pub mod aoc2021day02;
pub mod aoc2021day03;
pub mod aoc2021day04;
pub mod aoc2021day05;
pub mod aoc2021day06;
pub mod aoc2021day07;
pub mod aoc2021day08;
pub mod aoc2021day09;
pub mod aoc2021day10;
pub mod aoc2021day11;
pub mod aoc2021day12;
pub mod aoc2021day13;
pub mod aoc2021day14;
pub mod aoc2021day15;
pub mod aoc2021day16;
pub mod aoc2021day17;
pub mod aoc2021day18;
pub mod aoc2021day19;
pub mod aoc2021day20;
pub mod aoc2021day21;
pub mod aoc2021day22;
pub mod aoc2021day23;
pub mod aoc2021day24;
pub mod aoc2021day25;

/// array of implemented solutions for the season
pub const PUZZLES: crate::aoc::Season = [
    Some((aoc2021day01::metadata, aoc2021day01::solve)),
    Some((aoc2021day02::metadata, aoc2021day02::solve)),
    Some((aoc2021day03::metadata, aoc2021day03::solve)),
    Some((aoc2021day04::metadata, aoc2021day04::solve)),
    Some((aoc2021day05::metadata, aoc2021day05::solve)),
    Some((aoc2021day06::metadata, aoc2021day06::solve)),
    Some((aoc2021day07::metadata, aoc2021day07::solve)),
    Some((aoc2021day08::metadata, aoc2021day08::solve)),
    Some((aoc2021day09::metadata, aoc2021day09::solve)),
    Some((aoc2021day10::metadata, aoc2021day10::solve)),
    Some((aoc2021day11::metadata, aoc2021day11::solve)),
    Some((aoc2021day12::metadata, aoc2021day12::solve)),
    Some((aoc2021day13::metadata, aoc2021day13::solve)),
    Some((aoc2021day14::metadata, aoc2021day14::solve)),
    Some((aoc2021day15::metadata, aoc2021day15::solve)),
    Some((aoc2021day16::metadata, aoc2021day16::solve)),
    Some((aoc2021day17::metadata, aoc2021day17::solve)),
    Some((aoc2021day18::metadata, aoc2021day18::solve)),
    Some((aoc2021day19::metadata, aoc2021day19::solve)),
    Some((aoc2021day20::metadata, aoc2021day20::solve)),
    Some((aoc2021day21::metadata, aoc2021day21::solve)),
    Some((aoc2021day22::metadata, aoc2021day22::solve)),
    Some((aoc2021day23::metadata, aoc2021day23::solve)),
    Some((aoc2021day24::metadata, aoc2021day24::solve)),
    Some((aoc2021day25::metadata, aoc2021day25::solve)),
];
