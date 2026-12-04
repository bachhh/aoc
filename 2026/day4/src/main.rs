use std::{fmt::Display, fs};

fn part1(input: &str) -> impl Display {
    let mut total = 0;
    for code in input.split('\n') {
        for l in 1..=code.len() {
            if is_repeating(l, code) {
                total += l;
                break;
            }
        }
    }
    total
}

fn is_repeating(chunk_size: usize, code: &str) -> bool {
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    for p in 0..chunk_size {
        let mut char: Option<char> = None;
        for i in (p..len).step_by(chunk_size) {
            if chars[i] == '?' {
                continue;
            }
            if let Some(expected) = char {
                if chars[i] != expected {
                    return false;
                }
            } else {
                char = Some(chars[i]);
            }
        }
    }
    true
}

fn part2(input: &str) -> impl Display {
    let mut total = 0;
    let input = input.replace(['\n', '\r'], "");
    for l in 1..=input.len() {
        if is_repeating(l, &input) {
            total += l;
            break;
        }
    }
    total
}

fn read_input(name: &str) -> String {
    let path = format!("{}/{name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn main() {
    println!("part1: {}", part1(&read_input("input1.txt")));
    println!("part2: {}", part2(&read_input("input2.txt")));
}

#[cfg(test)]
mod tests {
    // use super::*;

    #[test]
    fn test1() {
        println!()
    }
}
