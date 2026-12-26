//! Solutions for season 2022

pub mod aoc2022day01;
pub mod aoc2022day02;
pub mod aoc2022day03;
pub mod aoc2022day04;
pub mod aoc2022day05;
pub mod aoc2022day06;
pub mod aoc2022day07;
pub mod aoc2022day08;
pub mod aoc2022day09;
pub mod aoc2022day10;
pub mod aoc2022day11;
pub mod aoc2022day12;
pub mod aoc2022day13;
pub mod aoc2022day14;
pub mod aoc2022day15;
pub mod aoc2022day16;
pub mod aoc2022day17;
pub mod aoc2022day18;
pub mod aoc2022day19;
pub mod aoc2022day20;
pub mod aoc2022day21;
pub mod aoc2022day22;
pub mod aoc2022day23;
pub mod aoc2022day24;
pub mod aoc2022day25;

/// array of implemented solutions for the season
pub const PUZZLES: crate::aoc::Season = [
    Some((aoc2022day01::metadata, aoc2022day01::solve)),
    Some((aoc2022day02::metadata, aoc2022day02::solve)),
    Some((aoc2022day03::metadata, aoc2022day03::solve)),
    Some((aoc2022day04::metadata, aoc2022day04::solve)),
    Some((aoc2022day05::metadata, aoc2022day05::solve)),
    Some((aoc2022day06::metadata, aoc2022day06::solve)),
    Some((aoc2022day07::metadata, aoc2022day07::solve)),
    Some((aoc2022day08::metadata, aoc2022day08::solve)),
    Some((aoc2022day09::metadata, aoc2022day09::solve)),
    Some((aoc2022day10::metadata, aoc2022day10::solve)),
    Some((aoc2022day11::metadata, aoc2022day11::solve)),
    Some((aoc2022day12::metadata, aoc2022day12::solve)),
    Some((aoc2022day13::metadata, aoc2022day13::solve)),
    Some((aoc2022day14::metadata, aoc2022day14::solve)),
    Some((aoc2022day15::metadata, aoc2022day15::solve)),
    Some((aoc2022day16::metadata, aoc2022day16::solve)),
    Some((aoc2022day17::metadata, aoc2022day17::solve)),
    Some((aoc2022day18::metadata, aoc2022day18::solve)),
    Some((aoc2022day19::metadata, aoc2022day19::solve)),
    Some((aoc2022day20::metadata, aoc2022day20::solve)),
    Some((aoc2022day21::metadata, aoc2022day21::solve)),
    Some((aoc2022day22::metadata, aoc2022day22::solve)),
    Some((aoc2022day23::metadata, aoc2022day23::solve)),
    Some((aoc2022day24::metadata, aoc2022day24::solve)),
    Some((aoc2022day25::metadata, aoc2022day25::solve)),
];
