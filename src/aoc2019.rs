//! Solutions for season 2019

pub mod aoc2019day01;
pub mod aoc2019day02;
pub mod aoc2019day03;
pub mod aoc2019day04;
pub mod aoc2019day05;
pub mod aoc2019day06;
pub mod aoc2019day07;
pub mod aoc2019day08;
pub mod aoc2019day09;
pub mod aoc2019day10;
pub mod aoc2019day11;
pub mod aoc2019day12;
pub mod aoc2019day13;
pub mod aoc2019day14;
pub mod aoc2019day15;
pub mod aoc2019day16;
pub mod aoc2019day17;
pub mod aoc2019day18;
pub mod aoc2019day19;
pub mod aoc2019day20;
pub mod aoc2019day21;
pub mod aoc2019day22;
pub mod aoc2019day23;
pub mod aoc2019day24;
pub mod aoc2019day25;

/// array of implemented solutions for the season
pub const PUZZLES: crate::aoc::Season = [
    Some((aoc2019day01::metadata, aoc2019day01::solve)),
    Some((aoc2019day02::metadata, aoc2019day02::solve)),
    Some((aoc2019day03::metadata, aoc2019day03::solve)),
    Some((aoc2019day04::metadata, aoc2019day04::solve)),
    Some((aoc2019day05::metadata, aoc2019day05::solve)),
    Some((aoc2019day06::metadata, aoc2019day06::solve)),
    Some((aoc2019day07::metadata, aoc2019day07::solve)),
    Some((aoc2019day08::metadata, aoc2019day08::solve)),
    Some((aoc2019day09::metadata, aoc2019day09::solve)),
    Some((aoc2019day10::metadata, aoc2019day10::solve)),
    Some((aoc2019day11::metadata, aoc2019day11::solve)),
    Some((aoc2019day12::metadata, aoc2019day12::solve)),
    Some((aoc2019day13::metadata, aoc2019day13::solve)),
    Some((aoc2019day14::metadata, aoc2019day14::solve)),
    Some((aoc2019day15::metadata, aoc2019day15::solve)),
    Some((aoc2019day16::metadata, aoc2019day16::solve)),
    Some((aoc2019day17::metadata, aoc2019day17::solve)),
    Some((aoc2019day18::metadata, aoc2019day18::solve)),
    Some((aoc2019day19::metadata, aoc2019day19::solve)),
    Some((aoc2019day20::metadata, aoc2019day20::solve)),
    Some((aoc2019day21::metadata, aoc2019day21::solve)),
    Some((aoc2019day22::metadata, aoc2019day22::solve)),
    Some((aoc2019day23::metadata, aoc2019day23::solve)),
    Some((aoc2019day24::metadata, aoc2019day24::solve)),
    Some((aoc2019day25::metadata, aoc2019day25::solve)),
];
