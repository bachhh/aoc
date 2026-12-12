use std::collections::HashMap;
#[allow(unused)]
use std::{fmt::Display, fs};

use self::Instruction::At;

fn part2(target: String, input: &str) -> impl Display {
    let mut cache: HashMap<String, (i32, i32)> = HashMap::new();
    let mut loc_ins: Vec<Instruction> = parse_instructions(input);
    loc_ins.extend(aliases);
    while !cache.contains_key(&target) {
        let mut new_count = 0;
        loc_ins.retain(|instruction| {
            if let Some((node, x, y)) = get_pos(instruction, &cache) {
                new_count += 1;
                cache.insert(node, (x, y));
                return false;
            }
            true
        });
        if new_count == 0 {
            // Single lines are stuck; try combining a `between` with a `from`.
            match get_pos_pair(&loc_ins, &cache) {
                Some((node, x, y)) => {
                    cache.insert(node, (x, y));
                }
                None => break,
            }
        }
    }

    println!("{:?}", loc_ins);
    format!("{:?}", cache.get(&target))
}

fn get_pos(
    instruction: &Instruction,
    cache: &HashMap<String, (i32, i32)>,
) -> Option<(String, i32, i32)> {
    match instruction {
        At(id, x, y) => {
            return Some((id.to_string(), *x, *y));
        }

        Instruction::IsFrom(a, dx, dy, b) => {
            if let Some((ax, ay)) = cache.get(a)
                && cache.get(b).is_none()
            {
                let bx = ax - dx;
                let by = ay - dy;
                return Some((b.to_string(), bx, by));
            } else if let Some((bx, by)) = cache.get(b)
                && cache.get(a).is_none()
            {
                let ax = bx + dx;
                let ay = by + dy;
                return Some((a.to_string(), ax, ay));
            }
        }

        Instruction::Between(a, b, c) => {
            if cache.get(a).is_none()
                && let Some((bx, by)) = cache.get(b)
                && let Some((cx, cy)) = cache.get(c)
            {
                return Some((a.to_string(), (bx + cx) / 2, (by + cy) / 2));
            } else if cache.get(b).is_none()
                && let Some((ax, ay)) = cache.get(a)
                && let Some((cx, cy)) = cache.get(c)
            {
                return Some((b.to_string(), 2 * ax - cx, 2 * ay - cy));
            } else if cache.get(c).is_none()
                && let Some((ax, ay)) = cache.get(a)
                && let Some((bx, by)) = cache.get(b)
            {
                return Some((c.to_string(), 2 * ax - bx, 2 * ay - by));
            }
        }
    }
    None
}

/// Pairs of names that must
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    // A is at ( x, y )
    At(String, i32, i32),
    // A is ( dx, dx ) from B
    IsFrom(String, i32, i32, String),
    // A is between B and C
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
    show("part1 example", PART1_EXAMPLE, |s| {
        part2("SHOVEL".to_string(), s).to_string()
    });
    show("part1 output", PART1_INPUT, |s| {
        part2("SHOVEL".to_string(), s).to_string()
    });
    show("part2 output", PART2_INPUT, |s| {
        part2("X".to_string(), s).to_string()
    });
    show("part2 linear", PART2_INPUT, |s| {
        match solve_linear("X", s) {
            Some((x, y)) => format!("{x},{y}"),
            None => "X can't be determined".to_string(),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected answers for the example in the puzzle text (fill in from the puzzle).

    use Instruction::*;

    // ---- linear solver ----

    #[test]
    fn solve_linear_example() {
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
            solve_linear("SHOVEL", input),
            Some((Rat::int(10185), Rat::int(13797)))
        );
        // G and H are only tied to each other, never to a fixed point.
        assert_eq!(solve_linear("G", input), None);
    }

    #[test]
    fn solve_linear_combines_lines() {
        // Every line has two unknowns, so one-line propagation is stuck:
        // A = (B + C) / 2 and B = A + (4, 6)  =>  A = C + (4, 6).
        let input = "C is at 10,20\nA is between B and C\nB is +4,+6 from A\n";
        assert_eq!(solve_linear("A", input), Some((Rat::int(14), Rat::int(26))));
    }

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
