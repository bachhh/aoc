use std::cmp::min_by;
use std::vec;
#[allow(unused)]
use std::{fmt::Display, fs};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add(i64),
    Sub(i64),
}

impl Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Op::Add(x) => write!(f, "acc += {x}"),
            Op::Sub(x) => write!(f, "acc = {x} - acc"),
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Interval {
    from: i64,
    to: i64,
}

fn compact_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_by_key(|i| i.from);
    let mut out: Vec<Interval> = Vec::new();
    for cur in intervals {
        if let Some(last) = out.last_mut()
            && let Some(merge) = last.merge(&cur)
        {
            *last = merge;
            continue;
        }
        out.push(cur);
    }
    out
}

#[allow(dead_code)]
impl Interval {
    fn is_valid(&self) -> bool {
        self.from <= self.to
    }

    fn count(&self) -> i64 {
        self.to - self.from + 1
    }

    // merge 2 intervals if eligible: e.g. if we have
    // [1,5] v [3,9] -> [1,9]
    // [1,4] v [5,9] -> [1,9]
    fn merge(&self, other: &Interval) -> Option<Interval> {
        if self.to + 1 < other.from || other.to + 1 < self.from {
            return None;
        }
        Some(Interval {
            from: i64::min(self.from, other.from),
            to: i64::max(self.to, other.to),
        })
    }

    fn split_below(self, a: i64) -> Option<(Self, Self)> {
        if a < self.from || a > self.to {
            return None;
        }
        Some((
            Interval {
                from: self.from,
                to: a - 1,
            },
            Interval {
                from: a,
                to: self.to,
            },
        ))
    }

    fn split_above(self, a: i64) -> Option<(Self, Self)> {
        if a < self.from || a > self.to {
            return None;
        }
        Some((
            Interval {
                from: self.from,
                to: a,
            },
            Interval {
                from: a + 1,
                to: self.to,
            },
        ))
    }

    fn add(self, x: i64) -> Self {
        Interval {
            from: self.from + x,
            to: self.to + x,
        }
    }

    fn sub(self, x: i64) -> Self {
        Interval {
            from: self.from - x,
            to: self.to - x,
        }
    }

    fn sub_from(self, x: i64) -> Self {
        Interval {
            from: x - self.to,
            to: x - self.from,
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cond {
    IfGT(i64),
    IfLT(i64),
}

impl Display for Cond {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cond::IfGT(y) => write!(f, "if acc > {y}"),
            Cond::IfLT(y) => write!(f, "if acc < {y}"),
        }
    }
}

fn part1(input: &str) -> impl Display {
    let instructions = parse(input);
    compute(&instructions, 2026, false)
}

#[inline]
fn apply(acc: i64, op: Op, cond: Option<Cond>) -> i64 {
    if let Some(cond) = cond {
        let matched = match cond {
            Cond::IfGT(y) => acc > y,
            Cond::IfLT(y) => acc < y,
        };
        if !matched {
            return acc;
        }
    }
    match op {
        Op::Add(x) => acc + x,
        Op::Sub(x) => x - acc,
    }
}

fn compute(instructions: &[(Op, Option<Cond>)], mut acc: i64, debug: bool) -> i64 {
    for &(op, cond) in instructions {
        let original_acc = acc;
        acc = apply(acc, op, cond);

        if debug {
            match cond {
                Some(cond) => println!("{original_acc} -> {acc}\t\t{op} {cond}"),
                None => println!("{original_acc} -> {acc}\t\t{op}"),
            }
        }
    }
    acc
}

fn part2(input: &str) -> impl Display {
    let mut instructions = parse(input);
    instructions.reverse();
    let mut intervals: Vec<Interval> = vec![Interval {
        from: 2026,
        to: 2026,
    }];
    for ins in instructions {
        let mut new_intervals: Vec<Interval> = Vec::with_capacity(intervals.len());
        for int in &intervals {
            match ins {
                (op, None) => new_intervals.push(reverse_op(op, *int)),
                (op, Some(cond)) => new_intervals.extend(reverse_if_op(op, cond, *int)),
            }
        }
        // perform interval compaction
        intervals = compact_intervals(new_intervals);
        // intervals = new_intervals;
        println!("{:?}", intervals.len());
    }

    intervals
        .iter()
        .map(|interval| interval.count())
        .sum::<i64>()
}

fn reverse_op(op: Op, interval: Interval) -> Interval {
    match op {
        Op::Add(a) => interval.sub(a),
        Op::Sub(a) => interval.sub_from(a),
    }
}

fn reverse_if_op(op: Op, cond: Cond, interval: Interval) -> Vec<Interval> {
    let (x, y) = (interval.from, interval.to);

    let result = match cond {
        Cond::IfGT(a) => {
            let left = Interval {
                from: x,
                to: i64::min(a, y),
            };
            match op {
                Op::Add(b) => {
                    let right = Interval {
                        from: i64::max(a + 1, x - b),
                        to: y - b,
                    };
                    vec![left, right]
                }
                Op::Sub(b) => {
                    let right = Interval {
                        from: i64::max(a + 1, b - y),
                        to: b - x,
                    };
                    vec![left, right]
                }
            }
        }
        Cond::IfLT(a) => {
            let right = Interval {
                from: i64::max(a, x),
                to: y,
            };
            match op {
                Op::Add(b) => {
                    let left = Interval {
                        from: x - b,
                        to: i64::min(y - b, a - 1),
                    };

                    vec![left, right]
                }
                Op::Sub(b) => {
                    let left = Interval {
                        from: b - y,
                        to: i64::min(a - 1, b - x),
                    };
                    // op does not apply to right side

                    vec![left, right]
                }
            }
        }
    };

    let result = result
        .into_iter()
        .filter(|i| i.is_valid())
        .collect::<Vec<Interval>>();
    result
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
