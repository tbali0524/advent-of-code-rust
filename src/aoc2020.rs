//! Solutions for season 2020

pub mod aoc2020day01;
pub mod aoc2020day02;
pub mod aoc2020day03;
pub mod aoc2020day04;
pub mod aoc2020day05;
pub mod aoc2020day06;
pub mod aoc2020day07;
pub mod aoc2020day08;
pub mod aoc2020day09;
pub mod aoc2020day10;
pub mod aoc2020day11;
pub mod aoc2020day12;
pub mod aoc2020day13;
pub mod aoc2020day14;
pub mod aoc2020day15;
pub mod aoc2020day16;
pub mod aoc2020day17;
pub mod aoc2020day18;
pub mod aoc2020day19;
pub mod aoc2020day20;
pub mod aoc2020day21;
pub mod aoc2020day22;
pub mod aoc2020day23;
pub mod aoc2020day24;
pub mod aoc2020day25;

/// array of implemented solutions for the season
pub const PUZZLES: crate::aoc::Season = [
    Some((aoc2020day01::metadata, aoc2020day01::solve)),
    Some((aoc2020day02::metadata, aoc2020day02::solve)),
    Some((aoc2020day03::metadata, aoc2020day03::solve)),
    Some((aoc2020day04::metadata, aoc2020day04::solve)),
    Some((aoc2020day05::metadata, aoc2020day05::solve)),
    Some((aoc2020day06::metadata, aoc2020day06::solve)),
    Some((aoc2020day07::metadata, aoc2020day07::solve)),
    Some((aoc2020day08::metadata, aoc2020day08::solve)),
    Some((aoc2020day09::metadata, aoc2020day09::solve)),
    Some((aoc2020day10::metadata, aoc2020day10::solve)),
    Some((aoc2020day11::metadata, aoc2020day11::solve)),
    Some((aoc2020day12::metadata, aoc2020day12::solve)),
    Some((aoc2020day13::metadata, aoc2020day13::solve)),
    Some((aoc2020day14::metadata, aoc2020day14::solve)),
    Some((aoc2020day15::metadata, aoc2020day15::solve)),
    Some((aoc2020day16::metadata, aoc2020day16::solve)),
    Some((aoc2020day17::metadata, aoc2020day17::solve)),
    Some((aoc2020day18::metadata, aoc2020day18::solve)),
    Some((aoc2020day19::metadata, aoc2020day19::solve)),
    Some((aoc2020day20::metadata, aoc2020day20::solve)),
    Some((aoc2020day21::metadata, aoc2020day21::solve)),
    Some((aoc2020day22::metadata, aoc2020day22::solve)),
    Some((aoc2020day23::metadata, aoc2020day23::solve)),
    Some((aoc2020day24::metadata, aoc2020day24::solve)),
    Some((aoc2020day25::metadata, aoc2020day25::solve)),
];
