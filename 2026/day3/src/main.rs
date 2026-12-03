use std::{fmt::Display, fs};

fn part1(input: &str) -> impl Display {
    let mut total = 0;
    let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let h = grid.len();
    for size in 2..=h {
        total += check_all(&grid, size);
    }
    total
}

fn check_all(grid: &[Vec<char>], size: usize) -> i32 {
    let max_h = grid.len();
    let max_w = grid[0].len();
    let mut total = 0;
    for r in 0..=(max_h - size) {
        for c in 0..=(max_w - size) {
            if check(grid, size, r, c, 0) {
                total += 1;
            }
        }
    }
    total
}

fn part2(input: &str) -> impl Display {
    let mut total = 0;
    let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let h = grid.len();
    for size in 2..=h {
        total += check_all_rotation(&grid, size);
    }
    total
}

fn check_all_rotation(grid: &[Vec<char>], size: usize) -> i32 {
    let max_h = grid.len();
    let max_w = grid[0].len();
    let mut total = 0;
    for r in 0..=(max_h - size) {
        for c in 0..=(max_w - size) {
            for rotation in 0..size - 1 {
                if check(grid, size, r, c, rotation) {
                    total += 1;
                }
            }
        }
    }
    total
}

fn check(grid: &[Vec<char>], size: usize, r: usize, c: usize, rotation: usize) -> bool {
    if size == 0 || rotation >= size {
        return false;
    }
    let m = size - 1;
    let k = rotation;

    let top = (r, c + k);
    let right = (r + k, c + m);
    let bottom = (r + m, c + m - k);
    let left = (r + m - k, c);

    if r + m > grid.len() || c + m >= grid[0].len() {
        return false;
    }

    grid[top.0][top.1] == '#'
        && grid[right.0][right.1] == '#'
        && grid[bottom.0][bottom.1] == '#'
        && grid[left.0][left.1] == '#'
}

fn read_input(name: &str) -> String {
    let path = format!("{}/{name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn main() {
    println!("part1: {}", part1(&read_input("input1.txt")));
    println!("part2: {}", part2(&read_input("input2.txt")));
}
