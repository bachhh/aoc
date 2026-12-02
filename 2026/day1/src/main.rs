use std::collections::HashMap;
use std::{fmt::Display, fs};

fn part1(input: &str) -> impl Display {
    let mut count_map: HashMap<&str, i32> = HashMap::new();
    for id in input.lines() {
        let counter = count_map.entry(id).or_insert(0);
        *counter += 1;
    }

    let mut entry: Vec<(&str, i32)> = count_map.into_iter().collect();
    entry.sort_by(|(_, f1), (_, f2)| f2.cmp(f1));
    let mut product = 1;
    for i in 0..3 {
        product *= entry.get(i).unwrap().0.parse::<i32>().unwrap();
    }
    product
}

fn part2(input: &str) -> impl Display {
    println!("{}", input);
    let mut count_map: HashMap<&str, i32> = HashMap::new();
    for id in input.lines() {
        let counter = count_map.entry(id).or_insert(0);
        *counter += 1;
    }

    let mut entry: Vec<(&str, i32)> = count_map.into_iter().collect();
    entry.sort_by(|(_, f1), (_, f2)| f1.cmp(f2));
    let mut product = 1;
    for i in 0..3 {
        product *= entry.get(i).unwrap().0.parse::<i32>().unwrap();
    }
    product
}

fn read_input(name: &str) -> String {
    let path = format!("{}/{name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn main() {
    println!("part1: {}", part1(&read_input("input1.txt")));
    println!("part2: {}", part2(&read_input("input2.txt")));
}
