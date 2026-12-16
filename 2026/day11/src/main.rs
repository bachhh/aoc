#[allow(unused)]
use std::{fmt::Display, fs};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add(i64),
    Sub(i64),
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cond {
    IfGT(i64),
    IfLT(i64),
}

fn part1(input: &str) -> impl Display {
    let instructions = parse(input);
    compute(instructions, 2026)
}

fn compute(instructions: Vec<(Op, Option<Cond>)>, mut acc: i64) -> i64 {
    for (op, cond) in instructions {
        if let Some(cond) = cond {
            match (op, cond) {
                (Op::Add(x), Cond::IfGT(y)) => {
                    if acc > y {
                        acc += x;
                    }
                }
                (Op::Add(x), Cond::IfLT(y)) => {
                    if acc < y {
                        acc += x;
                    }
                }
                (Op::Sub(x), Cond::IfGT(y)) => {
                    if acc > y {
                        acc = x - acc;
                    }
                }
                (Op::Sub(x), Cond::IfLT(y)) => {
                    if acc < y {
                        acc = x - acc;
                    }
                }
            }
        } else {
            match op {
                Op::Add(x) => acc += x,
                Op::Sub(x) => acc = x - acc,
            }
        }
    }
    acc
}

fn part2(input: &str) -> impl Display {
    let _ = input;
    0
}

#[allow(dead_code)]
fn parse(input: &str) -> Vec<(Op, Option<Cond>)> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(parse_line)
        .collect()
}

fn parse_line(line: &str) -> (Op, Option<Cond>) {
    let (op_str, cond_str) = match line.split_once("if") {
        Some((op, cond)) => (op.trim(), Some(cond.trim())),
        None => (line.trim(), None),
    };

    (parse_op(op_str), cond_str.map(parse_cond))
}

fn parse_op(s: &str) -> Op {
    let rhs = s
        .strip_prefix("acc")
        .and_then(|rest| rest.trim().strip_prefix('='))
        .map(str::trim)
        .unwrap_or_else(|| panic!("invalid instruction: {s:?}"));

    if let Some(rest) = rhs.strip_prefix("acc") {
        let rest = rest.trim();
        if let Some(val) = rest.strip_prefix('+') {
            let x = val
                .trim()
                .parse::<i64>()
                .unwrap_or_else(|_| panic!("invalid operand in {s:?}"));
            return Op::Add(x);
        }
        if let Some(val) = rest.strip_prefix('-') {
            let x = val
                .trim()
                .parse::<i64>()
                .unwrap_or_else(|_| panic!("invalid operand in {s:?}"));
            return Op::Add(-x);
        }
    }

    if let Some(rest) = rhs.strip_suffix("acc") {
        let rest = rest.trim();
        if let Some(val) = rest.strip_suffix('-') {
            let x = val
                .trim()
                .parse::<i64>()
                .unwrap_or_else(|_| panic!("invalid operand in {s:?}"));
            return Op::Sub(x);
        }
        if let Some(val) = rest.strip_suffix('+') {
            let x = val
                .trim()
                .parse::<i64>()
                .unwrap_or_else(|_| panic!("invalid operand in {s:?}"));
            return Op::Add(x);
        }
    }

    panic!("invalid operation: {s:?}");
}

fn parse_cond(s: &str) -> Cond {
    let rest = s
        .strip_prefix("if")
        .unwrap_or(s)
        .trim()
        .strip_prefix("acc")
        .map(str::trim)
        .unwrap_or_else(|| panic!("invalid condition: {s:?}"));

    if let Some(val) = rest.strip_prefix('>') {
        let y = val
            .trim()
            .parse::<i64>()
            .unwrap_or_else(|_| panic!("invalid condition value in {s:?}"));
        Cond::IfGT(y)
    } else if let Some(val) = rest.strip_prefix('<') {
        let y = val
            .trim()
            .parse::<i64>()
            .unwrap_or_else(|_| panic!("invalid condition value in {s:?}"));
        Cond::IfLT(y)
    } else {
        panic!("invalid condition: {s:?}");
    }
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

    #[test]
    fn parses_instructions() {
        let input = "\
acc = acc + 5
acc = 10 - acc
acc = acc + 3 if acc < 20
acc = acc + -4 if acc > -7
acc = 8 - acc if acc < 0
acc = -2 - acc if acc > 15
";
        assert_eq!(
            parse(input),
            vec![
                (Op::Add(5), None),
                (Op::Sub(10), None),
                (Op::Add(3), Some(Cond::IfLT(20))),
                (Op::Add(-4), Some(Cond::IfGT(-7))),
                (Op::Sub(8), Some(Cond::IfLT(0))),
                (Op::Sub(-2), Some(Cond::IfGT(15))),
            ]
        );
    }
}
