use std::{fmt::Display, fs};

fn part1(input: &str) -> impl Display {
    let _ = input;
    0
}

fn part2(input: &str) -> impl Display {
    let _ = input;
    0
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
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(part1("").to_string(), "0");
    }
}
