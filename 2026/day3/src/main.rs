use std::{fmt::Display, fs};

fn part1(input: &str) -> impl Display {
    let mut total = 0;
    let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let h = grid.len();
    for size in 2..=h {
        let count = check_all(&grid, size, size);
        if count > 0 {
            println!("{:?}, {}, ", count, size,);
        }
        total += check_all(&grid, size, size);
    }
    total
}

fn check_all(grid: &[Vec<char>], h: usize, w: usize) -> i32 {
    let max_h = grid.len();
    let max_w = grid[0].len();
    let mut total = 0;
    for r in 0..=(max_h - h) {
        for c in 0..=(max_w - w) {
            if check(grid, h, w, r, c) {
                total += 1;
            }
        }
    }
    total
}

fn check(grid: &[Vec<char>], h: usize, w: usize, r: usize, c: usize) -> bool {
    grid[r][c] == '#'
        && grid[r + h - 1][c] == '#'
        && grid[r][c + w - 1] == '#'
        && grid[r + h - 1][c + w - 1] == '#'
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
