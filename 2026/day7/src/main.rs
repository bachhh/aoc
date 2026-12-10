use std::collections::{HashMap, VecDeque};
#[allow(unused)]
use std::{fmt::Display, fs};

use self::Instruction::At;

fn part1(input: &str) -> impl Display {
    let instructions: Vec<Instruction> = parse_instructions(input);
    let mut loc: HashMap<String, (i32, i32)> = HashMap::new();
    let mut stack: Vec<(String, Instruction, i32)> = Vec::new();
    let mut cur_depth = 0;
    let related = get_related("SHOVEL", &instructions);
    for instruction in instructions {
        stack.push(("SHOVEL".to_string(), instruction, cur_depth));
    }

    while !stack.is_empty() {
        let mut parents: Vec<(String, Instruction)> = vec![];

        // only pop top of the stack that have depth == current depth
        // for each parent, check if the target's address can already be resolved
        // if not, queue it for pushing back to top of stack, also take all the children and queue
        // it in the children's queue
        while !stack.is_empty()
            && let Some(top) = stack.last()
        {
            if top.2 < cur_depth {
                break;
            }
            if let Some((px, py)) = can_resolve(&top.0, &top.1, &loc) {
                // we can already resolve this parent, no need to push children
                loc.insert(top.0.clone(), (px, py));
            } else {
                // parent cannot resolve their coordinate, will be put back to the stack
                parents.push((top.0.clone(), top.1.clone()));
            }
            stack.pop();
        }

        let mut children: Vec<Instruction> = vec![];
        for parent in parents {
            // let children_instructions = get_related(&parent.0, &instructions);
        }

        cur_depth += 1;
    }
    0
}

fn part2(input: &str) -> impl Display {
    todo!();
    // let ins_list: Vec<Instruction> = parse_instructions(input);
    // let result = find_coordinate("SHOVEL", &ins_list);
    // format!("{:?}", result)
    ""
}

fn can_resolve(
    node: &str,
    instruction: &Instruction,
    loc: &HashMap<String, (i32, i32)>,
) -> Option<(i32, i32)> {
    match instruction {
        At(id, x, y) => {
            if id == node {
                return Some((x, y));
            }
        }
        Instruction::IsFrom(a, dx, dy, b) => {
            if a == node {
                if let Some((bx, by)) = loc.get(&b) {
                    return Some((bx + dx, by + dy));
                }
            } else if b == node
                && let Some((ax, ay)) = loc.get(&a)
            {
                return Some((ax - dx, ay - dy));
            }
        }
        Instruction::Between(a, b, c) => {
            if a == node {
                if let Some((bx, by)) = loc.get(&b)
                    && let Some((cx, cy)) = loc.get(&c)
                {
                    return Some(((bx + cx) / 2, (by + cy) / 2));
                }
            } else if b == node {
                if let Some((ax, ay)) = loc.get(&a)
                    && let Some((cx, cy)) = loc.get(&c)
                {
                    return Some((2 * ax - cx, 2 * ay - cy));
                }
            } else if c == node
                && let Some((ax, ay)) = loc.get(&a)
                && let Some((bx, by)) = loc.get(&b)
            {
                return Some((2 * ax - bx, 2 * ay - by));
            }
        }
    }
    None
}

fn get_related(node: &str, instructions: &[Instruction]) -> Vec<Instruction> {
    let mut result: Vec<Instruction> = vec![];
    for ins in instructions {
        match ins {
            At(id, _, _) => {
                if id == node {
                    result.push(ins.clone());
                }
            }
            Instruction::IsFrom(a, _, _, b) => {
                if a == node || b == node {
                    result.push(ins.clone());
                }
            }
            Instruction::Between(a, b, c) => {
                if a == node || b == node || c == node {
                    result.push(ins.clone());
                }
            }
        }
    }
    result
}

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
    // show("part1 example", PART1_EXAMPLE, |s| part1(s).to_string());
    // show("part1 output", PART1_INPUT, |s| part1(s).to_string());
    show("part2 example", PART2_EXAMPLE, |s| part2(s).to_string());
    // show("part2 output", PART2_INPUT, |s| part2(s).to_string());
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
