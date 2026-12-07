#[allow(unused)]
use std::{fmt::Display, fs};

fn part1(input: &str) -> impl Display {
    let _ = input;
    0
}

fn part2(input: &str) -> impl Display {
    let _ = input;
    0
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
        fs::read_to_string(path).ok().filter(|s| !s.trim().is_empty())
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
        let input = read_input(PART2_EXAMPLE).expect("example2.txt and example.txt missing or empty");
        assert_eq!(part2(&input).to_string(), EXAMPLE2);
    }
}
