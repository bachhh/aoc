#[allow(unused)]
use std::{fmt::Display, fs};

fn part1(input: &str) -> impl Display {
    let ins_list: Vec<Instruction> = parse_instructions(input);
    let result = find_coordinate("SHOVEL", &ins_list);
    format!("{:?}", result)
}

fn part2(input: &str) -> impl Display {
    let ins_list: Vec<Instruction> = parse_instructions(input);
    let result = find_coordinate("X", &ins_list);
    format!("{:?}", result)
}

fn find_coordinate(target: &str, ins_list: &[Instruction]) -> Option<(i32, i32)> {
    for instruction in ins_list {
        match instruction {
            Instruction::At(id, x, y) => {
                if *id != target {
                    continue;
                }
                return Some((*x, *y));
            }
            Instruction::IsFrom(id, dx, dy, other) => {
                return find_is_from(target, ins_list, (id, *dx, *dy, other));
            }
            Instruction::Between(id, a, b) => {
                if *id != target {
                    continue;
                }

                if let Some((xa, ya)) = find_coordinate(a, ins_list)
                    && let Some((xb, yb)) = find_coordinate(b, ins_list)
                {
                    return Some(((xa + xb) / 2, (ya + yb) / 2));
                }
            }
        }
    }
    None
}

// find is_from but we need to consider both A is from B and B is from A
fn find_is_from(
    target: &str,
    ins_list: &[Instruction],
    ins: (&str, i32, i32, &str),
) -> Option<(i32, i32)> {
    let (dx, dy) = (ins.1, ins.2);
    if ins.0 == target {
        if let Some((x, y)) = find_coordinate(ins.0, ins_list) {
            return Some((x + dx, y + dy));
        }
    } else if ins.3 == target
        && let Some((x, y)) = find_coordinate(ins.3, ins_list)
    {
        return Some((x - dx, y - dy));
    }
    None
}

// find find_between but we need to consider both A is from B and B is from A
fn find_between(
    target: &str,
    ins_list: &[Instruction],
    ins: (&str, &str, &str),
) -> Option<(i32, i32)> {
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    At(String, i32, i32),
    IsFrom(String, i32, i32, String),
    Between(String, String, String),
}

pub fn parse_instructions(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(Instruction::parse)
        .collect()
}

impl Instruction {
    pub fn parse(line: &str) -> Instruction {
        let (name, rest) = line.trim().split_once(" is ").unwrap();
        let name = name.trim().to_string();
        let rest = rest.trim();

        if let Some(c) = rest.strip_prefix("at ") {
            let (x, y) = coords(c);
            Instruction::At(name, x, y)
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").unwrap();
            Instruction::Between(name, a.trim().to_string(), b.trim().to_string())
        } else {
            let (c, from) = rest.rsplit_once(" from ").unwrap();
            let (dx, dy) = coords(c);
            Instruction::IsFrom(name, dx, dy, from.trim().to_string())
        }
    }
}

