//! [aoc](https://adventofcode.com/2021/day/16)

use crate::aoc::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const VERSION_BITS: usize = 3;
const TYPE_ID_BITS: usize = 3;
const TYPE_ID_LITERAL: u32 = 4;
const DIGIT_BITS: usize = 4;
const LENGTH_TYPE_ID_BITS: usize = 1;
const SUB_LENGTH_BITS: usize = 15;
const SUB_COUNT_BITS: usize = 11;
const MIN_PACKET_LEN: usize = VERSION_BITS + TYPE_ID_BITS + DIGIT_BITS + 1;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2021,
        day: 16,
        title: "Packet Decoder",
        solution: ("953", "246225449979"),
        example_solutions: vec![
            ("6", "0"),
            ("9", "0"),
            ("14", "0"),
            ("16", "0"),
            ("12", "0"),
            ("23", "0"),
            ("31", "0"),
            ("0", "3"),
            ("0", "54"),
            ("0", "7"),
            ("0", "9"),
            ("0", "1"),
            ("0", "1"),
        ],
        solve_method: SolveMethod::AITranslated,
    }
}

struct Packet {
    version: u64,
    type_id: u32,
    value: i64,
    sub_packets: Vec<Packet>,
}

impl Packet {
    fn sum_version(&self) -> u64 {
        self.version
            + self
                .sub_packets
                .iter()
                .map(|packet| packet.sum_version())
                .sum::<u64>()
    }

    fn evaluate(&self) -> Result<i64, PuzzleError> {
        let values = self
            .sub_packets
            .iter()
            .map(|packet| packet.evaluate())
            .collect::<Result<Vec<_>, _>>()?;
        match self.type_id {
            0 => Ok(values.iter().sum()),
            1 => Ok(values.iter().product()),
            2 => Ok(values.iter().copied().min().unwrap_or(0)),
            3 => Ok(values.iter().copied().max().unwrap_or(0)),
            TYPE_ID_LITERAL => Ok(self.value),
            5 => {
                if values.len() != 2 {
                    Err("comparison packet must have 2 sub-packets")?;
                }
                Ok(i64::from(values[0] > values[1]))
            }
            6 => {
                if values.len() != 2 {
                    Err("comparison packet must have 2 sub-packets")?;
                }
                Ok(i64::from(values[0] < values[1]))
            }
            7 => {
                if values.len() != 2 {
                    Err("comparison packet must have 2 sub-packets")?;
                }
                Ok(i64::from(values[0] == values[1]))
            }
            _ => Err(format!("invalid packet type id {}", self.type_id).into()),
        }
    }
}

fn read_bits(bits: &[u8], pos: usize, count: usize) -> Result<u64, PuzzleError> {
    if pos + count > bits.len() {
        Err("incomplete packet")?;
    }
    let mut value = 0u64;
    for &bit in &bits[pos..pos + count] {
        value = (value << 1) | u64::from(bit);
    }
    Ok(value)
}

fn parse_packet(bits: &[u8], start: usize) -> Result<(Packet, usize), PuzzleError> {
    let mut pos = start;
    if pos + MIN_PACKET_LEN > bits.len() {
        Err("incomplete packet")?;
    }
    let version = read_bits(bits, pos, VERSION_BITS)?;
    pos += VERSION_BITS;
    let type_id = read_bits(bits, pos, TYPE_ID_BITS)? as u32;
    pos += TYPE_ID_BITS;
    if type_id == TYPE_ID_LITERAL {
        let mut value = 0i64;
        loop {
            if pos + DIGIT_BITS + 1 > bits.len() {
                Err("incomplete literal packet")?;
            }
            let has_more = bits[pos];
            for &bit in &bits[pos + 1..pos + 1 + DIGIT_BITS] {
                value = (value << 1) | i64::from(bit);
            }
            pos += DIGIT_BITS + 1;
            if has_more == 0 {
                break;
            }
        }
        return Ok((
            Packet {
                version,
                type_id,
                value,
                sub_packets: Vec::new(),
            },
            pos,
        ));
    }
    let length_type_id = read_bits(bits, pos, LENGTH_TYPE_ID_BITS)?;
    pos += LENGTH_TYPE_ID_BITS;
    let mut sub_packets = Vec::new();
    if length_type_id == 0 {
        let sub_length = read_bits(bits, pos, SUB_LENGTH_BITS)? as usize;
        pos += SUB_LENGTH_BITS;
        let end = pos + sub_length;
        if end > bits.len() {
            Err("invalid sub-packet length")?;
        }
        while pos + MIN_PACKET_LEN <= end {
            let (sub_packet, next_pos) = parse_packet(bits, pos)?;
            sub_packets.push(sub_packet);
            pos = next_pos;
        }
        if sub_packets.is_empty() {
            Err("operator packet has no sub-packets")?;
        }
    } else if length_type_id == 1 {
        let sub_count = read_bits(bits, pos, SUB_COUNT_BITS)?;
        pos += SUB_COUNT_BITS;
        for _ in 0..sub_count {
            let (sub_packet, next_pos) = parse_packet(bits, pos)?;
            sub_packets.push(sub_packet);
            pos = next_pos;
        }
        if sub_packets.is_empty() {
            Err("operator packet has no sub-packets")?;
        }
    }
    Ok((
        Packet {
            version,
            type_id,
            value: 0,
            sub_packets,
        },
        pos,
    ))
}

pub fn solve(input: PuzzleInput) -> PuzzleResult {
    // ---------- Parse and Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    if input[0].is_empty() {
        Err("input must not be empty")?;
    }
    let mut bits = Vec::with_capacity(input[0].len() * 4);
    for byte in input[0].bytes() {
        let nibble = match byte.to_ascii_uppercase() {
            b'0'..=b'9' => byte.to_ascii_uppercase() - b'0',
            b'A'..=b'F' => byte.to_ascii_uppercase() - b'A' + 10,
            _ => Err(format!("invalid hex digit `{}`", char::from(byte)))?,
        };
        for shift in (0..4).rev() {
            bits.push((nibble >> shift) & 1);
        }
    }
    // ---------- Part 1 + 2
    let (root, pos) = parse_packet(&bits, 0)?;
    if bits[pos..].iter().any(|&bit| bit != 0) {
        Err("trailing non-zero bits after root packet")?;
    }
    let ans1 = root.sum_version();
    let ans2 = root.evaluate()?;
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
    fn example6() {
        test_case(metadata, solve, 6);
    }

    #[test]
    fn example7() {
        test_case(metadata, solve, 7);
    }

    #[test]
    fn example8() {
        test_case(metadata, solve, 8);
    }

    #[test]
    fn example9() {
        test_case(metadata, solve, 9);
    }

    #[test]
    fn example10() {
        test_case(metadata, solve, 10);
    }

    #[test]
    fn example11() {
        test_case(metadata, solve, 11);
    }

    #[test]
    fn example12() {
        test_case(metadata, solve, 12);
    }

    #[test]
    fn example13() {
        test_case(metadata, solve, 13);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(
            &["D2FE28", "C200B40A82"],
            solve,
            "input must have a single line",
        );
    }

    #[test]
    fn invalid_empty_input() {
        test_invalid_msg(&[""], solve, "input must not be empty");
    }

    #[test]
    fn invalid_hex_digit() {
        test_invalid_msg(&["G2FE28"], solve, "invalid hex digit");
    }

    #[test]
    fn invalid_truncated_packet() {
        test_invalid_msg(&["D2"], solve, "incomplete packet");
    }
}
