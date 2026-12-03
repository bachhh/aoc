use std::collections::HashMap;
use std::fmt::Pointer;
use std::os::unix::process;
use std::sync::LazyLock;
use std::{fmt::Display, fs};

static DIST_MAP: LazyLock<HashMap<char, i32>> =
    LazyLock::new(|| HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]));

fn cal_dist(from: &char, to: &char) -> i32 {
    let from = DIST_MAP.get(from).unwrap();
    let to = DIST_MAP.get(to).unwrap();

    if to > from {
        if to - from == 0 { 6 } else { to - from }
    } else if to == from {
        6
    } else {
        (to + 6) - from
    }
}

fn find_furthest(cur: &char, possible: Vec<&char>) -> char {
    let mut max_dist = 0;
    let mut furthest = cur;
    for c in possible {
        if c == cur {
            continue;
        }
        let dist = cal_dist(cur, c);
        if dist > max_dist {
            max_dist = dist;
            furthest = c;
        }
    }
    *furthest
}

fn part1(input: &str) -> impl Display {
    let mut cur_pos = 'r';
    let mut total = 0;

    for next_pos in input.chars() {
        if next_pos == '\n' {
            break;
        }
        let dist = cal_dist(&cur_pos, &next_pos);
        total += dist;

        cur_pos = next_pos;
    }

    total
}

fn part2(input: &str) -> impl Display {
    let _ = input;

    let mut counter: HashMap<char, i32> = HashMap::new();
    for c in input.chars() {
        if c == '\n' {
            break;
        }
        let entry = counter.entry(c).or_insert(0);
        *entry += 1;
    }
    println!("{:?}", counter);

    let mut total = 0;
    let mut cur = 'r';
    if let Some(freq) = counter.get(&cur) {
        total += freq * 6;
    }
    println!("{}", total);
    counter.remove(&cur);
    while !counter.is_empty() {
        let possible: Vec<&char> = counter.keys().collect();
        let next = find_furthest(&cur, possible);
        total += cal_dist(&cur, &next);
        println!("{}", next);
        println!("{}", total);
        if let Some(f) = counter.get(&next) {
            total += (f * 6) - 6;
        }
        println!("{}", total);

        cur = next;
        counter.remove(&cur);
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