fn coords(s: &str) -> (i32, i32) {
    let (x, y) = s.split_once(',').unwrap();
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

// Input files for each part, first one that exists and isn't empty wins:
// part 2 falls back to part 1's files when it has no example or input of its own.
const PART1_EXAMPLE: &[&str] = &["example.txt"];
const PART1_INPUT: &[&str] = &["input1.txt"];
const PART2_EXAMPLE: &[&str] = &["example2.txt", "example.txt"];
const PART2_INPUT: &[&str] = &["input2.txt", "input1.txt"];

/// Contents of the first of `files` (in this day's folder) that exists and isn't blank.
fn read_input(files: &[&str]) -> Option<String> {
    files.iter().find_map(|name| {
        let path = format!("{}/{name}", env!("CARGO_MANIFEST_DIR"));
        fs::read_to_string(path)
            .ok()
            .filter(|s| !s.trim().is_empty())
    })
}

fn show(label: &str, files: &[&str], solve: impl Fn(&str) -> String) {
    match read_input(files) {
        Some(input) => println!("{label}: {}", solve(&input)),
        None => println!("{label}: skipped ({} missing or empty)", files.join(", ")),
    }
}

fn main() {
    show("part1 example", PART1_EXAMPLE, |s| part1(s).to_string());
    show("part1 output", PART1_INPUT, |s| part1(s).to_string());
    show("part2 example", PART2_EXAMPLE, |s| part2(s).to_string());
    show("part2 output", PART2_INPUT, |s| part2(s).to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected answers for the example in the puzzle text (fill in from the puzzle).
    const EXAMPLE1: &str = "0";
    const EXAMPLE2: &str = "0";

    #[test]
    fn example1() {
        let input = read_input(PART1_EXAMPLE).expect("example.txt missing or empty");
        assert_eq!(part1(&input).to_string(), EXAMPLE1);
    }

    // If part 2 has its own example, save it as example2.txt; otherwise example.txt is used.
    #[test]
    fn example2() {
        let input =
            read_input(PART2_EXAMPLE).expect("example2.txt and example.txt missing or empty");
        assert_eq!(part2(&input).to_string(), EXAMPLE2);
    }

    use super::*;
    use Instruction::*;

    // ---- happy paths ----

    #[test]
    fn parses_at() {
        assert_eq!(
            Instruction::parse("A is at 10606,13707"),
            At("A".into(), 10606, 13707)
        );
    }

    #[test]
    fn parses_at_negative() {
        assert_eq!(Instruction::parse("A is at -5,-7"), At("A".into(), -5, -7));
    }

    #[test]
    fn parses_is_from_plus_minus() {
        assert_eq!(
            Instruction::parse("B is +17,-161 from A"),
            IsFrom("B".into(), 17, -161, "A".into())
        );
    }

    #[test]
    fn parses_is_from_minus_plus() {
        assert_eq!(
            Instruction::parse("C is -91,+60 from D"),
            IsFrom("C".into(), -91, 60, "D".into())
        );
    }

    #[test]
    fn parses_is_from_signed_zeros() {
        assert_eq!(
            Instruction::parse("G is +0,-0 from H"),
            IsFrom("G".into(), 0, 0, "H".into())
        );
    }

    #[test]
    fn parses_between() {
        assert_eq!(
            Instruction::parse("SHOVEL is between F and C"),
            Between("SHOVEL".into(), "F".into(), "C".into())
        );
    }

    #[test]
    fn tolerates_extra_whitespace() {
        assert_eq!(
            Instruction::parse("   A is at 1 , 2   "),
            At("A".into(), 1, 2)
        );
        assert_eq!(
            Instruction::parse("Y is  -2, +8  from  X"),
            IsFrom("Y".into(), -2, 8, "X".into())
        );
    }

    #[test]
    fn supports_multi_word_names() {
        assert_eq!(
            Instruction::parse("OLD TREE is between BIG ROCK and RIVER BEND"),
            Between("OLD TREE".into(), "BIG ROCK".into(), "RIVER BEND".into())
        );
    }

    #[test]
    fn parses_full_puzzle_input() {
        let input = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
        assert_eq!(
            parse_instructions(input),
            vec![
                At("A".into(), 10606, 13707),
                IsFrom("B".into(), 17, -161, "A".into()),
                IsFrom("C".into(), -91, 60, "D".into()),
                At("E".into(), 10379, 13888),
                IsFrom("G".into(), 0, 0, "H".into()),
                Between("SHOVEL".into(), "F".into(), "C".into()),
                At("F".into(), 9960, 13817),
                Between("D".into(), "E".into(), "B".into()),
            ]
        );
    }

    #[test]
    fn skips_blank_lines() {
        assert_eq!(
            parse("\nA is at 1,2\n\n   \nB is +1,+1 from A\n"),
            vec![At("A".into(), 1, 2), IsFrom("B".into(), 1, 1, "A".into())]
        );
    }

    // ---- bad input panics ----

    #[test]
    #[should_panic]
    fn panics_on_missing_is() {
        Instruction::parse("A at 1,2");
    }

    #[test]
    #[should_panic]
    fn panics_on_unknown_form() {
        Instruction::parse("A is near B");
    }

    #[test]
    #[should_panic]
    fn panics_on_between_without_and() {
        Instruction::parse("Z is between X or Y");
    }

    #[test]
    #[should_panic]
    fn panics_on_wrong_separator() {
        Instruction::parse("A is at 1;2");
    }

    #[test]
    #[should_panic]
    fn panics_on_non_numeric() {
        Instruction::parse("A is at x,2");
    }

    #[test]
    #[should_panic]
    fn panics_on_three_coords() {
        Instruction::parse("A is at 1,2,3");
    }

    #[test]
    #[should_panic]
    fn panics_on_overflow() {
        Instruction::parse("A is at 99999999999,0");
    }
}
