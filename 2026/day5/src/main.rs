use std::collections::{HashSet, VecDeque};
use std::str::FromStr;
use std::{fmt::Display, fs};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Op {
    Append(i32),
    Mult(i32),
    Div(i32),
    Replace(i32, i32),
    Oct,
    Backspace,
}

impl FromStr for Op {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        let inner = trimmed
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or_else(|| format!("invalid operation syntax: {s:?}"))?
            .trim();

        match inner {
            "oct" => return Ok(Op::Oct),
            "bksp" => return Ok(Op::Backspace),
            _ => {}
        }

        if let Some((a_str, b_str)) = inner.split_once("->") {
            let a = a_str
                .trim()
                .parse::<i32>()
                .map_err(|_| format!("invalid first operand in replace op: {a_str:?}"))?;
            let b = b_str
                .trim()
                .parse::<i32>()
                .map_err(|_| format!("invalid second operand in replace op: {b_str:?}"))?;
            return Ok(Op::Replace(a, b));
        }

        if let Some(a_str) = inner.strip_prefix('*') {
            let a = a_str
                .trim()
                .parse::<i32>()
                .map_err(|_| format!("invalid multiplier: {a_str:?}"))?;
            return Ok(Op::Mult(a));
        }

        if let Some(a_str) = inner.strip_prefix('/') {
            let a = a_str
                .trim()
                .parse::<i32>()
                .map_err(|_| format!("invalid divisor: {a_str:?}"))?;
            if a == 0 {
                return Err("division by zero in operation".to_string());
            }
            return Ok(Op::Div(a));
        }

        let a = inner
            .parse::<i32>()
            .map_err(|_| format!("unrecognized operation: {s:?}"))?;
        Ok(Op::Append(a))
    }
}

struct Machine {
    state: i32,
    limit: i32,
}

#[allow(dead_code)]
impl Machine {
    pub fn new() -> Self {
        Machine {
            state: 0,
            limit: 9999999,
        }
    }

    pub fn with_state(mut self, state: i32) -> Self {
        self.state = state;
        self
    }

    pub fn with_limit(mut self, limit: i32) -> Self {
        self.limit = limit;
        self
    }

    pub fn exec(&mut self, op: &Op) -> i32 {
        let new_state = match op {
            Op::Append(num) => self.state * 10 + num,
            Op::Mult(num) => self.state * num,
            Op::Div(num) => self.state / num,
            Op::Replace(from, to) => replace_digit(*from, *to, self.state),
            Op::Oct => to_octal(self.state),
            Op::Backspace => self.state / 10,
        };

        if new_state <= self.limit {
            new_state
        } else {
            self.state
        }
    }
}

fn replace_digit(from: i32, to: i32, number: i32) -> i32 {
    let mut num = number;
    let mut result = 0;
    let mut exp: u32 = 0;
    if number == 0 {
        return if from == 0 { to } else { 0 };
    }
    while num > 0 {
        let d = num % 10;
        let replacement = if d == from { to } else { d };
        result += 10_i32.pow(exp) * replacement;

        num /= 10;
        exp += if replacement == 0 {
            1
        } else {
            replacement.ilog10() + 1
        };
    }

    result
}

fn to_octal(value: i32) -> i32 {
    let mut mag = value.unsigned_abs();
    let mut out: i32 = 0;
    let mut place: i32 = 1;

    if mag == 0 {
        return 0;
    }

    while mag > 0 {
        let digit = ((mag & 7) as i32).checked_mul(place).unwrap();
        out = out.checked_add(digit).unwrap();
        place = place.checked_mul(10).unwrap();
        mag >>= 3;
    }

    if value < 0 {
        out.checked_neg().unwrap()
    } else {
        out
    }
}

fn part1(input: &str) -> impl Display {
    let ops: Vec<Op> = input
        .split_whitespace()
        .map(|s| s.parse::<Op>().unwrap())
        .collect();

    let mut set: HashSet<i32> = HashSet::new();
    bfs(&ops, 3, 0, &mut set);

    set.iter().sum::<i32>()
}

fn part2(input: &str) -> impl Display {
    let ops: Vec<Op> = input
        .split_whitespace()
        .map(|s| s.parse::<Op>().unwrap())
        .collect();

    let set = reach_check(&ops, 0);
    set.iter().sum::<i32>()
}

fn reach_check(op_list: &[Op], state: i32) -> HashSet<i32> {
    let mut set = HashSet::new();
    let mut queue = VecDeque::new();
    set.insert(state);
    queue.push_back(state);
    while let Some(state) = queue.pop_front() {
        for op in op_list {
            let result = Machine::new().with_state(state).with_limit(9999).exec(op);
            // only push to visit new state if we have new result
            if set.insert(result) {
                queue.push_back(result);
            }
        }
    }
    set
}

fn bfs(op_list: &[Op], depth: i32, state: i32, result_set: &mut HashSet<i32>) {
    result_set.insert(state);
    if depth == 0 {
        return;
    }
    for op in op_list {
        let mut machine = Machine::new().with_state(state).with_limit(9999);
        let result = machine.exec(op);
        result_set.insert(result);
        bfs(op_list, depth - 1, result, result_set)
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

    #[test]
    fn test_parser() {
        assert_eq!(Op::from_str("[9]"), Ok(Op::Append(9)));
        assert_eq!(Op::from_str("[*9]"), Ok(Op::Mult(9)));
        assert_eq!(Op::from_str("[/9]"), Ok(Op::Div(9)));
        assert_eq!(Op::from_str("[9->8]"), Ok(Op::Replace(9, 8)));
        assert_eq!(Op::from_str("[bksp]"), Ok(Op::Backspace));
        assert_eq!(Op::from_str("[oct]"), Ok(Op::Oct));
    }

    #[test]
    fn test_replace() {
        assert_eq!(super::replace_digit(1, 9, 0), 0);
        assert_eq!(super::replace_digit(1, 9, 81), 89);
    }
}
